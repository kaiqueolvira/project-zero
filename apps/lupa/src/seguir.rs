//! Acompanha o foco do teclado e o cursor de texto em outra thread, para que um programa travado
//! não trave a Lupa. Em teste não olha para nenhum programa.

use crate::motor::Ret;
use crate::tela::{Cmd, Origem};
use crate::uia;
use std::sync::atomic::{AtomicBool, Ordering::SeqCst};
use windows::Win32::Foundation::HWND;
use windows::Win32::System::Com::{COINIT_MULTITHREADED, CoInitializeEx};
use windows::Win32::UI::Accessibility::{HWINEVENTHOOK, SetWinEventHook};
use windows::Win32::UI::WindowsAndMessaging::*;

static FOCO: AtomicBool = AtomicBool::new(false);
static CURSOR: AtomicBool = AtomicBool::new(false);
static FOCO_MUDOU: AtomicBool = AtomicBool::new(false);

pub fn opcoes(ligada: bool, foco: bool, cursor: bool) {
    FOCO.store(ligada && foco, SeqCst);
    CURSOR.store(ligada && cursor, SeqCst);
}

unsafe extern "system" fn evento(_: HWINEVENTHOOK, _: u32, _: HWND, _: i32, _: i32, _: u32, _: u32) {
    FOCO_MUDOU.store(true, SeqCst);
}

pub fn comecar(motor: crate::tela::Motor) {
    if fluent::em_teste() || cfg!(test) {
        return;
    }
    std::thread::spawn(move || unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        let a = match uia::nova() {
            Ok(a) => a,
            Err(e) => {
                crate::falhou(format!("não consigo acompanhar o foco: {}", e.message()));
                return;
            }
        };
        SetWinEventHook(EVENT_OBJECT_FOCUS, EVENT_OBJECT_FOCUS, None, Some(evento), 0, 0, WINEVENT_OUTOFCONTEXT);
        let (mut foco, mut cursor) = (Ret::default(), Ret::default());
        loop {
            let ativo = FOCO.load(SeqCst) || CURSOR.load(SeqCst);
            MsgWaitForMultipleObjectsEx(None, if ativo { 80 } else { 500 }, QS_ALLINPUT, MWMO_INPUTAVAILABLE);
            let mut m = MSG::default();
            while PeekMessageW(&mut m, None, 0, 0, PM_REMOVE).as_bool() {
                DispatchMessageW(&m);
            }
            if FOCO_MUDOU.swap(false, SeqCst) && FOCO.load(SeqCst) {
                let r = a.GetFocusedElement().and_then(|e| e.CurrentBoundingRectangle()).map(uia::ret).unwrap_or_default();
                // Uma área enorme (página, editor) não é um alvo: o cursor de texto cuida dela.
                if r.w > 0 && r.h > 0 && r != foco {
                    foco = r;
                    motor.enviar(Cmd::Alvo(Origem::Foco, r));
                }
            }
            if CURSOR.load(SeqCst) {
                if let Some(r) = uia::cursor(&a).filter(|r| *r != cursor) {
                    let primeiro = cursor == Ret::default();
                    cursor = r;
                    if !primeiro {
                        motor.enviar(Cmd::Alvo(Origem::Cursor, r));
                    }
                }
            }
        }
    });
}
