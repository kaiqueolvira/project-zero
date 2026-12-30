//! Medidas rápidas: cada cálculo é criado e o resultado é conferido com a conta feita à mão.
use super::testes::*;
use super::*;

fn r(mut x: Value) -> Value { x["relatorio"] = json!("R"); x }
fn q(c: &Ctx, x: &str) -> Value { avaliar_dax(c, &r(json!({"consulta": format!("EVALUATE {x}")}))).unwrap_or_else(|e| panic!("{x}: {e:#}"))["linhas"].clone() }
fn cp(t: &str, k: &str) -> Value { json!({"tabela": t, "coluna": k}) }
#[test]
fn medidas_rapidas() {
    let (c, _d) = base(); let val = || cp("Vendas", "Valor"); let qtd = || cp("Vendas", "Qtd"); let prod = || cp("Vendas", "Produto"); let cat = || cp("Produtos", "Categoria"); let dt = || cp("Cal", "Date");
    let faz = |tipo: &str, x: Value| -> String { let mut a = r(json!({"tipo": tipo, "valor": val(), "valor2": qtd(), "categoria": cat(), "data": dt()})); for (k, v) in x.as_object().unwrap() { a[k] = v.clone() } let v = rapidas::criar(&c, &a).unwrap_or_else(|e| panic!("{tipo}: {e:#}")); v["nome"].as_str().unwrap().to_string() };
    let num = |n: &str, onde: &str, certo: f64| { let x = q(&c, &format!("{{ CALCULATE([{n}]{}{onde}) }}", if onde.is_empty() { "" } else { ", " })); let v = x[0][0].as_f64().unwrap_or(f64::NAN); assert!((v - certo).abs() < 0.001, "{n} com {onde}: {v} em vez de {certo}") };
    let sem = json!({}); for (t, v) in [("media_cat", 455.0 / 3.0), ("var_cat", 36105.5555), ("max_cat", 420.0), ("min_cat", 5.0), ("ponderada", 4655.0 / 13.0), ("mais", 468.0), ("menos", 442.0), ("vezes", 5915.0), ("dividido", 35.0), ("dif_pct", -442.0 / 455.0)] { num(&faz(t, sem.clone()), "", v) }
    let f = json!({"filtro": {"tabela": "Produtos", "coluna": "Categoria", "valores": ["A"]}}); num(&faz("filtrado", f.clone()), "", 420.0); num(&faz("dif_filtrado", f.clone()), "", 35.0); num(&faz("pct_filtrado", f), "", 35.0 / 420.0);
    let (a25, jan, fev) = ("Cal[Ano] = 2025", "Cal[Ano] = 2025, Cal[Mes] = 1", "Cal[Ano] = 2025, Cal[Mes] = 2");
    num(&faz("novos", json!({"categoria": prod()})), a25, 35.0); num(&faz("ano_ate", sem.clone()), fev, 305.0); num(&faz("tri_ate", sem.clone()), fev, 305.0); num(&faz("mes_ate", sem.clone()), fev, 75.0); num(&faz("ano_ant", sem.clone()), a25, 150.0);
    num(&faz("var_ano", sem.clone()), a25, 155.0 / 150.0); num(&faz("var_mes", sem.clone()), fev, -155.0 / 230.0); num(&faz("var_tri", json!({"periodos": 4})), "Cal[Ano] = 2025, Cal[Mes] <= 3", 155.0 / 150.0);
    num(&faz("movel", json!({"antes": 1, "depois": 0})), fev, 152.5); num(&faz("movel", sem.clone()), jan, 152.5); num(&faz("movel", json!({"unidade": "dia", "antes": 1, "depois": 0})), "Cal[Date] = DATE(2025, 2, 11)", 37.5); num(&faz("movel", json!({"unidade": "ano", "antes": 1, "depois": 0})), a25, 227.5);
    let por = |n: &str, col: &str| q(&c, &format!("SUMMARIZECOLUMNS({col}, \"x\", [{n}]) ORDER BY {col}")); let mes = json!({"categoria": cp("Cal", "Mes")});
    let x = por(&faz("acumulado", mes.clone()), "Cal[Mes]"); assert_eq!((&x[0], &x[1]), (&json!([1, 330]), &json!([2, 455]))); let mut d = mes; d["ordem"] = json!("desc"); let x = por(&faz("acumulado", d), "Cal[Mes]"); assert_eq!((&x[0], &x[1]), (&json!([1, 455]), &json!([2, 125])));
    let (tc, ts, pt, po) = (faz("total_com", sem.clone()), faz("total_sem", sem.clone()), faz("pct_total", sem.clone()), faz("posicao", sem.clone())); let x = por(&tc, "Produtos[Categoria]"); assert!(x.as_array().unwrap().iter().all(|l| l[1] == 455), "{x}");
    num(&ts, "Produtos[Categoria] = \"A\"", 455.0); num(&ts, "Vendas[Produto] = \"P3\"", 30.0);
    let x = por(&pt, "Produtos[Categoria]"); let l = x.as_array().unwrap().iter().find(|l| l[0] == "A").unwrap(); assert!((l[1].as_f64().unwrap() - 420.0 / 455.0).abs() < 1e-9); let x = por(&po, "Produtos[Categoria]"); assert_eq!(x.as_array().unwrap().iter().find(|l| l[0] == "B").unwrap()[1], 2);
    num(&faz("correlacao", json!({"categoria": prod()})), "", 0.517826);
    let t = |n: &str| q(&c, &format!("{{ [{n}] }}"))[0][0].clone(); assert_eq!(t(&faz("estrelas", json!({"alto": 1000}))), "★★☆☆☆"); assert_eq!(t(&faz("lista", json!({"categoria": prod()}))), "P1, P2, P3, etc."); assert_eq!(t(&faz("lista", json!({"categoria": prod(), "mostrar": 5}))), "P1, P2, P3, P9");
    // o catálogo inteiro foi criado, com nomes automáticos que não se repetem
    let feitos = lista(&Loja::new(&c).ler("R").unwrap(), "medidas").len(); assert!(feitos >= rapidas::TIPOS.len() + 2, "{feitos}"); assert_eq!(rapidas::tipos(&c, &json!({})).unwrap()["tipos"].as_array().unwrap().len(), rapidas::TIPOS.len());
}
#[test]
fn medida_rapida_confere_os_campos() {
    let (c, _d) = base(); let e = |x: Value| rapidas::criar(&c, &r(x)).unwrap_err().to_string();
    assert!(e(json!({"tipo": "ano_ate", "valor": cp("Vendas", "Valor"), "data": cp("Vendas", "Produto")})).contains("não é uma coluna de data")); assert!(e(json!({"tipo": "media_cat", "valor": {"tabela": "Vendas", "coluna": "Produto", "agregacao": "soma"}, "categoria": cp("Produtos", "Categoria")})).contains("não é número"));
    assert!(e(json!({"tipo": "media_cat", "valor": cp("Vendas", "Valor")})).contains("categoria")); assert!(e(json!({"tipo": "filtrado", "valor": cp("Vendas", "Valor"), "filtro": {"tabela": "Vendas", "coluna": "Qtd", "valores": ["abc"]}})).contains("não é número")); assert!(e(json!({"tipo": "estrelas", "valor": cp("Vendas", "Valor"), "baixo": 5, "alto": 5})).contains("maior")); assert!(e(json!({"tipo": "voar"})).contains("desconhecido"));
    // só a fórmula: nada é gravado; base em medida e resumo escolhido
    let v = rapidas::criar(&c, &r(json!({"tipo": "max_cat", "valor": {"medida": "Total"}, "categoria": cp("Produtos", "Categoria"), "so_formula": true}))).unwrap(); assert_eq!(v["formula"], "MAXX(\n    KEEPFILTERS(VALUES('Produtos'[Categoria])),\n    CALCULATE([Total])\n)"); assert_eq!(lista(&Loja::new(&c).ler("R").unwrap(), "medidas").len(), 2);
    let v = rapidas::criar(&c, &r(json!({"tipo": "min_cat", "valor": {"tabela": "Vendas", "coluna": "Valor", "agregacao": "contagem"}, "categoria": cp("Produtos", "Categoria"), "nome": "Menor", "tabela": "Vendas"}))).unwrap(); assert_eq!(v["valor_total"], 1); assert!(e(json!({"tipo": "min_cat", "valor": {"medida": "Total"}, "categoria": cp("Produtos", "Categoria"), "nome": "Menor"})).contains("já existe"));
}
