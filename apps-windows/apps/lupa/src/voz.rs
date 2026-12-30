//! Vozes instaladas no Windows, faladas aqui mesmo (SAPI). Em teste não há som: uma voz de
//! mentira só marca o tempo, para a tela funcionar.

use std::time::Instant;
use windows::Win32::Media::Speech::*;
use windows::Win32::System::Com::{CLSCTX_ALL, CoCreateInstance};
use windows::Win32::System::Registry::*;
use windows::core::{HSTRING, PWSTR, Result};

#[derive(Clone, Debug, PartialEq)]
pub struct VozInstalada {
    /// Caminho do token no registro.
    pub id: String,
    pub nome: String,
    pub idioma: u16,
}

fn texto(chave: &str, valor: &str) -> Option<String> {
    let mut b = [0u16; 512];
    let mut tam = (b.len() * 2) as u32;
    let r = unsafe {
        RegGetValueW(
            HKEY_LOCAL_MACHINE,
            &HSTRING::from(chave),
            &HSTRING::from(valor),
            RRF_RT_REG_SZ,
            None,
            Some(b.as_mut_ptr() as *mut _),
            Some(&mut tam),
        )
    };
    r.is_ok().then(|| String::from_utf16_lossy(&b[..(tam as usize / 2).saturating_sub(1)]))
}

/// "Microsoft Maria - Portuguese (Brazil)" vira "Maria".
fn curto(n: &str) -> String {
    let n = n.strip_prefix("Microsoft ").unwrap_or(n);
    let n = n.split(" - ").next().unwrap_or(n);
    n.trim_end_matches(" Desktop").to_string()
}

/// Vozes do registro (só leitura): primeiro as em português, sem repetir a mesma voz.
pub fn instaladas() -> Vec<VozInstalada> {
    let mut v: Vec<VozInstalada> = Vec::new();
    for familia in ["Speech_OneCore", "Speech"] {
        let base = format!(r"SOFTWARE\Microsoft\{familia}\Voices\Tokens");
        let mut chave = HKEY::default();
        if unsafe { RegOpenKeyExW(HKEY_LOCAL_MACHINE, &HSTRING::from(&base), None, KEY_READ, &mut chave) }.is_err() {
            continue;
        }
        for i in 0.. {
            let mut b = [0u16; 256];
            let mut n = b.len() as u32;
            if unsafe { RegEnumKeyExW(chave, i, Some(PWSTR(b.as_mut_ptr())), &mut n, None, None, None, None) }.is_err() {
                break;
            }
            let t = String::from_utf16_lossy(&b[..n as usize]);
            let idioma = texto(&format!(r"{base}\{t}\Attributes"), "Language")
                .and_then(|l| u16::from_str_radix(l.split(';').next()?, 16).ok())
                .unwrap_or(0);
            let nome = curto(&texto(&format!(r"{base}\{t}"), "").unwrap_or(t.clone()));
            if !v.iter().any(|x| x.nome == nome && x.idioma == idioma) {
                v.push(VozInstalada { id: format!(r"HKEY_LOCAL_MACHINE\{base}\{t}"), nome, idioma });
            }
        }
        unsafe {
            let _ = RegCloseKey(chave);
        }
    }
    v.sort_by_key(|x| (x.idioma != 0x416, x.idioma, x.nome.clone()));
    v
}

pub enum Voz {
    Sapi(ISpVoice),
    /// (começo, letras, pausada há)
    Muda(Instant, usize, Option<Instant>),
}

pub fn token(id: &str) -> Result<ISpObjectToken> {
    unsafe {
        let t: ISpObjectToken = CoCreateInstance(&SpObjectToken, None, CLSCTX_ALL)?;
        t.SetId(None, &HSTRING::from(id), false)?;
        Ok(t)
    }
}

impl Voz {
    pub fn nova() -> Result<Voz> {
        if fluent::em_teste() || cfg!(test) {
            return Ok(Voz::Muda(Instant::now(), 0, None));
        }
        unsafe { Ok(Voz::Sapi(CoCreateInstance(&SpVoice, None, CLSCTX_ALL)?)) }
    }

    pub fn ajustar(&self, id: &str, velocidade: i32) -> Result<()> {
        if let Voz::Sapi(v) = self {
            unsafe {
                if !id.is_empty() {
                    v.SetVoice(&token(id)?)?;
                }
                v.SetRate(velocidade.clamp(-10, 10))?;
            }
        }
        Ok(())
    }

    /// Cala o que estiver falando e começa `t`, sem esperar.
    pub fn falar(&mut self, t: &str) -> Result<()> {
        match self {
            Voz::Sapi(v) => unsafe {
                let _ = v.Resume();
                v.Speak(&HSTRING::from(t), (SPF_ASYNC.0 | SPF_PURGEBEFORESPEAK.0 | SPF_IS_NOT_XML.0) as u32, None)
            },
            Voz::Muda(i, n, p) => {
                (*i, *n, *p) = (Instant::now(), t.encode_utf16().count(), None);
                Ok(())
            }
        }
    }

    pub fn calar(&mut self) {
        match self {
            Voz::Sapi(v) => unsafe {
                let _ = v.Resume();
                let _ = v.Speak(None, SPF_PURGEBEFORESPEAK.0 as u32, None);
            },
            Voz::Muda(_, n, _) => *n = 0,
        }
    }

    pub fn pausar(&mut self, sim: bool) {
        match self {
            Voz::Sapi(v) => unsafe {
                let _ = if sim { v.Pause() } else { v.Resume() };
            },
            Voz::Muda(i, _, p) => match (sim, *p) {
                (true, None) => *p = Some(Instant::now()),
                (false, Some(q)) => {
                    *i += q.elapsed();
                    *p = None;
                }
                _ => {}
            },
        }
    }

    /// `None` quando terminou; senão a palavra atual (posição e tamanho em UTF-16).
    pub fn palavra(&self) -> Option<(usize, usize)> {
        match self {
            Voz::Sapi(v) => unsafe {
                let mut s = SPVOICESTATUS::default();
                let mut b = PWSTR::null();
                v.GetStatus(&mut s, &mut b).ok()?;
                if !b.is_null() {
                    windows::Win32::System::Com::CoTaskMemFree(Some(b.0 as _));
                }
                (s.dwRunningState != SPRS_DONE.0 as u32).then_some((s.ulInputWordPos as usize, s.ulInputWordLen as usize))
            },
            Voz::Muda(i, n, p) => {
                let passou = p.unwrap_or_else(Instant::now).duration_since(*i).as_millis() as usize / 60;
                (passou < *n).then_some((passou, 1))
            }
        }
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn nome_curto_das_vozes() {
        assert_eq!(curto("Microsoft Maria - Portuguese (Brazil)"), "Maria");
        assert_eq!(curto("Microsoft Maria Desktop - Portuguese(Brazil)"), "Maria");
        assert_eq!(curto("Outra voz"), "Outra voz");
    }

    #[test]
    fn voz_muda_pausa_e_acaba() {
        let mut v = Voz::Muda(Instant::now(), 0, None);
        v.falar("olá mundo").unwrap();
        assert!(v.palavra().is_some());
        v.calar();
        assert!(v.palavra().is_none());
    }

    /// Sintetiza para a memória: confere que as vozes instaladas funcionam sem tocar som.
    /// `cargo test -p lupa -- --ignored vozes_para_a_memoria`
    #[test]
    #[ignore = "usa as vozes instaladas (sem som)"]
    fn vozes_para_a_memoria() {
        use windows::Win32::System::Com::StructuredStorage::CreateStreamOnHGlobal;
        use windows::Win32::System::Com::{COINIT_MULTITHREADED, CoInitializeEx, STATFLAG_NONAME, STATSTG};
        unsafe {
            let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
            for x in instaladas() {
                let v: ISpVoice = CoCreateInstance(&SpVoice, None, CLSCTX_ALL).unwrap();
                let base = CreateStreamOnHGlobal(Default::default(), true).unwrap();
                let s: ISpStream = CoCreateInstance(&SpStream, None, CLSCTX_ALL).unwrap();
                let f = windows::Win32::Media::Audio::WAVEFORMATEX {
                    wFormatTag: 1,
                    nChannels: 1,
                    nSamplesPerSec: 16000,
                    nAvgBytesPerSec: 32000,
                    nBlockAlign: 2,
                    wBitsPerSample: 16,
                    cbSize: 0,
                };
                s.SetBaseStream(&base, &windows::core::GUID::from_u128(0xc31adbae_527f_4ff5_a230_f62bb61ff70c), &f).unwrap();
                v.SetOutput(&s, true).unwrap();
                v.SetVoice(&token(&x.id).unwrap()).unwrap();
                v.Speak(&HSTRING::from("Olá, esta é uma prova."), SPF_IS_NOT_XML.0 as u32, None).unwrap();
                let mut st = STATSTG::default();
                base.Stat(&mut st, STATFLAG_NONAME).unwrap();
                println!("{} ({:#x}): {} bytes", x.nome, x.idioma, st.cbSize);
                assert!(st.cbSize > 16000, "{} não falou", x.nome);
            }
        }
    }
}
