//! Documentos JSON com nome, histórico de desfazer/refazer e trava entre processos (janela e MCP).
use anyhow::{anyhow, bail, Context, Result};
use serde_json::{json, Value};
use so_core::{safe_name, save, Ctx};
use std::{path::{Path, PathBuf}, time::{Duration, SystemTime}};

const MAX_HIST: usize = 60;
pub struct Loja { dir: PathBuf }
struct Trava(PathBuf);
impl Drop for Trava { fn drop(&mut self) { let _ = std::fs::remove_file(&self.0); } }
fn trava(dir: &Path) -> Result<Trava> {
    std::fs::create_dir_all(dir)?;
    let p = dir.join(".trava");
    for _ in 0..300 {
        match std::fs::OpenOptions::new().write(true).create_new(true).open(&p) {
            Ok(_) => return Ok(Trava(p)),
            Err(_) => {
                // trava esquecida por um processo que caiu
                let velha = std::fs::metadata(&p).and_then(|m| m.modified()).ok().and_then(|t| SystemTime::now().duration_since(t).ok()).is_some_and(|d| d > Duration::from_secs(20));
                if velha { let _ = std::fs::remove_file(&p); } else { std::thread::sleep(Duration::from_millis(10)) }
            }
        }
    }
    bail!("o arquivo está em uso por outra janela")
}
fn nums(d: &Path) -> Vec<u64> {
    let mut v: Vec<u64> = std::fs::read_dir(d).into_iter().flatten().flatten().filter_map(|e| e.file_name().to_string_lossy().strip_suffix(".json")?.parse().ok()).collect();
    v.sort_unstable();
    v
}
impl Loja {
    pub fn new(c: &Ctx) -> Loja { Loja { dir: c.dir.join("docs") } }
    pub fn em(dir: PathBuf) -> Loja { Loja { dir } }
    fn arq(&self, n: &str) -> Result<PathBuf> { Ok(self.dir.join(format!("{}.json", safe_name(n)?))) }
    fn hist(&self, n: &str, k: &str) -> PathBuf { self.dir.join(".hist").join(n).join(k) }
    pub fn existe(&self, n: &str) -> bool { self.arq(n).is_ok_and(|p| p.exists()) }
    pub fn listar(&self) -> Vec<Value> {
        let mut v: Vec<(SystemTime, String)> = std::fs::read_dir(&self.dir).into_iter().flatten().flatten().filter_map(|e| {
            let n = e.file_name().to_string_lossy().strip_suffix(".json")?.to_owned();
            Some((e.metadata().ok()?.modified().ok()?, n))
        }).collect();
        v.sort_by(|a, b| b.cmp(a));
        v.into_iter().map(|(t, n)| json!({"nome": n, "modificado": chrono::DateTime::<chrono::Local>::from(t).format("%Y-%m-%dT%H:%M:%S").to_string()})).collect()
    }
    pub fn ler(&self, n: &str) -> Result<Value> {
        let b = std::fs::read(self.arq(n)?).map_err(|_| anyhow!("não existe '{n}'"))?;
        serde_json::from_slice(&b).with_context(|| format!("'{n}' está corrompido"))
    }
    pub fn criar(&self, n: &str, v: &Value) -> Result<()> {
        let _t = trava(&self.dir)?;
        if self.existe(n) { bail!("já existe '{n}'") }
        save(&self.arq(n)?, v.to_string().as_bytes())
    }
    /// Lê, altera e grava sob trava; a versão anterior entra no desfazer. Se `f` falhar, nada muda.
    pub fn editar<R>(&self, n: &str, f: impl FnOnce(&mut Value) -> Result<R>) -> Result<R> {
        let _t = trava(&self.dir)?;
        let velho = self.ler(n)?;
        let mut novo = velho.clone();
        let r = f(&mut novo)?;
        if novo != velho {
            self.empilha(n, "u", &velho)?;
            let _ = std::fs::remove_dir_all(self.hist(n, "r"));
            save(&self.arq(n)?, novo.to_string().as_bytes())?;
        }
        Ok(r)
    }
    fn empilha(&self, n: &str, k: &str, v: &Value) -> Result<()> {
        let d = self.hist(n, k);
        let ns = nums(&d);
        save(&d.join(format!("{}.json", ns.last().copied().unwrap_or(0) + 1)), v.to_string().as_bytes())?;
        if ns.len() >= MAX_HIST { for x in &ns[..ns.len() + 1 - MAX_HIST] { let _ = std::fs::remove_file(d.join(format!("{x}.json"))); } }
        Ok(())
    }
    fn volta(&self, n: &str, de: &str, para: &str) -> Result<bool> {
        let _t = trava(&self.dir)?;
        let d = self.hist(n, de);
        let Some(k) = nums(&d).pop() else { return Ok(false) };
        let p = d.join(format!("{k}.json"));
        let v: Value = serde_json::from_slice(&std::fs::read(&p)?)?;
        self.empilha(n, para, &self.ler(n)?)?;
        save(&self.arq(n)?, v.to_string().as_bytes())?;
        std::fs::remove_file(p)?;
        Ok(true)
    }
    pub fn desfazer(&self, n: &str) -> Result<bool> { self.volta(n, "u", "r") }
    pub fn refazer(&self, n: &str) -> Result<bool> { self.volta(n, "r", "u") }
    pub fn historico(&self, n: &str) -> Value { json!({"desfazer": nums(&self.hist(n, "u")).len(), "refazer": nums(&self.hist(n, "r")).len()}) }
    pub fn renomear(&self, n: &str, novo: &str) -> Result<()> {
        let _t = trava(&self.dir)?;
        let (a, b) = (self.arq(n)?, self.arq(novo)?);
        if !a.exists() { bail!("não existe '{n}'") }
        if b.exists() && !n.eq_ignore_ascii_case(novo) { bail!("já existe '{novo}'") }
        std::fs::rename(a, b)?;
        let h = self.dir.join(".hist");
        let _ = std::fs::remove_dir_all(h.join(novo));
        let _ = std::fs::rename(h.join(n), h.join(novo));
        Ok(())
    }
    pub fn duplicar(&self, n: &str, novo: &str) -> Result<()> { let v = self.ler(n)?; self.criar(novo, &v) }
    /// Vai para `.lixeira`, não some de vez.
    pub fn excluir(&self, n: &str) -> Result<()> {
        let _t = trava(&self.dir)?;
        let a = self.arq(n)?;
        if !a.exists() { bail!("não existe '{n}'") }
        let l = self.dir.join(".lixeira");
        std::fs::create_dir_all(&l)?;
        std::fs::rename(a, l.join(format!("{} {n}.json", chrono::Local::now().format("%Y%m%d-%H%M%S%3f"))))?;
        let _ = std::fs::remove_dir_all(self.dir.join(".hist").join(n));
        Ok(())
    }
    /// Apaga sem passar pela lixeira: só para cópias de trabalho.
    pub fn descartar(&self, n: &str) -> Result<()> { let _t = trava(&self.dir)?; std::fs::remove_file(self.arq(n)?)?; let _ = std::fs::remove_dir_all(self.dir.join(".hist").join(n)); Ok(()) }
    /// O que está na lixeira, do mais novo para o mais velho.
    pub fn excluidos(&self) -> Vec<Value> {
        let mut v: Vec<(String, String)> = std::fs::read_dir(self.dir.join(".lixeira")).into_iter().flatten().flatten().filter_map(|e| { let a = e.file_name().to_string_lossy().into_owned(); let n = a.strip_suffix(".json")?.split_once(' ')?.1.to_owned(); Some((a, n)) }).collect();
        v.sort_by(|a, b| b.cmp(a));
        v.into_iter().filter_map(|(a, n)| { let q = chrono::NaiveDateTime::parse_from_str(a.get(..15)?, "%Y%m%d-%H%M%S").ok()?; Some(json!({"id": a.strip_suffix(".json")?, "nome": n, "quando": q.format("%Y-%m-%dT%H:%M:%S").to_string()})) }).collect()
    }
    /// Tira da lixeira. Se o nome já foi usado, volta com o primeiro livre. Devolve o nome que ficou.
    pub fn restaurar(&self, id: &str) -> Result<String> {
        let _t = trava(&self.dir)?;
        let n = id.split_once(' ').map(|x| x.1).ok_or_else(|| anyhow!("item da lixeira inválido"))?;
        let p = self.dir.join(".lixeira").join(format!("{}.json", safe_name(id)?));
        if !p.exists() { bail!("'{n}' não está mais na lixeira") }
        let l = self.livre(n);
        std::fs::rename(p, self.arq(&l)?)?;
        Ok(l)
    }
    /// Primeiro nome livre: "X", "X 2", "X 3"...
    pub fn livre(&self, n: &str) -> String {
        if !self.existe(n) { return n.to_owned() }
        (2..).map(|i| format!("{n} {i}")).find(|x| !self.existe(x)).unwrap_or_default()
    }
}
