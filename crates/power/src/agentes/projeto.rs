//! O agente como pasta de arquivos YAML, um por componente, para editar em qualquer editor e guardar no Git.
//! `.superoffice/base.json` guarda como tudo estava na última vez que a pasta e o agente ficaram iguais: é o que permite saber quem mudou.
use super::*;
use std::{collections::BTreeMap, path::Path};
type Arqs = BTreeMap<String, Value>;
const PARTES: [(&str, &str, &str); 9] = [("topicos", "topicos", "topic"), ("ferramentas", "ferramentas", "tool"), ("filhos", "agentes", "agent"), ("entidades", "entidades", "entity"), ("variaveis", "variaveis", "variable"), ("habilidades", "habilidades", "skill"), ("conhecimento", "conhecimento", "knowledge"), ("grupos", "grupos", "group"), ("conjuntos", "avaliacao", "test")];
const FORA: [&str; 8] = ["casos", "comentarios", "gerido", "colecoes", "colecao", "ganchos", "servidores", "publicacao"];
/// "Troca de peça (2)" → "troca-de-peca-2"
pub fn kebab(n: &str) -> String { let s: String = norm(n).chars().map(|c| if c.is_ascii_alphanumeric() { c } else { ' ' }).collect(); let s = s.split_whitespace().collect::<Vec<_>>().join("-"); if s.is_empty() { "sem-nome".into() } else { s.chars().take(60).collect() } }
fn igualado(v: &Value) -> Result<Value> { yaml::ler(&yaml::escreve(v)) }
fn reparte(d: &Value) -> Result<Arqs> {
    let mut o = Arqs::new(); let mut m = d.clone(); if let Some(x) = m.as_object_mut() { for k in FORA { x.remove(k); } for (k, ..) in PARTES { x.remove(k); } x.retain(|_, v| !v.is_null()); } o.insert("agente.yaml".into(), igualado(&m)?);
    for (k, dir, suf) in PARTES { for x in lista(d, k) { let b = kebab(txt(x, "nome")); let n = (1..).map(|i| if i == 1 { format!("{dir}/{b}.{suf}.yaml") } else { format!("{dir}/{b}-{i}.{suf}.yaml") }).find(|n| !o.contains_key(n)).unwrap_or_default(); let mut x = x.clone(); if let Some(m) = x.as_object_mut() { m.retain(|_, v| !v.is_null()); } o.insert(n, igualado(&x)?); } } Ok(o)
}
fn junta(m: &Arqs, d: &Value) -> Result<Value> {
    let mut o = m.get("agente.yaml").cloned().ok_or_else(|| anyhow!("falta o arquivo agente.yaml"))?; if !o.is_object() { bail!("agente.yaml não descreve um agente") } for k in FORA { if !d[k].is_null() { o[k] = d[k].clone() } } o["id"] = d["id"].clone();
    for (k, dir, suf) in PARTES { let p = format!("{dir}/"); let fim = format!(".{suf}.yaml"); let mut l = vec![]; for (n, v) in m.iter().filter(|(n, _)| n.starts_with(&p) && n.ends_with(&fim)) { if txt(v, "nome").trim().is_empty() { bail!("{n}: falta o nome") } let mut v = v.clone(); if k == "topicos" { v = faz_topico(&v, false).map_err(|e| anyhow!("{n}: {e:#}"))? } else if txt(&v, "id").is_empty() && !["entidades", "variaveis"].contains(&k) { v["id"] = json!(novo_id(&k[..1])) } if l.iter().any(|x: &Value| norm(txt(x, "nome")) == norm(txt(&v, "nome"))) { bail!("{n}: já existe outro componente chamado '{}'", txt(&v, "nome")) } l.push(v) } let velho: Vec<&Value> = lista(d, k).iter().collect(); l.sort_by_key(|x| velho.iter().position(|v| v["id"] == x["id"] && norm(txt(v, "nome")) == norm(txt(x, "nome"))).unwrap_or(usize::MAX)); if k == "topicos" { numera(&mut l) } o[k] = json!(l) } Ok(o)
}
fn pasta(a: &Value) -> Result<PathBuf> { let p = PathBuf::from(s(a, "pasta")?.trim().trim_matches('"')); if !p.is_absolute() { bail!("escreva o caminho completo da pasta") } Ok(p) }
fn da_pasta(p: &Path) -> Result<Arqs> {
    let mut o = Arqs::new(); let mut le = |rel: String, q: &Path| -> Result<()> { if std::fs::metadata(q)?.len() > 4 << 20 { bail!("{rel} passa de 4 MB") } let t = std::fs::read_to_string(q).map_err(|_| anyhow!("{rel} não é texto UTF-8"))?; o.insert(rel.clone(), yaml::ler(&t).map_err(|e| anyhow!("{rel}: {e:#}"))?); Ok(()) };
    let r = p.join("agente.yaml"); if r.is_file() { le("agente.yaml".into(), &r)? } for (_, dir, suf) in PARTES { let fim = format!(".{suf}.yaml"); let mut ns: Vec<PathBuf> = std::fs::read_dir(p.join(dir)).into_iter().flatten().flatten().map(|e| e.path()).filter(|q| q.is_file()).collect(); ns.sort(); if ns.len() > 2000 { bail!("a pasta '{dir}' tem arquivos demais") } for q in ns { let n = q.file_name().and_then(|n| n.to_str()).unwrap_or("").to_owned(); if n.ends_with(&fim) { le(format!("{dir}/{n}"), &q)? } } } Ok(o)
}
fn base(p: &Path) -> Arqs { std::fs::read(p.join(".superoffice/base.json")).ok().and_then(|b| serde_json::from_slice::<Value>(&b).ok()).and_then(|v| v["arquivos"].as_object().map(|m| m.iter().map(|(k, v)| (k.clone(), v.clone())).collect())).unwrap_or_default() }
fn grava(p: &Path, m: &Arqs, antes: &Arqs, n: &str, c: &Ctx, d: &Value) -> Result<()> {
    for (k, v) in m { if antes.get(k) != Some(v) { save(&p.join(k), yaml::escreve(v).as_bytes())? } } /* só sai o que este app conhecia; arquivo de outra origem fica */ for k in antes.keys().filter(|k| !m.contains_key(*k)) { let _ = std::fs::remove_file(p.join(k)); }
    save(&p.join(".superoffice/conhecimento.json"), saberes(c, d)?.to_string().as_bytes())?; save(&p.join(".superoffice/base.json"), json!({"formato": "superoffice-projeto", "versao": 1, "agente": n, "quando": agora(), "arquivos": m}).to_string().as_bytes())
}
fn compara(b: &Arqs, f: &Arqs, a: &Arqs) -> Vec<(String, &'static str)> {
    let mut ns: Vec<&String> = b.keys().chain(f.keys()).chain(a.keys()).collect(); ns.sort(); ns.dedup(); ns.into_iter().filter_map(|n| { let (x, y, z) = (b.get(n), f.get(n), a.get(n)); if y == z { return None } let e = if z == x { match (x, y) { (None, _) => "novo_na_pasta", (_, None) => "apagado_na_pasta", _ => "mudou_na_pasta" } } else if y == x { match (x, z) { (None, _) => "novo_no_agente", (_, None) => "apagado_no_agente", _ => "mudou_no_agente" } } else { "conflito" }; Some((n.clone(), e)) }).collect()
}
/// Cria a pasta do projeto, ou diz o que mudou de cada lado.
pub fn situacao(c: &Ctx, a: &Value) -> Result<Value> {
    let n = ag(a)?; let p = pasta(a)?; let d = Loja::new(c).ler(n)?; if !p.join(".superoffice/base.json").exists() { return Ok(json!({"nova": true, "mudancas": []})) } let (b, f, g) = (base(&p), da_pasta(&p)?, reparte(&d)?); let l = compara(&b, &f, &g); Ok(json!({"nova": false, "mudancas": l.iter().map(|(k, e)| { let mut o = json!({"arquivo": k, "estado": e}); if *e == "conflito" { o["pasta"] = json!(f.get(k).map(yaml::escreve)); o["agente"] = json!(g.get(k).map(yaml::escreve)) } o }).collect::<Vec<_>>()}))
}
/// Deixa a pasta e o agente iguais. Cada conflito precisa de uma escolha: 'pasta' ou 'agente'.
pub fn sincronizar(c: &Ctx, a: &Value) -> Result<Value> {
    let n = ag(a)?.to_owned(); let p = pasta(a)?; let d = Loja::new(c).ler(&n)?; if d["gerido"].is_object() { bail!("este agente veio de um pacote gerido. Duplique antes de levar para uma pasta") } let g = reparte(&d)?;
    if !p.join(".superoffice/base.json").exists() { if p.exists() && std::fs::read_dir(&p)?.next().is_some() { bail!("a pasta já tem outros arquivos. Escolha uma pasta vazia") } grava(&p, &g, &Arqs::new(), &n, c, &d)?; save(&p.join(".gitignore"), b".superoffice/\n")?; return Ok(json!({"nova": true, "arquivos": g.len()})) }
    let (b, f) = (base(&p), da_pasta(&p)?); let l = compara(&b, &f, &g); let mut m = g.clone(); let mut falta = vec![]; for (k, e) in &l { let da = match *e { "conflito" => match txt(&a["conflitos"], k) { "pasta" => true, "agente" => false, _ => { falta.push(k.clone()); continue } }, e => e.ends_with("na_pasta") }; if da { match f.get(k) { Some(v) => { m.insert(k.clone(), v.clone()); } None => { m.remove(k); } } } } if !falta.is_empty() { bail!("escolha qual versão fica em: {}", falta.join(", ")) }
    let vem = l.iter().filter(|x| m.get(&x.0) != g.get(&x.0)).count(); let vai = l.iter().filter(|x| m.get(&x.0) != f.get(&x.0)).count(); let novo = if vem > 0 { let x = junta(&m, &d)?; edita(c, &json!({"agente": n}), |d| { *d = x.clone(); Ok(()) })?; x } else { d }; /* os nomes saem do conteúdo: um componente renomeado troca de arquivo */ let fim = reparte(&novo)?; grava(&p, &fim, &f, &n, c, &novo)?; Ok(json!({"nova": false, "do_agente": vai, "da_pasta": vem, "problemas": problemas(c, &novo)}))
}
/// Cria um agente a partir de uma pasta de projeto.
pub fn abrir(c: &Ctx, a: &Value) -> Result<Value> {
    let p = pasta(a)?; let f = da_pasta(&p)?; let d = junta(&f, &json!({}))?; let k: Value = std::fs::read(p.join(".superoffice/conhecimento.json")).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or(json!({})); let b: Value = std::fs::read(p.join(".superoffice/base.json")).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default(); let nome = if txt(&b, "agente").is_empty() { p.file_name().and_then(|n| n.to_str()).unwrap_or("Agente").to_owned() } else { txt(&b, "agente").to_owned() };
    let x = monta(c, &json!({"agente": d, "saber": k}), false)?; let lj = Loja::new(c); let n = lj.livre(&so_core::safe_name(&nome).map(|x| x.to_string()).unwrap_or_else(|_| "Agente da pasta".into())); lj.criar(&n, &x)?; pacotes::novo(c, &n); Ok(json!({"nome": n, "problemas": problemas(c, &x)}))
}

#[cfg(test)]
mod t {
    use super::{super::testes::*, *};
    #[test]
    fn pasta_vai_volta_e_resolve_conflito() {
        let ag = |mut x: Value| { x["agente"] = json!("Loja"); x }; let k = Cena::com(json!({"instrucoes": "Linha um\nlinha: dois # não é comentário", "topicos": [top("Troca de peça", "trocar a peça", json!([msg("Oi: {Sistema.Agente}")])), top("Preço", "ver preço", json!([msg("R$ 10")]))]})); entidade_salvar(&k.c, &ag(json!({"nome": "Cor2", "tipo": "lista", "itens": [{"valor": "Azul"}]}))).unwrap(); let p = k.c.dir.join("projeto"); let ps = p.to_str().unwrap().to_owned(); let x = |mut v: Value| { v["pasta"] = json!(ps); v["agente"] = json!("Loja"); v };
        let r = sincronizar(&k.c, &x(json!({}))).unwrap(); assert_eq!(r["nova"], true); let tp = p.join("topicos/troca-de-peca.topic.yaml"); assert!(tp.exists() && p.join("entidades/cor2.entity.yaml").exists() && p.join("agente.yaml").exists()); assert_eq!(situacao(&k.c, &x(json!({}))).unwrap()["mudancas"].as_array().unwrap().len(), 0, "ida e volta sem diferença");
        // cada lado muda um arquivo
        let t = std::fs::read_to_string(&tp).unwrap().replace("Oi: ", "Olá: "); std::fs::write(&tp, t).unwrap(); let pr = |k: &Cena| { let d = Loja::new(&k.c).ler("Loja").unwrap(); topico(&d, "Preço").unwrap().clone() }; let n = pr(&k)["nos"][0]["id"].clone(); no_alterar(&k.c, &ag(json!({"topico": "Preço", "id": n, "params": {"texto": "R$ 20"}}))).unwrap(); let e = situacao(&k.c, &x(json!({}))).unwrap().to_string(); assert!(e.contains("mudou_na_pasta") && e.contains("mudou_no_agente"), "{e}");
        let r = sincronizar(&k.c, &x(json!({}))).unwrap(); assert_eq!((r["da_pasta"].as_u64(), r["do_agente"].as_u64()), (Some(1), Some(1)), "{r}"); assert_eq!(novo_diz(&k, "trocar a peça"), "Olá: Loja"); assert!(std::fs::read_to_string(p.join("topicos/preco.topic.yaml")).unwrap().contains("R$ 20"));
        // os dois mudam o mesmo
        let q = p.join("topicos/preco.topic.yaml"); let t = std::fs::read_to_string(&q).unwrap().replace("R$ 20", "R$ 30"); std::fs::write(&q, t).unwrap(); no_alterar(&k.c, &ag(json!({"topico": "Preço", "id": n, "params": {"texto": "R$ 40"}}))).unwrap(); let e = situacao(&k.c, &x(json!({}))).unwrap(); assert_eq!(e["mudancas"][0]["estado"], "conflito"); assert!(txt(&e["mudancas"][0], "pasta").contains("30") && txt(&e["mudancas"][0], "agente").contains("40")); assert!(sincronizar(&k.c, &x(json!({}))).unwrap_err().to_string().contains("preco")); sincronizar(&k.c, &x(json!({"conflitos": {"topicos/preco.topic.yaml": "pasta"}}))).unwrap(); assert_eq!(novo_diz(&k, "ver preço"), "R$ 30");
        // arquivo novo, apagado, quebrado; e agente novo a partir da pasta
        std::fs::write(p.join("topicos/novo.topic.yaml"), "nome: Novo\ngatilho:\n  tipo: frases\n  frases:\n    - coisa nova\nnos:\n  - tipo: mensagem\n    params:\n      texto: Chegou\n").unwrap(); std::fs::remove_file(&tp).unwrap(); sincronizar(&k.c, &x(json!({}))).unwrap(); let d = Loja::new(&k.c).ler("Loja").unwrap(); assert!(topico(&d, "Troca de peça").is_none() && novo_diz(&k, "coisa nova") == "Chegou");
        std::fs::write(p.join("topicos/ruim.topic.yaml"), "nome: Ruim\nnos:\n  - tipo: naoexiste\n").unwrap(); let e = format!("{:#}", sincronizar(&k.c, &x(json!({}))).unwrap_err()); assert!(e.contains("ruim.topic.yaml"), "{e}"); std::fs::remove_file(p.join("topicos/ruim.topic.yaml")).unwrap(); let r = abrir(&k.c, &json!({"pasta": ps})).unwrap(); let d = Loja::new(&k.c).ler(txt(&r, "nome")).unwrap(); assert!(txt(&d, "instrucoes") == "Linha um\nlinha: dois # não é comentário" && topico(&d, "Novo").is_some() && lista(&d, "entidades").len() == 1); assert!(sincronizar(&k.c, &json!({"agente": "Loja", "pasta": "relativa"})).is_err()); fim(&k.c);
    }
    fn novo_diz(k: &Cena, m: &str) -> String { let r = iniciar(&k.c, &json!({"agente": "Loja"})).unwrap(); textos_de(&conversar(&k.c, &json!({"agente": "Loja", "conversa": r["conversa"], "mensagem": m})).unwrap()) }
}
