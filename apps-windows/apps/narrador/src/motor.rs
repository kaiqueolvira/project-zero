//! A thread que olha os programas e fala. Um programa travado atrasa só ela, nunca o teclado.

use crate::cerebro::{Cerebro, Saida};
use crate::comandos::{Alvo, Cmd, Unidade, descricao};
use crate::config::Config;
use crate::demo::Demo;
use crate::dev::Cobertura;
use crate::linha::{Faz, Linha};
use crate::moldura::Moldura;
use crate::mundo::Mundo;
use crate::teclas::Cursor;
use crate::uia::Uia;
use crate::voz::{Voz, VozInstalada};
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Mutex;
use std::sync::atomic::{AtomicU32, Ordering::SeqCst};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};
use windows::Win32::Foundation::{HWND, LPARAM, POINT, WPARAM};
use windows::Win32::System::Com::{COINIT_MULTITHREADED, CoInitializeEx};
use windows::Win32::System::Threading::GetCurrentThreadId;
use windows::Win32::System::Variant::VARIANT;
use windows::Win32::UI::Accessibility::{AccessibleObjectFromEvent, HWINEVENTHOOK, SetWinEventHook};
use windows::Win32::UI::WindowsAndMessaging::*;

pub enum Msg {
    Ligar(bool),
    Cmd(Cmd),
    Foco,
    Digitou(char),
    Tecla(String),
    Aprender(String, Option<Cmd>),
    Cursor(Cursor),
    /// Texto e se é urgente.
    Anuncio(String, bool),
    Linha(Faz),
    Config(Box<Config>),
    Escolher(usize),
    Buscar(String),
    Provar,
    Fim,
}

static FILA: Mutex<Option<Sender<Msg>>> = Mutex::new(None);
static THREAD: AtomicU32 = AtomicU32::new(0);

pub fn enviar(m: Msg) {
    if let Ok(g) = FILA.lock()
        && let Some(s) = g.as_ref()
        && s.send(m).is_ok()
    {
        let t = THREAD.load(SeqCst);
        if t != 0 {
            unsafe {
                let _ = PostThreadMessageW(t, WM_NULL, WPARAM(0), LPARAM(0));
            }
        }
    }
}

const REGIAO_VIVA: u32 = 0x8019;

unsafe extern "system" fn evento(_: HWINEVENTHOOK, e: u32, h: HWND, obj: i32, filho: i32, _: u32, _: u32) {
    if e != REGIAO_VIVA && e != EVENT_SYSTEM_ALERT {
        return enviar(Msg::Foco);
    }
    unsafe {
        let (mut a, mut v) = (None, VARIANT::default());
        if AccessibleObjectFromEvent(h, obj as u32, filho as u32, &mut a, &mut v).is_ok()
            && let Some(t) = a.and_then(|a| a.get_accName(&v).ok())
        {
            enviar(Msg::Anuncio(t.to_string(), e == EVENT_SYSTEM_ALERT));
        }
    }
}

pub fn comecar(cfg: Config, vozes: Vec<VozInstalada>, saida: fn(Saida)) -> JoinHandle<()> {
    let (tx, rx) = channel();
    if let Ok(mut g) = FILA.lock() {
        *g = Some(tx);
    }
    std::thread::spawn(move || unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        // Cria a fila de mensagens antes de aceitar avisos.
        let mut m = MSG::default();
        let _ = PeekMessageW(&mut m, None, 0, 0, PM_NOREMOVE);
        THREAD.store(GetCurrentThreadId(), SeqCst);
        let voz = Voz::nova().unwrap_or_else(|e| {
            crate::falhou(format!("O Windows não abriu a voz: {}", e.message()));
            Voz::Muda(Instant::now(), 0)
        });
        if crate::travado() {
            return rodar(Demo::default(), voz, vozes, cfg, rx, saida);
        }
        let u = match Uia::novo() {
            Ok(u) => u,
            Err(e) => return crate::falhou(format!("Não consigo ler os programas: {}", e.message())),
        };
        for (a, b) in [(EVENT_OBJECT_FOCUS, EVENT_OBJECT_FOCUS), (EVENT_SYSTEM_FOREGROUND, EVENT_SYSTEM_FOREGROUND), (EVENT_SYSTEM_ALERT, EVENT_SYSTEM_ALERT), (REGIAO_VIVA, REGIAO_VIVA)] {
            SetWinEventHook(a, b, None, Some(evento), 0, 0, WINEVENT_OUTOFCONTEXT);
        }
        let ouvindo = crate::avisos::ouvir(u.automacao());
        rodar(u, voz, vozes, cfg, rx, saida);
        drop(ouvindo);
    })
}

/// Em teste a tela mostra uma sessão inventada, feita pelos mesmos comandos de verdade.
const ENSAIO: [Cmd; 7] = [
    Cmd::Proximo,
    Cmd::Ir(Alvo::Titulo(1), 1),
    Cmd::Proximo,
    Cmd::Texto(Unidade::Frase, 1),
    Cmd::Resumo,
    Cmd::Titulos,
    Cmd::MarcoPrincipal,
];

fn rodar<M: Mundo>(mundo: M, voz: Voz, vozes: Vec<VozInstalada>, cfg: Config, rx: Receiver<Msg>, saida: fn(Saida)) {
    let moldura = Rc::new(RefCell::new(Moldura::default()));
    let opcoes = Rc::new(RefCell::new((cfg.moldura, cfg.avisar_lupa)));
    let linha: Rc<RefCell<Option<Linha>>> = Rc::default();
    let (mm, oo, ll) = (moldura.clone(), opcoes.clone(), linha.clone());
    let mut c = Cerebro::novo(
        mundo,
        voz,
        vozes,
        cfg,
        Box::new(move |s| match s {
            Saida::Moldura(r) => {
                let (mostra, lupa) = *oo.borrow();
                mm.borrow_mut().por(mostra.then_some(r));
                if lupa {
                    crate::sistema::avisar_lupa(r);
                }
            }
            s => {
                if let (Saida::Falou(t), Some(l)) = (&s, ll.borrow().as_ref()) {
                    // Aparelho solto: a procura de tempos em tempos percebe e avisa.
                    let _ = l.mostrar(&crate::braille::traduzir(t));
                }
                saida(s)
            }
        }),
    );
    let (mut ligado, mut mouse, mut parado) = (false, POINT::default(), Instant::now());
    let mut dito = true;
    let (mut cobertura, mut vez) = (Cobertura::default(), Instant::now());
    let mut procura: Option<Instant> = None;
    loop {
        let espera = if ligado { 60 } else { 1000 };
        unsafe {
            MsgWaitForMultipleObjectsEx(None, espera, QS_ALLINPUT, MWMO_INPUTAVAILABLE);
            let mut m = MSG::default();
            while PeekMessageW(&mut m, None, 0, 0, PM_REMOVE).as_bool() {
                DispatchMessageW(&m);
            }
        }
        let mut foco = false;
        while let Ok(m) = rx.try_recv() {
            match m {
                Msg::Fim => {
                    let t = Instant::now();
                    // Deixa a despedida terminar, sem segurar a saída.
                    while !crate::travado() && c.falando() && t.elapsed() < Duration::from_millis(1500) {
                        std::thread::sleep(Duration::from_millis(30));
                    }
                    c.calar();
                    return;
                }
                Msg::Config(n) => {
                    *opcoes.borrow_mut() = (n.moldura, n.avisar_lupa);
                    if !n.moldura {
                        moldura.borrow_mut().por(None);
                    }
                    c.configurar(*n);
                }
                Msg::Provar => c.provar(),
                Msg::Ligar(sim) => {
                    if sim != ligado {
                        ligado = sim;
                        c.ligar(sim);
                        foco = sim;
                    }
                    if !sim {
                        moldura.borrow_mut().por(None);
                    } else if crate::travado() {
                        c.foco_mudou();
                        ENSAIO.iter().for_each(|x| c.comando(*x));
                    }
                }
                _ if !ligado => {}
                Msg::Cmd(x) => c.comando(x),
                Msg::Foco => foco = true,
                Msg::Digitou(l) => {
                    esperar_programa();
                    c.digitou(l);
                }
                Msg::Tecla(t) => c.tecla(&t),
                Msg::Aprender(t, x) => c.aprender(&t, x.map(descricao).as_deref()),
                Msg::Cursor(x) => {
                    esperar_programa();
                    c.cursor(x);
                }
                Msg::Anuncio(t, u) => c.anuncio(&t, u),
                Msg::Linha(Faz::Cmd(x)) => c.comando(x),
                Msg::Linha(Faz::Agir) => c.comando(Cmd::Agir),
                Msg::Linha(Faz::Rolar(d)) => {
                    let andou = linha.borrow().as_ref().map(|l| l.rolar(d));
                    if andou == Some(Ok(false)) {
                        c.comando(if d > 0 { Cmd::Proximo } else { Cmd::Anterior });
                    }
                }
                Msg::Escolher(i) => c.escolher(i),
                Msg::Buscar(t) => c.buscar(&t),
            }
        }
        if ligado && c.dev && !crate::travado() {
            if vez.elapsed() > Duration::from_millis(500) {
                cobertura.mostrar(c.mapa());
                vez = Instant::now();
            }
        } else {
            cobertura.tirar();
        }
        let quer = ligado && c.cfg.linha_braille;
        if !quer {
            if linha.take().is_some() || procura.take().is_some() {
                saida(Saida::Linha(String::new()));
            }
        } else if !linha.borrow().as_ref().is_some_and(Linha::viva) && procura.is_none_or(|t| t.elapsed() > Duration::from_secs(8)) {
            procura = Some(Instant::now());
            linha.take();
            let l = Linha::achar(|x| enviar(Msg::Linha(x)));
            saida(Saida::Linha(l.as_ref().map_or("Nenhuma linha braille encontrada. Procurando…".into(), |l| format!("{}: {} células", l.nome, l.celulas))));
            linha.replace(l);
        }
        if !ligado {
            continue;
        }
        // Vários avisos de foco seguidos valem por um: só o último item interessa.
        if foco && !crate::travado() {
            c.foco_mudou();
        }
        c.pulso();
        if c.cfg.mouse && !crate::travado() {
            let mut p = POINT::default();
            let _ = unsafe { GetCursorPos(&mut p) };
            if p != mouse {
                (mouse, parado, dito) = (p, Instant::now(), false);
            } else if !dito && parado.elapsed() > Duration::from_millis(150) {
                dito = true;
                c.mouse_em(p.x, p.y);
            }
        }
    }
}

/// O gancho avisa antes de o programa receber a tecla: dá tempo para ele mover o cursor.
fn esperar_programa() {
    if !crate::travado() {
        std::thread::sleep(Duration::from_millis(45));
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn todo_comando_tem_descricao() {
        for l in crate::comandos::TABELA {
            assert_eq!(descricao(l.0), l.2);
        }
        assert_eq!(descricao(Cmd::Ir(Alvo::Link, -1)), "Link (voltando)");
    }
}
