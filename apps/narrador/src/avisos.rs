//! Notificações do UI Automation: o canal que os programas novos usam para mandar anunciar algo.

use crate::motor::{Msg, enviar};
use windows::Win32::UI::Accessibility::*;
use windows::core::{BSTR, Interface, Ref, Result, implement};

#[implement(IUIAutomationNotificationEventHandler)]
struct Ouvinte(fn(String, bool));

/// Aviso que substitui os anteriores: só o mais novo interessa.
fn urgente(p: NotificationProcessing) -> bool {
    p == NotificationProcessing_ImportantMostRecent || p == NotificationProcessing_CurrentThenMostRecent || p == NotificationProcessing_ImportantAll
}

impl IUIAutomationNotificationEventHandler_Impl for Ouvinte_Impl {
    fn HandleNotificationEvent(&self, _: Ref<IUIAutomationElement>, _: NotificationKind, p: NotificationProcessing, texto: &BSTR, _: &BSTR) -> Result<()> {
        let t: String = texto.to_string().chars().take(2000).collect();
        if !t.trim().is_empty() {
            (self.0)(t, urgente(p));
        }
        Ok(())
    }
}

/// Fica ligado enquanto o valor existir.
pub struct Ouvindo(IUIAutomation5, IUIAutomationElement, IUIAutomationNotificationEventHandler);

impl Drop for Ouvindo {
    fn drop(&mut self) {
        let _ = unsafe { self.0.RemoveNotificationEventHandler(&self.1, &self.2) };
    }
}

fn ouvir_em(a: &IUIAutomation, e: IUIAutomationElement, f: fn(String, bool)) -> Result<Ouvindo> {
    let a: IUIAutomation5 = a.cast()?;
    let o: IUIAutomationNotificationEventHandler = Ouvinte(f).into();
    unsafe { a.AddNotificationEventHandler(&e, TreeScope_Subtree, None, &o)? };
    Ok(Ouvindo(a, e, o))
}

/// Todos os programas. Windows antigo não tem o canal: o Narrador segue sem ele.
pub fn ouvir(a: &IUIAutomation) -> Option<Ouvindo> {
    if crate::travado() {
        return None;
    }
    ouvir_em(a, unsafe { a.GetRootElement() }.ok()?, |t, u| enviar(Msg::Anuncio(t, u))).ok()
}

#[cfg(test)]
mod testes {
    use super::*;

    /// Só escuta uma janela criada aqui, fora da tela: nada dos programas da pessoa é ouvido.
    #[test]
    #[ignore = "usa o UI Automation do Windows em uma janela própria"]
    fn ouve_uma_janela_propria() {
        use std::sync::Mutex;
        use std::time::{Duration, Instant};
        use windows::Win32::System::Com::*;
        use windows::Win32::UI::WindowsAndMessaging::*;
        use windows::core::w;
        static OUVIDOS: Mutex<Vec<(String, bool)>> = Mutex::new(vec![]);
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || unsafe {
            let j = CreateWindowExW(WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW, w!("STATIC"), w!("Prova"), WS_POPUP, -30000, -30000, 200, 100, None, None, None, None).unwrap();
            let _ = ShowWindow(j, SW_SHOWNOACTIVATE);
            tx.send(j.0 as isize).unwrap();
            let mut m = MSG::default();
            while GetMessageW(&mut m, None, 0, 0).as_bool() {
                DispatchMessageW(&m);
            }
        });
        let j = windows::Win32::Foundation::HWND(rx.recv().unwrap() as *mut _);
        unsafe {
            let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
            let a: IUIAutomation = CoCreateInstance(&CUIAutomation8, None, CLSCTX_INPROC_SERVER).unwrap();
            let o = ouvir_em(&a, a.ElementFromHandle(j).unwrap(), |t, u| OUVIDOS.lock().unwrap().push((t, u))).unwrap();
            let p = UiaHostProviderFromHwnd(j).unwrap();
            UiaRaiseNotificationEvent(&p, NotificationKind_ActionCompleted, NotificationProcessing_ImportantMostRecent, &BSTR::from("Cópia pronta"), &BSTR::from("copia")).unwrap();
            let t = Instant::now();
            while OUVIDOS.lock().unwrap().is_empty() && t.elapsed() < Duration::from_secs(5) {
                std::thread::sleep(Duration::from_millis(20));
            }
            drop(o);
        }
        assert_eq!(*OUVIDOS.lock().unwrap(), [("Cópia pronta".to_string(), true)]);
    }
}
