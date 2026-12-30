//! Prova de paridade, sexta parte: fórmulas, variáveis, condições, rigor, gatilhos e limites. O número é o da função na lista de docs/power/agentes.md.
use super::{testes::*, *};
struct Ve(Vec<String>);
impl Ve {
    fn v(&mut self, ok: bool, n: &str, x: impl std::fmt::Display) { if !ok { self.0.push(format!("{n}: {}", x.to_string().chars().take(700).collect::<String>())) } }
    fn igual(&mut self, a: &str, b: &str, n: &str) { self.v(a == b, n, format!("veio «{a}», esperava «{b}»")) }
    fn erro(&mut self, r: Result<Value>, p: &str, n: &str) { let t = match &r { Ok(_) => "passou".to_owned(), Err(x) => format!("{x:#}") }; self.v(r.is_err() && t.contains(p), n, t) }
}
impl Drop for Ve { fn drop(&mut self) { if !std::thread::panicking() { assert!(self.0.is_empty(), "\n{}", self.0.join("\n")) } } }
fn a(mut x: Value) -> Value { x["agente"] = json!("Loja"); x }
use crate::ia::falsa;
fn n(l: &Value) -> usize { l.as_array().map_or(0, Vec::len) }
fn no(t: &str, p: Value) -> Value { json!({"tipo": t, "params": p}) }
fn nova(k: &Cena) -> Cena { let r = iniciar(&k.c, &a(json!({}))).unwrap(); Cena { id: txt(&r, "conversa").to_owned(), c: Ctx { dir: k.c.dir.clone(), headless: true } } }
fn b64(b: &[u8]) -> String { use base64::Engine; base64::engine::general_purpose::STANDARD.encode(b) }
fn doc(k: &Cena) -> Value { Loja::new(&k.c).ler("Loja").unwrap() }
/// Cada linha é uma fórmula que tem de dar verdadeiro dentro de um nó do agente.
fn formulas(e: &mut Ve, l: &[(&str, &str)]) {
    let k = Cena::com(json!({"topicos": l.iter().enumerate().map(|(i, (_, f))| top(&format!("F{i}"), &format!("conferir caso{i}x"), json!([no("definir", json!({"var": "r", "valor": format!("=If({f}, \"certo\", \"errado\")")})), msg("{r}")]))).collect::<Vec<_>>()}));
    for (i, (n, f)) in l.iter().enumerate() { let t = nova(&k).diz(&format!("conferir caso{i}x")); e.igual(&t, "certo", &format!("{n} {f}")) } fim(&k.c);
}

#[test]
fn formulas_do_agente() {
    let mut e = Ve(vec![]);
    formulas(&mut e, &[("304", "Round(2.345, 2) = 2.35"), ("305", "Text(1234.5, \"0.00\") = \"1234,50\" || Text(1234.5, \"0.00\") = \"1234.50\""), ("305", "Concat([1,2,3], Text(Value), \"-\") = \"1-2-3\""), ("305", "Concatenate(\"a\", \"b\") = \"ab\""), ("305", "Len(Lower(\"ABC\") & Upper(\"d\")) = 4"), ("305", "Proper(\"ana maria\") = \"Ana Maria\""), ("305", "IsMatch(\"AB12\", \"[A-Z]{2}\\d{2}\")"), ("305", "Match(\"cep 50000\", \"\\d+\").FullMatch = \"50000\""), ("305", "CountRows(MatchAll(\"1 e 22\", \"\\d+\")) = 2"), ("305", "StartsWith(\"casa\", \"ca\") && EndsWith(\"casa\", \"sa\")"), ("305", "Find(\"s\", \"casa\") = 3"), ("305", "Replace(\"casa\", 1, 2, \"me\") = \"mesa\""), ("305", "Substitute(\"a-b-c\", \"-\", \"+\") = \"a+b+c\""),
        ("306", "Boolean(\"true\") && Not(false) && Or(false, true) && And(true, true)"), ("306", "Switch(2, 1, \"um\", 2, \"dois\") = \"dois\""),
        ("307", "Decimal(\"1.5\") + Float(\"2\") = 3.5"), ("307", "Value(\"10\") = 10"), ("307", "Int(-2.5) = -3 && Trunc(-2.5) = -2"), ("307", "RoundDown(2.99, 1) = 2.9 && RoundUp(2.91, 1) = 3"),
        ("308", "Count([1,2]) = 2 && CountA([\"a\", \"b\"]) = 2 && CountIf([1,2,3], Value > 1) = 2 && CountRows([1,2,3]) = 3"), ("308", "Sum(ForAll([1,2], Value * 2), Value) = 6"), ("308", "First([5,6]).Value = 5 && Last([5,6]).Value = 6 && Index([5,6], 2).Value = 6"), ("308", "CountRows(FirstN([1,2,3], 2)) = 2 && First(LastN([1,2,3], 2)).Value = 2"), ("308", "CountRows(Filter([1,2,3], Value >= 2)) = 2"), ("308", "LookUp([{n: 1, t: \"a\"}, {n: 2, t: \"b\"}], n = 2).t = \"b\""), ("308", "CountRows(Search([{t: \"tela\"}, {t: \"flex\"}], \"tel\", t)) = 1"), ("308", "JSON({a: 1}) = \"{\"\"a\"\":1}\""), ("308", "Value(ParseJSON(\"{\"\"a\"\": 7}\").a) = 7"),
        ("309", "Year(Date(2026, 3, 5)) = 2026 && Month(Date(2026, 3, 5)) = 3 && Day(Date(2026, 3, 5)) = 5"), ("309", "Hour(DateTime(2026, 3, 5, 14, 30, 9)) = 14 && Minute(DateTime(2026, 3, 5, 14, 30, 9)) = 30 && Second(DateTime(2026, 3, 5, 14, 30, 9)) = 9"), ("309", "Hour(Time(8, 5, 0)) = 8"), ("309", "DateValue(\"2026-03-05\") = Date(2026, 3, 5)"), ("309", "Minute(TimeValue(\"08:45\")) = 45"), ("309", "Hour(DateTimeValue(\"2026-03-05T14:30:00\")) = 14"), ("309", "Weekday(Date(2026, 12, 27)) = 1"), ("309", "IsToday(Now()) && IsToday(Today()) && IsUTCToday(UTCNow()) && Year(UTCToday()) >= 2026"), ("309", "DateAdd(Date(2026, 1, 31), 1, TimeUnit.Days) = Date(2026, 2, 1)"), ("309", "DateDiff(Date(2026, 1, 1), Date(2026, 1, 31), TimeUnit.Days) = 30"), ("309", "Abs(TimeZoneOffset()) <= 840"),
        ("310", "IsBlank(Blank()) && Coalesce(Blank(), 3) = 3 && IsEmpty([])"), ("310", "IfError(1/0, 9) = 9 && IsError(1/0)"), ("310", "IsBlankOrError(1/0) && IsBlankOrError(Blank())"), ("310", "IfError(Error(\"falhou\"), \"pego\") = \"pego\""),
        ("311", "{a: \"x\", b: true, c: 1.5}.c = 1.5 && CountRows(Table({a: 1}, {a: 2})) = 2"),
        ("563", "Hour(DateAdd(DateTime(2026, 3, 5, 15, 0, 0), -180, TimeUnit.Minutes)) = 12"),
        ("290", "Sistema.Agente = \"Loja\" && Len(Sistema.AgenteId) > 0 && Len(Sistema.AgenteEsquema) > 0"), ("291", "Len(Sistema.Conversa) > 10 && Sistema.EmTeste && IsNumeric(Sistema.FusoMinutos)"), ("300", "Sistema.Atividade.De.Id = \"usuario\" && Sistema.Atividade.Para.Nome = \"Loja\"")]);
}

#[test]
fn tipos_de_variavel_e_condicoes_por_tipo() {
    let mut e = Ve(vec![]); let v = |n: &str, t: &str, p: &str| json!({"nome": n, "tipo": t, "padrao": p});
    let casos: Vec<(&str, &str, &str, bool)> = vec![("Global.t", "igual", "azul", true), ("Global.t", "diferente", "azul", false), ("Global.t", "contem", "zu", true), ("Global.t", "nao_contem", "zu", false), ("Global.t", "comeca", "az", true), ("Global.t", "termina", "ul", true), ("Global.n", "maior", "9", true), ("Global.n", "menor", "9", false), ("Global.n", "maior_igual", "10", true), ("Global.n", "menor_igual", "10", true), ("Global.nada", "vazio", "", true), ("Global.t", "nao_vazio", "", true), ("Global.nada", "nao_vazio", "", false), ("Global.l", "igual", "true", true), ("Global.d", "maior", "2026-01-01", true), ("Global.d", "menor", "2026-01-01", false)];
    let mut ts: Vec<Value> = casos.iter().enumerate().map(|(i, (x, op, b, _))| top(&format!("C{i}"), &format!("conferir caso{i}x"), json!([{"tipo": "condicao", "ramos": [{"nome": "Sim", "condicao": {"juncao": "e", "itens": [{"a": x, "op": op, "b": b}]}, "acoes": [msg("sim")]}, {"nome": "Senão", "senao": true, "acoes": [msg("não")]}]}]))).collect();
    ts.push(top("Tipos", "ver tipos", json!([msg("{Global.n + 1}/{Upper(Global.t)}/{If(Global.l, \"s\", \"n\")}/{Year(Global.d)}/{CountRows(Global.tb)}/{Global.rg.cor}/{If(IsBlank(Global.nada), \"vazio\", \"cheio\")}")])));
    let k = Cena::com(json!({"topicos": ts, "variaveis": [v("t", "texto", "azul"), v("n", "numero", "10"), v("l", "logico", "true"), v("d", "data", "2026-03-05"), v("tb", "tabela", "[{\"a\":1},{\"a\":2}]"), v("rg", "registro", "{\"cor\":\"verde\"}"), v("nada", "texto", "")]}));
    e.igual(&k.diz("ver tipos"), "11/AZUL/s/2026/2/verde/vazio", "277"); for (i, (x, op, b, s)) in casos.iter().enumerate() { e.igual(&nova(&k).diz(&format!("conferir caso{i}x")), if *s { "sim" } else { "não" }, &format!("197 {x} {op} {b}")) } fim(&k.c);
}

#[test]
fn rigor_em_cinco_niveis_e_topico_do_sistema() {
    let mut e = Ve(vec![]); let k = Cena::com(json!({"modelo": "atendimento"})); conhecimento_adicionar(&k.c, &a(json!({"nome": "Entrega", "texto": "O prazo de entrega para capitais é de cinco dias úteis."}))).unwrap();
    let mut n = vec![]; for m in ["minima", "baixa", "media", "alta", "maxima"] { alterar(&k.c, &a(json!({"ia": {"moderacao": m}}))).unwrap(); e.v(doc(&k)["ia"]["moderacao"] == m, "1059 guarda", m); n.push(saber::nivel(&doc(&k), "")) } e.v(n.windows(2).all(|w| w[0] < w[1]), "1059 cada nível é mais rígido", format!("{n:?}")); e.erro(alterar(&k.c, &a(json!({"ia": {"moderacao": "total"}}))), "maxima", "1059 nível desconhecido");
    let d = doc(&k); let id = |s: &str| lista(&d, "topicos").iter().find(|t| txt(t, "sistema") == s).map(|t| t["id"].clone()); for s in ["inicio", "desconhecido", "erro", "escalar"] { if let Some(i) = id(s) { e.erro(topico_excluir(&k.c, &a(json!({"topico": i}))), "desligue", &format!("1197 {s}")); topico_salvar(&k.c, &a(json!({"topico": i, "ativo": false}))).unwrap(); e.v(lista(&doc(&k), "topicos").iter().any(|t| t["id"] == i && t["ativo"] == false), "1197 desliga", s) } else { e.v(false, "1197 falta o tópico", s) } }
    if let Some(i) = id("despedida") { e.v(topico_excluir(&k.c, &a(json!({"topico": i}))).is_ok(), "94 a despedida pode sair", "") } fim(&k.c);
}

#[test]
fn busca_filtra_por_tipo_e_limites_do_filho() {
    let mut e = Ve(vec![]); let k = Cena::com(json!({"topicos": [top("Prazo no tópico", "x", json!([]))]})); conhecimento_adicionar(&k.c, &a(json!({"nome": "Prazo no texto", "texto": "x"}))).unwrap(); let fe = ferr::ferramenta_salvar(&k.c, &a(json!({"tipo": "cliente", "nome": "Prazo na ferramenta", "descricao": "abre", "config": {"evento": "m"}}))).unwrap(); ferr::filho_salvar(&k.c, &a(json!({"nome": "Prazo no filho", "descricao": "d", "instrucoes": "i"}))).unwrap();
    let b = |t: &str| autoria::procurar(&k.c, &a(json!({"texto": "prazo", "tipo": t}))).unwrap(); for (t, nome) in [("topico", "Prazo no tópico"), ("conhecimento", "Prazo no texto"), ("ferramenta", "Prazo na ferramenta"), ("filho", "Prazo no filho")] { let r = b(t); e.v(n(&r) == 1 && r[0]["nome"] == nome, &format!("40 {t}"), &r) } e.v(n(&b("")) == 4, "40 sem filtro traz tudo", b("")); e.v(b("ferramenta")[0]["id"] == fe["id"], "40 leva ao item", "");
    let f = |x: Value| ferr::filho_salvar(&k.c, &a(x)); e.v(f(json!({"nome": "a".repeat(42), "descricao": "d".repeat(1024), "instrucoes": "i".repeat(20_000)})).is_ok(), "1190 no limite", ""); e.erro(f(json!({"nome": "b".repeat(43), "descricao": "d", "instrucoes": "i"})), "42", "1190 nome"); e.erro(f(json!({"nome": "c", "descricao": "d".repeat(1025), "instrucoes": "i"})), "descrição", "1190 descrição"); e.erro(f(json!({"nome": "c", "descricao": "d", "instrucoes": "i".repeat(20_001)})), "instruções", "1190 instruções");
    ferr::ferramenta_salvar(&k.c, &a(json!({"id": fe["id"], "nome": "Outro nome", "descricao": "outra"}))).unwrap(); e.v(doc(&k)["ferramentas"][0]["nome"] == "Outro nome", "1082 edita", ""); ferr::ferramenta_excluir(&k.c, &a(json!({"id": fe["id"]}))).unwrap(); e.v(lista(&doc(&k), "ferramentas").is_empty(), "1083 remove", ""); fim(&k.c);
}

#[test]
fn gatilho_na_mesma_conversa_ou_em_outra() {
    let mut e = Ve(vec![]); let k = Cena::com(json!({"topicos": [gat_msg()]})); alterar(&k.c, &a(json!({"ia": {"orquestra": true}}))).unwrap(); let g = |x: Value| gatilhos::gatilho_salvar(&k.c, &a(x)); let f = g(json!({"nome": "Hora", "tipo": "recorrencia", "params": {"a_cada": 1, "unidade": "dia"}, "mensagem": "oi", "sessao": "mesma", "ativo": false})).unwrap(); let fl = txt(&f, "fluxo").to_owned();
    e.v(gatilhos::gatilhos(&k.c, &a(json!({}))).unwrap()[0]["sessao"] == "mesma", "1122 guarda a escolha", ""); autoria::publicar(&k.c, &a(json!({}))).unwrap(); let raiz = k.c.dir.parent().unwrap().to_path_buf(); let vai = |s: &str| gatilhos::de_fluxo(&raiz, "Loja", "oi", s, &fl).unwrap()["conversa"].clone();
    let (x, y) = (vai("mesma"), vai("mesma")); e.v(x == y, "1122 a mesma conversa", format!("{x} {y}")); let c = motor::ler(&k.c, x.as_str().unwrap()).unwrap(); e.v(lista(&c, "msgs").iter().filter(|m| txt(m, "de") == "pessoa" && m["gatilho"] == true).count() == 2, "1122 dois eventos na conversa", &c["msgs"]); std::thread::sleep(std::time::Duration::from_millis(5)); let z = vai(""); e.v(z != x, "1122 conversa nova", &z); g(json!({"fluxo": fl, "sessao": "nova"})).unwrap(); e.v(gatilhos::gatilhos(&k.c, &a(json!({}))).unwrap()[0]["sessao"] == "nova", "1122 volta a abrir outra", ""); e.erro(g(json!({"fluxo": fl, "sessao": "x"})), "nova ou mesma", "1122 valor errado"); fim(&k.c);
}
fn gat_msg() -> Value { json!({"nome": "Eco", "gatilho": {"tipo": "mensagem"}, "nos": [msg("ouvi {Sistema.Mensagem}")]}) }

#[test]
fn arquivos_e_grupos() {
    let mut e = Ve(vec![]); let k = Cena::com(json!({"topicos": []})); let t = |n: &str, b: &[u8]| saber::texto_de(n, b).unwrap_or_else(|x| format!("ERRO {x}")); for (n, b) in [("a.txt", "maçã"), ("a.md", "maçã"), ("a.log", "maçã"), ("a.html", "<p>maçã</p>"), ("a.htm", "<p>maçã</p>"), ("a.csv", "fruta\nmaçã"), ("a.xml", "<x>maçã</x>"), ("a.json", "{\"f\":\"maçã\"}"), ("a.yaml", "f: maçã"), ("a.yml", "f: maçã"), ("a.tex", "\\section{maçã}"), ("a.rtf", "{\\rtf1 ma\\'e7\\'e3}")] { let r = t(n, b.as_bytes()); e.v(r.contains("maçã"), &format!("332 {n}"), &r) }
    for n in ["a.png", "a.mp3", "a.mp4", "a.exe"] { e.v(t(n, b"xx").starts_with("ERRO"), &format!("333 {n}"), "") } let ole = [0xD0u8, 0xCF, 0x11, 0xE0, 0xA1, 0xB1, 0x1A, 0xE1]; e.v(t("a.docx", &[&ole[..], &[0; 600]].concat()).contains("senha"), "541 protegido", t("a.docx", &[&ole[..], &[0; 600]].concat()));
    let add = |n: &str| conhecimento_adicionar(&k.c, &a(json!({"arquivo": n, "conteudo_base64": b64(b"texto")}))).unwrap()["id"].clone(); let (x, y) = (add("a.txt"), add("b.txt")); let g = |v: Value| grupo_salvar(&k.c, &a(v)); let i = g(json!({"nome": "G", "fontes": [x]})).unwrap()["id"].clone(); let r = g(json!({"id": i, "nome": "G", "fontes": [x, y]})).unwrap(); let do_g = |i: &Value| lista(&doc(&k), "conhecimento").iter().filter(|f| f["grupo"] == *i).map(|f| f["id"].clone()).collect::<Vec<_>>(); e.v(do_g(&i).len() == 2, "340 acrescenta", &r); e.v(g(json!({"id": i, "nome": "G", "fontes": []})).is_err(), "340 mínimo de um arquivo", "passou"); let r = g(json!({"id": i, "nome": "G", "fontes": [y]})).unwrap(); e.v(do_g(&i) == vec![y.clone()], "340 tira", &r);
    grupo_excluir(&k.c, &a(json!({"id": i}))).unwrap(); e.v(n(&doc(&k)["grupos"]) == 0 && n(&doc(&k)["conhecimento"]) == 2, "341 desagrupa sem apagar", doc(&k)["conhecimento"].clone()); let ys: Vec<Value> = (0..26).map(|j| add(&format!("z{j}.txt"))).collect(); for j in 0..25 { if let Err(x) = g(json!({"nome": format!("G{j}"), "fontes": [ys[j]]})) { e.v(false, "338 até 25", format!("{j} {x}")); break } } e.v(g(json!({"nome": "Mais", "fontes": [ys[25]]})).is_err(), "338 o 26º é recusado", "passou"); fim(&k.c);
}

#[test]
fn erro_com_codigo_na_avaliacao_e_fontes_do_no() {
    let mut e = Ve(vec![]); let k = Cena::com(json!({"topicos": [top("Quebra", "quero quebrar", json!([no("definir", json!({"var": "x", "valor": "=1/0 + Value(\"abc\")"})), msg("{x}")]))]})); let r = conversar(&k.c, &a(json!({"conversa": k.id, "mensagem": "quero quebrar"}))).unwrap(); let c = motor::ler(&k.c, &k.id).unwrap(); let cod = txt(&c["sistema"], "ErroCodigo").to_owned(); e.v(!cod.is_empty(), "1158 a conversa guarda o código", &r);
    let j = aval::conjunto_salvar(&k.c, &a(json!({"nome": "C", "casos": [{"mensagem": "quero quebrar", "esperado": "x"}], "metodos": [{"tipo": "texto"}]}))); match j { Ok(j) => { let r = aval::avaliacao_rodar(&k.c, &a(json!({"conjunto": j["id"], "esperar": true}))).unwrap(); let r = aval::avaliacoes(&k.c, &a(json!({"id": r["id"]}))).unwrap(); e.v(r["resultados"][0]["codigo"] == cod.as_str(), "1158 código no resultado", &r["resultados"][0]) } Err(x) => e.v(false, "1158 conjunto", x) }
    let f1 = conhecimento_adicionar(&k.c, &a(json!({"nome": "Um", "texto": "O prazo de troca é de trinta dias."}))).unwrap(); conhecimento_adicionar(&k.c, &a(json!({"nome": "Dois", "texto": "O prazo de troca é de noventa dias."}))).unwrap(); topico_salvar(&k.c, &a(top("Sab", "ver troca", json!([no("saber", json!({"pergunta": "prazo de troca", "fontes": [f1["id"]]}))])))).unwrap(); let q = nova(&k); let f = falsa::com(vec!["São trinta dias.".into()]); let t = q.diz("ver troca"); let p = f.pedidos.lock().unwrap().first().map(|x| x.to_string()).unwrap_or_default(); e.v(p.contains("trinta") && !p.contains("noventa"), "240/241 só as fontes marcadas", format!("{t} {p}")); drop(f); fim(&k.c);
}
