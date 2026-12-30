//! Prova de paridade, terceira parte. O número é o da função na lista de docs/power/agentes.md.
use super::{testes::*, *};
use crate::{fluxos, ia::falsa};
struct Ve(Vec<String>);
impl Ve {
    fn v(&mut self, ok: bool, n: &str, x: impl std::fmt::Display) { if !ok { self.0.push(format!("{n}: {}", x.to_string().chars().take(700).collect::<String>())) } }
    fn igual(&mut self, a: &str, b: &str, n: &str) { self.v(a == b, n, format!("veio «{a}», esperava «{b}»")) }
    fn erro(&mut self, r: Result<Value>, p: &str, n: &str) { let t = match &r { Ok(_) => "passou".to_owned(), Err(x) => format!("{x:#}") }; self.v(r.is_err() && t.contains(p), n, t) }
}
impl Drop for Ve { fn drop(&mut self) { if !std::thread::panicking() { assert!(self.0.is_empty(), "\n{}", self.0.join("\n")) } } }
fn a(mut x: Value) -> Value { x["agente"] = json!("Loja"); x }
fn no(t: &str, p: Value) -> Value { json!({"tipo": t, "params": p}) }
fn per(p: Value) -> Value { no("pergunta", p) }
fn gat(n: &str, g: Value, nos: Value) -> Value { json!({"nome": n, "gatilho": g, "nos": nos}) }
fn novo(k: &Cena) -> Cena { let r = iniciar(&k.c, &a(json!({}))).unwrap(); Cena { id: txt(&r, "conversa").to_owned(), c: Ctx { dir: k.c.dir.clone(), headless: true } } }
fn falado(k: &Cena) -> Cena { let r = iniciar(&k.c, &a(json!({"voz": true}))).unwrap(); Cena { id: txt(&r, "conversa").to_owned(), c: Ctx { dir: k.c.dir.clone(), headless: true } } }
fn passo(u: &str, x: Value) -> String { let mut r = json!({"usar": u, "entradas": {}}); for (k, v) in x.as_object().unwrap() { r[k] = v.clone() } r.to_string() }
fn doc(k: &Cena) -> Value { Loja::new(&k.c).ler("Loja").unwrap() }
/// Número da primeira opção depois dos tópicos no plano da IA.
fn livre(k: &Cena) -> usize { lista(&doc(k), "topicos").iter().filter(|t| t["ativo"] != false && t["sistema"].is_null() && matches!(txt(&t["gatilho"], "tipo"), "agente" | "frases")).count() + 1 }
fn orq(k: &Cena, livre: bool) { alterar(&k.c, &a(json!({"ia": {"orquestra": true, "livre": livre}, "instrucoes": "Seja breve"}))).unwrap(); }
fn pedido(f: &falsa::Falsa, i: usize) -> String { f.pedidos.lock().unwrap().get(i).map(|x| x["messages"].to_string()).unwrap_or_default() }
fn erros(k: &Cena, d: &Value) -> String { problemas(&k.c, d).iter().map(|p| p.to_string()).collect() }

#[test]
fn perguntas_que_desistem_e_variam() {
    let mut e = Ve(vec![]); let sai = |f: &str| json!([per(json!({"texto": "Quantos?", "tipo": "numero", "var": "q", "tentativas": 1, "repetir": "De novo?", "falha": f, "falha_topico": "Socorro"})), msg("q={q}")]);
    let k = Cena::com(json!({"topicos": [top("Esc", "quero escalar", sai("escalar")), top("Vaz", "quero vazio", sai("vazio")), top("Top", "quero topico", sai("topico")), gat("Socorro", json!({"tipo": "redirecionado"}), json!([msg("socorro chegou")])),
        top("Zero", "quero nada", json!([per(json!({"texto": "Quantos?", "tipo": "numero", "var": "z", "tentativas": 0, "falha": "vazio"})), msg("z={z}")])),
        top("Sempre", "quero sempre", json!([no("definir", json!({"var": "s", "valor": "Ana"})), per(json!({"texto": "Nome?", "tipo": "texto", "var": "s", "pular": false})), msg("s={s}")])), top("Pula", "quero pular", json!([no("definir", json!({"var": "s", "valor": "Ana"})), per(json!({"texto": "Nome?", "tipo": "texto", "var": "s"})), msg("s={s}")])),
        top("Varia", "quero variar", json!([no("mensagem", json!({"texto": "um", "variacoes": ["dois", "três"]}))])), top("Regra", "quero codigo", json!([per(json!({"texto": "Código?", "tipo": "texto", "var": "c", "validar": "IsMatch(c, \"^(AB\\d{2}|CD\\d{3})$\")", "invalida": "Código errado"})), msg("c={c}")])),
        top("Ultima", "qual a ultima", json!([msg("{Sistema.UltimaMensagem.Texto}/{If(IsBlank(Sistema.UltimaMensagem.Id), \"sem\", \"com\")}")])),
        top("Junta", "quero juntar", json!([per(json!({"texto": "N?", "tipo": "numero", "var": "n"})), {"tipo": "condicao", "ramos": [{"nome": "Sim", "condicao": {"juncao": "ou", "itens": [{"a": "n", "op": "igual", "b": "1"}, {"juncao": "e", "itens": [{"a": "n", "op": "maior", "b": "10"}, {"a": "n", "op": "menor", "b": "20"}]}]}, "acoes": [msg("entrou")]}, {"nome": "Caso contrário", "acoes": [msg("fora")]}]}]))]}));
    e.igual(&k.diz("quero escalar"), "Quantos?", "178 pergunta"); e.igual(&k.diz("sei lá"), "De novo?", "178 repete uma vez"); let r = k.manda(json!({"mensagem": "sei lá"})); e.igual(txt(&r, "estado"), "escalada", "178 vai para uma pessoa");
    let k = novo(&k); k.diz("quero vazio"); k.diz("hum"); e.igual(&k.diz("hum"), "q=", "180 segue em branco"); k.diz("quero topico"); k.diz("hum"); let t = k.diz("hum"); e.v(t.starts_with("socorro chegou"), "181 outro tópico", &t); let k = novo(&k); let q = k.diz("quero nada"); let r = k.manda(json!({"mensagem": "hum"})); e.v(textos_de(&r) == "z=", "181 nenhuma repetição", format!("{q} / {} {}", textos_de(&r), r["rastro"]));
    let k = novo(&k); e.igual(&k.diz("quero pular"), "s=Ana", "171 pula quando já tem valor"); e.igual(&k.diz("quero sempre"), "Nome?", "171 pergunta sempre"); e.igual(&k.diz("Bia"), "s=Bia", "171 resposta"); let vistas: std::collections::HashSet<String> = (0..60).map(|_| k.diz("quero variar")).collect(); e.v(vistas.len() == 3, "146 sorteia entre as três", format!("{vistas:?}"));
    k.diz("quero codigo"); e.igual(&k.diz("AB1"), "Código errado", "266 fora do padrão"); e.igual(&k.diz("CD123"), "c=CD123", "266 segunda alternativa"); k.diz("quero codigo"); e.igual(&k.diz("AB12"), "c=AB12", "266 primeira alternativa"); e.igual(&k.diz("qual a ultima"), "qual a ultima/com", "295");
    for (n, s) in [("1", "entrou"), ("15", "entrou"), ("5", "fora"), ("25", "fora")] { k.diz("quero juntar"); e.igual(&k.diz(n), s, &format!("199 E dentro de OU com {n}")) } fim(&k.c);
}

#[test]
fn plano_com_varias_intencoes_e_contexto() {
    let mut e = Ve(vec![]); let k = Cena::com(json!({"topicos": [top("Horário", "qual o horário", json!([msg("Abre às 8h")])), top("Endereço", "onde fica", json!([msg("Rua do Sol")])), {"nome": "Frete", "descricao": "calcula o frete", "gatilho": {"tipo": "agente"}, "entradas": [{"nome": "cidade", "tipo": "texto", "pergunta": "Qual a cidade?", "tentativas": 1, "repetir": "Cidade?", "validar": "Len(cidade) > 2", "invalida": "Nome curto", "falha": "valor", "padrao": "Centro"}], "nos": [msg("Frete para {cidade}")]}]})); orq(&k, false);
    let f = falsa::com(vec![passo("1", json!({})), passo("2", json!({})), passo("terminar", json!({}))]); e.igual(&k.diz("que horas abre e onde fica"), "Abre às 8h|Rua do Sol", "58 duas intenções no mesmo turno"); e.v(pedido(&f, 1).contains("Horário"), "58 o segundo passo sabe do primeiro", pedido(&f, 1)); drop(f);
    let f = falsa::com(vec![passo("3", json!({"entradas": {"cidade": "Recife"}})), passo("terminar", json!({}))]); e.igual(&k.diz("e o frete para lá, em Recife"), "Frete para Recife", "78 entrada vem do contexto"); let p = pedido(&f, 0); e.v(p.contains("que horas abre") && p.contains("Rua do Sol"), "60 histórico recente chega à IA", &p); drop(f);
    let f = falsa::com(vec![passo("3", json!({})), passo("terminar", json!({}))]); e.igual(&k.diz("calcule o frete"), "Qual a cidade?", "78 sem contexto, pergunta"); let t = k.diz("X"); e.v(t.contains("Nome curto") || t.contains("Cidade?"), "82/385 validação e texto próprio", &t); e.igual(&k.diz("Y"), "Frete para Centro", "82 uma repetição e valor padrão"); drop(f);
    // quinze passos
    let n = 20; let k = novo(&k); let f = falsa::com((0..n).map(|i| passo("3", json!({"entradas": {"cidade": format!("Cidade {i}")}}))).collect()); let r = k.manda(json!({"mensagem": "faça tudo"})); let q = f.pedidos.lock().unwrap().len(); e.v(q <= 16 && r["rastro"].to_string().contains("Parou em 15 passos"), "488 para em 15 passos", format!("{q} {}", textos_de(&r))); drop(f);
    // resposta sem fonte
    let k = novo(&k); let f = falsa::com(vec![passo("responder", json!({"resposta": "Paris"}))]); let t = k.diz("capital da França"); e.v(!t.contains("Paris"), "1234 sem conhecimento geral não responde", &t); let p = pedido(&f, 0); drop(f); orq(&k, true); let k = novo(&k); let f = falsa::com(vec![passo("responder", json!({"resposta": "Paris"}))]); e.igual(&k.diz("capital da França"), "Paris", "1234 com a chave ligada"); e.v(pedido(&f, 0) != p, "1234 o pedido muda com a chave", ""); drop(f); fim(&k.c);
}

#[test]
fn ferramenta_confirma_e_termina() {
    let mut e = Ve(vec![]); let k = Cena::com(json!({"topicos": []})); let fx = Ctx { dir: k.c.dir.parent().unwrap().join("fluxos"), headless: true };
    fluxos::criar(&fx, &json!({"nome": "Somar", "gatilho": {"tipo": "manual", "params": {"entradas": [{"nome": "n", "rotulo": "Número", "tipo": "numero"}]}}, "acoes": [{"tipo": "responder", "params": {"saidas": {"total": "@add(int(triggerBody()?['n']), 1)"}}}]})).unwrap();
    let id = ferr::ferramenta_salvar(&k.c, &a(json!({"tipo": "fluxo", "nome": "Somar", "descricao": "soma um", "config": {"fluxo": "Somar"}, "entradas": [{"nome": "n", "tipo": "numero", "obrigatorio": true}], "saidas": [{"nome": "total", "tipo": "numero", "ativa": true}], "confirmar": true}))).unwrap()["id"].clone(); orq(&k, true); let um = livre(&k).to_string();
    let f = falsa::com(vec![passo(&um, json!({"entradas": {"n": 4}})), passo("responder", json!({"resposta": "deu cinco"}))]); let r = k.manda(json!({"mensagem": "some 4"})); let t = textos_de(&r); e.v(f.pedidos.lock().unwrap().len() == 1 && t.contains("Somar") && !t.contains("deu cinco"), "381 pergunta antes de rodar", &t); let t = k.diz("sim"); e.v(t.contains("deu cinco"), "381 roda depois do sim", &t); drop(f);
    let k = novo(&k); let f = falsa::com(vec![passo(&um, json!({"entradas": {"n": 4}})), passo("responder", json!({"resposta": "tudo bem, não fiz"}))]); k.diz("some 4"); let r = k.manda(json!({"mensagem": "não"})); e.v(!r["rastro"].to_string().contains("\"total\":5"), "381 não roda depois do não", &r["rastro"]); drop(f);
    let com = |d: Value| { ferr::ferramenta_salvar(&k.c, &a(json!({"id": id, "confirmar": false, "depois": d}))).unwrap(); novo(&k) };
    let q = com(json!({"tipo": "fixa", "texto": "Total {total}!"})); let f = falsa::com(vec![passo(&um, json!({"entradas": {"n": 4}})), passo("terminar", json!({}))]); e.igual(&q.diz("some 4"), "Total 5!", "388 texto fixo com variável"); drop(f);
    let q = com(json!({"tipo": "ia"})); let f = falsa::com(vec![passo(&um, json!({"entradas": {"n": 4}})), "O total é cinco.".into(), passo("terminar", json!({}))]); let t = q.diz("some 4"); e.v(t.contains("O total é cinco."), "387 escrita pela IA", &t); e.v(pedido(&f, 1).contains('5'), "387 com as saídas", pedido(&f, 1)); drop(f);
    let q = com(json!({"tipo": "nada"})); let f = falsa::com(vec![passo(&um, json!({"entradas": {"n": 4}})), passo("terminar", json!({}))]); let t = q.diz("some 4"); e.v(!t.contains("Total") && !t.contains("O total"), "386 não responde", &t); drop(f); fim(&k.c);
}

#[test]
fn filhos_prioridade_historico_e_topicos() {
    let mut e = Ve(vec![]); let k = Cena::com(json!({"topicos": []})); orq(&k, true); let filho = |x: Value| ferr::filho_salvar(&k.c, &a(x)).unwrap(); let ev = |p: u32| json!({"tipo": "evento", "evento": "chegou", "prioridade": p});
    filho(json!({"nome": "Segundo", "descricao": "b", "instrucoes": "diga", "gatilho": ev(2)})); filho(json!({"nome": "Primeiro", "descricao": "a", "instrucoes": "diga", "gatilho": ev(1)})); filho(json!({"nome": "Terceiro", "descricao": "c", "instrucoes": "diga", "gatilho": ev(2)}));
    let k2 = novo(&k); let f = falsa::com(["um", "dois", "tres"].iter().map(|x| passo("responder", json!({"resposta": x}))).collect()); let r = k2.manda(json!({"evento": {"nome": "chegou", "valor": 1}})); let nomes: Vec<String> = (0..3).map(|i| { let p = pedido(&f, i); ["Primeiro", "Segundo", "Terceiro"].iter().find(|n| p.contains(**n)).unwrap_or(&"?").to_string() }).collect(); e.v(nomes == ["Primeiro", "Segundo", "Terceiro"] || textos_de(&r) == "um|dois|tres" && lista(&r, "rastro").iter().filter(|x| x["info"] == "Respondeu").map(|x| txt(x, "topico")).collect::<Vec<_>>() == ["Primeiro", "Segundo", "Terceiro"], "495 prioridade e empate", format!("{nomes:?} {} {:?}", textos_de(&r), lista(&r, "rastro").iter().map(|x| format!("{}/{}", txt(x, "topico"), txt(x, "info"))).collect::<Vec<_>>())); drop(f);
    // entrada que não veio, saída e resposta pronta
    let k = Cena::com(json!({"topicos": []})); orq(&k, true); let um = livre(&k).to_string(); let id = { ferr::filho_salvar(&k.c, &a(json!({"nome": "Frete", "descricao": "calcula frete", "instrucoes": "Calcule para {cep}", "entradas": [{"nome": "cep", "tipo": "numero", "pergunta": "CEP?", "tentativas": 0, "falha": "valor", "padrao": "777", "falha_texto": "Vou usar o da loja"}], "saidas": [{"nome": "resposta", "tipo": "texto"}], "depois": {"tipo": "fixa", "texto": "Pronto: {resposta}"}}))).unwrap(); doc(&k)["filhos"][0]["id"].clone() };
    let k2 = novo(&k); let f = falsa::com(vec![passo(&um, json!({})), passo("responder", json!({"resposta": "R$ 9"})), passo("terminar", json!({}))]); e.igual(&k2.diz("quanto fica o envio"), "CEP?", "498 pergunta"); let t = k2.diz("não sei"); e.v(t.contains("Vou usar o da loja"), "498 mensagem própria", &t); e.v(pedido(&f, 1).contains("777"), "498/1192 valor definido chega ao filho", pedido(&f, 1)); e.v(t.contains("Pronto: R$ 9"), "1192 saída usada na resposta do filho", &t); drop(f);
    // tópico que só o filho tem
    let r = topico_salvar(&k.c, &a(json!({"nome": "Tabela", "descricao": "mostra a tabela", "gatilho": {"tipo": "agente"}, "filho": id, "nos": [msg("tabela do filho")]}))).unwrap(); e.v(!r.is_null(), "1194", &r); drop(k2); fim(&k.c);
    // histórico para o agente ligado
    let k = Cena::com(json!({"topicos": [msg_top()]})); criar(&k.c, &json!({"nome": "Outro", "ia": {"livre": true}, "topicos": []})).unwrap(); alterar(&k.c, &json!({"agente": "Outro", "ia": {"orquestra": true, "livre": true}, "instrucoes": "ajude"})).unwrap(); autoria::publicar(&k.c, &json!({"agente": "Outro"})).unwrap();
    for (h, tem) in [(true, true), (false, false)] { topico_salvar(&k.c, &a(top(&format!("Chama {h}"), &format!("passar {h}"), json!([no("agente", json!({"agente": "Outro", "mensagem": "resolva", "historico": h, "var": "r", "mostrar": true}))])))).unwrap(); let q = novo(&k); q.diz("minha cor é lilás"); let f = falsa::com(vec![passo("responder", json!({"resposta": "feito"}))]); let t = q.diz(&format!("passar {h}")); e.v(t.contains("feito"), "502 o ligado respondeu", &t); let p = pedido(&f, 0); e.v(p.contains("lilás") == tem, &format!("502 histórico {h}"), &p); drop(f) } fim(&k.c);
}
fn msg_top() -> Value { top("Cor", "minha cor", json!([msg("anotei")])) }

#[test]
fn respostas_do_conhecimento() {
    let mut e = Ve(vec![]); let k = Cena::com(json!({"topicos": [], "variaveis": [{"nome": "tom", "tipo": "texto", "padrao": "formal"}]})); let ad = |n: &str, t: &str| txt(&conhecimento_adicionar(&k.c, &a(json!({"nome": n, "texto": t}))).unwrap(), "id").to_owned(); let x = ad("Trocas", "O prazo de troca é de trinta dias."); ad("Promoção", "O prazo de troca na promoção é de dois dias.");
    let t = |n: &str, f: &str, nos: Value| { topico_salvar(&k.c, &a(top(n, f, nos))).unwrap(); };
    t("Nó", "busca no topico", json!([no("saber", json!({"pergunta": "prazo de troca", "fontes": [x], "instrucao": "Use tom {Global.tom}"}))])); t("Guarda", "busca guardada", json!([no("saber", json!({"pergunta": "prazo de troca", "var": "r", "enviar": false})), msg("guardei [{r}]")]));
    t("Cartão", "busca em cartao", json!([no("saber", json!({"pergunta": "prazo de troca", "var": "r", "enviar": false})), no("cartao", json!({"texto": "veja", "corpo": "={type: \"AdaptiveCard\", version: \"1.5\", body: Table({type: \"TextBlock\", text: r})}"}))]));
    let k = novo(&k); let f = falsa::com(vec!["Trinta dias.".into(), "Trinta.".into(), "Em trinta dias.".into()]); e.igual(&k.diz("busca no topico"), "Trinta dias.", "238"); let p = pedido(&f, 0); e.v(p.contains("Use tom formal"), "248 instrução com variável", &p); e.v(p.contains("trinta dias") && !p.contains("dois dias"), "326 só a fonte do nó", &p); e.igual(&k.diz("busca guardada"), "guardei [Trinta.]", "250 guarda sem enviar"); let r = k.manda(json!({"mensagem": "busca em cartao"})); e.v(r["novas"].to_string().contains("Em trinta dias."), "251 cartão com a resposta", &r["novas"]); drop(f);
    // idioma da conversa
    idioma::idioma_salvar(&k.c, &a(json!({"cod": "en-US"}))).unwrap(); let r = iniciar(&k.c, &a(json!({"idioma": "en-US"}))).unwrap(); let q = Cena { id: txt(&r, "conversa").to_owned(), c: Ctx { dir: k.c.dir.clone(), headless: true } }; let f = falsa::com(vec!["Thirty days.".into()]); q.diz("busca no topico"); let p = pedido(&f, 0).to_lowercase(); e.v(p.contains("inglês") || p.contains("english"), "548 a IA responde no idioma da conversa", &p); drop(f);
    orq(&k, true); let r = iniciar(&k.c, &a(json!({"idioma": "en-US"}))).unwrap(); let q = Cena { id: txt(&r, "conversa").to_owned(), c: Ctx { dir: k.c.dir.clone(), headless: true } }; let f = falsa::com(vec![passo("responder", json!({"resposta": "Hi"}))]); q.diz("hello"); let p = pedido(&f, 0).to_lowercase(); e.v(p.contains("inglês") || p.contains("english"), "552 idioma na orquestração", &p); drop(f);
    // arquivos do Office viram conhecimento
    for (i, x) in ["docx", "xlsx", "pptx", "pdf"].iter().enumerate() { let b = doc::gera(x, &format!("# Regras {x}\n\n| Item | Valor |\n|---|---|\n| senha do cofre {x} | {}77 |\n", i + 1)).unwrap(); let t = saber::texto_de(&format!("a.{x}"), &b); match t { Ok(t) => e.v(t.contains(&format!("{}77", i + 1)), &format!("1069 texto do {x}"), &t), Err(m) => e.v(false, &format!("1069 {x}"), m) } } fim(&k.c);
}

#[test]
fn prompts_formula_e_moderacao() {
    let mut e = Ve(vec![]); let k = Cena::com(json!({"topicos": []})); let p = |x: Value| prompts::prompt_salvar(&k.c, &a(x)); let r = p(json!({"nome": "Saudar", "texto": "Cumprimente {Upper(Input.nome)} em {idioma}", "entradas": [{"nome": "nome", "tipo": "texto", "exemplo": "ana"}, {"nome": "idioma", "tipo": "texto", "exemplo": "português"}]})).unwrap(); let id = r["id"].clone();
    let testa = |m: &str| { p(json!({"id": id, "moderacao": m})).unwrap(); let f = falsa::com(vec!["Olá".into()]); prompts::prompt_testar(&k.c, &a(json!({"prompt": id, "entradas": {"nome": "ana", "idioma": "português"}}))).unwrap(); pedido(&f, 0) };
    let (b, m, al) = (testa("baixa"), testa("media"), testa("alta")); e.v(b.contains("Cumprimente ANA em português"), "404 fórmula com a entrada", &b); e.v(b.len() < m.len() && m.len() < al.len(), "418 cada nível endurece o pedido", format!("{} {} {}", b.len(), m.len(), al.len())); p(json!({"id": id, "nome": "Dar oi"})).unwrap(); let l = prompts::prompts(&k.c, &a(json!({}))).unwrap().to_string(); e.v(l.contains("Dar oi") && !l.contains("Saudar"), "400 novo nome", &l); fim(&k.c);
}

#[test]
fn limites_do_agente() {
    let mut e = Ve(vec![]); let k = Cena::com(json!({"topicos": []})); alterar(&k.c, &a(json!({"descricao": "a".repeat(1024)}))).unwrap(); e.v(txt(&doc(&k), "descricao").len() == 1024, "29 no limite", ""); 
    let png = |w: u32, extra: usize| { use base64::Engine; let mut b = b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR".to_vec(); b.extend(w.to_be_bytes()); b.extend(64u32.to_be_bytes()); b.extend(vec![0; extra]); format!("data:image/png;base64,{}", base64::engine::general_purpose::STANDARD.encode(b)) };
    e.v(alterar(&k.c, &a(json!({"icone": png(192, 100)}))).is_ok(), "33 no limite", ""); e.erro(alterar(&k.c, &a(json!({"icone": png(193, 100)}))), "192", "33 largura"); e.erro(alterar(&k.c, &a(json!({"icone": png(64, 73 * 1024)}))), "72 KB", "33 peso"); e.erro(alterar(&k.c, &a(json!({"icone": "data:image/jpeg;base64,AAAA"}))), "PNG", "33 formato");
    edita(&k.c, &a(json!({})), |d| { let m = lista(d, "topicos")[0].clone(); while lista(d, "topicos").len() < 1000 { let mut t = m.clone(); t["id"] = json!(novo_id("t")); t["nome"] = json!(format!("T{}", lista(d, "topicos").len())); t["sistema"] = Value::Null; arr(d, "topicos").push(t) } Ok(()) }).unwrap(); e.erro(topico_salvar(&k.c, &a(top("Mais", "mais", json!([])))), "1.000", "93/570"); fim(&k.c);
    let k = Cena::com(json!({"topicos": []})); let r = conhecimento_adicionar(&k.c, &a(json!({"nome": "Um", "texto": "texto"}))).unwrap(); edita(&k.c, &a(json!({})), |d| { let m = d["conhecimento"][0].clone(); for i in 1..500 { let mut x = m.clone(); x["id"] = json!(format!("n{i}")); x["nome"] = json!(format!("N{i}")); arr(d, "conhecimento").push(x) } Ok(()) }).unwrap(); e.erro(conhecimento_adicionar(&k.c, &a(json!({"nome": "Mais", "texto": "x"}))), "500", "356/570 fontes"); e.v(!r.is_null(), "", ""); fim(&k.c);
    let v = json!({"nos": [no("saber", json!({"pergunta": "x", "instrucao": "a".repeat(8001)}))]}); let k = Cena::com(json!({"topicos": []})); let mut t = top("Longo", "longo", v["nos"].clone()); t["agente"] = json!("Loja"); let r = topico_salvar(&k.c, &t); let d = doc(&k); e.v(r.is_err() || erros(&k, &d).contains("8.000") || erros(&k, &d).contains("8000"), "248 limite de 8.000 letras", erros(&k, &d)); fim(&k.c);
}

#[test]
fn cem_mensagens_na_janela() {
    let mut e = Ve(vec![]); let k = Cena::com(json!({"topicos": [top("Eco", "eco", json!([msg("ok")]))]})); for i in 0..60 { k.diz(&format!("eco m{i}x")); } orq(&k, true); let f = falsa::com(vec![passo("responder", json!({"resposta": "certo"}))]); k.diz("lembra?"); let p = pedido(&f, 0); e.v(p.contains("m59x") && !p.contains("m0x"), "1157 as antigas saem", &p); drop(f); let v = motor::ler(&k.c, &k.id).unwrap(); e.v(lista(&v, "msgs").len() > 100, "1157 a conversa guarda tudo", lista(&v, "msgs").len()); fim(&k.c);
}

#[test]
fn voz_teclas_e_tempos() {
    let mut e = Ve(vec![]); let k = Cena::com(json!({"topicos": [top("Cpf", "informar cpf", json!([per(json!({"texto": "Digite", "tipo": "numero", "var": "c", "teclas": {"min": 3, "max": 3}})), msg("li {c}")])), top("Travado", "sem fala", json!([no("definir", json!({"var": "Sistema.Voz.SoTeclado", "valor": "=true"})), msg("só teclas")])), top("Corrido", "aviso longo", json!([no("mensagem", json!({"texto": "não corte", "interromper_fala": false}))]))]})); let s = |v: Value| motor::voz::voz_salvar(&k.c, &a(json!({"voz": v})));
    s(json!({"ligada": true, "tom": "alto"})).or_else(|_| s(json!({"ligada": true}))).unwrap(); let v = doc(&k)["voz"].clone(); e.v(v["ligada"] == true, "763 a voz liga no agente", &v);
    e.v(s(json!({"entre_teclas": 100})).is_err() && s(json!({"entre_teclas": 60000})).is_err() && s(json!({"entre_teclas": 4000})).is_ok(), "768 faixa do tempo entre teclas", &doc(&k)["voz"]); e.v(s(json!({"fim_tecla": 100})).is_err() && s(json!({"fim_tecla": 3000})).is_ok(), "769 faixa da tecla final", &doc(&k)["voz"]);
    let q = falado(&k); let r = q.manda(json!({"mensagem": "informar cpf"})); e.v(r["voz"].is_object(), "768/769 os tempos chegam à tela", &r["voz"]); let t = textos_de(&q.manda(json!({"mensagem": "/DTMFkey 123"}))); e.igual(&t, "li 123", "785 teclas no teste"); let r = q.manda(json!({"mensagem": "sem fala"})); e.v(r["voz"]["so_teclado"] == true, "782 só teclado", &r["voz"]); let r = q.manda(json!({"mensagem": "informar cpf"})); e.v(!textos_de(&r).contains("Digite"), "782 a fala é ignorada", &r["novas"]);
    let q = falado(&k); let r = q.manda(json!({"mensagem": "aviso longo"})); e.v(r["voz"]["interromper"] == false, "767 mensagem sem interrupção", &r["voz"]); fim(&k.c);
}
