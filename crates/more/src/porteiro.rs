//! Pedido feito pelo MCP que manda algo para fora deste computador espera o sim da pessoa, na tela do app.
//! Um documento ou e-mail lido por um assistente não pode, sozinho, enviar mensagem, ligar pasta de equipe nem abrir endereço.
use crate::{agenda, base::*};
use anyhow::{anyhow, bail, Result};
use serde_json::{json, Value};
use so_core::{cmd, s, save, App, Cmd, Ctx, Run};
use std::{collections::HashMap, hash::{Hash, Hasher}, sync::{Mutex, OnceLock}};

/// (app ou *, comando) -> função que barra. Cada linha vira uma função própria, porque o comando não sabe o próprio nome.
macro_rules! guarda { ($($a:literal: $($n:literal)+;)+) => { const GUARDA: &[(&str, &str, Run)] = &[$($(($a, $n, |c, a| passa($n, c, a)),)+)+]; } }
guarda! {
    "*": "equipe_pasta" "equipe_compartilhar" "equipe_entrar" "equipe_entregar" "web_imagem" "web_ficha" "web_pagina" "acervo" "acervo_minis" "acervo_baixar" "email_preparar" "pasta_guardar" "pasta_minha" "publicar_lugar" "publicar_enviar" "youtube_ligar" "youtube_enviar";
    "video": "projeto_pacote";
    "listas": "planilha_ligar" "lugar_procurar";
    "blocos": "tabela_ligar" "tabela_atualizar";
    "agenda": "conta_gravar" "enviar" "convite_enviar" "convite_responder" "votar" "reagir" "leitura_responder" "cancelar_envio" "tarefa_atribuir" "tarefa_responder" "boletim_enviar" "lista_sair"
        "imagens_baixar" "feed_gravar" "calendario_assinar" "calendario_publicar" "clima" "catalogo_gravar" "regra_gravar" "etapa_gravar" "modelo_gravar"
        "regras_importar" "regras_ligar" "regras_aplicar" "regra_em_uma" "etapa_rodar" "restaurar" "config" "rascunho_gravar" "certificado_confiar" "suplemento_gravar";
}
static REAIS: OnceLock<HashMap<(&'static str, &'static str), Run>> = OnceLock::new();
static VEZ: Mutex<()> = Mutex::new(());

/// Só o processo do MCP é barrado. No uso real não há como dispensar: `SO_MCP_DIRETO=1` só vale em teste, numa pasta de dados temporária e com o cofre de senhas falso.
fn pelo_mcp(c: &Ctx) -> bool { std::env::args().nth(1).as_deref() == Some("mcp") && !(std::env::var("SO_MCP_DIRETO").as_deref() == Ok("1") && std::env::var_os("SO_COFRE").is_some() && c.dir.starts_with(std::env::temp_dir())) }
fn app(c: &Ctx) -> &str { c.dir.file_name().and_then(|n| n.to_str()).unwrap_or("") }
pub fn por(mut l: Vec<App>) -> Vec<App> {
    let mut r = HashMap::new(); for a in &mut l { for c in &mut a.cmds { if let Some(g) = GUARDA.iter().find(|g| g.1 == c.name && (g.0 == "*" || g.0 == a.id)) { r.insert((a.id, c.name), c.run); c.run = g.2; c.desc = Box::leak(format!("{}. Pelo MCP, espera a pessoa confirmar na tela", c.desc).into_boxed_str()) } } a.cmds.extend(cmds()) } let _ = REAIS.set(r); l
}
fn real(c: &Ctx, n: &str) -> Result<Run> { REAIS.get().and_then(|m| m.iter().find(|x| x.0.0 == app(c) && x.0.1 == n)).map(|x| *x.1).ok_or_else(|| anyhow!("comando desconhecido: {n}")) }
fn passa(n: &'static str, c: &Ctx, a: &Value) -> Result<Value> {
    let f = real(c, n)?; if !pelo_mcp(c) || !sai(c, n, a) { return f(c, a) } let _t = VEZ.lock(); let mut l = ler(c); let mut a = a.clone(); if a["senha"].is_string() { bail!("a senha só pode ser digitada na tela do app") } if let Some(o) = a.as_object_mut() { o.remove("senha"); }
    let i = match l.iter().find(|p| p["cmd"] == n && p["args"] == a) { Some(p) => txt(p, "id").to_owned(), None => { if l.len() >= 20 { bail!("já há pedidos demais esperando a pessoa; peça que ela responda na tela") } let i = id(); l.push(json!({"id":i,"cmd":n,"args":a,"quando":agora()})); gravar(c, &l)?; i } };
    Ok(json!({"pendente":true,"pedido":i,"aviso":format!("{} Nada foi feito ainda: a pessoa precisa confirmar na tela do app {}.", if n == "suplemento_gravar" { "Isto guarda código que mexe nas mensagens." } else { "Isto manda algo para fora do computador." }, app(c))}))
}
fn arq(c: &Ctx) -> std::path::PathBuf { c.dir.join("pedidos.json") }
fn ler(c: &Ctx) -> Vec<Value> { let l: Vec<Value> = std::fs::read(arq(c)).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default(); let v = (chrono::Local::now() - chrono::Duration::days(1)).format("%Y-%m-%dT%H:%M:%S").to_string(); l.into_iter().filter(|p| txt(p, "quando") > v.as_str()).collect() }
fn gravar(c: &Ctx, l: &[Value]) -> Result<()> { save(&arq(c), json!(l).to_string().as_bytes()) }
/// O pedido manda mesmo algo para fora? O que só mexe aqui passa direto.
fn sai(c: &Ctx, n: &str, a: &Value) -> bool {
    let vivo = |l: &Value| linhas(l, "acoes").iter().any(|x| ["encaminhar_ja", "redirecionar", "responder_ja"].contains(&txt(x, "tipo"))); match n {
        "equipe_pasta" => !sim(a, "sair") && a["pasta"].is_string(), "convite_responder" => !sim(a, "sem_avisar"), "email_preparar" => sim(a, "enviar"), "leitura_responder" => sim(a, "mandar"), "projeto_pacote" => a["pasta"].is_string(), "publicar_lugar" => !sim(a, "tirar"), "clima" => a["procurar"].is_string(), "calendario_publicar" => !sim(a, "parar"),
        "regra_gravar" | "etapa_gravar" => { let v = agenda::le(c).unwrap_or(Value::Null); vivo(a) || a["id"].as_str().is_some_and(|i| linhas(&v, if n == "regra_gravar" { "regras" } else { "etapas" }).iter().any(|r| r["id"] == i && vivo(r))) }
        "modelo_gravar" => a["id"].as_str().is_some_and(|i| agenda::le(c).is_ok_and(|v| ["regras", "etapas"].iter().any(|t| linhas(&v, t).iter().any(|r| linhas(r, "acoes").iter().any(|x| x["tipo"] == "responder_ja" && x["valor"] == i))))),
        // Regra ou etapa que já existe: ligar, rodar nas mensagens antigas. O que muda depois do sim (mensagem na Caixa de Saída) pede outro sim.
        "regras_ligar" => sim(a, "ativa") && linhas(&agenda::le(c).unwrap_or(Value::Null), "regras").iter().any(vivo), "regras_aplicar" | "regra_em_uma" => linhas(&agenda::le(c).unwrap_or(Value::Null), "regras").iter().any(|r| sim(r, "ativa") && vivo(r)),
        "etapa_rodar" => linhas(&agenda::le(c).unwrap_or(Value::Null), "etapas").iter().any(|r| r["id"] == a["etapa"] && vivo(r)),
        "config" => ["leitura", "convite_auto", "clima", "dlp", "dlp_bloqueia", "exigir_rotulo"].iter().any(|k| a.get(*k).is_some()),
        "rascunho_gravar" => a["id"].as_str().is_some_and(|i| agenda::le(c).is_ok_and(|v| ver(&v, "emails", i).is_ok_and(|e| e["pasta"] == "saida"))),
        _ => true }
}
const NOMES: &[(&str, &str)] = &[("equipe_pasta", "Ligar uma pasta da equipe"), ("equipe_compartilhar", "Compartilhar com a equipe"), ("equipe_entrar", "Entrar num item da equipe"), ("equipe_entregar", "Entregar um arquivo a outra pessoa"), ("email_preparar", "Mandar um e-mail"), ("pasta_guardar", "Salvar um arquivo numa pasta da nuvem ou da rede"), ("planilha_ligar", "Manter uma planilha com os dados da lista numa pasta"), ("lugar_procurar", "Procurar um endereço na internet"), ("publicar_lugar", "Mudar onde este computador publica"), ("publicar_enviar", "Publicar um arquivo na internet"), ("youtube_ligar", "Ligar uma conta do YouTube"), ("youtube_enviar", "Mandar um vídeo para o YouTube"), ("tabela_ligar", "Buscar os itens de um projeto na internet"), ("tabela_atualizar", "Buscar de novo os itens de um projeto na internet"), ("projeto_pacote", "Guardar a cópia de um projeto numa pasta da nuvem"), ("pasta_minha", "Pôr uma pasta na lista de pastas da nuvem"), ("suplemento_gravar", "Guardar um suplemento ou uma macro"), ("web_imagem", "Baixar uma imagem da internet"), ("acervo", "Procurar num acervo da internet"), ("acervo_minis", "Baixar miniaturas da internet"), ("acervo_baixar", "Baixar um arquivo da internet"), ("web_ficha", "Abrir um endereço da internet"), ("web_pagina", "Abrir um endereço da internet"),
    ("conta_gravar", "Mudar uma conta de e-mail"), ("enviar", "Enviar uma mensagem"), ("convite_enviar", "Enviar um convite ou cancelamento"), ("convite_responder", "Responder a um convite"), ("votar", "Enviar um voto"), ("reagir", "Enviar uma reação"), ("leitura_responder", "Avisar que a mensagem foi lida"), ("cancelar_envio", "Pedir o cancelamento de uma mensagem"), ("tarefa_atribuir", "Pedir uma tarefa a outra pessoa"), ("tarefa_responder", "Responder a um pedido de tarefa"), ("boletim_enviar", "Enviar um boletim"), ("lista_sair", "Sair de uma lista de e-mail"),
    ("imagens_baixar", "Baixar as imagens de uma mensagem"), ("feed_gravar", "Assinar notícias"), ("calendario_assinar", "Assinar um calendário da internet"), ("calendario_publicar", "Publicar um calendário"), ("clima", "Procurar a previsão do tempo"), ("catalogo_gravar", "Mudar o servidor do catálogo"), ("regra_gravar", "Criar uma regra que envia mensagens"), ("etapa_gravar", "Criar uma etapa que envia mensagens"), ("modelo_gravar", "Mudar um texto que sai sozinho"),
    ("regras_importar", "Importar regras, que podem enviar mensagens"), ("regras_ligar", "Ligar uma regra que envia mensagens"), ("regras_aplicar", "Rodar regras que enviam mensagens"), ("regra_em_uma", "Rodar regras que enviam mensagens"), ("etapa_rodar", "Rodar uma etapa que envia mensagens"), ("restaurar", "Voltar uma cópia de segurança, com contas e regras"), ("config", "Mudar opções que enviam ou protegem dados"), ("certificado_confiar", "Confiar no certificado de uma pessoa"), ("rascunho_gravar", "Mudar uma mensagem que está para sair")];
fn corta(t: &str, n: usize) -> String { let mut o: String = t.chars().take(n).collect(); if t.chars().count() > n { o.push('…') } o }
/// O que o pedido mexe, com o conteúdo de agora: título, destinatários e texto, não só os códigos.
fn alvo(c: &Ctx, n: &str, a: &Value) -> Vec<Value> {
    let bruto = || std::fs::read(c.dir.join("dados.json")).ok().and_then(|b| serde_json::from_slice::<Value>(&b).ok()).unwrap_or(Value::Null); let mut o = vec![]; let mut poe = |v: &Value, t: &str, k: &str| if let Some(x) = a[k].as_str().and_then(|i| ver(v, t, i).ok()) { o.push(x.clone()) };
    if n == "equipe_compartilhar" { let v = bruto(); poe(&v, txt(a, "tab"), "id") } else if app(c) == "agenda" { let v = bruto(); match n { "convite_enviar" => poe(&v, "eventos", "id"), "boletim_enviar" => { poe(&v, "boletins", "id"); poe(&v, "emails", "rascunho") } "conta_gravar" => poe(&v, "contas", "id"), "calendario_publicar" => poe(&v, "calendarios", "cal"), "modelo_gravar" => poe(&v, "modelos", "id"), _ => poe(&v, "emails", "id") } } o
}
fn mostra(c: &Ctx, p: &Value) -> Value {
    let (n, a) = (txt(p, "cmd"), &p["args"]); let mut l: Vec<(String, String)> = vec![]; let al = alvo(c, n, a); let lista = |v: &Value| v.as_array().map(|l| l.iter().filter_map(Value::as_str).collect::<Vec<_>>().join("; ")).unwrap_or_default();
    for x in &al { for (k, r) in [("titulo", "Título"), ("nome", "Nome"), ("assunto", "Assunto"), ("email", "Conta"), ("de", "De")] { if !txt(x, k).is_empty() { l.push((r.into(), corta(txt(x, k), 200))) } } for (k, r) in [("para", "Para"), ("cc", "Cc"), ("cco", "Cco"), ("convidados", "Convidados"), ("assinantes", "Assinantes")] { let t = lista(&x[k]); if !t.is_empty() { l.push((r.into(), corta(&t, 1000))) } } let an = linhas(x, "anexos").iter().map(|x| txt(x, "nome")).collect::<Vec<_>>().join("; "); if !an.is_empty() { l.push(("Anexos".into(), corta(&an, 400))) } let t = texto(txt(x, "html")); if !t.trim().is_empty() { l.push(("Texto".into(), corta(t.trim(), 600))) } }
    for (k, v) in a.as_object().into_iter().flatten() { if v.is_null() || k == "id" && !al.is_empty() || k == "rascunho" { continue } l.push((k.clone(), corta(&v.as_str().map(str::to_owned).unwrap_or_else(|| v.to_string()), 600))) }
    let mut h = std::collections::hash_map::DefaultHasher::new(); (json!(al).to_string(), a.to_string()).hash(&mut h); json!({"id":p["id"],"quando":p["quando"],"titulo":NOMES.iter().find(|x| x.0 == n).map_or(n, |x| x.1),"linhas":l,"marca":format!("{:016x}", h.finish())})
}
fn cmds() -> Vec<Cmd> { vec![
    cmd("pedidos", "Pedidos feitos pelo MCP que esperam a pessoa confirmar na tela", json!({}), &[], false, |c, _| Ok(json!(ler(c).iter().map(|p| mostra(c, p)).collect::<Vec<_>>()))),
    cmd("pedido_decidir", "Permite ou recusa um pedido do MCP. Só funciona na tela", json!({"id":t(),"permitir":{"type":"boolean"},"marca":t()}), &["id", "permitir"], true, |c, a| {
        if pelo_mcp(c) { bail!("só a pessoa, na tela do app, pode responder a um pedido") } let _t = VEZ.lock(); let mut l = ler(c); let i = l.iter().position(|p| p["id"] == a["id"]).ok_or_else(|| anyhow!("esse pedido já foi respondido"))?;
        if !sim(a, "permitir") { l.remove(i); gravar(c, &l)?; return Ok(json!({"ok":true})) } if mostra(c, &l[i])["marca"] != s(a, "marca")? { bail!("o conteúdo mudou depois que o pedido apareceu; confira de novo") }
        let p = l.remove(i); gravar(c, &l)?; real(c, txt(&p, "cmd"))?(c, &p["args"]) }),
] }

#[cfg(test)] mod testes { use super::*;
    #[test] fn toda_guarda_existe_e_tem_nome() { let l = crate::apps(); for (a, n, _) in GUARDA { assert!(l.iter().any(|x| (*a == "*" || x.id == *a) && x.cmds.iter().any(|c| c.name == *n)), "{a}/{n} não existe"); assert!(NOMES.iter().any(|x| x.0 == *n), "{n} sem nome") } }
}
