//! Modo direto e dual, limite, relação limitada, integridade, agregações, filtro de valor e parâmetro ligado a coluna.
use super::testes::*;
use super::*;

fn r(mut x: Value) -> Value { x["relatorio"] = json!("R"); x }
fn dax1(c: &Ctx, f: &str) -> Value { let v = avaliar_dax(c, &r(json!({"consulta": format!("EVALUATE {{ {f} }}")}))).unwrap(); v["linhas"][0][0].clone() }
fn erro<T: std::fmt::Debug>(x: Result<T>) -> String { format!("{:#}", x.unwrap_err()) }
/// Tabela lida de um CSV pelo código M: a fonte pode mudar sem o relatório saber.
fn direta(c: &Ctx, d: &std::path::Path, nome: &str, csv: &str) -> std::path::PathBuf {
    let a = d.join(format!("{nome}.csv")); std::fs::write(&a, csv).unwrap(); let q = a.to_string_lossy().replace('\\', "\\"); passos::guarda_acessos(&c.dir, &[d.to_string_lossy().to_string()]).unwrap();
    editor::consulta_nova(c, &r(json!({"nome": nome, "codigo": format!("let F = Csv.Document(File.Contents(\"{q}\"), [Delimiter = \";\"]), C = Table.PromoteHeaders(F), T = Table.TransformColumnTypes(C, List.Transform(Table.ColumnNames(C), each {{_, if Text.StartsWith(_, \"V\") then type number else type text}})) in T")}))).unwrap(); a
}
fn passa_janela() { std::thread::sleep(std::time::Duration::from_millis(2100)) }
fn modo(c: &Ctx, t: &str, m: &str) -> Result<Value> { modos::modo_salvar(c, &r(json!({"tabelas": [t], "modo": m}))) }
fn cartao_(c: &Ctx, campo: Value) -> Value { consultar_visual(c, &r(json!({"visual": {"tipo": "cartao", "campos": {"valores": [campo]}}}))).unwrap() }

#[test]
fn direto_le_a_fonte_de_novo() {
    let (c, d) = base(); let a = direta(&c, &d, "Mov", "K;V\nP1;10\nP2;20\n"); assert_eq!(dax1(&c, "SUM(Mov[V])"), json!(30));
    std::fs::write(&a, "K;V\nP1;10\nP2;25\n").unwrap(); passa_janela(); assert_eq!(dax1(&c, "SUM(Mov[V])"), json!(30), "importada fica com a cópia");
    modo(&c, "Mov", "direto").unwrap(); assert_eq!(dax1(&c, "SUM(Mov[V])"), json!(35)); std::fs::write(&a, "K;V\nP1;10\nP2;26\nP3;4\n").unwrap(); passa_janela(); assert_eq!(dax1(&c, "SUM(Mov[V])"), json!(40), "sem atualizar");
    assert_eq!(cartao_(&c, json!({"tabela": "Mov", "coluna": "V", "op": "soma"}))["dados"]["cartoes"][0]["valor"], json!(40));
    // o que não usa a tabela direta não vai à fonte
    let n = modos::leituras(); passa_janela(); assert_eq!(dax1(&c, "SUM(Vendas[Valor])"), json!(455)); let _ = n;
    modos::opcoes(&c, &r(json!({"limite": 2}))).unwrap(); passa_janela(); let e = erro(avaliar_dax(&c, &r(json!({"consulta": "EVALUATE { SUM(Mov[V]) }"})))); assert!(e.contains("Mov"), "{e}"); let doc = Loja::new(&c).ler("R").unwrap(); let m = modelo::carregar(&doc, &c.dir).unwrap(); assert!(m.erros.iter().any(|e| txt(e, "erro").contains("passou do limite de 2")), "{:?}", m.erros);
    modos::opcoes(&c, &r(json!({"limite": 1000}))).unwrap(); let v = modo(&c, "Mov", "importar").unwrap(); assert_eq!(v["modo"], "importar"); std::fs::write(&a, "K;V\nP1;1\n").unwrap(); passa_janela(); assert_eq!(dax1(&c, "SUM(Mov[V])"), json!(40));
    // cópia guardada no relatório não tem fonte para reler
    assert!(erro(modo(&c, "Vendas", "direto")).contains("cópia guardada")); assert!(erro(modo(&c, "Cal", "direto")).contains("vem de consulta")); assert!(erro(modo(&c, "Mov", "nuvem")).contains("modo desconhecido"));
}
#[test]
fn dual_acompanha_a_direta() {
    let (c, d) = base(); let a = direta(&c, &d, "Dim", "K;Nome\nP1;um\nP2;dois\n"); let f = direta(&c, &d, "Fato", "K;V\nP1;1\nP2;2\n"); relacao_salvar(&c, &r(json!({"de": {"tabela": "Fato", "coluna": "K"}, "para": {"tabela": "Dim", "coluna": "K"}}))).unwrap(); modo(&c, "Dim", "dual").unwrap(); modo(&c, "Fato", "direto").unwrap(); assert_eq!(dax1(&c, "COUNTROWS(Dim)"), json!(2));
    std::fs::write(&a, "K;Nome\nP1;um\nP2;dois\nP3;tres\n").unwrap(); std::fs::write(&f, "K;V\nP1;1\nP2;2\nP3;4\n").unwrap(); passa_janela(); assert_eq!(dax1(&c, "COUNTROWS(Dim)"), json!(2), "sozinha responde a cópia"); assert_eq!(dax1(&c, "CALCULATE(SUM(Fato[V]), Dim[Nome] = \"tres\")"), json!(4), "junto da direta segue a fonte");
}
#[test]
fn relacao_limitada_e_integridade() {
    let (c, d) = base(); direta(&c, &d, "Mov", "K;V\nP1;10\nP9;5\n"); relacao_salvar(&c, &r(json!({"de": {"tabela": "Mov", "coluna": "K"}, "para": {"tabela": "Produtos", "coluna": "Produto"}}))).unwrap(); let linhas = |c: &Ctx| avaliar_dax(c, &r(json!({"consulta": "EVALUATE SUMMARIZECOLUMNS(Produtos[Produto], \"t\", SUM(Mov[V]))"}))).unwrap()["linhas"].clone();
    assert_eq!(linhas(&c).as_array().unwrap().len(), 2, "importadas: P1 e o branco"); let v = modo(&c, "Mov", "direto").unwrap(); assert_eq!(v["limitadas"].as_array().unwrap().len(), 1, "{v}"); assert_eq!(linhas(&c), json!([["P1", 10]]), "limitada não cria linha em branco");
    let e = avaliar_dax(&c, &r(json!({"consulta": "EVALUATE ADDCOLUMNS(Mov, \"c\", RELATED(Produtos[Categoria]))"}))); assert!(e.is_err(), "RELATED não atravessa");
    // mesma origem é regular; integridade tira o branco
    direta(&c, &d, "Dim", "K;Nome\nP1;um\n"); modo(&c, "Dim", "direto").unwrap(); let rl = relacao_salvar(&c, &r(json!({"de": {"tabela": "Mov", "coluna": "K"}, "para": {"tabela": "Dim", "coluna": "K"}}))).unwrap(); let q = || avaliar_dax(&c, &r(json!({"consulta": "EVALUATE SUMMARIZECOLUMNS(Dim[Nome], \"t\", SUM(Mov[V]))"}))).unwrap()["linhas"].as_array().unwrap().len(); assert_eq!(q(), 2);
    relacao_salvar(&c, &r(json!({"id": rl["id"], "de": rl["de"], "para": rl["para"], "integridade": true}))).unwrap(); assert_eq!(q(), 1, "junção interna"); let e = relacao_salvar(&c, &r(json!({"de": {"tabela": "Vendas", "coluna": "Produto"}, "para": {"tabela": "Produtos", "coluna": "Produto"}, "integridade": true}))); assert!(erro(e).contains("modo direto"));
}
#[test]
fn resumo_responde_no_lugar_do_detalhe() {
    let (c, d) = base(); let det = "K;Loja;V\nP1;a;10\nP1;b;20\nP2;a;30\nP3;b;40\n"; direta(&c, &d, "Mov", det); relacao_salvar(&c, &r(json!({"de": {"tabela": "Mov", "coluna": "K"}, "para": {"tabela": "Produtos", "coluna": "Produto"}}))).unwrap();
    // valores trocados de propósito: mostram quem respondeu
    direta(&c, &d, "Res", "K;VS;VN\nP1;1000;2\nP2;2000;1\nP3;3000;1\n"); let it = json!([{"coluna": "K", "funcao": "agrupar", "de_coluna": "K"}, {"coluna": "VS", "funcao": "soma", "de_coluna": "V"}, {"coluna": "VN", "funcao": "contagem", "de_coluna": "V"}]); let ag = |x: Value| modos::agregacoes_salvar(&c, &r(x));
    assert!(erro(ag(json!({"tabela": "Res", "detalhe": "Mov", "itens": it}))).contains("modo direto")); modo(&c, "Mov", "direto").unwrap(); ag(json!({"tabela": "Res", "detalhe": "Mov", "itens": it})).unwrap();
    assert_eq!(dax1(&c, "SUM(Mov[V])"), json!(6000)); assert_eq!(dax1(&c, "AVERAGE(Mov[V])"), json!(1500)); assert_eq!(dax1(&c, "CALCULATE(SUM(Mov[V]), Produtos[Categoria] = \"A\")"), json!(3000), "filtro da dimensão pela chave"); assert_eq!(dax1(&c, "CALCULATE(SUM(Mov[V]), Mov[K] = \"P2\")"), json!(2000)); assert_eq!(dax1(&c, "DISTINCTCOUNT(Mov[K])"), json!(3));
    assert_eq!(dax1(&c, "CALCULATE(SUM(Mov[V]), Mov[Loja] = \"a\")"), json!(40), "loja não está no resumo: vai ao detalhe"); assert_eq!(dax1(&c, "MAX(Mov[V])"), json!(40)); assert_eq!(dax1(&c, "SUMX(Mov, Mov[V])"), json!(100));
    // o visual usa o resumo e não lê a tabela detalhada
    passa_janela(); let v = consultar_visual(&c, &r(json!({"visual": {"tipo": "colunas", "campos": {"eixo": [{"tabela": "Produtos", "coluna": "Categoria"}], "valores": [{"tabela": "Mov", "coluna": "V", "op": "soma"}]}}}))).unwrap(); assert_eq!(v["dados"]["series"][0]["valores"], json!([3000.0, 3000.0]), "{}", v["dados"]); assert!(v["agregacoes"].as_u64().unwrap() >= 2);
    std::fs::remove_file(d.join("Mov.csv")).unwrap(); passa_janela(); assert_eq!(cartao_(&c, json!({"tabela": "Mov", "coluna": "V", "op": "soma"}))["dados"]["cartoes"][0]["valor"], json!(6000), "a fonte do detalhe nem existe mais"); std::fs::write(d.join("Mov.csv"), det).unwrap();
    // validações
    let e = |x: Value| erro(ag(json!({"tabela": "Res", "detalhe": "Mov", "itens": x}))); assert!(e(json!([{"coluna": "K", "funcao": "soma", "de_coluna": "V"}])).contains("tipos precisam ser iguais")); assert!(e(json!([{"coluna": "VS", "funcao": "soma", "de_coluna": "V"}, {"coluna": "VN", "funcao": "soma", "de_coluna": "V"}])).contains("duas vezes")); assert!(e(json!([{"coluna": "K", "funcao": "agrupar", "de_coluna": "K"}])).contains("pelo menos uma"));
    direta(&c, &d, "Res2", "K;VS\nP1;1\n"); assert!(erro(ag(json!({"tabela": "Res2", "detalhe": "Res", "itens": [{"coluna": "VS", "funcao": "soma", "de_coluna": "VS"}]}))).contains("modo direto")); assert!(erro(modo(&c, "Mov", "importar")).contains("detalhada")); assert!(erro(modo(&c, "Res", "direto")).contains("importada"));
    // precedência: o maior vem antes
    ag(json!({"tabela": "Res2", "detalhe": "Mov", "precedencia": 5, "itens": [{"coluna": "VS", "funcao": "soma", "de_coluna": "V"}]})).unwrap(); assert_eq!(dax1(&c, "SUM(Mov[V])"), json!(1)); assert_eq!(dax1(&c, "CALCULATE(SUM(Mov[V]), Mov[K] = \"P2\")"), json!(2000), "não agrupa por K: passa ao seguinte");
    let i = avaliar_dax(&c, &r(json!({"consulta": "EVALUATE INFO.ALTERNATEOFDEFINITIONS()"}))).unwrap(); assert_eq!(i["linhas"].as_array().unwrap().len(), 4, "{i}");
    ag(json!({"tabela": "Res", "excluir": true})).unwrap(); ag(json!({"tabela": "Res2", "excluir": true})).unwrap(); assert_eq!(dax1(&c, "SUM(Mov[V])"), json!(100));
}
#[test]
fn resumo_criado_do_uso() {
    let (c, d) = base(); direta(&c, &d, "Mov", "K;Loja;V\nP1;a;10\nP1;b;20\nP1;a;5\nP2;a;30\nP9;b;40\n"); relacao_salvar(&c, &r(json!({"de": {"tabela": "Mov", "coluna": "K"}, "para": {"tabela": "Produtos", "coluna": "Produto"}}))).unwrap(); modo(&c, "Mov", "direto").unwrap(); medida_salvar(&c, &r(json!({"tabela": "Mov", "nome": "Médio", "formula": "AVERAGE(Mov[V])"}))).unwrap(); let p = Loja::new(&c).ler("R").unwrap()["paginas"][0]["id"].clone();
    visual_salvar(&c, &r(json!({"pagina": p, "visuais": [{"tipo": "colunas", "campos": {"eixo": [{"tabela": "Mov", "coluna": "Loja"}], "valores": [{"medida": "Médio"}]}}]}))).unwrap(); let v = modos::agregacoes_auto(&c, &r(json!({"tabela": "Mov"}))).unwrap(); assert_eq!((&v["agrupa"], &v["linhas"], &v["detalhe"]), (&json!(["K", "Loja"]), &json!(4), &json!(5)), "{v}"); assert_eq!(v["resume"], json!(["soma de V", "contagem de V"]));
    assert_eq!(dax1(&c, "CALCULATE(AVERAGE(Mov[V]), Mov[Loja] = \"a\")"), json!(15)); assert_eq!(dax1(&c, "COUNTROWS(Mov)"), json!(5)); let d2 = Loja::new(&c).ler("R").unwrap(); assert_eq!(d2["config_tabelas"]["Resumo de Mov"]["oculta"], true);
    // o resumo muda só na atualização, e a direta na hora
    std::fs::write(d.join("Mov.csv"), "K;Loja;V\nP1;a;100\n").unwrap(); passa_janela(); assert_eq!(dax1(&c, "SUM(Mov[V])"), json!(105)); assert_eq!(dax1(&c, "SUMX(Mov, Mov[V])"), json!(100)); atualizar(&c, &r(json!({}))).unwrap(); assert_eq!(dax1(&c, "SUM(Mov[V])"), json!(100));
}
#[test]
fn filtro_de_valor_combinado() {
    let (c, _d) = base(); medida_salvar(&c, &r(json!({"tabela": "Vendas", "nome": "Sem ano", "formula": "CALCULATE([Total], REMOVEFILTERS(Cal[Ano]))"}))).unwrap();
    // 2024 só tem janeiro e fevereiro no filtro de meses 1 a 3 com venda; tirar o ano não pode soltar os meses que 2025 não tinha no filtro
    let f = json!([{"tabela": "Cal", "coluna": "Ano", "conds": [{"op": "=", "valor": 2024}]}, {"tabela": "Cal", "coluna": "Date", "conds": [{"op": ">=", "valor": "2024-02-01"}]}]); let v = |c: &Ctx| consultar_visual(c, &r(json!({"visual": {"tipo": "cartao", "campos": {"valores": [{"medida": "Sem ano"}]}}, "selecao": f}))).unwrap()["dados"]["cartoes"][0]["valor"].clone();
    assert_eq!(v(&c), json!(50), "combinado: as datas ficam presas às de 2024"); modos::opcoes(&c, &r(json!({"filtro_valor": "independente"}))).unwrap(); assert_eq!(v(&c), json!(355), "independente: de fevereiro de 2024 em diante"); assert!(erro(modos::opcoes(&c, &r(json!({"filtro_valor": "x"})))).contains("independente"));
}
#[test]
fn parametro_ligado_a_coluna() {
    let (c, d) = base(); let a = d.join("Lojas.csv"); std::fs::write(&a, "K;V\nP1;10\nP2;20\nP3;40\n").unwrap(); passos::guarda_acessos(&c.dir, &[d.to_string_lossy().to_string()]).unwrap();
    editor::parametro_salvar(&c, &r(json!({"nome": "Qual", "tipo_dado": "texto", "valor": "P1"}))).unwrap(); let cod = |f: &str| format!("let T = Table.PromoteHeaders(Csv.Document(File.Contents(\"{}\"), [Delimiter = \";\"])), N = Table.TransformColumnTypes(T, {{{{\"V\", type number}}}}), F = Table.SelectRows(N, each {f}) in F", a.to_string_lossy()); editor::consulta_nova(&c, &r(json!({"nome": "Lojas", "codigo": cod("[K] = Qual")}))).unwrap();
    let liga = |x: Value| { let mut b = r(json!({"tabela": "Produtos", "coluna": "Produto", "parametro": "Qual"})); for (k, v) in x.as_object().unwrap() { b[k] = v.clone() } modos::parametro_coluna(&c, &b) }; assert!(erro(liga(json!({}))).contains("modo direto")); modo(&c, "Lojas", "direto").unwrap(); assert!(erro(liga(json!({"tabela": "Lojas", "coluna": "K"}))).contains("não usa o parâmetro")); liga(json!({})).unwrap();
    let v = |vs: Value| consultar_visual(&c, &r(json!({"visual": {"tipo": "cartao", "campos": {"valores": [{"tabela": "Lojas", "coluna": "V", "op": "soma"}]}}, "selecao": [{"tabela": "Produtos", "coluna": "Produto", "conds": [{"op": "em", "valor": vs}]}]}))).unwrap()["dados"]["cartoes"][0]["valor"].clone();
    assert_eq!(v(json!(["P3"])), json!(40)); assert_eq!(v(json!(["P2"])), json!(20)); assert_eq!(dax1(&c, "SUM(Lojas[V])"), json!(10), "sem escolha vale o padrão"); assert!(erro(liga(json!({"tabela": "Vendas", "coluna": "Produto"}))).contains("já está ligado"));
    // vários valores viram lista; um deles significa todos
    Loja::new(&c).editar("R", |d| { for q in arr(d, "consultas") { if q["nome"] == "Lojas" { q["fonte"]["codigo"] = json!(cod("List.Contains(if Value.Is(Qual, type list) then Qual else {Qual}, [K])")); q["etapas"] = json!([]) } } Ok(()) }).unwrap(); liga(json!({"varios": true})).unwrap(); assert_eq!(v(json!(["P2", "P3"])), json!(60));
    liga(json!({"parametro": ""})).unwrap(); assert_eq!(v(json!(["P3"])), json!(10));
}
