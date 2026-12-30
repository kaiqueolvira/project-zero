//! Folhas mestras: a página de anotações e a de folhetos, com fundo, espaços (cabeçalho, data, rodapé, número, slide, anotações) e objetos livres.
use super::{b, lista, n, t}; use crate::cena::desenho::Cena; use serde_json::{json, Value};

/// Folha padrão, igual à do PowerPoint: retrato de 7,5 × 10 pol.
pub fn padrao(qual: &str) -> Value {
    let ph = |id: &str, nome: &str, tp: &str, idx: u32, cx: [f64; 4], v: &str, al: &str, r: Value| json!({"id":id,"nome":nome,"tipo":"texto","ph":{"tipo":tp,"idx":idx},"x":cx[0],"y":cx[1],"w":cx[2],"h":cx[3],"texto":{"v":v,"ps":[{"al":al,"rs":[r]}]}});
    let r = |s: &str| json!({"t":s,"tam":12}); let f = |id: &str, nome: &str, tp: &str, idx, cx, v, al, q: Value| { let mut o = ph(id, nome, tp, idx, cx, v, al, q); if al.is_empty() { o["texto"]["ps"][0].as_object_mut().unwrap().remove("al"); } o };
    let mut v = vec![f("c1", "Cabeçalho", "cab", 0, [0., 0., 234., 36.], "t", "", r("Cabeçalho")), f("c2", "Data", "data", 1, [306., 0., 234., 36.], "t", "r", json!({"t":"‹data›","campo":"data","tam":12}))];
    if qual == "notas" { v.push(json!({"id":"c3","nome":"Slide","tipo":"forma","geo":"rect","ph":{"tipo":"slide","idx":2},"x":54.,"y":90.,"w":432.,"h":243.,"fundo":{"t":"nao"},"linha":{"c":"#000000","l":1.}})); v.push(f("c4", "Anotações", "notas", 3, [54., 346.5, 432., 283.5], "t", "", r("Clique para editar o texto das anotações"))) }
    v.push(f("c5", "Rodapé", "rodape", 4, [0., 684., 234., 36.], "b", "", r("Rodapé"))); v.push(f("c6", "Número da página", "num", 5, [306., 684., 234., 36.], "b", "r", json!({"t":"‹nº›","campo":"num","tam":12}))); json!({"w":540.,"h":720.,"objs":v})
}
/// A folha guardada na apresentação, se houver.
pub fn de<'a>(d: &'a Value, qual: &str) -> Option<&'a Value> { Some(&d["folhas"][qual]).filter(|f| f["objs"].is_array()) }
pub fn tam(f: &Value) -> (f64, f64) { (n(f, "w").unwrap_or(540.), n(f, "h").unwrap_or(720.)) }
/// Retângulo e tamanho de letra de um espaço da folha.
pub fn espaco(f: &Value, tp: &str) -> Option<([f64; 4], f64)> { let o = lista(&f["objs"]).iter().find(|o| t(&o["ph"], "tipo") == tp)?; let g = |k| n(o, k).unwrap_or(0.); let r = &o["texto"]["ps"][0]; Some(([g("x"), g("y"), g("w"), g("h")], n(&r["rs"][0], "tam").or(n(r, "tam")).unwrap_or(12.))) }
/// Fundo, objetos livres e os espaços que têm o que mostrar. `op`: cab, data, rodape (textos) e num.
pub fn quadro(d: &Value, f: &Value, num: usize, cab: &str, data: &str, rodape: &str, com_num: bool) -> String {
    static NADA: Value = Value::Null; let (w, h) = tam(f); let mut c: Cena = super::cena_de(d, &NADA, &format!("q{num}_"), num); if !data.is_empty() { c.campos.insert("data".into(), data.to_string()); }
    let v: Vec<Value> = lista(&f["objs"]).iter().filter_map(|o| { let mut o = o.clone(); let texto = match t(&o["ph"], "tipo") { "" => return Some(o), "cab" => cab, "rodape" => rodape, "data" => data, "num" if com_num => return Some(o), _ => return None }; if texto.is_empty() { return None } let r = &mut o["texto"]["ps"][0]["rs"]; let mut q = r[0].clone(); if !q.is_object() { q = json!({}) } q["t"] = json!(texto); q.as_object_mut().unwrap().remove("campo"); *r = json!([q]); Some(o) }).collect();
    let fundo = if f["fundo"].is_null() || t(&f["fundo"], "t") == "nao" { String::new() } else { super::fundo_svg(&c, &f["fundo"], w, h) }; fundo + &c.objetos(&v.into_iter().filter(|o| !b(o, "oculto")).map(|mut o| { if o["geo"].is_null() { o["geo"] = json!("rect") } o }).collect::<Vec<_>>())
}
#[cfg(test)]
mod testes {
    use super::*;
    /// A folha mudada vai para o notesMaster e o handoutMaster e volta igual, sem a cópia do app.
    #[test]
    fn folhas_no_pptx() {
        let mut d = crate::slides::padrao::base(960., 540.); d["slides"] = json!([{"id":"s1","layout":"l1","objs":[],"notas":"Oi"}]); let (mut a, mut z) = (padrao("notas"), padrao("folheto")); a["objs"][2]["x"] = json!(20.); a["fundo"] = json!({"t":"cor","c":"#FFEECC"}); z["objs"].as_array_mut().unwrap().push(json!({"id":"c9","nome":"Faixa","tipo":"forma","geo":"rect","x":10.,"y":300.,"w":100.,"h":20.,"fundo":{"t":"cor","c":"#C00000"}})); d["folhas"] = json!({"notas":a,"folheto":z});
        let ps = crate::comum::abrir_zip(&crate::slides::gravar(&d).unwrap()).unwrap(); assert!(ps.contains_key("ppt/handoutMasters/handoutMaster1.xml") && ps.contains_key("ppt/notesMasters/notesMaster1.xml")); let v = crate::slides::le::le_cru(&ps).unwrap(); let q = &v["folhas"];
        let tipos = |f: &Value| lista(&f["objs"]).iter().map(|o| t(&o["ph"], "tipo").to_string()).collect::<Vec<_>>(); assert_eq!(tipos(&q["notas"]), ["cab", "data", "slide", "notas", "rodape", "num"]); assert_eq!(tipos(&q["folheto"]), ["cab", "data", "rodape", "num", ""]); assert_eq!(espaco(&q["notas"], "slide").unwrap().0, [20., 90., 432., 243.]); assert_eq!(q["notas"]["fundo"]["c"], "#FFEECC"); assert_eq!(tam(&q["notas"]), (540., 720.)); assert_eq!(espaco(&q["notas"], "notas").unwrap().1, 12.);
        let s = quadro(&d, &z_de(&d), 3, "Topo", "", "", true); assert!(s.contains("Topo") && s.contains('3') && !s.contains("Rodap") && s.to_uppercase().contains("#C00000"), "{s}");
    }
    fn z_de(d: &Value) -> Value { d["folhas"]["folheto"].clone() }
}
