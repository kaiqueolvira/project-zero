//! Provas do desenho com IA local e do filtro por linhas ligadas em todas as combinações.
use super::*;
use crate::ia::falsa;
fn maq() -> Ctx { Ctx { dir: std::env::temp_dir().join(format!("so-dsg-{}", novo_id("t"))).join("dados"), headless: true } }
fn cmd(n: &str, c: &Ctx, a: Value) -> Result<Value> { (app().cmds.iter().find(|k| k.name == n).unwrap().run)(c, &a) }
fn ok(n: &str, c: &Ctx, a: Value) -> Value { cmd(n, c, a.clone()).unwrap_or_else(|e| panic!("{n} {a}: {e:#}")) }
fn nao(n: &str, c: &Ctx, a: Value, m: &str) { match cmd(n, c, a.clone()) { Ok(v) => panic!("{n} {a}: devia falhar com '{m}', veio {v}"), Err(e) => assert!(format!("{e:#}").contains(m), "{n}: esperava '{m}', veio '{e:#}'") } }

#[test]
fn varias_tabelas_com_quantidade_tamanho_e_relacoes() { // 25
    let c = maq(); let cols: Vec<Value> = (0..9).map(|i| json!({"rotulo": format!("Coluna {i}"), "tipo": "texto"})).chain([json!({"rotulo": "Coluna 1", "tipo": "texto"})]).collect();
    let r = json!({"tabelas": [{"rotulo": "Cliente", "plural": "Clientes", "principal": "Nome", "colunas": cols}, {"rotulo": "Pedido", "plural": "Pedidos", "colunas": [{"rotulo": "Situação", "tipo": "escolha", "opcoes": ["Novo", "novo", "Pago"]}, {"rotulo": "Tipo", "tipo": "escolha"}, {"rotulo": "Valor", "tipo": "moeda"}, {"rotulo": "X", "tipo": "foguete"}]}, {"rotulo": "cliente", "plural": "", "colunas": []}], "relacoes": [{"de": "Pedido", "para": "Cliente"}, {"de": "Pedido", "para": "Cliente"}, {"de": "Pedido", "para": "Fornecedor"}, {"de": "Pedido", "para": "Pedido"}]}).to_string();
    let f = falsa::com(vec![r.clone(), r.clone(), r]); let p = ok("ia_tabelas", &c, json!({"descricao": "vendas", "quantas": 3, "tamanho": "pequena"})); assert_eq!((lista(&p, "tabelas").len(), lista(&p["tabelas"][0], "colunas").len(), lista(&p, "relacoes").len()), (2, 4, 1), "{p}"); let q = &p["tabelas"][1]["colunas"]; assert!(q[0]["opcoes"] == json!(["Novo", "Pago"]) && q[1]["tipo"] == "texto" && q[3]["tipo"] == "texto", "{q}");
    let g = ok("ia_tabelas", &c, json!({"descricao": "vendas", "quantas": 3, "tamanho": "grande", "relacoes": false})); assert!(lista(&g["tabelas"][0], "colunas").len() == 9 && lista(&g, "relacoes").is_empty(), "{g}"); assert_eq!(lista(&ok("ia_tabelas", &c, json!({"descricao": "vendas"})), "tabelas").len(), 1); drop(f);
    nao("ia_tabelas", &c, json!({"descricao": "x", "quantas": 6}), "de 1 a 5"); nao("ia_tabelas", &c, json!({"descricao": "x", "tamanho": "enorme"}), "enorme"); nao("ia_tabelas", &c, json!({"descricao": " "}), "escreva");
    let r = ok("tabelas_criar", &c, p); assert_eq!(r["tabelas"], json!(["cliente", "pedido"])); let d = ok("ver_tabela", &c, json!({"tabela": "pedido"})); assert!(lista(&d, "colunas").iter().any(|k| k["tipo"] == "pesquisa" && k["tabela"] == "cliente"));
    nao("tabelas_criar", &c, json!({"tabelas": [{"rotulo": "Loja", "plural": "Lojas", "principal": "Nome", "colunas": []}, {"rotulo": "Setor", "plural": "Setores", "principal": "Nome", "colunas": [{"rotulo": "A", "tipo": "foguete"}]}]}), "foguete"); assert_eq!(lista(&ok("listar_tabelas", &c, json!({})), "tabelas").len(), 2, "a que falhou não deixa resto");
}
#[test]
fn formula_e_exibicao_por_frase() { // 200 329
    let c = maq(); ok("tabela_salvar", &c, json!({"rotulo": "Item", "plural": "Itens", "colunas": [{"rotulo": "Preço", "tipo": "decimal"}, {"rotulo": "Quantidade", "tipo": "inteiro"}, {"rotulo": "Foto", "tipo": "imagem"}]})); ok("salvar_registro", &c, json!({"tabela": "item", "valores": {"nome": "A", "preco": 2.5, "quantidade": 4}}));
    let f = falsa::com([json!({"formula": "= preco * qtd"}), json!({"formula": "preco * quantidade"}), json!({"formula": "nada"}), json!({"formula": "nada("}), json!({"nome": "Preços", "colunas": ["Preço", "foto", "sumiu", "preco"]}), json!({"colunas": ["sumiu"]})].iter().map(Value::to_string).collect());
    let r = ok("ia_formula", &c, json!({"tabela": "item", "frase": "preço vezes quantidade"})); assert!(r["formula"] == "preco * quantidade" && txt(&r, "texto").starts_with("10"), "{r}"); nao("ia_formula", &c, json!({"tabela": "item", "frase": "outra"}), "não calcula");
    let r = ok("ia_exibicao", &c, json!({"tabela": "item", "frase": "lista de preços"})); assert_eq!(r, json!({"nome": "Preços", "colunas": ["nome", "preco"]})); nao("ia_exibicao", &c, json!({"tabela": "item", "frase": "x"}), "nenhuma coluna"); drop(f);
}
#[test]
fn filtro_por_ligados_em_todas_as_combinacoes() { // 544
    let c = maq(); let t = |r: &str, cs: Value| { ok("tabela_salvar", &c, json!({"rotulo": r, "plural": format!("{r}s"), "colunas": cs})); }; let p = |t: &str, v: Value| txt(&ok("salvar_registro", &c, json!({"tabela": t, "valores": v})), "_id").to_owned();
    t("Curso", json!([])); t("Aluno", json!([{"rotulo": "Curso", "tipo": "pesquisa", "tabela": "curso"}])); t("Nota", json!([{"rotulo": "Curso", "tipo": "pesquisa", "tabela": "curso"}, {"rotulo": "Aluno", "tipo": "pesquisa", "tabela": "aluno"}])); let r = ok("nn_salvar", &c, json!({"a": "curso", "b": "aluno", "rotulo": "Monitores"})); let nn = txt(&r, "id").to_owned();
    let (a, b) = (p("curso", json!({"nome": "Artes"})), p("curso", json!({"nome": "Biologia"}))); let (x, y) = (p("aluno", json!({"nome": "Xis", "curso": a})), p("aluno", json!({"nome": "Yara", "curso": b}))); ok("nn_associar", &c, json!({"relacao": nn, "a": b, "b": x}));
    let d = ok("ver_tabela", &c, json!({"tabela": "nota"})); let salva = |campo: &str, por: &str, rel: &str| -> Result<Value> { let mut f = d["formularios"][0].clone(); f["abas"][0]["secoes"][0]["campos"] = json!([{"nome": "nome"}, {"nome": "curso"}, {"nome": "aluno"}]); let i = if campo == "curso" { 1 } else { 2 }; f["abas"][0]["secoes"][0]["campos"][i]["filtro_por"] = json!({"coluna": por, "relacao": rel}); cmd("formulario_salvar", &c, json!({"tabela": "nota", "formulario": f})) };
    salva("aluno", "curso", "curso").unwrap(); salva("aluno", "curso", &format!("nn:{nn}")).unwrap(); salva("curso", "aluno", "de:aluno.curso").unwrap(); for (q, m) in [("nn:zero", "N:N"), ("de:aluno.nome", "não liga"), ("de:nota.curso", "não liga")] { assert!(format!("{:#}", salva("curso", "aluno", q).unwrap_err()).contains(m), "{q}") }
    let q = |t: &str, f: Value| lista(&ok("consultar", &c, json!({"tabela": t, "filtro": {"condicoes": [f]}})), "registros").iter().map(|r| txt(r, "nome").to_owned()).collect::<Vec<_>>(); assert_eq!(q("aluno", json!({"relacionada": {"nn": nn}, "condicoes": [{"coluna": "_id", "op": "em", "valor": [b]}]})), ["Xis"]); assert_eq!(q("curso", json!({"relacionada": {"tabela": "aluno", "coluna": "curso"}, "condicoes": [{"coluna": "_id", "op": "em", "valor": [y]}]})), ["Biologia"]);
}
