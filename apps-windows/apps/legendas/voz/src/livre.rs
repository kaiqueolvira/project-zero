//! Fala livre em português com um modelo de IA (Whisper small, compactado) que roda só neste
//! computador: sem rede, sem gravar áudio nem texto, sem mensagens de registro.
//!
//! O Whisper inventa frases quando não há fala. Por isso são duas barreiras: só trechos com
//! energia e ritmo de voz chegam ao modelo (`Cortador`), e o que ele devolve passa por `aceitar`.

use crate::audio::em_teste;
use crate::fluxo::{Fila, TAXA};
use std::cell::Cell;
use std::collections::VecDeque;
use std::ffi::c_void;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, Weak};
use std::time::{Duration, Instant};
use whisper_rs::{FullParams, SamplingStrategy, WhisperContext, WhisperContextParameters, WhisperState};

/// Amostras de um quadro de 20 ms a 16 kHz.
pub const QUADRO: usize = 320;
/// Pausa que fecha uma frase de `n` quadros. Quanto mais longa a frase, menor a pausa que basta,
/// para não ter de cortar no meio de uma palavra: 600 ms, depois de 6 s 300 ms, depois de 9 s 140 ms.
fn pausa(n: usize) -> usize {
    match n {
        0..300 => 30,
        300..450 => 15,
        _ => 7,
    }
}
/// Frase mais longa antes de cortar à força: 12 s.
const MAXIMO: usize = 600;
/// Som guardado antes da voz, para não comer a primeira sílaba: 300 ms.
const ANTES: usize = 15;
/// Voz mínima para valer a pena: 200 ms.
const MINIMO: usize = 10;

/// Volume sem os graves (abaixo de uns 150 Hz), onde mora o ronco de sala e de ventilador.
#[derive(Default)]
struct Volume {
    x: f32,
    y: f32,
}

impl Volume {
    fn medir(&mut self, q: &[i16]) -> f32 {
        let mut soma = 0.0;
        for a in q {
            let x = *a as f32;
            self.y = 0.944 * (self.y + x - self.x);
            self.x = x;
            soma += self.y * self.y;
        }
        (soma / q.len().max(1) as f32).sqrt()
    }
}

/// Um trecho com voz, pronto para transcrever.
#[derive(Clone, Debug, PartialEq)]
pub struct Trecho {
    pub audio: Vec<i16>,
    /// Quadros (20 ms) em que a voz começou e terminou, contados desde o começo.
    pub comeco_voz: u64,
    pub fim_voz: u64,
    /// Tem ritmo de voz. Sem isso é estalo, tom ou zumbido, e não vai para o modelo.
    pub voz: bool,
}

/// Separa o áudio em frases pela energia, com piso de ruído que se adapta.
#[derive(Default)]
pub struct Cortador {
    volume: Volume,
    resto: Vec<i16>,
    /// Trecho em andamento, em quadros inteiros, e o volume de cada um.
    trecho: Vec<i16>,
    volumes: Vec<f32>,
    /// Volumes recentes (cerca de 5 s), para achar o ruído de fundo.
    recentes: VecDeque<f32>,
    falando: bool,
    quieto: usize,
    quadros: u64,
}

impl Cortador {
    /// Volume a partir do qual é voz. Durante a fala o limite cai, para não perder fim de palavra.
    fn corte(&self) -> f32 {
        let mut v: Vec<f32> = self.recentes.iter().copied().collect();
        if v.len() < 5 {
            return 120.0;
        }
        v.sort_unstable_by(f32::total_cmp);
        let ruido = v[v.len() / 10];
        (ruido * if self.falando { 1.4 } else { 1.7 }).clamp(80.0, 5000.0)
    }

    pub fn por(&mut self, amostras: &[i16]) -> Vec<Trecho> {
        self.resto.extend_from_slice(amostras);
        let mut prontos = Vec::new();
        let inteiros = self.resto.len() / QUADRO * QUADRO;
        let novo: Vec<i16> = self.resto.drain(..inteiros).collect();
        for q in novo.chunks(QUADRO) {
            let v = self.volume.medir(q);
            self.recentes.push_back(v);
            if self.recentes.len() > 250 {
                self.recentes.pop_front();
            }
            self.quadros += 1;
            let voz = v >= self.corte();
            self.trecho.extend_from_slice(q);
            self.volumes.push(v);
            if voz {
                self.falando = true;
                self.quieto = 0;
            } else {
                self.quieto += 1;
            }
            if !self.falando {
                let sobra = self.volumes.len().saturating_sub(ANTES);
                self.volumes.drain(..sobra);
                self.trecho.drain(..sobra * QUADRO);
            } else if self.quieto >= pausa(self.volumes.len()) {
                prontos.extend(self.fechar(self.volumes.len()));
            } else if self.volumes.len() >= MAXIMO {
                // Fala sem pausa: corta no ponto mais quieto dos últimos 4 s.
                let de = MAXIMO - 200;
                let onde = (de..MAXIMO - 5)
                    .min_by(|a, b| {
                        let s = |i: usize| self.volumes[i - 2..=i + 2].iter().sum::<f32>();
                        s(*a).total_cmp(&s(*b))
                    })
                    .unwrap_or(MAXIMO);
                prontos.extend(self.fechar(onde));
            }
        }
        prontos
    }

    /// Fim do áudio: devolve o que estava em andamento.
    pub fn acabar(&mut self) -> Option<Trecho> {
        let t = if self.falando { self.fechar(self.volumes.len()) } else { None };
        *self = Self::default();
        t
    }

    /// O que já foi dito da frase em andamento, se já houver bastante voz.
    pub fn andando(&self) -> Option<&[i16]> {
        (self.falando && self.volumes.len() > 40).then_some(&self.trecho)
    }

    fn fechar(&mut self, ate: usize) -> Option<Trecho> {
        let corte = self.corte();
        let vols: Vec<f32> = self.volumes.drain(..ate).collect();
        let audio: Vec<i16> = self.trecho.drain(..ate * QUADRO).collect();
        let sobrou = self.volumes.len();
        self.falando = self.volumes.iter().any(|v| *v >= corte);
        let inicio = self.quadros - (sobrou + vols.len()) as u64;
        let primeiro = vols.iter().position(|v| *v >= corte)?;
        let ultimo = vols.iter().rposition(|v| *v >= corte)?;
        Some(Trecho { audio, comeco_voz: inicio + primeiro as u64, fim_voz: inicio + ultimo as u64 + 1, voz: parece_voz(&vols, corte) })
    }

    /// Quem fala fez uma pausa agora há pouco: a frase deve estar acabando.
    fn hesitou(&self) -> bool {
        self.quieto > 8
    }
}

/// A voz sobe e desce a cada sílaba; um tom, um zumbido ou um chiado ficam parados.
fn parece_voz(vols: &[f32], corte: f32) -> bool {
    // Desconta o fundo: com ruído alto, a subida e descida da voz fica escondida.
    let fundo = (corte / 1.4).powi(2);
    let altos: Vec<f32> = vols.iter().filter(|v| **v >= corte).map(|v| (v * v - fundo).max(0.0).sqrt()).collect();
    if altos.len() < MINIMO {
        return false;
    }
    let media = altos.iter().sum::<f32>() / altos.len() as f32;
    let desvio = (altos.iter().map(|v| (v - media).powi(2)).sum::<f32>() / altos.len() as f32).sqrt();
    desvio / media > 0.22
}

/// O que o modelo devolveu para um trecho.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Texto {
    pub texto: String,
    /// Chance de não haver fala, segundo o modelo.
    pub sem_fala: f32,
    /// Média do log da probabilidade das palavras: 0 é certeza, abaixo de -1 é chute.
    pub certeza: f32,
}

/// Frases que o Whisper repete quando não há fala: vêm das legendas com que foi treinado.
const INVENTADAS: [&str; 12] = [
    "amara.org", "legendas pela comunidade", "legenda por", "legendado por", "inscreva-se no canal", "se inscreva no canal",
    "obrigado por assistir", "obrigada por assistir", "deixe o seu like", "deixe seu like", "legendas por", "tradução e legendas",
];

/// Limpa e decide se o texto vale. `None` é silêncio, música ou invenção.
pub fn aceitar(t: &Texto) -> Option<String> {
    // Tira as marcas de som: [Música], (aplausos), ♪.
    let mut limpo = String::new();
    let mut dentro = 0usize;
    for c in t.texto.chars() {
        match c {
            '[' | '(' => dentro += 1,
            ']' | ')' => dentro = dentro.saturating_sub(1),
            '♪' | '♫' | '*' => {}
            c if dentro == 0 => limpo.push(c),
            _ => {}
        }
    }
    let limpo = limpo.split_whitespace().collect::<Vec<_>>().join(" ");
    let baixo = limpo.to_lowercase();
    let ruim = !limpo.chars().any(char::is_alphanumeric)
        || t.certeza < -1.0
        || (t.sem_fala > 0.6 && t.certeza < -0.5)
        || INVENTADAS.iter().any(|f| baixo.contains(f))
        || repetido(&baixo);
    (!ruim).then_some(limpo)
}

/// O modelo às vezes trava repetindo a mesma sequência.
fn repetido(t: &str) -> bool {
    let p: Vec<&str> = t.split(|c: char| !c.is_alphanumeric()).filter(|p| !p.is_empty()).collect();
    (1..=6).any(|n| {
        let mut seguidas = 0;
        (n..p.len()).any(|i| {
            seguidas = if p[i] == p[i - n] { seguidas + 1 } else { 0 };
            seguidas >= n * 3
        })
    })
}

#[derive(Clone, Copy, Debug)]
pub struct Opcoes {
    pub fios: i32,
    /// Quanto do contexto de áudio usar (1500 = 30 s). `None` ajusta ao tamanho do trecho.
    pub contexto: Option<i32>,
}

/// Quantos pedaços de palavra a dica pode ter: o modelo guarda no máximo 224 para isso.
const DICA: usize = 200;

/// Como procurar o texto mais provável.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Busca {
    /// A palavra mais provável de cada vez: a mais rápida.
    Direta,
    /// Cinco caminhos ao mesmo tempo.
    Larga,
    /// Sorteia entre as prováveis; quanto maior, mais longe da primeira escolha.
    Solta(f32),
}

/// O modelo carregado. Ao soltar, sai da memória.
pub struct Motor {
    // Nesta ordem: o estado sai antes do contexto.
    estado: WhisperState,
    contexto: WhisperContext,
}

/// Pergunta que o whisper faz durante a conta: é para desistir?
type Desistir<'a> = &'a (dyn Fn() -> bool + 'a);

unsafe extern "C" fn desistir_c(p: *mut c_void) -> bool {
    // SAFETY: `p` aponta para o `Desistir` de `Motor::transcrever`, vivo durante toda a chamada.
    unsafe { (*(p as *const Desistir))() }
}

impl Motor {
    pub fn abrir(arquivo: &Path) -> Result<Self, String> {
        // O código em C usa AVX2; sem ele o programa cairia.
        if !tem_instrucoes() {
            return Err(SEM_AVX2.into());
        }
        // Sem as features de log da crate, isto joga fora todas as mensagens do whisper.
        whisper_rs::install_logging_hooks();
        let mut p = WhisperContextParameters::default();
        p.use_gpu(false);
        // Medido: a atenção rápida é uns 10% mais lenta aqui (só economiza 90 MB de reserva).
        p.flash_attn(false);
        let contexto =
            WhisperContext::new_with_params(arquivo, p).map_err(|_| "Não consegui carregar o modelo de fala. Pode faltar memória.".to_string())?;
        let estado = contexto.create_state().map_err(|_| "Faltou memória para o modelo de fala.".to_string())?;
        Ok(Self { estado, contexto })
    }

    /// Palavras que podem aparecer, como o modelo as recebe. O que passa do limite fica de fora.
    pub fn dica(&self, texto: &str) -> Vec<i32> {
        let t: String = texto.chars().filter(|c| !c.is_control()).collect();
        if t.trim().is_empty() {
            return Vec::new();
        }
        // Um pedaço pode virar no máximo um por byte.
        let mut v = self.contexto.tokenize(&format!(" {}", t.trim()), t.len() + 8).unwrap_or_default();
        v.truncate(DICA);
        v
    }

    /// `Ok(None)` quando `desistir` interrompeu.
    pub fn transcrever(&mut self, audio: &[i16], o: Opcoes, desistir: Desistir) -> Result<Option<Texto>, String> {
        self.transcrever_com(audio, o, &[], Busca::Direta, desistir)
    }

    /// O mesmo, com as palavras da pessoa e o jeito de procurar o texto.
    pub fn transcrever_com(&mut self, audio: &[i16], o: Opcoes, dica: &[i32], busca: Busca, desistir: Desistir) -> Result<Option<Texto>, String> {
        let desistiu = Cell::new(false);
        let desistir: Desistir = &|| {
            if desistir() {
                desistiu.set(true);
            }
            desistiu.get()
        };
        let mut p = FullParams::new(match busca {
            Busca::Larga => SamplingStrategy::BeamSearch { beam_size: 5, patience: -1.0 },
            _ => SamplingStrategy::Greedy { best_of: 1 },
        });
        if let Busca::Solta(t) = busca {
            p.set_temperature(t);
        }
        if !dica.is_empty() {
            p.set_tokens(dica);
        }
        p.set_n_threads(o.fios);
        p.set_language(Some("pt"));
        p.set_translate(false);
        p.set_no_context(true);
        p.set_no_timestamps(true);
        p.set_single_segment(true);
        p.set_suppress_blank(true);
        p.set_suppress_nst(true);
        p.set_print_progress(false);
        p.set_print_realtime(false);
        p.set_print_special(false);
        p.set_print_timestamps(false);
        // Sem novas tentativas: o que sair incerto é recusado em `aceitar`.
        p.set_temperature_inc(0.0);
        // Ninguém fala mais que isto; serve para o modelo não ficar repetindo sobre música.
        p.set_max_tokens(12 + (audio.len() / 1_600) as i32);
        // 50 posições por segundo, com 2 s de folga: o modelo se perde com o contexto justo.
        let preciso = (audio.len() / 320 + 100).next_multiple_of(64) as i32;
        p.set_audio_ctx(o.contexto.unwrap_or(preciso.clamp(384, 1500)));
        // SAFETY: a função combina com a assinatura do C e o ponteiro vive mais que a chamada.
        unsafe {
            p.set_abort_callback(Some(desistir_c));
            p.set_abort_callback_user_data(&desistir as *const Desistir as *mut c_void);
        }
        // Menos de 1 s é recusado pelo whisper: completa com silêncio.
        let mut f: Vec<f32> = audio.iter().map(|a| *a as f32 / 32768.0).collect();
        f.resize(f.len().max(17_600), 0.0);
        if let Err(e) = self.estado.full(p, &f) {
            return if desistiu.get() { Ok(None) } else { Err(format!("O modelo de fala falhou ({e}).")) };
        }
        let mut t = Texto::default();
        let (mut soma, mut n) = (0.0, 0);
        let fim = self.contexto.token_eot();
        // Bytes, porque uma letra acentuada pode ficar partida entre dois pedaços.
        let mut bytes = Vec::new();
        for s in self.estado.as_iter() {
            t.sem_fala = t.sem_fala.max(s.no_speech_probability());
            bytes.extend_from_slice(s.to_bytes().unwrap_or_default());
            for i in 0..s.n_tokens() {
                if let Some(k) = s.get_token(i)
                    && k.token_id() < fim
                {
                    soma += k.token_data().plog;
                    n += 1;
                }
            }
        }
        t.texto = String::from_utf8_lossy(&bytes).trim().to_string();
        t.certeza = if n > 0 { soma / n as f32 } else { -9.0 };
        Ok(Some(t))
    }
}

// ------------------------------------------------------------------ o arquivo do modelo

pub const ARQUIVO: &str = "ggml-small-q5_1.bin";
const TAMANHO: u64 = 190_085_487;
const SHA256: &str = "ae85e4a935d7a567bd102fe55afc16bb595bdb618e11b2fc7591bc08120411bb";

/// Medido: pico de 350 MB em uso e quase 1 GB reservado. Com folga para o resto do Windows.
const LIVRE_MB: u64 = 500;
const RESERVA_MB: u64 = 1200;

/// Onde está o modelo, se estiver inteiro. Só olha o tamanho: a conferência de verdade é na carga.
pub fn achar() -> Result<PathBuf, String> {
    let mut lugares = Vec::new();
    if em_teste()
        && let Some(p) = std::env::var_os("VOZ_MODELO")
    {
        lugares.push(PathBuf::from(p));
    } else {
        if let Some(p) = std::env::current_exe().ok().and_then(|e| Some(e.parent()?.join("modelos").join(ARQUIVO))) {
            lugares.push(p);
        }
        #[cfg(debug_assertions)]
        lugares.push(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../assets/modelos").join(ARQUIVO));
    }
    let Some((p, t)) = lugares.into_iter().find_map(|p| std::fs::metadata(&p).ok().map(|m| (p, m.len()))) else {
        return Err(format!("Falta o arquivo do modelo: {ARQUIVO} (181 MB), na pasta \"modelos\" ao lado do app. O app não baixa nada."));
    };
    if t != TAMANHO {
        return Err(format!("O arquivo do modelo ({ARQUIVO}) está incompleto ou é outro. O app não baixa nada: troque o arquivo na pasta \"modelos\"."));
    }
    if !tem_instrucoes() {
        return Err(SEM_AVX2.into());
    }
    Ok(p)
}

/// Confere o conteúdo e devolve o arquivo aberto sem deixar ninguém escrever nele: o que foi
/// conferido é o que o código em C vai ler. `None`: não é o original.
fn conferir(p: &Path) -> Result<Option<std::fs::File>, String> {
    use std::io::Read;
    use std::os::windows::fs::OpenOptionsExt;
    const SO_LEITURA: u32 = 1;
    let erro = |e: std::io::Error| format!("Não consegui ler o modelo de fala: {e}");
    let mut f = std::fs::OpenOptions::new().read(true).share_mode(SO_LEITURA).open(p).map_err(erro)?;
    let mut h = Sha::novo()?;
    let mut b = vec![0u8; 1 << 20];
    loop {
        match f.read(&mut b).map_err(erro)? {
            0 => break,
            n => h.por(&b[..n])?,
        }
    }
    Ok((h.fim()? == SHA256).then_some(f))
}

/// SHA-256 do próprio Windows (CNG).
struct Sha(*mut c_void);

#[link(name = "bcrypt", kind = "raw-dylib")]
unsafe extern "system" {
    fn BCryptCreateHash(alg: *mut c_void, h: *mut *mut c_void, obj: *mut u8, nobj: u32, seg: *const u8, nseg: u32, m: u32) -> i32;
    fn BCryptHashData(h: *mut c_void, dados: *const u8, n: u32, m: u32) -> i32;
    fn BCryptFinishHash(h: *mut c_void, saida: *mut u8, n: u32, m: u32) -> i32;
    fn BCryptDestroyHash(h: *mut c_void) -> i32;
}

impl Sha {
    fn novo() -> Result<Self, String> {
        // BCRYPT_SHA256_ALG_HANDLE: o algoritmo pronto, sem abrir provedor.
        let alg = 0x41 as *mut c_void;
        let mut h = std::ptr::null_mut();
        Self::ok(unsafe { BCryptCreateHash(alg, &mut h, std::ptr::null_mut(), 0, std::ptr::null(), 0, 0) })?;
        Ok(Self(h))
    }
    fn ok(r: i32) -> Result<(), String> {
        if r >= 0 { Ok(()) } else { Err(format!("Não consegui conferir o modelo de fala ({r:#010x}).")) }
    }
    fn por(&mut self, b: &[u8]) -> Result<(), String> {
        Self::ok(unsafe { BCryptHashData(self.0, b.as_ptr(), b.len() as u32, 0) })
    }
    fn fim(self) -> Result<String, String> {
        let mut r = [0u8; 32];
        Self::ok(unsafe { BCryptFinishHash(self.0, r.as_mut_ptr(), 32, 0) })?;
        Ok(r.iter().map(|b| format!("{b:02x}")).collect())
    }
}

impl Drop for Sha {
    fn drop(&mut self) {
        unsafe { BCryptDestroyHash(self.0) };
    }
}

const SEM_AVX2: &str = "Este processador não tem AVX2, que o modelo local exige.";

fn tem_instrucoes() -> bool {
    is_x86_feature_detected!("avx2") && is_x86_feature_detected!("fma") && is_x86_feature_detected!("f16c")
}

fn cabe(livre_mb: u64, reserva_mb: u64) -> Result<(), String> {
    if livre_mb < LIVRE_MB || reserva_mb < RESERVA_MB {
        return Err(format!(
            "Pouca memória para o modelo local: ele precisa de uns {LIVRE_MB} MB livres e há {livre_mb} MB. Feche alguns programas e ligue de novo."
        ));
    }
    Ok(())
}

fn memoria() -> Result<(), String> {
    use windows::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};
    let mut m = MEMORYSTATUSEX { dwLength: size_of::<MEMORYSTATUSEX>() as u32, ..Default::default() };
    unsafe { GlobalMemoryStatusEx(&mut m) }.map_err(|e| format!("Não consegui ver a memória livre: {}", e.message()))?;
    cabe(m.ullAvailPhys >> 20, m.ullAvailPageFile >> 20)
}

/// Um modelo só por programa, dividido entre as sessões. Sai da memória com a última.
fn motor() -> Result<Arc<Mutex<Motor>>, String> {
    static UNICO: Mutex<Weak<Mutex<Motor>>> = Mutex::new(Weak::new());
    let mut u = trancar(&UNICO);
    if let Some(m) = u.upgrade() {
        return Ok(m);
    }
    let p = achar()?;
    memoria()?;
    // Um arquivo recusado não é relido a cada tentativa.
    static RECUSADO: Mutex<Option<std::time::SystemTime>> = Mutex::new(None);
    let data = std::fs::metadata(&p).and_then(|m| m.modified()).map_err(|e| format!("Não consegui ler o modelo de fala: {e}"))?;
    let recusado = || Err(format!("O arquivo do modelo ({ARQUIVO}) não é o original e não foi aberto."));
    if *trancar(&RECUSADO) == Some(data) {
        return recusado();
    }
    let Some(_preso) = conferir(&p)? else {
        *trancar(&RECUSADO) = Some(data);
        return recusado();
    };
    let m = Arc::new(Mutex::new(Motor::abrir(&p)?));
    *u = Arc::downgrade(&m);
    Ok(m)
}

fn trancar<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
}

// ------------------------------------------------------------------ a sessão

/// O que a sessão conta. `de` e `ate` são amostras desde o começo da fila.
#[derive(Clone, Debug, PartialEq)]
pub enum Dito {
    /// Modelo na memória e ouvindo.
    Pronto,
    /// O que parece ter sido dito até agora; ainda muda.
    Parcial(String),
    /// Uma fala terminou; o texto dela vem depois.
    Trecho { de: u64, ate: u64 },
    /// `None`: não era fala, ou o modelo não teve certeza.
    Texto { de: u64, ate: u64, texto: Option<String> },
    /// O computador não deu conta e estes segundos de fala ficaram sem texto.
    Perdeu(f32),
    /// Outras formas de ouvir a fala que começou em `de` (pedidas por `Livre::outras`).
    Outras { de: u64, textos: Vec<String> },
    Fim,
    Erro(String),
}

/// Transcrição em andamento, numa thread só dela. Ao soltar, para e devolve a memória.
pub struct Livre {
    pub fila: Arc<Fila>,
    parar: Arc<AtomicBool>,
    pedido: Arc<Mutex<Option<Outras>>>,
    thread: Option<std::thread::JoinHandle<()>>,
}

impl Livre {
    /// `parciais`: mostra o texto enquanto a pessoa fala (gasta mais processador).
    pub fn abrir(parciais: bool, aviso: impl Fn(Dito) + Send + Sync + 'static) -> Self {
        Self::abrir_com(parciais, String::new(), aviso)
    }

    /// `dica`: palavras que podem aparecer, para o modelo escrever do jeito certo.
    pub fn abrir_com(parciais: bool, dica: String, aviso: impl Fn(Dito) + Send + Sync + 'static) -> Self {
        let (fila, parar) = (Fila::nova(), Arc::new(AtomicBool::new(false)));
        let (f, p) = (fila.clone(), parar.clone());
        let pedido: Arc<Mutex<Option<Outras>>> = Arc::default();
        let q = pedido.clone();
        let thread = std::thread::spawn(move || {
            if let Err(e) = ouvir(&f, &p, parciais, &dica, &q, &aviso) {
                f.fechar();
                aviso(Dito::Erro(e));
            }
        });
        Self { fila, parar, pedido, thread: Some(thread) }
    }

    /// Pede outras formas de ouvir a fala que começou em `de`, ainda na memória. A fala
    /// `descartar` (a do próprio pedido) não precisa mais ser transcrita.
    pub fn outras(&self, de: u64, descartar: Option<u64>) {
        *trancar(&self.pedido) = Some(Outras { de, descartar });
    }
}

impl Drop for Livre {
    fn drop(&mut self) {
        self.parar.store(true, Ordering::Relaxed);
        self.fila.fechar();
        if let Some(t) = self.thread.take() {
            let _ = t.join();
        }
    }
}

/// Fala esperando a vez, no máximo: 30 s.
const ESPERA: usize = TAXA as usize * 30;

fn fios() -> i32 {
    // Medido no i7-1360P: 6 rendem uns 15% mais que 4. Metade dos núcleos fica para os outros.
    (std::thread::available_parallelism().map_or(4, |n| n.get()) / 2).clamp(2, 6) as i32
}

/// Um pedido de `Livre::outras`.
#[derive(Clone, Copy, Debug)]
struct Outras {
    de: u64,
    descartar: Option<u64>,
}

/// Falas já transcritas que ficam na memória, para poder ouvir de novo. Somem com a sessão.
const LEMBRAR: usize = 4;

/// Repete a transcrição de outros jeitos e fica com o que deu diferente.
fn outras(m: &mut Motor, audio: &[i16], o: Opcoes, dica: &[i32], primeira: &str, parou: Desistir) -> Result<Vec<String>, String> {
    let limpo = |t: &str| t.to_lowercase().chars().filter(|c| c.is_alphanumeric()).collect::<String>();
    let (mut v, mut vistos): (Vec<String>, Vec<String>) = (Vec::new(), vec![limpo(primeira)]);
    let mut jeitos = vec![(Busca::Larga, dica), (Busca::Solta(0.4), dica), (Busca::Solta(0.8), dica)];
    if !dica.is_empty() {
        // Sem as palavras da pessoa também: elas podem ter puxado para o lado errado.
        jeitos.insert(1, (Busca::Direta, &[]));
    }
    for (b, d) in jeitos {
        let Some(t) = m.transcrever_com(audio, o, d, b, parou)? else { break };
        if let Some(t) = aceitar(&t)
            && !vistos.contains(&limpo(&t))
        {
            vistos.push(limpo(&t));
            v.push(t);
        }
    }
    Ok(v)
}

/// O que quem corta deixa para quem transcreve.
#[derive(Default)]
struct Mesa {
    espera: VecDeque<(u64, u64, Vec<i16>)>,
    /// A fala em andamento, para a parcial.
    andando: Vec<i16>,
    acabou: bool,
}

#[derive(Default)]
struct Balcao {
    m: Mutex<Mesa>,
    c: Condvar,
}

fn ouvir(fila: &Fila, parar: &AtomicBool, parciais: bool, dica: &str, pedido: &Mutex<Option<Outras>>, aviso: &(dyn Fn(Dito) + Sync)) -> Result<(), String> {
    let motor = motor()?;
    let dica = trancar(&motor).dica(dica);
    aviso(Dito::Pronto);
    let b = Balcao::default();
    // Cortar não espera a transcrição: quem usa fica sabendo na hora que uma fala terminou.
    std::thread::scope(|s| {
        s.spawn(|| cortar(fila, parar, parciais, &b, aviso));
        let r = transcrever(&motor, parar, &dica, pedido, &b, aviso);
        parar.store(true, Ordering::Relaxed);
        r
    })
}

fn cortar(fila: &Fila, parar: &AtomicBool, parciais: bool, b: &Balcao, aviso: &(dyn Fn(Dito) + Sync)) {
    let mut c = Cortador::default();
    // Diferença entre a posição na fila e a contagem do cortador (áudio que se perdeu).
    let (mut recebidas, mut desvio) = (0u64, 0u64);
    while !parar.load(Ordering::Relaxed) {
        let (onde, novo, acabou) = fila.tirar(Duration::from_millis(100));
        desvio = desvio.max(onde.saturating_sub(recebidas));
        recebidas += novo.len() as u64;
        let mut prontos = c.por(&novo);
        if acabou {
            prontos.extend(c.acabar());
        }
        for t in prontos {
            let (de, ate) = (t.comeco_voz * QUADRO as u64 + desvio, t.fim_voz * QUADRO as u64 + desvio);
            aviso(Dito::Trecho { de, ate });
            if t.voz {
                trancar(&b.m).espera.push_back((de, ate, t.audio));
            } else {
                aviso(Dito::Texto { de, ate, texto: None });
            }
        }
        let mut fora = Vec::new();
        {
            let mut m = trancar(&b.m);
            while m.espera.len() > 1 && m.espera.iter().map(|x| x.2.len()).sum::<usize>() > ESPERA {
                fora.extend(m.espera.pop_front());
            }
            m.andando.clear();
            if parciais && !c.hesitou() {
                m.andando.extend_from_slice(c.andando().unwrap_or_default());
            }
            m.acabou = acabou;
            b.c.notify_all();
        }
        for (de, ate, a) in fora {
            aviso(Dito::Perdeu(a.len() as f32 / TAXA as f32));
            aviso(Dito::Texto { de, ate, texto: None });
        }
        if acabou {
            return;
        }
    }
}

fn transcrever(motor: &Mutex<Motor>, parar: &AtomicBool, dica: &[i32], pedido: &Mutex<Option<Outras>>, b: &Balcao, aviso: &dyn Fn(Dito)) -> Result<(), String> {
    let o = Opcoes { fios: fios(), contexto: None };
    let parou = || parar.load(Ordering::Relaxed);
    let (mut proxima, mut ultima) = (Instant::now(), String::new());
    // Sem folga para acompanhar a fala, as parciais só atrasariam mais o texto final.
    let mut folga = true;
    let mut ditas: VecDeque<(u64, Vec<i16>, String)> = VecDeque::new();
    while !parou() {
        let (pronta, andando, acabou) = {
            let m = trancar(&b.m);
            let mut m = if m.espera.is_empty() && !m.acabou {
                b.c.wait_timeout(m, Duration::from_millis(200)).unwrap_or_else(std::sync::PoisonError::into_inner).0
            } else {
                m
            };
            let quer = folga && m.espera.is_empty() && !m.andando.is_empty() && proxima <= Instant::now();
            (m.espera.pop_front(), quer.then(|| m.andando.clone()), m.acabou)
        };
        let i = Instant::now();
        if let Some((de, ate, a)) = pronta {
            // A fala que pediu alternativas já fez o que tinha de fazer.
            let sobra = || trancar(pedido).is_some_and(|p| p.descartar == Some(de));
            let t = if sobra() { None } else { trancar(motor).transcrever_com(&a, o, dica, Busca::Direta, &|| parou() || sobra())? };
            if parou() {
                return Ok(());
            }
            let texto = t.as_ref().and_then(aceitar);
            if t.is_some() {
                folga = i.elapsed().as_secs_f32() < 1.0 + a.len() as f32 / TAXA as f32 * 0.5;
            }
            if let Some(t) = &texto {
                ditas.push_back((de, a, t.clone()));
                if ditas.len() > LEMBRAR {
                    ditas.pop_front();
                }
            }
            aviso(Dito::Texto { de, ate, texto });
            ultima.clear();
            proxima = Instant::now();
        } else if let Some(p) = {
            let p = trancar(pedido).take();
            p
        } {
            let textos = match ditas.iter().find(|d| d.0 == p.de) {
                Some((_, a, t)) => outras(&mut trancar(motor), a, o, dica, t, &parou)?,
                None => Vec::new(),
            };
            aviso(Dito::Outras { de: p.de, textos });
        } else if acabou {
            aviso(Dito::Fim);
            return Ok(());
        } else if let Some(a) = andando {
            // Se a pessoa parou de falar, vale mais transcrever a frase toda.
            let desistir = || {
                parou() || b.m.try_lock().is_ok_and(|m| !m.espera.is_empty() || m.andando.is_empty())
            };
            let r = trancar(motor).transcrever_com(&a, o, dica, Busca::Direta, &desistir)?;
            // No máximo metade do tempo em parciais.
            proxima = Instant::now() + i.elapsed().max(Duration::from_millis(700));
            if let Some(t) = r.as_ref().and_then(aceitar)
                && t != ultima
            {
                aviso(Dito::Parcial(t.clone()));
                ultima = t;
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod testes {
    use super::*;

    /// Voz de mentira: um tom que sobe e desce 4 vezes por segundo.
    fn voz(s: f32, alto: f32) -> Vec<i16> {
        (0..(16_000.0 * s) as usize)
            .map(|i| {
                let t = i as f32 / 16_000.0;
                (alto * (0.55 + 0.45 * (t * 25.0).sin()) * (t * 1200.0).sin()) as i16
            })
            .collect()
    }
    fn quieto(s: f32) -> Vec<i16> {
        (0..(16_000.0 * s) as usize).map(|i| (i % 7) as i16 * 4).collect()
    }
    fn tudo(p: &[Vec<i16>]) -> Vec<Trecho> {
        let mut c = Cortador::default();
        let mut v: Vec<Trecho> = p.concat().chunks(123).flat_map(|b| c.por(b)).collect();
        v.extend(c.acabar());
        v.retain(|t| t.voz);
        v
    }

    #[test]
    fn separa_frases_pela_pausa() {
        let t = tudo(&[quieto(1.0), voz(2.0, 8000.0), quieto(1.0), voz(1.5, 8000.0), quieto(1.0)]);
        assert_eq!(t.len(), 2);
        let s = t[0].audio.len() as f32 / 16_000.0;
        assert!((2.2..3.2).contains(&s), "{s}");
        assert!((148..=152).contains(&t[0].fim_voz), "{}", t[0].fim_voz);
        assert!((49..=52).contains(&t[0].comeco_voz), "{}", t[0].comeco_voz);
        assert!((199..=202).contains(&t[1].comeco_voz), "{}", t[1].comeco_voz);
    }

    #[test]
    fn silencio_tom_e_estalo_nao_passam() {
        assert!(tudo(&[quieto(20.0)]).is_empty());
        let tom: Vec<i16> = (0..80_000).map(|i| (6000.0 * (i as f32 * 0.17).sin()) as i16).collect();
        assert!(tudo(&[quieto(1.0), tom, quieto(1.0)]).is_empty());
        assert!(tudo(&[quieto(1.0), voz(0.1, 9000.0), quieto(1.0)]).is_empty());
    }

    #[test]
    fn fala_sem_pausa_e_cortada_sem_perder_audio() {
        let t = tudo(&[quieto(1.0), voz(30.0, 8000.0), quieto(1.0)]);
        assert!(t.len() >= 3);
        assert!(t.iter().all(|x| x.audio.len() <= MAXIMO * QUADRO));
        let total: usize = t.iter().map(|x| x.audio.len()).sum();
        assert!(total >= 30 * 16_000, "{total}");
    }

    #[test]
    fn recusa_invencao_e_marca_de_som() {
        let t = |s: &str, sem_fala, certeza| aceitar(&Texto { texto: s.into(), sem_fala, certeza });
        assert_eq!(t(" Bom dia,  a todos. ", 0.1, -0.2).as_deref(), Some("Bom dia, a todos."));
        assert_eq!(t("[Música]", 0.1, -0.2), None);
        assert_eq!(t("♪ (aplausos) ♪", 0.1, -0.2), None);
        assert_eq!(t("Legendas pela comunidade Amara.org", 0.0, -0.1), None);
        assert_eq!(t("qualquer coisa", 0.1, -1.4), None);
        assert_eq!(t("qualquer coisa", 0.9, -0.7), None);
        assert_eq!(t("e aí e aí e aí e aí e aí", 0.1, -0.1), None);
        assert_eq!(t("não, não, isso não é meu", 0.1, -0.1).as_deref(), Some("não, não, isso não é meu"));
    }

    #[test]
    fn voz_sobre_ruido_ainda_passa() {
        // Chiado constante com a voz só 5 dB acima.
        let mut r = 7u32;
        let mut chiado = |p: Vec<i16>, a: f32| -> Vec<i16> {
            p.into_iter()
                .map(|x| {
                    r = r.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                    x.saturating_add(((r >> 16) as f32 / 32_768.0 * a - a) as i16)
                })
                .collect()
        };
        let com = chiado([quieto(1.0), voz(2.0, 6000.0), quieto(1.0)].concat(), 2400.0);
        assert_eq!(tudo(&[com]).len(), 1);
        assert!(tudo(&[chiado(vec![0; 320_000], 2400.0)]).is_empty());
    }

    #[test]
    fn sha256_do_windows() {
        let mut h = Sha::novo().unwrap();
        h.por(b"a").unwrap();
        h.por(b"bc").unwrap();
        assert_eq!(h.fim().unwrap(), "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
    }

    #[test]
    fn arquivo_errado_nao_abre() {
        let p = std::env::temp_dir().join(format!("voz-modelo-falso-{}", std::process::id()));
        std::fs::write(&p, b"isto nao e um modelo").unwrap();
        let r = conferir(&p);
        std::fs::remove_file(&p).unwrap();
        assert!(r.unwrap().is_none());
    }

    #[test]
    fn pouca_memoria_avisa() {
        assert!(cabe(4000, 8000).is_ok());
        assert!(cabe(200, 8000).unwrap_err().contains("200 MB"));
        assert!(cabe(4000, 900).is_err());
    }
}
