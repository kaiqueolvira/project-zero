//! Alarmes e temporizadores como notificação do Windows (toast), como no Relógio original.
//!
//! O app não é empacotado, então registra um AppUserModelID próprio em
//! `HKCU\Software\Classes\AppUserModelId\AppsLimpos.Relogio` (nome e ícone que aparecem no
//! toast). Os botões chegam pelo evento `Activated` do próprio toast: o processo está vivo na
//! bandeja, então não é preciso registrar ativador COM. Nada sai do computador.
//!
//! Som: o toast vai mudo (`<audio silent="true"/>`) e o Relógio continua tocando o som
//! escolhido no alarme, em loop, até Soneca/Ignorar. O áudio do próprio toast só aceita os
//! sons de sistema (`ms-winsoundevent:`), não os arquivos que o usuário escolheu.

use std::sync::Mutex;

use windows::core::{Interface, HSTRING, IInspectable};
use windows::Data::Xml::Dom::XmlDocument;
use windows::Foundation::TypedEventHandler;
use windows::UI::Notifications::{
    NotificationSetting, ToastActivatedEventArgs, ToastDismissalReason, ToastDismissedEventArgs, ToastFailedEventArgs,
    ToastNotification, ToastNotificationManager, ToastNotifier,
};
use windows::Win32::System::Registry::{RegCloseKey, RegCreateKeyExW, RegSetValueExW, HKEY, HKEY_CURRENT_USER, KEY_SET_VALUE, REG_OPTION_NON_VOLATILE, REG_SZ};
use windows::Win32::UI::Shell::{SHQueryUserNotificationState, QUNS_ACCEPTS_NOTIFICATIONS};

pub const AUMID: &str = "AppsLimpos.Relogio";
const TAG: &str = "toque";
const GRUPO: &str = "relogio";
const ICONE_PNG: &[u8] = include_bytes!("../../../assets/icons/relogio.png");

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Evento {
    /// Clicou no corpo do toast: abrir a janela.
    Abrir,
    Soneca,
    Ignorar,
    /// O toast não pôde ser mostrado ou sumiu sozinho: usar a janela por cima.
    Falhou,
}

/// Eventos pendentes, com o número do toast que os gerou (descarta os de toasts antigos).
static FILA: Mutex<Vec<(u32, Evento)>> = Mutex::new(Vec::new());

/// Toast em exibição. Guardá-lo mantém vivos os manipuladores de evento.
pub struct Ativo {
    id: u32,
    notifier: ToastNotifier,
    toast: ToastNotification,
}

fn grava_sz(k: HKEY, nome: &str, valor: &str) {
    let wide: Vec<u16> = valor.encode_utf16().chain(Some(0)).collect();
    let bytes = unsafe { std::slice::from_raw_parts(wide.as_ptr() as *const u8, wide.len() * 2) };
    unsafe {
        let _ = RegSetValueExW(k, &HSTRING::from(nome), None, REG_SZ, Some(bytes));
    }
}

/// Registra o AppUserModelID (nome "Relógio" + ícone). Pode ser chamado a cada início.
pub fn registrar() {
    // Em teste, nada no registro.
    if cfg!(test) || fluent::em_teste() {
        return;
    }
    let png = fluent::data_dir("relogio").join("relogio.png");
    if std::fs::read(&png).map(|b| b != ICONE_PNG).unwrap_or(true) {
        let _ = std::fs::write(&png, ICONE_PNG);
    }
    let caminho = HSTRING::from(format!(r"Software\Classes\AppUserModelId\{AUMID}"));
    let mut k = HKEY::default();
    let ok = unsafe {
        RegCreateKeyExW(HKEY_CURRENT_USER, &caminho, None, None, REG_OPTION_NON_VOLATILE, KEY_SET_VALUE, None, &mut k, None)
            .is_ok()
    };
    if ok {
        grava_sz(k, "DisplayName", "Relógio");
        grava_sz(k, "IconUri", &png.display().to_string());
        grava_sz(k, "IconBackgroundColor", "0");
        unsafe {
            let _ = RegCloseKey(k);
        }
    }
}

fn esc(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;").replace('\'', "&apos;")
}

fn xml(titulo: &str, corpo: &str, soneca: bool) -> String {
    let mut acoes = String::new();
    if soneca {
        acoes += r#"<action content="Soneca" arguments="soneca" activationType="foreground"/>"#;
    }
    acoes += r#"<action content="Ignorar" arguments="ignorar" activationType="foreground"/>"#;
    format!(
        r#"<toast scenario="alarm" launch="abrir" activationType="foreground"><visual><binding template="ToastGeneric"><text>{}</text><text>{}</text></binding></visual><audio silent="true"/><actions>{acoes}</actions></toast>"#,
        esc(titulo),
        esc(corpo)
    )
}

fn empurra(id: u32, e: Evento) {
    if let Ok(mut f) = FILA.lock() {
        f.push((id, e));
    }
}

/// Mostra o toast. `None` = não deu (API falhou, notificações desligadas ou o Windows não
/// está aceitando notificações agora: modo foco/não incomodar, tela cheia, apresentação).
pub fn mostrar(titulo: &str, corpo: &str, soneca: bool) -> Option<Ativo> {
    // Em teste, nenhum aviso do Windows: a janela mostra o toque.
    if cfg!(test) || fluent::em_teste() {
        return None;
    }
    static PROXIMO: Mutex<u32> = Mutex::new(0);
    // Modo foco / tela cheia / apresentação: a janela por cima é mais garantida.
    let estado = unsafe { SHQueryUserNotificationState() }.ok()?;
    if estado != QUNS_ACCEPTS_NOTIFICATIONS {
        return None;
    }
    let notifier = ToastNotificationManager::CreateToastNotifierWithId(&HSTRING::from(AUMID)).ok()?;
    if notifier.Setting().ok()? != NotificationSetting::Enabled {
        return None;
    }
    let doc = XmlDocument::new().ok()?;
    doc.LoadXml(&HSTRING::from(xml(titulo, corpo, soneca))).ok()?;
    let toast = ToastNotification::CreateToastNotification(&doc).ok()?;
    let _ = toast.SetTag(&HSTRING::from(TAG));
    let _ = toast.SetGroup(&HSTRING::from(GRUPO));
    // Um toque antigo que tenha ficado na central de notificações não serve mais.
    remover_historico();

    let id = {
        let mut p = PROXIMO.lock().ok()?;
        *p += 1;
        *p
    };
    toast
        .Activated(&TypedEventHandler::<ToastNotification, IInspectable>::new(move |_, args| {
            let arg = args
                .as_ref()
                .and_then(|a| a.cast::<ToastActivatedEventArgs>().ok())
                .and_then(|a| a.Arguments().ok())
                .map(|h| h.to_string())
                .unwrap_or_default();
            empurra(
                id,
                match arg.as_str() {
                    "soneca" => Evento::Soneca,
                    "ignorar" => Evento::Ignorar,
                    _ => Evento::Abrir,
                },
            );
            Ok(())
        }))
        .ok()?;
    toast
        .Dismissed(&TypedEventHandler::<ToastNotification, ToastDismissedEventArgs>::new(move |_, args| {
            match args.as_ref().and_then(|a| a.Reason().ok()) {
                // Fechou no X: igual a "Ignorar", como no Relógio do Windows.
                Some(ToastDismissalReason::UserCanceled) => empurra(id, Evento::Ignorar),
                // Sumiu sem resposta: o alarme continua tocando, então mostra a janela.
                Some(ToastDismissalReason::TimedOut) => empurra(id, Evento::Falhou),
                // ApplicationHidden: fomos nós que escondemos.
                _ => {}
            }
            Ok(())
        }))
        .ok()?;
    toast
        .Failed(&TypedEventHandler::<ToastNotification, ToastFailedEventArgs>::new(move |_, _| {
            empurra(id, Evento::Falhou);
            Ok(())
        }))
        .ok()?;
    notifier.Show(&toast).ok()?;
    Some(Ativo { id, notifier, toast })
}

impl Ativo {
    /// Eventos deste toast desde a última chamada.
    pub fn eventos(&self) -> Vec<Evento> {
        let Ok(mut f) = FILA.lock() else { return vec![] };
        let todos = std::mem::take(&mut *f);
        todos.into_iter().filter(|(id, _)| *id == self.id).map(|(_, e)| e).collect()
    }

    /// Tira o toast da tela e da central de notificações.
    pub fn esconder(self) {
        let _ = self.notifier.Hide(&self.toast);
        remover_historico();
    }
}

fn remover_historico() {
    if let Ok(h) = ToastNotificationManager::History() {
        let _ = h.RemoveGroupedTagWithId(&HSTRING::from(TAG), &HSTRING::from(GRUPO), &HSTRING::from(AUMID));
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn xml_valido_e_escapado() {
        let x = xml("Acordar & <já>", "Alarme · 07:00", true);
        assert!(x.contains("Acordar &amp; &lt;já&gt;"));
        assert!(x.contains(r#"arguments="soneca""#));
        let doc = XmlDocument::new().unwrap();
        doc.LoadXml(&HSTRING::from(x)).unwrap();
        let x = xml("Temporizador", "5 min", false);
        assert!(!x.contains("soneca"));
    }
}
