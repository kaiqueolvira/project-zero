//! `palco`: abre um app numa área de trabalho **escondida** do Windows, faz os passos pedidos
//! e tira prints. Nenhuma janela, menu ou aviso aparece na tela do dono, e nada do que está
//! aberto nela pode sair nos prints (a outra área de trabalho só tem o app testado).
//!
//! Uso: `palco --exe app.exe [--arg x]... [--env K=V]... --passos "espera:3; foto:a.png"`
//!
//! Passos (separados por `;`):
//! - `espera:1.5` segundos; `foto:arquivo.png` (a janela escolhida); `janelas` (lista)
//! - `janela:texto` escolhe a janela cujo título contém o texto; `janela:` volta à maior;
//!   `janela:#2` escolhe pela ordem da lista
//! - `clique:x,y`, `direito:x,y`, `duplo:x,y`, `mover:x,y`, `roda:x,y,-3`,
//!   `arrasta:x1,y1,x2,y2` (coordenadas em px do print)
//! - `texto:abc`, `tecla:enter`, `tecla:ctrl+shift+s`, `tamanho:800x600`, `fechar`
//!
//! APPDATA e LOCALAPPDATA viram uma pasta temporária (apagada no fim; `--dados pasta` usa e
//! mantém uma sua) e `APPS_TESTE=1` avisa o app que é teste. Tudo que o app abrir morre com ele.

use std::path::PathBuf;
use std::time::{Duration, Instant};
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::Storage::Xps::{PRINT_WINDOW_FLAGS, PrintWindow};
use windows::Win32::System::JobObjects::*;
use windows::Win32::System::StationsAndDesktops::*;
use windows::Win32::System::Threading::*;
use windows::Win32::UI::HiDpi::*;
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{BOOL, HSTRING, PCWSTR, PWSTR};

const TEMPO_MAXIMO: Duration = Duration::from_secs(90);

#[derive(Clone)]
struct Janela {
    h: HWND,
    titulo: String,
    r: RECT,
}

unsafe extern "system" fn junta(h: HWND, l: LPARAM) -> BOOL {
    unsafe {
        let v = &mut *(l.0 as *mut Vec<Janela>);
        let mut r = RECT::default();
        let _ = GetWindowRect(h, &mut r);
        if IsWindowVisible(h).as_bool() && r.right - r.left > 8 && r.bottom - r.top > 8 {
            let mut b = [0u16; 256];
            let n = GetWindowTextW(h, &mut b) as usize;
            v.push(Janela { h, titulo: String::from_utf16_lossy(&b[..n]), r });
        }
        true.into()
    }
}

fn janelas(d: HDESK) -> Vec<Janela> {
    let mut v: Vec<Janela> = Vec::new();
    unsafe {
        let _ = EnumDesktopWindows(Some(d), Some(junta), LPARAM(&mut v as *mut _ as isize));
    }
    v
}

fn area(j: &Janela) -> i64 {
    (j.r.right - j.r.left) as i64 * (j.r.bottom - j.r.top) as i64
}

fn escolher(d: HDESK, filtro: &str) -> Option<Janela> {
    let v = janelas(d);
    if let Some(n) = filtro.strip_prefix('#') {
        return v.into_iter().nth(n.parse().ok()?);
    }
    v.into_iter().filter(|j| filtro.is_empty() || j.titulo.contains(filtro)).max_by_key(area)
}

fn foto(h: HWND, saida: &str) -> Result<String, String> {
    unsafe {
        let mut r = RECT::default();
        GetWindowRect(h, &mut r).map_err(|e| e.to_string())?;
        let (w, a) = (r.right - r.left, r.bottom - r.top);
        let tela = GetDC(None);
        let dc = CreateCompatibleDC(Some(tela));
        let bmp = CreateCompatibleBitmap(tela, w, a);
        let velho = SelectObject(dc, bmp.into());
        let mut px = vec![0u8; (w * a * 4) as usize];
        let mut info = BITMAPINFO::default();
        info.bmiHeader = BITMAPINFOHEADER {
            biSize: size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: w,
            biHeight: -a,
            biPlanes: 1,
            biBitCount: 32,
            ..Default::default()
        };
        let mut vazio = true;
        for modo in [2u32, 0] {
            let _ = PrintWindow(h, dc, PRINT_WINDOW_FLAGS(modo));
            GetDIBits(dc, bmp, 0, a as u32, Some(px.as_mut_ptr() as *mut _), &mut info, DIB_RGB_COLORS);
            // Olha o miolo: a barra de título pode sair mesmo com o conteúdo em branco.
            let meio = &px[(w * (a / 3) * 4) as usize..(w * (a * 2 / 3) * 4) as usize];
            let (m0, m1) = (&meio[..3], meio.chunks_exact(4).any(|p| p[..3] != meio[..3]));
            vazio = !m1 && m0.iter().all(|c| *c == 0 || *c == 255);
            if !vazio {
                break;
            }
        }
        SelectObject(dc, velho);
        let _ = DeleteObject(bmp.into());
        let _ = DeleteDC(dc);
        ReleaseDC(None, tela);
        for p in px.chunks_exact_mut(4) {
            p.swap(0, 2);
            p[3] = 255;
        }
        image::save_buffer(saida, &px, w as u32, a as u32, image::ColorType::Rgba8).map_err(|e| e.to_string())?;
        Ok(format!("foto {w}x{a} -> {saida}{}", if vazio { "  (ATENÇÃO: saiu em branco)" } else { "" }))
    }
}

fn numeros(s: &str) -> Vec<i32> {
    s.split([',', 'x']).filter_map(|n| n.trim().parse().ok()).collect()
}

/// Do print (inclui moldura) para a área do cliente.
fn cliente(h: HWND, x: i32, y: i32) -> LPARAM {
    unsafe {
        let mut r = RECT::default();
        let _ = GetWindowRect(h, &mut r);
        let mut p = POINT { x: r.left + x, y: r.top + y };
        let _ = ScreenToClient(h, &mut p);
        LPARAM(((p.y as u32 as isize & 0xFFFF) << 16) | (p.x as u32 as isize & 0xFFFF))
    }
}

fn manda(h: HWND, m: u32, w: usize, l: LPARAM) {
    unsafe {
        let _ = PostMessageW(Some(h), m, WPARAM(w), l);
    }
}

/// Espera o app tratar o que já recebeu. Sem isso, num app lento a letra de uma tecla
/// (`WM_CHAR`, que vai para o fim da fila) chega depois da tecla seguinte e troca de lugar.
fn assenta(h: HWND) {
    dorme(15);
    for _ in 0..2 {
        unsafe { SendMessageTimeoutW(h, WM_NULL, WPARAM(0), LPARAM(0), SMTO_ABORTIFHUNG, 3000, None) };
        dorme(5);
    }
}

fn dorme(ms: u64) {
    std::thread::sleep(Duration::from_millis(ms));
}

fn foca(h: HWND) {
    unsafe {
        let _ = SetForegroundWindow(h);
        if GetForegroundWindow() != h {
            manda(h, WM_ACTIVATE, 1, LPARAM(0));
            manda(h, WM_SETFOCUS, 0, LPARAM(0));
        }
    }
}

fn botao(h: HWND, x: i32, y: i32, direito: bool, vezes: u32) {
    let l = cliente(h, x, y);
    foca(h);
    manda(h, WM_MOUSEMOVE, 0, l);
    dorme(40);
    let (d, u, w) = if direito { (WM_RBUTTONDOWN, WM_RBUTTONUP, 2) } else { (WM_LBUTTONDOWN, WM_LBUTTONUP, 1) };
    for _ in 0..vezes {
        manda(h, d, w, l);
        dorme(50);
        manda(h, u, 0, l);
        dorme(50);
    }
}

fn vk(nome: &str) -> Option<u16> {
    Some(match nome {
        "enter" => 0x0D,
        "esc" => 0x1B,
        "tab" => 0x09,
        "espaco" | "espaço" => 0x20,
        "back" => 0x08,
        "del" => 0x2E,
        "ins" => 0x2D,
        "home" => 0x24,
        "end" => 0x23,
        "pgup" => 0x21,
        "pgdn" => 0x22,
        "esquerda" => 0x25,
        "cima" => 0x26,
        "direita" => 0x27,
        "baixo" => 0x28,
        "ctrl" => 0x11,
        "shift" => 0x10,
        "alt" => 0x12,
        "win" => 0x5B,
        n if n.len() > 1 && n.starts_with('f') => 0x6F + n[1..].parse::<u16>().ok()?,
        n => {
            let mut u = [0u16; 2];
            let c = n.chars().next()?.encode_utf16(&mut u)[0];
            let k = unsafe { VkKeyScanW(c) };
            if k == -1 {
                return None;
            }
            k as u16 & 0xFF
        }
    })
}

fn tecla(h: HWND, mods: &[u16], k: u16) {
    unsafe {
        let fio = GetWindowThreadProcessId(h, None);
        let eu = GetCurrentThreadId();
        // Sem SendInput: só a fila do app testado recebe a tecla e o estado de Ctrl/Shift/Alt.
        let _ = AttachThreadInput(eu, fio, true);
        let mut est = [0u8; 256];
        for m in mods {
            est[*m as usize] = 0x80;
            est[match *m {
                0x10 => 0xA0,
                0x11 => 0xA2,
                0x12 => 0xA4,
                o => o as usize,
            }] = 0x80;
        }
        let _ = SetKeyboardState(&est);
        let alt = mods.contains(&0x12) && !mods.contains(&0x11);
        let extra = matches!(k, 0x21..=0x28 | 0x2D | 0x2E) as isize;
        let sc = MapVirtualKeyW(k as u32, MAPVK_VK_TO_VSC) as isize;
        let l = 1 | (sc << 16) | (extra << 24) | ((alt as isize) << 29);
        let (d, u) = if alt { (WM_SYSKEYDOWN, WM_SYSKEYUP) } else { (WM_KEYDOWN, WM_KEYUP) };
        for m in mods {
            manda(h, d, *m as usize, LPARAM(1 | ((MapVirtualKeyW(*m as u32, MAPVK_VK_TO_VSC) as isize) << 16)));
        }
        manda(h, d, k as usize, LPARAM(l));
        assenta(h);
        manda(h, u, k as usize, LPARAM(l | (3 << 30)));
        assenta(h);
        let _ = SetKeyboardState(&[0u8; 256]);
        for m in mods {
            let sc = MapVirtualKeyW(*m as u32, MAPVK_VK_TO_VSC) as isize;
            manda(h, WM_KEYUP, *m as usize, LPARAM(1 | (sc << 16) | (3 << 30)));
        }
        dorme(20);
        let _ = AttachThreadInput(eu, fio, false);
    }
}

fn digita(h: HWND, s: &str) {
    for c in s.chars() {
        let mut u = [0u16; 2];
        let k = unsafe { VkKeyScanW(c.encode_utf16(&mut u)[0]) };
        if k == -1 || (k >> 8) & 6 != 0 {
            // Letra sem tecla própria ou com AltGr (ã, ó): vai uma tecla sem
            // função (0xE8), que o Windows não traduz, com o caractere pronto logo atrás.
            for w in c.encode_utf16(&mut u).iter() {
                let p = 0xE8;
                manda(h, WM_KEYDOWN, p, LPARAM(1));
                manda(h, WM_CHAR, *w as usize, LPARAM(1));
                assenta(h);
                manda(h, WM_KEYUP, p, LPARAM(1 | (3 << 30)));
                assenta(h);
            }
            continue;
        }
        let m = (k as u16) >> 8;
        let mods: Vec<u16> = [(1, 0x10), (2, 0x11), (4, 0x12)].iter().filter(|(b, _)| m & b != 0).map(|(_, v)| *v).collect();
        tecla(h, &mods, k as u16 & 0xFF);
    }
}

fn principal() -> Result<(), String> {
    let mut exe = None;
    let (mut args, mut envs, mut passos, mut dados) = (Vec::new(), Vec::new(), String::new(), None);
    let mut it = std::env::args().skip(1);
    while let Some(a) = it.next() {
        let mut v = || it.next().ok_or(format!("falta o valor de {a}"));
        match a.as_str() {
            "--exe" => exe = Some(v()?),
            "--arg" => args.push(v()?),
            "--env" => envs.push(v()?),
            "--passos" => passos = v()?,
            "--dados" => dados = Some(PathBuf::from(v()?)),
            _ => return Err(format!("opção desconhecida: {a}")),
        }
    }
    let exe = std::path::absolute(exe.ok_or("falta --exe")?).map_err(|e| e.to_string())?;
    let id = std::process::id();
    let temporaria = dados.is_none();
    let pasta = dados.unwrap_or_else(|| std::env::temp_dir().join(format!("palco-{id}")));
    let pasta = std::path::absolute(pasta).map_err(|e| e.to_string())?;
    std::fs::create_dir_all(&pasta).map_err(|e| e.to_string())?;

    // Este processo ainda não tem filhos nem outras threads lendo o ambiente.
    unsafe {
        std::env::set_var("APPDATA", &pasta);
        std::env::set_var("LOCALAPPDATA", &pasta);
        std::env::set_var("APPS_TESTE", "1");
        if std::env::var_os("SLINT_BACKEND").is_none() {
            std::env::set_var("SLINT_BACKEND", "winit-software");
        }
        for e in &envs {
            let (k, v) = e.split_once('=').ok_or("--env é K=V")?;
            std::env::set_var(k, v);
        }
    }

    let resultado = unsafe { encena(&exe, &args, &passos, id) };
    if temporaria {
        dorme(200);
        let _ = std::fs::remove_dir_all(&pasta);
    }
    resultado
}

unsafe fn encena(exe: &std::path::Path, args: &[String], passos: &str, id: u32) -> Result<(), String> {
    unsafe {
        let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        let nome = HSTRING::from(format!("palco-{id}"));
        let mesa = CreateDesktopW(&nome, PCWSTR::null(), None, DESKTOP_CONTROL_FLAGS(0), 0x1FF, None)
            .map_err(|e| format!("não criei a área escondida: {e}"))?;
        SetThreadDesktop(mesa).map_err(|e| e.to_string())?;

        let job = CreateJobObjectW(None, None).map_err(|e| e.to_string())?;
        let mut lim = JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();
        lim.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
        SetInformationJobObject(job, JobObjectExtendedLimitInformation, &lim as *const _ as *const _, size_of_val(&lim) as u32)
            .map_err(|e| e.to_string())?;

        let mut linha = format!("\"{}\"", exe.display());
        for a in args {
            linha += &format!(" \"{a}\"");
        }
        let mut linha: Vec<u16> = linha.encode_utf16().chain([0]).collect();
        let mut nome_w: Vec<u16> = format!("palco-{id}").encode_utf16().chain([0]).collect();
        let ini = STARTUPINFOW {
            cb: size_of::<STARTUPINFOW>() as u32,
            lpDesktop: PWSTR(nome_w.as_mut_ptr()),
            ..Default::default()
        };
        let mut pi = PROCESS_INFORMATION::default();
        CreateProcessW(None, Some(PWSTR(linha.as_mut_ptr())), None, None, false, CREATE_SUSPENDED | CREATE_NO_WINDOW, None, None, &ini, &mut pi)
            .map_err(|e| format!("não abri o app: {e}"))?;
        if let Err(e) = AssignProcessToJobObject(job, pi.hProcess) {
            let _ = TerminateProcess(pi.hProcess, 1);
            return Err(format!("não prendi o app no job: {e}"));
        }
        ResumeThread(pi.hThread);

        let comeco = Instant::now();
        let r = roda(mesa, passos, comeco, pi.hProcess);
        let _ = TerminateJobObject(job, 0);
        let _ = CloseHandle(job);
        r
    }
}

fn roda(mesa: HDESK, passos: &str, comeco: Instant, proc_: HANDLE) -> Result<(), String> {
    let mut filtro = String::new();
    while escolher(mesa, "").is_none() {
        if unsafe { WaitForSingleObject(proc_, 0) } == WAIT_OBJECT_0 {
            return Err("o app fechou antes de abrir a janela".into());
        }
        if comeco.elapsed() > Duration::from_secs(30) {
            return Err("nenhuma janela em 30 s".into());
        }
        dorme(100);
    }
    dorme(700);
    for p in passos.split(';').map(str::trim).filter(|p| !p.is_empty()) {
        if comeco.elapsed() > TEMPO_MAXIMO {
            return Err("passou de 90 s; encerrei".into());
        }
        let (cmd, val) = p.split_once(':').unwrap_or((p, ""));
        if cmd == "espera" {
            dorme((val.parse::<f32>().map_err(|_| format!("espera inválida: {val}"))? * 1000.0) as u64);
            continue;
        }
        if cmd == "janela" {
            filtro = val.to_string();
            continue;
        }
        if cmd == "janelas" {
            for (i, j) in janelas(mesa).iter().enumerate() {
                println!("#{i} {}x{} em {},{} \"{}\"", j.r.right - j.r.left, j.r.bottom - j.r.top, j.r.left, j.r.top, j.titulo);
            }
            continue;
        }
        let h = escolher(mesa, &filtro).ok_or(format!("janela não encontrada: \"{filtro}\""))?.h;
        let n = numeros(val);
        let precisa = |k: usize| if n.len() < k { Err(format!("faltam números em {p}")) } else { Ok(()) };
        match cmd {
            "foto" => println!("{}", foto(h, val)?),
            "clique" | "direito" | "duplo" => {
                precisa(2)?;
                botao(h, n[0], n[1], cmd == "direito", if cmd == "duplo" { 2 } else { 1 });
                dorme(250);
            }
            "mover" => {
                precisa(2)?;
                manda(h, WM_MOUSEMOVE, 0, cliente(h, n[0], n[1]));
                dorme(250);
            }
            "arrasta" => {
                precisa(4)?;
                foca(h);
                manda(h, WM_MOUSEMOVE, 0, cliente(h, n[0], n[1]));
                manda(h, WM_LBUTTONDOWN, 1, cliente(h, n[0], n[1]));
                for i in 1..=20 {
                    let (x, y) = (n[0] + (n[2] - n[0]) * i / 20, n[1] + (n[3] - n[1]) * i / 20);
                    manda(h, WM_MOUSEMOVE, 1, cliente(h, x, y));
                    dorme(12);
                }
                manda(h, WM_LBUTTONUP, 0, cliente(h, n[2], n[3]));
                dorme(250);
            }
            "roda" => {
                precisa(3)?;
                manda(h, WM_MOUSEMOVE, 0, cliente(h, n[0], n[1]));
                let mut r = RECT::default();
                unsafe {
                    let _ = GetWindowRect(h, &mut r);
                }
                let l = (((r.top + n[1]) as isize & 0xFFFF) << 16) | ((r.left + n[0]) as isize & 0xFFFF);
                manda(h, WM_MOUSEWHEEL, (((n[2] * 120) as i16 as u16 as usize) << 16) as usize, LPARAM(l));
                dorme(250);
            }
            "texto" => {
                foca(h);
                digita(h, val);
                dorme(150);
            }
            "tecla" => {
                foca(h);
                let mut partes: Vec<u16> = Vec::new();
                for t in val.split('+') {
                    partes.push(vk(&t.trim().to_lowercase()).ok_or(format!("tecla desconhecida: {t}"))?);
                }
                let k = partes.pop().ok_or("tecla vazia")?;
                tecla(h, &partes, k);
                dorme(200);
            }
            "tamanho" => {
                precisa(2)?;
                unsafe {
                    let _ = SetWindowPos(h, None, 0, 0, n[0], n[1], SWP_NOMOVE | SWP_NOZORDER | SWP_NOACTIVATE);
                }
                dorme(500);
            }
            "fechar" => {
                manda(h, WM_CLOSE, 0, LPARAM(0));
                // Dá tempo de o app gravar e sair sozinho; quem só esconde a janela não segura.
                unsafe { WaitForSingleObject(proc_, 5000) };
            }
            _ => return Err(format!("passo desconhecido: {p}")),
        }
    }
    Ok(())
}

fn main() {
    if let Err(e) = principal() {
        eprintln!("palco: {e}");
        std::process::exit(1);
    }
}
