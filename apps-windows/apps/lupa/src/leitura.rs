//! Leitura em voz alta: pega o texto do programa por UI Automation, divide em frases e
//! acompanha a palavra falada. Roda em uma thread própria.

use crate::motor::Ret;
use crate::tela::{Cmd as CmdTela, Motor, Origem};
use crate::uia;
use crate::voz::Voz;
use std::sync::atomic::Ordering::SeqCst;
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel};
use std::time::Duration;
use windows::Win32::Foundation::POINT;
use windows::Win32::System::Com::{COINIT_MULTITHREADED, CoInitializeEx};
use windows::Win32::UI::Accessibility::*;
use windows::Win32::UI::WindowsAndMessaging::GetCursorPos;

pub enum Cmd {
    /// Começa, pausa ou continua.
    Alternar,
    De(i32, i32),
    Anterior,
    Proxima,
    Parar,
    Ajustar { voz: String, velocidade: i32, realcar: bool },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Estado {
    Parada,
    Lendo,
    Pausada,
}

const MAX_LETRAS: i32 = 400_000;
const MAX_ELEMENTOS: usize = 400;

/// Divide em frases: (começo, fim) em letras. Quebra em fim de linha dupla e em . ! ? … seguidos
/// de espaço; abreviações curtas ("Sr.", "Dra.", "etc.") e números ("3.5") não quebram.
pub fn frases(t: &str) -> Vec<(usize, usize)> {
    let c: Vec<char> = t.chars().collect();
    let mut v = Vec::new();
    let mut ini = 0;
    let mut i = 0;
    let fecha = |a: usize, b: usize, v: &mut Vec<(usize, usize)>| {
        let a2 = (a..b).find(|k| !c[*k].is_whitespace()).unwrap_or(b);
        let b2 = (a2..b).rev().find(|k| !c[*k].is_whitespace()).map_or(a2, |k| k + 1);
        // Só pontuação não é frase.
        if c[a2..b2].iter().any(|x| x.is_alphanumeric()) {
            v.push((a2, b2));
        }
    };
    while i < c.len() {
        let quebra = match c[i] {
            '\n' | '\r' | '\u{2029}' => true,
            '.' | '!' | '?' | '…' => {
                let mut j = i + 1;
                while j < c.len() && matches!(c[j], '.' | '!' | '?' | '…' | '"' | '”' | '’' | ')' | ']') {
                    j += 1;
                }
                let palavra: String =
                    c[ini..i].iter().rev().take_while(|x| x.is_alphanumeric()).collect::<Vec<_>>().into_iter().rev().collect();
                let abrev = c[i] == '.'
                    && matches!(palavra.to_lowercase().as_str(), "sr" | "sra" | "dr" | "dra" | "prof" | "av" | "ex" | "pág" | "art" | "nº" | "tel" | "etc")
                    && c.get(j + 1).is_some_and(|p| !p.is_uppercase() || palavra.len() < 5);
                let sim = (j >= c.len() || c[j].is_whitespace()) && !abrev;
                if sim {
                    i = j - 1;
                }
                sim
            }
            _ => false,
        };
        i += 1;
        if quebra {
            fecha(ini, i, &mut v);
            ini = i;
        }
    }
    fecha(ini, c.len(), &mut v);
    v
}

/// Quantas "letras" do UIA há antes da posição `n`: "\r\n" conta como uma só.
pub fn unidades(t: &str, n: usize) -> i32 {
    let mut ant = ' ';
    t.chars().take(n).filter(|c| !(std::mem::replace(&mut ant, *c) == '\r' && *c == '\n')).count() as i32
}

/// Posição em UTF-16 (como o SAPI conta) para posição em letras.
pub fn letras(t: &str, utf16: usize) -> usize {
    let mut n = 0;
    t.chars()
        .take_while(|c| {
            n += c.len_utf16();
            n <= utf16
        })
        .count()
}

struct Trecho {
    texto: String,
    /// Lugar na tela, quando o programa só diz o nome de cada elemento.
    lugar: Option<Ret>,
    inicio: usize,
}

#[derive(Default)]
struct Texto {
    trechos: Vec<Trecho>,
    /// Texto corrido e a faixa do UIA onde ele começa.
    corrido: Option<(String, IUIAutomationTextRange)>,
}

fn de_texto(t: String, faixa: Option<IUIAutomationTextRange>) -> Texto {
    let trechos = frases(&t)
        .into_iter()
        .map(|(a, b)| Trecho { texto: t.chars().skip(a).take(b - a).collect::<String>().replace(['\r', '\n'], " "), lugar: None, inicio: a })
        .collect();
    Texto { trechos, corrido: faixa.map(|f| (t, f)) }
}

/// Texto do controle, de `r` até o fim do documento.
unsafe fn ate_o_fim(p: &IUIAutomationTextPattern, r: &IUIAutomationTextRange, unidade: TextUnit) -> Option<Texto> {
    unsafe {
        let f = r.Clone().ok()?;
        // Começa na palavra (ponto) ou na frase/linha (cursor) inteira.
        let _ = f.ExpandToEnclosingUnit(unidade);
        let doc = p.DocumentRange().ok()?;
        f.MoveEndpointByRange(TextPatternRangeEndpoint_End, &doc, TextPatternRangeEndpoint_End).ok()?;
        let t = f.GetText(MAX_LETRAS).ok()?.to_string();
        let t = de_texto(t, Some(f));
        (!t.trechos.is_empty()).then_some(t)
    }
}

/// Sem texto corrido: os nomes dos elementos, a partir deste, na ordem da janela.
unsafe fn elementos(a: &IUIAutomation, e: &IUIAutomationElement) -> Option<Texto> {
    unsafe {
        let w = a.ContentViewWalker().ok()?;
        let mut v = Vec::new();
        let mut atual = Some(e.clone());
        let mut vistos = 0;
        while let Some(x) = atual.take() {
            vistos += 1;
            if v.len() >= MAX_ELEMENTOS || vistos > 4 * MAX_ELEMENTOS {
                break;
            }
            let nome = x.CurrentName().map(|n| n.to_string()).unwrap_or_default();
            let fora = x.CurrentIsOffscreen().is_ok_and(|b| b.as_bool());
            if !nome.trim().is_empty() && !fora && v.last().is_none_or(|t: &Trecho| t.texto != nome) {
                v.push(Trecho { texto: nome, lugar: x.CurrentBoundingRectangle().ok().map(uia::ret), inicio: 0 });
            }
            // Próximo em ordem: filho, irmão, irmão de um ancestral.
            if let Ok(f) = w.GetFirstChildElement(&x) {
                atual = Some(f);
                continue;
            }
            let mut sobe = x;
            loop {
                if let Ok(i) = w.GetNextSiblingElement(&sobe) {
                    atual = Some(i);
                    break;
                }
                match w.GetParentElement(&sobe) {
                    // Não sai da janela para o resto da área de trabalho.
                    Ok(p) if p.CurrentControlType().is_ok_and(|t| t != UIA_WindowControlTypeId) => sobe = p,
                    _ => break,
                }
            }
        }
        (!v.is_empty()).then_some(Texto { trechos: v, corrido: None })
    }
}

unsafe fn do_ponto(a: &IUIAutomation, p: POINT) -> Option<Texto> {
    unsafe {
        let e = a.ElementFromPoint(p).ok()?;
        let w = a.ControlViewWalker().ok()?;
        let mut x = Some(e.clone());
        for _ in 0..8 {
            let Some(y) = x else { break };
            if let Ok(tp) = y.GetCurrentPatternAs::<IUIAutomationTextPattern>(UIA_TextPatternId) {
                if let Some(t) = tp.RangeFromPoint(p).ok().and_then(|r| ate_o_fim(&tp, &r, TextUnit_Word)) {
                    return Some(t);
                }
            }
            x = w.GetParentElement(&y).ok();
        }
        elementos(a, &e)
    }
}

/// De onde começar com o atalho: do cursor de texto; sem ele, do ponteiro.
unsafe fn do_cursor(a: &IUIAutomation) -> Option<Texto> {
    unsafe {
        if let Some((p, r)) = uia::faixa_do_cursor(a) {
            if let Some(t) = ate_o_fim(&p, &r, TextUnit_Line) {
                return Some(t);
            }
        }
        let mut p = POINT::default();
        GetCursorPos(&mut p).ok()?;
        do_ponto(a, p)
    }
}

struct Leitor {
    uia: Option<IUIAutomation>,
    voz: Voz,
    texto: Texto,
    atual: usize,
    estado: Estado,
    /// Faixa da frase falada, para achar a palavra na tela.
    frase: Option<IUIAutomationTextRange>,
    realcar: bool,
    marcada: Option<(usize, usize)>,
    motor: Motor,
}

impl Leitor {
    fn carregar(&mut self, ponto: Option<(i32, i32)>) {
        self.texto = if fluent::em_teste() {
            de_texto("Este é um texto de exemplo. A Lupa lê uma frase por vez. Com H ela volta, e com K avança!".into(), None)
        } else {
            let Some(a) = &self.uia else { return };
            unsafe {
                match ponto {
                    Some((x, y)) => do_ponto(a, POINT { x, y }),
                    None => do_cursor(a),
                }
            }
            .unwrap_or_default()
        };
        self.atual = 0;
        if self.texto.trechos.is_empty() {
            crate::falhou("não achei texto para ler aí".into());
            self.parar();
        } else {
            self.falar();
        }
    }

    fn falar(&mut self) {
        let Some(t) = self.texto.trechos.get(self.atual) else { return self.parar() };
        self.frase = None;
        self.marcada = None;
        if let Some((corrido, base)) = &self.texto.corrido {
            unsafe {
                let ini = unidades(corrido, t.inicio);
                let tam = unidades(corrido, t.inicio + t.texto.chars().count()) - ini;
                self.frase = base.Clone().ok().filter(|f| {
                    f.MoveEndpointByRange(TextPatternRangeEndpoint_End, base, TextPatternRangeEndpoint_Start).is_ok()
                        && f.MoveEndpointByUnit(TextPatternRangeEndpoint_End, TextUnit_Character, ini + tam).is_ok()
                        && f.MoveEndpointByUnit(TextPatternRangeEndpoint_Start, TextUnit_Character, ini).is_ok()
                });
                if let Some(f) = &self.frase {
                    let _ = f.ScrollIntoView(false);
                }
            }
        }
        if let Some(r) = t.lugar {
            self.marcar(vec![r]);
        }
        let texto = t.texto.clone();
        if let Err(e) = self.voz.falar(&texto) {
            crate::falhou(format!("a voz não falou: {}", e.message()));
            return self.parar();
        }
        self.mudar(Estado::Lendo, texto);
    }

    fn marcar(&self, r: Vec<Ret>) {
        if let Some(p) = r.first() {
            self.motor.enviar(CmdTela::Alvo(Origem::Leitura, *p));
        }
        self.motor.enviar(CmdTela::Realce(if self.realcar { r } else { Vec::new() }));
    }

    fn mudar(&mut self, e: Estado, texto: String) {
        self.estado = e;
        crate::gancho::LENDO.store(e == Estado::Lendo, SeqCst);
        let _ = slint::invoke_from_event_loop(move || crate::leitura_mudou(e, texto));
    }

    fn parar(&mut self) {
        self.voz.calar();
        self.motor.enviar(CmdTela::Realce(Vec::new()));
        if self.estado != Estado::Parada {
            self.mudar(Estado::Parada, String::new());
        }
    }

    fn frase_atual(&self) -> String {
        self.texto.trechos.get(self.atual).map(|t| t.texto.clone()).unwrap_or_default()
    }

    fn acompanhar(&mut self) {
        match self.voz.palavra() {
            None => {
                self.atual += 1;
                self.falar();
            }
            Some(p) if self.marcada != Some(p) && p.1 > 0 => {
                self.marcada = Some(p);
                let (Some(f), Some(t)) = (&self.frase, self.texto.trechos.get(self.atual)) else { return };
                let a = letras(&t.texto, p.0) as i32;
                let b = letras(&t.texto, p.0 + p.1) as i32;
                let r = unsafe {
                    f.Clone().ok().filter(|w| {
                        w.MoveEndpointByRange(TextPatternRangeEndpoint_End, f, TextPatternRangeEndpoint_Start).is_ok()
                            && w.MoveEndpointByUnit(TextPatternRangeEndpoint_End, TextUnit_Character, b).is_ok()
                            && w.MoveEndpointByUnit(TextPatternRangeEndpoint_Start, TextUnit_Character, a).is_ok()
                    })
                };
                if let Some(r) = r {
                    self.marcar(uia::retangulos(&r));
                }
            }
            _ => {}
        }
    }

    fn comando(&mut self, c: Cmd) {
        match c {
            Cmd::Alternar => match self.estado {
                Estado::Parada => self.carregar(None),
                Estado::Lendo => {
                    self.voz.pausar(true);
                    self.mudar(Estado::Pausada, self.frase_atual());
                }
                Estado::Pausada => {
                    self.voz.pausar(false);
                    self.mudar(Estado::Lendo, self.frase_atual());
                }
            },
            Cmd::De(x, y) => self.carregar(Some((x, y))),
            Cmd::Anterior if self.estado == Estado::Parada => self.carregar(None),
            Cmd::Proxima if self.estado == Estado::Parada => self.carregar(None),
            Cmd::Anterior => {
                self.atual = self.atual.saturating_sub(1);
                self.falar();
            }
            Cmd::Proxima => {
                self.atual += 1;
                self.falar();
            }
            Cmd::Parar => self.parar(),
            Cmd::Ajustar { voz, velocidade, realcar } => {
                self.realcar = realcar;
                if let Err(e) = self.voz.ajustar(&voz, velocidade) {
                    crate::falhou(format!("não usei a voz escolhida: {}", e.message()));
                }
            }
        }
    }
}

fn rodar(rx: Receiver<Cmd>, motor: Motor) {
    unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
    }
    let voz = match Voz::nova() {
        Ok(v) => v,
        Err(e) => {
            crate::falhou(format!("o Windows não tem voz para ler: {}", e.message()));
            return;
        }
    };
    let mut l = Leitor {
        uia: if fluent::em_teste() { None } else { uia::nova().ok() },
        voz,
        texto: Texto::default(),
        atual: 0,
        estado: Estado::Parada,
        frase: None,
        realcar: true,
        marcada: None,
        motor,
    };
    loop {
        let c = if l.estado == Estado::Lendo {
            match rx.recv_timeout(Duration::from_millis(40)) {
                Ok(c) => Some(c),
                Err(RecvTimeoutError::Timeout) => None,
                Err(_) => break,
            }
        } else {
            match rx.recv() {
                Ok(c) => Some(c),
                Err(_) => break,
            }
        };
        match c {
            Some(c) => l.comando(c),
            None => l.acompanhar(),
        }
    }
    l.voz.calar();
}

pub fn comecar(motor: Motor) -> Sender<Cmd> {
    let (tx, rx) = channel();
    std::thread::spawn(move || rodar(rx, motor));
    tx
}

#[cfg(test)]
mod testes {
    use super::*;

    fn f(t: &str) -> Vec<String> {
        frases(t).into_iter().map(|(a, b)| t.chars().skip(a).take(b - a).collect()).collect()
    }

    #[test]
    fn separa_frases() {
        assert_eq!(f("Oi. Tudo bem? Sim!"), ["Oi.", "Tudo bem?", "Sim!"]);
        assert_eq!(f("Título\r\nTexto aqui.\n\nOutro"), ["Título", "Texto aqui.", "Outro"]);
        assert_eq!(f("Custa 3.5 reais. Ok"), ["Custa 3.5 reais.", "Ok"]);
        assert_eq!(f("O Sr. João chegou. Fim"), ["O Sr. João chegou.", "Fim"]);
        assert_eq!(f("Sério?! \"Sim.\" Foi."), ["Sério?!", "\"Sim.\"", "Foi."]);
    }

    #[test]
    fn vazio_ou_so_pontuacao() {
        assert!(f("").is_empty());
        assert!(f(" ... \n --- ").is_empty());
    }

    #[test]
    fn quebra_de_linha_conta_uma_vez() {
        assert_eq!(unidades("a\r\nb", 3), 2);
        assert_eq!(unidades("a\r\nb", 4), 3);
        assert_eq!(unidades("a\nb", 2), 2);
    }

    #[test]
    fn utf16_para_letras() {
        // O emoji ocupa duas posições no UTF-16.
        assert_eq!(letras("a😀bc", 3), 2);
        assert_eq!(letras("ação", 3), 3);
    }
}
