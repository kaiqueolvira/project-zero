//! Explicações, achados, registros, exportação com layout, permissões da leitura e perspectivas.
use super::{testes::base, *};
fn cp(t: &str, c: &str) -> Value { json!({"tabela": t, "coluna": c}) }
fn pg(c: &Ctx) -> String { txt(&abrir(c, &json!({"nome": "R"})).unwrap()["doc"]["paginas"][0], "id").to_owned() }
fn poe(c: &Ctx, p: &str, v: Value) -> String { visual_salvar(c, &json!({"relatorio": "R", "pagina": p, "visuais": [v]})).unwrap()["ids"][0].as_str().unwrap().to_owned() }
fn q(p: &str, id: &str, x: Value) -> Value { let mut q = json!({"relatorio": "R", "pagina": p, "id": id}); for (k, v) in x.as_object().unwrap() { q[k] = v.clone() } q }

#[test]
fn explica_a_mudanca() {
    let (c, _d) = base(); let p = pg(&c); let id = poe(&c, &p, json!({"tipo": "colunas", "campos": {"eixo": [cp("Cal", "Ano")], "valores": [{"medida": "Total"}]}}));
    // 2024: 150, tudo em A. 2025: 305, com A 270, B 30 e o resto em branco
    let r = achados::explicar_mudanca(&c, &q(&p, &id, json!({"de": 0, "ate": 1}))).unwrap(); assert_eq!(r["subiu"], true); assert!(txt(&r, "valor_de").contains("150") && txt(&r, "valor_ate").contains("305"), "{r}");
    let e = lista(&r, "explicacoes"); let cat = e.iter().find(|x| x["nome"] == "Categoria").unwrap_or_else(|| panic!("{r}")); let a = lista(cat, "itens").iter().find(|i| i["nome"] == "A").unwrap(); assert_eq!((a["de"].as_f64(), a["ate"].as_f64()), (Some(150.0), Some(270.0))); let f = cat["forca"].as_f64().unwrap(); assert!(f > 0.0 && f <= 1.0);
    // o gráfico sugerido abre de verdade
    for k in ["cascata", "colunas_100", "faixas", "barras"] { let v = consultar_visual(&c, &json!({"relatorio": "R", "pagina": p, "visual": cat["visuais"][k]})).unwrap_or_else(|e| panic!("{k}: {e}")); assert!(txt(&v, "svg").contains("<svg")); }
    let r = achados::explicar_mudanca(&c, &q(&p, &id, json!({"de": 1, "ate": 0}))).unwrap(); assert_eq!(r["subiu"], false); assert!(achados::explicar_mudanca(&c, &q(&p, &id, json!({"de": 1, "ate": 1}))).is_err());
    let r = achados::explicar_distribuicao(&c, &q(&p, &id, json!({"ponto": 0}))).unwrap(); let cat = lista(&r, "explicacoes").iter().find(|x| x["nome"] == "Categoria").unwrap_or_else(|| panic!("{r}")).clone(); let a = lista(&cat, "itens").iter().find(|i| i["nome"] == "A").unwrap().clone(); assert!((a["parte"].as_f64().unwrap() - 1.0).abs() < 1e-9 && a["todo"].as_f64().unwrap() < 0.95, "{a}");
}
#[test]
fn acha_sozinho() {
    let (c, _d) = base(); let r = achados::insights(&c, &json!({"relatorio": "R"})).unwrap(); let l = lista(&r, "cartoes"); assert!(!l.is_empty() && l.len() <= 32); for x in l { assert!(!txt(x, "titulo").is_empty() && !txt(x, "frase").is_empty()); consultar_visual(&c, &json!({"relatorio": "R", "visual": x["visual"]})).unwrap_or_else(|e| panic!("{x}: {e}")); }
    let r = achados::insights(&c, &json!({"relatorio": "R", "tabela": "Vendas", "max": 2})).unwrap(); assert!(lista(&r, "cartoes").len() <= 2); assert!(achados::insights(&c, &json!({"relatorio": "R", "tabela": "Nada"})).is_err());
}
#[test]
fn registros_e_permissoes() {
    let (c, _d) = base(); let p = pg(&c); let id = poe(&c, &p, json!({"tipo": "colunas", "campos": {"eixo": [cp("Produtos", "Categoria")], "valores": [{"medida": "Total"}]}}));
    let r = achados::registros(&c, &q(&p, &id, json!({}))).unwrap(); assert_eq!(r["total"], 6, "{r}"); let r = achados::registros(&c, &q(&p, &id, json!({"ponto": [{"tabela": "Produtos", "coluna": "Categoria", "op": "em", "valor": ["B"]}]}))).unwrap(); assert_eq!(r["total"], 1); assert!(r.to_string().contains("30"), "{r}");
    let r = achados::registros(&c, &q(&p, &id, json!({"formato": "csv"}))).unwrap(); assert!(r["base64"].is_string());
    let op = |v: Value| filtro::opcoes_salvar(&c, &json!({"relatorio": "R", "opcoes": v})).unwrap(); let ex = |leitor: bool| exportar_dados(&c, &q(&p, &id, json!({"formato": "csv", "leitor": leitor}))); let rg = || achados::registros(&c, &q(&p, &id, json!({"formato": "csv", "leitor": true})));
    op(json!({"exportacao": "resumido"})); assert!(ex(true).is_ok() && rg().is_err()); assert!(exportar_dados(&c, &json!({"relatorio": "R", "tabela": "Vendas", "formato": "csv", "leitor": true})).is_err()); op(json!({"exportacao": "nada"})); assert!(ex(true).is_err() && ex(false).is_ok()); op(json!({"exportacao": null})); assert!(rg().is_ok());
}
#[test]
fn layout_no_excel() {
    let (c, _d) = base(); let p = pg(&c); let id = poe(&c, &p, json!({"tipo": "matriz", "campos": {"linhas": [cp("Produtos", "Categoria"), cp("Produtos", "Produto")], "colunas": [cp("Cal", "Ano")], "valores": [{"medida": "Total"}]}}));
    let r = exportar_dados(&c, &q(&p, &id, json!({"formato": "xlsx", "layout": true}))).unwrap(); use base64::Engine; let b = base64::engine::general_purpose::STANDARD.decode(txt(&r, "base64")).unwrap();
    use calamine::Reader; let mut w = calamine::open_workbook_auto_from_rs(std::io::Cursor::new(b)).unwrap(); let n = w.sheet_names()[0].clone(); let g = w.worksheet_range(&n).unwrap(); let t: Vec<String> = g.cells().map(|x| x.2.to_string()).collect(); for k in ["A", "B", "2024", "2025", "270"] { assert!(t.iter().any(|x| x.trim() == k), "{k}: {t:?}") }
}
#[test]
fn perspectiva_e_volta_de_um_visual() {
    let (c, _d) = base(); let p = pg(&c); let v = |cat: &str| json!({"tipo": "colunas", "campos": {"eixo": [cp("Produtos", cat)], "valores": [{"medida": "Total"}]}}); let (a, b) = (poe(&c, &p, v("Categoria")), poe(&c, &p, v("Categoria")));
    filtro::opcoes_salvar(&c, &json!({"relatorio": "R", "opcoes": {"personalizar": true, "perspectiva": "Curta", "perspectivas": [{"nome": "Curta", "campos": [cp("Produtos", "Produto")]}]}})).unwrap();
    let muda = |id: &str, t: &str, k: &str| visual_salvar(&c, &json!({"relatorio": "R", "pagina": p, "leitor": true, "visuais": [{"id": id, "campos": {"eixo": [cp(t, k)], "valores": [{"medida": "Total"}]}}]}));
    muda(&a, "Produtos", "Produto").unwrap(); muda(&b, "Produtos", "Produto").unwrap(); assert!(muda(&a, "Cal", "Ano").is_err());
    let le = |id: &str| { let d = abrir(&c, &json!({"nome": "R", "leitor": true})).unwrap()["doc"].clone(); lista(&d["paginas"][0], "visuais").iter().find(|x| txt(x, "id") == id).unwrap()["campos"]["eixo"][0]["coluna"].clone() };
    assert_eq!(le(&a), "Produto"); assert_eq!(filtro::leitor_redefinir(&c, &json!({"relatorio": "R", "id": a})).unwrap()["redefinido"], true); assert_eq!((le(&a), le(&b)), (json!("Categoria"), json!("Produto")));
}
