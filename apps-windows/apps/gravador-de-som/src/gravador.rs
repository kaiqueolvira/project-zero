//! A gravação em si. O som vai direto do microfone para um WAV temporário no disco, então nada
//! cresce em memória e uma queda não perde o que já foi gravado. Ao parar, o temporário vira o
//! arquivo final no formato escolhido.

use std::collections::VecDeque;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};

use crate::formato::{Formato, Qualidade};
use crate::mic::{self, Captura, ErroMic, TAXA};
use crate::sistema::{erro_disco, mesmo_disco};
use crate::wav::{self, EscritorWav};
use crate::{biblioteca, editar};

/// Espaço que sempre sobra no disco.
const MARGEM: u64 = 64 << 20;
/// Barras do desenho ao vivo: uma a cada 50 ms, só o último minuto.
pub const POR_BARRA: u32 = TAXA / 20;
const BARRAS: usize = 1200;

/// O que é preciso para terminar a gravação depois de uma queda.
#[derive(Clone, Serialize, Deserialize, Debug)]
#[serde(default)]
pub struct Info {
    pub nome: String,
    pub formato: String,
    pub qualidade: i32,
    pub pasta: PathBuf,
    /// Segundos desde 1970.
    pub inicio: i64,
    /// Marcas, em segundos.
    pub marcas: Vec<f64>,
}

impl Default for Info {
    fn default() -> Self {
        Info { nome: "Gravação".into(), formato: "m4a".into(), qualidade: 0, pasta: PathBuf::new(), inicio: 0, marcas: Vec::new() }
    }
}

pub struct Pedido {
    pub mic: String,
    pub canais: u16,
    pub info: Info,
    /// Pasta onde ficam as gravações em andamento.
    pub raiz: PathBuf,
    pub espaco: fn(&Path) -> Option<u64>,
}

pub enum Ev {
    /// O microfone abriu.
    Comecou,
    NaoComecou(Falha),
    /// Parou de ouvir; falta passar para o formato final. O texto é o motivo, se não foi pedido.
    Parou(Option<String>),
    Progresso(f32),
    Salvo(Salvo),
    /// O som continua guardado e pode ser recuperado depois.
    NaoSalvo(String),
}

pub enum Falha {
    Mic(ErroMic),
    Outra(String),
}

pub struct Salvo {
    pub caminho: PathBuf,
    pub marcas: Vec<f64>,
}

enum Cmd {
    Pausar(bool),
    Marcar,
    Parar,
}

#[derive(Default)]
pub struct Vivo {
    pub quadros: u64,
    /// Maior valor desde a última leitura da interface, de 0 a 1.
    pub pico: f32,
    pub barras: VecDeque<(f32, f32)>,
    /// Quantas barras já existiram (as antigas somem).
    pub total_barras: u64,
    pub marcas: Vec<f64>,
    pub pausado: bool,
    /// Quadros seguidos de silêncio absoluto: sinal de microfone mudo ou bloqueado.
    pub zeros: u64,
}

pub struct Gravacao {
    cmd: Sender<Cmd>,
    vivo: Arc<Mutex<Vivo>>,
}

fn trava(v: &Mutex<Vivo>) -> MutexGuard<'_, Vivo> {
    v.lock().unwrap_or_else(|e| e.into_inner())
}

impl Gravacao {
    pub fn vivo(&self) -> MutexGuard<'_, Vivo> {
        trava(&self.vivo)
    }
    pub fn pausar(&self, sim: bool) {
        let _ = self.cmd.send(Cmd::Pausar(sim));
    }
    pub fn marcar(&self) {
        let _ = self.cmd.send(Cmd::Marcar);
    }
    pub fn parar(&self) {
        let _ = self.cmd.send(Cmd::Parar);
    }
}

pub fn comecar(p: Pedido, ev: impl Fn(Ev) + Send + 'static) -> Gravacao {
    let (cmd, rx) = channel();
    let vivo = Arc::new(Mutex::new(Vivo::default()));
    let v = vivo.clone();
    let r = std::thread::Builder::new().name("gravacao".into()).spawn(move || {
        crate::sistema::acordado(true);
        let dir = gravar(&p, rx, &v, &ev);
        crate::sistema::acordado(false);
        if let Some(dir) = dir {
            match finalizar(&dir, None, &|f| ev(Ev::Progresso(f))) {
                Ok(s) => ev(Ev::Salvo(s)),
                Err(e) => ev(Ev::NaoSalvo(e)),
            }
        }
    });
    if let Err(e) = r {
        eprintln!("sem thread para gravar: {e}");
    }
    Gravacao { cmd, vivo }
}

/// Junta o som que chega no arquivo e nos números que a tela mostra.
struct Nucleo<'a> {
    w: EscritorWav,
    canais: usize,
    vivo: &'a Mutex<Vivo>,
    barra: (f32, f32),
    na_barra: u32,
}

impl Nucleo<'_> {
    fn receber(&mut self, v: &[i16]) -> std::io::Result<()> {
        self.w.escrever(v)?;
        let mut vivo = trava(self.vivo);
        for q in v.chunks_exact(self.canais) {
            let (mut c, mut b) = (0i16, 0i16);
            for s in q {
                c = c.max(*s);
                b = b.min(*s);
            }
            vivo.zeros = if c == 0 && b == 0 { vivo.zeros + 1 } else { 0 };
            let (c, b) = (c as f32 / 32768.0, -(b as f32) / 32768.0);
            vivo.pico = vivo.pico.max(c).max(b);
            self.barra = (self.barra.0.max(c), self.barra.1.max(b));
            self.na_barra += 1;
            if self.na_barra >= POR_BARRA {
                vivo.barras.push_back(self.barra);
                vivo.total_barras += 1;
                if vivo.barras.len() > BARRAS {
                    vivo.barras.pop_front();
                }
                (self.barra, self.na_barra) = ((0.0, 0.0), 0);
            }
        }
        vivo.quadros = self.w.quadros();
        Ok(())
    }
}

fn gravar_info(dir: &Path, i: &Info) -> std::io::Result<()> {
    crate::sistema::gravar_inteiro(&dir.join("info.json"), &serde_json::to_vec(i)?)
}

/// Falta espaço para continuar e ainda conseguir salvar no fim?
fn sem_espaco(p: &Pedido, quadros: u64) -> bool {
    let f = Formato::de_ext(&p.info.formato).unwrap_or(Formato::M4a);
    let final_ = if f == Formato::Wav && mesmo_disco(&p.raiz, &p.info.pasta) { 0 } else { f.estimativa(Qualidade::de(p.info.qualidade), quadros, p.canais, TAXA) };
    (p.espaco)(&p.raiz).is_some_and(|n| n < MARGEM + if mesmo_disco(&p.raiz, &p.info.pasta) { final_ } else { 0 })
        || (p.espaco)(&p.info.pasta).is_some_and(|n| n < MARGEM + final_)
}

/// Grava até pedirem para parar ou algo dar errado. Devolve a pasta da gravação.
fn gravar(p: &Pedido, rx: Receiver<Cmd>, vivo: &Mutex<Vivo>, ev: &impl Fn(Ev)) -> Option<PathBuf> {
    if sem_espaco(p, 0) {
        ev(Ev::NaoComecou(Falha::Outra("O disco está quase cheio. Libere espaço antes de gravar.".into())));
        return None;
    }
    let dir = p.raiz.join(format!("{}-{}", chrono::Local::now().format("%Y%m%d-%H%M%S%3f"), std::process::id()));
    let mut info = p.info.clone();
    let preparo = crate::sistema::gravavel(&info.pasta).map_err(|e| format!("Não dá para gravar na pasta das gravações: {e}.")).and_then(|_| {
        let e = |e: std::io::Error| format!("Não deu para preparar a gravação: {}.", erro_disco(&e));
        std::fs::create_dir_all(&dir).map_err(e)?;
        gravar_info(&dir, &info).map_err(e)?;
        EscritorWav::criar(&dir.join("som.wav"), TAXA, p.canais).map_err(e)
    });
    let w = match preparo {
        Ok(w) => w,
        Err(e) => {
            descartar_vazia(&dir);
            ev(Ev::NaoComecou(Falha::Outra(e)));
            return None;
        }
    };
    let mut mic: Box<dyn Captura> = match mic::abrir(&p.mic, p.canais) {
        Ok(m) => m,
        Err(e) => {
            drop(w);
            descartar_vazia(&dir);
            ev(Ev::NaoComecou(Falha::Mic(e)));
            return None;
        }
    };
    ev(Ev::Comecou);

    let mut n = Nucleo { w, canais: p.canais as usize, vivo, barra: (0.0, 0.0), na_barra: 0 };
    let mut buf = Vec::new();
    let (mut pausado, mut conferi, mut gravei) = (false, Instant::now(), Instant::now());
    let motivo = loop {
        let cmd = match rx.recv_timeout(Duration::from_millis(15)) {
            Ok(c) => Some(c),
            Err(RecvTimeoutError::Timeout) => None,
            // A janela sumiu: guarda o que tem.
            Err(RecvTimeoutError::Disconnected) => Some(Cmd::Parar),
        };
        buf.clear();
        let lido = if pausado { Ok(()) } else { mic.ler(&mut buf) };
        if let Err(e) = n.receber(&buf) {
            break Some(format!("A gravação parou: {}. O que já foi gravado está guardado.", erro_disco(&e)));
        }
        if let Err(e) = lido {
            break Some(format!("{} O que já foi gravado está guardado.", e.texto()));
        }
        match cmd {
            Some(Cmd::Parar) => break None,
            Some(Cmd::Marcar) => {
                let t = n.w.quadros() as f64 / TAXA as f64;
                if info.marcas.last().is_none_or(|u| t - u > 0.05) {
                    info.marcas.push(t);
                    // Se falhar, a marca ainda vale: só não sobrevive a uma queda.
                    let _ = gravar_info(&dir, &info);
                    trava(vivo).marcas = info.marcas.clone();
                }
            }
            Some(Cmd::Pausar(sim)) if sim != pausado => {
                if let Err(e) = mic.pausar(sim) {
                    break Some(format!("{} O que já foi gravado está guardado.", e.texto()));
                }
                pausado = sim;
                let mut v = trava(vivo);
                (v.pausado, v.pico, v.zeros) = (sim, 0.0, 0);
            }
            _ => {}
        }
        if conferi.elapsed() > Duration::from_secs(2) {
            conferi = Instant::now();
            if sem_espaco(p, n.w.quadros()) {
                break Some("O disco está quase cheio, então a gravação parou. O que já foi gravado está guardado.".into());
            }
        }
        if gravei.elapsed() > Duration::from_secs(5) {
            gravei = Instant::now();
            let _ = n.w.sincronizar();
        }
    };
    drop(mic);
    let _ = gravar_info(&dir, &info);
    // Se o cabeçalho não couber no disco, `finalizar` conserta depois.
    let _ = n.w.finalizar();
    ev(Ev::Parou(motivo));
    Some(dir)
}

/// Apaga a pasta temporária de uma gravação que nem começou ou que já foi salva.
fn descartar_vazia(dir: &Path) {
    for f in ["som.wav", "info.json", "info.tmp"] {
        let _ = std::fs::remove_file(dir.join(f));
    }
    let _ = std::fs::remove_dir(dir);
}

fn ler_info(dir: &Path) -> Info {
    std::fs::read(dir.join("info.json")).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default()
}

/// Transforma o temporário no arquivo final. `pasta` troca o destino (ao recuperar). Se falhar,
/// o temporário fica onde está.
pub fn finalizar(dir: &Path, pasta: Option<&Path>, prog: &dyn Fn(f32)) -> Result<Salvo, String> {
    let info = ler_info(dir);
    let som = dir.join("som.wav");
    let (taxa, canais, quadros) = wav::reparar(&som).map_err(|e| erro_disco(&e))?.ok_or("o som temporário está danificado")?;
    if quadros == 0 {
        descartar_vazia(dir);
        return Err("não chegou nenhum som do microfone, então nada foi salvo".into());
    }
    let pasta = pasta.unwrap_or(&info.pasta);
    crate::sistema::gravavel(pasta)?;
    let f = Formato::de_ext(&info.formato).unwrap_or(Formato::M4a);
    let nome = biblioteca::limpar_nome(&info.nome).unwrap_or_else(|_| "Gravação".into());
    let caminho = if f == Formato::Wav {
        biblioteca::mover_para_livre(&som, pasta, &nome, "wav")?
    } else {
        let q = Qualidade::de(info.qualidade);
        let tmp = biblioteca::temporario(pasta, f.ext());
        let sempre = std::sync::atomic::AtomicBool::new(false);
        let r = editar::converter(&som, &[(0.0, f64::INFINITY)], &tmp, f, q, canais, prog, &sempre)
            .and_then(|_| biblioteca::mover_para_livre(&tmp, pasta, &nome, f.ext()));
        if r.is_err() {
            let _ = std::fs::remove_file(&tmp);
        }
        r?
    };
    descartar_vazia(dir);
    let dur = quadros as f64 / taxa as f64;
    Ok(Salvo { caminho, marcas: info.marcas.into_iter().filter(|m| *m <= dur).collect() })
}

// ---------------------------------------------------------------- recuperação

#[derive(Clone, Debug)]
pub struct Interrompida {
    pub dir: PathBuf,
    pub dur: f64,
    pub inicio: i64,
}

/// Gravações que não chegaram a ser salvas. As que outra cópia do app está gravando agora não
/// entram, e as vazias são limpas.
pub fn interrompidas(raiz: &Path) -> Vec<Interrompida> {
    let mut v: Vec<Interrompida> = std::fs::read_dir(raiz)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| {
            let dir = e.path();
            let (taxa, _, quadros) = wav::reparar(&dir.join("som.wav")).ok()??;
            if quadros == 0 {
                descartar_vazia(&dir);
                return None;
            }
            let inicio = ler_info(&dir).inicio;
            Some(Interrompida { dir, dur: quadros as f64 / taxa as f64, inicio })
        })
        .collect();
    v.sort_by_key(|i| i.inicio);
    v
}

/// Desiste de uma gravação interrompida: o som vai para a Lixeira, com um nome reconhecível.
pub fn desistir(dir: &Path) -> Result<(), String> {
    let info = ler_info(dir);
    let nome = biblioteca::limpar_nome(&format!("{} (não salva)", info.nome)).unwrap_or_else(|_| "Gravação (não salva)".into());
    let alvo = biblioteca::mover_para_livre(&dir.join("som.wav"), dir, &nome, "wav")?;
    if let Err(e) = crate::sistema::para_lixeira(&alvo) {
        let _ = crate::sistema::mover(&alvo, &dir.join("som.wav"));
        return Err(e);
    }
    descartar_vazia(dir);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dsp::tests::frequencia;
    use crate::fonte;

    fn pedido(d: &Path, mic: &str, f: Formato) -> Pedido {
        Pedido {
            mic: mic.into(),
            canais: 1,
            info: Info { formato: f.ext().into(), pasta: d.join("saida"), inicio: 1, ..Default::default() },
            raiz: d.join("andamento"),
            espaco: |_| Some(1 << 40),
        }
    }

    fn grava(p: Pedido, passos: impl FnOnce(&Gravacao, &Receiver<Ev>)) -> Vec<Ev> {
        let (tx, rx) = channel();
        let g = comecar(p, move |e| {
            let _ = tx.send(e);
        });
        passos(&g, &rx);
        rx.iter().filter(|e| !matches!(e, Ev::Progresso(_))).collect()
    }

    fn dorme(s: f64) {
        std::thread::sleep(Duration::from_secs_f64(s));
    }

    fn salvo(v: &[Ev]) -> &Salvo {
        v.iter().find_map(|e| if let Ev::Salvo(s) = e { Some(s) } else { None }).expect("não salvou")
    }

    fn le(p: &Path) -> (u32, Vec<crate::dsp::Quadro>) {
        let mut s = fonte::abrir(p).unwrap();
        let mut v = Vec::new();
        while s.ler(&mut v) {}
        assert!(!s.falhou());
        (s.taxa(), v)
    }

    fn vazia(p: &Path) -> bool {
        std::fs::read_dir(p).map_or(true, |mut d| d.next().is_none())
    }

    #[test]
    fn grava_com_pausa_e_marcas() {
        let d = crate::pasta_teste("pausa");
        let v = grava(pedido(&d, "falso:tom", Formato::Wav), |g, rx| {
            assert!(matches!(rx.recv(), Ok(Ev::Comecou)));
            dorme(0.6);
            g.marcar();
            dorme(0.2);
            g.pausar(true);
            dorme(0.1);
            let antes = g.vivo().quadros;
            assert!(g.vivo().pausado && g.vivo().pico == 0.0);
            dorme(0.8);
            assert_eq!(g.vivo().quadros, antes, "pausado não grava");
            g.pausar(false);
            dorme(0.5);
            g.marcar();
            assert!(g.vivo().pico > 0.4);
            dorme(0.1);
            g.parar();
        });
        let s = salvo(&v);
        let (taxa, q) = le(&s.caminho);
        let dur = q.len() as f64 / taxa as f64;
        assert!((1.2..2.0).contains(&dur), "durou {dur}: a pausa de 0,8 s não pode entrar");
        assert!((frequencia(&q, taxa) - 440.0).abs() < 1.0, "{}", frequencia(&q, taxa));
        assert_eq!(s.marcas.len(), 2);
        assert!((s.marcas[0] - 0.6).abs() < 0.25 && s.marcas[1] < dur && s.marcas[1] > s.marcas[0] + 0.4, "{:?}", s.marcas);
        assert!(vazia(&d.join("andamento")), "o temporário some depois de salvar");
        assert_eq!(s.caminho.file_name().unwrap(), "Gravação.wav");
    }

    #[test]
    fn microfone_bloqueado_ou_ausente_nao_deixa_rastro() {
        let d = crate::pasta_teste("bloq");
        let v = grava(pedido(&d, "falso:bloqueado", Formato::Wav), |_, _| {});
        assert!(matches!(v[..], [Ev::NaoComecou(Falha::Mic(ErroMic::Bloqueado))]));
        let v = grava(pedido(&d, "sumiu", Formato::Wav), |_, _| {});
        assert!(matches!(v[..], [Ev::NaoComecou(Falha::Mic(ErroMic::Ausente))]));
        assert!(vazia(&d.join("andamento")) && vazia(&d.join("saida")));
    }

    #[test]
    fn microfone_que_se_solta_salva_o_que_tem() {
        let d = crate::pasta_teste("solta");
        let v = grava(pedido(&d, "falso:removido", Formato::Wav), |_, _| {});
        assert!(v.iter().any(|e| matches!(e, Ev::Parou(Some(m)) if m.contains("desligado"))));
        let (t, q) = le(&salvo(&v).caminho);
        assert!((q.len() as f64 / t as f64 - 2.0).abs() < 0.3);
    }

    #[test]
    fn disco_cheio_avisa_antes_e_durante() {
        use std::sync::atomic::{AtomicU32, Ordering};
        let d = crate::pasta_teste("cheio");
        let mut p = pedido(&d, "falso:tom", Formato::Wav);
        p.espaco = |_| Some(1000);
        let v = grava(p, |_, _| {});
        assert!(matches!(&v[..], [Ev::NaoComecou(Falha::Outra(m))] if m.contains("disco")));
        // O disco enche no meio: para sozinho e salva.
        static VEZES: AtomicU32 = AtomicU32::new(0);
        let mut p = pedido(&d, "falso:tom", Formato::Wav);
        p.espaco = |_| Some(if VEZES.fetch_add(1, Ordering::Relaxed) < 2 { 1 << 40 } else { 1000 });
        let v = grava(p, |_, _| {});
        assert!(v.iter().any(|e| matches!(e, Ev::Parou(Some(m)) if m.contains("quase cheio"))));
        assert!(le(&salvo(&v).caminho).1.len() > 48000);
    }

    #[test]
    fn recupera_depois_de_uma_queda() {
        let d = crate::pasta_teste("queda");
        let raiz = d.join("andamento");
        let dir = raiz.join("x");
        std::fs::create_dir_all(&dir).unwrap();
        // O que uma queda deixa: cabeçalho aberto, marcas anotadas, nada no destino.
        let mut w = EscritorWav::criar(&dir.join("som.wav"), TAXA, 2).unwrap();
        let v: Vec<i16> = (0..TAXA as u64 * 3).flat_map(|n| [(mic::tom(n) * 32767.0) as i16; 2]).collect();
        w.escrever(&v).unwrap();
        gravar_info(&dir, &Info { pasta: d.join("disco-que-sumiu"), inicio: 5, marcas: vec![1.0, 2.5, 99.0], ..Default::default() }).unwrap();
        assert!(interrompidas(&raiz).is_empty(), "ainda aberta por quem grava: não é queda");
        drop(w);
        // Uma vazia é limpa sozinha.
        std::fs::create_dir_all(raiz.join("y")).unwrap();
        drop(EscritorWav::criar(&raiz.join("y/som.wav"), TAXA, 2).unwrap());
        let i = interrompidas(&raiz);
        assert_eq!(i.len(), 1);
        assert!((i[0].dur - 3.0).abs() < 1e-9 && i[0].inicio == 5);
        assert!(!raiz.join("y").exists());
        let s = finalizar(&i[0].dir, Some(&d.join("saida")), &|_| {}).unwrap();
        assert_eq!(s.caminho.extension().unwrap(), "m4a");
        assert_eq!(s.marcas, [1.0, 2.5]);
        let (t, q) = le(&s.caminho);
        assert!((q.len() as f64 / t as f64 - 3.0).abs() < 0.1);
        assert!((frequencia(&q[9600..q.len() - 9600], t) - 440.0).abs() < 2.0);
        assert!(interrompidas(&raiz).is_empty());
    }

    #[test]
    fn info_estragada_ainda_recupera_e_desistir_vai_para_a_lixeira() {
        let d = crate::pasta_teste("desiste");
        for (k, recupera) in [("a", true), ("b", false)] {
            let dir = d.join(k);
            std::fs::create_dir_all(&dir).unwrap();
            let mut w = EscritorWav::criar(&dir.join("som.wav"), TAXA, 1).unwrap();
            w.escrever(&[5; 48000]).unwrap();
            drop(w);
            std::fs::write(dir.join("info.json"), b"{lixo").unwrap();
            if recupera {
                assert!(finalizar(&dir, Some(&d.join("saida")), &|_| {}).unwrap().caminho.exists());
            } else {
                desistir(&dir).unwrap();
            }
            assert!(!dir.exists());
        }
        // Destino impossível: o temporário fica.
        let dir = d.join("c");
        std::fs::create_dir_all(&dir).unwrap();
        let mut w = EscritorWav::criar(&dir.join("som.wav"), TAXA, 1).unwrap();
        w.escrever(&[5; 48000]).unwrap();
        w.finalizar().unwrap();
        std::fs::write(d.join("arquivo"), b"").unwrap();
        assert!(finalizar(&dir, Some(&d.join("arquivo/dentro")), &|_| {}).is_err());
        assert!(dir.join("som.wav").exists());
    }
}
