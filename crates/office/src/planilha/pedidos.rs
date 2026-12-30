//! Funções que só respondem a pedido: endereço da web, tradução e Python. A fórmula nunca busca nem executa nada sozinha: mostra o que já foi trazido e anota o que falta.
use super::{avalia::*, formula::*, livro::*, ops::Ed};
use crate::comum::{lista, t};
use anyhow::{anyhow, bail, Result};
use serde_json::{json, Value};
use std::{cell::RefCell, io::Write, process::{Command, Stdio}, sync::Arc, time::{Duration, Instant}};
type R = std::result::Result<V, E>;
thread_local! { static FALTA: RefCell<Option<Vec<Value>>> = const { RefCell::new(None) }; }
const QUAIS: [&str; 4] = ["WEBSERVICE", "TRANSLATE", "PY", "CALL"];
fn anota(v: Value) { FALTA.with(|f| if let Some(o) = f.borrow_mut().as_mut() { if !o.iter().any(|x| x["tipo"] == v["tipo"] && x["chave"] == v["chave"] && x["tipo"] != "py") { o.push(v) } }) }
fn guardado<'a>(a: &Amb<'a>, tipo: &str, chave: &str) -> &'a Value { &a.liv.cfg["pedidos"][tipo][chave] }
pub fn web(a: &mut Amb, x: &[Ex]) -> R { let u = a.t(x, 0, "")?; if !(u.starts_with("http://") || u.starts_with("https://")) || u.len() > 2048 { return Err(E::Valor) } match guardado(a, "web", &u).as_str() { Some(s) => Ok(tx(s)), None => { anota(json!({"tipo":"web","chave":u})); Err(E::Valor) } } }
/// TRADUZIR(texto; de; para): idiomas por sigla; sem "para", português do Brasil.
pub fn traduz(a: &mut Amb, x: &[Ex]) -> R { let (s, de, pa) = (a.t(x, 0, "")?, a.t(x, 1, "")?, a.t(x, 2, "pt-BR")?); let sigla = |s: &str| s.len() < 12 && s.chars().all(|c| c.is_ascii_alphanumeric() || c == '-'); if !sigla(&de) || !sigla(&pa) || pa.is_empty() || s.chars().count() > 5000 { return Err(E::Valor) } if s.trim().is_empty() { return Ok(tx(s)) } let c = format!("{de}|{pa}|{s}"); match guardado(a, "trad", &c).as_str() { Some(s) => Ok(tx(s)), None => { anota(json!({"tipo":"trad","chave":c,"texto":s,"de":de,"para":pa})); Err(E::ND) } } }

// ---------- funções de DLL ----------
type Reg = (String, String, String);
static REGS: std::sync::Mutex<std::collections::BTreeMap<u32, Reg>> = std::sync::Mutex::new(std::collections::BTreeMap::new());
/// Texto de tipos do Excel (o primeiro é o retorno) → [tipo, por referência]. Tipos que dependem de memória do Excel (K, O, P, R, D) não existem aqui.
fn tipos(s: &str) -> Option<Vec<(&'static str, bool)>> {
    let mut v = vec![]; let mut i = s.chars().filter(|c| !matches!(c, '!' | '#' | '$')).peekable(); while let Some(c) = i.next() { let larga = i.next_if_eq(&'%').is_some(); v.push(match c { 'A' => ("boolean", false), 'B' => ("double", false), 'C' | 'F' => (if larga { "wstring" } else { "string" }, false), 'E' => ("double", true), 'H' => ("u2", false), 'I' => ("integer", false), 'J' => ("long", false), 'L' => ("boolean", true), 'M' => ("integer", true), 'N' => ("long", true), '1'..='9' if v.is_empty() => ("", false), _ => return None }) } (!v.is_empty()).then_some(v)
}
/// IDENT.REGISTRO(dll; função; tipos): número que CHAMAR aceita no lugar do nome. Só anota; a DLL não é aberta.
pub fn registro(a: &mut Amb, x: &[Ex]) -> R { let r: Reg = (a.t(x, 0, "")?, a.t(x, 1, "")?, a.t(x, 2, "J")?); if r.0.trim().is_empty() || r.1.trim().is_empty() || tipos(&r.2).is_none() { return Err(E::Valor) } let mut h = 0x811C_9DC5u32; for b in format!("{}|{}|{}", r.0.to_lowercase(), r.1, r.2).bytes() { h = (h ^ b as u32).wrapping_mul(0x0100_0193) } let h = h & 0x7FFF_FFFF | 0x1000; REGS.lock().unwrap().insert(h, r); Ok(V::N(h as f64)) }
/// CHAMAR(dll; função; tipos; …) ou CHAMAR(registro; …). A fórmula nunca abre a DLL: anota o pedido, e a tela pergunta à pessoa antes.
pub fn chamar(a: &mut Amb, x: &[Ex]) -> R {
    let ((dll, f, tp), ini) = match a.val(&x[0]) { V::N(n) => (REGS.lock().unwrap().get(&(n as u32)).cloned().ok_or(E::Valor)?, 1), _ => ((a.t(x, 0, "")?, a.t(x, 1, "")?, a.t(x, 2, "J")?), 3) }; if dll.trim().is_empty() || f.trim().is_empty() { return Err(E::Valor) } let ts = tipos(&tp).ok_or(E::Valor)?; let mut v = vec![]; for y in x.get(ini..).unwrap_or(&[]) { let z = a.val(y); if matches!(z, V::A(_)) { return Err(E::Valor) } v.push(js(&z)?) } if v.len() + 1 != ts.len() { return Err(E::Valor) }
    let ag: Vec<Value> = ts[1..].iter().zip(&v).map(|((t, r), v)| json!({"tp":t,"ref":r,"v":v})).collect(); let c = json!([dll.to_lowercase(), f, tp, v]).to_string(); match guardado(a, "dll", &c) { Value::Null => { let volta = tp.chars().next().and_then(|c| c.to_digit(10)); anota(json!({"tipo":"dll","chave":c,"dll":dll,"funcao":f,"ret":ts[0].0,"ret_ref":ts[0].1,"volta":volta,"args":ag})); Err(E::ND) } v if v["erro"].is_string() => Err(E::Valor), v => Ok(de(v)) }
}

// ---------- Python ----------
fn js(v: &V) -> std::result::Result<Value, E> { Ok(match v { V::Vazio => Value::Null, V::N(n) => json!(n), V::B(b) => json!(b), V::T(s) => json!(&**s), V::E(e) => return Err(*e), V::A(m) => Value::Array((0..m.l).map(|i| (0..m.c).map(|j| js(&m.em(i, j))).collect::<std::result::Result<Vec<_>, _>>().map(Value::Array)).collect::<std::result::Result<_, _>>()?), _ => return Err(E::Valor) }) }
fn de(v: &Value) -> V { match v { Value::Null => tx(""), Value::Bool(b) => V::B(*b), Value::Number(n) => V::N(n.as_f64().unwrap_or(0.)), Value::String(s) => tx(s), Value::Array(l) => { let c = l.iter().map(|x| lista(x).len()).max().unwrap_or(0); if c == 0 { return V::E(E::Calc) } Mat::novo(l.len(), c, |i, j| lista(&l[i]).get(j).map_or(V::E(E::ND), de)).v() } v if v["img"].is_string() => tx("Imagem"), v if v["num"].is_string() => V::E(E::Num), _ => V::E(E::Valor) } }
/// Código, entradas e chave de uma célula PY. O primeiro argumento é o próprio código ou o número de um código guardado na pasta.
fn conta_py(a: &mut Amb, x: &[Ex]) -> std::result::Result<(String, String, Vec<Value>), E> {
    let c = match a.val(&x[0]) { V::N(i) => a.liv.cfg["scripts"][i as usize].as_str().ok_or(E::Ref)?.to_string(), v => txt(&v)? }; let mut e = vec![]; for y in x.get(2..).unwrap_or(&[]) { let v = a.val(y); e.push(js(&v)?) }
    let k = { use std::hash::{Hash, Hasher}; let mut h = std::hash::DefaultHasher::new(); c.hash(&mut h); Value::Array(e.clone()).to_string().hash(&mut h); format!("{:016x}", h.finish()) }; Ok((k, c, e))
}
pub fn py(a: &mut Amb, x: &[Ex]) -> R { let (k, c, e) = conta_py(a, x)?; let v = guardado(a, "py", &k); anota(json!({"tipo":"py","chave":k,"codigo":c,"entradas":e,"feito":!v.is_null(),"aba":a.aba,"p":[a.pos.0, a.pos.1]})); if v.is_null() { return Err(E::Calc) } if v["erro"].is_string() { return Err(E::Valor) } Ok(de(v)) }
/// Gráfico devolvido por uma célula Python.
pub fn imagem(l: &Livro, i: usize, p: P) -> Option<String> { let f = l.abas[i].get(p)?.f.as_ref()?; let Ex::Fn(q, x) = &f.ex else { return None }; if q.en != "PY" { return None } let mut a = Amb::novo(l, i, p); let (k, ..) = conta_py(&mut a, x).ok()?; l.cfg["pedidos"]["py"][&k]["img"].as_str().map(String::from) }

/// Tudo o que as fórmulas da pasta pedem e ainda não veio (as células Python entram sempre, na ordem da planilha).
pub fn faltam(l: &Livro) -> Vec<Value> {
    FALTA.with(|f| *f.borrow_mut() = Some(vec![]));
    for i in 0..l.abas.len() { let mut v: Vec<(P, Arc<Form>)> = l.abas[i].cel.iter().filter_map(|(q, c)| { let f = c.f.as_ref()?; let mut ha = false; f.ex.visita(&mut |e| if let Ex::Fn(q, _) = e { ha |= QUAIS.contains(&q.en) }); ha.then(|| ((q.1, q.0), f.clone())) }).collect(); v.sort_by_key(|x| x.0); for (p, f) in v { Amb::novo(l, i, p).ev(&f.ex); } }
    FALTA.with(|f| f.borrow_mut().take()).unwrap_or_default()
}
/// A lista para a tela e para o Claude: sem os dados de entrada, com o erro da última vez.
pub fn lista_faltas(l: &Livro) -> Value { Value::Array(faltam(l).into_iter().map(|mut x| { x.as_object_mut().unwrap().remove("entradas"); if x["tipo"] == "py" { let e = &l.cfg["pedidos"]["py"][t(&x, "chave")]["erro"]; if e.is_string() { x["erro"] = e.clone() } } x }).collect()) }
const CASCA: &str = include_str!("python.py");
/// Roda as células numa só execução do Python deste computador, sem janela, numa pasta vazia e com tempo contado.
fn executa(v: &[Value], lim: Duration) -> Result<Vec<Value>> {
    static N: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0); struct Pasta(std::path::PathBuf); impl Drop for Pasta { fn drop(&mut self) { let _ = std::fs::remove_dir_all(&self.0); } } let pasta = Pasta(std::env::temp_dir().join(format!("so-python-{}-{}", std::process::id(), N.fetch_add(1, std::sync::atomic::Ordering::Relaxed)))); std::fs::create_dir(&pasta.0)?; let mut c = Command::new("python"); c.args(["-X", "utf8", "-c", CASCA]).current_dir(&pasta.0).env("MPLBACKEND", "Agg").stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped());
    #[cfg(windows)] { use std::os::windows::process::CommandExt; c.creation_flags(0x0800_0000); }
    let mut f = c.spawn().map_err(|_| anyhow!("o Python não está instalado neste computador"))?; let ent = json!(v.iter().map(|x| json!({"codigo":x["codigo"],"entradas":x["entradas"]})).collect::<Vec<_>>()).to_string();
    let mut i = f.stdin.take().unwrap(); let tw = std::thread::spawn(move || { let _ = i.write_all(ent.as_bytes()); }); let le = |mut r: Box<dyn std::io::Read + Send>| std::thread::spawn(move || { let mut b = vec![]; let _ = r.read_to_end(&mut b); b }); let (so, se) = (le(Box::new(f.stdout.take().unwrap())), le(Box::new(f.stderr.take().unwrap())));
    let t0 = Instant::now(); loop { if f.try_wait()?.is_some() { break } if t0.elapsed() > lim { let _ = f.kill(); let _ = f.wait(); bail!("o Python passou de {} segundos e foi parado", lim.as_secs()) } std::thread::sleep(Duration::from_millis(30)); }
    let _ = tw.join(); let (o, e) = (so.join().unwrap_or_default(), se.join().unwrap_or_default()); let o = String::from_utf8_lossy(&o); let r: Value = o.rsplit('\u{1e}').next().and_then(|s| serde_json::from_str(s.trim()).ok()).ok_or_else(|| anyhow!("o Python não respondeu: {}", String::from_utf8_lossy(&e).chars().take(300).collect::<String>()))?; let r = lista(&r).to_vec(); if r.len() != v.len() { bail!("o Python parou no meio") } Ok(r)
}
fn guarda(l: &mut Livro, tipo: &str, chave: &str, v: Value) { let p = &mut l.cfg["pedidos"]; if !p.is_object() { *p = json!({}) } if !p[tipo].is_object() { p[tipo] = json!({}) } p[tipo][chave] = v; }
impl Ed<'_> { pub(super) fn pedidos(&mut self, aba: usize, o: &Value) -> Result<Value> { match t(o, "op") {
    "trazerWeb" => { let v: Vec<String> = faltam(self.l).iter().filter(|x| x["tipo"] == "web").map(|x| t(x, "chave").to_string()).collect(); if v.len() > 200 { bail!("são endereços demais para trazer de uma vez ({})", v.len()) } let (mut n, mut er) = (0, vec![]); for u in v { match super::inserir::da_web(&u, 1 << 20) { Ok((_, d)) => { let s = String::from_utf8_lossy(&d).trim_start_matches('\u{feff}').to_string(); if s.chars().count() > 32767 { er.push(format!("{u}: a resposta passa de 32.767 caracteres")); continue } guarda(self.l, "web", &u, json!(s)); n += 1 } Err(e) => er.push(format!("{u}: {e}")) } } self.tudo = true; Ok(json!({"trazidos":n,"erros":er})) }
    "esquecerPedidos" => { self.l.cfg["pedidos"] = json!({}); self.tudo = true; Ok(Value::Null) }
    "responderPedido" => { let (c, v) = (t(o, "chave"), t(o, "valor")); if o["tipo"] == "dll" { let v = &o["valor"]; if !(v.is_number() || v.is_string() || v.is_boolean() || v["erro"].is_string()) || !faltam(self.l).iter().any(|x| x["tipo"] == "dll" && x["chave"] == c) { bail!("não há função de DLL pendente com essa chave") } guarda(self.l, "dll", c, v.clone()); self.tudo = true; return Ok(Value::Null) } if o["tipo"] != "trad" || c.is_empty() || !faltam(self.l).iter().any(|x| x["tipo"] == "trad" && x["chave"] == c) { bail!("não há tradução pendente com essa chave") } guarda(self.l, "trad", c, json!(v)); self.tudo = true; Ok(Value::Null) }
    "python" => { let (p, _) = self.rf(o, "ref")?; self.livre(aba, p, p)?; let c = t(o, "codigo"); if c.trim().is_empty() { bail!("escreva o código") } if c.len() > 100_000 { bail!("código grande demais") }
        // As referências do código entram na fórmula: mudou a célula, o resultado velho cai.
        let mut rs: Vec<String> = vec![]; for m in regex::Regex::new(r#"\bxl\(\s*["']([^"']+)["']"#).unwrap().captures_iter(c) { let r = m[1].trim().to_string(); if !rs.contains(&r) { if le_ref_aba(&r).is_none() && analisa_usuario(&r).is_err() { bail!("referência inválida no código: {r}") } rs.push(r) } }
        if !self.l.cfg["scripts"].is_array() { self.l.cfg["scripts"] = json!([]) } let v = self.l.cfg["scripts"].as_array_mut().unwrap(); let i = v.iter().position(|x| x == c).unwrap_or_else(|| { v.push(json!(c)); v.len() - 1 }); let f = format!("=PY({i};{}{})", if o["objeto"] == true { 1 } else { 0 }, rs.iter().map(|r| format!(";{r}")).collect::<String>()); self.digita(aba, p, &f)?; Ok(json!({"formula":f})) }
    "rodarPython" => { if o["autorizar"] != true { bail!("rodar o Python desta pasta executa o código dela neste computador: confira o código (comando pedidos) e mande autorizar: true") } let lim = Duration::from_secs(o["limite"].as_u64().unwrap_or(60).clamp(1, 600)); let mut er = vec![]; let mut n = 0;
        for _ in 0..4 { let v: Vec<Value> = faltam(self.l).into_iter().filter(|x| x["tipo"] == "py").collect(); if v.is_empty() || n > 0 && v.iter().all(|x| x["feito"] == true) { break } let r = executa(&v, lim)?; er.clear(); if self.l.cfg["pedidos"]["py"].is_object() { self.l.cfg["pedidos"]["py"] = json!({}) } for (x, y) in v.iter().zip(r) { if let Some(e) = y["erro"].as_str() { er.push(format!("{}: {e}", a1((x["p"][0].as_u64().unwrap_or(0) as u32, x["p"][1].as_u64().unwrap_or(0) as u32)))) } guarda(self.l, "py", t(x, "chave"), y) } n = v.len(); let m = self.l.manual; self.l.manual = false; self.l.tudo(); self.l.manual = m; }
        self.tudo = true; Ok(json!({"celulas":n,"erros":er})) }
    x => bail!("operação desconhecida: {x}") } } }

#[cfg(test)] mod testes { use super::*;
    #[test] fn chamar_so_com_resposta() { let mut l = Livro::novo(); super::super::ops::aplica(&mut l, &json!([{"op":"escrever","ref":"A1","valores":[["=CALL(\"kernel32\",\"MulDiv\",\"JJJJ\",21,4,2)"],["=REGISTER.ID(\"kernel32\",\"MulDiv\",\"JJJJ\")"],["=CALL(A2,21,4,2)"],["=CALL(\"x\",\"y\",\"JK\",1)"]]}])).unwrap(); assert!(matches!(l.abas[0].valor((0, 0)), V::E(E::ND)) && matches!(l.abas[0].valor((3, 0)), V::E(E::Valor))); let v = faltam(&l); assert_eq!(v.len(), 1); assert_eq!(v[0]["args"][0], json!({"tp":"long","ref":false,"v":21.0})); super::super::ops::aplica(&mut l, &json!([{"op":"responderPedido","tipo":"dll","chave":v[0]["chave"],"valor":42}])).unwrap(); for p in [0, 2] { assert!(matches!(l.abas[0].valor((p, 0)), V::N(n) if n == 42.0), "{p}") } }
    #[test] fn python_so_roda_autorizado() { let mut l = Livro::novo(); super::super::ops::aplica(&mut l, &json!([{"op":"escrever","ref":"A1","valores":[["2"],["5"]]},{"op":"python","ref":"C1","codigo":"xl('A1:A2')\n1 + 1"}])).unwrap(); assert!(matches!(l.abas[0].valor((0, 2)), V::E(E::Calc))); assert!(super::super::ops::aplica(&mut l, &json!([{"op":"rodarPython"}])).is_err()); let v = faltam(&l); assert_eq!(v.len(), 1); assert_eq!(v[0]["entradas"], json!([[[2.0], [5.0]]])); }
}
