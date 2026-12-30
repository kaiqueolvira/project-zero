//! Filtros avançados, segmentações, leitura e navegação do relatório.
use super::{testes::base, *};
use chrono::NaiveDate;
fn cp(t: &str, c: &str) -> Value { json!({"tabela": t, "coluna": c}) }
fn total(c: &Ctx, fs: Value) -> Result<f64> { let r = consultar_visual(c, &json!({"relatorio": "R", "visual": {"tipo": "cartao", "campos": {"valores": [{"medida": "Total"}]}}, "selecao": fs}))?; Ok(r["dados"]["cartoes"][0]["valor"].as_f64().unwrap_or_else(|| panic!("{}", r["dados"]))) }
fn pg(c: &Ctx) -> String { txt(&abrir(c, &json!({"nome": "R"})).unwrap()["doc"]["paginas"][0], "id").to_owned() }
fn poe(c: &Ctx, p: &str, v: Value) -> String { visual_salvar(c, &json!({"relatorio": "R", "pagina": p, "visuais": [v]})).unwrap()["ids"][0].as_str().unwrap().to_owned() }

#[test]
fn periodo_relativo() {
    let ag = NaiveDate::from_ymd_opt(2027, 3, 10).unwrap().and_hms_opt(15, 20, 30).unwrap(); // quarta-feira
    let p = |v: Value| { let (a, b) = filtro::periodo(&v, ag).unwrap(); format!("{} {}", a.format("%Y-%m-%dT%H:%M"), b.format("%Y-%m-%dT%H:%M")) };
    for (q, u, n, com, r) in [("ultimo", "dias", 7, true, "2027-03-04T00:00 2027-03-11T00:00"), ("ultimo", "dias", 7, false, "2027-03-03T00:00 2027-03-10T00:00"), ("proximo", "dias", 2, true, "2027-03-10T00:00 2027-03-12T00:00"), ("proximo", "dias", 2, false, "2027-03-11T00:00 2027-03-13T00:00"),
        ("este", "semanas", 1, true, "2027-03-07T00:00 2027-03-14T00:00"), ("ultimo", "semanas_cal", 1, true, "2027-02-28T00:00 2027-03-07T00:00"), ("este", "meses", 1, true, "2027-03-01T00:00 2027-04-01T00:00"), ("ultimo", "meses_cal", 2, true, "2027-01-01T00:00 2027-03-01T00:00"), ("proximo", "meses_cal", 1, true, "2027-04-01T00:00 2027-05-01T00:00"),
        ("ultimo", "meses", 1, true, "2027-02-11T00:00 2027-03-11T00:00"), ("este", "trimestres", 1, true, "2027-01-01T00:00 2027-04-01T00:00"), ("ultimo", "anos_cal", 1, true, "2026-01-01T00:00 2027-01-01T00:00"), ("este", "anos", 1, true, "2027-01-01T00:00 2028-01-01T00:00"), ("este", "dias", 1, true, "2027-03-10T00:00 2027-03-11T00:00"),
        ("ultimo", "horas", 2, true, "2027-03-10T13:20 2027-03-10T15:20"), ("proximo", "minutos", 30, true, "2027-03-10T15:20 2027-03-10T15:50"), ("este", "horas", 1, true, "2027-03-10T15:00 2027-03-10T16:00")] { assert_eq!(p(json!({"quando": q, "unidade": u, "n": n, "incluir_hoje": com})), r, "{q} {n} {u} {com}"); }
    for v in [json!({"quando": "ultimo", "unidade": "dias", "n": 0}), json!({"quando": "ontem", "unidade": "dias"}), json!({"quando": "ultimo", "unidade": "séculos"})] { assert!(filtro::periodo(&v, ag).is_err()); }
}
#[test]
fn filtros_no_modelo() {
    let (c, _d) = base(); let um = |f: Value| total(&c, json!([f])).unwrap();
    // cartão vazio não filtra; relativo ancorado na última data; textos negados
    let mut f = cp("Vendas", "Produto"); assert_eq!(um(f.clone()), 455.0);
    for (op, v, r) in [("nao_comeca", json!("P1"), 155.0), ("nao_contem", json!("1"), 155.0), ("comeca", json!("P1"), 300.0), ("nao_termina", json!("1"), 155.0), ("vazio", Value::Null, 0.0), ("nao_vazio", Value::Null, 455.0), ("nao_vazia", Value::Null, 455.0)] { f["op"] = json!(op); f["valor"] = v; if r > 0.0 { assert_eq!(um(f.clone()), r, "{op}") } }
    let d = |v: Value| { let mut f = cp("Vendas", "Data"); f["op"] = json!("relativo"); f["valor"] = v; um(f) };
    assert_eq!(d(json!({"quando": "ultimo", "n": 3, "unidade": "dias", "ancora": "ultima"})), 75.0); assert_eq!(d(json!({"quando": "este", "unidade": "meses", "ancora": "primeira"})), 100.0); assert_eq!(d(json!({"quando": "este", "unidade": "anos", "ancora": "ultima", "desloc": -365})), 150.0);
    // vários campos de tabelas diferentes, um dentro do outro, incluindo e excluindo
    let h = |v: Value, x: bool| um(json!({"campos": [cp("Produtos", "Categoria"), cp("Produtos", "Produto")], "valores": v, "excluir": x}));
    assert_eq!(h(json!([["A"]]), false), 420.0); assert_eq!(h(json!([["A", "P1"], ["B"]]), false), 330.0); assert_eq!(h(json!([["A", "P1"]]), true), 155.0);
    assert_eq!(um(json!({"campos": [cp("Produtos", "Categoria"), cp("Vendas", "Qtd")], "valores": [["A", 1], ["B", 1]]})), 130.0);
    // filtro no endereço
    let u = |t: &str| filtro::filtro_endereco(&c, &json!({"relatorio": "R", "texto": t})).map(|r| total(&c, r["filtros"].clone()).unwrap());
    assert_eq!(u("Produtos/Categoria eq 'A'").unwrap(), 420.0); assert_eq!(u("Produtos/Categoria in ('A','B') and Vendas/Valor gt 50").unwrap(), 370.0); assert_eq!(u("contains(Vendas/Produto,'1') and Vendas/Qtd le 1").unwrap(), 100.0); assert_eq!(u("startswith(Vendas/Produto,'P2')").unwrap(), 120.0); assert_eq!(u("Vendas/Produto ne null").unwrap(), 455.0); assert_eq!(filtro::do_endereco("Minha_x0020_Tabela/Preço_x0020_novo eq 'd''água'").unwrap()[0], json!({"tabela": "Minha Tabela", "coluna": "Preço novo", "op": "=", "valor": "d'água"}));
    for t in ["Categoria eq 'A'", "Produtos/Categoria eq 'A", "Produtos/Categoria parece 'A'", "Produtos/Nada eq 1", "Produtos/Categoria eq 'A' or Vendas/Qtd eq 1", "Produtos/Categoria gt null"] { assert!(u(t).is_err(), "{t}"); }
    let r = valores_campo(&c, &json!({"relatorio": "R", "tabela": "Produtos", "coluna": "Categoria", "contar": true})).unwrap(); assert!(r["contagem"].as_array().unwrap().contains(&json!(["A", 2])), "{r}");
    let r = |f: Value| filtro::resumo(&f); assert_eq!(r(json!({"op": "relativo", "valor": {"quando": "ultimo", "n": 3, "unidade": "meses"}})), "Últimos 3 meses"); assert_eq!(r(json!({"op": "entre", "valor": ["2027-01-02", null]})), "a partir de 02/01/2027"); assert_eq!(r(json!({"campos": [1], "valores": [["A", "P1"], ["B"]]})), "A › P1, B"); assert_eq!(r(json!({})), "Tudo");
}
#[test]
fn segmentacoes() {
    let (c, _d) = base(); let v = |campos: Value, f: Value, a: Value| { let mut q = json!({"relatorio": "R", "visual": {"tipo": "segmentacao", "campos": campos, "formato": f}, "largura": 300, "altura": 260}); junta(&mut q, &a); consultar_visual(&c, &q).unwrap() };
    let r = v(json!({"eixo": [cp("Produtos", "Categoria"), cp("Produtos", "Produto")]}), json!({}), json!({})); let h = r["dados"]["hier"].as_array().unwrap(); let a = h.iter().find(|x| x["c"] == "A").unwrap(); assert_eq!(a["f"].as_array().unwrap().iter().map(|x| x["r"].as_str().unwrap()).collect::<Vec<_>>(), ["P1", "P2"]);
    let r = v(json!({"eixo": [cp("Produtos", "Categoria"), cp("Produtos", "Produto")]}), json!({}), json!({"busca": "p3"})); assert_eq!(r["dados"]["total"], 1);
    let r = v(json!({"eixo": [cp("Produtos", "Categoria")], "valores": [{"medida": "Total"}]}), json!({"estilo": "botoes"}), json!({})); assert!(r["dados"]["medidas"].to_string().contains("420"), "{}", r["dados"]); let s = r["svg"].as_str().unwrap(); assert!(s.contains(">A<") && s.contains(">B<"), "{s}");
    for e in ["lista", "suspensa", "blocos", "botoes", "entrada"] { assert!(v(json!({"eixo": [cp("Produtos", "Categoria")]}), json!({"estilo": e}), json!({}))["svg"].as_str().unwrap().len() > 200, "{e}"); }
    for e in ["intervalo", "antes", "depois", "relativa", "hora", "data"] { assert!(v(json!({"eixo": [cp("Vendas", "Data")]}), json!({"estilo": e}), json!({}))["svg"].as_str().unwrap().len() > 200, "{e}"); }
    // grupo: a escolha vale nas outras segmentações do mesmo grupo, em outra página
    let p = pg(&c); let p2 = txt(&pagina_salvar(&c, &json!({"relatorio": "R", "pagina": {"nome": "Dois"}})).unwrap(), "id").to_owned(); let s = |g: &str| json!({"tipo": "segmentacao", "campos": {"eixo": [cp("Produtos", "Categoria")]}, "grupo": g}); let (a, b, z) = (poe(&c, &p, s("g1")), poe(&c, &p2, s("g1")), poe(&c, &p2, s("g2")));
    let f = json!({"tabela": "Produtos", "coluna": "Categoria", "op": "em", "valor": ["B"]}); visual_salvar(&c, &json!({"relatorio": "R", "pagina": p, "visuais": [{"id": a, "filtro": f}]})).unwrap(); let d = abrir(&c, &json!({"nome": "R"})).unwrap()["doc"].clone(); let ac = |i: &str| lista(&d["paginas"][1], "visuais").iter().find(|v| txt(v, "id") == i).unwrap()["filtro"].clone(); assert_eq!(ac(&b), f); assert!(ac(&z).is_null());
}
#[test]
fn leitura_nao_muda_o_relatorio() {
    let (c, _d) = base(); let p = pg(&c); let f = |v: &str| json!({"tabela": "Produtos", "coluna": "Categoria", "op": "em", "valor": [v]}); let g = poe(&c, &p, json!({"tipo": "segmentacao", "campos": {"eixo": [cp("Produtos", "Categoria")]}})); let k = poe(&c, &p, json!({"tipo": "cartao", "campos": {"valores": [{"medida": "Total"}]}}));
    let v = |l: bool| consultar_visual(&c, &json!({"relatorio": "R", "pagina": p, "id": k, "leitor": l})).unwrap()["dados"].to_string(); let livre = v(false);
    visual_salvar(&c, &json!({"relatorio": "R", "pagina": p, "leitor": true, "visuais": [{"id": g, "filtro": f("B")}]})).unwrap(); assert_eq!(v(false), livre); assert!(v(true).contains("30") && v(true) != livre, "{}", v(true)); assert!(filtro::leitor_ver(&c, &json!({"relatorio": "R"})).unwrap()["visuais"][&g]["filtro"].is_object());
    // na leitura não se edita nem se cria; filtro travado não muda
    assert!(visual_salvar(&c, &json!({"relatorio": "R", "pagina": p, "leitor": true, "visuais": [{"id": g, "x": 5}]})).unwrap_err().to_string().contains("não muda na leitura")); assert!(visual_salvar(&c, &json!({"relatorio": "R", "pagina": p, "leitor": true, "visuais": [{"tipo": "cartao"}]})).is_err());
    assert_eq!(filtro::leitor_redefinir(&c, &json!({"relatorio": "R"})).unwrap()["redefinido"], true); assert_eq!(v(true), livre);
    let mut t = f("A"); t["bloqueado"] = json!(true); filtros_salvar(&c, &json!({"relatorio": "R", "filtros": [t]})).unwrap(); assert!(filtros_salvar(&c, &json!({"relatorio": "R", "leitor": true, "filtros": []})).unwrap_err().to_string().contains("bloqueado")); filtros_salvar(&c, &json!({"relatorio": "R", "leitor": true, "filtros": [t, f("B")]})).unwrap();
    // personalizar libera tipo e campos
    let muda = || visual_salvar(&c, &json!({"relatorio": "R", "pagina": p, "leitor": true, "visuais": [{"id": k, "tipo": "tabela"}]})); assert!(muda().is_err()); filtro::opcoes_salvar(&c, &json!({"relatorio": "R", "opcoes": {"personalizar": true}})).unwrap(); muda().unwrap();
}
#[test]
fn indicadores_e_navegadores() {
    let (c, _d) = base(); let p = pg(&c); let f = |v: &str| json!({"tabela": "Produtos", "coluna": "Categoria", "op": "em", "valor": [v]}); let g = poe(&c, &p, json!({"tipo": "segmentacao", "campos": {"eixo": [cp("Produtos", "Categoria")]}, "filtro": f("A")})); let k = poe(&c, &p, json!({"tipo": "cartao", "campos": {"valores": [{"medida": "Total"}]}})); let m = |v: Value| { let mut q = json!({"relatorio": "R"}); junta(&mut q, &v); navega::marcador(&c, &q) }; let vis = |i: &str| { let d = abrir(&c, &json!({"nome": "R"})).unwrap()["doc"].clone(); lista(&d["paginas"][0], "visuais").iter().find(|v| txt(v, "id") == i).unwrap().clone() }; let muda = |v: Value| { visual_salvar(&c, &json!({"relatorio": "R", "pagina": p, "visuais": [v]})).unwrap(); };
    let a = m(json!({"acao": "criar", "pagina": p, "nome": "Só A", "tela": {"foco": k}})).unwrap(); let a = txt(&a, "id").to_owned(); muda(json!({"id": g, "filtro": f("B")})); muda(json!({"id": k, "oculto": true})); let b = txt(&m(json!({"acao": "criar", "pagina": p})).unwrap(), "id").to_owned();
    let r = m(json!({"acao": "aplicar", "id": a})).unwrap(); assert_eq!(r["tela"]["foco"], json!(k)); assert_eq!(vis(&g)["filtro"], f("A")); assert!(vis(&k)["oculto"] != true);
    // só exibição: os dados ficam; só dados num visual escolhido: o resto fica
    m(json!({"acao": "opcoes", "id": b, "opcoes": {"dados": false}})).unwrap(); m(json!({"acao": "aplicar", "id": b})).unwrap(); assert_eq!(vis(&g)["filtro"], f("A")); assert_eq!(vis(&k)["oculto"], true); m(json!({"acao": "opcoes", "id": a, "opcoes": {"visuais": [k], "pagina_atual": false}})).unwrap(); muda(json!({"id": g, "filtro": f("B")})); let r = m(json!({"acao": "aplicar", "id": a})).unwrap(); assert!(r["pagina"].is_null()); assert_eq!(vis(&g)["filtro"], f("B")); assert!(vis(&k)["oculto"] != true);
    m(json!({"acao": "atualizar", "id": a})).unwrap(); m(json!({"acao": "renomear", "id": a, "nome": "Um & dois"})).unwrap(); m(json!({"acao": "agrupar", "id": a, "grupo": "Metas"})).unwrap(); m(json!({"acao": "mover", "id": a, "posicao": 9})).unwrap(); let d = abrir(&c, &json!({"nome": "R"})).unwrap()["doc"].clone(); assert_eq!(d["marcadores"][1]["nome"], "Um & dois"); assert_eq!(d["marcadores"][1]["estado"][&g]["filtro"], f("B"));
    // navegadores acompanham páginas e indicadores
    pagina_salvar(&c, &json!({"relatorio": "R", "pagina": {"nome": "Oculta", "oculta": true}})).unwrap(); pagina_salvar(&c, &json!({"relatorio": "R", "pagina": {"nome": "Final"}})).unwrap(); let n = |t: &str, f: Value| consultar_visual(&c, &json!({"relatorio": "R", "pagina": p, "visual": {"tipo": t, "formato": f}, "largura": 400, "altura": 40})).unwrap(); let it = |r: &Value| r["dados"]["itens"].as_array().unwrap().iter().map(|x| txt(x, "nome").to_owned()).collect::<Vec<_>>();
    let r = n("nav_paginas", json!({})); assert_eq!(it(&r).len(), 2, "{r}"); assert!(it(&r).contains(&"Final".into()) && r["svg"].as_str().unwrap().contains("aria-current")); assert_eq!(it(&n("nav_paginas", json!({"nav_ocultas": true}))).len(), 3); let r = n("nav_marcadores", json!({"nav_grupo": "Metas"})); assert_eq!(it(&r), ["Um & dois"]); assert!(r["svg"].as_str().unwrap().contains("Um &amp; dois")); m(json!({"acao": "excluir", "id": a})).unwrap(); assert!(m(json!({"acao": "aplicar", "id": a})).is_err());
    // aplicar na leitura não toca no relatório
    muda(json!({"id": k, "oculto": false})); m(json!({"acao": "aplicar", "id": b, "leitor": true})).unwrap(); assert!(vis(&k)["oculto"] != true); assert_eq!(filtro::leitor(&c, "R")["visuais"][&k]["oculto"], true);
}
#[test]
fn detalhe_avisos_e_imagem() {
    let (c, _d) = base(); let p = pg(&c); let k = poe(&c, &p, json!({"tipo": "colunas", "campos": {"eixo": [cp("Produtos", "Categoria")], "valores": [{"medida": "Total"}]}}));
    // outro relatório com página de detalhamento que aceita o campo
    criar(&c, &json!({"nome": "Outro"})).unwrap(); inserir(&c, &json!({"relatorio": "Outro", "nome": "Produtos", "colunas": ["Produto", "Categoria"], "linhas": [["P1", "A"]]})).unwrap(); let de = |x: bool| pagina_salvar(&c, &json!({"relatorio": "Outro", "pagina": {"nome": format!("D{x}"), "detalhe": {"campos": [cp("produtos", "categoria")], "entre_relatorios": x}}})).unwrap(); de(true); de(false); let q = |t: &str| navega::destinos(&c, &json!({"relatorio": "R", "campos": [cp("Produtos", t)]})).unwrap()["destinos"].clone(); assert_eq!(q("Categoria").as_array().unwrap().len(), 1); assert_eq!(q("Categoria")[0]["relatorio"], "Outro"); assert_eq!(q("Produto"), json!([]));
    let s = |f: Value| navega::desenhar(&c, &json!({"relatorio": "R", "pagina": p, "selecao": f})).unwrap()["svg"].as_str().unwrap().to_owned(); assert!(s(json!([])).contains(">B<")); assert!(!s(json!([{"tabela": "Produtos", "coluna": "Categoria", "op": "em", "valor": ["A"]}])).contains(">B<"));
    let r = exportar_visual(&c, &json!({"relatorio": "R", "pagina": p, "id": k})).unwrap(); assert!(r["base64"].as_str().unwrap().starts_with("iVBOR"));
    // avisos: medida com texto, verdadeira, vazia e coluna de recados
    for (n, f) in [("Recado", "\"Faltam \" & [Total]"), ("Alta", "[Total] > 400"), ("Nada", "BLANK()")] { medida_salvar(&c, &json!({"relatorio": "R", "tabela": "Vendas", "nome": n, "formula": f})).unwrap(); }
    let md = |n: &str, t: &str| json!({"campo": {"medida": n}, "texto": "Meta batida", "tipo": t}); navega::avisos_salvar(&c, &json!({"relatorio": "R", "avisos": [md("Recado", "aviso"), md("Alta", ""), md("Nada", "erro"), {"campo": cp("Produtos", "Categoria")}]})).unwrap(); let r = navega::avisos(&c, &json!({"relatorio": "R"})).unwrap(); let t: Vec<&str> = lista(&r, "avisos").iter().map(|x| txt(x, "texto")).collect(); assert_eq!(t, ["Faltam 455", "Meta batida", "A", "B"], "{r}"); assert_eq!(r["avisos"][0]["tipo"], "aviso");
    let r = navega::avisos(&c, &json!({"relatorio": "R", "selecao": [{"tabela": "Produtos", "coluna": "Categoria", "op": "em", "valor": ["B"]}]})).unwrap(); assert_eq!(r["avisos"].as_array().unwrap().len(), 2, "{r}"); assert!(navega::avisos_salvar(&c, &json!({"relatorio": "R", "avisos": [{"campo": {"medida": "Não há"}}]})).is_err());
}
/// Junta os campos do pedido, com o id (o `mescla` do app nunca troca o id).
fn junta(q: &mut Value, x: &Value) { for (k, v) in x.as_object().unwrap() { q[k] = v.clone() } }
