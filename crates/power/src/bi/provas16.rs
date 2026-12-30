//! Tipos ao carregar no modelo, unidade personalizada, escala automática e localidade dos visuais.
use super::testes::*;
use super::*;

fn r(mut x: Value) -> Value { x["relatorio"] = json!("R"); x }
fn q(c: &Ctx, x: &str) -> Value { avaliar_dax(c, &r(json!({"consulta": format!("EVALUATE {x}")}))).unwrap_or_else(|e| panic!("{x}: {e:#}"))["linhas"].clone() }
#[test]
fn tipos_ao_carregar() {
    let (c, _d) = base(); let cod = r##"#table(type table [Preço = Currency.Type, Quando = datetime, Hora = time, Pago = logical, Fuso = datetimezone, Tempo = duration, Foto = binary, Inteiro = Int64.Type], {{1.23456789, #datetime(2025, 3, 7, 15, 4, 9), #time(8, 30, 0), true, #datetimezone(2025, 3, 7, 15, 0, 0, -3, 0), #duration(1, 12, 0, 0), Binary.FromText("QUJD", BinaryEncoding.Base64), 7}, {2.00004, #datetime(2025, 3, 8, 0, 0, 0), #time(17, 0, 0), false, #datetimezone(2025, 3, 8, 0, 0, 0, -3, 0), #duration(0, 6, 0, 0), null, 8}})"##;
    Loja::new(&c).editar("R", |d| { arr(d, "consultas").push(json!({"nome": "Tip", "fonte": {"tipo": "m", "codigo": cod}, "etapas": []})); Ok(()) }).unwrap(); let d = Loja::new(&c).ler("R").unwrap(); let m = modelo::carregar(&d, &c.dir).unwrap(); assert_eq!(m.erros, Vec::<Value>::new()); let t = &m.tabs[m.tab("Tip").unwrap()]; let tp = |n: &str| t.col(n).map(|k| t.cols[k].tipo.clone());
    // decimal fixo guarda quatro casas; data e hora juntas; binário fica de fora; fuso vira data e hora; duração vira decimal
    assert_eq!(tp("Foto"), None); assert_eq!([tp("Preço"), tp("Quando"), tp("Hora"), tp("Pago"), tp("Fuso"), tp("Tempo"), tp("Inteiro")].map(Option::unwrap), ["moeda", "datahora", "datahora", "logico", "datahora", "decimal", "inteiro"]);
    assert_eq!(q(&c, "{ (SUM(Tip[Preço]), MIN(Tip[Preço]), SUM(Tip[Tempo])) }"), json!([[3.2346, 1.2346, 1.75]])); assert_eq!(q(&c, "FILTER(SELECTCOLUMNS(Tip, \"q\", Tip[Quando], \"h\", HOUR(Tip[Hora]), \"m\", MINUTE(Tip[Hora]), \"p\", Tip[Pago]), [p])"), json!([["2025-03-07T15:04:09", 8, 30, true]]));
    assert_eq!(t.cols[t.col("Hora").unwrap()].formato, "HH:mm:ss"); assert_eq!(q(&c, "{ COUNTROWS(FILTER(Tip, Tip[Pago] = TRUE())) }"), json!([[1]]));
    let vis = consultar_visual(&c, &r(json!({"visual": {"tipo": "tabela", "campos": {"valores": [{"tabela": "Tip", "coluna": "Hora"}, {"tabela": "Tip", "coluna": "Pago"}]}}}))).unwrap().to_string(); assert!(vis.contains("08:30:00") && vis.contains("Verdadeiro"), "{vis}");
}
#[test]
fn unidade_escala_e_localidade() {
    let (c, _d) = base(); medida_salvar(&c, &r(json!({"tabela": "Vendas", "nome": "Grande", "formula": "[Total] * 1000.5", "formato": "#,##0.00"}))).unwrap(); let cart = |f: Value| consultar_visual(&c, &r(json!({"largura": 300, "altura": 160, "visual": {"tipo": "cartao", "campos": {"valores": [{"medida": "Grande"}]}, "formato": f}}))).unwrap()["dados"].to_string() + &consultar_visual(&c, &r(json!({"largura": 300, "altura": 160, "visual": {"tipo": "colunas", "campos": {"eixo": [{"tabela": "Produtos", "coluna": "Categoria"}], "valores": [{"medida": "Grande"}]}, "formato": {"rotulos": true}}}))).unwrap()["svg"].to_string();
    // 455.227,5
    let a = cart(json!({"rot_unidade": "codigo", "rot_unidade_codigo": "0.0,\" milhares\""})); assert!(a.contains("455,2 milhares"), "{a}"); assert!(cart(json!({"rot_unidade": "mil"})).contains("455,23 mil"));
    let op = |x: Value| filtro::opcoes_salvar(&c, &r(json!({"opcoes": x}))); op(json!({"localidade": "en-US"})).unwrap(); let a = cart(json!({"rot_unidade": "mil"})); assert!(a.contains("455.23K"), "{a}"); assert!(a.contains("420.2K") || a.contains("420K"), "rótulo da coluna: {a}");
    op(json!({"localidade": null, "sem_escala": true})).unwrap(); let a = cart(json!({"rot_casas": 1})); assert!(a.contains("455.227,5"), "{a}"); assert!(a.contains("420.210,00") && !a.contains(" mil"), "{a}"); assert!(op(json!({"localidade": "tupi"})).unwrap_err().to_string().contains("desconhecida"));
    let t = |f: Value| consultar_visual(&c, &r(json!({"visual": {"tipo": "tabela", "campos": {"valores": [{"medida": "Grande"}]}, "formato": {"colunas": {"[Grande]": f}}}}))).unwrap()["dados"].to_string(); op(json!({"sem_escala": null})).unwrap(); let a = t(json!({"unidade": "codigo", "unidade_codigo": "0.00,\" k\""})); assert!(a.contains("455,23 k") , "{a}");
}
