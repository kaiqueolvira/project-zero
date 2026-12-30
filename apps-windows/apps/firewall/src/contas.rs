//! Nomes de usuários e grupos ↔ a lista em SDDL que o firewall guarda.

use windows::Win32::Foundation::{HLOCAL, LocalFree};
use windows::Win32::Security::Authorization::{ConvertSidToStringSidW, ConvertStringSidToSidW};
use windows::Win32::Security::*;
use windows::core::{HSTRING, PWSTR};

pub fn nome_do_sid(sid: &str) -> Option<String> {
    unsafe {
        let mut p = PSID::default();
        ConvertStringSidToSidW(&HSTRING::from(sid), &mut p).ok()?;
        let (mut n, mut d) = ([0u16; 256], [0u16; 256]);
        let (mut tn, mut td, mut u) = (256, 256, SID_NAME_USE::default());
        let r = LookupAccountSidW(None, p, Some(PWSTR(n.as_mut_ptr())), &mut tn, Some(PWSTR(d.as_mut_ptr())), &mut td, &mut u);
        let _ = LocalFree(Some(HLOCAL(p.0)));
        r.ok()?;
        let (n, d) = (String::from_utf16_lossy(&n[..tn as usize]), String::from_utf16_lossy(&d[..td as usize]));
        Some(if d.is_empty() { n } else { format!(r"{d}\{n}") })
    }
}

fn sid_do_nome(nome: &str) -> Option<String> {
    unsafe {
        let mut sid = [0u8; 256];
        let mut d = [0u16; 256];
        let (mut ts, mut td, mut u) = (256, 256, SID_NAME_USE::default());
        let p = PSID(sid.as_mut_ptr() as *mut _);
        LookupAccountNameW(None, &HSTRING::from(nome), Some(p), &mut ts, Some(PWSTR(d.as_mut_ptr())), &mut td, &mut u).ok()?;
        let mut t = PWSTR::null();
        ConvertSidToStringSidW(p, &mut t).ok()?;
        let s = t.to_string().ok();
        let _ = LocalFree(Some(HLOCAL(t.0 as *mut _)));
        s
    }
}

/// SIDs permitidos numa lista "O:LSD:(A;;CC;;;S-1-5-…)…". `None` se tiver algo além disso.
fn sids(sddl: &str) -> Option<Vec<String>> {
    if sddl.is_empty() {
        return Some(Vec::new());
    }
    let resto = &sddl[sddl.find("D:")? + 2..];
    let mut v = Vec::new();
    for ace in resto.split('(').skip(1) {
        let c: Vec<&str> = ace.strip_suffix(')')?.split(';').collect();
        // Só "permitir": exceções (D) ficam como estão, sem a tela mexer nelas.
        if c.len() != 6 || c[0] != "A" {
            return None;
        }
        v.push(c[5].to_string());
    }
    Some(v)
}

/// Texto para a tela: "PC\ana; BUILTIN\Usuários". `None` quando não dá para editar aqui.
pub fn para_nomes(sddl: &str) -> Option<String> {
    Some(sids(sddl)?.into_iter().map(|s| nome_do_sid(&s).unwrap_or(s)).collect::<Vec<_>>().join("; "))
}

pub fn para_sddl(nomes: &str) -> Result<String, String> {
    let mut s = String::new();
    for n in nomes.split(';').map(str::trim).filter(|n| !n.is_empty()) {
        let sid = if n.starts_with("S-1-") { nome_do_sid(n).map(|_| n.to_string()) } else { sid_do_nome(n) };
        s += &format!("(A;;CC;;;{})", sid.ok_or_else(|| format!("não achei a conta \"{n}\""))?);
    }
    Ok(if s.is_empty() { s } else { format!("O:LSD:{s}") })
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn le_a_lista() {
        assert_eq!(sids("O:LSD:(A;;CC;;;S-1-5-32-544)(A;;CC;;;S-1-1-0)").unwrap(), ["S-1-5-32-544", "S-1-1-0"]);
        assert!(sids("O:LSD:(D;;CC;;;S-1-1-0)").is_none());
        assert!(sids("").unwrap().is_empty());
    }

    #[test]
    fn ida_e_volta_com_conta_que_todo_windows_tem() {
        let s = "O:LSD:(A;;CC;;;S-1-5-32-544)";
        let n = para_nomes(s).unwrap();
        assert!(!n.is_empty() && !n.starts_with("S-1"));
        assert_eq!(para_sddl(&n).unwrap(), s);
        assert!(para_sddl("conta-que-nao-existe-xyz").is_err());
        assert_eq!(para_sddl(" ").unwrap(), "");
    }
}
