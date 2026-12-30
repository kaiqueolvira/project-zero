//! Provas do que o app já fazia sem teste próprio. O número no comentário é o do inventário (docs/power/dados.md).
use super::*;
fn maq() -> Ctx { Ctx { dir: std::env::temp_dir().join(format!("so-dad-{}", novo_id("t"))).join("dados"), headless: true } }
fn cmd(n: &str, c: &Ctx, a: Value) -> Result<Value> { (app().cmds.iter().find(|k| k.name == n).unwrap().run)(c, &a) }
fn ok(n: &str, c: &Ctx, a: Value) -> Value { cmd(n, c, a.clone()).unwrap_or_else(|e| panic!("{n} {a}: {e:#}")) }
fn tb(c: &Ctx, r: &str, cs: Value) { ok("tabela_salvar", c, json!({"rotulo": r, "plural": format!("{r}s"), "colunas": cs})); }
fn col(c: &Ctx, t: &str, k: Value) -> Value { ok("coluna_salvar", c, json!({"tabela": t, "coluna": k})) }
fn poe(c: &Ctx, t: &str, v: Value) -> String { txt(&ok("salvar_registro", c, json!({"tabela": t, "valores": v})), "id").to_owned() }
fn nomes(c: &Ctx, t: &str, f: Value) -> Vec<String> { let mut v: Vec<String> = lista(&ok("consultar", c, json!({"tabela": t, "filtro": f})), "registros").iter().map(|r| txt(r, "nome").to_owned()).collect(); v.sort(); v }
fn um(k: &str, op: &str, v: Value) -> Value { json!({"juncao": "e", "condicoes": [{"coluna": k, "op": op, "valor": v}]}) }
fn dia(n: i64) -> String { (chrono::Local::now().date_naive() + chrono::Duration::days(n)).format("%Y-%m-%d").to_string() }

#[test]
fn numeracao_com_data_e_troca_de_formato() { // 187 196
    let c = maq(); tb(&c, "Nota", json!([{"rotulo": "Código", "tipo": "autonumeracao", "mascara": "NF-{DATAUTC:yyyyMMdd}-{SEQ:000}", "proximo": 7}])); let ler = |id: &str| txt(&ok("ler_registro", &c, json!({"tabela": "nota", "id": id}))["registro"], "codigo").to_owned(); let utc = |f: &str| chrono::Utc::now().format(f).to_string();
    let a = poe(&c, "nota", json!({"nome": "a"})); assert_eq!(ler(&a), format!("NF-{}-007", utc("%Y%m%d")));
    for (m, f) in [("yyyy-MM-dd", "%Y-%m-%d"), ("yyMM", "%y%m"), ("dd/MM/yyyy", "%d/%m/%Y")] { col(&c, "nota", json!({"nome": "codigo", "tipo": "autonumeracao", "mascara": format!("{{DATAUTC:{m}}}/{{SEQ:0}}")})); let i = poe(&c, "nota", json!({"nome": m})); assert!(ler(&i).starts_with(&format!("{}/", utc(f))), "{m}: {}", ler(&i)); }
    assert_eq!(ler(&a), format!("NF-{}-007", utc("%Y%m%d")), "o que já existe não muda");
}
#[test]
fn relacoes_repetidas_editadas_e_excluidas() { // 126 281 282 291 304
    let c = maq(); tb(&c, "Pessoa", json!([])); tb(&c, "Venda", json!([{"rotulo": "Cliente", "tipo": "pesquisa", "tabela": "pessoa", "ao_excluir": "limpar"}, {"rotulo": "Vendedor", "tipo": "pesquisa", "tabela": "pessoa", "ao_excluir": "limpar"}])); let (a, b) = (poe(&c, "pessoa", json!({"nome": "Ana"})), poe(&c, "pessoa", json!({"nome": "Bia"}))); let v = poe(&c, "venda", json!({"nome": "V1", "cliente": a, "vendedor": b}));
    let f = ok("ver_tabela", &c, json!({"tabela": "pessoa"})); assert_eq!(lista(&f, "filhas").iter().map(|x| txt(x, "nome_relacao")).collect::<Vec<_>>(), ["pessoa_venda_cliente", "pessoa_venda_vendedor"]); assert_eq!(nomes(&c, "venda", um("cliente.nome", "=", json!("Ana"))), ["V1"]); assert!(nomes(&c, "venda", um("vendedor.nome", "=", json!("Ana"))).is_empty());
    col(&c, "venda", json!({"nome": "cliente", "tipo": "pesquisa", "tabela": "pessoa", "rotulo": "Comprador", "descricao": "quem paga"})); let k = coluna(&ok("ver_tabela", &c, json!({"tabela": "venda"})), "cliente").unwrap().clone(); assert!(k["rotulo"] == "Comprador" && k["descricao"] == "quem paga" && k["nome_relacao"] == "pessoa_venda_cliente"); assert!(cmd("coluna_salvar", &c, json!({"tabela": "venda", "coluna": {"nome": "cliente", "tipo": "pesquisa", "tabela": "venda", "rotulo": "X"}})).is_err(), "o destino não muda");
    ok("excluir_registros", &c, json!({"tabela": "pessoa", "ids": [b]})); let r = ok("ler_registro", &c, json!({"tabela": "venda", "id": v})); assert!(r["registro"]["vendedor"].is_null() && r["registro"]["cliente"] == json!(a), "limpou só o vínculo {r}");
    assert!(cmd("tabela_excluir", &c, json!({"tabela": "pessoa", "confirmar": true})).is_err()); ok("coluna_excluir", &c, json!({"tabela": "venda", "coluna": "vendedor"})); assert_eq!(lista(&ok("ver_tabela", &c, json!({"tabela": "pessoa"})), "filhas").len(), 1, "a relação sai com a pesquisa"); ok("coluna_excluir", &c, json!({"tabela": "venda", "coluna": "cliente"})); ok("tabela_excluir", &c, json!({"tabela": "pessoa", "confirmar": true}));
}
#[test]
fn escolha_padrao_descricao_e_opcao_retirada() { // 43 263 272
    let c = maq(); ok("tabela_salvar", &c, json!({"rotulo": "Chamado", "plural": "Chamados", "descricao": "Pedidos de ajuda", "colunas": [{"rotulo": "Fase", "tipo": "escolha", "opcoes": [{"rotulo": "Novo"}, {"rotulo": "Feito"}], "padrao": "Novo"}]})); assert_eq!(ok("ver_tabela", &c, json!({"tabela": "chamado"}))["descricao"], "Pedidos de ajuda"); ok("tabela_salvar", &c, json!({"tabela": "chamado", "rotulo": "Chamado", "descricao": "Outra"})); assert_eq!(ok("ver_tabela", &c, json!({"tabela": "chamado"}))["descricao"], "Outra");
    let a = poe(&c, "chamado", json!({"nome": "a"})); poe(&c, "chamado", json!({"nome": "b", "fase": "Feito"})); assert_eq!(nomes(&c, "chamado", um("fase", "=", json!("Novo"))), ["a"]); assert!(cmd("coluna_salvar", &c, json!({"tabela": "chamado", "coluna": {"nome": "fase", "rotulo": "Fase", "tipo": "escolha", "opcoes": [{"rotulo": "Feito"}], "padrao": "Novo"}})).is_err(), "padrão que saiu da lista");
    col(&c, "chamado", json!({"nome": "fase", "rotulo": "Fase", "tipo": "escolha", "opcoes": [{"rotulo": "Feito"}], "padrao": null})); let r = ok("ler_registro", &c, json!({"tabela": "chamado", "id": a})); assert!(r["registro"]["fase"] == "novo", "o registro guarda o valor que saiu: {r}"); assert!(cmd("salvar_registro", &c, json!({"tabela": "chamado", "valores": {"nome": "z", "fase": "Novo"}})).is_err(), "e ninguém mais usa a opção");
}
#[test]
fn chave_por_tipo_de_coluna() { // 316
    let c = maq(); tb(&c, "Loja", json!([])); let l = poe(&c, "loja", json!({"nome": "L1"})); tb(&c, "Item", json!([{"rotulo": "Dec", "tipo": "decimal"}, {"rotulo": "Int", "tipo": "inteiro"}, {"rotulo": "Quando", "tipo": "datahora"}, {"rotulo": "Loja", "tipo": "pesquisa", "tabela": "loja"}, {"rotulo": "Cor", "tipo": "escolha", "opcoes": [{"rotulo": "Azul"}, {"rotulo": "Verde"}]}, {"rotulo": "Sku", "tipo": "texto"}]));
    for (k, v, w) in [("dec", json!(1.5), json!(2.5)), ("int", json!(3), json!(4)), ("quando", json!("2026-01-02T10:00"), json!("2026-01-02T11:00")), ("loja", json!(l), Value::Null), ("cor", json!("Azul"), json!("Verde")), ("sku", json!("a"), json!("b"))] {
        ok("chave_salvar", &c, json!({"tabela": "item", "nome": k, "colunas": [k]})); poe(&c, "item", json!({"nome": "1", k: v})); assert!(cmd("salvar_registro", &c, json!({"tabela": "item", "valores": {"nome": "2", k: v}})).is_err(), "{k} repetido"); if !w.is_null() { poe(&c, "item", json!({"nome": "3", k: w})); } ok("chave_excluir", &c, json!({"tabela": "item", "nome": k})); }
}
#[test]
fn filtro_muitos_para_muitos_fiscal_e_cumulativa() { // 243 344 370-373 393
    let c = maq(); tb(&c, "Aluno", json!([])); tb(&c, "Turma", json!([{"rotulo": "Ano", "tipo": "inteiro"}])); let n = txt(&ok("nn_salvar", &c, json!({"a": "aluno", "b": "turma"})), "id").to_owned(); let (a, _b) = (poe(&c, "aluno", json!({"nome": "Ana"})), poe(&c, "aluno", json!({"nome": "Beto"}))); let (t, u) = (poe(&c, "turma", json!({"nome": "T", "ano": 1})), poe(&c, "turma", json!({"nome": "U", "ano": 2}))); ok("nn_associar", &c, json!({"relacao": n, "a": a, "b": t}));
    let f = |nao: bool, ano: i64| json!({"juncao": "e", "condicoes": [{"relacionada": {"nn": n}, "nao": nao, "juncao": "e", "condicoes": [{"coluna": "ano", "op": "=", "valor": ano}]}]}); assert_eq!(nomes(&c, "aluno", f(false, 1)), ["Ana"]); assert!(nomes(&c, "aluno", f(false, 2)).is_empty()); assert_eq!(nomes(&c, "aluno", f(true, 1)), ["Beto"]); let g = json!({"juncao": "e", "condicoes": [{"relacionada": {"nn": n}, "juncao": "e", "condicoes": []}]}); assert_eq!(nomes(&c, "turma", g), ["T"], "vale dos dois lados"); let _ = u;
    // períodos fiscais que rodam a partir de hoje
    ok("fiscal_salvar", &c, json!({"mes": 1, "dia": 1, "periodo": "anual"})); tb(&c, "Gasto", json!([{"rotulo": "Dia", "tipo": "data"}, {"rotulo": "Valor", "tipo": "moeda"}, {"rotulo": "Aluno", "tipo": "pesquisa", "tabela": "aluno"}])); let ano: i32 = dia(0)[..4].parse().unwrap(); for d in -2..=2 { poe(&c, "gasto", json!({"nome": format!("{d:+}"), "dia": format!("{}-06-15", ano + d), "valor": 10 + d, "aluno": a})); }
    for (op, v, r) in [("este_ano_fiscal", Value::Null, vec!["+0"]), ("ano_fiscal_passado", Value::Null, vec!["-1"]), ("proximo_ano_fiscal", Value::Null, vec!["+1"]), ("periodo_fiscal_passado", Value::Null, vec!["-1"]), ("proximo_periodo_fiscal", Value::Null, vec!["+1"]), ("ultimos_anos_fiscais", json!(2), vec!["-1", "-2"]), ("proximos_anos_fiscais", json!(2), vec!["+1", "+2"]), ("ultimos_periodos_fiscais", json!(1), vec!["-1"]), ("proximos_periodos_fiscais", json!(1), vec!["+1"])] { assert_eq!(nomes(&c, "gasto", um("dia", op, v)), r, "{op}"); }
    // cumulativa com várias condições na tabela ligada
    col(&c, "aluno", json!({"rotulo": "Gasto alto", "tipo": "acumulada", "tabela": "gasto", "op": "soma", "coluna": "valor", "filtro": {"juncao": "e", "condicoes": [{"coluna": "valor", "op": ">", "valor": 9}, {"coluna": "valor", "op": "<", "valor": 12}]}})); assert_eq!(ok("ler_registro", &c, json!({"tabela": "aluno", "id": a}))["registro"]["gasto_alto"].as_f64(), Some(21.0));
}
