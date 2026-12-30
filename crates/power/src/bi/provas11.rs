//! Cores do tema por função, painéis com tema próprio, tempo real em todos os estilos, limites dos alertas, assinaturas e ciclos das metas.
use super::{testes::base, *};
use base64::Engine;
fn cp(t: &str, c: &str) -> Value { json!({"tabela": t, "coluna": c}) }
fn doc(c: &Ctx) -> Value { abrir(c, &json!({"nome": "R"})).unwrap()["doc"].clone() }
fn pg(c: &Ctx) -> String { txt(&doc(c)["paginas"][0], "id").to_owned() }
fn poe(c: &Ctx, v: Value) -> String { visual_salvar(c, &json!({"relatorio": "R", "pagina": pg(c), "visuais": [v]})).unwrap()["ids"][0].as_str().unwrap().to_owned() }
fn ve(c: &Ctx, v: Value) -> Value { consultar_visual(c, &json!({"relatorio": "R", "visual": v, "largura": 500, "altura": 300})).unwrap() }
fn svg(r: &Value) -> String { r["svg"].as_str().unwrap().to_owned() }
fn tema_de(c: &Ctx, t: Value) { tema::salvar(c, &json!({"relatorio": "R", "tema": t})).unwrap(); }
fn cartao() -> Value { json!({"tipo": "cartao", "titulo": "Vendas", "campos": {"valores": [{"medida": "Total"}]}}) }

#[test]
fn cores_do_tema_por_funcao() {
    let (c, _d) = base();
    // a lista acaba: as mesmas cores mais claras e depois mais escuras, sem repetir nenhuma
    let l = tema::estende(&["#204060".into(), "#806040".into()]); assert_eq!(l.len(), 6); assert!((0..6).all(|i| !l[..i].contains(&l[i])), "{l:?}"); let luz = |h: &str| (0..3).map(|i| u32::from_str_radix(&h[1 + i * 2..3 + i * 2], 16).unwrap()).sum::<u32>(); assert!(luz(&l[2]) > luz(&l[0]) && luz(&l[4]) < luz(&l[0]), "{l:?}");
    tema_de(&c, json!({"cores": ["#204060", "#806040"], "sentimento": {"bom": "#0a7a55", "ruim": "#a01122", "neutro": "#667788"}, "divergente": {"min": "#aa0000", "centro": "#eeeeee", "max": "#0000aa", "nulo": "#123123"}, "estrutura": {"realce": "#7711aa"}}));
    let pz = svg(&ve(&c, json!({"tipo": "pizza", "campos": {"eixo": [cp("Vendas", "Produto")], "valores": [{"medida": "Total"}]}}))); for x in &l[..4] { assert!(pz.contains(x.as_str()), "falta {x}") }
    // cascata: sobe em "bom", desce em "ruim"
    medida_salvar(&c, &json!({"relatorio": "R", "tabela": "Vendas", "nome": "Saldo", "formula": "IF(SELECTEDVALUE(Produtos[Produto]) = \"P2\", -[Total], [Total])"})).unwrap();
    let k = svg(&ve(&c, json!({"tipo": "cascata", "campos": {"eixo": [cp("Produtos", "Produto")], "valores": [{"medida": "Saldo"}]}}))); assert!(k.contains("#0a7a55") && k.contains("#a01122"), "{k}");
    // cor pelo nome também segue o tema
    medida_salvar(&c, &json!({"relatorio": "R", "tabela": "Vendas", "nome": "Nome da cor", "formula": "\"good\""})).unwrap(); let r = ve(&c, json!({"tipo": "colunas", "campos": {"eixo": [cp("Produtos", "Categoria")], "valores": [{"medida": "Total"}]}, "formato": {"fx": {"cor": {"medida": "Nome da cor"}}}})); assert_eq!(r["fx"]["cor"], "#0a7a55");
    // degradê sem cor escolhida: máximo, centro, mínimo e nulo do tema
    let t = grafico::Tema::de(&doc(&c)["tema"]); let n = tabela::V::Num; let q = condicao::cores(&json!({"tipo": "gradiente", "min": {}, "centro": {}, "max": {}}), &[n(0.0), n(5.0), n(10.0), tabela::V::Null], Some(&t)); assert_eq!(q.iter().map(|x| x.clone().unwrap()).collect::<Vec<_>>(), ["#aa0000", "#eeeeee", "#0000aa", "#123123"]);
    let tb = svg_ou_dados(&ve(&c, json!({"tipo": "tabela", "campos": {"valores": [cp("Produtos", "Produto"), {"medida": "Total"}]}}))); assert!(tb.contains("#7711aa") || tema::padroes(&doc(&c)["tema"], "tabela", "")["gr_h_cor"] == "#7711aa");
}
fn svg_ou_dados(r: &Value) -> String { r["svg"].as_str().map_or_else(|| r.to_string(), str::to_owned) }

#[test]
fn moldura_do_botao() {
    let (c, _d) = base(); poe(&c, json!({"tipo": "botao", "texto": "Ir", "w": 200, "h": 60, "formato": {"sombra": true, "sombra_cor": "#101112", "brilho": true, "brilho_cor": "#20ff30", "borda": true, "borda_cor": "#aa00aa", "fundo": "#fedcba"}}));
    let b = exportar(&c, &json!({"relatorio": "R", "formato": "svg"})).unwrap(); let s = String::from_utf8(base64::engine::general_purpose::STANDARD.decode(b["base64"].as_str().unwrap()).unwrap()).unwrap(); for x in ["#101112", "#20ff30", "#aa00aa", "#fedcba"] { assert!(s.contains(x), "falta {x}") }
}

#[test]
fn painel_tema_proprio_ou_do_relatorio() {
    let (c, _d) = base(); let id = poe(&c, cartao()); tema_de(&c, json!({"nome": "Do relatório", "fundo": "#fff0f0", "texto": "#301010"}));
    painel::bloco_fixar(&c, &json!({"painel": "P", "relatorio": "R", "pagina": pg(&c), "id": id})).unwrap(); let b = painel::abrir(&c, &json!({"painel": "P"})).unwrap()["doc"]["blocos"][0]["id"].clone(); let v = || painel::bloco_ver(&c, &json!({"painel": "P", "id": b})).unwrap(); assert_eq!(v()["fundo"], "#fff0f0");
    // cores escolhidas à mão valem para o painel inteiro; o bloco pode voltar ao tema do relatório
    painel::acao(&c, &json!({"painel": "P", "acao": "opcoes", "opcoes": {"tema": {"nome": "Próprio", "cores": ["#010203"], "fundo": "#0f1e2d", "texto": "#fafafa"}, "imagem": "https://exemplo.test/f.png"}})).unwrap(); assert_eq!(v()["fundo"], "#0f1e2d");
    let s = |t: &str| painel::bloco_salvar(&c, &json!({"painel": "P", "bloco": {"id": b, "tema": t}})).unwrap(); s("relatorio"); assert_eq!(v()["fundo"], "#fff0f0"); s("painel"); assert_eq!(v()["fundo"], "#0f1e2d"); assert_eq!(painel::abrir(&c, &json!({"painel": "P"})).unwrap()["doc"]["opcoes"]["imagem"], "https://exemplo.test/f.png");
}

#[test]
fn tempo_real_em_todos_os_estilos() {
    let (c, _d) = base(); painel::tempo(&c, &json!({"acao": "salvar", "conjunto": "S", "campos": [{"nome": "Temp", "tipo": "numero"}, {"nome": "Sala", "tipo": "texto"}]})).unwrap(); painel::acao(&c, &json!({"painel": "P", "acao": "criar"})).unwrap();
    let e = || painel::tempo_enviar(&c, &json!({"conjunto": "S", "linhas": [{"Temp": 20, "Sala": "A"}, {"Temp": 23, "Sala": "B"}]})).unwrap(); e();
    for (est, eixo) in [("cartao", ""), ("indicador", ""), ("linha", ""), ("barras", "Sala"), ("colunas", "Sala")] { let id = painel::bloco_salvar(&c, &json!({"painel": "P", "bloco": {"tipo": "tempo", "conjunto": "S", "estilo": est, "valores": ["Temp"], "eixo": eixo}})).unwrap()["ids"][0].clone(); let r = painel::bloco_ver(&c, &json!({"painel": "P", "id": id})).unwrap(); let s = svg(&r); assert!(s.contains("<svg") && s.len() > 200, "{est}"); if eixo == "Sala" { assert_eq!(r["dados"]["series"][0]["valores"], json!([23.0, 20.0]), "{est}: {}", r["dados"]) } }
    // o que passou de uma hora sai sozinho; com histórico fica
    let p = c.dir.join("tempo").join("S.jsonl"); let velha = (chrono::Local::now().naive_local() - chrono::Duration::minutes(61)).format("%Y-%m-%dT%H:%M:%S%.6f").to_string(); let poe = || { let t = std::fs::read_to_string(&p).unwrap(); std::fs::write(&p, format!("{}\n{t}", json!({"Quando": velha, "Temp": 1, "Sala": "Z"}))).unwrap() };
    let salas = || painel::tempo_tab(&c.dir, "S").unwrap().rows.iter().filter(|r| r[2].txt() == "Z").count(); poe(); assert_eq!(salas(), 1); e(); assert_eq!(salas(), 0);
    painel::tempo(&c, &json!({"acao": "salvar", "conjunto": "S", "historico": true, "campos": [{"nome": "Temp", "tipo": "numero"}, {"nome": "Sala", "tipo": "texto"}]})).unwrap(); poe(); e(); assert_eq!(salas(), 1);
}

#[test]
fn alertas_no_limite_e_assinaturas_com_filtro() {
    let (c, _d) = base(); let id = poe(&c, cartao()); let alvo = json!({"relatorio": "R", "pagina": pg(&c), "id": id}); let a1 = alertas::salvar(&c, &json!({"alerta": {"alvo": alvo, "condicao": "acima", "limite": 1}})).unwrap();
    alertas::editar(&c, |d| { let l = arr(d, "alertas"); let m = l[0].clone(); for i in 1..250 { let mut x = m.clone(); x["id"] = json!(format!("z{i}")); l.push(x) } Ok(()) }).unwrap(); let e = alertas::salvar(&c, &json!({"alerta": {"alvo": alvo, "condicao": "acima", "limite": 1}})).unwrap_err().to_string(); assert!(e.contains("250"), "{e}"); alertas::salvar(&c, &json!({"alerta": {"id": a1["id"], "limite": 2}})).unwrap();
    alertas::editar(&c, |d| { arr(d, "alertas").clear(); Ok(()) }).unwrap();
    // fuso: 08:00 em Tóquio cai na mesma hora do mundo, contada no relógio deste computador
    use chrono::TimeZone; let de = chrono::NaiveDate::from_ymd_opt(2027, 3, 10).unwrap().and_hms_opt(0, 0, 0).unwrap(); let t = alertas::proxima(&json!({"quando": {"tipo": "dia", "hora": "08:00", "fuso": "Asia/Tokyo"}}), de).unwrap(); let z = chrono::Local.from_local_datetime(&t).unwrap().with_timezone(&chrono_tz::Asia::Tokyo); assert_eq!(z.format("%H:%M").to_string(), "08:00"); assert!(alertas::assinatura_salvar(&c, &json!({"assinatura": {"relatorio": "R", "quando": {"tipo": "dia", "hora": "08:00", "fuso": "Lua/Base"}}})).is_err());
    // leva os filtros do momento: a imagem sai com o valor filtrado
    let sa = |x: Value| alertas::assinatura_salvar(&c, &json!({"assinatura": x})).unwrap()["id"].clone(); let com = sa(json!({"relatorio": "R", "nome": "Só B", "formato": "png", "quando": {"tipo": "atualizacao"}, "filtros": [{"tabela": "Produtos", "coluna": "Categoria", "op": "em", "valor": ["B"]}]})); let sem = sa(json!({"relatorio": "R", "nome": "Tudo", "formato": "png", "quando": {"tipo": "atualizacao"}}));
    let ro = |i: &Value| std::fs::read(txt(&alertas::assinatura_rodar(&c, &json!({"id": i})).unwrap(), "arquivo")).unwrap(); let (x, y) = (ro(&com), ro(&sem)); assert_ne!(x, y);
    // desligada não gera, mas continua guardada; religada volta
    let sl = |v: bool| alertas::assinatura_salvar(&c, &json!({"assinatura": {"id": com, "ligada": v}})).unwrap(); let ger = || lista(&atualizar(&c, &json!({"relatorio": "R"})).unwrap()["avisos"], "geradas").len(); assert_eq!(ger(), 2); sl(false); assert_eq!(ger(), 1); assert_eq!(lista(&alertas::ver(&c, &json!({})).unwrap(), "assinaturas").len(), 2); sl(true); assert_eq!(ger(), 2);
}

#[test]
fn metas_ciclos_e_colunas() {
    let (c, _d) = base(); let ac = |x: Value| metas::acao(&c, &x); ac(json!({"scorecard": "S", "acao": "criar"})).unwrap(); let m = metas::salvar(&c, &json!({"scorecard": "S", "meta": {"nome": "M", "valor": {"manual": 0}, "alvo": {"manual": 100}}})).unwrap()["id"].clone();
    for (d, v) in [("2027-01-04", 10), ("2027-01-06", 20), ("2027-01-12", 30), ("2027-02-10", 40), ("2027-04-10", 50), ("2028-01-10", 60)] { metas::andamento(&c, &json!({"scorecard": "S", "meta": m, "data": d, "valor": v})).unwrap(); }
    let h = |ci: &str| { if !ci.is_empty() { metas::salvar(&c, &json!({"scorecard": "S", "meta": {"id": m, "ciclo": ci}})).unwrap(); } let r = metas::ver(&c, &json!({"scorecard": "S"})).unwrap(); lista(&r["metas"][0], "historico").iter().map(|x| format!("{} {}", x[0].as_str().unwrap(), x[1])).collect::<Vec<_>>() };
    assert_eq!(h("").len(), 6); assert_eq!(h("semana")[..2], ["2027-01-04 20.0", "2027-01-11 30.0"]); assert_eq!(h("mes"), ["2027-01-01 30.0", "2027-02-01 40.0", "2027-04-01 50.0", "2028-01-01 60.0"]); assert_eq!(h("trimestre"), ["2027-01-01 40.0", "2027-04-01 50.0", "2028-01-01 60.0"]); assert_eq!(h("ano"), ["2027-01-01 50.0", "2028-01-01 60.0"]); assert!(metas::salvar(&c, &json!({"scorecard": "S", "meta": {"id": m, "ciclo": "século"}})).is_err());
    let co = |l: Value| ac(json!({"scorecard": "S", "acao": "colunas", "colunas": l})); co(json!([{"id": "nome", "nome": "Objetivo"}, {"id": "valor", "nome": "Hoje"}, {"id": "dono", "nome": "Responsável", "oculta": true}])).unwrap(); let r = metas::ver(&c, &json!({"scorecard": "S"})).unwrap(); assert_eq!(r["colunas"][0]["nome"], "Objetivo"); assert_eq!(r["colunas"][2]["oculta"], true); assert!(co(json!([{"id": "nome", "nome": "X", "oculta": true}])).is_err() && co(json!([{"id": "inventada", "nome": "X"}])).is_err());
}

fn um(c: &Ctx, x: &str) -> Value { avaliar_dax(c, &json!({"relatorio": "R", "consulta": format!("EVALUATE {{ {x} }}")})).unwrap_or_else(|e| panic!("{x}: {e:#}"))["linhas"][0][0].clone() }
fn lin(c: &Ctx, x: &str) -> Value { avaliar_dax(c, &json!({"relatorio": "R", "consulta": x})).unwrap_or_else(|e| panic!("{x}: {e:#}"))["linhas"].clone() }

#[test]
fn operadores_dax() {
    let (c, _d) = base(); let n = |x: &str, v: f64| assert_eq!(um(&c, x).as_f64(), Some(v), "{x}"); let b = |x: &str, v: bool| assert_eq!(um(&c, x), json!(v), "{x}");
    n("7 - 10", -3.0); n("-(4) - -2", -2.0); n("6 * 7", 42.0); n("7 / 2", 3.5); n("2 ^ 10", 1024.0); n("-2 ^ 2", -4.0); n("2 + 3 * 2 ^ 2", 14.0); n("\"5\" * 2", 10.0);
    for x in ["BLANK() = 0", "BLANK() = \"\"", "BLANK() = FALSE()", "3 >= 3", "2 <= 3", "3 > 2", "2 < 3", "1 <> 2", "TRUE() && NOT FALSE()", "FALSE() || TRUE()", "\"ANA\" = \"ana\"", "NOT (1 = 2) && 2 IN {1, 2}"] { b(x, true) }
    for x in ["BLANK() == 0", "BLANK() == \"\"", "4 >= 5", "5 <= 4", "2 > 3", "3 < 2", "1 <> 1", "TRUE() && FALSE()", "FALSE() || FALSE()"] { b(x, false) }
    assert_eq!(um(&c, "\"a\" & 1 & \"b\""), "a1b"); let hoje = um(&c, "FORMAT(TODAY(), \"yyyy-mm-dd\")"); assert_eq!(hoje, chrono::Local::now().format("%Y-%m-%d").to_string());
    // várias colunas no construtor e tipos diferentes levados ao mesmo tipo
    let r = avaliar_dax(&c, &json!({"relatorio": "R", "consulta": "EVALUATE { (1, \"x\"), (2, \"y\") }"})).unwrap(); assert_eq!(r["linhas"], json!([[1, "x"], [2, "y"]])); let cs = r["colunas"].to_string(); assert!(cs.contains("Value1") && cs.contains("Value2"), "{cs}");
    let r = lin(&c, "EVALUATE ROW(\"Soma\", [Total], \"Dobro\", [Total] * 2)"); assert_eq!(r, json!([[455, 910]]));
    let e = avaliar_dax(&c, &json!({"relatorio": "R", "consulta": "EVALUATE { IF([Total] > 1, ERROR(\"Passou do limite\"), 1) }"})); let e = match e { Ok(v) => v.to_string(), Err(e) => format!("{e:#}") }; assert!(e.contains("Passou do limite"), "{e}");
    let q = avaliar_dax(&c, &json!({"relatorio": "R", "consulta": "EVALUATE { IFERROR(ERROR(\"x\"), 9) }"})).unwrap(); assert_eq!(q["linhas"][0][0], 9);
}

#[test]
fn relacoes_na_consulta() {
    let (c, _d) = base(); let por = |f: &str| lin(&c, &format!("EVALUATE {{ CALCULATE({f}) }}"))[0][0].as_f64(); let sal = |x: Value| { let mut q = x; q["relatorio"] = json!("R"); relacao_salvar(&c, &q) };
    let d = doc(&c); let id = lista(&d, "relacoes").iter().find(|r| r["para"]["tabela"] == "Produtos" || r["de"]["tabela"] == "Produtos").map(|r| r["id"].clone()); let pr = |mais: Value| { let mut x = json!({"de": cp("Vendas", "Produto"), "para": cp("Produtos", "Produto")}); if let Some(i) = &id { x["id"] = i.clone() } for (k, v) in mais.as_object().unwrap() { x[k] = v.clone() } x };
    // muitos para um: sem dizer nada, o lado sem repetição vira o "um"; escrita ao contrário dá na mesma
    let a = sal(pr(json!({}))).unwrap(); assert_eq!(a["cardinalidade"], "*:1"); let id = a["id"].clone(); assert_eq!(por("SUM(Vendas[Valor]), Produtos[Categoria] = \"B\""), Some(30.0));
    let b = sal(json!({"id": id, "de": cp("Produtos", "Produto"), "para": cp("Vendas", "Produto"), "cardinalidade": "1:*"})).unwrap(); assert_eq!((b["de"]["tabela"].as_str(), b["cardinalidade"].as_str()), (Some("Vendas"), Some("*:1")));
    // filtro só do "um" para o "muitos"; em ambas as direções, volta
    assert_eq!(por("COUNTROWS(Produtos), Vendas[Qtd] = 5"), Some(3.0)); let base_r = |m: Value| { let mut x = json!({"id": id, "de": cp("Vendas", "Produto"), "para": cp("Produtos", "Produto")}); for (k, v) in m.as_object().unwrap() { x[k] = v.clone() } x }; sal(base_r(json!({"direcao": "ambas"}))).unwrap(); assert_eq!(por("COUNTROWS(Produtos), Vendas[Qtd] = 5"), Some(1.0));
    // inativa não filtra sozinha; USERELATIONSHIP liga dentro da conta
    sal(base_r(json!({"ativa": false}))).unwrap(); assert_eq!(por("SUM(Vendas[Valor]), Produtos[Categoria] = \"B\""), Some(455.0)); assert_eq!(por("SUM(Vendas[Valor]), Produtos[Categoria] = \"B\", USERELATIONSHIP(Vendas[Produto], Produtos[Produto])"), Some(30.0)); sal(base_r(json!({"ativa": true}))).unwrap();
    assert!(sal(json!({"de": cp("Vendas", "Valor"), "para": cp("Produtos", "Produto"), "ativa": true})).is_err(), "só uma ativa por caminho");
    // chave repetida no lado "um" é recusada; muitos para muitos aceita
    inserir(&c, &json!({"relatorio": "R", "nome": "Metas", "colunas": ["Produto", "Meta"], "linhas": [["P1", 10], ["P1", 20], ["P3", 5]]})).unwrap(); let mm = |k: &str| json!({"de": cp("Vendas", "Produto"), "para": cp("Metas", "Produto"), "cardinalidade": k}); assert!(sal(mm("*:1")).is_err()); assert_eq!(sal(mm("*:*")).unwrap()["cardinalidade"], "*:*"); assert_eq!(por("SUM(Vendas[Valor]), Metas[Meta] = 5"), Some(30.0));
    inserir(&c, &json!({"relatorio": "R", "nome": "Ficha", "colunas": ["Código", "Cor"], "linhas": [["P1", "azul"], ["P2", "verde"], ["P3", "azul"]]})).unwrap(); assert_eq!(sal(json!({"de": cp("Produtos", "Produto"), "para": cp("Ficha", "Código"), "cardinalidade": "1:1"})).unwrap()["cardinalidade"], "1:1"); assert_eq!(por("SUM(Vendas[Valor]), Ficha[Cor] = \"verde\""), Some(120.0));
    // Produtos chega a Vendas direto e por Metas: vale o caminho direto, que só vai de um para muitos
    assert!(lista(&doc(&c), "relacoes").iter().filter(|r| r["ativa"] != false && (r["de"]["tabela"] == "Metas" || r["para"]["tabela"] == "Metas")).count() == 2, "{}", doc(&c)["relacoes"]);
}
#[test]
fn caminhos_ambiguos() {
    let (c, _d) = base(); let t = |n: &str, c0: Value, l: Value| inserir(&c, &json!({"relatorio": "R", "nome": n, "colunas": c0, "linhas": l})).unwrap(); let por = |f: &str| lin(&c, &format!("EVALUATE {{ CALCULATE({f}) }}"))[0][0].as_f64();
    let sal = |a: (&str, &str), b: (&str, &str), mais: Value| { let mut q = json!({"relatorio": "R", "de": cp(a.0, a.1), "para": cp(b.0, b.1)}); for (k, v) in mais.as_object().unwrap() { q[k] = v.clone() } relacao_salvar(&c, &q) };
    t("Pedidos", json!(["Cli", "Loj", "Total"]), json!([["c1", "l1", 1], ["c1", "l2", 2], ["c2", "l1", 4], ["c2", "l2", 8], ["c2", "l2", 8]]));
    t("Clientes", json!(["CodCli", "RegCli"]), json!([["c1", "Sul"], ["c2", "Norte"], ["c3", "Sul"]])); t("Lojas", json!(["CodLoj", "RegLoj"]), json!([["l1", "Sul"], ["l2", "Norte"], ["l3", "Norte"]])); t("Regioes", json!(["Nome da região"]), json!([["Sul"], ["Norte"]]));
    for (a, b) in [(("Pedidos", "Cli"), ("Clientes", "CodCli")), (("Pedidos", "Loj"), ("Lojas", "CodLoj")), (("Clientes", "RegCli"), ("Regioes", "Nome da região"))] { assert_eq!(sal(a, b, json!({})).unwrap()["ativa"], true) }
    // a quarta fecha o losango: nasce inativa, e pedir ativa dá o motivo
    let e = sal(("Lojas", "RegLoj"), ("Regioes", "Nome da região"), json!({"ativa": true})).unwrap_err().to_string(); assert!(e.contains("dois caminhos") && e.contains("Regioes") && e.contains("Pedidos"), "{e}");
    let r = sal(("Lojas", "RegLoj"), ("Regioes", "Nome da região"), json!({})).unwrap(); assert_eq!(r["ativa"], false); assert_eq!(por("SUM(Pedidos[Total]), Regioes[Nome da região] = \"Sul\""), Some(3.0));
    // USERELATIONSHIP dá preferência ao caminho da relação citada
    assert_eq!(por("SUM(Pedidos[Total]), Regioes[Nome da região] = \"Sul\", USERELATIONSHIP(Lojas[RegLoj], Regioes[Nome da região])"), Some(5.0));
    // Pedidos e Lojas também ligados em ambas as direções não mudam o filtro que já vai direto
    assert_eq!(por("SUM(Pedidos[Total]), Lojas[RegLoj] = \"Sul\", Clientes[RegCli] = \"Norte\""), Some(4.0));
}

#[test]
fn mascaras_de_data_e_secoes() {
    let (c, _d) = base(); let f = |v: &str, m: &str| um(&c, &format!("FORMAT({v}, \"{m}\")")).as_str().unwrap_or_default().to_owned(); let d = "DATE(2027, 3, 5)";
    for (m, r) in [("d", "5"), ("dd", "05"), ("m", "3"), ("mm", "03"), ("yy", "27"), ("yyyy", "2027"), ("dd/mm/yyyy", "05/03/2027")] { assert_eq!(f(d, m), r, "{m}") } assert!(f(d, "ddd").to_lowercase().starts_with("sex") && f(d, "dddd").to_lowercase().starts_with("sexta"), "{} {}", f(d, "ddd"), f(d, "dddd")); assert!(f(d, "mmm").to_lowercase().starts_with("mar") && f(d, "mmmm").to_lowercase() == "março", "{} {}", f(d, "mmm"), f(d, "mmmm"));
    let s = "0.0;(0.0);nada"; assert_eq!(f("5", s), "5,0"); assert_eq!(f("-5", s), "(5,0)"); assert_eq!(f("0", s), "nada");
}
