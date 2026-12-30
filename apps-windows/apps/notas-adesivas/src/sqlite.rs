//! Leitura do banco do Notas Autoadesivas original pela `winsqlite3.dll`, que já vem no Windows.
//! Sempre só leitura e sempre sobre uma cópia.

use std::ffi::{CStr, CString, c_char, c_int, c_void};
use std::path::Path;
use windows::Win32::System::LibraryLoader::{GetProcAddress, LOAD_LIBRARY_SEARCH_SYSTEM32, LoadLibraryExW};
use windows::core::{PCSTR, w};

type Db = *mut c_void;
type Stmt = *mut c_void;

struct Dll {
    open: unsafe extern "system" fn(*const c_char, *mut Db, c_int, *const c_char) -> c_int,
    close: unsafe extern "system" fn(Db) -> c_int,
    prepare: unsafe extern "system" fn(Db, *const c_char, c_int, *mut Stmt, *mut *const c_char) -> c_int,
    step: unsafe extern "system" fn(Stmt) -> c_int,
    finalize: unsafe extern "system" fn(Stmt) -> c_int,
    text: unsafe extern "system" fn(Stmt, c_int) -> *const u8,
    bytes: unsafe extern "system" fn(Stmt, c_int) -> c_int,
    int64: unsafe extern "system" fn(Stmt, c_int) -> i64,
    tipo: unsafe extern "system" fn(Stmt, c_int) -> c_int,
    n: unsafe extern "system" fn(Stmt) -> c_int,
    erro: unsafe extern "system" fn(Db) -> *const c_char,
}

fn dll() -> Result<Dll, String> {
    unsafe {
        let h = LoadLibraryExW(w!("winsqlite3.dll"), None, LOAD_LIBRARY_SEARCH_SYSTEM32).map_err(|_| "Este Windows não tem a winsqlite3.dll.")?;
        macro_rules! f {
            ($n:literal) => {
                std::mem::transmute(GetProcAddress(h, PCSTR(concat!($n, "\0").as_ptr())).ok_or(concat!("A winsqlite3.dll não tem ", $n, "."))?)
            };
        }
        Ok(Dll {
            open: f!("sqlite3_open_v2"),
            close: f!("sqlite3_close"),
            prepare: f!("sqlite3_prepare_v2"),
            step: f!("sqlite3_step"),
            finalize: f!("sqlite3_finalize"),
            text: f!("sqlite3_column_text"),
            bytes: f!("sqlite3_column_bytes"),
            int64: f!("sqlite3_column_int64"),
            tipo: f!("sqlite3_column_type"),
            n: f!("sqlite3_column_count"),
            erro: f!("sqlite3_errmsg"),
        })
    }
}

#[derive(Clone, PartialEq, Debug)]
pub enum Valor {
    Nulo,
    Num(i64),
    Txt(String),
}

impl Valor {
    pub fn txt(&self) -> String {
        match self {
            Valor::Txt(s) => s.clone(),
            Valor::Num(n) => n.to_string(),
            Valor::Nulo => String::new(),
        }
    }
    pub fn num(&self) -> i64 {
        match self {
            Valor::Num(n) => *n,
            Valor::Txt(s) => s.trim().parse().unwrap_or(0),
            Valor::Nulo => 0,
        }
    }
}

pub struct Banco {
    d: Dll,
    db: Db,
}

impl Drop for Banco {
    fn drop(&mut self) {
        unsafe { (self.d.close)(self.db) };
    }
}

impl Banco {
    fn com(p: &Path, modo: c_int) -> Result<Banco, String> {
        let d = dll()?;
        let c = CString::new(p.to_string_lossy().as_bytes()).map_err(|_| "Caminho inválido.")?;
        let mut db = std::ptr::null_mut();
        let r = unsafe { (d.open)(c.as_ptr(), &mut db, modo, std::ptr::null()) };
        let b = Banco { d, db };
        if r != 0 { Err(b.erro()) } else { Ok(b) }
    }

    /// Só leitura.
    pub fn abre(p: &Path) -> Result<Banco, String> {
        Banco::com(p, 1)
    }

    #[cfg(test)]
    pub fn cria(p: &Path) -> Result<Banco, String> {
        Banco::com(p, 2 | 4)
    }

    fn erro(&self) -> String {
        if self.db.is_null() {
            return "O banco não abriu.".into();
        }
        unsafe { CStr::from_ptr((self.d.erro)(self.db)).to_string_lossy().into_owned() }
    }

    /// Todas as linhas de uma consulta fixa do app.
    pub fn consulta(&self, sql: &str) -> Result<Vec<Vec<Valor>>, String> {
        let c = CString::new(sql).map_err(|_| "Consulta inválida.")?;
        let mut st = std::ptr::null_mut();
        unsafe {
            if (self.d.prepare)(self.db, c.as_ptr(), -1, &mut st, std::ptr::null_mut()) != 0 {
                return Err(self.erro());
            }
            let mut v = Vec::new();
            let r = loop {
                match (self.d.step)(st) {
                    100 => v.push(
                        (0..(self.d.n)(st))
                            .map(|i| match (self.d.tipo)(st, i) {
                                1 => Valor::Num((self.d.int64)(st, i)),
                                5 => Valor::Nulo,
                                _ => {
                                    let p = (self.d.text)(st, i);
                                    let n = (self.d.bytes)(st, i).max(0) as usize;
                                    if p.is_null() { Valor::Nulo } else { Valor::Txt(String::from_utf8_lossy(std::slice::from_raw_parts(p, n)).into_owned()) }
                                }
                            })
                            .collect(),
                    ),
                    101 => break Ok(v),
                    _ => break Err(self.erro()),
                }
            };
            (self.d.finalize)(st);
            r
        }
    }

    pub fn colunas(&self, tabela: &str) -> Vec<String> {
        self.consulta(&format!("PRAGMA table_info(\"{}\")", tabela.replace('"', ""))).unwrap_or_default().iter().filter_map(|l| l.get(1)).map(Valor::txt).collect()
    }
}
