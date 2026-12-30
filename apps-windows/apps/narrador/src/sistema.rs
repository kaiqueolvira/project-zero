//! Data, bateria, rede, área de transferência, cortina e aviso à Lupa. As ações param em teste.

use std::sync::OnceLock;
use windows::Win32::Foundation::{HANDLE, HWND, LPARAM, WPARAM};
use windows::Win32::NetworkManagement::IpHelper::GetBestInterface;
use windows::Win32::System::DataExchange::*;
use windows::Win32::System::Memory::*;
use windows::Win32::System::Power::{GetSystemPowerStatus, SYSTEM_POWER_STATUS};
use windows::Win32::System::SystemInformation::GetLocalTime;
use windows::Win32::UI::Magnification::*;
use windows::Win32::UI::WindowsAndMessaging::{GetForegroundWindow, HWND_BROADCAST, PostMessageW, RegisterWindowMessageW, SetForegroundWindow};
use windows::core::w;

const MESES: [&str; 12] = ["janeiro", "fevereiro", "março", "abril", "maio", "junho", "julho", "agosto", "setembro", "outubro", "novembro", "dezembro"];
const DIAS: [&str; 7] = ["domingo", "segunda-feira", "terça-feira", "quarta-feira", "quinta-feira", "sexta-feira", "sábado"];

pub fn data_hora() -> String {
    let t = unsafe { GetLocalTime() };
    frase_data(t.wHour, t.wMinute, t.wDayOfWeek, t.wDay, t.wMonth, t.wYear)
}

fn frase_data(h: u16, m: u16, semana: u16, d: u16, mes: u16, ano: u16) -> String {
    let (s, n) = (DIAS[semana.min(6) as usize], MESES[(mes.clamp(1, 12) - 1) as usize]);
    format!("{h}:{m:02}, {s}, {d} de {n} de {ano}")
}

pub fn bateria_e_rede() -> String {
    let mut p = SYSTEM_POWER_STATUS::default();
    let ok = unsafe { GetSystemPowerStatus(&mut p) }.is_ok();
    let mut i = 0;
    // Só consulta a tabela de rotas deste computador; nada é enviado.
    let rede = unsafe { GetBestInterface(u32::from_ne_bytes([1, 1, 1, 1]), &mut i) } == 0;
    frase_bateria(ok.then_some((p.BatteryFlag, p.BatteryLifePercent, p.ACLineStatus)), rede)
}

fn frase_bateria(b: Option<(u8, u8, u8)>, rede: bool) -> String {
    let r = if rede { "rede conectada" } else { "sem rede" };
    match b {
        Some((f, n, ca)) if f & 128 == 0 && f != 255 && n <= 100 => format!("Bateria {n} por cento, {}, {r}", if ca == 1 { "na tomada" } else { "fora da tomada" }),
        _ => format!("Sem bateria, {r}"),
    }
}

pub fn copiar(t: &str) -> Result<(), String> {
    if crate::travado() {
        return Err("nos testes a área de transferência não muda".into());
    }
    let v: Vec<u16> = t.encode_utf16().chain([0]).collect();
    unsafe {
        OpenClipboard(None).map_err(|e| e.message())?;
        let r = (|| {
            EmptyClipboard()?;
            let h = GlobalAlloc(GMEM_MOVEABLE, v.len() * 2)?;
            let p = GlobalLock(h) as *mut u16;
            if p.is_null() {
                return Err(windows::core::Error::from_win32());
            }
            std::ptr::copy_nonoverlapping(v.as_ptr(), p, v.len());
            let _ = GlobalUnlock(h);
            SetClipboardData(13, Some(HANDLE(h.0))).map(|_| ())
        })();
        let _ = CloseClipboard();
        r.map_err(|e| e.message())
    }
}

/// Escurece a tela toda sem desligá-la: ninguém ao lado lê o que o Narrador lê.
pub fn cortina(sim: bool) -> Result<(), String> {
    if crate::travado() {
        return Err("nos testes a tela não muda".into());
    }
    let mut m = [0.0f32; 25];
    m[18] = 1.0;
    m[24] = 1.0;
    if !sim {
        for i in 0..5 {
            m[i * 6] = 1.0;
        }
    }
    let ok = unsafe { MagInitialize().as_bool() && MagSetFullscreenColorEffect(&MAGCOLOREFFECT { transform: m }).as_bool() };
    if ok { Ok(()) } else { Err("o Windows não escureceu a tela".into()) }
}

/// Diz à Lupa deste conjunto onde o Narrador está, para ela acompanhar.
pub fn avisar_lupa(r: (i32, i32, i32, i32)) {
    if crate::travado() {
        return;
    }
    static MSG: OnceLock<u32> = OnceLock::new();
    let m = *MSG.get_or_init(|| unsafe { RegisterWindowMessageW(w!("AppsLimpos.CursorDoNarrador")) });
    let (a, b) = pacote(r);
    unsafe {
        let _ = PostMessageW(Some(HWND_BROADCAST), m, WPARAM(a as usize), LPARAM(b as isize));
    }
}

/// O processo é o Outlook (clássico ou novo)? Só o nome do programa é consultado.
pub fn e_outlook(pid: u32) -> bool {
    use windows::Win32::System::Threading::*;
    unsafe {
        let Ok(h) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) else { return false };
        let (mut b, mut n) = ([0u16; 1024], 1024);
        let ok = QueryFullProcessImageNameW(h, PROCESS_NAME_WIN32, windows::core::PWSTR(b.as_mut_ptr()), &mut n).is_ok();
        let _ = windows::Win32::Foundation::CloseHandle(h);
        ok && nome_do_outlook(&String::from_utf16_lossy(&b[..n as usize]))
    }
}

fn nome_do_outlook(caminho: &str) -> bool {
    let n = caminho.rsplit('\\').next().unwrap_or_default().to_ascii_lowercase();
    n == "outlook.exe" || n == "olk.exe"
}

pub fn frente() -> isize {
    unsafe { GetForegroundWindow().0 as isize }
}

/// Devolve a frente ao programa em que a pessoa estava.
pub fn devolver_frente(h: isize) {
    if crate::travado() || h == 0 {
        return;
    }
    unsafe {
        let _ = SetForegroundWindow(HWND(h as *mut _));
    }
}

fn pacote(r: (i32, i32, i32, i32)) -> (u64, u64) {
    let j = |a: i32, b: i32| a as u32 as u64 | (b as u32 as u64) << 32;
    (j(r.0, r.1), j(r.2, r.3))
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn frases() {
        assert_eq!(frase_data(9, 5, 2, 22, 12, 2026), "9:05, terça-feira, 22 de dezembro de 2026");
        assert_eq!(frase_bateria(Some((1, 80, 0)), true), "Bateria 80 por cento, fora da tomada, rede conectada");
        assert_eq!(frase_bateria(Some((128, 255, 1)), false), "Sem bateria, sem rede");
    }

    #[test]
    fn pacote_da_lupa_com_monitor_a_esquerda() {
        let (a, b) = pacote((-1920, 10, 300, 20));
        assert_eq!((a as u32 as i32, (a >> 32) as u32 as i32, b as u32, (b >> 32) as u32), (-1920, 10, 300, 20));
    }

    #[test]
    fn reconhece_o_outlook() {
        assert!(nome_do_outlook(r"C:\Office\OUTLOOK.EXE") && nome_do_outlook("olk.exe") && !nome_do_outlook(r"C:\outlook.exe\outro.exe"));
        assert!(!e_outlook(std::process::id()));
    }

    #[test]
    fn em_teste_nada_muda() {
        assert!(copiar("x").is_err() && cortina(true).is_err());
        avisar_lupa((0, 0, 1, 1));
        devolver_frente(1);
    }
}
