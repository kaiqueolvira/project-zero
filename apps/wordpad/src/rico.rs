//! O editor: o RichEdit do Windows (o mesmo do WordPad), sem janela própria. Ele pede coisas a
//! um "anfitrião" (este arquivo), desenha numa imagem nossa e recebe teclado e mouse por mensagens.

use crate::modelo::Papel;
use slint::{Rgb8Pixel, SharedPixelBuffer};
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::ffi::c_void;
use std::mem::{size_of, zeroed};
use std::rc::Rc;
use std::time::Duration;
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::System::Com::*;
use windows::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryExW, LOAD_LIBRARY_SEARCH_SYSTEM32};
use windows::Win32::UI::Controls::RichEdit::*;
use windows::Win32::UI::Controls::{EM_CANUNDO, EM_CHARFROMPOS, EM_EMPTYUNDOBUFFER, EM_GETMODIFY, EM_REPLACESEL, EM_SCROLLCARET, EM_SETMODIFY, EM_UNDO};
use windows::Win32::UI::Input::Ime::HIMC;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{BOOL, GUID, HRESULT, IUnknown, Interface, implement, s, w};

const IID_TEXT_SERVICES: GUID = GUID::from_u128(0x8d33f740_cf58_11ce_a89d_00aa006cadc5);
const USER: u32 = 0x400;
const EM_GETSEL_EX: u32 = USER + 52;
const EM_SETSEL_EX: u32 = USER + 55;
const EM_FORMATA: u32 = USER + 57;
const EM_CF_LE: u32 = USER + 58;
const EM_PF_LE: u32 = USER + 61;
const EM_CF_POE: u32 = USER + 68;
const EM_MASCARA: u32 = USER + 69;
const EM_PF_POE: u32 = USER + 71;
const EM_ENTRA: u32 = USER + 73;
const EM_SAI: u32 = USER + 74;
const EM_LIMITE_DESFAZER: u32 = USER + 82;
const EM_REFAZ: u32 = USER + 84;
const EM_PODE_REFAZER: u32 = USER + 85;
const EM_TEXTO: u32 = USER + 94;
const EM_TAMANHO: u32 = USER + 95;
const EM_LETRA_MAIOR: u32 = USER + 223;
const EM_ACHA: u32 = USER + 124;
const EM_ROLAGEM: u32 = USER + 221;
const EM_POE_ROLAGEM: u32 = USER + 222;
const EM_ZOOM: u32 = USER + 225;
const EM_LIMITE_TEXTO: u32 = USER + 53;
const EM_OLE: u32 = USER + 60;
const EM_TRECHO: u32 = USER + 75;
const EM_LINHA: u32 = USER + 54;
const EM_POSICAO: u32 = 0x00D6;

const SF_TEXTO: usize = 1;
const SF_RTF_: usize = 2;
const SFF_SELECAO: usize = 0x8000;
const SF_UNICODE_: usize = 0x10;

/// Do nosso jeito de guardar cor para o do Windows, e de volta.
pub fn cr([r, g, b]: [u8; 3]) -> COLORREF {
    COLORREF(r as u32 | (g as u32) << 8 | (b as u32) << 16)
}
pub fn de_cr(c: COLORREF) -> [u8; 3] {
    [c.0 as u8, (c.0 >> 8) as u8, (c.0 >> 16) as u8]
}

pub struct Cores {
    pub papel: [u8; 3],
    pub tinta: [u8; 3],
    pub marca: [u8; 3],
    pub na_marca: [u8; 3],
}

struct Est {
    dc: HDC,
    area: Cell<(i32, i32)>,
    quebra: Cell<bool>,
    cf: CHARFORMAT2W,
    pf: PARAFORMAT2,
    cores: Cell<[COLORREF; 4]>,
    cursor: Cell<(i32, i32, i32)>,
    cursor_visivel: Cell<bool>,
    ppp: Cell<f32>,
    texto_no_mouse: Cell<bool>,
    relogios: RefCell<HashMap<u32, slint::Timer>>,
    servico: RefCell<Option<ITextServices>>,
    mudou: RefCell<Option<Rc<dyn Fn()>>>,
}

impl Est {
    fn avisa(&self) {
        // Fora do empréstimo: quem é avisado pode mexer no editor.
        let f = self.mudou.borrow().clone();
        if let Some(f) = f {
            f();
        }
    }
}
impl Drop for Est {
    fn drop(&mut self) {
        let _ = unsafe { DeleteDC(self.dc) };
    }
}

#[implement(ITextHost)]
struct Anfitriao(Rc<Est>);

impl ITextHost_Impl for Anfitriao_Impl {
    fn TxGetDC(&self) -> HDC {
        self.0.dc
    }
    fn TxReleaseDC(&self, _: HDC) -> i32 {
        1
    }
    fn TxShowScrollBar(&self, _: i32, _: BOOL) -> BOOL {
        true.into()
    }
    fn TxEnableScrollBar(&self, _: SCROLLBAR_CONSTANTS, _: i32) -> BOOL {
        true.into()
    }
    fn TxSetScrollRange(&self, _: i32, _: i32, _: i32, _: BOOL) -> BOOL {
        true.into()
    }
    fn TxSetScrollPos(&self, _: i32, _: i32, _: BOOL) -> BOOL {
        true.into()
    }
    fn TxInvalidateRect(&self, _: *mut RECT, _: BOOL) {
        self.0.avisa();
    }
    fn TxViewChange(&self, _: BOOL) {
        self.0.avisa();
    }
    fn TxCreateCaret(&self, _: HBITMAP, _: i32, h: i32) -> BOOL {
        let (x, y, _) = self.0.cursor.get();
        self.0.cursor.set((x, y, h));
        true.into()
    }
    fn TxShowCaret(&self, v: BOOL) -> BOOL {
        self.0.cursor_visivel.set(v.as_bool());
        self.0.avisa();
        true.into()
    }
    fn TxSetCaretPos(&self, x: i32, y: i32) -> BOOL {
        let (_, _, h) = self.0.cursor.get();
        self.0.cursor.set((x, y, h));
        self.0.avisa();
        true.into()
    }
    fn TxSetTimer(&self, id: u32, ms: u32) -> BOOL {
        let est = Rc::downgrade(&self.0);
        let mut r = self.0.relogios.borrow_mut();
        r.entry(id).or_default().start(slint::TimerMode::Repeated, Duration::from_millis(ms.max(10) as u64), move || {
            let Some(e) = est.upgrade() else { return };
            let s = e.servico.borrow().clone();
            if let Some(s) = s {
                let mut l = LRESULT(0);
                let _ = unsafe { s.TxSendMessage(WM_TIMER, WPARAM(id as usize), LPARAM(0), &mut l) };
            }
        });
        true.into()
    }
    fn TxKillTimer(&self, id: u32) {
        // Só para: pode ser chamado de dentro do próprio relógio.
        if let Some(t) = self.0.relogios.borrow().get(&id) {
            t.stop();
        }
    }
    fn TxScrollWindowEx(&self, _: i32, _: i32, _: *mut RECT, _: *mut RECT, _: HRGN, _: *mut RECT, _: SCROLL_WINDOW_FLAGS) {
        self.0.avisa();
    }
    fn TxSetCapture(&self, _: BOOL) {}
    fn TxSetFocus(&self) {}
    fn TxSetCursor(&self, _: HCURSOR, texto: BOOL) {
        self.0.texto_no_mouse.set(texto.as_bool());
    }
    fn TxScreenToClient(&self, _: *mut POINT) -> BOOL {
        true.into()
    }
    fn TxClientToScreen(&self, _: *mut POINT) -> BOOL {
        true.into()
    }
    fn TxActivate(&self, velho: *mut i32) -> windows::core::Result<()> {
        if !velho.is_null() {
            unsafe { *velho = 0 };
        }
        Ok(())
    }
    fn TxDeactivate(&self, _: i32) -> windows::core::Result<()> {
        Ok(())
    }
    fn TxGetClientRect(&self, r: *mut RECT) -> windows::core::Result<()> {
        let (right, bottom) = self.0.area.get();
        unsafe { *r = RECT { left: 0, top: 0, right, bottom } };
        Ok(())
    }
    fn TxGetViewInset(&self, r: *mut RECT) -> windows::core::Result<()> {
        unsafe { *r = RECT::default() };
        Ok(())
    }
    fn TxGetCharFormat(&self, p: *const *const CHARFORMATW) -> windows::core::Result<()> {
        // A assinatura original é de saída (`const CHARFORMATW **`).
        unsafe { *(p as *mut *const CHARFORMATW) = &self.0.cf as *const CHARFORMAT2W as *const CHARFORMATW };
        Ok(())
    }
    fn TxGetParaFormat(&self, p: *const *const PARAFORMAT) -> windows::core::Result<()> {
        unsafe { *(p as *mut *const PARAFORMAT) = &self.0.pf as *const PARAFORMAT2 as *const PARAFORMAT };
        Ok(())
    }
    fn TxGetSysColor(&self, i: SYS_COLOR_INDEX) -> COLORREF {
        let c = self.0.cores.get();
        match i {
            COLOR_WINDOW => c[0],
            COLOR_WINDOWTEXT => c[1],
            COLOR_HIGHLIGHT => c[2],
            COLOR_HIGHLIGHTTEXT => c[3],
            i => COLORREF(unsafe { GetSysColor(i) }),
        }
    }
    fn TxGetBackStyle(&self, p: *mut TXTBACKSTYLE) -> windows::core::Result<()> {
        unsafe { *p = TXTBACK_OPAQUE };
        Ok(())
    }
    fn TxGetMaxLength(&self, p: *mut u32) -> windows::core::Result<()> {
        unsafe { *p = 0x7FFF_FFFE };
        Ok(())
    }
    fn TxGetScrollBars(&self, p: *mut u32) -> windows::core::Result<()> {
        let deitada = if self.0.quebra.get() { 0 } else { WS_HSCROLL.0 | ES_AUTOHSCROLL as u32 };
        unsafe { *p = WS_VSCROLL.0 | ES_AUTOVSCROLL as u32 | deitada };
        Ok(())
    }
    fn TxGetPasswordChar(&self) -> windows::core::Result<i8> {
        // S_FALSE: não é campo de senha.
        Err(windows::core::Error::from_hresult(S_FALSE))
    }
    fn TxGetAcceleratorPos(&self, p: *mut i32) -> windows::core::Result<()> {
        unsafe { *p = -1 };
        Ok(())
    }
    fn TxGetExtent(&self, p: *mut SIZE) -> windows::core::Result<()> {
        let (w, h) = self.0.area.get();
        let (dx, dy) = unsafe { (GetDeviceCaps(Some(self.0.dc), LOGPIXELSX), GetDeviceCaps(Some(self.0.dc), LOGPIXELSY)) };
        let hi = |v: i32, d: i32| (v as i64 * 2540 / d.max(1) as i64) as i32;
        unsafe { *p = SIZE { cx: hi(w, dx), cy: hi(h, dy) } };
        Ok(())
    }
    fn OnTxCharFormatChange(&self, _: *const CHARFORMATW) -> windows::core::Result<()> {
        Ok(())
    }
    fn OnTxParaFormatChange(&self, _: *const PARAFORMAT) -> windows::core::Result<()> {
        Ok(())
    }
    fn TxGetPropertyBits(&self, mascara: u32, p: *mut u32) -> windows::core::Result<()> {
        // Rico, várias linhas, guarda a seleção sem foco, quebra linhas e não arrasta por OLE.
        const LIGADOS: u32 = TXTBIT_RICHTEXT | TXTBIT_MULTILINE | TXTBIT_SAVESELECTION | TXTBIT_DISABLEDRAG;
        let q = if self.0.quebra.get() { TXTBIT_WORDWRAP } else { 0 };
        unsafe { *p = (LIGADOS | q) & mascara };
        Ok(())
    }
    fn TxNotify(&self, _: u32, _: *mut c_void) -> windows::core::Result<()> {
        Ok(())
    }
    fn TxImmGetContext(&self) -> HIMC {
        HIMC::default()
    }
    fn TxImmReleaseContext(&self, _: HIMC) {}
    fn TxGetSelectionBarWidth(&self, p: *mut i32) -> windows::core::Result<()> {
        unsafe { *p = 0 };
        Ok(())
    }
}

fn biblioteca() -> Result<HMODULE, String> {
    // Só da pasta do Windows, nunca da pasta do documento.
    unsafe { LoadLibraryExW(w!("msftedit.dll"), None, LOAD_LIBRARY_SEARCH_SYSTEM32) }.map_err(|e| format!("O editor de texto do Windows não abriu: {}", e.message()))
}

/// Letra e parágrafo de um documento novo: Calibri 11, espaço 1,15 e 10 pt depois.
fn padrao() -> (CHARFORMAT2W, PARAFORMAT2) {
    let mut cf = CHARFORMAT2W::default();
    cf.Base.cbSize = size_of::<CHARFORMAT2W>() as u32;
    cf.Base.dwMask = CFM_MASK(0xFFFF_FFFF);
    cf.Base.dwEffects = CFE_EFFECTS(CFE_AUTOCOLOR.0 | 0x0400_0000);
    cf.Base.yHeight = 220;
    cf.wWeight = 400;
    cf.Base.bCharSet = FONT_CHARSET(1);
    for (d, c) in cf.Base.szFaceName.iter_mut().zip("Calibri".encode_utf16()) {
        *d = c;
    }
    let mut pf = PARAFORMAT2::default();
    pf.Base.cbSize = size_of::<PARAFORMAT2>() as u32;
    pf.Base.dwMask = PARAFORMAT_MASK(0xFFFF_FFFF);
    pf.Base.wAlignment = PFA_LEFT;
    (cf, pf)
}

#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct Rolagem {
    pub pos: i32,
    pub total: i32,
    pub pagina: i32,
    pub pos_x: i32,
    pub total_x: i32,
}

pub struct Rico {
    est: Rc<Est>,
    s: ITextServices,
    /// Bitmap do último desenho e o que estava no DC antes dele.
    tela: RefCell<Option<Tela>>,
    /// O editor não conta esta referência: ela tem de durar mais que `s` (os campos caem na ordem).
    _host: ITextHost,
}

struct Tela {
    dc: HDC,
    bmp: HBITMAP,
    velho: HGDIOBJ,
    pts: *mut u8,
    w: i32,
    h: i32,
}
impl Tela {
    fn nova(w: i32, h: i32) -> Result<Tela, String> {
        unsafe {
            let dc = CreateCompatibleDC(None);
            let i = BITMAPINFO {
                bmiHeader: BITMAPINFOHEADER {
                    biSize: size_of::<BITMAPINFOHEADER>() as u32,
                    biWidth: w,
                    biHeight: -h,
                    biPlanes: 1,
                    biBitCount: 32,
                    ..Default::default()
                },
                ..Default::default()
            };
            let mut pts: *mut c_void = std::ptr::null_mut();
            match CreateDIBSection(Some(dc), &i, DIB_RGB_COLORS, &mut pts, None, 0) {
                Ok(bmp) if !pts.is_null() => {
                    let velho = SelectObject(dc, bmp.into());
                    Ok(Tela { dc, bmp, velho, pts: pts as *mut u8, w, h })
                }
                _ => {
                    let _ = DeleteDC(dc);
                    Err("Faltou memória para desenhar o texto.".into())
                }
            }
        }
    }
    fn imagem(&self) -> SharedPixelBuffer<Rgb8Pixel> {
        unsafe {
            let _ = GdiFlush();
            let mut b = SharedPixelBuffer::<Rgb8Pixel>::new(self.w as u32, self.h as u32);
            // SAFETY: a seção tem w*h pontos de 4 bytes e vive enquanto `self` existir.
            let o = std::slice::from_raw_parts(self.pts, self.w as usize * self.h as usize * 4);
            for (d, s) in b.make_mut_slice().iter_mut().zip(o.chunks_exact(4)) {
                *d = Rgb8Pixel { r: s[2], g: s[1], b: s[0] };
            }
            b
        }
    }
}
/// O editor do Windows guarda o cursor num lugar só para o programa todo. No app há um editor; nos
/// testes haveria vários ao mesmo tempo, então cada teste (uma thread) espera a vez.
#[cfg(test)]
fn um_por_vez() {
    use std::sync::{Mutex, MutexGuard};
    static VEZ: Mutex<()> = Mutex::new(());
    thread_local!(static MINHA: RefCell<Option<MutexGuard<'static, ()>>> = const { RefCell::new(None) });
    MINHA.with(|m| {
        m.borrow_mut().get_or_insert_with(|| VEZ.lock().unwrap_or_else(|e| e.into_inner()));
    });
}

/// Encolhe até caber em (w, h), tirando a média dos pontos: linha fina fica clara, não some.
pub fn reduz(b: SharedPixelBuffer<Rgb8Pixel>, w: u32, h: u32) -> SharedPixelBuffer<Rgb8Pixel> {
    let (bw, bh) = (b.width(), b.height());
    if w == 0 || h == 0 || (bw <= w && bh <= h) {
        return b;
    }
    let f = (bw as f64 / w as f64).max(bh as f64 / h as f64);
    let (nw, nh) = (((bw as f64 / f) as u32).max(1), ((bh as f64 / f) as u32).max(1));
    // Quanto de cada ponto antigo entra em cada ponto novo.
    let pesos = |n: u32, de: u32| -> Vec<Vec<(usize, f32)>> {
        let f = de as f64 / n as f64;
        (0..n)
            .map(|i| {
                let (a, z) = (i as f64 * f, (i + 1) as f64 * f);
                (a as usize..(z.ceil() as usize).min(de as usize)).map(|k| (k, (((k + 1) as f64).min(z) - (k as f64).max(a)) as f32)).filter(|p| p.1 > 1e-6).collect()
            })
            .collect()
    };
    let (px, py) = (pesos(nw, bw), pesos(nh, bh));
    let o = b.as_slice();
    // Primeiro na largura, depois na altura.
    let mut meio = vec![[0f32; 3]; nw as usize * bh as usize];
    for y in 0..bh as usize {
        let linha = &o[y * bw as usize..][..bw as usize];
        for (x, p) in px.iter().enumerate() {
            let m = &mut meio[y * nw as usize + x];
            for &(k, q) in p {
                let c = linha[k];
                m[0] += c.r as f32 * q;
                m[1] += c.g as f32 * q;
                m[2] += c.b as f32 * q;
            }
        }
    }
    let area = (bw as f32 / nw as f32) * (bh as f32 / nh as f32);
    let mut s = SharedPixelBuffer::<Rgb8Pixel>::new(nw, nh);
    let d = s.make_mut_slice();
    for (y, p) in py.iter().enumerate() {
        for x in 0..nw as usize {
            let mut c = [0f32; 3];
            for &(k, q) in p {
                let m = meio[k * nw as usize + x];
                (0..3).for_each(|i| c[i] += m[i] * q);
            }
            let v = |i: usize| (c[i] / area + 0.5).min(255.) as u8;
            d[y * nw as usize + x] = Rgb8Pixel { r: v(0), g: v(1), b: v(2) };
        }
    }
    s
}

impl Drop for Tela {
    fn drop(&mut self) {
        unsafe {
            SelectObject(self.dc, self.velho);
            let _ = DeleteObject(self.bmp.into());
            let _ = DeleteDC(self.dc);
        }
    }
}

impl Drop for Rico {
    fn drop(&mut self) {
        // O serviço segura o anfitrião e vice-versa: desfaz o laço.
        self.est.servico.borrow_mut().take();
        self.est.relogios.borrow_mut().clear();
        self.est.mudou.borrow_mut().take();
    }
}

impl Rico {
    pub fn novo() -> Result<Rico, String> {
        #[cfg(test)]
        um_por_vez();
        let lib = biblioteca()?;
        let (cf, pf) = padrao();
        let est = Rc::new(Est {
            dc: unsafe { CreateCompatibleDC(None) },
            area: Cell::new((600, 400)),
            quebra: Cell::new(true),
            cf,
            pf,
            cores: Cell::new([cr([255; 3]), cr([0; 3]), COLORREF(unsafe { GetSysColor(COLOR_HIGHLIGHT) }), COLORREF(unsafe { GetSysColor(COLOR_HIGHLIGHTTEXT) })]),
            cursor: Cell::new((0, 0, 16)),
            cursor_visivel: Cell::new(false),
            ppp: Cell::new(96.),
            texto_no_mouse: Cell::new(true),
            relogios: RefCell::default(),
            servico: RefCell::default(),
            mudou: RefCell::default(),
        });
        let host: ITextHost = Anfitriao(est.clone()).into();
        type Cria = unsafe extern "system" fn(*mut c_void, *mut c_void, *mut *mut c_void) -> HRESULT;
        let s = unsafe {
            let f = GetProcAddress(lib, s!("CreateTextServices")).ok_or("O Windows não oferece o editor sem janela.")?;
            // SAFETY: assinatura documentada em textserv.h.
            let f: Cria = std::mem::transmute(f);
            let mut p = std::ptr::null_mut();
            f(std::ptr::null_mut(), host.as_raw(), &mut p).ok().map_err(|e| e.message())?;
            let u = IUnknown::from_raw(p);
            let mut q = std::ptr::null_mut();
            u.query(&IID_TEXT_SERVICES, &mut q).ok().map_err(|e| e.message())?;
            ITextServices::from_raw(q)
        };
        *est.servico.borrow_mut() = Some(s.clone());
        let r = Rico { est, s, tela: RefCell::new(None), _host: host };
        unsafe {
            r.s.OnTxInPlaceActivate(std::ptr::null_mut()).map_err(|e| e.message())?;
        }
        r.msg(EM_MASCARA, 0, 0);
        r.msg(EM_LIMITE_TEXTO, 0, 0x7FFF_FFFE);
        r.msg(EM_LIMITE_DESFAZER, 1000, 0);
        Ok(r)
    }

    pub fn ao_mudar(&self, f: impl Fn() + 'static) {
        *self.est.mudou.borrow_mut() = Some(Rc::new(f));
    }

    pub fn msg(&self, m: u32, wp: usize, lp: isize) -> isize {
        let mut r = LRESULT(0);
        let _ = unsafe { self.s.TxSendMessage(m, WPARAM(wp), LPARAM(lp), &mut r) };
        r.0
    }

    pub fn cores(&self, c: &Cores) {
        let n = [cr(c.papel), cr(c.tinta), cr(c.marca), cr(c.na_marca)];
        if self.est.cores.replace(n) != n {
            self.msg(WM_SYSCOLORCHANGE, 0, 0);
            self.est.avisa();
        }
    }

    // -------------------------------------------------------- tamanho e desenho

    /// Pontos de tela por polegada que o editor usa sem zoom.
    fn dpi(&self) -> i32 {
        unsafe { GetDeviceCaps(Some(self.est.dc), LOGPIXELSX) }.max(1)
    }

    /// `ppp`: pontos de tela por polegada de papel, já com zoom e escala do monitor.
    pub fn tamanho(&self, w: i32, h: i32, ppp: f32) {
        let area = (w.clamp(16, 12_000), h.clamp(16, 8_000));
        let z = ((ppp * 1000. / self.dpi() as f32).round() as usize).clamp(20, 60_000);
        self.est.area.set(area);
        self.est.ppp.set(ppp);
        self.msg(EM_ZOOM, z, 1000);
        self.avisa_bits(TXTBIT_CLIENTRECTCHANGE | TXTBIT_EXTENTCHANGE, u32::MAX);
        self.est.avisa();
    }
    fn avisa_bits(&self, mascara: u32, valor: u32) {
        let _ = unsafe { self.s.OnTxPropertyBitsChange(mascara, mascara & valor) };
    }
    /// Quebrar as linhas na largura, ou deixar correr para o lado.
    pub fn quebra(&self, v: bool) {
        if self.est.quebra.replace(v) != v {
            self.avisa_bits(TXTBIT_WORDWRAP | TXTBIT_SCROLLBARCHANGE, if v { u32::MAX } else { TXTBIT_SCROLLBARCHANGE });
            self.est.avisa();
        }
    }

    pub fn pinta(&self) -> Result<SharedPixelBuffer<Rgb8Pixel>, String> {
        let (w, h) = self.est.area.get();
        let mut t = self.tela.borrow_mut();
        if t.as_ref().is_none_or(|t| (t.w, t.h) != (w, h)) {
            *t = Some(Tela::nova(w, h)?);
        }
        let Some(t) = t.as_ref() else { return Err("Faltou memória para desenhar o texto.".into()) };
        let mut r = RECTL { left: 0, top: 0, right: w, bottom: h };
        unsafe {
            self.s
                .TxDraw(DVASPECT_CONTENT, 0, std::ptr::null_mut(), std::ptr::null_mut(), t.dc, HDC::default(), &mut r, std::ptr::null_mut(), std::ptr::null_mut(), 0, 0, 0)
                .map_err(|e| format!("O texto não pôde ser desenhado: {}", e.message()))?;
        }
        Ok(t.imagem())
    }

    pub fn foco(&self, tem: bool) {
        unsafe {
            let _ = if tem { self.s.OnTxUIActivate() } else { self.s.OnTxUIDeactivate() };
        }
        self.msg(if tem { WM_SETFOCUS } else { WM_KILLFOCUS }, 0, 0);
    }

    /// (x, y, altura) do cursor, se ele deve aparecer.
    pub fn cursor(&self) -> Option<(i32, i32, i32)> {
        if !self.est.cursor_visivel.get() {
            return None;
        }
        let (x, y, h) = self.est.cursor.get();
        let (a, b) = self.sel();
        // Às vezes o editor guarda o cursor longe da tela, com 1 ponto de altura.
        let escondido = h <= 1 || y <= -30_000;
        if a != b && !escondido {
            return Some((x, y, h));
        }
        // O editor pode avisar a posição nova só no desenho seguinte: a do texto é a que vale.
        let mut p = POINT::default();
        self.msg(EM_POSICAO, &mut p as *mut _ as usize, b as isize);
        if escondido {
            // Altura da linha pela letra: o tamanho dela mais a folga de costume.
            let alto = self.letra().Base.yHeight as f32 / 20. * self.est.ppp.get() / 72. * 1.22;
            return Some((p.x, p.y, (alto as i32).max(4)));
        }
        if (p.y - y).abs() < h.max(4) {
            return Some((p.x, y, h));
        }
        // No fim de uma linha dobrada, a mesma posição cabe em dois lugares: vale o do editor.
        if y > p.y {
            // Linha alta (com figura): o cursor fica no pé dela, e `p` é o topo.
            let mesma = self.linha_de(self.letra_em(p.x, y + h / 2)) == self.linha_de(b);
            return Some((p.x, if mesma { y } else { p.y }, h));
        }
        let dobra = y < p.y && a > 0 && !matches!(self.codigo_em(a - 1), 0x0A | 0x0B | 0x0C | 0x0D);
        Some(if dobra { (x, y, h) } else { (p.x, p.y, h) })
    }
    fn linha_de(&self, i: i32) -> isize {
        self.msg(EM_LINHA, 0, i as isize)
    }
    fn codigo_em(&self, i: i32) -> u16 {
        let mut b = [0u16; 4];
        let r = TEXTRANGEW { chrg: CHARRANGE { cpMin: i, cpMax: i + 1 }, lpstrText: windows::core::PWSTR(b.as_mut_ptr()) };
        self.msg(EM_TRECHO, 0, &r as *const _ as isize);
        b[0]
    }
    pub fn mouse_no_texto(&self) -> bool {
        self.est.texto_no_mouse.get()
    }

    pub fn rolagem(&self) -> Rolagem {
        let (mut min, mut max, mut pos, mut pag, mut lig) = (0, 0, 0, 0, BOOL(0));
        let mut total_x = 0;
        let mut p = POINT::default();
        unsafe {
            if !self.est.quebra.get() {
                let _ = self.s.TxGetHScroll(&mut min, &mut total_x, &mut pos, &mut pag, &mut lig);
            }
            let _ = self.s.TxGetVScroll(&mut min, &mut max, &mut pos, &mut pag, &mut lig);
        }
        self.msg(EM_ROLAGEM, 0, &mut p as *mut _ as isize);
        Rolagem { pos: p.y, total: max.max(pag), pagina: pag.max(1), pos_x: p.x, total_x }
    }
    pub fn rola_para(&self, x: i32, y: i32) {
        let r = self.rolagem();
        let p = POINT { x: x.clamp(0, (r.total_x - self.est.area.get().0).max(0)), y: y.clamp(0, (r.total - r.pagina).max(0)) };
        self.msg(EM_POE_ROLAGEM, 0, &p as *const _ as isize);
        self.est.avisa();
    }

    // -------------------------------------------------------- teclado e mouse

    /// O editor pergunta ao Windows quais teclas estão apertadas; aqui a resposta é a que veio
    /// com o evento, só enquanto `f` roda e só nesta thread.
    fn com_teclas(&self, ctrl: bool, shift: bool, f: impl FnOnce()) {
        use windows::Win32::UI::Input::KeyboardAndMouse::*;
        let mut antes = [0u8; 256];
        let _ = unsafe { GetKeyboardState(&mut antes) };
        let mut k = antes;
        for (t, v) in [(VK_CONTROL, ctrl), (VK_LCONTROL, ctrl), (VK_RCONTROL, false), (VK_SHIFT, shift), (VK_LSHIFT, shift), (VK_RSHIFT, false), (VK_MENU, false), (VK_LMENU, false), (VK_RMENU, false)] {
            k[t.0 as usize] = if v { 0x80 } else { 0 };
        }
        let _ = unsafe { SetKeyboardState(&k) };
        f();
        let _ = unsafe { SetKeyboardState(&antes) };
    }
    /// Teclas de andar e apagar.
    pub fn tecla(&self, vk: u16, ctrl: bool, shift: bool) {
        self.com_teclas(ctrl, shift, || {
            self.msg(WM_KEYDOWN, vk as usize, 1);
            self.msg(WM_KEYUP, vk as usize, 0xC000_0001);
        });
    }
    pub fn digita(&self, t: &str) {
        self.com_teclas(false, false, || {
            for u in t.encode_utf16() {
                // O Enter vale na descida da tecla; como letra, o editor ignora.
                if u == b'\n' as u16 || u == b'\r' as u16 {
                    self.msg(WM_KEYDOWN, 0x0D, 1);
                    self.msg(WM_KEYUP, 0x0D, 0xC000_0001);
                } else {
                    self.msg(WM_CHAR, u as usize, 1);
                }
            }
        });
    }
    pub fn mouse(&self, m: u32, x: i32, y: i32, apertado: bool, ctrl: bool, shift: bool) {
        let l = ((y as i16 as u16 as u32) << 16 | x as i16 as u16 as u32) as i32 as isize;
        let teclas = apertado as usize | (shift as usize) << 2 | (ctrl as usize) << 3;
        self.com_teclas(ctrl, shift, || {
            self.msg(m, teclas, l);
        });
    }
    pub fn passa_mouse(&self, x: i32, y: i32) {
        let (w, h) = self.est.area.get();
        let mut r = RECT { left: 0, top: 0, right: w, bottom: h };
        unsafe {
            let _ = self.s.OnTxSetCursor(DVASPECT_CONTENT, -1, std::ptr::null_mut(), std::ptr::null_mut(), self.est.dc, HDC::default(), &mut r, x, y);
        }
    }
    /// Posição do texto que fica mais perto do ponto.
    pub fn letra_em(&self, x: i32, y: i32) -> i32 {
        let p = POINTL { x, y };
        self.msg(EM_CHARFROMPOS, 0, &p as *const _ as isize) as i32
    }

    // -------------------------------------------------------- texto e seleção

    pub fn sel(&self) -> (i32, i32) {
        let mut c = CHARRANGE::default();
        self.msg(EM_GETSEL_EX, 0, &mut c as *mut _ as isize);
        (c.cpMin, c.cpMax)
    }
    pub fn seleciona(&self, a: i32, b: i32) {
        self.marca(a, b);
        self.mostra_cursor();
    }
    /// Seleciona sem rolar a tela.
    pub fn marca(&self, a: i32, b: i32) {
        let c = CHARRANGE { cpMin: a, cpMax: b };
        self.msg(EM_SETSEL_EX, 0, &c as *const _ as isize);
    }
    pub fn mostra_cursor(&self) {
        self.msg(EM_SCROLLCARET, 0, 0);
    }
    pub fn troca_sel(&self, t: &str) {
        let v: Vec<u16> = t.encode_utf16().chain([0]).collect();
        self.msg(EM_REPLACESEL, 1, v.as_ptr() as isize);
    }
    /// Tamanho em unidades UTF-16.
    pub fn tam(&self) -> i32 {
        // GTL_PRECISE | GTL_NUMCHARS, página 1200 (Unicode)
        let g = GETTEXTLENGTHEX { flags: GETTEXTLENGTHEX_FLAGS(2 | 8), codepage: 1200 };
        self.msg(EM_TAMANHO, &g as *const _ as usize, 0) as i32
    }

    pub fn acha(&self, t: &str, de: i32, ate: i32, caso: bool, palavra: bool) -> Option<(i32, i32)> {
        if t.is_empty() {
            return None;
        }
        let v: Vec<u16> = t.encode_utf16().chain([0]).collect();
        let mut f = FINDTEXTEXW { chrg: CHARRANGE { cpMin: de, cpMax: ate }, lpstrText: windows::core::PCWSTR(v.as_ptr()), chrgText: CHARRANGE::default() };
        // FR_DOWN só quando anda para a frente.
        let op = (ate == -1 || ate >= de) as usize | (palavra as usize) << 1 | (caso as usize) << 2;
        let r = self.msg(EM_ACHA, op, &mut f as *mut _ as isize);
        let c = f.chrgText;
        (r >= 0 && c.cpMax > c.cpMin).then_some((c.cpMin, c.cpMax))
    }

    fn doc(&self) -> Option<windows::Win32::UI::Controls::RichEdit::ITextDocument> {
        let mut p: *mut c_void = std::ptr::null_mut();
        self.msg(EM_OLE, 0, &mut p as *mut _ as isize);
        if p.is_null() {
            return None;
        }
        // SAFETY: a mensagem entrega um IRichEditOle com a referência já contada.
        unsafe { IUnknown::from_raw(p) }.cast().ok()
    }

    /// Tudo que `f` mudar vira um passo só no desfazer.
    pub fn num_passo<T>(&self, f: impl FnOnce() -> T) -> T {
        let d = self.doc();
        if let Some(d) = &d {
            let _ = unsafe { d.BeginEditCollection() };
        }
        let r = f();
        if let Some(d) = &d {
            let _ = unsafe { d.EndEditCollection() };
        }
        r
    }

    pub fn desfaz(&self) {
        self.msg(EM_UNDO, 0, 0);
    }
    pub fn refaz(&self) {
        self.msg(EM_REFAZ, 0, 0);
    }
    pub fn pode(&self) -> (bool, bool) {
        (self.msg(EM_CANUNDO, 0, 0) != 0, self.msg(EM_PODE_REFAZER, 0, 0) != 0)
    }
    pub fn mudado(&self) -> bool {
        self.msg(EM_GETMODIFY, 0, 0) != 0
    }
    pub fn poe_mudado(&self, v: bool) {
        self.msg(EM_SETMODIFY, v as usize, 0);
    }

    // -------------------------------------------------------- entrar e sair

    pub fn poe_rtf(&self, b: &[u8], so_sel: bool) -> Result<(), String> {
        entra(b, SF_RTF_ | if so_sel { SFF_SELECAO } else { 0 }, |m, w, l| self.msg(m, w, l))
    }
    /// Troca o documento inteiro por texto simples, com a letra padrão.
    pub fn poe_texto(&self, t: &str) -> Result<(), String> {
        let b: Vec<u8> = t.encode_utf16().flat_map(u16::to_le_bytes).collect();
        entra(&b, SF_TEXTO | SF_UNICODE_, |m, w, l| self.msg(m, w, l))
    }
    pub fn rtf(&self, so_sel: bool) -> Result<Vec<u8>, String> {
        self.sai(SF_RTF_ | if so_sel { SFF_SELECAO } else { 0 })
    }
    /// Só o texto que se vê (sem os endereços escondidos dos links).
    pub fn texto(&self, so_sel: bool) -> String {
        // GTL_PRECISE | GTL_NUMCHARS: o documento todo cabe, com folga para CR LF.
        let n = self.tam().max(0) as usize * 2 + 16;
        let mut b = vec![0u16; n];
        // GT_USECRLF | GT_NOHIDDENTEXT | (GT_SELECTION)
        let g = GETTEXTEX { cb: (n * 2) as u32, flags: GETTEXTEX_FLAGS(1 | 8 | if so_sel { 2 } else { 0 }), codepage: 1200, ..Default::default() };
        let k = self.msg(EM_TEXTO, &g as *const _ as usize, b.as_mut_ptr() as isize).max(0) as usize;
        String::from_utf16_lossy(&b[..k.min(n)])
    }
    fn sai(&self, tipo: usize) -> Result<Vec<u8>, String> {
        unsafe extern "system" fn junta(dado: usize, b: *mut u8, n: i32, feito: *mut i32) -> u32 {
            unsafe {
                // SAFETY: `dado` é o Vec abaixo, vivo durante a mensagem.
                let v = &mut *(dado as *mut Vec<u8>);
                if v.len() + n.max(0) as usize > 1 << 30 {
                    return 1;
                }
                v.extend(std::slice::from_raw_parts(b, n.max(0) as usize));
                *feito = n;
            }
            0
        }
        let mut v: Vec<u8> = vec![];
        let mut e = EDITSTREAM { dwCookie: &mut v as *mut _ as usize, dwError: 0, pfnCallback: Some(junta) };
        self.msg(EM_SAI, tipo, &mut e as *mut _ as isize);
        let erro = e.dwError;
        if erro != 0 { Err("O texto é grande demais para gravar.".into()) } else { Ok(v) }
    }

    // -------------------------------------------------------- formatação

    pub fn letra(&self) -> CHARFORMAT2W {
        let mut c = CHARFORMAT2W::default();
        c.Base.cbSize = size_of::<CHARFORMAT2W>() as u32;
        self.msg(EM_CF_LE, 1, &mut c as *mut _ as isize);
        c
    }
    pub fn poe_letra(&self, c: &mut CHARFORMAT2W) {
        c.Base.cbSize = size_of::<CHARFORMAT2W>() as u32;
        self.msg(EM_CF_POE, 1, c as *mut _ as isize);
    }
    /// Muda só estes efeitos (`CFM_*` e `CFE_*`).
    pub fn efeito(&self, mascara: u32, ligados: u32) {
        let mut c = CHARFORMAT2W::default();
        c.Base.dwMask = CFM_MASK(mascara);
        c.Base.dwEffects = CFE_EFFECTS(ligados);
        self.poe_letra(&mut c);
    }
    /// Aumenta ou diminui a letra, no passo do Windows.
    pub fn cresce(&self, passos: i32) {
        self.msg(EM_LETRA_MAIOR, passos as isize as usize, 0);
    }
    pub fn par(&self) -> PARAFORMAT2 {
        let mut p = PARAFORMAT2::default();
        p.Base.cbSize = size_of::<PARAFORMAT2>() as u32;
        self.msg(EM_PF_LE, 0, &mut p as *mut _ as isize);
        p
    }
    pub fn poe_par(&self, p: &mut PARAFORMAT2) {
        p.Base.cbSize = size_of::<PARAFORMAT2>() as u32;
        self.msg(EM_PF_POE, 0, p as *mut _ as isize);
    }

    /// Documento em branco, com a letra e o espaço de um novo do WordPad.
    pub fn limpa(&self) -> Result<(), String> {
        self.poe_texto("")?;
        let (mut c, mut p) = padrao();
        c.Base.dwMask = CFM_MASK(c.Base.dwMask.0 & !0x2000_0000); // sem mexer em objetos
        self.msg(EM_CF_POE, 4, &mut c as *mut _ as isize);
        p.Base.dwMask = PARAFORMAT_MASK(PFM_SPACEAFTER.0 | PFM_LINESPACING.0 | PFM_STARTINDENT.0 | PFM_OFFSET.0 | PFM_RIGHTINDENT.0 | PFM_ALIGNMENT.0 | PFM_NUMBERING.0);
        p.dySpaceAfter = 200;
        p.dyLineSpacing = 23;
        p.bLineSpacingRule = 5;
        self.poe_par(&mut p);
        self.zera_historico();
        Ok(())
    }
    pub fn zera_historico(&self) {
        self.msg(EM_EMPTYUNDOBUFFER, 0, 0);
        self.poe_mudado(false);
    }
}

/// Manda bytes para um RichEdit, com ou sem janela.
fn entra(b: &[u8], tipo: usize, manda: impl Fn(u32, usize, isize) -> isize) -> Result<(), String> {
    struct Resto<'a>(&'a [u8]);
    unsafe extern "system" fn da(dado: usize, b: *mut u8, n: i32, feito: *mut i32) -> u32 {
        unsafe {
            // SAFETY: `dado` é o Resto abaixo, vivo durante a mensagem.
            let r = &mut *(dado as *mut Resto);
            let k = r.0.len().min(n.max(0) as usize);
            std::ptr::copy_nonoverlapping(r.0.as_ptr(), b, k);
            r.0 = &r.0[k..];
            *feito = k as i32;
        }
        0
    }
    let mut r = Resto(b);
    let mut e = EDITSTREAM { dwCookie: &mut r as *mut _ as usize, dwError: 0, pfnCallback: Some(da) };
    manda(EM_ENTRA, tipo, &mut e as *mut _ as isize);
    let erro = e.dwError;
    if erro != 0 { Err("O editor não conseguiu ler o documento.".into()) } else { Ok(()) }
}

// ------------------------------------------------------------ páginas (visualizar e imprimir)

/// Um RichEdit com janela que nunca aparece: só ele sabe dividir o texto em páginas.
pub struct Paginador {
    h: HWND,
    pub papel: Papel,
    pub numerar: bool,
}

impl Paginador {
    pub fn novo(rtf: &[u8], papel: Papel, numerar: bool) -> Result<Paginador, String> {
        biblioteca()?;
        let h = unsafe {
            CreateWindowExW(
                WINDOW_EX_STYLE(0),
                w!("RICHEDIT50W"),
                w!(""),
                WINDOW_STYLE(ES_MULTILINE as u32),
                0,
                0,
                100,
                100,
                Some(HWND_MESSAGE),
                None,
                None,
                None,
            )
        }
        .map_err(|e| format!("Não deu para preparar as páginas: {}", e.message()))?;
        let p = Paginador { h, papel, numerar };
        p.msg(EM_LIMITE_TEXTO, 0, 0x7FFF_FFFE);
        entra(rtf, SF_RTF_, |m, w, l| p.msg(m, w, l))?;
        Ok(p)
    }
    fn msg(&self, m: u32, w: usize, l: isize) -> isize {
        unsafe { SendMessageW(self.h, m, Some(WPARAM(w)), Some(LPARAM(l))).0 }
    }

    /// Desenha a página que começa em `de` e devolve onde começa a próxima.
    /// `canto`: o que a impressora não alcança, em twips.
    fn formata(&self, dc: HDC, alvo: HDC, de: i32, canto: (i32, i32), desenha: bool) -> i32 {
        let p = &self.papel;
        let folha = RECT { left: -canto.0, top: -canto.1, right: p.w - canto.0, bottom: p.h - canto.1 };
        let mut f = FORMATRANGE {
            hdc: dc,
            hdcTarget: alvo,
            rc: RECT { left: p.esq - canto.0, top: p.cima - canto.1, right: p.w - p.dir - canto.0, bottom: p.h - p.baixo - canto.1 },
            rcPage: folha,
            chrg: CHARRANGE { cpMin: de, cpMax: -1 },
        };
        self.msg(EM_FORMATA, desenha as usize, &mut f as *mut _ as isize) as i32
    }

    /// Onde começa cada página.
    pub fn paginas(&self, alvo: Option<HDC>) -> Vec<i32> {
        let g = GETTEXTLENGTHEX { flags: GETTEXTLENGTHEX_FLAGS(2 | 8), codepage: 1200 };
        let fim = self.msg(EM_TAMANHO, &g as *const _ as usize, 0) as i32;
        let dc = unsafe { CreateCompatibleDC(None) };
        let alvo = alvo.unwrap_or(dc);
        let mut v = vec![0];
        let mut de = 0;
        while v.len() < 20_000 {
            let n = self.formata(alvo, alvo, de, (0, 0), false);
            if n <= de || n >= fim {
                break;
            }
            v.push(n);
            de = n;
        }
        self.msg(EM_FORMATA, 0, 0);
        unsafe {
            let _ = DeleteDC(dc);
        }
        v
    }

    fn numero(&self, dc: HDC, n: usize, canto: (i32, i32)) {
        if !self.numerar {
            return;
        }
        unsafe {
            let (dx, dy) = (GetDeviceCaps(Some(dc), LOGPIXELSX), GetDeviceCaps(Some(dc), LOGPIXELSY));
            let px = |t: i32, d: i32| (t as i64 * d as i64 / 1440) as i32;
            let f = CreateFontW(-px(200, dy), 0, 0, 0, 400, 0, 0, 0, FONT_CHARSET(1), OUT_DEFAULT_PRECIS, CLIP_DEFAULT_PRECIS, CLEARTYPE_QUALITY, 0, w!("Calibri"));
            let velha = SelectObject(dc, f.into());
            SetBkMode(dc, TRANSPARENT);
            SetTextAlign(dc, TA_CENTER | TA_BASELINE);
            let t: Vec<u16> = n.to_string().encode_utf16().collect();
            let _ = TextOutW(dc, px(self.papel.w / 2 - canto.0, dx), px(self.papel.h - self.papel.baixo / 2 - canto.1, dy), &t);
            SelectObject(dc, velha);
            let _ = DeleteObject(f.into());
        }
    }

    /// Imagem da página `n` (a partir de 1), na resolução da tela.
    pub fn imagem(&self, n: usize, de: i32) -> Result<SharedPixelBuffer<Rgb8Pixel>, String> {
        unsafe {
            let ref_dc = CreateCompatibleDC(None);
            let d = GetDeviceCaps(Some(ref_dc), LOGPIXELSX).max(1);
            let _ = DeleteDC(ref_dc);
            let px = |t: i32| (t as i64 * d as i64 / 1440).clamp(1, 8000) as i32;
            let t = Tela::nova(px(self.papel.w), px(self.papel.h))?;
            std::ptr::write_bytes(t.pts, 0xFF, t.w as usize * t.h as usize * 4);
            self.formata(t.dc, t.dc, de, (0, 0), true);
            self.msg(EM_FORMATA, 0, 0);
            self.numero(t.dc, n, (0, 0));
            Ok(t.imagem())
        }
    }

    /// Manda para a impressora as páginas pedidas (de 1 em diante).
    pub fn imprime(&self, dc: HDC, titulo: &str, quais: impl Fn(usize) -> bool) -> Result<(), String> {
        use windows::Win32::Storage::Xps::{AbortDoc, DOCINFOW, EndDoc, EndPage, StartDocW, StartPage};
        unsafe {
            let c = |i| GetDeviceCaps(Some(dc), i);
            let tw = |v: i32, d: i32| (v as i64 * 1440 / d.max(1) as i64) as i32;
            let canto = (tw(c(PHYSICALOFFSETX), c(LOGPIXELSX)), tw(c(PHYSICALOFFSETY), c(LOGPIXELSY)));
            let pags = self.paginas(Some(dc));
            let nome = windows::core::HSTRING::from(titulo);
            let d = DOCINFOW { cbSize: size_of::<DOCINFOW>() as i32, lpszDocName: windows::core::PCWSTR(nome.as_ptr()), ..zeroed() };
            if StartDocW(dc, &d) <= 0 {
                return Err("O Windows recusou o trabalho de impressão.".into());
            }
            for (i, de) in pags.iter().enumerate().filter(|(i, _)| quais(i + 1)) {
                if StartPage(dc) <= 0 {
                    AbortDoc(dc);
                    return Err("A impressão foi interrompida.".into());
                }
                self.formata(dc, dc, *de, canto, true);
                self.numero(dc, i + 1, canto);
                if EndPage(dc) <= 0 {
                    AbortDoc(dc);
                    return Err("A impressora não aceitou a página.".into());
                }
            }
            self.msg(EM_FORMATA, 0, 0);
            EndDoc(dc);
            Ok(())
        }
    }
}
impl Drop for Paginador {
    fn drop(&mut self) {
        let _ = unsafe { DestroyWindow(self.h) };
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::modelo::*;
    use crate::rtf;

    fn com(d: &Doc) -> Rico {
        let r = Rico::novo().unwrap();
        r.poe_rtf(&rtf::grava(d), false).unwrap();
        r
    }
    fn volta(r: &Rico) -> Doc {
        rtf::ler(&r.rtf(false).unwrap()).unwrap().0
    }

    /// O que entra no editor sai igual, naquilo que o app promete guardar.
    #[test]
    fn o_editor_guarda_o_que_prometemos() {
        let d = exemplo::completo();
        let v = volta(&com(&d));
        assert_eq!(v.essencia(), d.essencia());
        assert_eq!(v.imagens(), 1);
        let pars = |d: &Doc| {
            let mut v = vec![];
            d.cada_par(&mut |p| v.push(p.clone()));
            v
        };
        for (a, b) in pars(&v).iter().zip(pars(&d)) {
            assert_eq!(a.texto(), b.texto());
            assert_eq!((a.alinha, a.esq, a.dir, a.primeira), (b.alinha, b.esq, b.dir, b.primeira), "{}", b.texto());
            assert_eq!((a.antes, a.depois, a.linha, &a.tabs, a.lista, a.nova_pagina), (b.antes, b.depois, b.linha, &b.tabs, b.lista, b.nova_pagina), "{}", b.texto());
            // Letra por letra: o editor parte o trecho quando a fonte não tem a letra.
            let soltas = |p: &Paragrafo| {
                let mut v = vec![];
                for i in &p.itens {
                    if let Item::Texto(l, t) = i {
                        v.extend(t.chars().map(|c| (c, l.link.clone(), l.realce, l.negrito, l.italico, l.riscado)));
                    }
                }
                v
            };
            assert_eq!(soltas(a), soltas(&b));
            if a.itens.len() != b.itens.len() {
                continue;
            }
            for (x, y) in a.itens.iter().zip(&b.itens) {
                match (x, y) {
                    (Item::Imagem(x), Item::Imagem(y)) => assert!((x.w - y.w).abs() < 30 && (x.h - y.h).abs() < 30, "{} {}", x.w, x.h),
                    // Letras que a fonte não tem ganham outra fonte, e link ganha a cor dele.
                    (Item::Texto(x, _), Item::Texto(y, t)) if t.is_ascii() && y.link.is_none() => assert_eq!(x, y),
                    _ => {}
                }
            }
        }
        assert!(v.blocos.iter().any(|b| matches!(b, Bloco::Tabela(t) if t.len() == 2 && t[0].len() == 2)));
    }

    #[test]
    fn digitar_desfazer_e_formatar() {
        let r = Rico::novo().unwrap();
        r.limpa().unwrap();
        r.foco(true);
        r.digita("olá\nmundo 😀");
        assert_eq!(r.texto(false).replace("\r\n", "\n"), "olá\nmundo 😀");
        assert!(r.mudado() && r.pode().0);
        r.seleciona(0, 3);
        r.efeito(CFM_BOLD.0, CFE_BOLD.0);
        let Bloco::Par(p) = &volta(&r).blocos[0] else { panic!() };
        assert!(matches!(&p.itens[0], Item::Texto(l, t) if l.negrito && t == "olá"), "{p:?}");
        assert_eq!((p.depois, p.linha), (200, Linha::Vezes(276)));
        r.tecla(0x2E, false, false); // Delete
        assert_eq!(r.texto(false).replace("\r\n", "\n"), "\nmundo 😀");
        r.desfaz();
        assert_eq!(r.texto(false).replace("\r\n", "\n"), "olá\nmundo 😀");
        r.seleciona(-1, -1);
        let fim = r.tam();
        r.seleciona(fim, fim);
        r.tecla(0x08, false, false); // Backspace
        assert!(!r.texto(false).contains('😀'));
    }

    #[test]
    fn cursor_acompanha_o_texto() {
        let r = Rico::novo().unwrap();
        r.limpa().unwrap();
        r.tamanho(400, 300, 96.);
        r.foco(true);
        r.pinta().unwrap();
        let (x0, y0, _) = r.cursor().unwrap();
        r.digita("oi");
        r.pinta().unwrap();
        let (x1, y1, h) = r.cursor().unwrap();
        assert!(x1 > x0 + 5 && y1 == y0 && h > 8, "{x0} {x1} {y0} {y1} {h}");
        r.digita("\n");
        r.pinta().unwrap();
        let (x2, y2, _) = r.cursor().unwrap();
        assert!(x2 < x1 && y2 > y1, "{x1} {x2} {y1} {y2}");
        // Ao lado de uma figura alta, o cursor fica no pé da linha, junto das letras.
        r.poe_rtf(b"{\\rtf1{\\pict\\pngblip\\picwgoal1500\\pichgoal1800 89504e470d0a1a0a0000000d49484452000000010000000108060000001f15c4890000000d49444154789c6360f8cfc0000003010100c9fe92ef0000000049454e44ae426082}ab\\par}", false).unwrap();
        r.pinta().unwrap();
        let fim = r.tam() - 1;
        r.seleciona(fim, fim);
        r.pinta().unwrap();
        let (_, y3, h3) = r.cursor().unwrap();
        assert!(y3 > 80 && h3 < 40, "{y3} {h3} {fim} {:?}", r.est.cursor.get());
        // Parágrafo centralizado: o cursor vai para o meio.
        let r = com(&exemplo::completo());
        r.tamanho(600, 300, 96.);
        r.foco(true);
        r.pinta().unwrap();
        assert!(r.cursor().unwrap().0 > 50);
    }

    #[test]
    fn reduzir_nao_some_com_linha() {
        let mut b = SharedPixelBuffer::<Rgb8Pixel>::new(100, 50);
        for (i, p) in b.make_mut_slice().iter_mut().enumerate() {
            *p = if i % 100 == 33 { Rgb8Pixel { r: 0, g: 0, b: 0 } } else { Rgb8Pixel { r: 255, g: 255, b: 255 } };
        }
        let r = reduz(b.clone(), 47, 40);
        assert_eq!((r.width(), r.height()), (47, 23));
        for l in r.as_slice().chunks(47) {
            assert!(l.iter().any(|p| p.r < 200));
            assert_eq!((l[0].r, l[46].r), (255, 255));
        }
        assert_eq!(reduz(b, 200, 200).width(), 100);
    }

    #[test]
    fn localizar() {
        let r = Rico::novo().unwrap();
        r.poe_texto("Casa casa casaco CASA").unwrap();
        assert_eq!(r.acha("casa", 0, -1, false, false), Some((0, 4)));
        assert_eq!(r.acha("casa", 1, -1, true, false), Some((5, 9)));
        assert_eq!(r.acha("casa", 9, -1, false, true), Some((17, 21)));
        assert_eq!(r.acha("casa", 17, 0, false, false), Some((10, 14)), "para trás");
        assert_eq!(r.acha("rua", 0, -1, false, false), None);
    }

    #[test]
    fn varias_trocas_num_desfazer_so() {
        let r = Rico::novo().unwrap();
        r.poe_texto("a b a b a").unwrap();
        r.zera_historico();
        r.num_passo(|| {
            for p in [8, 4, 0] {
                r.seleciona(p, p + 1);
                r.troca_sel("xyz");
            }
        });
        assert_eq!(r.texto(false), "xyz b xyz b xyz");
        r.desfaz();
        assert_eq!(r.texto(false), "a b a b a");
    }

    #[test]
    fn desenha_no_papel() {
        let mut d = exemplo::completo();
        for i in 0..40 {
            d.blocos.push(Bloco::Par(exemplo::par(&format!("linha {i}"))));
        }
        let r = com(&d);
        r.tamanho(500, 300, 96.);
        let b = r.pinta().unwrap();
        assert_eq!((b.width(), b.height()), (500, 300));
        let escuros = b.as_slice().iter().filter(|p| p.r < 100 && p.g < 100 && p.b < 100).count();
        assert!(escuros > 200, "tem texto desenhado: {escuros}");
        assert!(b.as_slice().iter().filter(|p| p.r == 255 && p.g == 255 && p.b == 255).count() > 100_000);
        let q = r.rolagem();
        assert!(q.total > q.pagina, "{q:?}");
        r.rola_para(0, 50);
        assert_eq!(r.rolagem().pos, 50);
    }

    #[test]
    fn divide_em_paginas() {
        let mut d = Doc::default();
        for i in 0..120 {
            d.blocos.push(Bloco::Par(exemplo::par(&format!("linha {i}"))));
        }
        let p = Paginador::novo(&rtf::grava(&d), d.papel, true).unwrap();
        let v = p.paginas(None);
        assert!((2..=5).contains(&v.len()), "{v:?}");
        let i = p.imagem(2, v[1]).unwrap();
        assert!(i.height() > i.width());
        assert!(i.as_slice().iter().any(|p| p.r < 100));
    }

    /// Para achar problema num RTF sem compilar de novo: `WORDPAD_RTF` aponta o arquivo.
    #[test]
    fn rtf_de_fora() {
        let Some(p) = std::env::var_os("WORDPAD_RTF") else { return };
        if std::env::var_os("WORDPAD_COM").is_some() {
            let _ = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) };
        }
        let r = Rico::novo().unwrap();
        eprintln!("criado");
        r.poe_rtf(&std::fs::read(p).unwrap(), false).unwrap();
        eprintln!("entrou {}", r.tam());
        r.tamanho(500, 300, 96.);
        eprintln!("medido {:?}", r.rolagem());
        r.pinta().unwrap();
        eprintln!("pintou");
        eprintln!("{}", String::from_utf8_lossy(&r.rtf(false).unwrap()));
    }
}
