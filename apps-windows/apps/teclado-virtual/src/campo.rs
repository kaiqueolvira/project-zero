//! Pergunta à Automação de Interface (UI Automation) se o campo com foco é de senha. Roda numa
//! linha própria, com limite de tempo, porque o outro programa pode demorar a responder.
//! Só o tipo do campo é lido; o conteúdo, nunca.

use crate::previsao::{Campo, Resposta};
use std::sync::mpsc::{Sender, channel};
use windows::Win32::System::Com::{CLSCTX_INPROC_SERVER, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx};
use windows::Win32::UI::Accessibility::*;
use windows::Win32::UI::WindowsAndMessaging::{GetClassNameW, GetForegroundWindow};
use windows::core::Interface;

/// Terminais não dizem quando pedem senha (sudo, ssh...): ficam sempre na dúvida.
const TERMINAIS: [&str; 7] =
    ["ConsoleWindowClass", "CASCADIA_HOSTING_WINDOW_CLASS", "PseudoConsoleWindow", "mintty", "PuTTY", "VirtualConsoleClass", "Alacritty"];

/// Decide pelo que o Windows informa do elemento. Na dúvida, dúvida.
pub fn classificar(classe_janela: &str, senha: bool, editavel: bool, nome: &str) -> Campo {
    let n = nome.to_lowercase();
    let secreto = ["senha", "password", "passcode", "pin", "cvv", "cvc", "código de segurança", "cartão", "card number", "token"];
    let palavra = |s: &str| {
        n.split(|c: char| !c.is_alphanumeric()).collect::<Vec<_>>().join(" ").split(' ').any(|p| p == s) || (s.len() > 5 && n.contains(s))
    };
    if senha || secreto.iter().any(|s| palavra(s)) {
        return Campo::Senha;
    }
    if !editavel || TERMINAIS.contains(&classe_janela) || n.contains("terminal") || n.contains("console") {
        return Campo::Duvida;
    }
    Campo::Texto
}

fn classe_da_frente() -> String {
    let mut b = [0u16; 128];
    let n = unsafe { GetClassNameW(GetForegroundWindow(), &mut b) };
    String::from_utf16_lossy(&b[..n.max(0) as usize])
}

fn perguntar(a: &IUIAutomation) -> windows::core::Result<(IUIAutomationElement, Campo)> {
    unsafe {
        let e = a.GetFocusedElement()?;
        let senha = e.CurrentIsPassword()?.as_bool();
        let tipo = e.CurrentControlType()?;
        let editavel = tipo == UIA_EditControlTypeId || tipo == UIA_DocumentControlTypeId || tipo == UIA_ComboBoxControlTypeId;
        let nome = e.CurrentName().map(|n| n.to_string()).unwrap_or_default();
        let c = classificar(&classe_da_frente(), senha, editavel, &nome);
        Ok((e, c))
    }
}

/// Liga a linha de perguntas. Cada número mandado volta em `responder` (fora da tela).
pub fn ligar(responder: impl Fn(Resposta) + Send + 'static) -> Sender<u64> {
    let (tx, rx) = channel::<u64>();
    std::thread::spawn(move || {
        if fluent::em_teste() {
            // Sem olhar para os programas do dono: campo de mentira.
            let campo = match std::env::var("TECLADO_CAMPO").as_deref() {
                Ok("senha") => Campo::Senha,
                Ok("duvida") => Campo::Duvida,
                _ => Campo::Texto,
            };
            for seq in rx {
                responder(Resposta { seq, campo, alvo: 1 });
            }
            return;
        }
        let auto: Option<IUIAutomation> = unsafe {
            let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
            CoCreateInstance(&CUIAutomation8, None, CLSCTX_INPROC_SERVER).ok()
        };
        if let Some(a2) = auto.as_ref().and_then(|a| a.cast::<IUIAutomation2>().ok()) {
            unsafe {
                let _ = a2.SetConnectionTimeout(400);
                let _ = a2.SetTransactionTimeout(400);
            }
        }
        let (mut ultimo, mut alvo): (Option<IUIAutomationElement>, u64) = (None, 0);
        for seq in rx {
            let r = auto.as_ref().and_then(|a| Some((a, perguntar(a).ok()?)));
            let campo = match r {
                Some((a, (e, campo))) => {
                    let mesmo = ultimo.as_ref().is_some_and(|u| unsafe { a.CompareElements(u, &e) }.is_ok_and(|b| b.as_bool()));
                    if !mesmo {
                        alvo += 1;
                        ultimo = Some(e);
                    }
                    campo
                }
                None => {
                    alvo += 1;
                    ultimo = None;
                    Campo::Duvida
                }
            };
            responder(Resposta { seq, campo, alvo });
        }
    });
    tx
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn senha_duvida_e_texto() {
        assert_eq!(classificar("Notepad", false, true, "Editor de texto"), Campo::Texto);
        assert_eq!(classificar("Chrome_WidgetWin_1", true, true, ""), Campo::Senha);
        assert_eq!(classificar("Chrome_WidgetWin_1", false, true, "Digite sua senha"), Campo::Senha);
        assert_eq!(classificar("x", false, true, "PIN:"), Campo::Senha);
        assert_eq!(classificar("x", false, true, "Opinião"), Campo::Texto);
        assert_eq!(classificar("x", false, false, "Botão"), Campo::Duvida);
        assert_eq!(classificar("ConsoleWindowClass", false, true, ""), Campo::Duvida);
        assert_eq!(classificar("Chrome_WidgetWin_1", false, true, "Terminal 1, bash"), Campo::Duvida);
    }
}
