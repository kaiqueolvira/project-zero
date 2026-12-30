//! Tudo que mexe no computador: janelas, mouse, teclado, abrir apps. `Mao::nova` é a trava única:
//! em teste ela não existe, e nenhuma função que age pode ser chamada sem ela.

use crate::comandos::{CTRL, Clique, Combo, Direcao, Encosto, JanelaAcao, WIN};
use crate::grade::Ret;
use crate::numeros::limpar;
use std::time::Duration;
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Dwm::{DWMWA_CLOAKED, DwmGetWindowAttribute};
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::System::Com::{COINIT_APARTMENTTHREADED, CoInitializeEx, CoTaskMemFree, CoUninitialize};
use windows::Win32::System::Threading::*;
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::Shell::*;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{BOOL, HSTRING, PCWSTR, PWSTR, w};

/// No palco e no `cargo test`: nada do computador é lido nem mexido.
pub fn em_teste() -> bool {
    cfg!(test) || fluent::em_teste()
}

#[derive(Clone, Debug, PartialEq)]
pub struct Janela {
    /// HWND, guardado como número para poder ir entre threads.
    pub h: isize,
    pub titulo: String,
    /// Nome do executável, sem ".exe".
    pub exe: String,
    pub pid: u32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct App {
    pub nome: String,
    /// Identificador na pasta de aplicativos do Windows (shell:AppsFolder).
    pub id: String,
}

fn hwnd(h: isize) -> HWND {
    HWND(h as *mut _)
}

unsafe extern "system" fn juntar(h: HWND, l: LPARAM) -> BOOL {
    unsafe {
        let v = &mut *(l.0 as *mut Vec<isize>);
        v.push(h.0 as isize);
    }
    true.into()
}

fn descrever(h: isize) -> Option<Janela> {
    unsafe {
        let j = hwnd(h);
        let ex = WINDOW_EX_STYLE(GetWindowLongPtrW(j, GWL_EXSTYLE) as u32);
        if !IsWindowVisible(j).as_bool() || ex.contains(WS_EX_TOOLWINDOW) || ex.contains(WS_EX_NOACTIVATE) {
            return None;
        }
        let mut coberta = 0u32;
        let _ = DwmGetWindowAttribute(j, DWMWA_CLOAKED, &mut coberta as *mut u32 as *mut _, 4);
        if coberta != 0 {
            return None;
        }
        let mut b = [0u16; 256];
        let n = GetWindowTextW(j, &mut b) as usize;
        let titulo = String::from_utf16_lossy(&b[..n]);
        if titulo.is_empty() || titulo == "Program Manager" {
            return None;
        }
        let mut pid = 0;
        GetWindowThreadProcessId(j, Some(&mut pid));
        Some(Janela { h, titulo, exe: exe_do_processo(pid), pid })
    }
}

/// Nome do executável, sem ".exe". Vazio quando não dá para ver.
pub fn exe_do_processo(pid: u32) -> String {
    let mut exe = String::new();
    unsafe {
        if let Ok(p) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) {
            let mut c = [0u16; 512];
            let mut t = c.len() as u32;
            if QueryFullProcessImageNameW(p, PROCESS_NAME_WIN32, PWSTR(c.as_mut_ptr()), &mut t).is_ok() {
                let s = String::from_utf16_lossy(&c[..t as usize]);
                exe = std::path::Path::new(&s).file_stem().map(|x| x.to_string_lossy().into_owned()).unwrap_or_default();
            }
            let _ = CloseHandle(p);
        }
    }
    exe
}

/// A janela da frente é uma tela de comandos (console antigo ou Terminal do Windows).
pub fn console_na_frente() -> bool {
    let mut b = [0u16; 128];
    let n = unsafe { GetClassNameW(GetForegroundWindow(), &mut b) } as usize;
    let c = String::from_utf16_lossy(&b[..n.min(b.len())]);
    ["ConsoleWindowClass", "PseudoConsoleWindow", "CASCADIA_HOSTING_WINDOW_CLASS"].contains(&c.as_str())
}

/// Janelas abertas de outros programas, da frente para trás.
pub fn janelas() -> Vec<Janela> {
    if em_teste() {
        return exemplo_janelas();
    }
    let mut v: Vec<isize> = Vec::new();
    unsafe {
        let _ = EnumWindows(Some(juntar), LPARAM(&mut v as *mut _ as isize));
    }
    v.into_iter().filter_map(descrever).filter(|j| j.pid != std::process::id()).collect()
}

/// A janela da frente, se for de outro programa.
pub fn da_frente() -> Option<Janela> {
    if em_teste() {
        return exemplo_janelas().into_iter().next();
    }
    descrever(unsafe { GetForegroundWindow() }.0 as isize).filter(|j| j.pid != std::process::id())
}

fn exemplo_janelas() -> Vec<Janela> {
    [("Relatório de exemplo - Bloco de Notas", "notepad"), ("Calculadora", "calc"), ("Paint", "mspaint")]
        .iter()
        .enumerate()
        .map(|(i, (t, e))| Janela { h: i as isize + 1, titulo: t.to_string(), exe: e.to_string(), pid: 0 })
        .collect()
}

/// Apps do menu Iniciar, dos dois tipos (loja e comuns), pela pasta de aplicativos do Windows.
pub fn apps() -> Result<Vec<App>, String> {
    if em_teste() {
        return Ok(["Bloco de Notas", "Calculadora", "Paint"].map(|n| App { nome: n.into(), id: String::new() }).into());
    }
    unsafe {
        let com = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        let r = (|| -> windows::core::Result<Vec<App>> {
            let pasta: IShellItem = SHCreateItemFromParsingName(w!("shell:AppsFolder"), None)?;
            let lista: IEnumShellItems = pasta.BindToHandler(None, &BHID_EnumItems)?;
            let mut v = Vec::new();
            loop {
                let mut um = [None];
                let mut n = 0;
                if lista.Next(&mut um, Some(&mut n)).is_err() || n == 0 {
                    break;
                }
                let Some(i) = um[0].take() else { break };
                let texto = |tipo| -> windows::core::Result<String> {
                    let p: PWSTR = i.GetDisplayName(tipo)?;
                    let s = p.to_string().unwrap_or_default();
                    CoTaskMemFree(Some(p.0 as *const _));
                    Ok(s)
                };
                if let (Ok(nome), Ok(id)) = (texto(SIGDN_NORMALDISPLAY), texto(SIGDN_PARENTRELATIVEPARSING)) {
                    v.push(App { nome, id });
                }
            }
            Ok(v)
        })();
        if com.is_ok() {
            CoUninitialize();
        }
        r.map_err(|e| format!("Não consegui listar os apps: {}", e.message()))
    }
}

/// Escolhe o nome que melhor combina com o que foi dito: igual, começo, contém todas as palavras.
pub fn melhor<'a, T>(v: &'a [T], falado: &str, nomes: impl Fn(&T) -> Vec<String>) -> Option<&'a T> {
    let alvo = crate::frases::falavel(falado).map(|f| limpar(&f)).unwrap_or_else(|| limpar(falado));
    if alvo.is_empty() {
        return None;
    }
    let nota = |x: &T| {
        nomes(x)
            .iter()
            .filter_map(|n| crate::frases::falavel(n))
            .map(|n| limpar(&n))
            .filter_map(|n| {
                if n == alvo {
                    Some(0)
                } else if n.starts_with(&format!("{alvo} ")) {
                    Some(100 + n.len())
                } else if alvo.split(' ').all(|p| n.split(' ').any(|q| q == p)) {
                    Some(1000 + n.len())
                } else {
                    None
                }
            })
            .min()
    };
    v.iter().filter_map(|x| nota(x).map(|n| (n, x))).min_by_key(|(n, _)| *n).map(|(_, x)| x)
}

/// Nomes pelos quais uma janela atende: título inteiro, o app do fim do título e o executável.
pub fn nomes_da_janela(j: &Janela) -> Vec<String> {
    let mut v = vec![j.titulo.clone()];
    if let Some((doc, app)) = j.titulo.rsplit_once([']', '-', '–', '—', '|']) {
        v.push(app.trim().into());
        v.push(doc.trim().into());
    }
    v.push(j.exe.clone());
    v.retain(|s| !s.is_empty());
    v
}

pub fn ponteiro() -> (i32, i32) {
    if em_teste() {
        return (400, 300);
    }
    let mut p = POINT::default();
    let _ = unsafe { GetCursorPos(&mut p) };
    (p.x, p.y)
}

/// Quanto somar a um ponto para andar `n` pixels na direção.
pub fn rumo(d: Direcao, n: i32) -> (i32, i32) {
    match d {
        Direcao::Cima => (0, -n),
        Direcao::Baixo => (0, n),
        Direcao::Esquerda => (-n, 0),
        Direcao::Direita => (n, 0),
    }
}

fn monitor(m: HMONITOR) -> Option<MONITORINFO> {
    let mut i = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
    unsafe { GetMonitorInfoW(m, &mut i) }.as_bool().then_some(i)
}

fn ret(r: RECT) -> Ret {
    Ret { x: r.left, y: r.top, w: r.right - r.left, h: r.bottom - r.top }
}

/// Monitor inteiro onde está a janela (ou o ponteiro).
pub fn tela(j: Option<&Janela>) -> Ret {
    if em_teste() {
        return Ret { x: 0, y: 0, w: 1280, h: 720 };
    }
    let m = match j {
        Some(j) => unsafe { MonitorFromWindow(hwnd(j.h), MONITOR_DEFAULTTONEAREST) },
        None => {
            let (x, y) = ponteiro();
            unsafe { MonitorFromPoint(POINT { x, y }, MONITOR_DEFAULTTONEAREST) }
        }
    };
    monitor(m).map(|i| ret(i.rcMonitor)).unwrap_or(Ret { x: 0, y: 0, w: 1280, h: 720 })
}

/// A barra de tarefas, para numerar os botões dela.
pub fn barra_de_tarefas() -> Option<isize> {
    if em_teste() {
        return Some(0);
    }
    unsafe { FindWindowW(w!("Shell_TrayWnd"), PCWSTR::null()) }.ok().map(|h| h.0 as isize)
}

/// Permissão para agir no computador. Só existe fora do modo de teste.
pub struct Mao(());

impl Mao {
    pub fn nova() -> Option<Self> {
        (!em_teste()).then_some(Self(()))
    }

    fn mandar(&self, v: &[INPUT]) -> Result<(), String> {
        let n = unsafe { SendInput(v, size_of::<INPUT>() as i32) };
        if n as usize == v.len() {
            Ok(())
        } else {
            Err("O Windows recusou. A janela da frente pode estar aberta como administrador.".into())
        }
    }

    pub fn abrir_app(&self, a: &App) -> Result<(), String> {
        self.executar(&format!("shell:AppsFolder\\{}", a.id)).map_err(|_| format!("Não consegui abrir {}.", a.nome))
    }

    /// Abre arquivo ou endereço já conferido por `conferir_abrir`.
    pub fn abrir(&self, alvo: &str) -> Result<(), String> {
        crate::comandos::conferir_abrir(alvo)?;
        self.executar(alvo).map_err(|_| format!("Não consegui abrir {alvo}."))
    }

    fn executar(&self, alvo: &str) -> Result<(), ()> {
        let r = unsafe { ShellExecuteW(None, w!("open"), &HSTRING::from(alvo), PCWSTR::null(), PCWSTR::null(), SW_SHOWNORMAL) };
        if r.0 as isize > 32 { Ok(()) } else { Err(()) }
    }

    pub fn janela(&self, j: &Janela, a: JanelaAcao) -> Result<(), String> {
        let h = hwnd(j.h);
        unsafe {
            if !IsWindow(Some(h)).as_bool() {
                return Err("Essa janela já fechou.".into());
            }
            let ok = match a {
                // Pede para fechar, como o X: o programa ainda pode perguntar se quer salvar.
                JanelaAcao::Fechar => PostMessageW(Some(h), WM_CLOSE, WPARAM(0), LPARAM(0)).is_ok(),
                JanelaAcao::Minimizar => ShowWindowAsync(h, SW_MINIMIZE).as_bool(),
                JanelaAcao::Maximizar => ShowWindowAsync(h, SW_MAXIMIZE).as_bool(),
                JanelaAcao::Restaurar => ShowWindowAsync(h, SW_RESTORE).as_bool(),
                JanelaAcao::Trocar => return self.focar(j),
            };
            if ok { Ok(()) } else { Err(format!("Não consegui mexer em {}.", j.titulo)) }
        }
    }

    fn focar(&self, j: &Janela) -> Result<(), String> {
        let h = hwnd(j.h);
        unsafe {
            if IsIconic(h).as_bool() {
                let _ = ShowWindowAsync(h, SW_RESTORE);
            }
            // O Windows só deixa trocar a janela da frente quem mandou a última entrada: um toque
            // vazio (tecla sem função) basta.
            let _ = self.mandar(&[tecla(0xE8, false), tecla(0xE8, true)]);
            if SetForegroundWindow(h).as_bool() { Ok(()) } else { Err(format!("O Windows não deixou trocar para {}.", j.titulo)) }
        }
    }

    pub fn area_de_trabalho(&self) -> Result<(), String> {
        self.teclas(&Combo { mods: vec![WIN], tecla: b'D' as u16 }, 1)
    }

    pub fn mover(&self, x: i32, y: i32) -> Result<(), String> {
        unsafe { SetCursorPos(x, y) }.map_err(|_| "Não consegui mover o mouse.".into())
    }

    pub fn clicar(&self, onde: Option<(i32, i32)>, c: Clique) -> Result<(), String> {
        if let Some((x, y)) = onde {
            self.mover(x, y)?;
            std::thread::sleep(Duration::from_millis(30));
        }
        let (desce, sobe) = match c {
            Clique::Direito => (MOUSEEVENTF_RIGHTDOWN, MOUSEEVENTF_RIGHTUP),
            _ => (MOUSEEVENTF_LEFTDOWN, MOUSEEVENTF_LEFTUP),
        };
        let mut v = vec![botao(desce), botao(sobe)];
        let mais = match c {
            Clique::Duplo => 1,
            Clique::Triplo => 2,
            _ => 0,
        };
        for _ in 0..mais {
            v.extend([botao(desce), botao(sobe)]);
        }
        self.mandar(&v)
    }

    pub fn arrastar(&self, de: (i32, i32), ate: (i32, i32)) -> Result<(), String> {
        self.mover(de.0, de.1)?;
        self.mandar(&[botao(MOUSEEVENTF_LEFTDOWN)])?;
        // Em passos, para o programa perceber que é arrasto. O botão sobe mesmo se algo falhar.
        let mut r = Ok(());
        for i in 1..=12 {
            std::thread::sleep(Duration::from_millis(15));
            r = r.and(self.mover(de.0 + (ate.0 - de.0) * i / 12, de.1 + (ate.1 - de.1) * i / 12));
        }
        std::thread::sleep(Duration::from_millis(30));
        self.mandar(&[botao(MOUSEEVENTF_LEFTUP)]).and(r)
    }

    pub fn rolar(&self, d: Direcao, passos: u32) -> Result<(), String> {
        let q = passos as i32 * WHEEL_DELTA as i32;
        let (marca, q) = match d {
            Direcao::Cima => (MOUSEEVENTF_WHEEL, q),
            Direcao::Baixo => (MOUSEEVENTF_WHEEL, -q),
            Direcao::Direita => (MOUSEEVENTF_HWHEEL, q),
            Direcao::Esquerda => (MOUSEEVENTF_HWHEEL, -q),
        };
        let mut i = botao(marca);
        i.Anonymous.mi.mouseData = q as u32;
        self.mandar(&[i])
    }

    pub fn teclas(&self, c: &Combo, vezes: u32) -> Result<(), String> {
        for _ in 0..vezes {
            let mut v: Vec<INPUT> = c.mods.iter().map(|m| tecla(*m, false)).collect();
            v.extend([tecla(c.tecla, false), tecla(c.tecla, true)]);
            v.extend(c.mods.iter().rev().map(|m| tecla(*m, true)));
            self.mandar(&v)?;
            std::thread::sleep(Duration::from_millis(8));
        }
        Ok(())
    }

    /// Aperta ou solta um modificador, para a pessoa clicar ou digitar com ele preso.
    pub fn segurar(&self, v: u16, desce: bool) -> Result<(), String> {
        self.mandar(&[tecla(v, !desce)])
    }

    /// Metade ou canto da tela, pelos atalhos do próprio Windows.
    pub fn encaixar(&self, e: Encosto) -> Result<(), String> {
        let (direita, vertical) = match e {
            Encosto::Esquerda => (false, None),
            Encosto::Direita => (true, None),
            Encosto::Canto(d, embaixo) => (d, Some(embaixo)),
        };
        self.teclas(&atalho(&[WIN], if direita { DIREITA } else { ESQUERDA }), 1)?;
        if let Some(embaixo) = vertical {
            std::thread::sleep(Duration::from_millis(250));
            self.teclas(&atalho(&[WIN], if embaixo { BAIXO } else { CIMA }), 1)?;
        }
        Ok(())
    }

    /// Escreve texto como Unicode, sem depender do teclado e sem usar a área de transferência.
    pub fn escrever(&self, t: &str) -> Result<(), String> {
        for bloco in t.encode_utf16().collect::<Vec<_>>().chunks(64) {
            let mut v = Vec::new();
            for &u in bloco {
                if u == b'\n' as u16 {
                    v.extend([tecla(VK_RETURN.0, false), tecla(VK_RETURN.0, true)]);
                } else {
                    v.extend([unicode(u, false), unicode(u, true)]);
                }
            }
            self.mandar(&v)?;
        }
        Ok(())
    }
}

fn botao(f: MOUSE_EVENT_FLAGS) -> INPUT {
    INPUT { r#type: INPUT_MOUSE, Anonymous: INPUT_0 { mi: MOUSEINPUT { dwFlags: f, ..Default::default() } } }
}

fn estendida(v: u16) -> bool {
    matches!(v, 0x21..=0x28 | 0x2C..=0x2E | 0x5B..=0x5D)
}

fn tecla(v: u16, solta: bool) -> INPUT {
    let mut f = KEYBD_EVENT_FLAGS(0);
    if solta {
        f |= KEYEVENTF_KEYUP;
    }
    if estendida(v) {
        f |= KEYEVENTF_EXTENDEDKEY;
    }
    let scan = unsafe { MapVirtualKeyW(v as u32, MAPVK_VK_TO_VSC) } as u16;
    INPUT { r#type: INPUT_KEYBOARD, Anonymous: INPUT_0 { ki: KEYBDINPUT { wVk: VIRTUAL_KEY(v), wScan: scan, dwFlags: f, ..Default::default() } } }
}

fn unicode(u: u16, solta: bool) -> INPUT {
    let f = if solta { KEYEVENTF_UNICODE | KEYEVENTF_KEYUP } else { KEYEVENTF_UNICODE };
    INPUT { r#type: INPUT_KEYBOARD, Anonymous: INPUT_0 { ki: KEYBDINPUT { wScan: u, dwFlags: f, ..Default::default() } } }
}

/// Atalhos de texto usados pelos comandos de edição.
pub fn atalho(mods: &[u16], v: u16) -> Combo {
    Combo { mods: mods.to_vec(), tecla: v }
}
pub fn ctrl(c: char) -> Combo {
    atalho(&[CTRL], c as u16)
}
pub const ESQUERDA: u16 = 0x25;
pub const DIREITA: u16 = 0x27;
pub const CIMA: u16 = 0x26;
pub const BAIXO: u16 = 0x28;
pub const INICIO: u16 = 0x24;
pub const FIM: u16 = 0x23;
pub const APAGAR: u16 = 0x2E;

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn em_teste_nao_ha_mao() {
        assert!(Mao::nova().is_none());
    }

    #[test]
    fn escolhe_o_nome_mais_perto() {
        let v = ["Paint 3D", "Paint", "Bloco de Notas", "7-Zip File Manager", "Configurações"].map(String::from);
        let f = |s: &str| melhor(&v, s, |x| vec![x.clone()]).map(|x| x.as_str());
        assert_eq!(f("paint"), Some("Paint"));
        assert_eq!(f("paint três d"), None);
        assert_eq!(f("bloco"), Some("Bloco de Notas"));
        assert_eq!(f("notas"), Some("Bloco de Notas"));
        assert_eq!(f("sete zip file manager"), Some("7-Zip File Manager"));
        assert_eq!(f("configuracoes"), Some("Configurações"));
        assert_eq!(f("banana"), None);
        assert_eq!(f(""), None);
    }

    #[test]
    fn janela_atende_pelo_app() {
        let j = Janela { h: 1, titulo: "Notas.txt - Bloco de Notas".into(), exe: "notepad".into(), pid: 1 };
        let v = [j];
        assert!(melhor(&v, "bloco de notas", nomes_da_janela).is_some());
        assert!(melhor(&v, "notepad", nomes_da_janela).is_some());
        assert!(melhor(&v, "calculadora", nomes_da_janela).is_none());
    }
}
