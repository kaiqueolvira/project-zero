//! A janela da sessão: o componente do Windows dentro de uma janela nossa. Único lugar que conecta.

use crate::componente::{CLASSES, Obj, preparar};
use crate::plano::Pedido;
use std::cell::RefCell;
use std::collections::HashMap;
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Dwm::{DWMWA_USE_IMMERSIVE_DARK_MODE, DwmSetWindowAttribute};
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::System::Com::*;
use windows::Win32::System::LibraryLoader::*;
use windows::Win32::System::Ole::*;
use windows::Win32::System::Variant::*;
use windows::Win32::UI::HiDpi::GetDpiForWindow;
use windows::Win32::UI::Input::KeyboardAndMouse::SetFocus;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{BOOL, BSTR, GUID, HRESULT, HSTRING, IUnknown, Interface, PCWSTR, Result, implement, interface, s, w};
use windows_core as _;

#[interface("336d5562-efa8-482e-8cb3-c5c0fc7a7db6")]
unsafe trait IMsTscAxEvents: IDispatch {}

/// O que a tela principal precisa saber.
pub enum Aviso {
    Conectando,
    Conectado,
    /// Endereço e motivo; vazio quando a pessoa mesma encerrou.
    Fim { nome: String, motivo: String },
    Rede { qualidade: i32, atraso: i32 },
}

struct Sessao {
    nome: String,
    filho: HWND,
    obj: Obj,
    ponto: Option<(IConnectionPoint, u32)>,
    dinamica: bool,
    ajuste: bool,
    conectou: bool,
    motivo: Option<String>,
    fechando: bool,
}

thread_local! {
    static SESSOES: RefCell<HashMap<isize, Sessao>> = RefCell::default();
    static OUVINTE: RefCell<Option<Box<dyn Fn(Aviso)>>> = const { RefCell::new(None) };
}

pub fn ouvir(f: impl Fn(Aviso) + 'static) {
    OUVINTE.set(Some(Box::new(f)));
}

fn avisar(a: Aviso) {
    OUVINTE.with_borrow(|o| {
        if let Some(o) = o {
            o(a);
        }
    });
}

/// Copia do mapa: o componente chama de volta no meio de uma chamada, então nada fica emprestado.
fn obj(h: HWND) -> Option<Obj> {
    SESSOES.with_borrow(|s| s.get(&(h.0 as isize)).map(|s| s.obj.clone()))
}

fn mudar<R>(h: HWND, f: impl FnOnce(&mut Sessao) -> R) -> Option<R> {
    SESSOES.with_borrow_mut(|s| s.get_mut(&(h.0 as isize)).map(f))
}

pub fn quantas() -> usize {
    SESSOES.with_borrow(|s| s.len())
}

const EV_CONECTANDO: usize = 1;
const EV_CONECTADO: usize = 2;
const EV_FIM: usize = 4;
const EV_FATAL: usize = 10;
const EV_REDE: usize = 32;
const EVENTO: u32 = WM_APP + 1;

#[implement(IMsTscAxEvents, IDispatch)]
struct Eventos(isize);

impl IMsTscAxEvents_Impl for Eventos_Impl {}

impl IDispatch_Impl for Eventos_Impl {
    fn GetTypeInfoCount(&self) -> Result<u32> {
        Ok(0)
    }
    fn GetTypeInfo(&self, _: u32, _: u32) -> Result<ITypeInfo> {
        Err(E_NOTIMPL.into())
    }
    fn GetIDsOfNames(&self, _: *const GUID, _: *const PCWSTR, _: u32, _: u32, _: *mut i32) -> Result<()> {
        Err(E_NOTIMPL.into())
    }
    fn Invoke(&self, id: i32, _: *const GUID, _: u32, _: DISPATCH_FLAGS, p: *const DISPPARAMS, _: *mut VARIANT, _: *mut EXCEPINFO, _: *mut u32) -> Result<()> {
        let args = unsafe { p.as_ref() }.filter(|p| !p.rgvarg.is_null()).map_or(&[][..], |p| unsafe { std::slice::from_raw_parts(p.rgvarg, p.cArgs as usize) });
        // Do último para o primeiro.
        let n = |i: usize| args.len().checked_sub(i + 1).and_then(|k| i32::try_from(&args[k]).ok()).unwrap_or(0);
        let id = id as usize;
        let l = match id {
            EV_CONECTANDO | EV_CONECTADO => 0,
            EV_FIM | EV_FATAL => n(0) as isize,
            EV_REDE => (n(0) as isize) << 32 | (n(2) as u32 as isize),
            _ => return Ok(()),
        };
        // Trata depois que o componente terminar: destruí-lo no meio do evento o derruba.
        unsafe { PostMessageW(Some(HWND(self.0 as *mut _)), EVENTO, WPARAM(id), LPARAM(l)) }
    }
}

type Iniciar = unsafe extern "system" fn() -> BOOL;
type Pegar = unsafe extern "system" fn(HWND, *mut Option<IUnknown>) -> HRESULT;

/// O hospedeiro de controles do próprio Windows (atl.dll).
fn hospedar(pai: HWND, r: RECT) -> std::result::Result<(HWND, Obj), String> {
    unsafe {
        let dll = LoadLibraryExW(w!("atl.dll"), None, LOAD_LIBRARY_SEARCH_SYSTEM32).map_err(|e| format!("atl.dll: {}", e.message()))?;
        let (Some(i), Some(g)) = (GetProcAddress(dll, s!("AtlAxWinInit")), GetProcAddress(dll, s!("AtlAxGetControl"))) else {
            return Err("Este Windows não tem o hospedeiro de componentes (atl.dll)".into());
        };
        let (iniciar, pegar): (Iniciar, Pegar) = (std::mem::transmute(i), std::mem::transmute(g));
        if !iniciar().as_bool() {
            return Err("O hospedeiro de componentes não iniciou".into());
        }
        let mut erro = String::new();
        for c in CLASSES {
            let estilo = WS_CHILD | WS_VISIBLE | WS_CLIPCHILDREN | WS_CLIPSIBLINGS;
            let h = CreateWindowExW(WINDOW_EX_STYLE(0), w!("AtlAxWin"), &HSTRING::from(format!("{{{c:?}}}")), estilo, 0, 0, r.right, r.bottom, Some(pai), None, None, None);
            let h = match h {
                Ok(h) => h,
                Err(e) => {
                    erro = e.message();
                    continue;
                }
            };
            let mut u = None;
            let _ = pegar(h, &mut u);
            if let Some(d) = u.and_then(|u| u.cast::<IDispatch>().ok()) {
                return Ok((h, Obj(d)));
            }
            let _ = DestroyWindow(h);
        }
        Err(format!("O componente de Área de Trabalho Remota não abriu. {erro}"))
    }
}

fn assinar(o: &Obj, h: HWND) -> Result<(IConnectionPoint, u32)> {
    unsafe {
        let p = o.0.cast::<IConnectionPointContainer>()?.FindConnectionPoint(&IMsTscAxEvents::IID)?;
        let e: IMsTscAxEvents = Eventos(h.0 as isize).into();
        let c = p.Advise(&e.cast::<IUnknown>()?)?;
        Ok((p, c))
    }
}

/// Abre a janela e conecta. Só este ponto do app usa a rede. Devolve o que o Windows não aceitou.
pub fn abrir(mut p: Pedido, dono: HWND) -> std::result::Result<Vec<&'static str>, String> {
    if crate::travado() {
        return Err("Nos testes nenhuma conexão é feita".into());
    }
    unsafe {
        let _ = OleInitialize(None);
        let inst = GetModuleHandleW(None).map_err(|e| e.message())?;
        let classe = WNDCLASSW {
            lpfnWndProc: Some(janela),
            hInstance: inst.into(),
            hCursor: LoadCursorW(None, IDC_ARROW).unwrap_or_default(),
            hbrBackground: HBRUSH(GetStockObject(BLACK_BRUSH).0),
            lpszClassName: w!("AppsLimpos.AreaRemota.Sessao"),
            ..Default::default()
        };
        RegisterClassW(&classe);
        // Tamanho pedido, sem passar da área útil do monitor onde está a janela principal.
        let mut m = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
        let _ = GetMonitorInfoW(MonitorFromWindow(dono, MONITOR_DEFAULTTONEAREST), &mut m);
        let (tl, ta) = (m.rcMonitor.right - m.rcMonitor.left, m.rcMonitor.bottom - m.rcMonitor.top);
        let (ul, ua) = (m.rcWork.right - m.rcWork.left, m.rcWork.bottom - m.rcWork.top);
        if p.op.tela_cheia {
            (p.op.tamanho, p.op.largura, p.op.altura) = (i32::MAX, tl.to_string().into(), ta.to_string().into());
        }
        let (l, a) = crate::rdp::tamanho(&p.op);
        let estilo = WS_OVERLAPPEDWINDOW | WS_CLIPCHILDREN;
        let mut r = RECT { left: 0, top: 0, right: l, bottom: a };
        let _ = AdjustWindowRectEx(&mut r, estilo, false, WINDOW_EX_STYLE(0));
        let (jl, ja) = ((r.right - r.left).min(ul), (r.bottom - r.top).min(ua));
        let (x, y) = (m.rcWork.left + (ul - jl) / 2, m.rcWork.top + (ua - ja) / 2);
        let titulo = HSTRING::from(format!("{} - Área Remota", p.titulo));
        let h = CreateWindowExW(WINDOW_EX_STYLE(0), classe.lpszClassName, &titulo, estilo, x, y, jl, ja, None, None, Some(inst.into()), None).map_err(|e| e.message())?;
        if let Ok(i) = LoadImageW(Some(inst.into()), PCWSTR(1 as *const u16), IMAGE_ICON, 0, 0, LR_DEFAULTSIZE | LR_SHARED) {
            SendMessageW(h, WM_SETICON, Some(WPARAM(ICON_BIG as usize)), Some(LPARAM(i.0 as isize)));
        }
        let escuro = BOOL::from(fluent::system_is_dark());
        let _ = DwmSetWindowAttribute(h, DWMWA_USE_IMMERSIVE_DARK_MODE, &escuro as *const _ as *const _, 4);
        menu(h, p.op.ajuste);
        let r = conectar(h, &mut p);
        if r.is_err() {
            SESSOES.with_borrow_mut(|s| s.remove(&(h.0 as isize)));
            let _ = DestroyWindow(h);
        }
        r
    }
}

unsafe fn conectar(h: HWND, p: &mut Pedido) -> std::result::Result<Vec<&'static str>, String> {
    unsafe {
        let mut r = RECT::default();
        let _ = GetClientRect(h, &mut r);
        p.escala = (GetDpiForWindow(h) as i32 * 100 / 96).clamp(100, 500);
        let (filho, o) = hospedar(h, r)?;
        let ponto = assinar(&o, h).map_err(|e| format!("O componente não aceitou o acompanhamento: {}", e.message()))?;
        let s = Sessao {
            nome: p.titulo.clone(),
            filho,
            obj: o.clone(),
            ponto: Some(ponto),
            dinamica: p.op.dinamica && !p.op.ajuste,
            ajuste: p.op.ajuste,
            conectou: false,
            motivo: None,
            fechando: false,
        };
        SESSOES.with_borrow_mut(|m| m.insert(h.0 as isize, s));
        let fora = preparar(&o, p)?;
        let _ = ShowWindow(h, SW_SHOWNORMAL);
        if p.op.tela_cheia {
            let _ = o.por("FullScreen", VARIANT::from(true));
        }
        o.chamar("Connect", &mut []).map_err(|e| format!("Não deu para conectar: {}", e.message()))?;
        Ok(fora)
    }
}

const M_CHEIA: usize = 0x1010;
const M_AJUSTE: usize = 0x1020;

unsafe fn menu(h: HWND, ajuste: bool) {
    unsafe {
        let m = GetSystemMenu(h, false);
        let _ = AppendMenuW(m, MF_SEPARATOR, 0, PCWSTR::null());
        let _ = AppendMenuW(m, MF_STRING, M_CHEIA, w!("Tela cheia\tCtrl+Alt+Break"));
        let _ = AppendMenuW(m, if ajuste { MF_STRING | MF_CHECKED } else { MF_STRING }, M_AJUSTE, w!("Ajustar imagem à janela"));
    }
}

fn motivo(o: &Obj, codigo: i32) -> String {
    let extra = o.inteiro("ExtendedDisconnectReason");
    // 1 local, 2 a pessoa saiu, 3 o servidor encerrou; 1 a 2 e 11 a 12 em "extra": saída normal.
    if matches!(codigo, 1 | 2) || (codigo == 3 && matches!(extra, 1 | 2 | 11 | 12)) {
        return String::new();
    }
    let t = o.chamar("GetErrorDescription", &mut [VARIANT::from(codigo as u32), VARIANT::from(extra as u32)]);
    let t = t.ok().and_then(|v| BSTR::try_from(&v).ok()).map(|b| b.to_string().trim().to_string()).unwrap_or_default();
    if t.is_empty() { format!("A conexão terminou (código {codigo:#x}, detalhe {extra})") } else { t }
}

unsafe extern "system" fn janela(h: HWND, msg: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    unsafe {
        match msg {
            EVENTO => {
                evento(h, w.0, l.0);
                return LRESULT(0);
            }
            WM_SIZE => {
                if let Some(f) = mudar(h, |s| s.filho) {
                    let _ = MoveWindow(f, 0, 0, (l.0 & 0xFFFF) as i32, (l.0 >> 16 & 0xFFFF) as i32, true);
                    if w.0 != SIZE_MINIMIZED as usize {
                        // Espera a pessoa parar de arrastar antes de pedir outra resolução.
                        SetTimer(Some(h), 1, 400, None);
                    }
                }
                return LRESULT(0);
            }
            WM_TIMER => {
                let _ = KillTimer(Some(h), 1);
                redimensionar(h);
                return LRESULT(0);
            }
            WM_SETFOCUS => {
                if let Some(f) = mudar(h, |s| s.filho) {
                    let _ = SetFocus(Some(f));
                }
                return LRESULT(0);
            }
            WM_SYSCOMMAND if w.0 & 0xFFF0 == M_CHEIA => {
                if let Some(o) = obj(h) {
                    let _ = o.por("FullScreen", VARIANT::from(true));
                }
                return LRESULT(0);
            }
            WM_SYSCOMMAND if w.0 & 0xFFF0 == M_AJUSTE => {
                let novo = mudar(h, |s| {
                    s.ajuste = !s.ajuste;
                    s.ajuste
                });
                if let (Some(o), Some(sim)) = (obj(h), novo) {
                    if let Ok(v) = o.pegar("AdvancedSettings9")
                        && let Ok(a) = IDispatch::try_from(&v)
                    {
                        let _ = Obj(a).por("SmartSizing", VARIANT::from(sim));
                    }
                    CheckMenuItem(GetSystemMenu(h, false), M_AJUSTE as u32, (if sim { MF_CHECKED } else { MF_UNCHECKED }).0);
                }
                return LRESULT(0);
            }
            WM_CLOSE => {
                fechar(h);
                return LRESULT(0);
            }
            WM_DESTROY => {
                let s = SESSOES.with_borrow_mut(|m| m.remove(&(h.0 as isize)));
                if let Some(s) = s {
                    if let Some((p, c)) = s.ponto {
                        let _ = p.Unadvise(c);
                    }
                    avisar(Aviso::Fim { nome: s.nome, motivo: s.motivo.unwrap_or_default() });
                }
                return LRESULT(0);
            }
            _ => {}
        }
        DefWindowProcW(h, msg, w, l)
    }
}

unsafe fn evento(h: HWND, id: usize, l: isize) {
    unsafe {
        match id {
            EV_CONECTANDO => avisar(Aviso::Conectando),
            EV_CONECTADO => {
                mudar(h, |s| s.conectou = true);
                avisar(Aviso::Conectado);
            }
            EV_REDE => avisar(Aviso::Rede { qualidade: (l >> 32) as i32, atraso: l as i32 }),
            EV_FATAL => {
                mudar(h, |s| s.motivo = Some(format!("O componente do Windows parou (erro {l})")));
                let _ = DestroyWindow(h);
            }
            EV_FIM => {
                let Some(o) = obj(h) else { return };
                let m = motivo(&o, l as i32);
                mudar(h, |s| s.motivo = Some(if s.fechando { String::new() } else { m }));
                let _ = DestroyWindow(h);
            }
            _ => {}
        }
    }
}

unsafe fn redimensionar(h: HWND) {
    unsafe {
        let Some((true, true)) = mudar(h, |s| (s.dinamica && !s.ajuste, s.conectou)) else { return };
        let Some(o) = obj(h) else { return };
        let mut r = RECT::default();
        let _ = GetClientRect(h, &mut r);
        let (l, a) = ((r.right as u32 & !1).clamp(200, 8192), (r.bottom as u32).clamp(200, 8192));
        let escala = (GetDpiForWindow(h) * 100 / 96).clamp(100, 500);
        let v = |n: u32| VARIANT::from(n);
        let _ = o.chamar("UpdateSessionDisplaySettings", &mut [v(l), v(a), v(l), v(a), v(0), v(escala), v(100)]);
    }
}

unsafe fn fechar(h: HWND) {
    unsafe {
        let Some(o) = obj(h) else {
            let _ = DestroyWindow(h);
            return;
        };
        if o.inteiro("Connected") == 0 {
            let _ = DestroyWindow(h);
            return;
        }
        let t = w!("A sessão remota será desconectada. Os programas abertos lá continuam rodando.");
        if MessageBoxW(Some(h), t, w!("Desconectar?"), MB_OKCANCEL | MB_ICONQUESTION) != IDOK {
            return;
        }
        // Pode ter terminado enquanto a pergunta estava aberta.
        if mudar(h, |s| s.fechando = true).is_some() && o.chamar("Disconnect", &mut []).is_err() {
            let _ = DestroyWindow(h);
        }
    }
}

/// Ao sair do app: encerra o que estiver aberto.
pub fn encerrar() {
    let v: Vec<isize> = SESSOES.with_borrow(|s| s.keys().copied().collect());
    for h in v {
        unsafe {
            let _ = DestroyWindow(HWND(h as *mut _));
        }
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn em_teste_nao_conecta() {
        assert!(abrir(crate::plano::testes::exemplo(), HWND::default()).is_err());
        assert_eq!(quantas(), 0);
    }

    #[test]
    fn eventos_atendem_pela_interface_do_componente() {
        let e: IMsTscAxEvents = Eventos(0).into();
        assert!(e.cast::<IDispatch>().is_ok() && e.cast::<IUnknown>().is_ok());
    }

}
