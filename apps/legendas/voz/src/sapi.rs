//! Reconhecedor de fala do Windows, **local**: SAPI 5 no próprio processo, com os modelos
//! instalados no computador. Nada passa por serviço online.
//!
//! Há duas famílias de reconhecedor: a clássica (`Speech`) e a OneCore (`Speech_OneCore`),
//! cada uma com seu próprio `SpInprocRecognizer`; as interfaces são as mesmas.

use crate::fluxo::{Fila, Fluxo, TAXA};
use crate::gramatica::{Gramatica, No};
use std::collections::HashMap;
use std::sync::Arc;
use std::sync::mpsc::{Receiver, Sender, TryRecvError, channel};
use std::time::{Duration, Instant};
use windows::Win32::Media::Audio::{WAVE_FORMAT_PCM, WAVEFORMATEX};
use windows::Win32::Media::Speech::*;
use windows::Win32::System::Com::{
    CLSCTX_INPROC_SERVER, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx, CoTaskMemFree, CoUninitialize, IStream,
};
use windows::Win32::System::Registry::*;
use windows::core::{GUID, HSTRING, Interface, PCWSTR, PWSTR, Result, w};

const SPDFID_WAVE: GUID = GUID::from_u128(0xc31adbae_527f_4ff5_a230_f62bb61ff70c);
const SEM_TEXTO: PCWSTR = PCWSTR::null();

// As classes OneCore não estão nos metadados do windows-rs (são do sapi_onecore.dll).
const ONECORE_RECONHECEDOR: GUID = GUID::from_u128(0x8a44ffb7_8140_432f_bec5_1b5ff725bac8);
const ONECORE_TOKEN: GUID = GUID::from_u128(0x9ff65b15_f7b4_4858_bfe6_db2083dedf68);
const ONECORE_FLUXO: GUID = GUID::from_u128(0x0dd1b55e_2eb8_42e2_b8d0_f11594a29477);

/// Um reconhecedor instalado no Windows.
#[derive(Clone, Debug, PartialEq)]
pub struct Reconhecedor {
    /// Caminho completo do token no registro.
    pub id: String,
    pub nome: String,
    /// Identificador de idioma do Windows (0x416 = português do Brasil).
    pub idioma: u16,
    pub onecore: bool,
    /// O próprio reconhecedor declara que sabe ditado livre.
    pub ditado: bool,
}

impl Reconhecedor {
    pub fn idioma_nome(&self) -> String {
        nome_idioma(self.idioma)
    }
}

pub fn nome_idioma(lang: u16) -> String {
    use windows::Win32::Globalization::{GetLocaleInfoW, LOCALE_SLOCALIZEDDISPLAYNAME};
    let mut b = [0u16; 128];
    let n = unsafe { GetLocaleInfoW(lang as u32, LOCALE_SLOCALIZEDDISPLAYNAME, Some(&mut b)) };
    if n > 1 { String::from_utf16_lossy(&b[..n as usize - 1]) } else { format!("Idioma {lang:#x}") }
}

fn texto_registro(chave: &str, valor: &str) -> Option<String> {
    let mut b = [0u16; 512];
    let mut tam = (b.len() * 2) as u32;
    let r = unsafe {
        RegGetValueW(
            HKEY_LOCAL_MACHINE,
            &HSTRING::from(chave),
            &HSTRING::from(valor),
            RRF_RT_REG_SZ,
            None,
            Some(b.as_mut_ptr() as *mut _),
            Some(&mut tam),
        )
    };
    r.is_ok().then(|| String::from_utf16_lossy(&b[..(tam as usize / 2).saturating_sub(1)]))
}

/// Lê do registro os reconhecedores instalados (só leitura).
pub fn reconhecedores() -> Vec<Reconhecedor> {
    let mut v = Vec::new();
    for (familia, onecore) in [("Speech_OneCore", true), ("Speech", false)] {
        let base = format!(r"SOFTWARE\Microsoft\{familia}\Recognizers\Tokens");
        let mut chave = HKEY::default();
        if unsafe { RegOpenKeyExW(HKEY_LOCAL_MACHINE, &HSTRING::from(&base), None, KEY_READ, &mut chave) }.is_err() {
            continue;
        }
        for i in 0.. {
            let mut b = [0u16; 256];
            let mut n = b.len() as u32;
            if unsafe { RegEnumKeyExW(chave, i, Some(PWSTR(b.as_mut_ptr())), &mut n, None, None, None, None) }.is_err() {
                break;
            }
            let nome = String::from_utf16_lossy(&b[..n as usize]);
            let atributos = format!(r"{base}\{nome}\Attributes");
            let idioma = texto_registro(&atributos, "Language")
                .and_then(|l| u16::from_str_radix(l.split(';').next()?, 16).ok())
                .unwrap_or(0);
            v.push(Reconhecedor {
                id: format!(r"HKEY_LOCAL_MACHINE\{base}\{nome}"),
                nome: texto_registro(&format!(r"{base}\{nome}"), "").unwrap_or(nome),
                idioma,
                onecore,
                ditado: texto_registro(&atributos, "Dictation").is_some(),
            });
        }
        unsafe {
            let _ = RegCloseKey(chave);
        }
    }
    v
}

pub fn formato() -> WAVEFORMATEX {
    WAVEFORMATEX {
        wFormatTag: WAVE_FORMAT_PCM as u16,
        nChannels: 1,
        nSamplesPerSec: TAXA,
        nAvgBytesPerSec: TAXA * 2,
        nBlockAlign: 2,
        wBitsPerSample: 16,
        cbSize: 0,
    }
}

/// O que o reconhecedor deve entender.
#[derive(Clone, Debug, PartialEq)]
pub enum Modo {
    Ditado,
    Comandos(Gramatica),
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Frase {
    pub texto: String,
    /// Nome da regra de entrada (vazio no ditado).
    pub regra: String,
    /// Confiança do motor, 0 a 1.
    pub confianca: f32,
    /// Menor confiança entre as palavras.
    pub pior_palavra: f32,
    /// Faixa que o SAPI dá: -1 baixa, 0 normal, 1 alta.
    pub faixa: i8,
    /// Quanto da fala ouvida está dentro das palavras da frase, 0 a 1. Baixo quer dizer que a
    /// frase é só um pedaço de uma conversa.
    pub cobertura: f32,
    /// Onde a fala começa e termina, em amostras desde o começo da fila.
    pub de: u64,
    pub ate: u64,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Evento {
    /// Motor carregado e ouvindo.
    Pronto,
    /// Começou a ouvir voz.
    Voz,
    Parcial(String),
    Final(Frase),
    /// O motor ouviu, mas não reconheceu.
    Rejeitado(Frase),
    /// O áudio acabou.
    Fim,
    Erro(String),
}

enum Pedido {
    Modo(Modo),
    Parar,
}

/// Reconhecimento em andamento, numa thread só dele. Ao soltar, para e fecha o áudio.
pub struct Sessao {
    pedidos: Sender<Pedido>,
    pub fila: Arc<Fila>,
    thread: Option<std::thread::JoinHandle<()>>,
}

impl Sessao {
    pub fn abrir(rec: Reconhecedor, modo: Modo, aviso: impl Fn(Evento) + Send + 'static) -> Self {
        let (tx, rx) = channel();
        let fila = Fila::nova();
        let f = fila.clone();
        let thread = std::thread::spawn(move || {
            if let Err(e) = rodar(&rec, modo, f.clone(), rx, &aviso) {
                f.fechar();
                aviso(Evento::Erro(e));
            }
        });
        Self { pedidos: tx, fila, thread: Some(thread) }
    }

    /// Troca a gramática (ou passa para ditado) sem parar de ouvir.
    pub fn trocar(&self, modo: Modo) {
        let _ = self.pedidos.send(Pedido::Modo(modo));
    }
}

impl Drop for Sessao {
    fn drop(&mut self) {
        let _ = self.pedidos.send(Pedido::Parar);
        self.fila.fechar();
        if let Some(t) = self.thread.take() {
            let _ = t.join();
        }
    }
}

struct Com;
impl Com {
    fn novo() -> Result<Self> {
        unsafe { CoInitializeEx(None, COINIT_MULTITHREADED).ok()? };
        Ok(Self)
    }
}
impl Drop for Com {
    fn drop(&mut self) {
        unsafe { CoUninitialize() };
    }
}

fn criar<T: Interface>(id: &GUID) -> Result<T> {
    unsafe { CoCreateInstance(id, None, CLSCTX_INPROC_SERVER) }
}

fn token(id: &str, onecore: bool) -> Result<ISpObjectToken> {
    let t: ISpObjectToken = criar(if onecore { &ONECORE_TOKEN } else { &SpObjectToken })?;
    unsafe { t.SetId(SEM_TEXTO, &HSTRING::from(id), false)? };
    Ok(t)
}

const fn interesse(e: SPEVENTENUM) -> u64 {
    // As duas marcas fixas que o SAPI exige (SPFEI_FLAGCHECK).
    (1 << e.0) | (1 << 30) | (1 << 33)
}

fn passo<T>(onde: &str, r: Result<T>) -> std::result::Result<T, String> {
    // Só para a prova: mostra onde o motor demora.
    if std::env::var_os("VOZ_PASSOS").is_some() {
        eprintln!("    . {onde}");
    }
    r.map_err(|e| format!("{onde}: {} ({:#010x})", e.message().trim(), e.code().0))
}

fn rodar(
    rec: &Reconhecedor,
    modo: Modo,
    fila: Arc<Fila>,
    pedidos: Receiver<Pedido>,
    aviso: &dyn Fn(Evento),
) -> std::result::Result<(), String> {
    let _com = passo("COM", Com::novo())?;
    unsafe {
        let motor: ISpRecognizer = passo(
            "criar o reconhecedor",
            criar(if rec.onecore { &ONECORE_RECONHECEDOR } else { &SpInprocRecognizer }),
        )?;
        passo("escolher o idioma", motor.SetRecognizer(&passo("abrir o idioma", token(&rec.id, rec.onecore))?))?;
        // Sem adaptação: o reconhecedor não aprende com o que ouve nem grava nada disso.
        for p in [w!("AdaptationOn"), w!("PersistedBackgroundAdaptation"), w!("PersistedLanguageModelAdaptation")] {
            let _ = motor.SetPropertyNum(p, 0);
        }
        let base: IStream = Fluxo(fila.clone()).into();
        let fluxo: ISpStream = passo("criar o fluxo", criar(if rec.onecore { &ONECORE_FLUXO } else { &SpStream }))?;
        passo("ligar o fluxo", fluxo.SetBaseStream(&base, &SPDFID_WAVE, &formato()))?;
        passo("ligar o áudio", motor.SetInput(&fluxo, true))?;
        let ctx = passo("abrir o contexto", motor.CreateRecoContext())?;
        passo("ligar os avisos", ctx.SetNotifyWin32Event())?;
        let tudo = interesse(SPEI_RECOGNITION)
            | interesse(SPEI_HYPOTHESIS)
            | interesse(SPEI_FALSE_RECOGNITION)
            | interesse(SPEI_SOUND_START)
            | interesse(SPEI_END_SR_STREAM);
        passo("escolher os avisos", ctx.SetInterest(tudo, tudo))?;
        let gram = passo("criar a gramática", ctx.CreateGrammar(1))?;
        ligar_modo(&gram, &modo, None, rec.idioma)?;
        passo("começar a ouvir", motor.SetRecoState(SPRST_ACTIVE))?;
        aviso(Evento::Pronto);

        let mut atual = modo;
        let mut acabou: Option<Instant> = None;
        loop {
            // O motor nem sempre avisa o fim de um fluxo próprio: um segundo depois do último
            // pedaço lido, sem nada novo, acabou.
            if fila.acabou() {
                if acabou.get_or_insert_with(Instant::now).elapsed() > Duration::from_secs(1) {
                    let _ = motor.SetRecoState(SPRST_INACTIVE);
                    aviso(Evento::Fim);
                    return Ok(());
                }
            }
            loop {
                match pedidos.try_recv() {
                    Ok(Pedido::Modo(novo)) => {
                        ligar_modo(&gram, &novo, Some(&atual), rec.idioma)?;
                        atual = novo;
                    }
                    Ok(Pedido::Parar) | Err(TryRecvError::Disconnected) => {
                        fila.fechar();
                        let _ = motor.SetRecoState(SPRST_INACTIVE);
                        return Ok(());
                    }
                    Err(TryRecvError::Empty) => break,
                }
            }
            let _ = ctx.WaitForNotifyEvent(40);
            loop {
                let mut e = SPEVENT::default();
                let mut n = 0;
                if ctx.GetEvents(1, &mut e, &mut n).is_err() || n == 0 {
                    break;
                }
                acabou = None;
                let qual = SPEVENTENUM(e._bitfield & 0xFFFF);
                let tipo = SPEVENTLPARAMTYPE(e._bitfield >> 16);
                let resultado = (tipo == SPET_LPARAM_IS_OBJECT && e.lParam.0 != 0)
                    .then(|| ISpRecoResult::from_raw(e.lParam.0 as *mut _));
                match (qual, resultado) {
                    (SPEI_HYPOTHESIS, Some(r)) => {
                        let f = ler_frase(&r, &fila);
                        if !f.texto.is_empty() {
                            aviso(Evento::Parcial(f.texto));
                        }
                    }
                    (SPEI_RECOGNITION, Some(r)) => aviso(Evento::Final(ler_frase(&r, &fila))),
                    (SPEI_FALSE_RECOGNITION, Some(r)) => aviso(Evento::Rejeitado(ler_frase(&r, &fila))),
                    (SPEI_SOUND_START, _) => aviso(Evento::Voz),
                    (SPEI_END_SR_STREAM, _) => {
                        aviso(Evento::Fim);
                        return Ok(());
                    }
                    _ => {}
                }
            }
        }
    }
}

unsafe fn ler_frase(r: &ISpRecoResult, fila: &Fila) -> Frase {
    let mut f = Frase { pior_palavra: 1.0, faixa: -1, cobertura: 1.0, ..Default::default() };
    let mut palavras = Vec::new();
    unsafe {
        let mut p = PWSTR::null();
        if r.GetText(u32::MAX, u32::MAX, true, &mut p, None).is_ok() && !p.is_null() {
            f.texto = p.to_string().unwrap_or_default();
            CoTaskMemFree(Some(p.0 as *const _));
        }
        if let Ok(p) = r.GetPhrase() {
            let b = &(*p).Base;
            f.confianca = b.Rule.SREngineConfidence;
            f.faixa = b.Rule.Confidence;
            if !b.Rule.pszName.is_null() {
                f.regra = b.Rule.pszName.to_string().unwrap_or_default();
            }
            for i in 0..b.Rule.ulCountOfElements as usize {
                let e = &*b.pElements.add(i);
                f.pior_palavra = f.pior_palavra.min(e.SREngineConfidence);
                let ini = b.ullAudioStreamPosition + e.ulAudioStreamOffset as u64;
                palavras.push((ini, ini + e.ulAudioSizeBytes as u64));
            }
            CoTaskMemFree(Some(p as *const _));
        }
    }
    if std::env::var_os("VOZ_PASSOS").is_some() {
        eprintln!("    . {} {palavras:?}", f.texto);
    }
    f.cobertura = fila.cobertura(&palavras);
    f.de = palavras.iter().map(|p| p.0 / 2).min().unwrap_or(0);
    f.ate = palavras.iter().map(|p| p.1 / 2).max().unwrap_or(0);
    f
}

fn ligar_modo(
    g: &ISpRecoGrammar,
    novo: &Modo,
    velho: Option<&Modo>,
    idioma: u16,
) -> std::result::Result<(), String> {
    unsafe {
        match velho {
            Some(Modo::Ditado) => {
                let _ = g.SetDictationState(SPRS_INACTIVE);
                let _ = g.UnloadDictation();
            }
            Some(Modo::Comandos(_)) => {
                let _ = g.SetRuleState(SEM_TEXTO, std::ptr::null_mut(), SPRS_INACTIVE);
            }
            None => {}
        }
        match novo {
            Modo::Ditado => {
                passo("carregar o ditado", g.LoadDictation(SEM_TEXTO, SPLO_STATIC))?;
                passo("ligar o ditado", g.SetDictationState(SPRS_ACTIVE))
            }
            Modo::Comandos(c) => {
                c.conferir()?;
                passo("limpar a gramática", g.ResetGrammar(idioma))?;
                montar(g, c)?;
                passo("fechar a gramática", g.Commit(0))?;
                passo("ligar os comandos", g.SetRuleState(SEM_TEXTO, std::ptr::null_mut(), SPRS_ACTIVE))
            }
        }
    }
}

struct Montador<'a> {
    g: &'a ISpRecoGrammar,
    regras: HashMap<&'a str, SPSTATEHANDLE>,
}

unsafe fn montar(g: &ISpRecoGrammar, c: &Gramatica) -> std::result::Result<(), String> {
    let mut m = Montador { g, regras: HashMap::new() };
    unsafe {
        for (i, r) in c.regras.iter().enumerate() {
            let marcas = SPRAF_Dynamic.0 | if r.entrada { SPRAF_TopLevel.0 | SPRAF_Active.0 } else { 0 };
            let mut s = SPSTATEHANDLE::default();
            passo("criar regra", g.GetRule(&HSTRING::from(&r.nome), i as u32 + 1, marcas as u32, true, &mut s))?;
            m.regras.insert(&r.nome, s);
        }
        for r in &c.regras {
            let inicio = m.regras[r.nome.as_str()];
            // Estado final do SAPI é o ponteiro nulo.
            passo(&format!("regra {}", r.nome), m.no(&r.corpo, inicio, SPSTATEHANDLE::default()))?;
        }
    }
    Ok(())
}

impl Montador<'_> {
    unsafe fn estado(&self, de: SPSTATEHANDLE) -> Result<SPSTATEHANDLE> {
        let mut s = SPSTATEHANDLE::default();
        unsafe { self.g.CreateNewState(de, &mut s)? };
        Ok(s)
    }

    unsafe fn vazio(&self, de: SPSTATEHANDLE, ate: SPSTATEHANDLE) -> Result<()> {
        unsafe { self.g.AddWordTransition(de, ate, SEM_TEXTO, SEM_TEXTO, SPWT_LEXICAL, 1.0, std::ptr::null()) }
    }

    unsafe fn no(&self, n: &No, de: SPSTATEHANDLE, ate: SPSTATEHANDLE) -> Result<()> {
        unsafe {
            match n {
                No::Texto(s) => {
                    self.g.AddWordTransition(de, ate, &HSTRING::from(s.trim()), w!(" "), SPWT_LEXICAL, 1.0, std::ptr::null())
                }
                No::Regra(r) => self.g.AddRuleTransition(de, ate, self.regras[r.as_str()], 1.0, std::ptr::null()),
                No::Um(v) => v.iter().try_for_each(|x| self.no(x, de, ate)),
                No::Seq(v) => {
                    let mut aqui = de;
                    for (i, x) in v.iter().enumerate() {
                        let prox = if i + 1 == v.len() { ate } else { self.estado(de)? };
                        self.no(x, aqui, prox)?;
                        aqui = prox;
                    }
                    Ok(())
                }
                No::Talvez(x) => {
                    self.no(x, de, ate)?;
                    self.vazio(de, ate)
                }
                No::Repete(x) => {
                    let (a, b) = (self.estado(de)?, self.estado(de)?);
                    self.vazio(de, a)?;
                    self.no(x, a, b)?;
                    self.vazio(b, a)?;
                    self.vazio(b, ate)
                }
            }
        }
    }
}

/// Sintetiza `frase` num arquivo WAV de 16 kHz mono (nunca na caixa de som). Só para medir o
/// reconhecedor sem microfone.
pub fn sintetizar(voz: &str, frase: &str, arquivo: &std::path::Path, ritmo: i32) -> std::result::Result<(), String> {
    let _com = passo("COM", Com::novo())?;
    unsafe {
        let v: ISpVoice = passo("voz", criar(&SpVoice))?;
        let s: ISpStream = passo("fluxo", criar(&SpStream))?;
        passo(
            "arquivo",
            s.BindToFile(&HSTRING::from(arquivo.as_os_str()), SPFM_CREATE_ALWAYS, Some(&SPDFID_WAVE), Some(&formato()), 0),
        )?;
        passo("saída", v.SetOutput(&s, false))?;
        passo("escolher voz", v.SetVoice(&passo("token da voz", token(voz, false))?))?;
        let _ = v.SetRate(ritmo);
        passo("falar", v.Speak(&HSTRING::from(frase), SPF_DEFAULT.0 as u32, None))?;
        passo("fechar", s.Close())
    }
}
