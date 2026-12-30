//! Ponte com os drivers de banco que o Windows já tem (ODBC). Nunca mostra janela de conexão.
use std::{ffi::c_void, ptr};

type H = *mut c_void;
#[link(name = "odbc32", kind = "raw-dylib")]
unsafe extern "system" {
    fn SQLAllocHandle(t: i16, pai: H, o: *mut H) -> i16; fn SQLFreeHandle(t: i16, h: H) -> i16; fn SQLSetEnvAttr(h: H, a: i32, v: *mut c_void, n: i32) -> i16; fn SQLSetConnectAttrW(h: H, a: i32, v: *mut c_void, n: i32) -> i16; fn SQLSetStmtAttrW(h: H, a: i32, v: *mut c_void, n: i32) -> i16;
    fn SQLDriverConnectW(h: H, w: H, s: *const u16, n: i16, o: *mut u16, om: i16, on: *mut i16, m: u16) -> i16; fn SQLDisconnect(h: H) -> i16; fn SQLGetDiagRecW(t: i16, h: H, i: i16, st: *mut u16, nat: *mut i32, m: *mut u16, mm: i16, mn: *mut i16) -> i16;
    fn SQLExecDirectW(h: H, s: *const u16, n: i32) -> i16; fn SQLNumResultCols(h: H, n: *mut i16) -> i16; fn SQLDescribeColW(h: H, i: u16, s: *mut u16, sm: i16, sn: *mut i16, t: *mut i16, tam: *mut usize, dec: *mut i16, nul: *mut i16) -> i16; fn SQLFetch(h: H) -> i16; fn SQLGetData(h: H, i: u16, t: i16, v: *mut c_void, m: isize, n: *mut isize) -> i16;
    fn SQLTablesW(h: H, a: *const u16, an: i16, b: *const u16, bn: i16, c: *const u16, cn: i16, d: *const u16, dn: i16) -> i16; fn SQLColumnsW(h: H, a: *const u16, an: i16, b: *const u16, bn: i16, c: *const u16, cn: i16, d: *const u16, dn: i16) -> i16; fn SQLDriversW(h: H, d: u16, s: *mut u16, sm: i16, sn: *mut i16, a: *mut u16, am: i16, an: *mut i16) -> i16;
    fn SQLBindParameter(h: H, i: u16, io: i16, c: i16, t: i16, tam: usize, dec: i16, v: *mut c_void, m: isize, n: *mut isize) -> i16; fn SQLGetInfoW(h: H, i: u16, v: *mut c_void, m: i16, n: *mut i16) -> i16;
}
const ENV: i16 = 1; const DBC: i16 = 2; const STMT: i16 = 3;
fn ok(r: i16) -> bool { r == 0 || r == 1 }
fn w(s: &str) -> Vec<u16> { s.encode_utf16().chain([0]).collect() }
fn de(b: &[u16], n: i16) -> String { String::from_utf16_lossy(&b[..(n.max(0) as usize).min(b.len())]) }

/// Célula lida ou parâmetro enviado.
#[derive(Clone, Debug, PartialEq)]
pub enum Cel { Nulo, Log(bool), Num(f64), Txt(String), Data([i32; 3]), Hora([u32; 4]), DataHora([i32; 3], [u32; 4]), Bin(Vec<u8>) }
/// Tipo da coluna: l lógico, i inteiro, n número, m moeda, s texto, d data, h hora, t data e hora, b binário.
#[derive(Clone, Debug, PartialEq)]
pub struct Col { pub nome: String, pub tipo: char, pub nulo: bool }
pub struct Con { env: H, dbc: H }
struct St(H);
impl Drop for St { fn drop(&mut self) { unsafe { SQLFreeHandle(STMT, self.0); } } }
impl Drop for Con { fn drop(&mut self) { unsafe { if !self.dbc.is_null() { SQLDisconnect(self.dbc); SQLFreeHandle(DBC, self.dbc); } if !self.env.is_null() { SQLFreeHandle(ENV, self.env); } } } }
fn diz(t: i16, h: H) -> String { let mut o = vec![]; for i in 1..4 { let (mut st, mut m, mut n, mut k) = ([0u16; 6], [0u16; 1024], 0i32, 0i16); if !ok(unsafe { SQLGetDiagRecW(t, h, i, st.as_mut_ptr(), &mut n, m.as_mut_ptr(), 1024, &mut k) }) { break } if &de(&st, 5) != "IM006" || o.is_empty() { o.push(de(&m, k.min(1023))) } } if o.is_empty() { "erro sem descrição do driver".into() } else { o.join(" / ") } }
fn ambiente() -> Result<Con, String> { let mut c = Con { env: ptr::null_mut(), dbc: ptr::null_mut() }; unsafe { if !ok(SQLAllocHandle(ENV, ptr::null_mut(), &mut c.env)) || !ok(SQLSetEnvAttr(c.env, 200, 3 as *mut c_void, 0)) { return Err("o ODBC do Windows não respondeu".into()) } } Ok(c) }
/// Drivers de 64 bits instalados.
pub fn drivers() -> Vec<String> { let Ok(c) = ambiente() else { return vec![] }; let mut o = vec![]; let mut d = 2u16; loop { let (mut s, mut a, mut n, mut k) = ([0u16; 256], [0u16; 1024], 0i16, 0i16); if !ok(unsafe { SQLDriversW(c.env, d, s.as_mut_ptr(), 256, &mut n, a.as_mut_ptr(), 1024, &mut k) }) { break } o.push(de(&s, n)); d = 1 } o }
impl Con {
    /// Abre só com o texto de conexão, sem perguntar nada na tela.
    pub fn abre(texto: &str) -> Result<Con, String> {
        let mut c = ambiente()?; unsafe { if !ok(SQLAllocHandle(DBC, c.env, &mut c.dbc)) { return Err(diz(ENV, c.env)) } SQLSetConnectAttrW(c.dbc, 103, 15 as *mut c_void, 0); let s = w(texto); let (mut o, mut n) = ([0u16; 2048], 0i16); let r = SQLDriverConnectW(c.dbc, ptr::null_mut(), s.as_ptr(), -3, o.as_mut_ptr(), 2048, &mut n, 0); if !ok(r) { let e = diz(DBC, c.dbc); SQLFreeHandle(DBC, c.dbc); c.dbc = ptr::null_mut(); return Err(e) } } Ok(c)
    }
    fn st(&self) -> Result<St, String> { let mut h = ptr::null_mut(); if ok(unsafe { SQLAllocHandle(STMT, self.dbc, &mut h) }) { Ok(St(h)) } else { Err(diz(DBC, self.dbc)) } }
    fn info(&self, i: u16) -> String { let (mut b, mut n) = ([0u16; 128], 0i16); if ok(unsafe { SQLGetInfoW(self.dbc, i, b.as_mut_ptr().cast(), 256, &mut n) }) { de(&b, n / 2) } else { String::new() } }
    /// Nome entre os sinais que este banco usa.
    pub fn aspas(&self, s: &str) -> String { let q = self.info(29); let q = q.trim(); match q { "" => s.to_owned(), "[" => format!("[{}]", s.replace(']', "]]")), "`" => format!("`{}`", s.replace('`', "``")), q => format!("{q}{}{q}", s.replace(q, &format!("{q}{q}"))) } }
    /// Desliga antes da hora, para soltar o arquivo.
    pub fn fecha(&mut self) -> Result<(), String> { unsafe { if !self.dbc.is_null() { SQLDisconnect(self.dbc); SQLFreeHandle(DBC, self.dbc); self.dbc = ptr::null_mut(); } } Ok(()) }
    pub fn numero(&self, i: u16) -> u32 { let (mut v, mut n) = (0u32, 0i16); unsafe { SQLGetInfoW(self.dbc, i, (&raw mut v).cast(), 4, &mut n); } v }
    /// Nome do produto, para escolher a forma do SQL.
    pub fn produto(&self) -> String { self.info(17) }
    fn le(&self, s: &St, max: usize, passo: &mut dyn FnMut() -> bool) -> Result<(Vec<Col>, Vec<Vec<Cel>>), String> {
        let mut n = 0i16; unsafe { SQLNumResultCols(s.0, &mut n); } let mut cols = vec![]; for i in 1..=n { let (mut b, mut k, mut t, mut tam, mut dec, mut nul) = ([0u16; 512], 0i16, 0i16, 0usize, 0i16, 0i16); if !ok(unsafe { SQLDescribeColW(s.0, i as u16, b.as_mut_ptr(), 512, &mut k, &mut t, &mut tam, &mut dec, &mut nul) }) { return Err(diz(STMT, s.0)) } let tipo = match t { -7 => 'l', -6 | 5 | 4 | -5 => 'i', 2 | 3 => if dec == 0 && tam <= 15 { 'i' } else if dec == 4 && tam == 19 { 'm' } else { 'n' }, 6..=8 => 'n', 91 => 'd', 92 | -154 => 'h', 93 => 't', -2..=-1 if t == -2 => 'b', -3 | -4 => 'b', _ => 's' }; cols.push(Col { nome: de(&b, k), tipo, nulo: nul != 0 }) }
        let mut o = vec![]; if n == 0 { return Ok((cols, o)) }
        loop { let r = unsafe { SQLFetch(s.0) }; if r == 100 { break } if !ok(r) { return Err(diz(STMT, s.0)) } if o.len() >= max { return Err(format!("o resultado passa de {max} linhas")) } if !passo() { return Err("a leitura demorou demais".into()) } let mut l = Vec::with_capacity(cols.len()); for (i, c) in cols.iter().enumerate() { l.push(self.cel(s, i as u16 + 1, c.tipo)?) } o.push(l) } Ok((cols, o))
    }
    fn cel(&self, s: &St, i: u16, t: char) -> Result<Cel, String> {
        let mut n = 0isize; let pega = |ct: i16, p: *mut c_void, m: isize, n: &mut isize| unsafe { SQLGetData(s.0, i, ct, p, m, n) }; let falha = || Err(diz(STMT, s.0));
        Ok(match t {
            'l' => { let mut v = 0u8; if !ok(pega(-7, (&raw mut v).cast(), 1, &mut n)) { return falha() } if n < 0 { Cel::Nulo } else { Cel::Log(v != 0) } }
            'i' | 'n' | 'm' => { let mut v = 0f64; if !ok(pega(8, (&raw mut v).cast(), 8, &mut n)) { return falha() } if n < 0 { Cel::Nulo } else { Cel::Num(v) } }
            'd' | 't' | 'h' => { let mut b = [0u16; 8]; if !ok(pega(93, b.as_mut_ptr().cast(), 16, &mut n)) { return falha() } if n < 0 { Cel::Nulo } else { let d = [b[0] as i16 as i32, b[1] as i32, b[2] as i32]; let h = [b[3] as u32, b[4] as u32, b[5] as u32, b[6] as u32 | (b[7] as u32) << 16]; match t { 'd' => Cel::Data(d), 'h' => Cel::Hora(h), _ => Cel::DataHora(d, h) } } }
            'b' => { let mut o = vec![]; let mut b = [0u8; 8192]; loop { let r = pega(-2, b.as_mut_ptr().cast(), 8192, &mut n); if r == 100 { break } if !ok(r) { return falha() } if n == -1 { return Ok(Cel::Nulo) } let k = if n < 0 || n > 8192 { 8192 } else { n as usize }; o.extend(&b[..k]); if r == 0 { break } if o.len() > 300 << 20 { return Err("a célula passa de 300 MB".into()) } } Cel::Bin(o) }
            _ => { let mut o: Vec<u16> = vec![]; let mut b = [0u16; 4096]; loop { let r = pega(-8, b.as_mut_ptr().cast(), 8192, &mut n); if r == 100 { break } if !ok(r) { return falha() } if n == -1 { return Ok(Cel::Nulo) } let k = if r == 1 && (n < 0 || n >= 8192) { 4095 } else { (n.max(0) as usize / 2).min(4095) }; o.extend(&b[..k]); if r == 0 { break } if o.len() > 50 << 20 { return Err("o texto passa de 50 milhões de letras".into()) } } Cel::Txt(String::from_utf16_lossy(&o)) }
        })
    }
    /// Roda um SQL com parâmetros `?` e lê o resultado.
    pub fn consulta(&self, sql: &str, ps: &[Cel], max: usize, segundos: usize, passo: &mut dyn FnMut() -> bool) -> Result<(Vec<Col>, Vec<Vec<Cel>>), String> {
        let s = self.st()?; unsafe { SQLSetStmtAttrW(s.0, 0, segundos as *mut c_void, 0); }
        // os valores precisam viver até a execução terminar
        let mut vals: Vec<(Vec<u8>, isize, i16, i16)> = ps.iter().map(|p| { let tx = |s: String| { let v = w(&s); let k = if v.len() > 255 { -10i16 } else { -9 }; (v.iter().flat_map(|x| x.to_ne_bytes()).collect::<Vec<u8>>(), -3isize, -8i16, k) }; match p { Cel::Nulo => (vec![0; 2], -1, -8, -9), Cel::Log(b) => (vec![*b as u8], 1, -7, -7), Cel::Num(x) => (x.to_ne_bytes().to_vec(), 8, 8, 8), Cel::Txt(s) => tx(s.clone()), Cel::Bin(b) => { let n = b.len() as isize; (if b.is_empty() { vec![0] } else { b.clone() }, n, -2, -3) } Cel::Data(d) => quando(*d, [0; 4]), Cel::DataHora(d, h) => quando(*d, *h), Cel::Hora(h) => tx(format!("{:02}:{:02}:{:02}", h[0], h[1], h[2])) } }).collect();
        for (i, v) in vals.iter_mut().enumerate() { let tam = if v.2 == -8 { (v.0.len() / 2).max(1) } else if v.2 == 93 { 23 } else { v.0.len() }; let (p, n) = (v.0.as_mut_ptr(), &raw mut v.1); if !ok(unsafe { SQLBindParameter(s.0, i as u16 + 1, 1, v.2, v.3, tam, if v.2 == 93 { 3 } else { 0 }, p.cast(), v.0.len() as isize, n) }) { return Err(diz(STMT, s.0)) } }
        let q = w(sql); let r = unsafe { SQLExecDirectW(s.0, q.as_ptr(), -3) }; if !ok(r) && r != 100 { return Err(diz(STMT, s.0)) } self.le(&s, max, passo)
    }
    /// Tabelas e visões: catálogo, esquema, nome, tipo e descrição.
    pub fn tabelas(&self) -> Result<Vec<[String; 5]>, String> { let s = self.st()?; let t = w("TABLE,VIEW,SYNONYM"); if !ok(unsafe { SQLTablesW(s.0, ptr::null(), 0, ptr::null(), 0, ptr::null(), 0, t.as_ptr(), -3) }) { return Err(diz(STMT, s.0)) } let (_, l) = self.le(&s, 100_000, &mut || true)?; let g = |c: Option<&Cel>| match c { Some(Cel::Txt(s)) => s.trim().to_owned(), _ => String::new() }; Ok(l.iter().map(|r| [0, 1, 2, 3, 4].map(|i| g(r.get(i)))).collect()) }
    /// Nomes dos bancos do servidor.
    pub fn bancos(&self) -> Result<Vec<String>, String> { let s = self.st()?; let (t, v) = (w("%"), w("")); if !ok(unsafe { SQLTablesW(s.0, t.as_ptr(), -3, v.as_ptr(), -3, v.as_ptr(), -3, ptr::null(), 0) }) { return Err(diz(STMT, s.0)) } Ok(self.le(&s, 100_000, &mut || true)?.1.iter().filter_map(|r| match r.first() { Some(Cel::Txt(s)) => Some(s.clone()), _ => None }).collect()) }
    /// Colunas de uma tabela, sem ler as linhas.
    pub fn colunas(&self, cat: &str, esq: &str, nome: &str) -> Result<Vec<String>, String> { let s = self.st()?; let (a, b, c) = (w(cat), w(esq), w(nome)); let p = |v: &Vec<u16>| if v.len() > 1 { v.as_ptr() } else { ptr::null() }; if !ok(unsafe { SQLColumnsW(s.0, p(&a), -3, p(&b), -3, c.as_ptr(), -3, ptr::null(), 0) }) { return Err(diz(STMT, s.0)) } Ok(self.le(&s, 100_000, &mut || true)?.1.iter().filter_map(|r| match r.get(3) { Some(Cel::Txt(s)) => Some(s.clone()), _ => None }).collect()) }
}
fn quando(d: [i32; 3], h: [u32; 4]) -> (Vec<u8>, isize, i16, i16) { let mut v = vec![]; for x in [d[0] as i16 as u16, d[1] as u16, d[2] as u16, h[0] as u16, h[1] as u16, h[2] as u16] { v.extend(x.to_ne_bytes()) } v.extend((h[3] / 1_000_000 * 1_000_000).to_ne_bytes()); (v, 16, 93, 93) }

/// Protege um segredo com a conta do Windows desta pessoa (só ela abre, nesta máquina).
pub fn cofre(b: &[u8], fecha: bool) -> Result<Vec<u8>, String> {
    #[repr(C)] struct Blob { n: u32, p: *mut u8 }
    #[link(name = "crypt32", kind = "raw-dylib")] unsafe extern "system" { fn CryptProtectData(i: *const Blob, d: *const u16, e: *const Blob, r: *mut c_void, p: *mut c_void, f: u32, o: *mut Blob) -> i32; fn CryptUnprotectData(i: *const Blob, d: *mut *mut u16, e: *const Blob, r: *mut c_void, p: *mut c_void, f: u32, o: *mut Blob) -> i32; }
    #[link(name = "kernel32", kind = "raw-dylib")] unsafe extern "system" { fn LocalFree(p: *mut c_void) -> *mut c_void; }
    let mut v = b.to_vec(); let i = Blob { n: v.len() as u32, p: v.as_mut_ptr() }; let mut o = Blob { n: 0, p: ptr::null_mut() }; unsafe { let r = if fecha { CryptProtectData(&i, ptr::null(), ptr::null(), ptr::null_mut(), ptr::null_mut(), 1, &mut o) } else { CryptUnprotectData(&i, ptr::null_mut(), ptr::null(), ptr::null_mut(), ptr::null_mut(), 1, &mut o) }; if r == 0 { return Err("o Windows não abriu o cofre desta conta".into()) } let x = std::slice::from_raw_parts(o.p, o.n as usize).to_vec(); LocalFree(o.p.cast()); Ok(x) }
}

/// Cria um banco Access vazio na pasta de teste.
#[cfg(test)]
pub fn cria_accdb(p: &std::path::Path) { #[link(name = "odbccp32", kind = "raw-dylib")] unsafe extern "system" { fn SQLConfigDataSourceW(h: H, r: u16, d: *const u16, a: *const u16) -> i32; } let d = w("Microsoft Access Driver (*.mdb, *.accdb)"); let a = w(&format!("CREATE_DBV12=\"{}\" General\0", p.display())); assert!(unsafe { SQLConfigDataSourceW(ptr::null_mut(), 1, d.as_ptr(), a.as_ptr()) } != 0, "não criou {}", p.display()); assert!(p.exists(), "o banco não apareceu em {}: {:?}", p.display(), std::fs::read_dir(p.parent().unwrap()).unwrap().flatten().map(|x| x.file_name()).collect::<Vec<_>>()); }
#[test]
fn le_e_grava() {
    assert_eq!(cofre(&cofre("sênha".as_bytes(), true).unwrap(), false).unwrap(), "sênha".as_bytes());
    let d = std::env::temp_dir().join(format!("so-odbc-{}", std::process::id())); std::fs::create_dir_all(&d).unwrap(); let p = d.join("a.accdb"); if !drivers().iter().any(|x| x.contains("accdb")) { eprintln!("sem driver do Access: teste não rodou"); return } cria_accdb(&p);
    { let c = Con::abre(&format!("Driver={{Microsoft Access Driver (*.mdb, *.accdb)}};Dbq={}", p.display())).unwrap(); let mut r = |q: &str, p: &[Cel]| c.consulta(q, p, 1000, 10, &mut || true).unwrap(); r("CREATE TABLE [Itens de Venda] (Id INTEGER, Nome VARCHAR(50), Valor DOUBLE, Dia DATETIME, Ativo BIT, Nota LONGTEXT)", &[]);
      r("INSERT INTO [Itens de Venda] VALUES (?, ?, ?, ?, ?, ?)", &[Cel::Num(1.0), Cel::Txt("Pão ção €".into()), Cel::Num(2.5), Cel::DataHora([2024, 2, 29], [13, 45, 30, 0]), Cel::Log(true), Cel::Txt("é".repeat(9000))]); r("INSERT INTO [Itens de Venda] (Id) VALUES (2)", &[]);
      let (k, l) = r("SELECT * FROM [Itens de Venda] ORDER BY Id", &[]); assert_eq!(k.iter().map(|x| x.tipo).collect::<String>(), "isntls"); assert_eq!(l[0][..5], [Cel::Num(1.0), Cel::Txt("Pão ção €".into()), Cel::Num(2.5), Cel::DataHora([2024, 2, 29], [13, 45, 30, 0]), Cel::Log(true)]); assert_eq!(l[0][5], Cel::Txt("é".repeat(9000))); assert_eq!(l[1][1], Cel::Nulo);
      assert_eq!(r("SELECT Id FROM [Itens de Venda] WHERE Nome = ?", &[Cel::Txt("Pão ção €".into())]).1, [[Cel::Num(1.0)]]); assert!(c.tabelas().unwrap().iter().any(|t| t[2] == "Itens de Venda")); assert_eq!(c.colunas("", "", "Itens de Venda").unwrap().len(), 6); assert!(c.consulta("SELECT nada FROM x", &[], 9, 9, &mut || true).is_err()); assert!(c.aspas("a").contains('a') && c.aspas("a").len() == 3, "{}", c.aspas("a")); }
    assert!(Con::abre("Driver={Nao Existe};").is_err()); std::fs::remove_dir_all(&d).unwrap();
}
