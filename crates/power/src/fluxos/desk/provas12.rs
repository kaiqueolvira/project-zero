//! Provas das propriedades das sessões, dos eventos da fila, do executar daqui e das chamadas a filhos e agentes.
use super::{edita, provas::{a, def, mesa}, provas5::site};
use crate::{fluxos, loja::Loja, txt};
use serde_json::{json, Value};
fn sai(t: &str, p: Value, s: Value) -> Value { let mut x = a(t, p); x["saidas"] = s; x }
fn cmd(n: &str, c: &so_core::Ctx, v: Value) -> anyhow::Result<Value> { (fluxos::app().cmds.iter().find(|k| k.name == n).unwrap().run)(c, &v) }
#[test]
fn propriedades_do_banco_e_do_excel_aberto() {
    let m = mesa("p", false); m.poe("p", "", json!([a("sql_arquivo", json!({"arquivo": "x.db", "criar": true})), def("Cad", json!("%ConexaoSQL.ConnectionString%")), def("Antes", json!("%ConexaoSQL.IsClosed%")), a("sql_fecha", json!({"conexao": "%ConexaoSQL%"})), def("Depois", json!("%ConexaoSQL.IsClosed%")),
        a("xl_inicia", json!({})), a("xl_grava", json!({"excel": "%Excel%", "valor": "oi", "coluna": "A", "linha": 1})), a("xl_salva", json!({"excel": "%Excel%", "modo": "como", "arquivo": "aberto.xlsx"})), sai("xl_anexa", json!({"arquivo": "aberto.xlsx"}), json!({"Excel": "Outro"})), sai("xl_le", json!({"excel": "%Outro%", "modo": "celula", "coluna": "A", "linha": 1}), json!({"DadosDoExcel": "Lido"})), def("Vivo", json!("%Outro.IsAlive%"))]));
    let v = m.ok("p"); assert!(v["Cad"].as_str().unwrap().starts_with("Data Source=") && v["Cad"].as_str().unwrap().ends_with("x.db"), "{v}"); assert_eq!((&v["Antes"], &v["Depois"], &v["Vivo"]), (&json!(false), &json!(true), &json!(true))); assert!(v.to_string().contains("oi"), "{v}");
    assert_eq!(super::sem_senha("Driver={X};Server=a;UID=eu;PWD=segredo;Password = b;"), "Driver={X};Server=a;UID=eu");
    m.poe("p", "", json!([a("xl_anexa", json!({"arquivo": "nada.xlsx"}))])); let r = m.roda("p", json!({})); assert!(txt(&r, "mensagem").contains("não está aberto"), "{r}");
}
#[test]
fn propriedades_do_navegador() {
    let m = mesa("n", false); let u = site(); m.poe("n", "", json!([a("nav_edge", json!({"url": u})), def("Larg", json!("%Navegador.DisplayRectangleWidth%")), def("Alt", json!("%Navegador.DisplayRectangleHeight%")), def("X", json!("%Navegador.DisplayRectangleX%")), def("Avisos", json!("%Navegador.HtmlDialogs%")), def("Vivo", json!("%Navegador.IsAlive%")), a("nav_fecha", json!({"navegador": "%Navegador%"})), def("Morto", json!("%Navegador.IsAlive%"))]));
    fluxos::autorizar(&m.1, &json!({"fluxo": "n", "autorizado": true})).unwrap(); let v = m.ok("n"); assert!(v["Larg"].as_f64().unwrap() > 200.0 && v["Alt"].as_f64().unwrap() > 200.0 && v["X"].is_number(), "{v}"); assert_eq!((&v["Avisos"], &v["Vivo"], &v["Morto"]), (&json!([]), &json!(true), &json!(false)));
}
#[test]
fn daqui_nao_vale_dentro_de_bloco() {
    let m = mesa("d", false); m.poe("d", "", json!([def("A", json!(1)), a("se", json!({"a": 1, "op": "igual", "b": 1})), def("B", json!(2)), a("fim", json!({})), a("laco", json!({"de": 1, "ate": 2})), def("L", json!(3)), a("fim", json!({})), def("C", json!(4))]));
    let ac = Loja::new(&m.1).ler("d").unwrap()["desk"]["subs"][0]["acoes"].clone(); let vai = |i: usize| -> Value { let id = match edita::depurar(&m.1, &json!({"fluxo": "d", "de": {"sub": "Main", "id": ac[i]["id"]}})) { Ok(v) => txt(&v, "id").to_owned(), Err(e) => return json!({"estado": "falha", "mensagem": e.to_string()}) }; for _ in 0..200 { let e = edita::estado(&m.1, &json!({"fluxo": "d", "id": id, "variaveis": true})).unwrap(); if !["executando", "aguardando"].contains(&txt(&e, "estado")) { return e } std::thread::sleep(std::time::Duration::from_millis(50)) } panic!("não terminou") };
    for i in [2, 5] { let r = vai(i); assert_eq!(txt(&r, "estado"), "falha"); assert!(r.to_string().contains("não vale dentro"), "{r}") } let r = vai(7); assert_eq!(txt(&r, "estado"), "ok", "{r}"); assert!(r.to_string().contains('4'), "{r}");
}
#[test]
fn eventos_da_fila_com_prazo() {
    let m = mesa("f", false); let c = &m.1; let ok = |n: &str, v: Value| cmd(n, c, v).unwrap_or_else(|e| panic!("{n}: {e:#}")); let q = ok("fila_salvar", json!({"nome": "Q"}))["id"].clone(); let i = ok("fila_item_salvar", json!({"fila": q, "nome": "Um"}))["id"].clone(); ok("fila_item_salvar", json!({"id": i, "estado": "processado"})); ok("fila_item_excluir", json!({"id": i}));
    let r = ok("fila_eventos", json!({"fila": q})); assert_eq!(r["dias"], 7.0); let l: Vec<(Value, Value)> = r["eventos"].as_array().unwrap().iter().map(|e| (e["de"].clone(), e["para"].clone())).collect(); assert_eq!(l, [(json!("Processado"), json!("Excluído")), (json!("Na fila"), json!("Processado")), (Value::Null, json!("Na fila"))]);
    let b = rusqlite::Connection::open(c.dir.join("filas.db")).unwrap(); b.execute("UPDATE evento SET quando=quando-3 WHERE n<3", []).unwrap(); assert_eq!(ok("fila_eventos", json!({"fila": q}))["eventos"].as_array().unwrap().len(), 3); assert_eq!(ok("fila_eventos", json!({"fila": q, "dias": 2}))["eventos"].as_array().unwrap().len(), 1, "o prazo menor apaga os velhos"); assert!(cmd("fila_eventos", c, json!({"fila": q, "dias": 0})).is_err()); ok("fila_excluir", json!({"fila": q}));
}
#[test]
fn filho_usa_a_propria_conexao_e_pai_chama_agente() {
    use std::io::{Read, Write}; let s = std::net::TcpListener::bind("127.0.0.1:0").unwrap(); let u = format!("http://{}", s.local_addr().unwrap()); let visto = std::sync::Arc::new(std::sync::Mutex::new(String::new())); let v2 = visto.clone();
    std::thread::spawn(move || for x in s.incoming().flatten() { let mut x = x; let mut b = [0; 4096]; let n = x.read(&mut b).unwrap_or(0); v2.lock().unwrap().push_str(&String::from_utf8_lossy(&b[..n])); let _ = x.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\nConnection: close\r\n\r\nok"); });
    let m = mesa("z", false); let c = &m.1; let ok = |n: &str, v: Value| cmd(n, c, v).unwrap_or_else(|e| panic!("{n}: {e:#}")); let k = ok("conexao_salvar", json!({"nome": "Loja", "endereco": u, "tipo": "chave", "campo": "X-Chave", "local": "cabecalho", "segredo": "abc123"}))["id"].clone();
    ok("criar", json!({"nome": "Filho", "acoes": [{"tipo": "http", "nome": "H", "params": {"metodo": "GET", "url": u, "conexao": k}}]})); fluxos::autorizar(c, &json!({"fluxo": "Filho", "autorizado": true})).unwrap(); ok("criar", json!({"nome": "Pai", "acoes": [{"tipo": "fluxo", "nome": "F", "params": {"fluxo": "Filho"}}]})); let r = ok("executar", json!({"fluxo": "Pai", "esperar_s": 30})); assert_eq!(r["estado"], "ok", "{r}"); assert!(visto.lock().unwrap().contains("abc123"), "o filho usa a conexão guardada nele"); assert!(!r.to_string().contains("abc123"));
    let ag = so_core::Ctx { dir: c.dir.parent().unwrap().join("agentes"), headless: true }; let am = |n: &str, v: Value| (crate::agentes::app().cmds.iter().find(|k| k.name == n).unwrap_or_else(|| panic!("{n}")).run)(&ag, &v).unwrap_or_else(|e| panic!("{n}: {e:#}"));
    am("criar", json!({"nome": "Balcão", "topicos": [{"nome": "Prazo", "gatilho": {"tipo": "frases", "frases": ["prazo"]}, "nos": [{"tipo": "mensagem", "params": {"texto": "30 dias"}}]}]})); ok("criar", json!({"nome": "Pergunta", "acoes": [{"tipo": "agente", "nome": "A", "params": {"agente": "Balcão", "mensagem": "qual o prazo"}}]}));
    let r = ok("executar", json!({"fluxo": "Pergunta", "esperar_s": 30})); assert_eq!(r["estado"], "falha", "sem publicar não responde"); am("publicar", json!({"agente": "Balcão"})); let r = ok("executar", json!({"fluxo": "Pergunta", "esperar_s": 30})); assert_eq!(r["estado"], "ok", "{r}"); assert!(r["passos"].to_string().contains("30 dias"), "{r}");
}
#[test]
fn definicao_com_referencias() {
    let m = mesa("r", false); let c = &m.1; let y = json!({"swagger": "2.0", "info": {"title": "Ref"}, "host": "127.0.0.1:9", "schemes": ["http"], "parameters": {"Loja": {"name": "loja", "in": "query", "required": true, "type": "string"}}, "definitions": {"Fim": {"type": "object", "properties": {"rua": {"type": "string"}}}, "Pedido": {"type": "object", "required": ["cliente"], "properties": {"cliente": {"type": "string"}, "entrega": {"$ref": "#/definitions/Fim"}}}}, "responses": {"Ok": {"description": "ok", "schema": {"$ref": "#/definitions/Pedido"}}}, "paths": {"/p": {"post": {"operationId": "cria", "parameters": [{"$ref": "#/parameters/Loja"}, {"name": "corpo", "in": "body", "schema": {"$ref": "#/definitions/Pedido"}}], "responses": {"200": {"$ref": "#/responses/Ok"}}}}}});
    let id = cmd("conector_importar", c, json!({"texto": y.to_string()})).unwrap()["id"].clone(); let l = cmd("conectores", c, json!({})).unwrap(); let t = l.to_string(); assert!(t.contains("\"loja\"") && t.contains("\"cliente\""), "parâmetro e corpo reaproveitados: {t}"); assert!(!id.is_null());
}
#[test]
fn digita_por_ime() {
    let m = mesa("i", false); let u = site(); let n = |mut p: Value| { p["navegador"] = json!("%Navegador%"); p }; m.poe("i", "", json!([a("nav_edge", json!({"url": u})), sai("nav_js", n(json!({"codigo": "() => { window.fins = []; document.querySelector('#nome').addEventListener('compositionend', e => fins.push(e.data)); return 1; }"})), json!({"ResultadoPagina": "Z"})), a("nav_preenche", n(json!({"elemento": "#nome", "texto": "日本 語", "ime": true}))), a("nav_el_detalhe", n(json!({"elemento": "#nome"}))), sai("nav_js", n(json!({"codigo": "() => fins.length"})), json!({"ResultadoPagina": "Fins"})), a("nav_fecha", n(json!({})))]));
    fluxos::autorizar(&m.1, &json!({"fluxo": "i", "autorizado": true})).unwrap(); let v = m.ok("i"); assert_eq!(v["ValorAtributo"], "日本 語", "{v}"); assert!(v.to_string().contains("\"Fins\":2") || v.to_string().contains("\"Fins\":\"2\""), "uma composição por palavra: {v}");
}
#[test]
fn intervalo_da_tabela_dinamica() {
    let m = mesa("t", false); m.poe("t", "", json!([a("xl_inicia", json!({})), a("xl_salva", json!({"excel": "%Excel%", "modo": "como", "arquivo": "d.xlsx"}))])); m.ok("t"); let q = m.1.dir.join("arquivos/d.xlsx");
    { use std::io::{Read, Write}; let mut z = zip::ZipArchive::new(std::fs::File::open(&q).unwrap()).unwrap(); let mut l = vec![]; for i in 0..z.len() { let mut f = z.by_index(i).unwrap(); let mut b = vec![]; f.read_to_end(&mut b).unwrap(); l.push((f.name().unwrap().to_string(), b)) } l.push(("xl/pivotTables/pivotTable1.xml".into(), br#"<pivotTableDefinition xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main" name="Resumo"><location ref="B3:E12"/></pivotTableDefinition>"#.to_vec())); let mut w = zip::ZipWriter::new(std::fs::File::create(&q).unwrap()); for (n, b) in l { w.start_file(n, zip::write::SimpleFileOptions::default()).unwrap(); w.write_all(&b).unwrap() } w.finish().unwrap(); }
    fluxos::criar(&m.1, &json!({"nome": "l", "desk": true})).unwrap(); m.poe("l", "", json!([a("xl_inicia", json!({"modo": "arquivo", "arquivo": "d.xlsx"})), a("xl_tabela", json!({"excel": "%Excel%", "nome": "resumo"}))])); let v = m.ok("l"); let t = v.to_string(); assert!(t.contains("\"B\"") && t.contains("\"E\"") && t.contains(":3") && t.contains(":12"), "{t}");
}
