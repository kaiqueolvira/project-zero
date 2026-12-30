//! De onde vêm os cliques. O gancho WH_MOUSE_LL fica numa linha só dele, que anota o evento
//! numa fila e volta na hora: o mouse da pessoa não espera por nada. Não há gancho de teclado.
//! `Gancho` sai do sistema ao ser solto (`Drop`), na pausa, na parada ou no fim do programa.

use crate::gesto::{Botao, Cru, Oque};
use crate::motor::Msg;
use std::cell::RefCell;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::mpsc::{SyncSender, channel};
use std::thread::JoinHandle;
use std::time::Instant;
use windows::Win32::Foundation::{LPARAM, LRESULT, WPARAM};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Threading::GetCurrentThreadId;
use windows::Win32::UI::WindowsAndMessaging::*;

/// Relógio que só anda para a frente, em milissegundos.
pub fn agora() -> u64 {
    static BASE: OnceLock<Instant> = OnceLock::new();
    BASE.get_or_init(Instant::now).elapsed().as_millis() as u64
}

/// Eventos que não couberam na fila (nunca se espera por espaço dentro do gancho).
pub static PERDIDOS: AtomicU32 = AtomicU32::new(0);

thread_local! {
    static FILA: RefCell<Option<SyncSender<Msg>>> = const { RefCell::new(None) };
}

/// O que interessa numa mensagem do mouse. Movimento não interessa.
fn traduz(m: u32, dado: u32) -> Option<Oque> {
    let delta = (dado >> 16) as u16 as i16 as i32;
    Some(match m {
        WM_LBUTTONDOWN => Oque::Desce(Botao::Esquerdo),
        WM_LBUTTONUP => Oque::Sobe(Botao::Esquerdo),
        WM_RBUTTONDOWN => Oque::Desce(Botao::Direito),
        WM_RBUTTONUP => Oque::Sobe(Botao::Direito),
        WM_MBUTTONDOWN => Oque::Desce(Botao::Meio),
        WM_MBUTTONUP => Oque::Sobe(Botao::Meio),
        WM_MOUSEWHEEL => Oque::Roda(delta, false),
        WM_MOUSEHWHEEL => Oque::Roda(delta, true),
        _ => return None,
    })
}

unsafe extern "system" fn mouse(n: i32, w: WPARAM, l: LPARAM) -> LRESULT {
    unsafe {
        if n == HC_ACTION as i32 && w.0 as u32 != WM_MOUSEMOVE {
            let i = &*(l.0 as *const MSLLHOOKSTRUCT);
            if let Some(oque) = traduz(w.0 as u32, i.mouseData) {
                let c = Cru { oque, x: i.pt.x, y: i.pt.y, t: agora() };
                FILA.with_borrow(|f| {
                    if let Some(f) = f
                        && f.try_send(Msg::Cru(c)).is_err()
                    {
                        PERDIDOS.fetch_add(1, Ordering::Relaxed);
                    }
                });
            }
        }
        // O clique sempre segue o caminho dele.
        CallNextHookEx(None, n, w, l)
    }
}

/// Tira o gancho mesmo se a linha acabar por outro caminho.
struct Preso(HHOOK);
impl Drop for Preso {
    fn drop(&mut self) {
        unsafe {
            let _ = UnhookWindowsHookEx(self.0);
        }
    }
}

pub struct Gancho {
    fio: u32,
    para: std::sync::Arc<AtomicBool>,
    linha: Option<JoinHandle<()>>,
}

impl Drop for Gancho {
    fn drop(&mut self) {
        self.para.store(true, Ordering::SeqCst);
        if self.fio != 0 {
            unsafe {
                let _ = PostThreadMessageW(self.fio, WM_QUIT, WPARAM(0), LPARAM(0));
            }
        }
        if let Some(l) = self.linha.take() {
            let _ = l.join();
        }
    }
}

/// Começa a ouvir os cliques. Em teste, quem "clica" é o roteiro de mentira.
pub fn instala(fila: SyncSender<Msg>) -> Result<Gancho, String> {
    let para = std::sync::Arc::new(AtomicBool::new(false));
    if crate::protegido() {
        let p = para.clone();
        let linha = std::thread::spawn(move || crate::mentira::clica(fila, &p));
        return Ok(Gancho { fio: 0, para, linha: Some(linha) });
    }
    let (tx, rx) = channel();
    let linha = std::thread::spawn(move || unsafe {
        FILA.set(Some(fila));
        let mut m = MSG::default();
        // Cria a fila de mensagens antes de dizer o número da linha: o aviso de saída não se perde.
        let _ = PeekMessageW(&mut m, None, 0, 0, PM_NOREMOVE);
        let h = GetModuleHandleW(None).ok().map(|m| m.into());
        let preso = match SetWindowsHookExW(WH_MOUSE_LL, Some(mouse), h, 0) {
            Ok(g) => Preso(g),
            Err(e) => {
                let _ = tx.send(Err(format!("O Windows não deixou acompanhar os cliques: {}", e.message())));
                return;
            }
        };
        if tx.send(Ok(GetCurrentThreadId())).is_ok() {
            while GetMessageW(&mut m, None, 0, 0).0 > 0 {}
        }
        drop(preso);
        FILA.set(None);
    });
    match rx.recv() {
        Ok(Ok(fio)) => Ok(Gancho { fio, para, linha: Some(linha) }),
        Ok(Err(e)) => Err(e),
        Err(_) => Err("O Windows não respondeu.".into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn traduz_so_botoes_e_roda() {
        assert_eq!(traduz(WM_LBUTTONDOWN, 0), Some(Oque::Desce(Botao::Esquerdo)));
        assert_eq!(traduz(WM_MOUSEWHEEL, 120 << 16), Some(Oque::Roda(120, false)));
        assert_eq!(traduz(WM_MOUSEHWHEEL, (-240i16 as u16 as u32) << 16 | 7), Some(Oque::Roda(-240, true)));
        for m in [WM_MOUSEMOVE, WM_KEYDOWN, WM_CHAR, 0] {
            assert_eq!(traduz(m, u32::MAX), None);
        }
    }

    /// Lido no próprio código: nada aqui olha para o teclado nem para o valor de um campo.
    #[test]
    fn nada_de_teclado_nem_de_conteudo() {
        let proibidos = ["WH_KEYBOARD", "GetAsync", "GetKeyState", "GetKeyboard", "RegisterRawInput", "ValuePattern", "TextPattern", "ValueValue", "LegacyIAcc"];
        for (nome, t) in [("gancho", include_str!("gancho.rs")), ("uia", include_str!("uia.rs")), ("mundo", include_str!("mundo.rs")), ("motor", include_str!("motor.rs")), ("janela", include_str!("janela.rs"))] {
            let codigo = t.split("#[cfg(test)]").next().unwrap();
            for p in proibidos {
                assert!(!codigo.contains(p), "{nome}.rs usa {p}");
            }
        }
    }
}
