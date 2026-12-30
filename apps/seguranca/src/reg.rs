//! Registro do Windows: leitura livre; escrita só pelas ações da lista fechada (`acoes.rs`).

use windows::Win32::Foundation::{ERROR_FILE_NOT_FOUND, ERROR_NO_MORE_ITEMS, ERROR_PATH_NOT_FOUND, ERROR_SUCCESS, WIN32_ERROR};
use windows::Win32::System::Registry::*;
use windows::core::{HSTRING, PWSTR};

pub const LM: HKEY = HKEY_LOCAL_MACHINE;
pub const CU: HKEY = HKEY_CURRENT_USER;

pub type Erro = windows::core::Error;

struct Chave(HKEY);

impl Drop for Chave {
    fn drop(&mut self) {
        unsafe {
            let _ = RegCloseKey(self.0);
        }
    }
}

fn ausente(e: WIN32_ERROR) -> bool {
    e == ERROR_FILE_NOT_FOUND || e == ERROR_PATH_NOT_FOUND
}

fn abrir(raiz: HKEY, chave: &str, acesso: REG_SAM_FLAGS) -> Result<Option<Chave>, Erro> {
    let mut h = HKEY::default();
    let e = unsafe { RegOpenKeyExW(raiz, &HSTRING::from(chave), None, acesso | KEY_WOW64_64KEY, &mut h) };
    if ausente(e) {
        return Ok(None);
    }
    e.ok()?;
    Ok(Some(Chave(h)))
}

/// Tipo e bytes de um valor. `Ok(None)` quando a chave ou o valor não existe.
pub fn bruto(raiz: HKEY, chave: &str, nome: &str) -> Result<Option<(u32, Vec<u8>)>, Erro> {
    let Some(k) = abrir(raiz, chave, KEY_READ)? else { return Ok(None) };
    let nome = HSTRING::from(nome);
    let (mut tipo, mut n) = (REG_VALUE_TYPE::default(), 0u32);
    let e = unsafe { RegQueryValueExW(k.0, &nome, None, Some(&mut tipo), None, Some(&mut n)) };
    if ausente(e) {
        return Ok(None);
    }
    e.ok()?;
    let mut b = vec![0u8; n as usize];
    unsafe { RegQueryValueExW(k.0, &nome, None, Some(&mut tipo), Some(b.as_mut_ptr()), Some(&mut n)) }.ok()?;
    b.truncate(n as usize);
    Ok(Some((tipo.0, b)))
}

pub fn dword(raiz: HKEY, chave: &str, nome: &str) -> Result<Option<u32>, Erro> {
    Ok(bruto(raiz, chave, nome)?.and_then(|(t, b)| (t == REG_DWORD.0 && b.len() >= 4).then(|| u32::from_le_bytes([b[0], b[1], b[2], b[3]]))))
}

pub fn texto(raiz: HKEY, chave: &str, nome: &str) -> Result<Option<String>, Erro> {
    Ok(bruto(raiz, chave, nome)?.and_then(|(t, b)| {
        (t == REG_SZ.0 || t == REG_EXPAND_SZ.0).then(|| {
            let w: Vec<u16> = b.chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).take_while(|c| *c != 0).collect();
            String::from_utf16_lossy(&w)
        })
    }))
}

pub fn subchaves(raiz: HKEY, chave: &str) -> Result<Vec<String>, Erro> {
    let Some(k) = abrir(raiz, chave, KEY_READ)? else { return Ok(Vec::new()) };
    let mut v = Vec::new();
    for i in 0.. {
        let mut b = [0u16; 256];
        let mut n = b.len() as u32;
        let e = unsafe { RegEnumKeyExW(k.0, i, Some(PWSTR(b.as_mut_ptr())), &mut n, None, None, None, None) };
        if e == ERROR_NO_MORE_ITEMS {
            break;
        }
        if e == ERROR_SUCCESS {
            v.push(String::from_utf16_lossy(&b[..n as usize]));
        } else {
            e.ok()?;
        }
    }
    Ok(v)
}

/// Valor que uma ação pode gravar.
#[derive(Clone, Debug, PartialEq)]
pub enum Gravar {
    Dword(u32),
    Texto(&'static str),
    Qword(Vec<u8>),
    Binario(Vec<u8>),
    Apagar,
}

/// Grava um valor. Só `acoes::executar` chama (a trava de teste fica lá e aqui).
pub fn gravar(raiz: HKEY, chave: &str, nome: &str, v: &Gravar) -> Result<(), Erro> {
    if crate::travado() {
        return Err(Erro::new(windows::Win32::Foundation::E_ABORT, "em teste, nada é gravado no registro"));
    }
    let nome = HSTRING::from(nome);
    if *v == Gravar::Apagar {
        let Some(k) = abrir(raiz, chave, KEY_SET_VALUE)? else { return Ok(()) };
        let e = unsafe { RegDeleteValueW(k.0, &nome) };
        return if ausente(e) { Ok(()) } else { e.ok() };
    }
    let mut h = HKEY::default();
    unsafe {
        RegCreateKeyExW(raiz, &HSTRING::from(chave), None, None, REG_OPTION_NON_VOLATILE, KEY_SET_VALUE | KEY_WOW64_64KEY, None, &mut h, None)
    }
    .ok()?;
    let k = Chave(h);
    let (tipo, b) = match v {
        Gravar::Dword(d) => (REG_DWORD, d.to_le_bytes().to_vec()),
        Gravar::Texto(t) => (REG_SZ, t.encode_utf16().chain([0]).flat_map(u16::to_le_bytes).collect()),
        Gravar::Qword(b) => (REG_QWORD, b.clone()),
        Gravar::Binario(b) => (REG_BINARY, b.clone()),
        Gravar::Apagar => unreachable!(),
    };
    unsafe { RegSetValueExW(k.0, &nome, None, tipo, Some(&b)) }.ok()
}
