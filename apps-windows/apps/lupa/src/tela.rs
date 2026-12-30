//! A ampliação de verdade, pela Magnification API do Windows, numa thread só dela.
//! ÚNICO ponto que amplia, inverte ou encaixa a tela; em teste a thread nem começa.

use crate::atalhos::Contexto;
use crate::config::{Config, Modo};
use crate::gancho;
use crate::motor::{self, Borda, Ret};
use std::cell::{Cell, RefCell};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::time::{Duration, Instant};
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::System::LibraryLoader::{GetModuleHandleW, GetProcAddress, LoadLibraryW};
use windows::Win32::System::Threading::GetCurrentThreadId;
use windows::Win32::UI::Input::KeyboardAndMouse::{ReleaseCapture, SetCapture};
use windows::Win32::UI::Magnification::*;
use windows::Win32::UI::Shell::*;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{BOOL, s, w};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Origem {
    Foco,
    Cursor,
    Narrador,
    Leitura,
}

pub enum Cmd {
    Ajustar(Box<Config>, bool),
    Mover(i32, i32),
    Espiar,
    /// Começa ou termina de medir a lente com o mouse.
    Medir,
    Alvo(Origem, Ret),
    /// Contorno em volta da palavra lida.
    Realce(Vec<Ret>),
    Cor(u32),
}

#[derive(Clone)]
pub struct Motor {
    tx: Option<Sender<Cmd>>,
    fio: u32,
}

impl Motor {
    pub fn enviar(&self, c: Cmd) {
        if let Some(tx) = &self.tx {
            if tx.send(c).is_ok() {
                unsafe {
                    let _ = PostThreadMessageW(self.fio, WM_APP, WPARAM(0), LPARAM(0));
                }
            }
        }
    }
}

pub fn comecar() -> Motor {
    if fluent::em_teste() || cfg!(test) {
        return Motor { tx: None, fio: 0 };
    }
    let (tx, rx) = channel();
    let (p, pronto) = channel();
    std::thread::spawn(move || unsafe {
        let mut m = MSG::default();
        // Cria a fila de mensagens antes de contar quem somos.
        let _ = PeekMessageW(&mut m, None, 0, 0, PM_NOREMOVE);
        let _ = p.send(GetCurrentThreadId());
        rodar(rx);
    });
    Motor { tx: Some(tx), fio: pronto.recv().unwrap_or(0) }
}

const ALCA: i32 = 8;
const AVISO: u32 = WM_APP + 0x31;
const CLASSE: windows::core::PCWSTR = w!("AppsLimposLupa");

thread_local! {
    static CORES: Cell<u32> = const { Cell::new(0x00EBDC89) };
    static ALVOS: RefCell<Vec<Ret>> = const { RefCell::new(Vec::new()) };
    static MSG_NARRADOR: Cell<u32> = const { Cell::new(0) };
    /// Borda e tamanho enquanto a faixa encaixada está sendo arrastada.
    static BORDA: Cell<Option<Borda>> = const { Cell::new(None) };
    static ARRASTA: Cell<bool> = const { Cell::new(false) };
    static REENCAIXAR: Cell<bool> = const { Cell::new(false) };
}

fn janela_ret(h: HWND) -> Ret {
    let mut r = RECT::default();
    unsafe {
        let _ = GetWindowRect(h, &mut r);
    }
    crate::uia::ret(r)
}

unsafe extern "system" fn procedimento(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    unsafe {
        if m != 0 && m == MSG_NARRADOR.get() {
            let (a, b) = (w.0 as u64, l.0 as u64);
            let r = Ret::novo(a as u32 as i32, (a >> 32) as u32 as i32, b as u32 as i32, (b >> 32) as u32 as i32);
            if r.w > 0 && r.h > 0 {
                ALVOS.with_borrow_mut(|v| v.push(r));
            }
            return LRESULT(0);
        }
        match m {
            WM_ERASEBKGND => {
                let mut r = RECT::default();
                let _ = GetClientRect(h, &mut r);
                let b = CreateSolidBrush(COLORREF(CORES.get()));
                FillRect(HDC(w.0 as *mut _), &r, b);
                let _ = DeleteObject(b.into());
                return LRESULT(1);
            }
            WM_SETCURSOR => {
                if let Some(b) = BORDA.get() {
                    let c = if matches!(b, Borda::Cima | Borda::Baixo) { IDC_SIZENS } else { IDC_SIZEWE };
                    if let Ok(c) = LoadCursorW(None, c) {
                        SetCursor(Some(c));
                    }
                    return LRESULT(1);
                }
            }
            WM_LBUTTONDOWN if BORDA.get().is_some() => {
                ARRASTA.set(true);
                SetCapture(h);
            }
            WM_LBUTTONUP if ARRASTA.replace(false) => {
                let _ = ReleaseCapture();
                let (mut p, t) = (POINT::default(), monitor(h));
                let _ = GetCursorPos(&mut p);
                let pct = match BORDA.get().unwrap_or(Borda::Cima) {
                    Borda::Cima => (p.y - t.y) * 100 / t.h,
                    Borda::Baixo => (t.y + t.h - p.y) * 100 / t.h,
                    Borda::Esquerda => (p.x - t.x) * 100 / t.w,
                    Borda::Direita => (t.x + t.w - p.x) * 100 / t.w,
                };
                let pct = pct.clamp(10, 50) as u32;
                let _ = slint::invoke_from_event_loop(move || crate::faixa_arrastada(pct));
            }
            AVISO if w.0 as u32 == ABN_POSCHANGED => REENCAIXAR.set(true),
            _ => {}
        }
        DefWindowProcW(h, m, w, l)
    }
}

fn info_monitor(m: HMONITOR) -> Ret {
    let mut i = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
    unsafe {
        let _ = GetMonitorInfoW(m, &mut i);
    }
    crate::uia::ret(i.rcMonitor)
}

fn monitor(h: HWND) -> Ret {
    info_monitor(unsafe { MonitorFromWindow(h, MONITOR_DEFAULTTOPRIMARY) })
}

pub fn tela_toda() -> Ret {
    unsafe {
        Ret::novo(
            GetSystemMetrics(SM_XVIRTUALSCREEN),
            GetSystemMetrics(SM_YVIRTUALSCREEN),
            GetSystemMetrics(SM_CXVIRTUALSCREEN),
            GetSystemMetrics(SM_CYVIRTUALSCREEN),
        )
    }
}

/// Nitidez do Windows ("suavizar bordas"): a magnification.dll exporta, mas não está documentado.
struct Suave {
    cheia: Option<unsafe extern "system" fn(BOOL) -> BOOL>,
    lente: Option<unsafe extern "system" fn(HWND, BOOL) -> BOOL>,
}

impl Suave {
    fn carregar() -> Self {
        unsafe {
            let Ok(d) = LoadLibraryW(w!("magnification.dll")) else { return Suave { cheia: None, lente: None } };
            // As assinaturas são as que a própria Lupa do Windows usa.
            Suave {
                cheia: GetProcAddress(d, s!("MagSetFullscreenUseBitmapSmoothing")).map(|f| std::mem::transmute(f)),
                lente: GetProcAddress(d, s!("MagSetLensUseBitmapSmoothing")).map(|f| std::mem::transmute(f)),
            }
        }
    }
}

/// Janela com a imagem ampliada (lente ou faixa).
struct Lente {
    base: HWND,
    vidro: HWND,
    encaixe: Option<Borda>,
}

unsafe fn criar(ex: WINDOW_EX_STYLE) -> Result<HWND, String> {
    unsafe {
        let h = GetModuleHandleW(None).map_err(|e| e.message())?;
        CreateWindowExW(
            ex | WS_EX_TOPMOST | WS_EX_LAYERED | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
            CLASSE,
            w!("Lupa"),
            WS_POPUP | WS_CLIPCHILDREN,
            0,
            0,
            10,
            10,
            None,
            None,
            Some(h.into()),
            None,
        )
        .inspect(|h| {
            let _ = SetLayeredWindowAttributes(*h, COLORREF(0), 255, LWA_ALPHA);
        })
        .map_err(|e| e.message())
    }
}

impl Lente {
    fn nova(encaixe: Option<Borda>) -> Result<Lente, String> {
        unsafe {
            let base = criar(if encaixe.is_none() { WS_EX_TRANSPARENT } else { WINDOW_EX_STYLE(0) })?;
            let h = GetModuleHandleW(None).map_err(|e| e.message())?;
            let estilo = WINDOW_STYLE(MS_SHOWMAGNIFIEDCURSOR as u32) | WS_CHILD | WS_VISIBLE;
            let vidro = CreateWindowExW(Default::default(), WC_MAGNIFIER, w!(""), estilo, 0, 0, 10, 10, Some(base), None, Some(h.into()), None)
                .map_err(|e| {
                    let _ = DestroyWindow(base);
                    e.message()
                })?;
            if encaixe.is_some() {
                SHAppBarMessage(ABM_NEW, &mut barra(base));
            }
            BORDA.set(encaixe);
            Ok(Lente { base, vidro, encaixe })
        }
    }

    /// Põe a janela em `r` e devolve o tamanho útil da imagem.
    fn por(&self, r: Ret) -> (i32, i32) {
        let (mut x, mut y, mut w, mut h) = (2, 2, r.w - 4, r.h - 4);
        match self.encaixe {
            Some(Borda::Cima) => (x, y, w, h) = (0, 0, r.w, r.h - ALCA),
            Some(Borda::Baixo) => (x, y, w, h) = (0, ALCA, r.w, r.h - ALCA),
            Some(Borda::Esquerda) => (x, y, w, h) = (0, 0, r.w - ALCA, r.h),
            Some(Borda::Direita) => (x, y, w, h) = (ALCA, 0, r.w - ALCA, r.h),
            None => {}
        }
        unsafe {
            if janela_ret(self.base) != r {
                let _ = SetWindowPos(self.base, Some(HWND_TOPMOST), r.x, r.y, r.w, r.h, SWP_NOACTIVATE | SWP_SHOWWINDOW);
                let _ = SetWindowPos(self.vidro, None, x, y, w, h, SWP_NOACTIVATE | SWP_NOZORDER);
            }
        }
        (w.max(1), h.max(1))
    }

    fn mostrar(&self, fonte: Ret) {
        unsafe {
            let _ = MagSetWindowSource(self.vidro, RECT { left: fonte.x, top: fonte.y, right: fonte.x + fonte.w, bottom: fonte.y + fonte.h });
            let _ = InvalidateRect(Some(self.vidro), None, true);
        }
    }

    fn encaixar(&self, pct: u32) {
        let Some(b) = self.encaixe else { return };
        let mut d = barra(self.base);
        d.uEdge = match b {
            Borda::Cima => ABE_TOP,
            Borda::Baixo => ABE_BOTTOM,
            Borda::Esquerda => ABE_LEFT,
            Borda::Direita => ABE_RIGHT,
        };
        let f = motor::faixa(monitor(self.base), b, pct);
        d.rc = RECT { left: f.x, top: f.y, right: f.x + f.w, bottom: f.y + f.h };
        unsafe {
            SHAppBarMessage(ABM_QUERYPOS, &mut d);
            // O Windows desvia da barra de tarefas; o tamanho pedido continua o mesmo.
            match b {
                Borda::Cima => d.rc.bottom = d.rc.top + f.h,
                Borda::Baixo => d.rc.top = d.rc.bottom - f.h,
                Borda::Esquerda => d.rc.right = d.rc.left + f.w,
                Borda::Direita => d.rc.left = d.rc.right - f.w,
            }
            SHAppBarMessage(ABM_SETPOS, &mut d);
        }
        self.por(crate::uia::ret(d.rc));
    }
}

fn barra(h: HWND) -> APPBARDATA {
    APPBARDATA { cbSize: size_of::<APPBARDATA>() as u32, hWnd: h, uCallbackMessage: AVISO, ..Default::default() }
}

impl Drop for Lente {
    fn drop(&mut self) {
        BORDA.set(None);
        unsafe {
            if self.encaixe.is_some() {
                SHAppBarMessage(ABM_REMOVE, &mut barra(self.base));
            }
            let _ = DestroyWindow(self.base);
        }
    }
}

struct Mundo {
    cfg: Config,
    ligada: bool,
    vista: Ret,
    mouse: (i32, i32),
    lente: Option<Lente>,
    moldura: Option<HWND>,
    suave: Suave,
    /// Último (zoom, x, y) mandado para a tela cheia.
    cheia: Option<(u32, i32, i32)>,
    espiar: Option<(Instant, Instant)>,
    /// Ctrl+Alt+R: (ponteiro, largura, altura) no começo.
    medir: Option<((i32, i32), u32, u32)>,
    cursor_escondido: bool,
    avisou: bool,
}

impl Mundo {
    fn erro(&mut self, t: &str) {
        if !self.avisou {
            self.avisou = true;
            crate::falhou(t.to_string());
        }
    }

    fn tela(&self) -> Ret {
        tela_toda()
    }

    /// Quanto da tela a vista atual mostra.
    fn tamanho(&self) -> (i32, i32) {
        let t = self.tela();
        let (w, h) = match &self.lente {
            Some(l) if l.encaixe.is_some() => {
                let r = janela_ret(l.vidro);
                (r.w, r.h)
            }
            _ => (t.w, t.h),
        };
        motor::tamanho_fonte(w, h, self.cfg.zoom)
    }

    fn cursor_do_sistema(&mut self, mostrar: bool) {
        if self.cursor_escondido == mostrar {
            unsafe {
                let _ = MagShowSystemCursor(mostrar);
            }
            self.cursor_escondido = !mostrar;
        }
    }

    fn ajustar(&mut self, cfg: Config, ligada: bool) {
        let refazer = self.ligada != ligada || self.cfg.modo != cfg.modo || self.cfg.borda != cfg.borda;
        let zoom = self.cfg.zoom != cfg.zoom;
        let faixa = self.cfg.faixa != cfg.faixa;
        self.cfg = cfg;
        self.ligada = ligada;
        self.avisou = false;
        unsafe {
            if refazer {
                self.lente = None;
                self.medir = None;
                gancho::MEDINDO.store(false, std::sync::atomic::Ordering::SeqCst);
                self.espiar = None;
                if self.cheia.take().is_some() {
                    let _ = MagSetFullscreenTransform(1.0, 0, 0);
                    let _ = MagSetFullscreenColorEffect(&MAGCOLOREFFECT { transform: motor::NORMAL });
                }
                self.cursor_do_sistema(!(ligada && self.cfg.modo == Modo::Lente));
                if ligada && self.cfg.modo != Modo::TelaCheia {
                    let e = (self.cfg.modo == Modo::Encaixada).then_some(self.cfg.borda);
                    match Lente::nova(e) {
                        Ok(l) => self.lente = Some(l),
                        Err(e) => self.erro(&format!("não abri a lente: {e}")),
                    }
                }
            }
            if !ligada {
                self.realce(&[]);
                return;
            }
            let mut cor = MAGCOLOREFFECT { transform: if self.cfg.inverter { motor::INVERTER } else { motor::NORMAL } };
            match &self.lente {
                Some(l) => {
                    let _ = MagSetColorEffect(l.vidro, &mut cor);
                    if let Some(f) = self.suave.lente {
                        let _ = f(l.vidro, self.cfg.suavizar.into());
                    }
                    let z = self.cfg.zoom as f32 / 100.0;
                    let mut m = MAGTRANSFORM { v: [z, 0.0, 0.0, 0.0, z, 0.0, 0.0, 0.0, 1.0] };
                    let _ = MagSetWindowTransform(l.vidro, &mut m);
                    if refazer || faixa {
                        l.encaixar(self.cfg.faixa);
                    }
                }
                None => {
                    if !MagSetFullscreenColorEffect(&cor).as_bool() {
                        self.erro("o Windows recusou o efeito de cores na tela cheia");
                    }
                    if let Some(f) = self.suave.cheia {
                        let _ = f(self.cfg.suavizar.into());
                    }
                }
            }
        }
        if refazer || zoom || faixa {
            let t = self.tela();
            let tam = self.tamanho();
            self.vista = if refazer && self.vista.w == 0 {
                motor::centrar(self.mouse, tam, t)
            } else {
                motor::mudar_zoom(self.vista, self.mouse, tam, t)
            };
        }
    }

    fn alvo(&mut self, o: Origem, r: Ret) {
        let quer = match o {
            Origem::Foco => self.cfg.seguir_foco,
            Origem::Cursor => self.cfg.seguir_cursor,
            Origem::Narrador => self.cfg.seguir_narrador,
            Origem::Leitura => true,
        };
        if quer && self.ligada {
            self.vista = motor::seguir(self.vista, r, self.tela(), o == Origem::Cursor && self.cfg.cursor_centrado);
        }
    }

    /// Contorno vazado em volta de cada retângulo (palavra lida, área que será ampliada).
    fn realce(&mut self, rs: &[Ret]) {
        unsafe {
            if rs.is_empty() {
                if let Some(h) = self.moldura {
                    let _ = ShowWindow(h, SW_HIDE);
                }
                return;
            }
            if self.moldura.is_none() {
                self.moldura = criar(WS_EX_TRANSPARENT).ok();
            }
            let Some(h) = self.moldura else { return };
            const G: i32 = 3;
            let x0 = rs.iter().map(|r| r.x).min().unwrap_or(0) - G;
            let y0 = rs.iter().map(|r| r.y).min().unwrap_or(0) - G;
            let x1 = rs.iter().map(|r| r.x + r.w).max().unwrap_or(0) + G;
            let y1 = rs.iter().map(|r| r.y + r.h).max().unwrap_or(0) + G;
            let forma = CreateRectRgn(0, 0, 0, 0);
            for r in rs {
                let (x, y) = (r.x - x0, r.y - y0);
                let f = CreateRectRgn(x - G, y - G, x + r.w + G, y + r.h + G);
                let d = CreateRectRgn(x, y, x + r.w, y + r.h);
                CombineRgn(Some(f), Some(f), Some(d), RGN_DIFF);
                CombineRgn(Some(forma), Some(forma), Some(f), RGN_OR);
                let _ = DeleteObject(f.into());
                let _ = DeleteObject(d.into());
            }
            // A janela passa a ser dona da região.
            SetWindowRgn(h, Some(forma), true);
            let _ = SetWindowPos(h, Some(HWND_TOPMOST), x0, y0, x1 - x0, y1 - y0, SWP_NOACTIVATE | SWP_SHOWWINDOW);
        }
    }

    fn passo(&mut self) {
        let mut p = POINT::default();
        if unsafe { GetCursorPos(&mut p) }.is_err() {
            return;
        }
        let mexeu = (p.x, p.y) != self.mouse;
        self.mouse = (p.x, p.y);
        if !self.ligada {
            return;
        }
        for r in ALVOS.take() {
            self.alvo(Origem::Narrador, r);
        }
        let t = self.tela();
        let monitor = info_monitor(unsafe { MonitorFromPoint(p, MONITOR_DEFAULTTONEAREST) });
        if self.cfg.modo == Modo::Lente {
            if let Some((o, w, h)) = self.medir {
                self.cfg.lente_larg = (w as i32 + (p.x - o.0) * 200 / monitor.w.max(1)).clamp(10, 100) as u32;
                self.cfg.lente_alt = (h as i32 + (p.y - o.1) * 200 / monitor.h.max(1)).clamp(10, 100) as u32;
            }
            let centro = self.medir.map_or(self.mouse, |m| m.0);
            if let Some(l) = &self.lente {
                let (j, _) = motor::lente(centro, monitor, self.cfg.lente_larg, self.cfg.lente_alt, self.cfg.zoom);
                let (w, h) = l.por(j);
                let (fw, fh) = motor::tamanho_fonte(w, h, self.cfg.zoom);
                l.mostrar(Ret::novo(centro.0 - fw / 2, centro.1 - fh / 2, fw, fh));
            }
            return;
        }
        if REENCAIXAR.replace(false) {
            if let Some(l) = &self.lente {
                l.encaixar(self.cfg.faixa);
            }
        }
        if mexeu && self.cfg.seguir_mouse && !ARRASTA.get() {
            self.vista = motor::seguir(self.vista, Ret::ponto(p.x, p.y), t, self.cfg.mouse_centrado);
        }
        if let Some(l) = &self.lente {
            l.mostrar(self.vista);
            return;
        }
        // Espiar a tela inteira: volta quando o mouse para, já no lugar novo.
        let agora = Instant::now();
        let mut zoom = self.cfg.zoom;
        if let Some((comeco, parado)) = self.espiar {
            let parado = if mexeu { agora } else { parado };
            self.espiar = Some((comeco, parado));
            self.vista = motor::centrar(self.mouse, self.tamanho(), t);
            let acabou = agora - parado > Duration::from_millis(1200) && agora - comeco > Duration::from_secs(2);
            if acabou || agora - comeco > Duration::from_secs(10) {
                self.espiar = None;
                self.realce(&[]);
            } else {
                zoom = 100;
                let v = self.vista;
                self.realce(&[Ret::novo(v.x + 3, v.y + 3, v.w - 6, v.h - 6)]);
            }
        }
        let novo = if zoom == 100 { (100, 0, 0) } else { (zoom, self.vista.x, self.vista.y) };
        if self.cheia != Some(novo) {
            if unsafe { MagSetFullscreenTransform(novo.0 as f32 / 100.0, novo.1, novo.2) }.as_bool() {
                self.cheia = Some(novo);
            } else {
                self.erro("o Windows recusou a ampliação em tela cheia (outra lupa pode estar aberta)");
            }
        }
    }
}

unsafe fn rodar(rx: Receiver<Cmd>) {
    unsafe {
        if !MagInitialize().as_bool() {
            crate::falhou("a ampliação do Windows não iniciou neste computador".into());
            return;
        }
        let Ok(modulo) = GetModuleHandleW(None) else { return };
        let classe = WNDCLASSW {
            lpfnWndProc: Some(procedimento),
            hInstance: modulo.into(),
            lpszClassName: CLASSE,
            hCursor: LoadCursorW(None, IDC_ARROW).unwrap_or_default(),
            ..Default::default()
        };
        RegisterClassW(&classe);
        // Nosso Narrador conta onde está o cursor dele por esta mensagem.
        MSG_NARRADOR.set(RegisterWindowMessageW(w!("AppsLimpos.CursorDoNarrador")));
        let _ouvinte = criar(WS_EX_TRANSPARENT);
        let _ganchos = gancho::ligar().map_err(crate::falhou);
        let mut m = Mundo {
            cfg: Config::default(),
            ligada: false,
            vista: Ret::default(),
            mouse: (0, 0),
            lente: None,
            moldura: None,
            suave: Suave::carregar(),
            cheia: None,
            espiar: None,
            medir: None,
            cursor_escondido: false,
            avisou: false,
        };
        loop {
            let espera = match (m.ligada, m.lente.is_some()) {
                (false, _) => 1000,
                (_, true) => 16,
                _ => 8,
            };
            MsgWaitForMultipleObjectsEx(None, espera, QS_ALLINPUT, MWMO_INPUTAVAILABLE);
            let mut msg = MSG::default();
            while PeekMessageW(&mut msg, None, 0, 0, PM_REMOVE).as_bool() {
                if msg.message == WM_QUIT {
                    return;
                }
                let _ = TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
            loop {
                use std::sync::mpsc::TryRecvError;
                match rx.try_recv() {
                    Ok(Cmd::Ajustar(c, on)) => {
                        m.passo();
                        gancho::contexto(Contexto { ligada: on, modo: c.modo, modificador: c.modificador });
                        m.ajustar(*c, on);
                    }
                    Ok(Cmd::Mover(x, y)) => m.vista = motor::panorama(m.vista, x, y, m.tela()),
                    Ok(Cmd::Espiar) if m.ligada && m.cfg.modo == Modo::TelaCheia && m.cfg.zoom > 100 => {
                        m.espiar = Some((Instant::now(), Instant::now()));
                    }
                    Ok(Cmd::Espiar) => {}
                    Ok(Cmd::Medir) => {
                        let comecar = m.medir.is_none() && m.ligada && m.cfg.modo == Modo::Lente;
                        gancho::MEDINDO.store(comecar, std::sync::atomic::Ordering::SeqCst);
                        if comecar {
                            m.medir = Some((m.mouse, m.cfg.lente_larg, m.cfg.lente_alt));
                        } else if m.medir.take().is_some() {
                            let (l, a) = (m.cfg.lente_larg, m.cfg.lente_alt);
                            let _ = slint::invoke_from_event_loop(move || crate::lente_medida(l, a));
                        }
                    }
                    Ok(Cmd::Alvo(o, r)) => m.alvo(o, r),
                    Ok(Cmd::Realce(r)) => m.realce(&r),
                    Ok(Cmd::Cor(c)) => CORES.set(c),
                    Err(TryRecvError::Empty) => break,
                    // O app fechou: devolve a tela ao normal e sai.
                    Err(TryRecvError::Disconnected) => {
                        m.ajustar(m.cfg.clone(), false);
                        m.cursor_do_sistema(true);
                        let _ = MagUninitialize();
                        return;
                    }
                }
            }
            m.passo();
        }
    }
}
