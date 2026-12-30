//! Toque dos alarmes usando os sons que já vêm no Windows (C:\Windows\Media).

use std::path::{Path, PathBuf};

use windows::Win32::Media::Audio::{PlaySoundW, SND_ALIAS, SND_ASYNC, SND_FILENAME, SND_FLAGS, SND_LOOP, SND_NODEFAULT};
use windows::core::{HSTRING, PCWSTR};

/// Sons de alarme disponíveis: (nome, arquivo).
pub fn available() -> Vec<(String, PathBuf)> {
    let windir = std::env::var_os("WINDIR").map(PathBuf::from).unwrap_or_else(|| PathBuf::from(r"C:\Windows"));
    let media = windir.join("Media");
    let mut out = vec![];
    for i in 1..=10 {
        let p = media.join(format!("Alarm{i:02}.wav"));
        if p.exists() {
            out.push((format!("Alarme {i}"), p));
        }
    }
    for i in 1..=10 {
        let p = media.join(format!("Ring{i:02}.wav"));
        if p.exists() {
            out.push((format!("Toque {i}"), p));
        }
    }
    // Os do sistema vêm depois: a posição na lista é o que fica gravado em cada alarme.
    for (nome, arq) in [
        ("Sinos", "chimes"),
        ("Acorde", "chord"),
        ("Ding", "ding"),
        ("Tarará", "tada"),
        ("Notificação", "Windows Notify"),
        ("Calendário", "Windows Notify Calendar"),
        ("Mensagem", "Windows Notify Messaging"),
        ("E-mail", "Windows Notify Email"),
        ("Aproximação", "Windows Proximity Notification"),
        ("Desbloqueio", "Windows Unlock"),
    ] {
        let p = media.join(format!("{arq}.wav"));
        if p.exists() {
            out.push((nome.to_string(), p));
        }
    }
    out
}

/// Em teste, nada toca.
fn mudo() -> bool {
    cfg!(test) || fluent::em_teste()
}

/// Duração do WAV, pelo cabeçalho.
pub fn duracao(path: &Path) -> std::time::Duration {
    use std::io::Read;
    let mut b = [0u8; 32];
    let lido = std::fs::File::open(path).and_then(|mut f| {
        f.read_exact(&mut b)?;
        Ok(f.metadata()?.len())
    });
    let taxa = u32::from_le_bytes([b[28], b[29], b[30], b[31]]) as u64;
    let s = match lido {
        Ok(n) if taxa > 0 => (n * 1000 / taxa).clamp(500, 60_000),
        _ => 3000,
    };
    std::time::Duration::from_millis(s)
}

/// Toca uma vez.
pub fn play_once(path: &Path) {
    if mudo() {
        return;
    }
    let h = HSTRING::from(path.as_os_str());
    unsafe {
        let _ = PlaySoundW(PCWSTR(h.as_ptr()), None, SND_FILENAME | SND_ASYNC | SND_NODEFAULT);
    }
}

pub fn play_loop(path: &Path) {
    if mudo() {
        return;
    }
    let h = HSTRING::from(path.as_os_str());
    unsafe {
        let _ = PlaySoundW(PCWSTR(h.as_ptr()), None, SND_FILENAME | SND_ASYNC | SND_LOOP | SND_NODEFAULT);
    }
}

pub fn play_default() {
    if mudo() {
        return;
    }
    let h = HSTRING::from("SystemNotification");
    unsafe {
        let _ = PlaySoundW(PCWSTR(h.as_ptr()), None, SND_ALIAS | SND_ASYNC);
    }
}

pub fn stop() {
    if mudo() {
        return;
    }
    unsafe {
        let _ = PlaySoundW(PCWSTR::null(), None, SND_FLAGS(0));
    }
}

#[cfg(test)]
mod testes {
    /// A posição é gravada em cada alarme: os 20 primeiros não podem mudar de lugar.
    #[test]
    fn ordem_dos_sons() {
        let nomes: Vec<String> = super::available().into_iter().map(|s| s.0).collect();
        if nomes.len() >= 20 {
            assert_eq!((nomes[0].as_str(), nomes[9].as_str(), nomes[10].as_str(), nomes[19].as_str()), ("Alarme 1", "Alarme 10", "Toque 1", "Toque 10"));
        }
    }
}
