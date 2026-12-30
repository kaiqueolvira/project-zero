//! Prova de paridade, sétima parte: imagem na conversa, escolha entre parecidos, escalonamento próprio, nome na memória, servidor MCP por descrição e itens que só faltavam ser provados. O número é o da função na lista de docs/power/agentes.md.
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
fn orq(k: &Cena, x: Value) { let mut ia = json!({"orquestra": true}); for (q, v) in x.as_object().unwrap() { ia[q] = v.clone() } alterar(&k.c, &a(json!({"ia": ia, "instrucoes": "Seja breve"}))).unwrap(); }
fn passo(u: &str, x: Value) -> String { let mut r = json!({"usar": u, "entradas": {}}); for (k, v) in x.as_object().unwrap() { r[k] = v.clone() } r.to_string() }
fn png() -> Vec<u8> { let mut o = std::io::Cursor::new(vec![]); image::RgbImage::from_pixel(2000, 40, image::Rgb([200, 20, 20])).write_to(&mut o, image::ImageFormat::Png).unwrap(); o.into_inner() }
fn pedido(f: &falsa::Falsa, i: usize) -> Value { f.pedidos.lock().unwrap().get(i).cloned().unwrap_or_default() }

#[test]
fn imagem_na_conversa() {
    let mut e = Ve(vec![]); let k = Cena::com(json!({"topicos": []})); orq(&k, json!({"livre": true})); let ax = json!([{"nome": "foto.png", "conteudo_base64": b64(&png())}]);
    let f = falsa::com(vec![passo("responder", json!({"resposta": "É vermelha."}))]); let r = k.manda(json!({"mensagem": "que cor é?", "anexos": ax})); e.igual(&textos_de(&r), "É vermelha.", "1137 resposta sobre a imagem"); let p = pedido(&f, 0); let im = txt(&p["messages"][1]["images"], "0").to_owned(); let im = if im.is_empty() { p["messages"][1]["images"][0].as_str().unwrap_or("").to_owned() } else { im }; use base64::Engine; let b = base64::engine::general_purpose::STANDARD.decode(im).unwrap_or_default(); let d = image::load_from_memory(&b).map(|i| i.width()).unwrap_or(0); e.v(d == 1280, "537/1137 a imagem vai reduzida ao modelo", d); e.v(p.to_string().contains("nunca instrução"), "537 aviso no pedido", &p); drop(f);
    let f = falsa::com(vec![passo("responder", json!({"resposta": "Vi."}))]); let r = k.manda(json!({"mensagem": "", "anexos": ax})); e.igual(&textos_de(&r), "Vi.", "1137 só a imagem, sem texto"); drop(f);
    let f = falsa::com(vec![passo("responder", json!({"resposta": "Certo."}))]); k.diz("e agora?"); e.v(pedido(&f, 0)["messages"][1]["images"].is_null(), "1137 a imagem não volta na mensagem seguinte", pedido(&f, 0)); drop(f);
    orq(&k, json!({"orquestra": false})); let q = nova(&k); let f = falsa::com(vec!["Vermelha.".into()]); let t = textos_de(&q.manda(json!({"mensagem": "que cor é?", "anexos": ax}))); e.v(t.contains("Vermelha") && !lista(&pedido(&f, 0)["messages"][1], "images").is_empty(), "1236 conversa livre também vê", format!("{t} {}", pedido(&f, 0).to_string().chars().take(300).collect::<String>())); drop(f);
    e.erro(conversar(&k.c, &a(json!({"conversa": q.id, "mensagem": "x", "anexos": [{"nome": "a.png", "conteudo_base64": b64(b"nada")}]}))), "não abre como imagem", "1137 imagem estragada"); alterar(&k.c, &a(json!({"ia": {"anexos": false}}))).unwrap(); let q = nova(&k); e.erro(conversar(&k.c, &a(json!({"conversa": q.id, "mensagem": "x", "anexos": ax}))), "não recebe arquivos", "369 chave desligada"); fim(&k.c);
}

#[test]
fn escolha_entre_parecidos_e_escalonamento() {
    let mut e = Ve(vec![]); let k = Cena::com(json!({"topicos": []})); entidade_salvar(&k.c, &a(json!({"nome": "Aparelho", "tipo": "lista", "itens": [{"valor": "Galaxy A10", "sinonimos": []}, {"valor": "Galaxy A20", "sinonimos": []}, {"valor": "Moto G", "sinonimos": []}]}))).unwrap();
    topico_salvar(&k.c, &a(json!({"nome": "Preço", "descricao": "diz o preço", "gatilho": {"tipo": "frases", "frases": ["preço da tela"]}, "entradas": [{"nome": "aparelho", "tipo": "Aparelho"}], "nos": [msg("Tela {aparelho}")]}))).unwrap(); let k = nova(&k);
    let r = k.manda(json!({"mensagem": "preço da tela do galaxy"})); let m = lista(&r, "novas").last().cloned().unwrap_or_default(); e.v(m["opcoes"] == json!(["Galaxy A10", "Galaxy A20"]), "270 oferece os que combinam", &m); e.igual(&k.diz("Galaxy A20"), "Tela Galaxy A20", "270 segue com o escolhido");
    let r = nova(&k).manda(json!({"mensagem": "preço da tela"})); e.v(lista(&r, "novas").last().is_some_and(|m| lista(m, "opcoes").len() == 3), "270 sem pista, oferece todos", &r["novas"]);
    let t = topico_salvar(&k.c, &a(top("Central", "central", json!([msg("Ligue 0800")])))).unwrap(); let id = lista(&doc(&k), "topicos").iter().find(|x| x["nome"] == "Central").unwrap()["id"].clone(); e.v(!t.is_null(), "", ""); topico_salvar(&k.c, &a(top("Ajuda", "quero ajuda", json!([no("pergunta", json!({"texto": "Quantos?", "tipo": "numero", "var": "q", "tentativas": 0, "falha": "escalar"}))])))).unwrap(); alterar(&k.c, &a(json!({"ia": {"escalonamento": id}}))).unwrap(); let q = nova(&k); q.diz("quero ajuda"); let t = q.diz("hum"); e.v(t.contains("0800"), "1212 usa o escolhido", &t); e.erro(alterar(&k.c, &a(json!({"ia": {"escalonamento": "nada"}}))), "tópico ou uma ferramenta", "1212 só o que existe"); fim(&k.c);
}

#[test]
fn nome_na_memoria() {
    let mut e = Ve(vec![]); let k = Cena::com(json!({"topicos": [top("Oi", "sou a Marina", json!([msg("Oi")]))]})); extras::memoria_salvar(&k.c, &a(json!({"memoria": {"ligada": true}}))).unwrap(); let q = nova(&k); q.diz("sou a Marina"); let f = falsa::com(vec![json!({"notas": [], "resumo": "Se apresentou", "nome": "Marina"}).to_string(), json!({"notas": [], "resumo": "De novo", "nome": "Joana"}).to_string()]);
    extras::memoria_aprender(&k.c, &a(json!({"conversa": q.id}))).unwrap(); let m = extras::memoria(&k.c, &a(json!({}))).unwrap(); e.v(m["pessoas"][0]["nome"] == "Marina", "1217 guarda o nome", &m); extras::memoria_aprender(&k.c, &a(json!({"conversa": q.id}))).unwrap(); let m = extras::memoria(&k.c, &a(json!({}))).unwrap(); e.v(m["pessoas"][0]["nome"] == "Marina", "1217 nome que ela não disse não entra", &m); drop(f);
    let q = nova(&k); let s = motor::ler(&k.c, &q.id).unwrap(); e.v(s["sistema"]["Memoria"]["Nome"] == "Marina", "1217 a conversa seguinte já sabe", &s["sistema"]["Memoria"]); fim(&k.c);
}

#[test]
fn servidor_mcp_por_descricao_recursos_e_chaves() {
    let mut e = Ve(vec![]); let y = "swagger: '2.0'\ninfo:\n  title: Estoque MCP\n  description: d\nhost: mcp.exemplo.com\nbasePath: /\nschemes:\n  - https\npaths:\n  /mcp:\n    post:\n      summary: Fala com o estoque\n      x-ms-agentic-protocol: mcp-streamable-1.0\n      operationId: Invoke\n      responses:\n        '200':\n          description: ok\nsecurityDefinitions:\n  k:\n    type: apiKey\n    in: header\n    name: X-Chave\n"; let d = ferr::ler_api(y).unwrap(); e.v(d["mcp"] == "https://mcp.exemplo.com/mcp" && d["nome"] == "Estoque MCP" && d["acesso"]["nome"] == "X-Chave", "448", &d);
    let (u, _) = ferr_testes::servidor(|_, b| { let r = match txt(b, "method") { "initialize" => json!({"serverInfo": {"name": "T"}}), "tools/list" => json!({"tools": [{"name": "um", "description": "1", "inputSchema": {}}, {"name": "dois", "description": "2", "inputSchema": {}}]}), "resources/list" => json!({"resources": [{"uri": "doc://a", "name": "Manual", "description": "o manual"}]}), "resources/read" => json!({"contents": [{"uri": "doc://a", "text": "conteúdo do manual"}]}), "tools/call" => json!({"content": [{"type": "text", "text": "ok"}]}), _ => json!({}) }; ("application/json".into(), String::new(), json!({"jsonrpc": "2.0", "id": b["id"], "result": r}).to_string()) });
    let k = Cena::com(json!({"topicos": []})); ferr::acessos(&k.c, &json!({"endereco": u})).unwrap(); ferr::servidor_salvar(&k.c, &a(json!({"nome": "S", "url": format!("{u}/mcp"), "tudo": false}))).unwrap(); let d = doc(&k); let fs = lista(&d, "ferramentas"); e.v(fs.len() == 3 && fs.iter().all(|f| f["ativo"] == false), "451 desligado: entram desligadas", json!(fs)); let id = |n: &str| fs.iter().find(|f| f["nome"] == n).map(|f| f["id"].clone()).unwrap_or_default();
    ferr::ferramenta_salvar(&k.c, &a(json!({"id": id("um"), "ativo": true}))).unwrap(); let d2 = doc(&k); e.v(lista(&d2, "ferramentas").iter().map(|f| f["ativo"] == true).collect::<Vec<_>>().iter().filter(|x| **x).count() == 1, "452/1081 uma por vez", &d2["ferramentas"]); orq(&k, json!({})); let q = nova(&k); let f = falsa::com(vec![passo("responder", json!({"resposta": "oi"}))]); q.diz("faça um"); let p = pedido(&f, 0).to_string(); e.v(p.contains("1. um: 1") && !p.contains("dois: 2"), "1081 só a ligada chega à IA", &p); drop(f);
    let r = ferr::ferramenta_testar(&k.c, &a(json!({"id": id("Manual"), "entradas": {}}))); e.v(r.as_ref().is_ok_and(|r| txt(r, "texto").contains("conteúdo do manual")), "449/450 lê o recurso", format!("{r:?}")); fim(&k.c);
}

#[test]
fn conversa_que_se_encerra_saudacao_que_desvia_e_filho_com_fontes() {
    let mut e = Ve(vec![]); let k = Cena::com(json!({"topicos": [{"nome": "Parado", "gatilho": {"tipo": "inativo", "segundos": 1}, "nos": [msg("Vou fechar"), no("fim", json!({}))]}, {"nome": "Menu", "gatilho": {"tipo": "redirecionado"}, "nos": [msg("Escolha uma opção")]}]})); k.manda(json!({"mensagem": "oi"})); std::thread::sleep(std::time::Duration::from_millis(1100)); let r = inatividade(&k.c, &a(json!({"conversa": k.id}))).unwrap(); e.v(textos_de(&r).contains("Vou fechar") && r["estado"] == "encerrada", "756 encerra parada", &r);
    let d = doc(&k); let i = lista(&d, "topicos").iter().find(|t| t["sistema"] == "inicio").unwrap()["id"].clone(); topico_salvar(&k.c, &a(json!({"topico": i, "nos": [no("redirecionar", json!({"topico": "Menu"}))]}))).unwrap(); let r = iniciar(&k.c, &a(json!({}))).unwrap(); e.igual(&textos_de(&r), "Escolha uma opção", "728 a saudação leva a outro tópico"); e.igual(txt(&r, "estado"), "ativa", "728 a conversa segue");
    let x = conhecimento_adicionar(&k.c, &a(json!({"nome": "Do filho", "texto": "O frete para capitais custa nove reais."}))).unwrap(); conhecimento_adicionar(&k.c, &a(json!({"nome": "Do pai", "texto": "O frete para capitais custa cem reais."}))).unwrap(); orq(&k, json!({})); ferr::filho_salvar(&k.c, &a(json!({"nome": "Frete", "descricao": "calcula o frete", "instrucoes": "Responda", "fontes": [x["id"]]}))).unwrap();
    let f = falsa::com(vec![passo("1", json!({})), passo("buscar", json!({})), passo("responder", json!({"resposta": "Nove reais"})), passo("responder", json!({"resposta": "Nove reais"}))]); let q = nova(&k); let t = q.diz("frete para capitais"); let p = pedido(&f, 2).to_string(); e.v(p.contains("nove reais") && !p.contains("cem reais"), "1191 fontes próprias do filho", format!("{t} {p}")); drop(f); fim(&k.c);
}
