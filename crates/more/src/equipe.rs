//! Pasta da equipe: compartilhar, editar junto, comentar e ver quem está aberto, sem servidor nem conta.
//! A pasta pode estar na rede ou num serviço de arquivos que a pessoa já use. Cada pessoa escreve só os próprios
//! arquivos, então nunca há dois programas gravando no mesmo. A junção é campo a campo e vale a mudança mais nova.
//! O que chega da pasta é tratado como não confiável: ids conferidos, HTML saneado, tamanhos com limite.
use crate::base::*;
use anyhow::{anyhow, bail, Context, Result};
use serde::{Deserialize, Serialize};
use serde_json::{json, Map, Value};
use so_core::{cmd, s, safe_name, save, Cmd, Ctx};
use std::{collections::{BTreeMap, BTreeSet}, path::{Path, PathBuf}, time::{SystemTime, UNIX_EPOCH}};

const MAX: u64 = 64 << 20;
/// Uma tabela que se compartilha e as tabelas presas a ela: (filha, campo que aponta, tabela da mãe).
/// Campo "*": a filha vai junto quando a mãe a cita pelo id em qualquer lugar.
struct Raiz { tab: &'static str, titulo: &'static str, filhas: &'static [(&'static str, &'static str, &'static str)] }
const fn r(tab: &'static str, titulo: &'static str) -> Raiz { Raiz { tab, titulo, filhas: &[] } }
fn raizes(app: &str) -> Result<(fn() -> Value, &'static [Raiz])> {
    Ok(match app {
        "notas" => (crate::notas::semente, &[Raiz { tab: "blocos", titulo: "nome", filhas: &[("grupos", "bloco", "blocos"), ("secoes", "bloco", "blocos"), ("paginas", "secao", "secoes")] }]),
        "tarefas" => (crate::tarefas::semente, &[Raiz { tab: "listas", titulo: "nome", filhas: &[("tarefas", "lista", "listas")] }]),
        "planos" => (crate::planos::semente, &[Raiz { tab: "planos", titulo: "nome", filhas: &[("cartoes", "plano", "planos")] }, Raiz { tab: "portfolios", titulo: "nome", filhas: &[("planos", "*", "portfolios"), ("cartoes", "plano", "planos")] }]),
        "listas" => (crate::listas::semente, &[Raiz { tab: "listas", titulo: "nome", filhas: &[("itens", "lista", "listas")] }]),
        "quadro" => (crate::quadro::semente, const { &[r("quadros", "nome"), r("meus_modelos", "nome")] }),
        "blocos" => (crate::blocos::semente, const { &[Raiz { tab: "espacos", titulo: "nome", filhas: &[("paginas", "espaco", "espacos"), ("componentes", "*", "paginas")] }, r("componentes", "titulo")] }),
        "historias" => (crate::historias::semente, const { &[r("historias", "titulo"), r("modelos", "nome")] }),
        "video" => (crate::video::semente, const { &[r("projetos", "nome"), r("marcas", "nome")] }),
        "estudio" => (crate::estudio::semente, const { &[r("projetos", "nome")] }),
        "midia" => (crate::midia::semente, const { &[r("midias", "nome"), Raiz { tab: "listas", titulo: "nome", filhas: &[("midias", "*", "listas")] }] }),
        "assistente" => (crate::assistente::semente, const { &[r("conversas", "nome"), r("prompts", "nome")] }),
        "agenda" => (crate::agenda::semente, &[Raiz { tab: "calendarios", titulo: "nome", filhas: &[("eventos", "cal", "calendarios")] }]),
        _ => bail!("este app não compartilha pela pasta da equipe"),
    })
}
fn app(c: &Ctx) -> &str { c.dir.file_name().and_then(|x| x.to_str()).unwrap_or("") }
fn raiz_de(c: &Ctx, t: &str) -> Result<(fn() -> Value, &'static Raiz)> { let (f, l) = raizes(app(c))?; Ok((f, if t.is_empty() { &l[0] } else { l.iter().find(|r| r.tab == t).ok_or_else(|| anyhow!("não se compartilha '{t}'"))? })) }
pub(crate) fn id_ok(i: &str) -> bool { (1..=64).contains(&i.len()) && i.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-') }
pub(crate) fn ms() -> u64 { SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_millis() as u64).unwrap_or(0) }

// ---------- quem sou e onde fica a pasta ----------
fn arq_eu(c: &Ctx) -> PathBuf { c.dir.parent().unwrap_or(&c.dir).join("equipe.json") }
fn eu(c: &Ctx) -> Option<Value> { std::fs::read(arq_eu(c)).ok().and_then(|b| serde_json::from_slice::<Value>(&b).ok()).filter(|v| id_ok(txt(v, "pid")) && !txt(v, "pasta").is_empty()).map(|mut v| { if v["volta"].as_u64().is_some_and(|t| t <= ms()) { v["pausada"] = json!(false); v["volta"] = Value::Null } v }) }
pub(crate) struct Eu { pub pid: String, pub nome: String, pub pasta: PathBuf }
pub(crate) fn exige(c: &Ctx) -> Result<Eu> {
    let v = eu(c).ok_or_else(|| anyhow!("escolha primeiro a pasta da equipe"))?; let p = PathBuf::from(txt(&v, "pasta"));
    if !p.is_dir() { bail!("a pasta da equipe não está ao alcance agora: {}", p.display()) }
    Ok(Eu { pid: txt(&v, "pid").into(), nome: txt(&v, "nome").into(), pasta: p.join("SuperOffice") })
}
pub(crate) fn ler_json(p: &Path) -> Option<Value> { if std::fs::metadata(p).ok()?.len() > MAX { return None } serde_json::from_slice(&std::fs::read(p).ok()?).ok() }
/// Os arquivos `<id>.json` de uma pasta, cada um de uma pessoa.
pub(crate) fn de_cada(d: &Path) -> Vec<(String, Value)> { let mut l: Vec<_> = std::fs::read_dir(d).into_iter().flatten().flatten().filter_map(|e| { let p = e.path(); let i = p.file_stem()?.to_str()?.to_owned(); if p.extension()? != "json" || !id_ok(&i) { return None } Some((i, ler_json(&p)?)) }).take(500).collect(); l.sort_by(|a, b| a.0.cmp(&b.0)); l }
fn curto(t: &str, n: usize) -> String { t.chars().filter(|c| !c.is_control()).take(n).collect::<String>().trim().to_owned() }
pub(crate) fn pessoas(e: &Eu) -> Vec<Value> { de_cada(&e.pasta.join("pessoas")).into_iter().map(|(i, v)| json!({"id":i,"nome":curto(txt(&v, "nome"), 60),"eu":i == e.pid})).collect() }
pub(crate) fn nome_de(ps: &[Value], pid: &str) -> String { ps.iter().find(|p| p["id"] == pid).map_or_else(|| "alguém".into(), |p| txt(p, "nome").to_owned()) }
pub(crate) fn pasta_item(e: &Eu, app: &str, i: &str) -> Result<PathBuf> { if !id_ok(i) { bail!("item inválido") } Ok(e.pasta.join("itens").join(app).join(i)) }

// ---------- quem pode o quê ----------
pub(crate) fn permissao(m: &Value, pid: &str) -> &'static str { if m["dono"] == pid { return "editar" } if !validade(m) { return "nao" } match m["quem"][pid].as_str().unwrap_or(txt(m, "todos")) { "editar" => "editar", "ver" => "ver", "enviar" => "enviar", _ => "nao" } }
fn validade(m: &Value) -> bool { let d = txt(m, "validade"); d.is_empty() || d >= hoje().to_string().as_str() }
pub(crate) fn meta(e: &Eu, app: &str, i: &str) -> Result<Value> { ler_json(&pasta_item(e, app, i)?.join("meta.json")).filter(|m| m["app"] == app && id_ok(txt(m, "dono"))).ok_or_else(|| anyhow!("esse item não está mais na pasta da equipe")) }

// ---------- registros com carimbo ----------
type Marca = (u64, String);
#[derive(Clone, Default, Serialize, Deserialize, PartialEq)] struct Reg { v: bool, m: Marca, c: BTreeMap<String, (Value, u64, String)> }
type Regs = BTreeMap<String, Reg>;
type Plano = BTreeMap<String, BTreeMap<String, Value>>;
fn tabela(v: &Value) -> Option<&Vec<Value>> { let l = v.as_array()?; let mut s = BTreeSet::new(); (!l.is_empty() && l.iter().all(|x| x["id"].as_str().is_some_and(|i| id_ok(i) && s.insert(i)))).then_some(l) }
/// Abre um registro em caminhos ("quadros/x/objetos/y"), para cada objeto com id mudar sem brigar com os vizinhos.
fn achata(v: &Value, caminho: &str, o: &mut Plano) {
    let mut m = BTreeMap::new();
    for (k, x) in v.as_object().into_iter().flatten() {
        if let Some(l) = tabela(x) { m.insert(k.clone(), json!({"__t":l.iter().map(|y| y["id"].clone()).collect::<Vec<_>>()})); for y in l { achata(y, &format!("{caminho}/{k}/{}", txt(y, "id")), o) } } else { m.insert(k.clone(), x.clone()); }
    }
    o.insert(caminho.to_owned(), m);
}
fn vazia(x: &Value) -> bool { x["__t"].is_array() || x.as_array().is_some_and(|l| l.is_empty()) }
fn monta(r: &Regs, caminho: &str) -> Option<Value> {
    let g = r.get(caminho).filter(|g| g.v)?; let mut o = Map::new();
    for (k, (x, ..)) in &g.c {
        if x["__fora"] == true { continue }
        if !vazia(x) { o.insert(k.clone(), x.clone()); continue }
        let pre = format!("{caminho}/{k}/"); let mut l: Vec<String> = linhas(x, "__t").iter().filter_map(|i| i.as_str().map(str::to_owned)).collect();
        for (p, _) in r.range(pre.clone()..).take_while(|(p, _)| p.starts_with(&pre)) { let i = &p[pre.len()..]; if !i.contains('/') && !l.iter().any(|x| x == i) { l.push(i.to_owned()) } }
        o.insert(k.clone(), Value::Array(l.iter().filter_map(|i| monta(r, &format!("{pre}{i}"))).collect()));
    }
    Some(Value::Object(o))
}
fn plano_de(r: &Regs, v: &str) -> Vec<Value> { let pre = format!("{v}/"); r.range(pre.clone()..).take_while(|(p, _)| p.starts_with(&pre)).filter(|(p, _)| !p[pre.len()..].contains('/')).filter_map(|(p, _)| monta(r, p)).collect() }
/// As linhas do banco que pertencem ao item, por tabela.
fn pertence(v: &Value, z: &Raiz, id: &str) -> Vec<(&'static str, BTreeSet<String>)> {
    let mut o: Vec<(&'static str, BTreeSet<String>)> = vec![(z.tab, linhas(v, z.tab).iter().filter(|x| x["id"] == id).map(|x| txt(x, "id").to_owned()).collect())];
    for (f, campo, mae) in z.filhas { let m = o.iter().find(|x| x.0 == *mae).map(|x| x.1.clone()).unwrap_or_default(); let citados: String = if *campo == "*" { linhas(v, mae).iter().filter(|x| m.contains(txt(x, "id"))).map(Value::to_string).collect() } else { String::new() };
        o.push((f, linhas(v, f).iter().filter(|x| if *campo == "*" { citados.contains(&format!("\"{}\"", txt(x, "id"))) } else { m.contains(txt(x, campo)) }).map(|x| txt(x, "id").to_owned()).collect())) } o
}
fn foto(v: &Value, z: &Raiz, id: &str) -> Plano {
    let mut o = Plano::new(); let mut ordem = BTreeMap::new();
    for (t, ids) in pertence(v, z, id) { let l: Vec<&Value> = linhas(v, t).iter().filter(|x| ids.contains(txt(x, "id"))).collect(); ordem.insert(t.to_owned(), json!(l.iter().map(|x| &x["id"]).collect::<Vec<_>>())); for x in l { achata(x, &format!("{t}/{}", txt(x, "id")), &mut o) } }
    o.insert("@".into(), ordem); o
}
/// Põe no banco o que os registros dizem. Devolve se algo mudou.
fn escreve(v: &mut Value, z: &Raiz, id: &str, r: &Regs) -> bool {
    let antes = v.clone(); let meu = pertence(v, z, id);
    for (t, mut ids) in meu {
        let mut novas: BTreeMap<String, Value> = plano_de(r, t).into_iter().map(|x| (txt(&x, "id").to_owned(), x)).collect();
        ids.extend(novas.keys().cloned());
        let ordem: Vec<String> = r.get("@").and_then(|g| g.c.get(t)).and_then(|x| x.0.as_array()).into_iter().flatten().filter_map(|i| i.as_str().map(str::to_owned)).collect();
        let mut fila: Vec<Value> = ordem.iter().filter_map(|i| novas.remove(i)).collect(); fila.extend(novas.into_values()); fila.reverse();
        let l = tab(v, t); let velhas = std::mem::take(l); for x in velhas { if ids.contains(txt(&x, "id")) { if let Some(y) = fila.pop() { l.push(y) } } else if !fila.iter().any(|y| y["id"] == x["id"]) { l.push(x) } } fila.reverse(); l.extend(fila);
    }
    *v != antes
}
fn limpo(x: &mut Value, fundo: u8) -> bool {
    if fundo > 40 { return false }
    match x {
        Value::String(t) => { if t.len() > 8 << 20 { return false } if t.as_bytes().windows(2).any(|w| w[0] == b'<' && (w[1].is_ascii_alphabetic() || matches!(w[1], b'/' | b'!' | b'?'))) { let l = sanear(t); *t = l } true }
        Value::Array(l) => l.iter_mut().all(|y| limpo(y, fundo + 1)), Value::Object(m) => m.iter_mut().all(|(k, y)| k != "__proto__" && k.len() < 200 && limpo(y, fundo + 1)), _ => true,
    }
}
fn caminho_ok(p: &str, z: &Raiz) -> bool { p == "@" || { let k: Vec<&str> = p.split('/').collect(); k.len() % 2 == 0 && k.len() <= 16 && (k[0] == z.tab || z.filhas.iter().any(|f| f.0 == k[0])) && k.iter().all(|x| !x.is_empty() && x.len() <= 64 && *x != "__proto__") && k.iter().skip(1).step_by(2).all(|x| id_ok(x)) } }
/// O que mudou aqui desde a última junção vira carimbo novo com o meu nome.
fn carimbar(b: &mut Regs, l: &Plano, pid: &str, z: &Raiz) -> usize {
    let topo = b.values().flat_map(|g| std::iter::once(g.m.0).chain(g.c.values().map(|x| x.1))).max().unwrap_or(0); let t = ms().max(topo + 1); let mut n = 0;
    for (p, campos) in l {
        let g = b.entry(p.clone()).or_default(); if !g.v { g.v = true; g.m = (t, pid.into()); n += 1 }
        for (k, x) in campos { if g.c.get(k).is_none_or(|y| y.0 != *x) { g.c.insert(k.clone(), (x.clone(), t, pid.into())); n += 1 } }
        for (k, y) in g.c.iter_mut() { if !campos.contains_key(k) && y.0["__fora"] != true { *y = (json!({"__fora":true}), t, pid.into()); n += 1 } }
    }
    for (p, g) in b.iter_mut() { if g.v && !l.contains_key(p) && !z.filhas.iter().any(|f| f.1 == "*" && p.split('/').next() == Some(f.0)) { g.v = false; g.m = (t, pid.into()); n += 1 } }
    n
}
/// Junta os registros de outra pessoa. `novas` recebe os caminhos que mudaram aqui.
fn juntar(b: &mut Regs, de: Regs, z: &Raiz, pode: &dyn Fn(&str) -> bool, novas: &mut BTreeMap<String, String>) {
    let teto = ms() + 86_400_000;
    for (p, g) in de {
        if !caminho_ok(&p, z) { continue } let a = b.entry(p.clone()).or_default();
        if g.m > a.m && g.m.0 < teto && pode(&g.m.1) { if a.v != g.v { novas.insert(p.clone(), g.m.1.clone()); } a.v = g.v; a.m = g.m }
        for (k, (mut x, t, q)) in g.c {
            if k.len() > 64 || k == "__proto__" || t >= teto || !pode(&q) || a.c.get(&k).is_some_and(|y| (y.1, &y.2) >= (t, &q)) || !limpo(&mut x, 0) { continue }
            if k == "id" && p.rsplit('/').next() != x.as_str() { continue }
            if a.c.get(&k).is_none_or(|y| y.0 != x) { novas.insert(p.clone(), q.clone()); } a.c.insert(k, (x, t, q));
        }
    }
}
/// Nomes de anexos citados nos valores ("0123456789.png").
fn anexos_em(r: &Regs) -> BTreeSet<String> {
    fn anda(x: &Value, o: &mut BTreeSet<String>) { match x { Value::String(t) if t.len() >= 12 => { let b = t.as_bytes(); let mut i = 0; while i + 11 < b.len() { if b[i + 10] == b'.' && b[i..i + 10].iter().all(|c| c.is_ascii_digit() || (b'a'..=b'f').contains(c)) && (i == 0 || !b[i - 1].is_ascii_alphanumeric()) { let e: String = b[i + 11..].iter().take_while(|c| c.is_ascii_alphanumeric()).take(8).map(|c| *c as char).collect(); if !e.is_empty() { o.insert(format!("{}.{e}", std::str::from_utf8(&b[i..i + 10]).unwrap_or(""))); } i += 11 } else { i += 1 } } } Value::Array(l) => l.iter().for_each(|y| anda(y, o)), Value::Object(m) => m.values().for_each(|y| anda(y, o)), _ => {} } }
    let mut o = BTreeSet::new(); for g in r.values().filter(|g| g.v) { for (x, ..) in g.c.values() { anda(x, &mut o) } } o
}
fn levar(de: &Path, para: &Path, nomes: &BTreeSet<String>) -> Result<()> { for n in nomes { let (a, b) = (de.join(safe_name(n)?), para.join(n)); if a.is_file() && !b.exists() { std::fs::create_dir_all(para)?; let t = para.join(format!(".{n}.{}", id())); std::fs::copy(&a, &t)?; std::fs::rename(&t, &b)? } } Ok(()) }

// ---------- o que está ligado aqui ----------
pub(crate) fn arq_base(c: &Ctx, i: &str) -> PathBuf { c.dir.join("equipe").join(format!("{i}.json")) }
pub(crate) fn ligados(c: &Ctx) -> Vec<(String, Value)> { de_cada(&c.dir.join("equipe")).into_iter().filter(|x| x.0 != "avisos" && x.0 != "ajustes").collect() }
pub(crate) fn avisar(c: &Ctx, novos: Vec<Value>) -> Result<()> { if novos.is_empty() { return Ok(()) } let p = c.dir.join("equipe/avisos.json"); let mut l = ler_json(&p).and_then(|v| v.as_array().cloned()).unwrap_or_default(); l.extend(novos); let n = l.len().saturating_sub(300); save(&p, json!(l[n..]).to_string().as_bytes()) }
/// Quem foi citado com "@Nome" neste valor.
pub(crate) fn cita(x: &Value, nome: &str) -> bool { !nome.is_empty() && plano(&desesc(&texto(&x.to_string()))).contains(&format!("@{}", plano(nome))) }
fn sinc(c: &Ctx, e: &Eu, i: &str) -> Result<Value> {
    if app(c) == "arquivos" { return crate::arquivos_equipe::sinc(c, e, i) }
    let bp = arq_base(c, i); let mut base = ler_json(&bp).ok_or_else(|| anyhow!("este item não está compartilhado"))?; let (sem, z) = raiz_de(c, txt(&base, "tab"))?; let raiz = txt(&base, "raiz").to_owned();
    let d = pasta_item(e, app(c), i)?; let m = match meta(e, app(c), i) { Ok(m) => m, Err(x) if e.pasta.join("pessoas").is_dir() => { std::fs::remove_file(&bp)?; avisar(c, vec![json!({"id":id(),"quando":agora(),"tipo":"fim","titulo":base["titulo"],"item":i})])?; return Ok(json!({"item":i,"fim":true,"aviso":format!("{x}; a sua cópia ficou aqui")})) } Err(x) => return Err(x) };
    let pode = permissao(&m, &e.pid); if pode == "nao" { std::fs::remove_file(&bp)?; avisar(c, vec![json!({"id":id(),"quando":agora(),"tipo":"fim","titulo":base["titulo"],"item":i})])?; return Ok(json!({"item":i,"fim":true,"aviso":"o seu acesso terminou; a sua cópia ficou aqui"})) }
    let ps = pessoas(e); let de: Vec<(String, Regs)> = de_cada(&d.join("partes")).into_iter().filter(|x| x.0 != e.pid && permissao(&m, &x.0) == "editar").filter_map(|(p, v)| Some((p, serde_json::from_value(v["regs"].clone()).ok()?))).collect();
    let mut regs: Regs = serde_json::from_value(base["regs"].take()).unwrap_or_default(); let velho = regs.clone(); let mut novas = BTreeMap::new(); let mut mudou = false; let mut meus = 0; let mut sumiu = false;
    let mf = |p: &str| permissao(&m, p) == "editar";
    // Os anexos dos outros chegam antes do texto que os cita.
    let mut citados = BTreeSet::new(); for (_, r) in &de { citados.extend(anexos_em(r)) } levar(&d.join("anexos"), &c.dir.join("anexos"), &citados)?;
    quieto(c, sem, |v| {
        let l = foto(v, z, &raiz); if !l.contains_key(&format!("{}/{raiz}", z.tab)) && !velho.is_empty() { sumiu = true; return Ok(()) }
        if pode == "editar" { meus = carimbar(&mut regs, &l, &e.pid, z) }
        for (_, r) in de { juntar(&mut regs, r, z, &mf, &mut novas) }
        mudou = escreve(v, z, &raiz, &regs); Ok(())
    })?;
    if sumiu { std::fs::remove_file(&bp)?; return Ok(json!({"item":i,"fim":true,"aviso":"você tirou o item daqui; os outros continuam com ele"})) }
    // O Desfazer daqui não pode apagar o que os outros fizeram: a mudança entra também nas fotos guardadas.
    if !novas.is_empty() { for q in ["desfazer", "refazer"] { for p in std::fs::read_dir(c.dir.join(q)).into_iter().flatten().flatten().map(|x| x.path()) { let Some(mut v) = ler_json(&p).filter(|v| v["__outro"].is_null()) else { continue }; let l = foto(&v, z, &raiz); if !l.contains_key(&format!("{}/{raiz}", z.tab)) { continue } let mut g = velho.clone(); carimbar(&mut g, &l, &e.pid, z); for p in novas.keys() { if let Some(x) = regs.get(p) { let y = g.entry(p.clone()).or_default(); y.v = x.v; for (k, val) in &x.c { if velho.get(p).and_then(|o| o.c.get(k)) != Some(val) { y.c.insert(k.clone(), val.clone()); } } } } if escreve(&mut v, z, &raiz, &g) { save(&p, v.to_string().as_bytes())? } } } }
    // As janelas abertas percebem a mudança pela versão dos dados.
    if mudou { save(&c.dir.join(".rev"), (ms() as u128 * 1_000_000).to_string().as_bytes())? }
    let mut av = vec![]; let mut por: BTreeMap<String, (usize, bool)> = BTreeMap::new();
    for (p, q) in novas.iter().filter(|x| x.0 != "@") { let k = por.entry(q.clone()).or_default(); k.0 += 1; k.1 |= regs[p].c.iter().any(|(f, x)| x.2 == *q && velho.get(p).and_then(|o| o.c.get(f)).is_none_or(|o| o.0 != x.0 && !cita(&o.0, &e.nome)) && cita(&x.0, &e.nome)) }
    let primeira = velho.is_empty(); if !primeira { for (q, (n, cit)) in por { av.push(json!({"id":id(),"quando":agora(),"tipo":if cit { "mencao" } else { "mudanca" },"de":nome_de(&ps, &q),"n":n,"titulo":m["titulo"],"item":i,"raiz":raiz})) } }
    let mut vistas: BTreeMap<String, String> = serde_json::from_value(base["novas"].clone()).unwrap_or_default(); if !primeira { for (p, q) in &novas { let k: Vec<&str> = p.split('/').collect(); if k.len() >= 2 && regs[p].v { vistas.insert(format!("{}/{}", k[0], k[1]), nome_de(&ps, q)); } } }
    let conv = conversa(e, &d, &ps); let ja = base["falas"].as_u64().unwrap_or(0) as usize; if !primeira || ja > 0 { for f in conv.iter().filter(|f| f["minha"] != true && f["ordem"].as_u64().unwrap_or(0) > base["visto"].as_u64().unwrap_or(0)) { av.push(json!({"id":id(),"quando":agora(),"tipo":if cita(&f["texto"], &e.nome) { "mencao" } else { "comentario" },"de":f["de"],"texto":f["texto"],"titulo":m["titulo"],"item":i,"raiz":raiz})) } }
    let visto = conv.iter().filter_map(|f| f["ordem"].as_u64()).max().unwrap_or(0).max(base["visto"].as_u64().unwrap_or(0));
    avisar(c, av)?;
    let nova = json!({"tab":z.tab,"raiz":raiz,"titulo":m["titulo"],"regs":regs,"novas":vistas,"falas":conv.len(),"visto":visto}); if ler_json(&bp).as_ref() != Some(&nova) { save(&bp, nova.to_string().as_bytes())? }
    if pode == "editar" && (meus > 0 || !d.join("partes").join(format!("{}.json", e.pid)).is_file()) { levar(&c.dir.join("anexos"), &d.join("anexos"), &anexos_em(&regs))?; save(&d.join("partes").join(format!("{}.json", e.pid)), json!({"regs":regs}).to_string().as_bytes())? }
    Ok(json!({"item":i,"raiz":raiz,"mudou":mudou,"enviadas":meus,"recebidas":novas.len(),"pode":pode,"falas":conv.len()}))
}

// ---------- conversa, presença e leitura ----------
pub(crate) fn conversa(e: &Eu, d: &Path, ps: &[Value]) -> Vec<Value> {
    let tudo = de_cada(&d.join("conversa")); let mut o = vec![];
    for (p, v) in &tudo { for f in linhas(v, "falas").iter().take(2000).filter(|f| id_ok(txt(f, "id"))) { let mut re: BTreeMap<String, Vec<String>> = BTreeMap::new(); for (q, w) in &tudo { if let Some(x) = w["reacoes"][txt(f, "id")].as_str() { re.entry(curto(x, 8)).or_default().push(nome_de(ps, q)) } }
        o.push(json!({"id":f["id"],"de":nome_de(ps, p),"minha":*p == e.pid,"texto":curto(txt(f, "texto"), 4000),"alvo":curto(txt(f, "alvo"), 200),"responde":f["responde"].as_str().filter(|i| id_ok(i)),"quando":curto(txt(f, "quando"), 20),"ordem":f["ordem"].as_u64().unwrap_or(0),"resolvida":tudo.iter().any(|(_, w)| w["resolvidas"][txt(f, "id")] == true),"reacoes":re})) } }
    o.sort_by_key(|f| f["ordem"].as_u64()); o
}
pub(crate) fn no_meu(d: &Path, sub: &str, e: &Eu, f: impl FnOnce(&mut Value) -> Result<()>) -> Result<()> { let p = d.join(sub).join(format!("{}.json", e.pid)); let mut v = ler_json(&p).filter(Value::is_object).unwrap_or(json!({})); f(&mut v)?; save(&p, v.to_string().as_bytes()) }
fn presentes(e: &Eu, d: &Path, ps: &[Value]) -> Vec<Value> { let ag = ms(); de_cada(&d.join("presenca")).into_iter().filter(|(p, v)| *p != e.pid && v["em"].as_u64().is_some_and(|t| t < ag + 60_000 && ag.saturating_sub(t) < 15_000)).map(|(p, v)| json!({"id":p,"nome":nome_de(ps, &p),"onde":curto(txt(&v, "onde"), 200),"x":v["x"].as_f64(),"y":v["y"].as_f64(),"vista":v["vista"].as_array().filter(|l| l.len() <= 6 && l.iter().all(Value::is_number)),"conduz":v["conduz"] == true})).collect() }
fn descreve(e: &Eu, m: &Value, i: &str, d: &Path, ps: &[Value]) -> Value {
    let dono = m["dono"] == e.pid.as_str(); let leituras: Vec<Value> = if dono { de_cada(&d.join("leituras")).into_iter().filter(|x| x.0 != e.pid).map(|(p, v)| json!({"nome":nome_de(ps, &p),"vezes":v["vezes"].as_u64().unwrap_or(0),"parte":v["parte"].as_f64().unwrap_or(0.).clamp(0., 100.),"ultima":curto(txt(&v, "ultima"), 20),"respostas":v["respostas"].as_object().map(|o| o.iter().take(200).filter(|x| id_ok(x.0)).map(|(k, r)| (k.clone(), Value::Object(r.as_object().into_iter().flatten().take(200).map(|(p, x)| (curto(p, 60), json!(curto(x.as_str().unwrap_or(""), 2000)))).collect()))).collect::<serde_json::Map<_, _>>())})).collect() } else { vec![] };
    json!({"item":i,"titulo":curto(txt(m, "titulo"), 120),"app":m["app"],"tab":m["tab"],"dono":nome_de(ps, txt(m, "dono")),"meu":dono,"pode":permissao(m, &e.pid),"todos":txt(m, "todos"),"quem":m["quem"].as_object().into_iter().flatten().filter(|x| id_ok(x.0)).map(|(p, x)| json!({"id":p,"nome":nome_de(ps, p),"pode":x})).collect::<Vec<_>>(),"validade":txt(m, "validade"),"rotulo":txt(m, "rotulo"),"copiar":m["copiar"] != false,"pedido":curto(txt(m, "pedido"), 500),"pasta":m["pasta"] == true,"fechado":sim(m, "fechado"),"link":format!("superoffice:{}/{i}", txt(m, "app")),"membros":de_cada(&d.join("membros")).iter().map(|x| nome_de(ps, &x.0)).collect::<Vec<_>>(),"leituras":leituras})
}
fn estado(c: &Ctx) -> Result<Value> {
    let Some(v) = eu(c) else { return Ok(json!({"ligada":false})) }; let av = ler_json(&c.dir.join("equipe/avisos.json")).unwrap_or(json!([])); let lig = ligados(c);
    let e = match exige(c) { Ok(e) => e, Err(x) => return Ok(json!({"ligada":true,"fora":x.to_string(),"nome":v["nome"],"pasta":v["pasta"],"avisos":av,"pausada":v["pausada"],"itens":[],"pessoas":[],"disponiveis":[]})) };
    let ps = pessoas(&e); let (mut it, mut disp) = (vec![], vec![]);
    for x in std::fs::read_dir(e.pasta.join("itens").join(app(c))).into_iter().flatten().flatten().take(2000) { let i = x.file_name().to_string_lossy().into_owned(); let Ok(m) = meta(&e, app(c), &i) else { continue }; if permissao(&m, &e.pid) == "nao" { continue } let d = x.path(); let mut o = descreve(&e, &m, &i, &d, &ps); if let Some((_, b)) = lig.iter().find(|b| b.0 == i) { o["raiz"] = b["raiz"].clone(); o["novas"] = b["novas"].clone(); o["presentes"] = json!(presentes(&e, &d, &ps)); it.push(o) } else if !sim(&m, "fechado") || m["quem"].get(&e.pid).is_some() || m["dono"] == e.pid.as_str() { disp.push(o) } }
    Ok(json!({"ligada":true,"nome":e.nome,"eu":e.pid,"pasta":v["pasta"],"pausada":v["pausada"],"volta":v["volta"],"pessoas":ps,"itens":it,"disponiveis":disp,"avisos":av}))
}
/// Ids da semente ("p1") são iguais em toda instalação: antes de sair daqui, viram ids únicos.
fn renomeia(v: &mut Value, z: &Raiz, id_: &str) -> String {
    let meu = pertence(v, z, id_); let mut novo = id_.to_owned();
    for (t, ids) in meu.iter().filter(|x| !z.filhas.iter().any(|f| f.0 == x.0 && f.1 == "*")) { for i in ids.iter().filter(|i| i.len() < 10) { let n = id(); if *t == z.tab { novo = n.clone() }
        for (u, js) in &meu { for x in tab(v, u) { if js.contains(txt(x, "id")) || x["id"] == n.as_str() || (*u == z.tab && x["id"] == novo.as_str()) { if u == t && x["id"] == i.as_str() { x["id"] = json!(n) } for (f, campo, mae) in z.filhas { if f == u && mae == t && *campo != "*" && x[*campo] == i.as_str() { x[*campo] = json!(n) } } for k in ["grupo", "pai", "acima"] { if x[k] == i.as_str() { x[k] = json!(n) } } } } } } }
    novo
}
const PERM: &[&str] = &["editar", "ver", "enviar", "nao", ""];
fn define(m: &mut Value, a: &Value) -> Result<()> {
    if let Some(t) = a["todos"].as_str() { if !PERM.contains(&t) { bail!("'todos' é editar, ver ou nao") } m["todos"] = json!(t) }
    if let Some(q) = a["quem"].as_object() { for (p, x) in q { if !id_ok(p) || !x.is_null() && !PERM.contains(&x.as_str().unwrap_or("?")) { bail!("permissão inválida para '{p}'") } if x.is_null() || x == "" { if let Some(o) = m["quem"].as_object_mut() { o.remove(p); } } else { m["quem"][p] = x.clone() } } }
    if let Some(b) = a["fechado"].as_bool() { m["fechado"] = json!(b) } if let Some(b) = a["copiar"].as_bool() { m["copiar"] = json!(b) }
    if let Some(d) = a["validade"].as_str() { m["validade"] = if d.is_empty() { json!("") } else { json!(data(d)?.to_string()) } }
    if let Some(d) = a["rotulo"].as_str() { m["rotulo"] = json!(curto(d, 40)) } Ok(())
}
pub(crate) fn item_do_link(app: &str, l: &str) -> Result<String> { let l = l.trim(); let i = match l.strip_prefix("superoffice:") { Some(r) => { let (a, i) = r.split_once('/').context("link inválido")?; if a != app { bail!("este link é do app {a}; abra por lá") } i } None => l }; let i = i.split('?').next().unwrap_or(""); if !id_ok(i) { bail!("link inválido") } Ok(i.to_owned()) }
pub fn comandos() -> Vec<Cmd> {
    let q = || json!({"item":t()}); let b = || json!({"type":"boolean"}); let n = || json!({"type":"number"});
    vec![
        cmd("equipe", "Pasta da equipe: quem sou, pessoas, itens compartilhados, disponíveis para entrar e avisos", json!({}), &[], false, |c, _| estado(c)),
        cmd("equipe_pasta", "Escolhe a pasta da equipe (de rede ou de um serviço de arquivos já instalado) e o seu nome. 'sair' desliga; 'pausar' suspende a troca", json!({"pasta":t(),"nome":t(),"sair":b(),"pausar":b(),"horas":{"type":"integer","description":"com 'pausar': volta sozinha depois de tantas horas"}}), &[], false, |c, a| {
            let p = arq_eu(c); if a["sair"] == true { let _ = std::fs::remove_file(&p); return estado(c) }
            let mut v = eu(c).unwrap_or(json!({"pid":id(),"pausada":false})); if let Some(x) = a["pausar"].as_bool() { v["pausada"] = json!(x); v["volta"] = a["horas"].as_u64().filter(|h| x && (1..=168).contains(h)).map_or(Value::Null, |h| json!(ms() + h * 3_600_000)) }
            if let Some(d) = a["pasta"].as_str() { let d = Path::new(d.trim()); if !d.is_absolute() || !d.is_dir() { bail!("a pasta não existe: {}", d.display()) } v["pasta"] = json!(d) } if let Some(x) = a["nome"].as_str() { v["nome"] = json!(curto(x, 60)) }
            if txt(&v, "pasta").is_empty() || txt(&v, "nome").is_empty() { bail!("informe a pasta e o seu nome") }
            save(&PathBuf::from(txt(&v, "pasta")).join("SuperOffice/pessoas").join(format!("{}.json", txt(&v, "pid"))), json!({"nome":v["nome"]}).to_string().as_bytes()).context("não consegui escrever nessa pasta")?; save(&p, v.to_string().as_bytes())?; if matches!(app(c), "listas" | "planos") { let n = v["nome"].clone(); quieto(c, raizes(app(c))?.0, |v| { v["eu"] = n; Ok(()) })? } estado(c)
        }),
        cmd("equipe_compartilhar", "Compartilha um item pela pasta da equipe ou muda quem pode o quê. 'todos': editar, ver ou nao; 'quem': {pessoa: editar|ver|nao|null}; 'fechado' não deixa gente nova entrar; 'validade' AAAA-MM-DD", json!({"tab":t(),"id":t(),"item":t(),"todos":t(),"quem":{"type":"object"},"fechado":b(),"copiar":b(),"validade":t(),"rotulo":t(),"pedido":{"type":"string","description":"em Arquivos: recado de um pedido; os outros só entregam arquivos na pasta"}}), &[], true, |c, a| {
            let e = exige(c)?;
            if let Some(i) = a["item"].as_str() { let mut m = meta(&e, app(c), i)?; if m["dono"] != e.pid.as_str() { bail!("só quem compartilhou muda as permissões") } define(&mut m, a)?; save(&pasta_item(&e, app(c), i)?.join("meta.json"), m.to_string().as_bytes())?; return Ok(json!({"item":i})) }
            if app(c) == "arquivos" {
                let (raiz, tit) = crate::arquivos_equipe::compartilhar(c, s(a, "id")?)?; let ped = curto(txt(a, "pedido"), 500); let pasta = c.dir.join("meus").join(&raiz).is_dir(); if !ped.is_empty() && !pasta { bail!("escolha uma pasta para receber os arquivos") }
                let mut m = json!({"app":"arquivos","tab":"arquivos","dono":e.pid,"todos":if ped.is_empty() { "editar" } else { "enviar" },"quem":{},"criado":agora(),"titulo":tit,"pasta":pasta,"pedido":ped}); define(&mut m, a)?; let i = id(); let d = pasta_item(&e, "arquivos", &i)?; save(&d.join("meta.json"), m.to_string().as_bytes())?; no_meu(&d, "membros", &e, |v| { v["desde"] = json!(agora()); Ok(()) })?;
                save(&arq_base(c, &i), json!({"tab":"arquivos","raiz":raiz,"titulo":tit,"regs":{},"cache":{}}).to_string().as_bytes())?; sinc(c, &e, &i)?; return Ok(json!({"item":i,"raiz":raiz,"link":format!("superoffice:arquivos/{i}")}))
            }
            let (sem, z) = raiz_de(c, txt(a, "tab"))?; let r = s(a, "id")?; if ligados(c).iter().any(|x| x.1["raiz"] == r) { bail!("isto já está compartilhado") }
            if app(c) == "tarefas" && r == "tarefas" { bail!("a lista Tarefas é só sua; crie outra lista para compartilhar") }
            let mut m = json!({"app":app(c),"tab":z.tab,"dono":e.pid,"todos":"editar","quem":{},"criado":agora()}); define(&mut m, a)?; let i = id();
            let raiz = quieto(c, sem, |v| { let x = ver(v, z.tab, r)?; if sim(x, "fixo") || sim(x, "fixa") || sim(x, "protegida") || x["senha"].is_object() { bail!("este item não pode ser compartilhado") } m["titulo"] = json!(curto(txt(x, z.titulo), 120)); Ok(renomeia(v, z, r)) })?;
            save(&pasta_item(&e, app(c), &i)?.join("meta.json"), m.to_string().as_bytes())?; no_meu(&pasta_item(&e, app(c), &i)?, "membros", &e, |v| { v["desde"] = json!(agora()); Ok(()) })?;
            save(&arq_base(c, &i), json!({"tab":z.tab,"raiz":raiz,"titulo":m["titulo"],"regs":{}}).to_string().as_bytes())?; sinc(c, &e, &i)?; Ok(json!({"item":i,"raiz":raiz,"link":format!("superoffice:{}/{i}", app(c))}))
        }),
        cmd("equipe_entrar", "Traz para cá um item compartilhado, pelo id ou pelo link", json!({"item":t()}), &["item"], true, |c, a| {
            let e = exige(c)?; let i = item_do_link(app(c), s(a, "item")?)?; if arq_base(c, &i).is_file() { bail!("você já está neste item") } let m = meta(&e, app(c), &i)?;
            if permissao(&m, &e.pid) == "nao" || (sim(&m, "fechado") && m["quem"].get(&e.pid).is_none() && m["dono"] != e.pid.as_str()) { bail!("você não tem acesso a este item") }
            if app(c) == "arquivos" { if permissao(&m, &e.pid) == "enviar" { bail!("este é um pedido de arquivos: use Entregar") } let d = pasta_item(&e, "arquivos", &i)?; let raiz = crate::arquivos_equipe::entrar(c, &d, &m)?; no_meu(&d, "membros", &e, |v| { v["desde"] = json!(agora()); Ok(()) })?; save(&arq_base(c, &i), json!({"tab":"arquivos","raiz":raiz,"titulo":m["titulo"],"regs":{},"cache":{}}).to_string().as_bytes())?; sinc(c, &e, &i)?; return Ok(json!({"item":i,"raiz":raiz,"tab":"arquivos"})) }
            let (sem, z) = raiz_de(c, txt(&m, "tab"))?; let d = pasta_item(&e, app(c), &i)?; let mut regs = Regs::new(); let mut x = BTreeMap::new(); let pode = |p: &str| permissao(&m, p) == "editar";
            for (p, v) in de_cada(&d.join("partes")) { if pode(&p) { if let Ok(g) = serde_json::from_value::<Regs>(v["regs"].clone()) { juntar(&mut regs, g, z, &pode, &mut x) } } }
            let raiz = regs.iter().find(|(p, g)| g.v && p.starts_with(&format!("{}/", z.tab)) && p.matches('/').count() == 1).map(|(p, _)| p[z.tab.len() + 1..].to_owned()).ok_or_else(|| anyhow!("o item ainda não chegou por inteiro; tente daqui a pouco"))?;
            levar(&d.join("anexos"), &c.dir.join("anexos"), &anexos_em(&regs))?;
            tx(c, sem, "", |v| { for t in std::iter::once(z.tab).chain(z.filhas.iter().map(|f| f.0)) { for x in plano_de(&regs, t) { if linhas(v, t).iter().any(|y| y["id"] == x["id"]) { if t == z.tab { bail!("você já tem uma cópia deste item; tire-a daqui antes de entrar") } continue } tab(v, t).push(x) } } escreve(v, z, &raiz, &regs); Ok(()) })?;
            no_meu(&d, "membros", &e, |v| { v["desde"] = json!(agora()); Ok(()) })?; save(&arq_base(c, &i), json!({"tab":z.tab,"raiz":raiz,"titulo":m["titulo"],"regs":regs}).to_string().as_bytes())?; sinc(c, &e, &i)?; Ok(json!({"item":i,"raiz":raiz,"tab":z.tab}))
        }),
        cmd("equipe_parar", "Para de compartilhar (quem compartilhou) ou sai do item (os outros). A cópia daqui fica; 'novo_link' troca o endereço e desliga o antigo", json!({"item":t(),"novo_link":b()}), &["item"], true, |c, a| {
            let e = exige(c)?; let i = s(a, "item")?; let d = pasta_item(&e, app(c), i)?; let m = meta(&e, app(c), i)?; let dono = m["dono"] == e.pid.as_str();
            if a["novo_link"] == true { if !dono { bail!("só quem compartilhou troca o link") } sinc(c, &e, i)?; let n = id(); std::fs::rename(&d, pasta_item(&e, app(c), &n)?).context("alguém está usando o item; tente de novo")?; std::fs::rename(arq_base(c, i), arq_base(c, &n))?; return Ok(json!({"item":n,"link":format!("superoffice:{}/{n}", app(c))})) }
            if arq_base(c, i).is_file() { sinc(c, &e, i)?; let _ = std::fs::remove_file(arq_base(c, i)); } if dono { std::fs::remove_file(d.join("meta.json"))? } else { let _ = std::fs::remove_file(d.join("membros").join(format!("{}.json", e.pid))); } Ok(json!({"ok":true}))
        }),
        cmd("equipe_sinc", "Troca as mudanças com a pasta da equipe agora: manda as suas e recebe as dos outros", q(), &[], false, |c, a| {
            let e = exige(c)?; let mut o = vec![]; for (i, _) in ligados(c) { if a["item"].as_str().is_none_or(|x| x == i) { match sinc(c, &e, &i) { Ok(r) => o.push(r), Err(x) => o.push(json!({"item":i,"erro":x.to_string()})) } } } Ok(json!({"mudou":o.iter().any(|x| x["mudou"] == true || x["fim"] == true),"itens":o}))
        }),
        cmd("equipe_presenca", "Diz que você está no item (e onde, com o ponto e a vista) e devolve quem mais está", json!({"item":t(),"onde":t(),"x":n(),"y":n(),"vista":{"type":"array","items":{"type":"number"}},"conduz":b(),"sair":b()}), &["item"], false, |c, a| {
            let Ok(e) = exige(c) else { return Ok(json!({"presentes":[],"fora":true})) }; let i = s(a, "item")?; let d = pasta_item(&e, app(c), i)?; let Ok(m) = meta(&e, app(c), i) else { return Ok(json!({"presentes":[],"fora":true})) }; if permissao(&m, &e.pid) == "nao" { return Ok(json!({"presentes":[],"fora":true})) }
            if a["sair"] == true { let _ = std::fs::remove_file(d.join("presenca").join(format!("{}.json", e.pid))); } else { save(&d.join("presenca").join(format!("{}.json", e.pid)), json!({"em":ms(),"onde":curto(txt(a, "onde"), 200),"x":a["x"],"y":a["y"],"vista":a["vista"],"conduz":a["conduz"]}).to_string().as_bytes())? }
            Ok(json!({"presentes":presentes(&e, &d, &pessoas(&e))}))
        }),
        cmd("equipe_conversa", "Conversa de um item compartilhado. Sem 'texto', só lê. 'responde' liga a outra fala; 'reagir' põe ou tira (vazio) um emoji; 'resolver' fecha; 'apagar' tira uma fala sua. @Nome avisa a pessoa", json!({"item":t(),"texto":t(),"alvo":t(),"responde":t(),"fala":t(),"reagir":t(),"resolver":b(),"apagar":b()}), &["item"], false, |c, a| {
            let e = exige(c)?; let i = s(a, "item")?; let m = meta(&e, app(c), i)?; if permissao(&m, &e.pid) == "nao" { bail!("você não tem acesso a este item") } let d = pasta_item(&e, app(c), i)?; let ps = pessoas(&e); let l = conversa(&e, &d, &ps); let f = a["fala"].as_str().unwrap_or("");
            if !f.is_empty() && !l.iter().any(|x| x["id"] == f) { bail!("essa fala não existe") }
            if let Some(x) = a["texto"].as_str() { let x = curto(x, 4000); if x.is_empty() { bail!("escreva algo") } if a["responde"].as_str().is_some_and(|r| !l.iter().any(|y| y["id"] == r)) { bail!("essa fala não existe") } let o = l.iter().filter_map(|y| y["ordem"].as_u64()).max().unwrap_or(0).max(ms()) + 1; no_meu(&d, "conversa", &e, |v| { tab(v, "falas").push(json!({"id":id(),"texto":x,"alvo":a["alvo"],"responde":a["responde"],"quando":agora(),"ordem":o})); Ok(()) })? }
            if let Some(r) = a["reagir"].as_str() { no_meu(&d, "conversa", &e, |v| { v["reacoes"][s(a, "fala")?] = if r.is_empty() { Value::Null } else { json!(curto(r, 8)) }; Ok(()) })? }
            if let Some(r) = a["resolver"].as_bool() { no_meu(&d, "conversa", &e, |v| { v["resolvidas"][s(a, "fala")?] = json!(r); Ok(()) })? }
            if a["apagar"] == true { no_meu(&d, "conversa", &e, |v| { let l = tab(v, "falas"); let n = l.len(); l.retain(|x| x["id"] != f); if l.len() == n { bail!("só dá para apagar o que você escreveu") } Ok(()) })? }
            Ok(json!({"falas":conversa(&e, &d, &ps),"pessoas":ps}))
        }),
        cmd("equipe_autores", "Quem criou e quem mudou por último cada registro dos itens compartilhados: {\"tabela/id\": {criou, mudou, quando}}. 'item' limita a um", q(), &[], false, |c, a| {
            let e = exige(c)?; let ps = pessoas(&e); let mut o = Map::new();
            for (i, b) in ligados(c) { if a["item"].as_str().is_some_and(|x| x != i) { continue } let g: Regs = serde_json::from_value(b["regs"].clone()).unwrap_or_default();
                for (p, g) in g.iter().filter(|x| x.0 != "@" && x.1.v) { let u = g.c.iter().filter(|(k, _)| *k != "id" && !k.starts_with("@")).map(|(_, x)| (x.1, &x.2)).max().unwrap_or((g.m.0, &g.m.1)); let cr = g.c.get("id").map_or(&g.m.1, |x| &x.2); o.insert(p.clone(), json!({"criou":nome_de(&ps, cr),"mudou":nome_de(&ps, u.1),"quando":u.0,"meu":*u.1 == e.pid})); } }
            Ok(json!(o))
        }),
        cmd("equipe_leitura", "Anota que você leu até tal parte (0 a 100) de um item; quem compartilhou vê a contagem", json!({"item":t(),"parte":n(),"abriu":b(),"respostas":{"type":"object","description":"{id do formulário: {id da pergunta: texto}}"}}), &["item"], false, |c, a| {
            let e = exige(c)?; let i = s(a, "item")?; if meta(&e, app(c), i).is_err() { return Ok(json!({"ok":false})) } no_meu(&pasta_item(&e, app(c), i)?, "leituras", &e, |v| { if a["abriu"] == true { v["vezes"] = json!(v["vezes"].as_u64().unwrap_or(0) + 1) } v["parte"] = json!(num(v, "parte", 0.).max(num(a, "parte", 0.).clamp(0., 100.))); v["ultima"] = json!(agora()); for (f, r) in a["respostas"].as_object().into_iter().flatten().take(50) { if id_ok(f) && r.is_object() && r.to_string().len() < 200_000 { v["respostas"][f] = r.clone() } } Ok(()) })?; Ok(json!({"ok":true}))
        }),
        cmd("equipe_avisos", "Marca como lidos os avisos da equipe, ou as mudanças dos outros num registro ('novas': \"tabela/id\"; vazio marca todas). 'por_ler' volta a marcar como não lido", json!({"lidos":b(),"item":t(),"novas":t(),"por_ler":b()}), &[], false, |c, a| {
            if a["lidos"] == true { let p = c.dir.join("equipe/avisos.json"); if p.is_file() { save(&p, b"[]")? } }
            if let Some(i) = a["item"].as_str() { let p = arq_base(c, safe_name(i)?); let mut v = ler_json(&p).ok_or_else(|| anyhow!("este item não está compartilhado"))?; let k = txt(a, "novas"); if a["por_ler"] == true { v["novas"][k] = json!("você") } else if k.is_empty() { v["novas"] = json!({}) } else if let Some(o) = v["novas"].as_object_mut() { o.remove(k); } save(&p, v.to_string().as_bytes())? } estado(c)
        }),
    ]
}
#[cfg(test)] mod testes {
    use super::*;
    static Z: Raiz = Raiz { tab: "planos", titulo: "nome", filhas: &[("cartoes", "plano", "planos")] };
    fn banco() -> Value { json!({"planos":[{"id":"a","nome":"Festa","baldes":[{"id":"b1","nome":"Um"},{"id":"b2","nome":"Dois"}]},{"id":"z","nome":"Outro","baldes":[]}],"cartoes":[{"id":"c1","plano":"a","nome":"Bolo"},{"id":"c9","plano":"z","nome":"Não vai"}]}) }
    fn tudo(_: &str) -> bool { true }
    #[test] fn vai_e_volta_igual() { let v = banco(); let mut r = Regs::new(); carimbar(&mut r, &foto(&v, &Z, "a"), "eu", &Z); let mut w = v.clone(); assert!(!escreve(&mut w, &Z, "a", &r)); assert_eq!(v, w); assert!(!r.keys().any(|k| k.contains("c9") || k.contains("/z"))); }
    #[test] fn dois_mudam_ao_mesmo_tempo() {
        let v = banco(); let mut a = Regs::new(); carimbar(&mut a, &foto(&v, &Z, "a"), "ana", &Z); let mut b = a.clone(); let (mut va, mut vb) = (v.clone(), v);
        va["planos"][0]["nome"] = json!("Festa da Ana"); tab(&mut va["planos"][0], "baldes").push(json!({"id":"ba","nome":"Da Ana"})); va["cartoes"][0]["feito"] = json!(true);
        vb["planos"][0]["baldes"][1]["nome"] = json!("Dois do Beto"); tab(&mut vb["planos"][0], "baldes").push(json!({"id":"bb","nome":"Do Beto"})); tab(&mut vb, "cartoes").push(json!({"id":"c2","plano":"a","nome":"Suco"})); tab(&mut vb["planos"][0], "baldes").remove(0);
        carimbar(&mut a, &foto(&va, &Z, "a"), "ana", &Z); carimbar(&mut b, &foto(&vb, &Z, "a"), "beto", &Z); let (ca, cb) = (a.clone(), b.clone()); let mut n = BTreeMap::new(); juntar(&mut a, cb, &Z, &tudo, &mut n); juntar(&mut b, ca, &Z, &tudo, &mut BTreeMap::new());
        assert!(a == b); escreve(&mut va, &Z, "a", &a); escreve(&mut vb, &Z, "a", &b); assert_eq!(va["planos"][0], vb["planos"][0]); let p = &va["planos"][0]; assert_eq!(p["nome"], "Festa da Ana"); let l: Vec<&str> = linhas(p, "baldes").iter().map(|x| txt(x, "id")).collect(); assert!(l.contains(&"ba") && l.contains(&"bb") && !l.contains(&"b1"), "{l:?}"); assert_eq!(ver(p, "baldes", "b2").unwrap()["nome"], "Dois do Beto"); assert!(linhas(&va, "cartoes").iter().any(|x| x["id"] == "c2") && va["cartoes"][0]["feito"] == true && n.contains_key("cartoes/c2")); assert!(linhas(&va, "cartoes").iter().any(|x| x["id"] == "c9"));
    }
    #[test] fn o_que_chega_e_conferido() {
        let mut r = Regs::new(); let g = |x: Value| Reg { v: true, m: (5, "mau".into()), c: [("nome".to_owned(), (x, 5, "mau".to_owned()))].into() }; let mut n = BTreeMap::new();
        let de: Regs = [("planos/a".to_owned(), g(json!("<img src=x onerror=alert(1)><b>oi</b>"))), ("contas/a".to_owned(), g(json!("x"))), ("planos/../a".to_owned(), g(json!("x"))), ("planos/b".to_owned(), Reg { v: true, m: (u64::MAX, "mau".into()), c: Default::default() })].into();
        juntar(&mut r, de.clone(), &Z, &tudo, &mut n); assert!(!r["planos/a"].c["nome"].0.as_str().unwrap().contains("onerror")); assert!(!r.contains_key("contas/a") && !r.contains_key("planos/../a") && !r["planos/b"].v); let mut s = Regs::new(); juntar(&mut s, de, &Z, &|p| p != "mau", &mut n); assert!(!s["planos/a"].v && s["planos/a"].c.is_empty());
    }
    #[test] fn citado_vai_junto() {
        static B: Raiz = Raiz { tab: "espacos", titulo: "nome", filhas: &[("paginas", "espaco", "espacos"), ("componentes", "*", "paginas")] };
        let mut v = json!({"espacos":[{"id":"e"}],"paginas":[{"id":"p","espaco":"e","blocos":[{"id":"b","comp":"k1"}]}],"componentes":[{"id":"k0"},{"id":"k1","nome":"Votos"},{"id":"k2"}]}); let mut r = Regs::new(); carimbar(&mut r, &foto(&v, &B, "e"), "ana", &B); assert!(r.contains_key("componentes/k1") && !r.contains_key("componentes/k2"));
        v["paginas"][0]["blocos"] = json!([]); carimbar(&mut r, &foto(&v, &B, "e"), "ana", &B); assert!(r["componentes/k1"].v); escreve(&mut v, &B, "e", &r); assert_eq!(linhas(&v, "componentes").len(), 3); let w = v.clone(); assert!(!escreve(&mut v, &B, "e", &r)); assert_eq!(v, w);
    }
    #[test] fn anexos_citados() { let r: Regs = [("planos/a".to_owned(), Reg { v: true, m: (1, "x".into()), c: [("t".to_owned(), (json!(["<img data-anexo=\"0123456789.png\">", {"a":"abcdef0123.mp4"}, "2024-01-01.txt"]), 1, "x".to_owned()))].into() })].into(); assert_eq!(anexos_em(&r).into_iter().collect::<Vec<_>>(), ["0123456789.png", "abcdef0123.mp4"]) }
    #[test] fn permissoes() { let m = json!({"dono":"a","todos":"ver","quem":{"b":"editar","c":"nao"}}); assert_eq!(["a", "b", "c", "d"].map(|p| permissao(&m, p)), ["editar", "editar", "nao", "ver"]); let mut v = m; v["validade"] = json!("2001-01-01"); assert_eq!(["a", "b", "d"].map(|p| permissao(&v, p)), ["editar", "nao", "nao"]); assert!(item_do_link("quadro", "superoffice:quadro/abc").is_ok() && item_do_link("quadro", "superoffice:notas/abc").is_err() && item_do_link("quadro", "../x").is_err()) }
}
