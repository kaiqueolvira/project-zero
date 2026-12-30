//! Leituras do teclado de verdade (travas, repetição), autoinício e reabrir como administrador.

use std::time::Duration;
use windows::Win32::Foundation::ERROR_FILE_NOT_FOUND;
use windows::Win32::System::Registry::{HKEY_CURRENT_USER, REG_SZ, RegDeleteKeyValueW, RegSetKeyValueW};
use windows::Win32::UI::Input::KeyboardAndMouse::{GetAsyncKeyState, GetKeyState, VK_CAPITAL, VK_NUMLOCK, VK_SCROLL};
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{HSTRING, PCWSTR};

/// Caps, Num e Scroll Lock ligados agora. O estado das travas é copiado por linha de execução
/// quando ela nasce; como esta janela nunca recebe teclas, uma linha nova lê o valor atual.
pub fn travas() -> [bool; 3] {
    let le = || [VK_CAPITAL, VK_NUMLOCK, VK_SCROLL].map(|k| unsafe { GetKeyState(k.0 as i32) } & 1 != 0);
    std::thread::spawn(le).join().unwrap_or_default()
}

/// A tecla está apertada neste instante? (Só para acender a tecla na tela; nada é guardado.)
pub fn apertada(vk: u32) -> bool {
    unsafe { GetAsyncKeyState(vk as i32) < 0 }
}

/// Espera e intervalo da repetição, como no Painel de Controle.
pub fn repeticao() -> (Duration, Duration) {
    // No palco o botão fica apertado por pouco tempo: `TECLADO_REPETE=60,30` encurta a espera.
    if fluent::em_teste()
        && let Some((a, b)) = std::env::var("TECLADO_REPETE").ok().and_then(|v| v.split_once(',').and_then(|(a, b)| Some((a.parse().ok()?, b.parse().ok()?))))
    {
        return (Duration::from_millis(a), Duration::from_millis(b));
    }
    let le = |q, padrao: u32| {
        let mut v = padrao;
        let ok = unsafe { SystemParametersInfoW(q, 0, Some(&mut v as *mut u32 as *mut _), SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0)) };
        if ok.is_ok() { v } else { padrao }
    };
    tempos(le(SPI_GETKEYBOARDDELAY, 1), le(SPI_GETKEYBOARDSPEED, 31))
}

fn tempos(atraso: u32, velocidade: u32) -> (Duration, Duration) {
    // 0..3 = 250 a 1000 ms; 0..31 = 2,5 a 30 por segundo.
    let por_segundo = 2.5 + velocidade.min(31) as f32 * 27.5 / 31.0;
    (Duration::from_millis(250 * (atraso.min(3) as u64 + 1)), Duration::from_millis((1000.0 / por_segundo).round() as u64))
}

/// Abrir junto com o Windows. Só a pedido da pessoa.
pub fn definir_autoinicio(ligar: bool) -> Result<(), String> {
    if fluent::em_teste() {
        return Ok(());
    }
    let chave = HSTRING::from(r"Software\Microsoft\Windows\CurrentVersion\Run");
    let valor = HSTRING::from("AppsLimpos Teclado Virtual");
    unsafe {
        if ligar {
            let exe = std::env::current_exe().map_err(|e| e.to_string())?;
            let linha: Vec<u16> = format!("\"{}\"", exe.display()).encode_utf16().chain([0]).collect();
            RegSetKeyValueW(HKEY_CURRENT_USER, &chave, &valor, REG_SZ.0, Some(linha.as_ptr() as *const _), (linha.len() * 2) as u32)
                .ok()
                .map_err(|e| e.message())
        } else {
            match RegDeleteKeyValueW(HKEY_CURRENT_USER, &chave, &valor) {
                ERROR_FILE_NOT_FOUND => Ok(()),
                r => r.ok().map_err(|e| e.message()),
            }
        }
    }
}

/// Reabre este mesmo programa como administrador; o Windows pergunta antes.
pub fn reabrir_admin() -> Result<(), String> {
    use windows::Win32::UI::Shell::{SEE_MASK_FLAG_NO_UI, SEE_MASK_NOASYNC, SHELLEXECUTEINFOW, ShellExecuteExW};
    if fluent::em_teste() {
        return Err("modo de teste: não abre nada".into());
    }
    let exe = HSTRING::from(std::env::current_exe().map_err(|e| e.to_string())?.as_os_str());
    let args = HSTRING::from(format!("{ESPERAR}{}", std::process::id()));
    let verbo = HSTRING::from("runas");
    let mut i = SHELLEXECUTEINFOW {
        cbSize: size_of::<SHELLEXECUTEINFOW>() as u32,
        fMask: SEE_MASK_FLAG_NO_UI | SEE_MASK_NOASYNC,
        lpVerb: PCWSTR(verbo.as_ptr()),
        lpFile: PCWSTR(exe.as_ptr()),
        lpParameters: PCWSTR(args.as_ptr()),
        nShow: SW_SHOWNORMAL.0,
        ..Default::default()
    };
    unsafe { ShellExecuteExW(&mut i) }.map_err(|e| e.message())
}

const ESPERAR: &str = "--esperar=";

/// Argumento interno: o número do processo antigo, que precisa sair antes (instância única).
pub fn pid_a_esperar(args: impl Iterator<Item = String>) -> Option<u32> {
    args.filter_map(|a| a.strip_prefix(ESPERAR)?.parse().ok()).find(|p| *p != 0)
}

pub fn esperar(pid: u32) {
    use windows::Win32::Foundation::CloseHandle;
    use windows::Win32::System::Threading::{OpenProcess, PROCESS_SYNCHRONIZE, WaitForSingleObject};
    unsafe {
        if let Ok(p) = OpenProcess(PROCESS_SYNCHRONIZE, false, pid) {
            WaitForSingleObject(p, 5000);
            let _ = CloseHandle(p);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn repeticao_do_painel_de_controle() {
        assert_eq!(tempos(0, 0), (Duration::from_millis(250), Duration::from_millis(400)));
        let (a, i) = tempos(9, 99);
        assert_eq!(a, Duration::from_millis(1000));
        assert!((i.as_millis() as i64 - 33).abs() <= 1);
    }

    #[test]
    fn argumento_interno_so_aceita_numero() {
        let v = |s: &str| pid_a_esperar(std::iter::once(s.to_string()));
        assert_eq!(v("--esperar=42"), Some(42));
        assert_eq!(v("--esperar=0"), None);
        assert_eq!(v("--esperar=4 & calc"), None);
        assert_eq!(v("outra"), None);
    }
}
