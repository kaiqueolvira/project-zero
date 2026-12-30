//! Conversas de ponta a ponta, sem tela e sem IA.
use super::{*, autoria::{publicar, reverter}};
pub fn ctx() -> Ctx { Ctx { dir: std::env::temp_dir().join(format!("so-ag-{}", novo_id("t"))).join("agentes"), headless: true } }
pub fn fim(c: &Ctx) { std::fs::remove_dir_all(c.dir.parent().unwrap()).unwrap() }
pub fn textos_de(r: &Value) -> String { lista(r, "novas").iter().filter(|m| txt(m, "de") == "agente").map(|m| txt(m, "texto")).collect::<Vec<_>>().join("|") }
/// Um agente com estes tópicos e uma conversa de teste aberta.
pub struct Cena { pub c: Ctx, pub id: String }
impl Cena {
    pub fn com(x: Value) -> Cena { let c = ctx(); let mut a = json!({"nome": "Loja"}); for (k, v) in x.as_object().unwrap() { if k != "variaveis" { a[k] = v.clone() } } criar(&c, &a).unwrap(); for v in lista(&x, "variaveis") { let mut v = v.clone(); v["agente"] = json!("Loja"); variavel_salvar(&c, &v).unwrap(); } let r = iniciar(&c, &json!({"agente": "Loja"})).unwrap(); Cena { id: txt(&r, "conversa").to_owned(), c } }
    pub fn manda(&self, x: Value) -> Value { let mut a = json!({"agente": "Loja", "conversa": self.id}); for (k, v) in x.as_object().unwrap() { a[k] = v.clone() } conversar(&self.c, &a).unwrap() }
    pub fn diz(&self, m: &str) -> String { textos_de(&self.manda(json!({"mensagem": m}))) }
}
pub fn top(nome: &str, frase: &str, nos: Value) -> Value { json!({"nome": nome, "gatilho": {"tipo": "frases", "frases": [frase]}, "nos": nos}) }
pub fn msg(t: &str) -> Value { json!({"tipo": "mensagem", "params": {"texto": t}}) }

#[test]
fn conversa_inteira() {
    let c = ctx(); let r = criar(&c, &json!({"nome": "Loja", "modelo": "atendimento"})).unwrap(); assert!(!lista(&r, "problemas").iter().any(|p| txt(p, "nivel") == "erro"), "{r}"); let r = iniciar(&c, &json!({"agente": "Loja"})).unwrap(); assert_eq!(r["novas"][0]["texto"], "Olá! Sou Loja. Como posso ajudar?"); let k = Cena { id: txt(&r, "conversa").to_owned(), c };
    assert!(k.diz("que horas voces abrem?").contains("8h")); assert_eq!(k.diz("quero trocar um produto com defeito"), "Em que dia você comprou?"); assert!(k.diz("sei lá").starts_with("Não entendi")); let t = k.diz("horário de funcionamento"); assert!(t.contains("8h") && t.ends_with("Em que dia você comprou?"), "{t}"); assert!(k.diz("05/01/2020").starts_with("Pode trocar! Traga o produto e a nota de 05/01/2020"));
    assert!(k.diz("xyz abc").contains("Não entendi")); assert!(k.diz("tchau").contains("nota")); let r = k.manda(json!({"mensagem": "5"})); assert_eq!((textos_de(&r).as_str(), txt(&r, "estado")), ("Obrigado pela nota!", "encerrada")); let an = uso::analise(&k.c, &json!({"agente": "Loja", "testes": true})).unwrap(); assert_eq!((an["conversas"].as_u64(), an["resolvidas"].as_u64(), an["nota"].as_f64()), (Some(1), Some(1), Some(5.0)), "{an}"); fim(&k.c);
}
#[test]
fn gatilhos_por_tipo_condicao_e_prioridade() {
    let g = |n: &str, g: Value, t: &str| json!({"nome": n, "gatilho": g, "nos": [msg(t)]});
    let k = Cena::com(json!({"topicos": [
        g("E2", json!({"tipo": "evento", "evento": "pedido", "prioridade": 2}), "segundo {Sistema.Atividade.Valor}"), g("E1", json!({"tipo": "evento", "evento": "PEDIDO", "prioridade": 1}), "primeiro"), g("E3", json!({"tipo": "evento", "evento": "outro"}), "nunca"),
        g("Não", json!({"tipo": "evento", "evento": "pedido", "condicao": {"formula": "1 > 2"}}), "nunca"), g("Msg", json!({"tipo": "mensagem"}), "ouvi {Sistema.Mensagem}"), top("Frete", "qual o frete", json!([msg("R$ 10")]))]}));
    let r = k.manda(json!({"evento": {"nome": "pedido", "valor": 7}})); assert_eq!(textos_de(&r), "primeiro|segundo 7"); assert_eq!(k.diz("qual o frete"), "ouvi qual o frete|R$ 10"); fim(&k.c);
}
#[test]
fn inatividade_uma_vez_por_silencio() {
    let k = Cena::com(json!({"topicos": [{"nome": "Parado", "gatilho": {"tipo": "inativo", "segundos": 1}, "nos": [msg("Ainda aí?")]}, top("P", "perguntar", json!([{"tipo": "pergunta", "params": {"texto": "Nome?", "var": "n"}}, msg("Oi {n}")]))]}));
    k.diz("perguntar"); let v = |k: &Cena| textos_de(&inatividade(&k.c, &json!({"agente": "Loja", "conversa": k.id})).unwrap()); assert_eq!(v(&k), ""); std::thread::sleep(std::time::Duration::from_millis(1100)); let t = v(&k); assert!(t.starts_with("Ainda aí?"), "{t}"); assert_eq!(v(&k), ""); assert_eq!(k.diz("Ana"), "Oi Ana"); fim(&k.c);
}
#[test]
fn entradas_e_saidas_do_topico() {
    let k = Cena::com(json!({"topicos": [
        {"nome": "Soma", "gatilho": {"tipo": "redirecionado"}, "entradas": [{"nome": "a", "tipo": "numero", "pergunta": "Quanto?", "validar": "a > 0", "invalida": "Maior que zero"}, {"nome": "b", "tipo": "numero", "modo": "fixo", "valor": "=2"}], "saidas": [{"nome": "r", "tipo": "numero"}], "nos": [{"tipo": "definir", "params": {"var": "r", "valor": "=a + b"}}]},
        top("Conta", "fazer conta", json!([{"tipo": "redirecionar", "params": {"topico": "Soma", "saidas": {"r": "total"}}}, msg("Deu {total}")]))]}));
    assert_eq!(k.diz("fazer conta"), "Quanto?"); assert!(k.diz("0").contains("Maior que zero")); assert_eq!(k.diz("5"), "Deu 7"); fim(&k.c);
}
#[test]
fn pergunta_com_validacao_repeticao_e_desistencia() {
    let k = Cena::com(json!({"topicos": [
        top("Idade", "informar idade", json!([{"tipo": "pergunta", "params": {"texto": "Idade?", "tipo": "numero", "var": "i", "validar": "i >= 18", "invalida": "Só maiores", "repeticoes": ["Primeira", "Segunda"], "tentativas": 2, "falha": "valor", "padrao": "=99", "falha_texto": "Vou seguir"}}, msg("Tem {i}")])),
        top("Segredo", "guardar segredo", json!([{"tipo": "pergunta", "params": {"texto": "Senha?", "var": "s", "sensivel": true}}, msg("ok")])),
        top("Vários", "marcar números", json!([{"tipo": "pergunta", "params": {"texto": "Quais?", "tipo": "numero", "var": "l", "multiplos": true}}, msg("{CountRows(l)}")]))]}));
    k.diz("informar idade"); assert_eq!(k.diz("tenho 12"), "Só maiores"); assert_eq!(k.diz("sei não"), "Segunda"); assert_eq!(k.diz("não digo"), "Vou seguir|Tem 99"); k.diz("informar idade"); assert_eq!(k.diz("30"), "Tem 30");
    k.diz("guardar segredo"); let r = k.manda(json!({"mensagem": "xpto123"})); assert!(!r["novas"].to_string().contains("xpto123") && !r["rastro"].to_string().contains("xpto123"), "{r}"); assert!(!std::fs::read_to_string(arq(&k.c, &k.id).unwrap()).unwrap().contains("\"texto\":\"xpto123\""));
    k.diz("marcar números"); assert_eq!(k.diz("3, 5 e 8"), "3"); fim(&k.c);
}
#[test]
fn laco_salto_e_analise() {
    let k = Cena::com(json!({"topicos": [top("Laço", "listar itens", json!([{"tipo": "analisar", "params": {"valor": "\"[{\"\"n\"\":\"\"a\"\",\"\"q\"\":1},{\"\"n\"\":\"\"b\"\",\"\"q\"\":2}]\"", "esquema": [{"n": "texto", "q": "numero"}], "var": "l"}}, {"tipo": "laco", "params": {"lista": "l", "var": "x", "indice": "k"}, "ramos": [{"nome": "Cada item", "acoes": [msg("{k}:{x.n}")]}]}, msg("fim")])), top("Tipo", "trocar tipo", json!([{"tipo": "definir", "params": {"var": "z", "valor": "=1"}}, {"tipo": "definir", "params": {"var": "z", "valor": "texto"}}, msg("nunca")]))]}));
    assert_eq!(k.diz("listar itens"), "1:a|2:b|fim"); let r = k.manda(json!({"mensagem": "trocar tipo"})); assert!(!textos_de(&r).contains("nunca") && r["rastro"].to_string().contains("guarda número e recebeu texto"), "{r}"); assert_eq!(r["sistema"]["ErroCodigo"], "TIPO_INCOMPATIVEL"); fim(&k.c);
}
#[test]
fn cartao_adaptavel_vira_variaveis() {
    let corpo = json!({"type": "AdaptiveCard", "version": "1.5", "body": [{"type": "Input.Text", "id": "nome", "label": "Nome", "isRequired": true, "errorMessage": "Diga o nome"}, {"type": "Input.Number", "id": "q", "label": "Quantos"}], "actions": [{"type": "Action.Submit", "title": "Ir"}]}).to_string();
    let k = Cena::com(json!({"topicos": [top("Cartão", "abrir cartão", json!([{"tipo": "cartao", "params": {"corpo": corpo, "saidas": {"nome": "n", "q": "q"}}}, msg("{n} quer {q + 1}")]))]}));
    let r = k.manda(json!({"mensagem": "abrir cartão"})); let m = lista(&r, "novas").last().unwrap(); assert!(m["interativo"] == true && m["cartoes"][0]["corpo"]["type"] == "AdaptiveCard", "{r}"); let e = conversar(&k.c, &json!({"agente": "Loja", "conversa": k.id, "formulario": {}})).unwrap_err().to_string(); assert_eq!(e, "Diga o nome"); assert_eq!(textos_de(&k.manda(json!({"formulario": {"nome": "Bia", "q": "4"}}))), "Bia quer 5"); fim(&k.c);
}
#[test]
fn mensagem_leva_cartoes_botoes_evento_e_atividade() {
    let k = Cena::com(json!({"topicos": [top("Rico", "mostrar tudo", json!([{"tipo": "mensagem", "params": {"texto": "Oi", "cartoes": [{"tipo": "basico", "titulo": "Cor {1 + 1}"}], "opcoes": ["Sim", {"texto": "Site", "tipo": "url", "valor": "https://exemplo.com.br"}], "voz": "<break/>oi"}}, {"tipo": "evento", "params": {"nome": "abrir", "valor": "=3"}}, {"tipo": "atividade", "params": {"atividade": "digitando"}}]))]}));
    let r = k.manda(json!({"mensagem": "mostrar tudo"})); let n: Vec<&Value> = lista(&r, "novas").iter().filter(|m| txt(m, "de") == "agente").collect(); assert_eq!(n[0]["cartoes"][0]["titulo"], "Cor 2"); assert_eq!(n[0]["opcoes"][1]["valor"], "https://exemplo.com.br"); assert_eq!(n[0]["voz"], "<break/>oi"); assert_eq!((txt(&n[1]["evento"], "nome"), n[1]["evento"]["valor"].as_i64()), ("abrir", Some(3))); assert_eq!(n[2]["atividade"]["tipo"], "digitando"); fim(&k.c);
}
#[test]
fn valores_de_fora_so_nas_marcadas() {
    let k = Cena::com(json!({"variaveis": [{"nome": "origem", "tipo": "texto", "externa": true}, {"nome": "interna", "tipo": "texto"}], "topicos": [top("Ver", "ver origem", json!([msg("{Global.origem}/{Global.interna}")]))]}));
    k.manda(json!({"variaveis": {"ORIGEM": "rua", "interna": "não"}})); assert_eq!(k.diz("ver origem"), "rua/"); k.diz("/debug set Global.interna \"x\""); assert_eq!(k.diz("ver origem"), "rua/x"); fim(&k.c);
}
#[test]
fn publicar_congela_o_uso_e_reverter_volta() {
    let k = Cena::com(json!({"topicos": [top("Oi", "dizer oi", json!([msg("um")]))]})); let a = |x: Value| { let mut b = json!({"agente": "Loja"}); for (q, v) in x.as_object().unwrap() { b[q] = v.clone() } b }; assert_eq!(publicar(&k.c, &a(json!({"nota": "x"}))).unwrap()["versao"], 1); topico_salvar(&k.c, &a(json!({"topico": "Oi", "nos": [msg("dois")]}))).unwrap();
    let r = iniciar(&k.c, &a(json!({"canal": "uso"}))).unwrap(); let r = conversar(&k.c, &a(json!({"conversa": r["conversa"], "canal": "uso", "mensagem": "dizer oi"}))).unwrap(); assert_eq!(textos_de(&r), "um"); assert_eq!(k.diz("dizer oi"), "dois"); reverter(&k.c, &a(json!({}))).unwrap(); assert_eq!(k.diz("dizer oi"), "um"); fim(&k.c);
}
#[test]
fn ia_propoe_e_muda_com_conferencia() {
    let p = proposta("Ajudar com trocas de telas quebradas", "claro! {\"nome\":\"Trocas\",\"assuntos\":[{\"nome\":\"Prazo\",\"frases\":[\"qual o prazo\"],\"resposta\":\"30 dias\"},{\"nome\":\"\"}]}"); assert_eq!((txt(&p, "nome"), lista(&p, "sugestoes").len()), ("Trocas", 1)); assert_eq!(txt(&proposta("Ajudar com trocas de telas quebradas", "não sei"), "nome"), "Ajudar com trocas de telas");
    let k = Cena::com(json!({"topicos": [top("Oi", "dizer oi", json!([msg("um"), msg("dois")]))]})); let a = json!({"agente": "Loja", "topico": "Oi"}); let d = Loja::new(&k.c).ler("Loja").unwrap(); let t = topico(&d, "Oi").unwrap(); let r = aplica_ia(&k.c, &a, t, "{\"mudancas\":[{\"fazer\":\"alterar\",\"n\":1,\"texto\":\"UM\"},{\"fazer\":\"excluir\",\"n\":2},{\"fazer\":\"excluir\",\"n\":9},{\"fazer\":\"adicionar\",\"depois\":1,\"tipo\":\"pergunta\",\"texto\":\"Pedido?\",\"var\":\"Nº pedido\",\"identificar\":\"numero\"}]}").unwrap(); assert_eq!(r["mudancas"], 3); assert_eq!(k.diz("dizer oi"), "UM|Pedido?"); assert!(aplica_ia(&k.c, &a, t, "nada").is_err()); fim(&k.c);
}
#[test]
fn conhecimento_com_grupos_oficial_copia_e_arquivo_original() {
    let k = Cena::com(json!({"topicos": [], "variaveis": [{"nome": "tom", "tipo": "texto", "padrao": "formal"}]})); let a = |x: Value| { let mut b = json!({"agente": "Loja"}); for (q, v) in x.as_object().unwrap() { b[q] = v.clone() } b }; use base64::Engine; let b64 = |s: &str| base64::engine::general_purpose::STANDARD.encode(s);
    let add = |n: &str, t: &str| conhecimento_adicionar(&k.c, &a(json!({"arquivo": n, "conteudo_base64": b64(t)}))).unwrap(); let f1 = add("prazo.txt", "O prazo de troca é de trinta dias."); let f2 = add("prazo.txt", "O prazo de entrega é de cinco dias."); assert_eq!(f2["nome"], "prazo (2).txt"); let g = grupo_salvar(&k.c, &a(json!({"nome": "Regras", "instrucoes": "Responda em tom {Global.tom}", "fontes": [f1["id"]]}))).unwrap();
    let so = conhecimento_buscar(&k.c, &a(json!({"pergunta": "qual o prazo", "fontes": [g["id"]]}))).unwrap(); assert_eq!((so.as_array().unwrap().len(), txt(&so[0], "fonte")), (1, "prazo.txt")); conhecimento_alterar(&k.c, &a(json!({"id": f1["id"], "oficial": true}))).unwrap(); assert_eq!(conhecimento_buscar(&k.c, &a(json!({"pergunta": "prazo de troca"}))).unwrap()[0]["oficial"], true);
    let v = conhecimento_baixar(&k.c, &a(json!({"id": f1["id"]}))).unwrap(); assert!(v.to_string().contains(&b64("O prazo de troca é de trinta dias.")), "{v}"); grupo_excluir(&k.c, &a(json!({"id": g["id"], "arquivos": true}))).unwrap(); let d = Loja::new(&k.c).ler("Loja").unwrap(); assert!(lista(&d, "grupos").is_empty() && lista(&d, "conhecimento").len() == 1); assert_eq!(saber::estado(&k.c, &d["conhecimento"][0]), "pronta"); std::fs::remove_file(saber::arquivo(&k.c, txt(&f2, "id")).unwrap()).unwrap(); assert_eq!(saber::estado(&k.c, &d["conhecimento"][0]), "erro"); fim(&k.c);
}
#[test]
fn rigor_dados_da_conversa_e_nota_da_resposta() {
    let d = json!({"ia": {}, "conhecimento": []}); let c = ctx(); let dados = json!([{"Conteudo": "Garantia de noventa dias para telas novas", "Titulo": "Garantia", "Endereco": "loja://g"}, {"Conteudo": "Frete grátis"}]); let f = |m: &'static str, q: &str| saber::acha(&c, &d, q, &saber::Filtro { moderacao: m, dados: dados.clone(), ..Default::default() }, 5).unwrap(); let l = f("alta", "garantia telas"); assert_eq!((l.len(), txt(&l[0], "onde")), (1, "loja://g")); let q = "garantia vale comprei usada"; assert!(f("alta", q).is_empty() && f("baixa", q).len() == 1);
    let k = Cena::com(json!({"topicos": [top("Oi", "dizer oi", json!([msg("olá")]))]})); let r = k.manda(json!({"mensagem": "dizer oi"})); let m = lista(&r, "novas").last().unwrap()["id"].clone(); resposta_avaliar(&k.c, &json!({"conversa": k.id, "mensagem": m, "nota": -1, "comentario": "seco"})).unwrap(); assert!(motor::ler(&k.c, &k.id).unwrap()["msgs"].as_array().unwrap().iter().any(|x| x["ajudou"] == -1 && x["comentario"] == "seco")); assert!(resposta_avaliar(&k.c, &json!({"conversa": k.id, "mensagem": m, "nota": 9})).is_err()); fim(&k.c);
}
