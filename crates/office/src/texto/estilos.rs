//! Estilos, listas e propriedades resolvidas (a mesma regra vale para .docx, PDF e tela).
use crate::comum::{b, lista, n, t};
use serde_json::{json, Map, Value};

pub fn padrao() -> Value {
    let tit = |nome: &str, niv: u8, tam: f64, antes: f64| json!({"nome":nome,"base":"Normal","prox":"Normal","niv":niv,"c":{"fonte":"Calibri Light","tam":tam,"cor":if niv > 2 {"#1F3763"} else {"#2F5496"}},"p":{"antes":antes,"depois":4,"manter":true}});
    let oculto = |mut e: Value| { e["galeria"] = json!(false); e };
    json!({
        "Normal":{"nome":"Normal","c":{"fonte":"Calibri","tam":11},"p":{"depois":8,"linha":1.08}},
        "SemEspacamento":{"nome":"Sem Espaçamento","base":"Normal","c":{},"p":{"depois":0,"linha":1}},
        "Titulo1":tit("Título 1",1,16.,12.),"Titulo2":tit("Título 2",2,13.,10.),"Titulo3":tit("Título 3",3,12.,8.),"Titulo4":tit("Título 4",4,11.,6.),
        "Titulo":{"nome":"Título","base":"Normal","prox":"Normal","c":{"fonte":"Calibri Light","tam":28,"esp":-0.5},"p":{"depois":4,"linha":1}},
        "Subtitulo":{"nome":"Subtítulo","base":"Normal","prox":"Normal","c":{"cor":"#5A5A5A","esp":0.75},"p":{}},
        "Citacao":{"nome":"Citação","base":"Normal","prox":"Normal","c":{"ita":true,"cor":"#404040"},"p":{"alin":"centro","antes":10,"recE":43,"recD":43}},
        "CitacaoIntensa":{"nome":"Citação Intensa","base":"Normal","prox":"Normal","c":{"ita":true,"cor":"#2F5496"},"p":{"alin":"centro","antes":18,"depois":18,"recE":43,"recD":43,"borda":"cimabaixo"}},
        "Legenda":{"nome":"Legenda","base":"Normal","prox":"Normal","c":{"ita":true,"tam":9,"cor":"#44546A"},"p":{"depois":10,"linha":1}},
        "Titulo5":oculto(tit("Título 5",5,11.,2.)),"Titulo6":oculto(tit("Título 6",6,11.,2.)),"Titulo7":oculto(tit("Título 7",7,11.,2.)),"Titulo8":oculto(tit("Título 8",8,10.5,2.)),"Titulo9":oculto(tit("Título 9",9,10.5,2.)),
        "ParagrafoLista":{"nome":"Parágrafo da Lista","base":"Normal","galeria":false,"c":{},"p":{"recE":36,"contexto":true}},
        "Forte":{"tipo":"car","nome":"Forte","c":{"neg":true}},"Enfase":{"tipo":"car","nome":"Ênfase","c":{"ita":true}},
        "EnfaseSutil":{"tipo":"car","nome":"Ênfase Sutil","galeria":false,"c":{"ita":true,"cor":"#404040"}},"EnfaseIntensa":{"tipo":"car","nome":"Ênfase Intensa","galeria":false,"c":{"ita":true,"cor":"#4472C4"}},
        "ReferenciaSutil":{"tipo":"car","nome":"Referência Sutil","galeria":false,"c":{"versal":true,"cor":"#5A5A5A"}},"ReferenciaIntensa":{"tipo":"car","nome":"Referência Intensa","galeria":false,"c":{"neg":true,"versal":true,"cor":"#4472C4","esp":0.25}},
        "TituloLivro":{"tipo":"car","nome":"Título do Livro","galeria":false,"c":{"neg":true,"ita":true,"esp":0.25}},
        "Codigo":{"nome":"Código","base":"Normal","c":{"fonte":"Consolas","tam":10},"p":{"depois":0,"linha":1,"fundo":"#F2F2F2"}},
        "Cabecalho":{"nome":"Cabeçalho","base":"Normal","c":{},"p":{"depois":0,"linha":1}},
        "Rodape":{"nome":"Rodapé","base":"Normal","c":{},"p":{"depois":0,"linha":1}}
    })
}
pub fn doc_vazio() -> Value {
    json!({"type":"doc","attrs":{"pagina":{"l":595.3,"a":841.9,"ms":70.85,"mi":70.85,"me":85.05,"md":85.05},"estilos":padrao(),"cab":{},"rod":{},"comentarios":[],"props":{"titulo":"","autor":"","assunto":""},"marca":null,"corPagina":null,"bordaPagina":null,"primeira":false,"pares":false,"controlar":false,"fontes":[]},
        "content":[{"type":"paragraph","attrs":{"estilo":"Normal"}}]})
}
/// Junta a cadeia de estilos (base -> derivado) da parte "c" ou "p".
pub fn cadeia(est: &Value, id: &str, parte: &str) -> Map<String, Value> {
    let (mut ids, mut at) = (vec![], id.to_owned());
    while ids.len() < 12 && est[&at].is_object() && !ids.contains(&at) { let b = t(&est[&at], "base").to_owned(); ids.push(at); at = b }
    let mut m = Map::new();
    for i in ids.iter().rev() { if let Some(o) = est[i][parte].as_object() { for (k, v) in o { if !v.is_null() { m.insert(k.clone(), v.clone()); } } } }
    m
}
/// Parte de caractere de um estilo usado em parte do parágrafo (estilo vinculado): sem o que vem do Normal.
pub fn cadeia_car(est: &Value, id: &str) -> Map<String, Value> { let mut m = cadeia(est, id, "c"); if est[id]["tipo"] != "car" { let base = cadeia(est, "Normal", "c"); m.retain(|k, v| base.get(k) != Some(v)); } m }
/// Estilo que serve a trechos: de caractere ou vinculado.
pub fn serve_car(e: &Value) -> bool { e["tipo"] == "car" || e["vinc"] == true || (e["vinc"].is_null() && e["tipo"].is_null() && (e["niv"].as_u64().unwrap_or(0) > 0 || matches!(t(e, "nome"), "Título" | "Subtítulo" | "Citação" | "Citação Intensa"))) }
pub const PROPS_P: &[&str] = &["alin", "antes", "depois", "linha", "recE", "recD", "rec1", "manter", "juntas", "quebraAntes", "fundo", "borda", "exata", "tabs", "bordas", "padrao", "contexto", "viuvas", "semNum", "semHif", "minima", "topico", "recolhido", "separa"];
/// Lista do parágrafo e o nível: a do próprio parágrafo ou, na falta, a do estilo (`lista:false` desliga).
pub fn lista_de<'a>(est: &'a Value, a: &'a Value) -> Option<(&'a Value, usize)> {
    if a["lista"].is_object() { return Some((&a["lista"], (n(a, "nivel").unwrap_or(0.) as usize).min(8))) } if a["lista"] == false { return None }
    let mut id = a["estilo"].as_str().unwrap_or("Normal"); for _ in 0..12 { let e = &est[id]; if e["lista"].is_object() { return Some((&e["lista"], (n(&e["lista"], "nv").unwrap_or(0.) as usize).min(8))) } if e["lista"] == false { return None } match e["base"].as_str() { Some(b) if b != id => id = b, _ => return None } } None
}
/// (recuo à esquerda, recuo da primeira linha) do nível de uma lista.
pub fn recuo_lista(l: &Value, nv: usize) -> (f64, f64) { let d = &l["n"][nv]; (n(d, "re").unwrap_or(36. * (nv as f64 + 1.)), -n(d, "de").unwrap_or(18.)) }
/// Propriedades finais do parágrafo: estilo + ajustes diretos + recuo da lista.
pub fn par(est: &Value, attrs: &Value) -> Value {
    let id = attrs["estilo"].as_str().unwrap_or("Normal");
    let mut m = cadeia(est, id, "p");
    if let Some((l, nv)) = lista_de(est, attrs) { let (e, p) = recuo_lista(l, nv); m.insert("recE".into(), json!(e)); m.insert("rec1".into(), json!(p)); }
    for k in PROPS_P { if !attrs[*k].is_null() { m.insert((*k).into(), attrs[*k].clone()); } }
    if attrs["borda"].is_string() && attrs["bordas"].is_null() { m.remove("bordas"); }
    Value::Object(m)
}
/// Propriedades finais do caractere: estilo + marcas.
pub fn car(est: &Value, estilo: &str, marcas: &Value) -> Value {
    // "base" é o estilo do parágrafo que veio depois de um separador de estilos.
    let estilo = lista(marcas).iter().find(|k| t(k, "type") == "base").map(|k| t(&k["attrs"], "id")).unwrap_or(estilo); let mut m = cadeia(est, estilo, "c");
    // Estilo de caractere vem antes: a formatação direta ganha dele.
    for k in lista(marcas) { if t(k, "type") == "estc" { let id = t(&k["attrs"], "id"); m.extend(cadeia_car(est, id)); m.insert("estc".into(), json!(id)); } }
    for k in lista(marcas) {
        let a = &k["attrs"];
        match t(k, "type") {
            "neg" => { m.insert("neg".into(), json!(a["v"] != false)); } "ita" => { m.insert("ita".into(), json!(a["v"] != false)); }
            "sub" => { m.insert("sub".into(), a["t"].as_str().map(|x| json!(x)).unwrap_or(json!("single"))); if a["c"].is_string() { m.insert("subcor".into(), a["c"].clone()); } }
            "dtac" => { m.insert("dtac".into(), json!(true)); } "oculto" => { m.insert("oculto".into(), json!(true)); }
            x @ ("escala" | "posi" | "kern") => { m.insert(x.into(), a["v"].clone()); } x @ ("efe" | "ot") => { m.insert(x.into(), a["o"].clone()); } "bordac" => { m.insert("bordac".into(), a.clone()); } "idioma" => { m.insert("idioma".into(), a["l"].clone()); }
            "tac" => { m.insert("tac".into(), json!(true)); } "sobr" => { m.insert("pos".into(), json!("sobr")); } "subs" => { m.insert("pos".into(), json!("subs")); }
            "versal" => { m.insert("versal".into(), json!(true)); } "maiusc" => { m.insert("maiusc".into(), json!(true)); }
            "fonte" => { m.insert("fonte".into(), a["f"].clone()); } "tam" => { m.insert("tam".into(), a["v"].clone()); }
            "cor" => { m.insert("cor".into(), a["c"].clone()); } "realce" => { m.insert("realce".into(), a["c"].clone()); } "esp" => { m.insert("esp".into(), a["v"].clone()); }
            "link" => { m.insert("href".into(), a["href"].clone()); if m.get("cor").is_none() || estilo == "Normal" { m.insert("cor".into(), json!("#0563C1")); m.entry("sub").or_insert(json!("single")); } }
            "ins" => { m.insert("ins".into(), json!(true)); } "del" => { m.insert("del".into(), json!(true)); }
            _ => {}
        }
    }
    Value::Object(m)
}
/// (numFmt do Word, texto do nível, fonte)
pub fn nivel_def(fmt: &str, nv: usize) -> (&'static str, String) {
    let p = format!("%{}", nv + 1);
    match fmt {
        "numero" => { let f = ["decimal", "lowerLetter", "lowerRoman"][nv % 3]; (f, p + ".") }
        "parenteses" => (["decimal", "lowerLetter", "lowerRoman"][nv % 3], p + ")"),
        "letra" => ("lowerLetter", p + ")"), "letraM" => ("upperLetter", p + "."), "romano" => ("upperRoman", p + "."),
        "multi" => ("decimal", (0..=nv).map(|i| format!("%{}.", i + 1)).collect::<String>().trim_end_matches('.').to_owned() + if nv == 0 { "." } else { "" }),
        "traco" => ("bullet", "–".into()), "check" => ("bullet", "☐".into()), "seta" => ("bullet", "➤".into()),
        _ => ("bullet", ["•", "◦", "▪"][nv % 3].into()),
    }
}
pub fn numero(f: &str, v: usize) -> String {
    match f {
        "lowerLetter" | "upperLetter" => { let (mut v, mut s) = (v, String::new()); while v > 0 { s.insert(0, (b'a' + ((v - 1) % 26) as u8) as char); v = (v - 1) / 26 } if f == "upperLetter" { s.to_uppercase() } else { s } }
        "lowerRoman" | "upperRoman" => { let (mut v, mut s) = (v, String::new()); for (k, r) in [(1000, "m"), (900, "cm"), (500, "d"), (400, "cd"), (100, "c"), (90, "xc"), (50, "l"), (40, "xl"), (10, "x"), (9, "ix"), (5, "v"), (4, "iv"), (1, "i")] { while v >= k { s.push_str(r); v -= k } } if f == "upperRoman" { s.to_uppercase() } else { s } }
        "ordinal" => format!("{v}º"), "decimalZero" => format!("{v:02}"), "none" => String::new(), "cardinalText" => extenso(v), "ordinalText" => ordinal(v),
        _ => v.to_string(),
    }
}
/// 21 -> vinte e um (até bilhões).
pub fn extenso(v: usize) -> String {
    const U: [&str; 20] = ["zero", "um", "dois", "três", "quatro", "cinco", "seis", "sete", "oito", "nove", "dez", "onze", "doze", "treze", "quatorze", "quinze", "dezesseis", "dezessete", "dezoito", "dezenove"];
    const D: [&str; 10] = ["", "", "vinte", "trinta", "quarenta", "cinquenta", "sessenta", "setenta", "oitenta", "noventa"]; const C: [&str; 10] = ["", "cento", "duzentos", "trezentos", "quatrocentos", "quinhentos", "seiscentos", "setecentos", "oitocentos", "novecentos"];
    match v { 0..=19 => U[v].into(), 20..=99 => if v % 10 == 0 { D[v / 10].into() } else { format!("{} e {}", D[v / 10], U[v % 10]) }, 100 => "cem".into(), 101..=999 => if v % 100 == 0 { C[v / 100].into() } else { format!("{} e {}", C[v / 100], extenso(v % 100)) },
        1000..=999_999 => { let (m, r) = (v / 1000, v % 1000); let p = if m == 1 { "mil".to_owned() } else { format!("{} mil", extenso(m)) }; if r == 0 { p } else if r < 100 || r % 100 == 0 { format!("{p} e {}", extenso(r)) } else { format!("{p} {}", extenso(r)) } }
        _ => { let (d, um, mais) = if v < 1_000_000_000 { (1_000_000, "milhão", "milhões") } else { (1_000_000_000, "bilhão", "bilhões") }; let (a, r) = (v / d, v % d); let p = format!("{} {}", extenso(a), if a == 1 { um } else { mais }); if r == 0 { p } else if r < 100 || r < 1000 && r % 100 == 0 { format!("{p} e {}", extenso(r)) } else { format!("{p}, {}", extenso(r)) } } }
}
/// 21 -> vigésimo primeiro (até 999).
pub fn ordinal(v: usize) -> String {
    const U: [&str; 10] = ["", "primeiro", "segundo", "terceiro", "quarto", "quinto", "sexto", "sétimo", "oitavo", "nono"]; const D: [&str; 10] = ["", "décimo", "vigésimo", "trigésimo", "quadragésimo", "quinquagésimo", "sexagésimo", "septuagésimo", "octogésimo", "nonagésimo"]; const C: [&str; 10] = ["", "centésimo", "ducentésimo", "trecentésimo", "quadringentésimo", "quingentésimo", "sexcentésimo", "septingentésimo", "octingentésimo", "nongentésimo"];
    if v == 0 || v > 999 { return format!("{v}º") } [C[v / 100], D[v / 10 % 10], U[v % 10]].iter().filter(|x| !x.is_empty()).copied().collect::<Vec<_>>().join(" ")
}
/// Definição do nível: a própria da lista (campo `n`) ou a do formato pronto.
pub fn nivel_l(l: &Value, nv: usize) -> (String, String) { let d = &l["n"][nv]; if d.is_object() { (d["f"].as_str().unwrap_or("decimal").to_owned(), t(d, "t").to_owned()) } else { let f = t(l, "fmt"); let (a, b) = nivel_def(if f == "def" { "numero" } else { f }, nv); (a.to_owned(), b) } }
/// Contadores de lista: chame em ordem, um parágrafo de cada vez.
#[derive(Default, Clone)]
pub struct Contador(std::collections::HashMap<String, Vec<usize>>);
impl Contador {
    pub fn marcador(&mut self, est: &Value, a: &Value) -> Option<String> {
        let (l, nv) = lista_de(est, a)?; let fmt = t(l, "fmt"); let base = |i: usize| n(&l["n"][i], "ini").or(if i == 0 { n(l, "ini") } else { None }).unwrap_or(1.).max(0.) as usize;
        let c = self.0.entry(l["id"].to_string()).or_insert_with(|| vec![usize::MAX; 9]);
        c[nv] = if c[nv] == usize::MAX { base(nv) } else { c[nv] + 1 }; for x in &mut c[nv + 1..] { *x = usize::MAX }
        let (f, mut tx) = nivel_l(l, nv);
        if f == "bullet" { return Some(if fmt == "check" && b(a, "feito") { "☑".into() } else { tx }) }
        for i in 0..=nv { let fi = nivel_l(l, i).0; tx = tx.replace(&format!("%{}", i + 1), &numero(&fi, if c[i] == usize::MAX { base(i) } else { c[i] })); }
        Some(tx)
    }
}
/// Nível de título (1..9) do parágrafo, ou 0.
pub fn nivel_titulo(est: &Value, a: &Value) -> usize { if let Some(v) = n(a, "topico") { return v as usize } est[a["estilo"].as_str().unwrap_or("Normal")]["niv"].as_u64().unwrap_or(0) as usize }

/// Separa a letra capitular do resto do parágrafo: a letra leva junto a pontuação colada nela.
pub fn tira_letra(v: &[Value]) -> Option<(Value, Vec<Value>)> {
    let i = v.iter().position(|k| t(k, "type") != "indicador")?; let k = &v[i]; if t(k, "type") != "text" { return None }
    let s: Vec<char> = t(k, "text").chars().collect(); let po = |c: &char| !c.is_alphanumeric() && !c.is_whitespace(); let a = s.iter().take_while(|c| po(c)).count(); if s.get(a).is_none_or(|c| c.is_whitespace()) { return None }
    let f = a + 1; let mut letra = k.clone(); letra["text"] = json!(s[..f].iter().collect::<String>()); let mut r = v.to_vec(); if f == s.len() { r.remove(i); } else { r[i]["text"] = json!(s[f..].iter().collect::<String>()) } Some((letra, r))
}
/// Letra do texto que acompanha a capitular (a que dá a altura das linhas).
pub fn corpo_capit(est: &Value, estilo: &str, resto: &[Value]) -> Value { car(est, estilo, resto.iter().find(|k| t(k, "type") == "text").map(|k| &k["marks"]).unwrap_or(&Value::Null)) }
