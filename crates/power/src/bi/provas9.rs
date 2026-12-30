//! Temas, layout de celular, limites, painéis, tempo real, alertas, assinaturas e metas.
use super::{testes::base, *};
use base64::Engine;
fn cp(t: &str, c: &str) -> Value { json!({"tabela": t, "coluna": c}) }
fn doc9(c: &Ctx) -> Value { abrir(c, &json!({"nome": "R"})).unwrap()["doc"].clone() }
fn pg(c: &Ctx) -> String { txt(&doc9(c)["paginas"][0], "id").to_owned() }
fn poe(c: &Ctx, p: &str, v: Value) -> String { visual_salvar(c, &json!({"relatorio": "R", "pagina": p, "visuais": [v]})).unwrap()["ids"][0].as_str().unwrap().to_owned() }
fn bytes(r: &Value) -> Vec<u8> { base64::engine::general_purpose::STANDARD.decode(r["base64"].as_str().unwrap()).unwrap() }
fn b64(t: &str) -> String { base64::engine::general_purpose::STANDARD.encode(t) }
fn cartao() -> Value { json!({"tipo": "cartao", "titulo": "Vendas", "campos": {"valores": [{"medida": "Total"}]}}) }

#[test]
fn temas() {
    let (c, _d) = base(); let p = pg(&c); let l = tema::listar(&c, &json!({})).unwrap(); assert!(lista(&l, "temas").len() >= 15, "{}", lista(&l, "temas").len());
    for t in lista(&l, "temas") { tema::salvar(&c, &json!({"relatorio": "R", "pronto": t["nome"]})).unwrap_or_else(|e| panic!("{}: {e}", t["nome"])); }
    // o estilo geral chega ao desenho; o que o visual define vale mais
    let id = poe(&c, &p, cartao()); let ve = || consultar_visual(&c, &json!({"relatorio": "R", "pagina": p, "id": id})).unwrap()["svg"].as_str().unwrap().to_owned();
    tema::salvar(&c, &json!({"relatorio": "R", "tema": {"nome": "Meu", "cores": ["#112233", "#445566"], "texto": "#010203", "fundo": "#fefefe", "classes": {"destaque": {"cor": "#a1b2c3"}}, "pagina": {"largura": 900, "altura": 500, "fundo": "#eeeeff"}}})).unwrap(); let s = ve(); assert!(s.contains("#a1b2c3"), "{s}");
    let e = abrir(&c, &json!({"nome": "R"})).unwrap(); assert!(e["estilos_tema"]["cartao"].is_object());
    // página nova sai no tamanho do tema e a exportação usa o fundo dele
    let q = pagina_salvar(&c, &json!({"relatorio": "R", "pagina": {"nome": "Nova"}})).unwrap(); let q = lista(&doc9(&c), "paginas").iter().find(|x| x["id"] == q["id"] || x["nome"] == "Nova").cloned().unwrap(); assert_eq!((q["largura"].as_f64(), q["altura"].as_f64()), (Some(900.0), Some(500.0)));
    assert!(String::from_utf8(bytes(&exportar(&c, &json!({"relatorio": "R", "formato": "svg"})).unwrap())).unwrap().contains("#eeeeff"));
    // ida e volta pelo JSON
    let j = String::from_utf8(bytes(&tema::exportar(&c, &json!({"relatorio": "R"})).unwrap())).unwrap(); let v: Value = serde_json::from_str(&j).unwrap(); assert_eq!(v["dataColors"][0], "#112233"); assert_eq!(v["name"], "Meu");
    let r = tema::importar(&c, &json!({"relatorio": "R", "arquivo": "t.json", "conteudo_base64": b64(&j), "conferir": true})).unwrap(); assert_eq!(lista(&r, "erros").len(), 0, "{r}"); assert_eq!(r["tema"]["cores"][0], "#112233");
    let r = tema::importar(&c, &json!({"relatorio": "R", "arquivo": "t.json", "conteudo_base64": b64(r##"{"name":"X","dataColors":["#12","#445566"]}"##), "conferir": true})).unwrap(); assert!(!lista(&r, "erros").is_empty(), "{r}"); assert_eq!(doc9(&c)["tema"]["nome"], "Meu");
    assert!(tema::importar(&c, &json!({"relatorio": "R", "arquivo": "t.json", "conteudo_base64": b64("{nada")})).is_err());
}
#[test]
fn predefinicoes() {
    let (c, _d) = base(); let p = pg(&c); let mut v = cartao(); v["formato"] = json!({"destaque_cor": "#123456"}); let id = poe(&c, &p, v); let pr = |x: Value| { let mut q = json!({"relatorio": "R"}); junta(&mut q, &x); tema::predef(&c, &q) };
    pr(json!({"acao": "criar", "nome": "Azul", "pagina": p, "id": id, "padrao": true})).unwrap(); let n = poe(&c, &p, cartao()); let d = doc9(&c); let nv = lista(&d["paginas"][0], "visuais").iter().find(|v| txt(v, "id") == n).cloned().unwrap(); assert_eq!(nv["predef"], "Azul");
    pr(json!({"acao": "renomear", "tipo": "cartao", "nome": "Azul", "novo": "Marinho"})).unwrap(); let d = doc9(&c); assert!(lista(&d["paginas"][0], "visuais").iter().any(|v| v["predef"] == "Marinho")); assert_eq!(d["tema"]["predefs"]["cartao"][0]["nome"], "Marinho");
    pr(json!({"acao": "excluir", "tipo": "cartao", "nome": "Marinho"})).unwrap(); assert!(!doc9(&c)["paginas"].to_string().contains("Marinho"));
}
#[test]
fn celular_e_limites() {
    let (c, _d) = base(); let p = pg(&c); let a = poe(&c, &p, cartao()); let b = poe(&c, &p, json!({"tipo": "colunas", "campos": {"eixo": [cp("Produtos", "Categoria")], "valores": [{"medida": "Total"}]}}));
    let ce = |x: Value| { let mut q = json!({"relatorio": "R", "pagina": p}); junta(&mut q, &x); celular::acao(&c, &q) }; let lay = || doc9(&c)["paginas"][0]["celular"]["visuais"].clone();
    ce(json!({"acao": "automatico"})).unwrap(); let l = lay(); assert!(l[&a].is_object() && l[&b].is_object(), "{l}"); assert!(l[&a]["w"].as_f64().unwrap() <= 324.0);
    ce(json!({"acao": "por", "itens": [{"id": a, "x": 8, "y": 400, "w": 100, "h": 80}]})).unwrap(); assert_eq!(lay()[&a]["y"].as_f64(), Some(400.0)); ce(json!({"acao": "formato", "id": a, "formato": {"fundo": "#abcdef"}})).unwrap();
    let s = navega::desenhar(&c, &json!({"relatorio": "R", "pagina": p, "celular": true})).unwrap(); assert!(s["svg"].as_str().unwrap().contains("#abcdef")); let s = navega::desenhar(&c, &json!({"relatorio": "R", "pagina": p})).unwrap(); assert!(!s["svg"].as_str().unwrap().contains("#abcdef"));
    ce(json!({"acao": "herdar", "id": a})).unwrap(); assert!(!lay().to_string().contains("#abcdef")); ce(json!({"acao": "tirar", "ids": [a]})).unwrap(); assert!(lay()[&a].is_null()); ce(json!({"acao": "limpar"})).unwrap(); assert!(lay().as_object().is_none_or(|o| o.is_empty()));
    // desempenho: tempos e a consulta equivalente, que roda de verdade
    let m = celular::medir(&c, &json!({"relatorio": "R", "pagina": p, "id": b})).unwrap(); for k in ["preparo", "consulta", "desenho"] { assert!(m[k].is_number(), "{m}") } let q = m["dax"].as_str().unwrap(); let r = avaliar_dax(&c, &json!({"relatorio": "R", "consulta": q})).unwrap_or_else(|e| panic!("{q}\n{e}")); assert!(lista(&r, "linhas").len() >= 2, "{r}");
    // limites
    let lim = |l: Value| filtro::opcoes_salvar(&c, &json!({"relatorio": "R", "opcoes": {"limites": l}})).unwrap(); let ve = || consultar_visual(&c, &json!({"relatorio": "R", "pagina": p, "id": b}));
    lim(json!({"tipo": "proprio", "segundos": 60, "linhas": 1})); assert!(ve().unwrap_err().to_string().contains("limite de 1")); lim(json!({"tipo": "proprio", "segundos": 0.001, "linhas": 1000}));
    let lento = json!({"relatorio": "R", "visual": {"tipo": "cartao", "campos": {"valores": [{"medida": "Lento"}]}}}); medida_salvar(&c, &json!({"relatorio": "R", "tabela": "Vendas", "nome": "Lento", "formula": "SUMX(GENERATESERIES(1, 300000), MOD([Value], 7))"})).unwrap(); let e = format!("{:#}", consultar_visual(&c, &lento).unwrap_err()); assert!(e.contains("0,001 s"), "{e}");
    lim(Value::Null); ve().unwrap(); consultar_visual(&c, &lento).unwrap();
}
#[test]
fn paineis() {
    let (c, _d) = base(); let p = pg(&c); let id = poe(&c, &p, cartao()); let ac = |x: Value| { let mut q = json!({"painel": "P"}); junta(&mut q, &x); painel::acao(&c, &q) }; ac(json!({"acao": "criar"})).unwrap(); assert!(ac(json!({"acao": "criar"})).is_err());
    // fixado com a seleção do momento: o bloco guarda o filtro e o relatório muda sem ele perder
    painel::bloco_fixar(&c, &json!({"painel": "P", "relatorio": "R", "pagina": p, "id": id, "selecao": [{"tabela": "Produtos", "coluna": "Categoria", "op": "em", "valor": ["B"]}], "bloco": {"titulo": "Só B"}})).unwrap(); painel::bloco_fixar(&c, &json!({"painel": "P", "relatorio": "R", "pagina": p})).unwrap();
    let d = painel::abrir(&c, &json!({"painel": "P"})).unwrap()["doc"].clone(); let bs = lista(&d, "blocos").to_vec(); assert_eq!(bs.len(), 2); assert_eq!(bs[0]["titulo"], "Só B"); let ve = |i: usize| painel::bloco_ver(&c, &json!({"painel": "P", "id": bs[i]["id"]})).unwrap(); assert_eq!(ve(0)["dados"]["cartoes"][0]["valor"], 30.0); assert!(ve(1)["svg"].as_str().unwrap().contains("<svg"));
    inserir_mais(&c); assert_eq!(ve(0)["dados"]["cartoes"][0]["valor"], 30.0);
    let r = painel::bloco_ver(&c, &json!({"painel": "P", "id": bs[0]["id"], "selecao": [{"tabela": "Vendas", "coluna": "Qtd", "op": "=", "valor": 999}]})).unwrap(); assert_ne!(r["dados"]["cartoes"][0]["valor"], 30.0);
    let sal = |b: Value| painel::bloco_salvar(&c, &json!({"painel": "P", "bloco": b})); sal(json!({"tipo": "texto", "conteudo": "<b>Olá</b>"})).unwrap(); assert!(sal(json!({"tipo": "imagem", "url": "javascript:alert(1)"})).is_err()); assert!(sal(json!({"tipo": "foguete"})).is_err()); assert!(sal(json!({"id": bs[0]["id"], "link": "file:///c:/x"})).is_err());
    // mover não sobrepõe
    sal(json!({"id": bs[0]["id"], "x": 0, "y": 0, "w": 6, "h": 3})).unwrap(); let d = painel::abrir(&c, &json!({"painel": "P"})).unwrap()["doc"].clone(); let l = lista(&d, "blocos"); let n = |b: &Value, k: &str| b[k].as_i64().unwrap(); for (i, a) in l.iter().enumerate() { for b in &l[..i] { assert!(n(a, "x") + n(a, "w") <= n(b, "x") || n(b, "x") + n(b, "w") <= n(a, "x") || n(a, "y") + n(a, "h") <= n(b, "y") || n(b, "y") + n(b, "h") <= n(a, "y"), "{a}\n{b}") } }
    assert!(String::from_utf8(bytes(&painel::bloco_dados(&c, &json!({"painel": "P", "id": bs[0]["id"]})).unwrap())).unwrap().contains("30"));
    ac(json!({"acao": "duplicar", "novo": "P2"})).unwrap(); painel::bloco_copiar(&c, &json!({"painel": "P", "id": bs[0]["id"], "para": "P2"})).unwrap(); assert_eq!(lista(&painel::abrir(&c, &json!({"painel": "P2"})).unwrap()["doc"], "blocos").len(), 4);
    painel::bloco_excluir(&c, &json!({"painel": "P", "ids": [bs[1]["id"]]})).unwrap(); let q = || lista(&painel::abrir(&c, &json!({"painel": "P"})).unwrap()["doc"], "blocos").len(); assert_eq!(q(), 2); ac(json!({"acao": "desfazer"})).unwrap(); assert_eq!(q(), 3); ac(json!({"acao": "refazer"})).unwrap(); assert_eq!(q(), 2);
    ac(json!({"acao": "opcoes", "opcoes": {"tema": {"nome": "E", "fundo": "#101010", "texto": "#fafafa"}, "fluxo": true}})).unwrap(); assert_eq!(ve(0)["fundo"], "#101010"); ac(json!({"acao": "renomear", "novo": "Q"})).unwrap(); assert!(painel::abrir(&c, &json!({"painel": "P"})).is_err());
    // renomear o relatório leva os blocos junto
    renomear(&c, &json!({"nome": "R", "novo": "R novo"})).unwrap(); assert_eq!(painel::abrir(&c, &json!({"painel": "Q"})).unwrap()["doc"]["blocos"][0]["relatorio"], "R novo");
}
fn inserir_mais(c: &Ctx) { visual_salvar(c, &json!({"relatorio": "R", "pagina": pg(c), "visuais": [{"tipo": "texto", "texto": "x"}]})).unwrap(); }
#[test]
fn tempo_real() {
    let (c, _d) = base(); let t = |x: Value| painel::tempo(&c, &x); assert!(t(json!({"acao": "salvar", "conjunto": "Sensor", "campos": [{"nome": "Quando", "tipo": "data"}]})).is_err()); t(json!({"acao": "salvar", "conjunto": "Sensor", "campos": [{"nome": "Temp", "tipo": "numero"}, {"nome": "Sala", "tipo": "texto"}]})).unwrap();
    let e = |l: Value| painel::tempo_enviar(&c, &json!({"conjunto": "Sensor", "linhas": l})); e(json!([{"Temp": 20, "Sala": "A"}, {"Temp": 22.5, "Sala": "B"}])).unwrap(); assert!(e(json!([{"Temp": "quente"}])).is_err()); assert!(e(json!([{"Cor": 1}])).is_err());
    painel::acao(&c, &json!({"painel": "P", "acao": "criar"})).unwrap(); let id = painel::bloco_salvar(&c, &json!({"painel": "P", "bloco": {"tipo": "tempo", "conjunto": "Sensor", "estilo": "cartao", "valores": ["Temp"]}})).unwrap(); let id = id["ids"][0].clone(); let v = || painel::bloco_ver(&c, &json!({"painel": "P", "id": id})).unwrap(); assert!(v().to_string().contains("22,5") || v().to_string().contains("22.5"), "{}", v());
    e(json!([{"Temp": 31}])).unwrap(); assert!(v()["svg"].as_str().unwrap().contains("31"), "{}", v()); painel::bloco_salvar(&c, &json!({"painel": "P", "bloco": {"id": id, "estilo": "linha", "janela": 10}})).unwrap(); assert!(v()["svg"].as_str().unwrap().contains("path") || v()["svg"].as_str().unwrap().contains("polyline"));
    assert_eq!(painel::tempo_tab(&c.dir, "Sensor").unwrap().rows.len(), 3); t(json!({"acao": "limpar", "conjunto": "Sensor"})).unwrap(); assert_eq!(t(json!({"acao": "listar"})).unwrap()["conjuntos"][0]["linhas"], 0); t(json!({"acao": "excluir", "conjunto": "Sensor"})).unwrap(); assert!(e(json!([{"Temp": 1}])).is_err());
}
#[test]
fn alertas_e_assinaturas() {
    let (c, _d) = base(); let p = pg(&c); let id = poe(&c, &p, cartao()); let al = |x: Value| alertas::salvar(&c, &json!({"alerta": x})); let alvo = json!({"relatorio": "R", "pagina": p, "id": id, "medida": "Total"});
    assert!(al(json!({"alvo": alvo, "condicao": "perto", "limite": 1})).is_err()); assert!(al(json!({"alvo": alvo, "condicao": "acima"})).is_err()); let a1 = al(json!({"alvo": alvo, "condicao": "acima", "limite": 400})).unwrap(); assert_eq!(a1["valor"], 455.0); al(json!({"nome": "Baixo", "alvo": alvo, "condicao": "abaixo", "limite": 10})).unwrap();
    let cf = |x: Value| alertas::conferir(&c, &x).unwrap(); let r = cf(json!({})); assert_eq!(lista(&r, "disparados").len(), 1, "{r}"); assert_eq!(lista(&cf(json!({})), "disparados").len(), 0); let v = alertas::ver(&c, &json!({})).unwrap(); assert_eq!(v["novos"], 1); assert!(txt(&v["avisos"][0], "texto").contains("455"));
    al(json!({"id": a1["id"], "ligado": false})).unwrap(); assert_eq!(lista(&cf(json!({"forcar": true})), "disparados").len(), 0); alertas::central(&c, &json!({"acao": "lido"})).unwrap(); assert_eq!(alertas::ver(&c, &json!({})).unwrap()["novos"], 0);
    // horários
    let q = |t: &str| chrono::NaiveDateTime::parse_from_str(t, "%Y-%m-%d %H:%M").unwrap(); let px = |w: Value, de: &str| { let mut x = json!({}); mescla(&mut x, &w); alertas::proxima(&x, q(de)).map(|d| d.format("%Y-%m-%d %H:%M").to_string()) };
    assert_eq!(px(json!({"quando": {"tipo": "dia", "hora": "08:00"}}), "2027-01-05 08:00").as_deref(), Some("2027-01-06 08:00")); assert_eq!(px(json!({"quando": {"tipo": "semana", "hora": "09:30", "dias": [1, 5]}}), "2027-01-05 10:00").as_deref(), Some("2027-01-08 09:30")); assert_eq!(px(json!({"quando": {"tipo": "mes", "hora": "07:00", "dias": [31]}}), "2027-02-01 00:00").as_deref(), Some("2027-02-28 07:00")); assert_eq!(px(json!({"quando": {"tipo": "hora", "hora": "08:15"}}), "2027-01-05 10:20").as_deref(), Some("2027-01-05 11:15")); assert_eq!(px(json!({"fim": "2027-01-05", "quando": {"tipo": "dia", "hora": "08:00"}}), "2027-01-05 09:00"), None);
    // arquivo gerado de verdade
    let sa = |x: Value| alertas::assinatura_salvar(&c, &json!({"assinatura": x})); assert!(sa(json!({"relatorio": "R", "quando": {"tipo": "dia", "hora": "08:07"}})).is_err()); assert!(sa(json!({"quando": {"tipo": "dia", "hora": "08:00"}})).is_err());
    for (f, m) in [("pdf", &b"%PDF"[..]), ("png", &b"\x89PNG"[..]), ("pptx", &b"PK"[..])] { let i = sa(json!({"relatorio": "R", "nome": f, "formato": f, "quando": {"tipo": "atualizacao"}})).unwrap()["id"].clone(); let r = alertas::assinatura_rodar(&c, &json!({"id": i})).unwrap(); let b = std::fs::read(txt(&r, "arquivo")).unwrap(); assert!(b.starts_with(m), "{f}"); let av = alertas::ver(&c, &json!({})).unwrap()["avisos"][0]["id"].clone(); assert_eq!(bytes(&alertas::arquivo(&c, &json!({"id": av})).unwrap()), b); }
    // atualizar o relatório dispara as assinaturas ligadas a ele
    let r = atualizar(&c, &json!({"relatorio": "R"})).unwrap(); assert_eq!(lista(&r["avisos"], "geradas").len(), 3, "{r}");
}
#[test]
fn slides_abrem() {
    use std::io::Read; let png = desenho::png(r##"<svg xmlns="http://www.w3.org/2000/svg" width="40" height="20"><rect width="40" height="20" fill="#f00"/></svg>"##, 1.0).unwrap(); let b = alertas::pptx(&[("Um & dois".into(), png.clone()), ("Três".into(), png)]).unwrap(); let mut z = zip::ZipArchive::new(std::io::Cursor::new(b)).unwrap(); let ns: Vec<String> = z.file_names().filter_map(|n| n.ok()).map(|n| n.into_owned()).collect();
    for n in ["[Content_Types].xml", "ppt/presentation.xml", "ppt/slides/slide1.xml", "ppt/slides/slide2.xml", "ppt/slideMasters/slideMaster1.xml", "ppt/slideLayouts/slideLayout1.xml", "ppt/theme/theme1.xml"] { assert!(ns.iter().any(|x| x == n), "falta {n}: {ns:?}") }
    // toda relação aponta para um arquivo que existe
    for n in ns.iter().filter(|n| n.ends_with(".rels")) { let mut t = String::new(); z.by_name(n).unwrap().read_to_string(&mut t).unwrap(); let pasta = n.rsplit_once("_rels/").unwrap().0.to_owned(); for x in t.split("Target=\"").skip(1) { let a = x.split('"').next().unwrap(); let mut k: Vec<&str> = if a.starts_with('/') { vec![] } else { pasta.split('/').filter(|q| !q.is_empty()).collect() }; for q in a.split('/').filter(|q| !q.is_empty()) { if q == ".." { k.pop(); } else { k.push(q) } } assert!(ns.contains(&k.join("/")), "{n} aponta para {a}") } }
}
#[test]
fn metas_e_regras() {
    let (c, _d) = base(); let ac = |x: Value| { let mut q = json!({"scorecard": "S"}); junta(&mut q, &x); metas::acao(&c, &q) }; ac(json!({"acao": "criar"})).unwrap(); let sa = |m: Value| metas::salvar(&c, &json!({"scorecard": "S", "meta": m})); let ve = |x: Value| { let mut q = json!({"scorecard": "S"}); junta(&mut q, &x); metas::ver(&c, &q).unwrap() };
    let pai = sa(json!({"nome": "Pai", "valor": {"acumula": "soma"}, "alvo": {"acumula": "soma"}})).unwrap()["id"].clone(); let f1 = sa(json!({"nome": "Ligada", "pai": pai, "dono": "Ana", "valor": {"conexao": {"relatorio": "R", "campo": {"medida": "Total"}}}, "alvo": {"manual": 500}, "regras": [{"situacao": "no_caminho", "se": [{"tipo": "percentual", "op": "maior_igual", "v": 90}]}], "padrao": "em_risco"})).unwrap()["id"].clone(); let f2 = sa(json!({"nome": "Digitada", "pai": pai, "valor": {"manual": 45}, "alvo": {"manual": 100}})).unwrap()["id"].clone();
    let r = ve(json!({})); let m = |r: &Value, id: &Value| lista(r, "metas").iter().find(|m| m["id"] == *id).cloned().unwrap(); assert_eq!(m(&r, &f1)["valor"], 455.0); assert_eq!(m(&r, &f1)["situacao"], "no_caminho"); assert_eq!(m(&r, &pai)["valor"], 500.0); assert_eq!(m(&r, &pai)["alvo"], 600.0); assert_eq!(r["metas"][0]["id"], pai);
    metas::andamento(&c, &json!({"scorecard": "S", "meta": f2, "data": "2027-01-10", "valor": 80, "nota": "Subiu"})).unwrap(); let g = metas::andamento(&c, &json!({"scorecard": "S", "meta": f2, "data": "2027-02-10", "valor": 120, "situacao": "concluida"})).unwrap(); let r = ve(json!({})); assert_eq!((m(&r, &f2)["valor"].clone(), m(&r, &f2)["situacao"].clone()), (json!(120.0), json!("concluida"))); assert_eq!(m(&r, &f2)["variacao"], 0.5); assert_eq!(m(&r, &pai)["valor"], 575.0);
    metas::andamento(&c, &json!({"scorecard": "S", "meta": f2, "id": g["id"], "excluir": true})).unwrap(); assert_eq!(m(&ve(json!({})), &f2)["valor"], 80.0); assert!(metas::andamento(&c, &json!({"scorecard": "S", "meta": f2, "data": "ontem", "valor": 1})).is_err());
    // filtros mantêm o pai; ninguém fica dentro de si mesmo
    let r = ve(json!({"dono": "Ana"})); assert_eq!(lista(&r, "metas").len(), 2, "{r}"); assert_eq!(lista(&ve(json!({"busca": "digit"})), "metas").len(), 2); assert!(sa(json!({"id": pai, "pai": f1})).is_err());
    // hierarquia: o mesmo scorecard visto por categoria
    ac(json!({"acao": "hierarquias", "hierarquias": [{"nome": "Área", "relatorio": "R", "niveis": [cp("Produtos", "Categoria"), cp("Produtos", "Produto")]}]})).unwrap(); let r = ve(json!({"no": {"hierarquia": "Área", "valores": ["B"]}})); assert_eq!(m(&r, &f1)["valor"], 30.0); assert_eq!(r["nos"][0][0], "P3"); assert_eq!(lista(&ve(json!({"no": {"hierarquia": "Área", "valores": []}})), "nos").len(), 3);
    // situações em uso não saem; vínculo entre scorecards
    assert!(ac(json!({"acao": "situacoes", "situacoes": [{"id": "x", "nome": "X", "cor": "#112233"}]})).is_err()); metas::acao(&c, &json!({"scorecard": "T", "acao": "criar"})).unwrap(); metas::salvar(&c, &json!({"scorecard": "T", "meta": {"ref": {"scorecard": "S", "id": f1}}})).unwrap(); let t = metas::ver(&c, &json!({"scorecard": "T"})).unwrap(); assert_eq!((t["metas"][0]["nome"].clone(), t["metas"][0]["valor"].clone()), (json!("Ligada"), json!(455.0)));
    ac(json!({"acao": "renomear", "novo": "S2"})).unwrap(); assert_eq!(metas::ver(&c, &json!({"scorecard": "T"})).unwrap()["metas"][0]["valor"], 455.0);
    // dentro do relatório
    let v = consultar_visual(&c, &json!({"relatorio": "R", "visual": {"tipo": "metas", "campos": {}, "formato": {"scorecard": "S2"}}, "largura": 500, "altura": 300})).unwrap(); let s = v["svg"].as_str().unwrap(); assert!(s.contains("Ligada") && s.contains("No caminho"), "{s}");
    metas::excluir(&c, &json!({"scorecard": "S2", "id": pai})).unwrap(); assert_eq!(metas::ver(&c, &json!({"scorecard": "S2"})).unwrap()["total"], 0); metas::acao(&c, &json!({"scorecard": "S2", "acao": "desfazer"})).unwrap(); assert_eq!(metas::ver(&c, &json!({"scorecard": "S2"})).unwrap()["total"], 3);
}
/// Junta os campos do pedido, com o id (o `mescla` do app nunca troca o id).
fn junta(q: &mut Value, x: &Value) { for (k, v) in x.as_object().unwrap() { q[k] = v.clone() } }
#[test]
fn total_respeita_filtro_por_medida() {
    let (c, _d) = base(); let v = |cs: Value| { let r = consultar_visual(&c, &json!({"relatorio": "R", "visual": {"tipo": "tabela", "campos": {"valores": cs}, "filtros": [{"medida": "Total", "op": ">", "valor": 100}]}})).unwrap(); let g = r["dados"]["grade"].clone(); (lista(&g, "corpo").len(), g["total"].to_string()) };
    // A vale 420 e B vale 30: só A fica, e o total é o dela
    let (n, t) = v(json!([cp("Produtos", "Categoria"), {"medida": "Total"}])); assert_eq!(n, 1); assert!(t.contains("420") && !t.contains("455"), "{t}");
    // duas colunas de tabelas diferentes: o filtro vale na combinação
    let (n, t) = v(json!([cp("Produtos", "Categoria"), cp("Vendas", "Produto"), {"medida": "Total"}])); assert_eq!(n, 2, "{t}"); assert!(t.contains("420"), "{t}");
}
