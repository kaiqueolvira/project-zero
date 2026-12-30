//! O receptor Miracast do Windows, numa thread só dele. Nada é ligado antes de `Ordem::Liga`,
//! que só sai do clique da pessoa.

use crate::video::{Quadro, Tocador};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel};
use std::time::Duration;
use windows::Foundation::TypedEventHandler;
use windows::Media::Miracast::*;
use windows::Win32::System::WinRT::{RO_INIT_MULTITHREADED, RoInitialize, RoUninitialize};
use windows::core::Error;

#[derive(Clone, PartialEq, Debug)]
pub enum Aviso {
    /// O que este PC suporta. `Err` = o motivo de não dar.
    Suporte(Result<(), String>),
    Preparando,
    /// Visível para outros aparelhos com este nome.
    Esperando(String),
    Pedido { nome: String, pin: String },
    Recebendo { nome: String },
    Saiu(String),
    Desligado,
    Erro(String),
}

pub enum Ordem {
    Liga,
    Desliga,
    /// Volume de 0 a 1.
    Som(f64),
    Fim,
    // Eventos do Windows, que voltam para esta thread.
    Conexao(MiracastReceiverConnection, String),
    Midia(MiracastReceiverConnection, windows::Media::Core::MediaSource),
    Caiu,
    Falhou(String),
}

pub fn motivo(e: &Error) -> String {
    match e.code().0 as u32 {
        0x8007_0005 => "O Windows negou o acesso ao receptor para programas instalados assim (código 0x80070005).".into(),
        0x8000_4005 => "O Windows não disse o motivo (código 0x80004005).".into(),
        c => format!("{} (código {c:#010x}).", e.message().trim_end_matches(['.', '\r', '\n'])),
    }
}

fn do_inicio(s: MiracastReceiverSessionStartStatus, extra: &str) -> Result<(), String> {
    match s {
        MiracastReceiverSessionStartStatus::Success => Ok(()),
        MiracastReceiverSessionStartStatus::MiracastNotSupported => Err("Este PC não recebe tela por Miracast.".into()),
        MiracastReceiverSessionStartStatus::AccessDenied => {
            Err("O Windows negou o acesso: ele pode exigir um aplicativo da loja para receber a tela.".into())
        }
        _ => Err(format!("O receptor não ligou{extra}.")),
    }
}

/// Lê o que o PC suporta, sem ligar nada.
pub fn suporte() -> Result<(), String> {
    let s = MiracastReceiver::new().and_then(|r| r.GetStatus()).map_err(|e| motivo(&e))?;
    let (w, l) = (s.WiFiStatus().map_err(|e| motivo(&e))?, s.ListeningStatus().map_err(|e| motivo(&e))?);
    situacao(w, l)
}
fn situacao(w: MiracastReceiverWiFiStatus, l: MiracastReceiverListeningStatus) -> Result<(), String> {
    if l == MiracastReceiverListeningStatus::DisabledByPolicy {
        return Err("Uma regra do administrador do PC desligou a recepção de tela.".into());
    }
    if w == MiracastReceiverWiFiStatus::MiracastNotSupported {
        return Err("O Wi-Fi deste PC não recebe Miracast, ou está desligado.".into());
    }
    Ok(())
}

/// Ajustes da pessoa, para devolver ao desligar.
struct Antes(MiracastReceiverSettings);

struct Sessao {
    r: MiracastReceiver,
    s: MiracastReceiverSession,
    antes: Option<Antes>,
}
impl Drop for Sessao {
    fn drop(&mut self) {
        let _ = self.s.Close();
        if let Some(Antes(a)) = self.antes.take() {
            let _ = self.r.DisconnectAllAndApplySettings(&a);
        }
    }
}

fn liga(ordens: &Sender<Ordem>) -> Result<(Sessao, String), String> {
    let ruim = |e: Error| motivo(&e);
    let r = MiracastReceiver::new().map_err(ruim)?;
    let antes = r.GetCurrentSettings().map_err(ruim)?;
    let novo = r.GetCurrentSettings().map_err(ruim)?;
    // PIN sempre, até de aparelho que já conectou antes.
    novo.SetAuthorizationMethod(MiracastReceiverAuthorizationMethod::PinDisplayRequired).map_err(ruim)?;
    novo.SetRequireAuthorizationFromKnownTransmitters(true).map_err(ruim)?;
    let a = r.DisconnectAllAndApplySettings(&novo).map_err(ruim)?;
    if a.Status().map_err(ruim)? != MiracastReceiverApplySettingsStatus::Success {
        let c = a.ExtendedError().map(|e| e.0 as u32).unwrap_or(0);
        return Err(format!("O Windows não aceitou exigir PIN (código {c:#010x}), então a recepção não foi ligada."));
    }
    let s = r.CreateSession(None).map_err(ruim)?;
    let sessao = Sessao { r, s, antes: Some(Antes(antes)) };
    let vale = sessao.r.GetCurrentSettings().map_err(ruim)?;
    if vale.AuthorizationMethod().map_err(ruim)? != MiracastReceiverAuthorizationMethod::PinDisplayRequired {
        return Err("O PIN obrigatório não ficou valendo, então a recepção não foi ligada.".into());
    }
    let _ = sessao.s.SetMaxSimultaneousConnections(1);
    let _ = sessao.s.SetAllowConnectionTakeover(false);
    let o = ordens.clone();
    sessao
        .s
        .ConnectionCreated(&TypedEventHandler::new(move |_, a: windows::core::Ref<MiracastReceiverConnectionCreatedEventArgs>| {
            if let Some(a) = a.as_ref() {
                let _ = o.send(Ordem::Conexao(a.Connection()?, a.Pin()?.to_string()));
            }
            Ok(())
        }))
        .map_err(ruim)?;
    let o = ordens.clone();
    sessao
        .s
        .MediaSourceCreated(&TypedEventHandler::new(move |_, a: windows::core::Ref<MiracastReceiverMediaSourceCreatedEventArgs>| {
            if let Some(a) = a.as_ref() {
                let _ = o.send(Ordem::Midia(a.Connection()?, a.MediaSource()?));
            }
            Ok(())
        }))
        .map_err(ruim)?;
    let o = ordens.clone();
    sessao
        .s
        .Disconnected(&TypedEventHandler::new(move |_, _| {
            let _ = o.send(Ordem::Caiu);
            Ok(())
        }))
        .map_err(ruim)?;
    let i = sessao.s.Start().map_err(ruim)?;
    let extra = i.ExtendedError().map(|e| format!(" (código {:#010x})", e.0 as u32)).unwrap_or_default();
    do_inicio(i.Status().map_err(ruim)?, &extra)?;
    let nome = vale.FriendlyName().map(|n| n.to_string()).unwrap_or_default();
    Ok((sessao, nome))
}

fn nome_de(c: &MiracastReceiverConnection) -> String {
    let n = c.Transmitter().and_then(|t| t.Name()).map(|n| n.to_string()).unwrap_or_default();
    limpa(&n)
}
/// O nome vem do outro aparelho: uma linha só, curta.
fn limpa(n: &str) -> String {
    let s: String = n.chars().filter(|c| !c.is_control()).take(60).collect();
    if s.trim().is_empty() { "Aparelho sem nome".into() } else { s.trim().into() }
}

static ACABOU: AtomicBool = AtomicBool::new(false);
/// Dá até 5 s para o Windows encerrar a sessão antes de o programa sair.
pub fn espera_fim() {
    for _ in 0..100 {
        if ACABOU.load(Ordering::Acquire) {
            return;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
}

pub fn comeca(avisa: impl Fn(Aviso) + Send + 'static, quadro: impl Fn(Quadro) + Send + Sync + Clone + 'static) -> Sender<Ordem> {
    let (tx, rx) = channel();
    let ordens = tx.clone();
    std::thread::spawn(move || {
        let com = unsafe { RoInitialize(RO_INIT_MULTITHREADED) }.is_ok();
        if crate::falso() {
            finge(&rx, &avisa, &quadro);
        } else {
            avisa(Aviso::Suporte(suporte()));
            trabalha(&ordens, &rx, &avisa, &quadro);
        }
        if com {
            unsafe { RoUninitialize() };
        }
        ACABOU.store(true, Ordering::Release);
    });
    tx
}

fn trabalha(ordens: &Sender<Ordem>, rx: &Receiver<Ordem>, avisa: &impl Fn(Aviso), quadro: &(impl Fn(Quadro) + Send + Sync + Clone + 'static)) {
    let mut sessao: Option<(Sessao, String)> = None;
    let mut conexao: Option<MiracastReceiverConnection> = None;
    let mut tocador: Option<Tocador> = None;
    let mut som = 1.;
    while let Ok(o) = rx.recv() {
        match o {
            Ordem::Liga if sessao.is_none() => {
                avisa(Aviso::Preparando);
                match liga(ordens) {
                    Ok((s, n)) => {
                        avisa(Aviso::Esperando(n.clone()));
                        sessao = Some((s, n));
                    }
                    Err(e) => avisa(Aviso::Erro(e)),
                }
            }
            Ordem::Liga => {}
            Ordem::Desliga => {
                tocador = None;
                if let Some(c) = conexao.take() {
                    let _ = c.Disconnect(MiracastReceiverDisconnectReason::DisconnectedByUser);
                }
                sessao = None;
                avisa(Aviso::Desligado);
            }
            Ordem::Som(v) => {
                som = v;
                if let Some(t) = &tocador {
                    t.som(v);
                }
            }
            // Um evento atrasado de uma sessão já desligada não vale nada.
            Ordem::Conexao(c, pin) => {
                if sessao.is_none() || conexao.is_some() || !pin_ok(&pin) {
                    let _ = c.Disconnect(MiracastReceiverDisconnectReason::ConnectionNotAccepted);
                    if sessao.is_some() && conexao.is_none() {
                        avisa(Aviso::Saiu("Um aparelho tentou conectar sem PIN e foi recusado.".into()));
                    }
                    continue;
                }
                avisa(Aviso::Pedido { nome: nome_de(&c), pin });
                conexao = Some(c);
            }
            Ordem::Midia(c, m) => {
                if sessao.is_none() || conexao.is_none() {
                    let _ = c.Disconnect(MiracastReceiverDisconnectReason::ConnectionNotAccepted);
                    continue;
                }
                let o = ordens.clone();
                match Tocador::novo(&m, quadro.clone(), move |e| drop(o.send(Ordem::Falhou(e)))) {
                    Ok(t) => {
                        t.som(som);
                        tocador = Some(t);
                        avisa(Aviso::Recebendo { nome: nome_de(&c) });
                    }
                    Err(e) => {
                        let _ = c.Disconnect(MiracastReceiverDisconnectReason::FailedToStartStreaming);
                        conexao = None;
                        avisa(Aviso::Saiu(format!("A imagem não pôde ser mostrada: {}", motivo(&e))));
                    }
                }
            }
            Ordem::Caiu | Ordem::Falhou(_) => {
                tocador = None;
                let havia = conexao.take();
                if let (Ordem::Falhou(e), Some(c)) = (&o, &havia) {
                    let _ = c.Disconnect(MiracastReceiverDisconnectReason::MediaDecodingError);
                    avisa(Aviso::Saiu(format!("A transmissão parou: {e}")));
                } else if havia.is_some() {
                    avisa(Aviso::Saiu("O aparelho desconectou.".into()));
                }
            }
            Ordem::Fim => break,
        }
    }
    drop(tocador);
    if let Some(c) = conexao {
        let _ = c.Disconnect(MiracastReceiverDisconnectReason::DisconnectedByUser);
    }
    drop(sessao);
}

fn pin_ok(p: &str) -> bool {
    p.len() >= 4 && p.chars().all(|c| c.is_ascii_digit())
}

/// No palco nada do Miracast é tocado: um aparelho de mentira percorre as telas.
fn finge(rx: &Receiver<Ordem>, avisa: &impl Fn(Aviso), quadro: &impl Fn(Quadro)) {
    let caso = std::env::var("TSF_FINGE").unwrap_or_default();
    avisa(Aviso::Suporte(if caso == "sem" { Err("O Wi-Fi deste PC não recebe Miracast, ou está desligado.".into()) } else { Ok(()) }));
    let mut passo = 0u32;
    let mut ligado = false;
    loop {
        match rx.recv_timeout(Duration::from_millis(100)) {
            Ok(Ordem::Liga) => {
                avisa(Aviso::Preparando);
                if caso == "nega" {
                    avisa(Aviso::Erro(do_inicio(MiracastReceiverSessionStartStatus::AccessDenied, "").unwrap_err()));
                    continue;
                }
                ligado = true;
                passo = 0;
                avisa(Aviso::Esperando("PC-DE-TESTE".into()));
            }
            Ok(Ordem::Desliga) => {
                ligado = false;
                avisa(Aviso::Desligado);
            }
            Ok(Ordem::Fim) | Err(RecvTimeoutError::Disconnected) => return,
            _ => {}
        }
        if !ligado || caso == "espera" {
            continue;
        }
        passo += 1;
        let nome = || "Celular de mentira".to_string();
        match passo {
            30 => avisa(Aviso::Pedido { nome: nome(), pin: "48213059".into() }),
            31.. if caso == "pin" => {}
            70 => avisa(Aviso::Recebendo { nome: nome() }),
            71.. => quadro(Quadro::de_mentira(passo)),
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn so_com_pin() {
        assert!(pin_ok("12345678") && pin_ok("0123"));
        for p in ["", "12", "abcd", "1234 "] {
            assert!(!pin_ok(p), "{p:?}");
        }
    }

    #[test]
    fn nome_de_fora_fica_curto() {
        assert_eq!(limpa("Celular\n<b>"), "Celular<b>");
        assert_eq!(limpa(" \0 "), "Aparelho sem nome");
        assert_eq!(limpa(&"x".repeat(500)).len(), 60);
    }

    #[test]
    fn motivos_claros() {
        assert!(do_inicio(MiracastReceiverSessionStartStatus::Success, "").is_ok());
        assert!(do_inicio(MiracastReceiverSessionStartStatus::AccessDenied, "").unwrap_err().contains("negou"));
        assert!(situacao(MiracastReceiverWiFiStatus::MiracastNotSupported, MiracastReceiverListeningStatus::NotListening).is_err());
        assert!(situacao(MiracastReceiverWiFiStatus::MiracastSupported, MiracastReceiverListeningStatus::DisabledByPolicy).is_err());
        assert!(situacao(MiracastReceiverWiFiStatus::MiracastSupported, MiracastReceiverListeningStatus::NotListening).is_ok());
    }

    /// O aparelho de mentira passa por todas as telas, na ordem.
    #[test]
    fn ordem_das_telas() {
        use std::sync::mpsc::channel;
        let (a, b) = channel();
        let (tx, rx) = channel();
        std::thread::spawn(move || finge(&rx, &|v| drop(a.send(v)), &|_| {}));
        assert_eq!(b.recv().unwrap(), Aviso::Suporte(Ok(())));
        assert!(b.recv_timeout(Duration::from_millis(400)).is_err(), "nada liga sozinho");
        tx.send(Ordem::Liga).ok().unwrap();
        assert_eq!(b.recv().unwrap(), Aviso::Preparando);
        assert!(matches!(b.recv().unwrap(), Aviso::Esperando(_)));
        assert!(matches!(b.recv().unwrap(), Aviso::Pedido { .. }));
        assert!(matches!(b.recv().unwrap(), Aviso::Recebendo { .. }));
        tx.send(Ordem::Desliga).ok().unwrap();
        assert_eq!(b.recv().unwrap(), Aviso::Desligado);
        tx.send(Ordem::Fim).ok().unwrap();
    }
}
