//! Visual feito por script Python ou R do computador da pessoa. Só roda depois que ela lê e libera aquele script, na tela.
use super::{consulta::{lista, Pedido}, dax::Ev, grade, grafico::{corta, Out, Tema}, imagens, passos};
use crate::txt;
use anyhow::{anyhow, bail, Result};
use base64::Engine;
use serde_json::{json, Value};
use std::{collections::HashMap, path::{Path, PathBuf}, process::{Command, Stdio}, sync::{Mutex, OnceLock}, time::{Duration, Instant}};

fn oculto(c: &mut Command) -> &mut Command { #[cfg(windows)] { use std::os::windows::process::CommandExt; c.creation_flags(0x0800_0000); } c }
/// A liberação vale para o texto exato: qualquer mudança no script pede de novo.
pub fn chave(ling: &str, script: &str) -> String { format!("script:{ling}:{script}") }
/// Programa instalado que sabe rodar a linguagem.
pub fn programa(ling: &str) -> Option<PathBuf> {
    static C: OnceLock<Mutex<HashMap<String, Option<PathBuf>>>> = OnceLock::new(); if let Some(x) = C.get_or_init(Default::default).lock().unwrap_or_else(|e| e.into_inner()).get(ling) { return x.clone() }
    let nomes: &[&str] = if ling == "r" { &["Rscript"] } else { &["python", "python3", "py"] }; let mut l: Vec<PathBuf> = std::env::var_os("PATH").map(|p| std::env::split_paths(&p).collect()).unwrap_or_default(); if ling == "r" { for b in ["ProgramFiles", "LOCALAPPDATA"] { if let Some(d) = std::env::var_os(b) { for r in ["R", "Programs/R"] { for e in std::fs::read_dir(Path::new(&d).join(r)).into_iter().flatten().flatten() { l.push(e.path().join("bin")) } } } } }
    let ok = |p: &Path| oculto(Command::new(p).arg("--version")).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).status().is_ok_and(|s| s.success());
    let r = nomes.iter().flat_map(|n| l.iter().map(move |d| d.join(format!("{n}{}", std::env::consts::EXE_SUFFIX)))).find(|p| p.is_file() && ok(p)); C.get_or_init(Default::default).lock().unwrap_or_else(|e| e.into_inner()).insert(ling.into(), r.clone()); r
}
const PY: &str = r#"import os, sys
W, H = float(sys.argv[1]), float(sys.argv[2])
try:
    import pandas; dataset = pandas.read_csv('dataset.csv')
except ImportError:
    import csv; dataset = list(csv.DictReader(open('dataset.csv', encoding='utf-8-sig')))
try:
    import matplotlib; matplotlib.use('Agg'); matplotlib.rcParams['figure.figsize'] = (W / 72, H / 72)
except ImportError:
    pass
exec(compile(open('script.py', encoding='utf-8').read(), 'script.py', 'exec'))
_p = sys.modules.get('matplotlib.pyplot')
if _p and _p.get_fignums() and not os.path.exists('saida.png'):
    _p.savefig('saida.png', dpi=144)
"#;
const RR: &str = "a <- commandArgs(TRUE)\ndataset <- read.csv('dataset.csv', check.names = FALSE, fileEncoding = 'UTF-8-BOM')\npng('saida.png', width = as.numeric(a[1]) * 2, height = as.numeric(a[2]) * 2, res = 144)\nsource('script.R', encoding = 'UTF-8')\ninvisible(dev.off())\n";
/// Roda numa pasta temporária própria, com limite de tempo, e devolve o PNG.
fn roda(ling: &str, script: &str, dados: &[u8], w: f64, h: f64) -> Result<Vec<u8>, String> {
    let prog = programa(ling).ok_or_else(|| format!("{} não está instalado neste computador", if ling == "r" { "O R" } else { "O Python" }))?; let e = |e: std::io::Error| e.to_string(); let d = std::env::temp_dir().join(format!("so-script-{}", super::novo_id("s"))); std::fs::create_dir_all(&d).map_err(e)?;
    struct Limpa(PathBuf); impl Drop for Limpa { fn drop(&mut self) { let _ = std::fs::remove_dir_all(&self.0); } } let _l = Limpa(d.clone()); let (a, b, t) = if ling == "r" { ("script.R", "roda.R", RR) } else { ("script.py", "roda.py", PY) }; std::fs::write(d.join("dataset.csv"), dados).map_err(e)?; std::fs::write(d.join(a), script).map_err(e)?; std::fs::write(d.join(b), t).map_err(e)?;
    let erro = std::fs::File::create(d.join("erro.txt")).map_err(e)?; let mut p = oculto(Command::new(prog).arg(b).arg(format!("{w:.0}")).arg(format!("{h:.0}")).current_dir(&d).env("PYTHONIOENCODING", "utf-8").env("PYTHONUTF8", "1").env("MPLBACKEND", "Agg")).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::from(erro)).spawn().map_err(e)?; let t0 = Instant::now();
    let s = loop { if let Some(s) = p.try_wait().map_err(e)? { break s } if t0.elapsed() > Duration::from_secs(60) { let _ = p.kill(); let _ = p.wait(); return Err("o script passou de 1 minuto e foi encerrado".into()) } std::thread::sleep(Duration::from_millis(30)) };
    if !s.success() { let t = String::from_utf8_lossy(&std::fs::read(d.join("erro.txt")).unwrap_or_default()).into_owned(); return Err(format!("erro no script: {}", t.trim().lines().rev().find(|l| !l.trim().is_empty()).unwrap_or("sem detalhe"))) }
    std::fs::read(d.join("saida.png")).ok().filter(|b| b.starts_with(b"\x89PNG")).ok_or_else(|| "o script terminou sem criar um gráfico".into())
}
pub fn visual(ev: &Ev, p: &Pedido, w: f64, h: f64, t: &Tema) -> Result<(String, Value)> {
    let v = p.visual; let ling = if txt(v, "linguagem") == "r" { "r" } else { "python" }; let sc = txt(v, "script"); let msg = |m: &str| { let mut o = Out { s: String::new() }; o.t(w / 2.0, h / 2.0, &corta(m, 12.0, w - 12.0), 12.0, &t.sub, "middle", ""); o.s }; if lista(&v["campos"], "valores").is_empty() { bail!("adicione um campo em Valores") } if sc.trim().is_empty() { return Ok((msg("Escreva o script"), json!({"vazio": true}))) }
    let k = chave(ling, sc); if !passos::acessos(&imagens::dir()).contains(&k) { return Ok((msg("O script espera a sua liberação"), json!({"caminho": k, "linguagem": ling, "script": sc}))) }
    let q = grade::tabela(ev, p, 150_000)?; let cs = lista(&q, "colunas"); let mut o = csv::WriterBuilder::new().from_writer(b"\xEF\xBB\xBF".to_vec()); o.write_record(cs.iter().map(|c| txt(c, "nome")))?; for l in lista(&q, "linhas") { o.write_record(l.as_array().into_iter().flatten().map(|x| match &x[0] { Value::String(s) => s.clone(), Value::Null => String::new(), x => x.to_string() }))? } let csv = o.into_inner().map_err(|e| anyhow!("{e}"))?;
    static C: OnceLock<Mutex<HashMap<String, Result<Vec<u8>, String>>>> = OnceLock::new(); let id = format!("{k}\0{w:.0}x{h:.0}\0{}", String::from_utf8_lossy(&csv)); let c = C.get_or_init(Default::default); let ja = c.lock().unwrap_or_else(|e| e.into_inner()).get(&id).cloned(); let r = ja.unwrap_or_else(|| { let r = roda(ling, sc, &csv, w, h); let mut m = c.lock().unwrap_or_else(|e| e.into_inner()); if m.len() > 20 { m.clear() } m.insert(id, r.clone()); r });
    match r { Ok(b) => Ok((format!(r#"<image class="sc-img" width="{w:.1}" height="{h:.1}" preserveAspectRatio="xMidYMid meet" href="data:image/png;base64,{}"/>"#, base64::engine::general_purpose::STANDARD.encode(b)), json!({"linguagem": ling}))), Err(e) => bail!("{e}") }
}
