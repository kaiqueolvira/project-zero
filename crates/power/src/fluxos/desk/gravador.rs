//! Gravador do navegador: a pessoa usa a página e cada passo vira uma ação do fluxo, com os elementos guardados.
use super::{alvos, edita, nav::{self, Nav}, valor::Falha};
use crate::{dados::banco::lista, loja::Loja, txt};
use anyhow::{anyhow, bail, Result};
use serde_json::{json, Value};
use so_core::{s, Ctx};
use std::sync::{Mutex, MutexGuard};
pub struct Sessao { id: String, fluxo: String, tarefa: String, t0: f64, q: &'static str, pub n: Nav, ev: Vec<Value>, pausa: bool, fim: bool }
static UMA: Mutex<Option<Sessao>> = Mutex::new(None);
pub fn sessao() -> MutexGuard<'static, Option<Sessao>> { UMA.lock().unwrap_or_else(|e| e.into_inner()) }
fn er(e: Falha) -> anyhow::Error { anyhow!("{}", e.msg) }
impl Sessao {
    /// Recolhe o que a página contou desde a última vez.
    fn ouve(&mut self) { if self.fim { return } match self.n.ouve() { Ok(l) => if !self.pausa { for v in l { self.junta(v) } }, Err(_) => self.fim = true } }
    fn junta(&mut self, mut v: Value) {
        let t = txt(&v, "t").to_owned(); v["i"] = json!(crate::novo_id("g")); let q = v["quando"].as_f64().unwrap_or(0.0); let u = self.ev.last_mut();
        match (t.as_str(), u) {
            // o segundo clique de um duplo chega como dois cliques e um duplo
            ("duplo", _) => { let k = v["seletor"].clone(); let mut n = 0; while n < 2 && self.ev.last().is_some_and(|x| x["t"] == "clica" && x["seletor"] == k) { self.ev.pop(); n += 1 } self.ev.push(v) }
            ("preenche" | "senha" | "lista" | "marca", Some(x)) if x["t"] == v["t"] && x["seletor"] == v["seletor"] => { v["i"] = x["i"].clone(); *x = v }
            // a página mudou por causa do passo anterior: não é um passo novo
            ("vai", Some(x)) if x["t"] != "comentario" && q - x["quando"].as_f64().unwrap_or(0.0) < 4000.0 => { x["leva"] = json!(true) }
            ("vai", Some(x)) if x["t"] == "vai" => { x["url"] = v["url"].clone() }
            _ => self.ev.push(v),
        }
    }
    fn mostra(&self) -> Value { json!({"id": self.id, "fluxo": self.fluxo, "tarefa": self.tarefa, "navegador": self.q, "pausado": self.pausa, "fechado": self.fim, "passos": self.ev.iter().map(|x| json!({"i": x["i"], "t": x["t"], "texto": frase(x)})).collect::<Vec<_>>()}) }
}
fn nome(x: &Value) -> String { let n = txt(x, "nome").trim(); let n: String = if n.is_empty() { txt(x, "tipo").into() } else { n.chars().filter(|c| !matches!(c, '>' | '[' | ']' | '%')).take(60).collect() }; if n.trim().is_empty() { "Elemento".into() } else { n.trim().into() } }
fn frase(x: &Value) -> String { let n = nome(x); match txt(x, "t") { "vai" => format!("Ir para {}", txt(x, "url")), "clica" => format!("Clicar em {n}"), "duplo" => format!("Clicar duas vezes em {n}"), "direito" => format!("Clicar com o botão direito em {n}"), "preenche" => format!("Preencher {n} com “{}”", txt(x, "valor").chars().take(60).collect::<String>()), "senha" => format!("Preencher {n} com uma senha (o valor não foi gravado)"), "marca" => format!("{} {n}", if x["valor"] == true { "Marcar" } else { "Desmarcar" }), "opcao" => format!("Escolher {n}"), "lista" => format!("Escolher em {n}: {}", lista(x, "valor").iter().map(super::valor::texto).collect::<Vec<_>>().join(", ")), "extrai" => format!("Ler o texto de {n}"), "comentario" => format!("Comentário: {}", txt(x, "texto")), t => t.into() } }

/// Para a mineração de tarefas: o passo sem o que foi digitado e sem o resto do endereço.
pub fn frase_curta(x: &Value) -> String { match txt(x, "t") { "vai" => { let u = txt(x, "url"); let u = u.split_once("://").map_or(u, |y| y.1); let u = u.split(['?', '#']).next().unwrap_or(u); format!("Abrir {}", u.trim_end_matches('/')) } "preenche" | "senha" => format!("Preencher {}", nome(x)), "lista" => format!("Escolher em {}", nome(x)), _ => frase(x) } }
/// Elementos, variáveis e ações para o que foi gravado.
fn converte(ev: &[Value], q: &str, d: &Value) -> (Vec<Value>, Vec<Value>, Vec<Value>) {
    let mut els: Vec<Value> = lista(&d["desk"], "elementos").to_vec(); let ja = els.len(); let (mut ac, mut vars) = (vec![], vec![]); let mut aberto = false; let nav = json!("%Navegador%");
    let mut el = |x: &Value| -> String { let k = txt(x, "seletor"); if let Some(e) = els.iter().find(|e| alvos::seletores(e).iter().any(|y| y == k)) { return txt(e, "nome").into() } let b = nome(x); let mut n = b.clone(); let mut i = 2; while els.iter().any(|e| crate::fx::igual(txt(e, "nome"), &n)) { n = format!("{b} {i}"); i += 1 } let mut l = vec![json!({"nome": "Seletor 1", "valor": k})]; for (j, o) in lista(x, "outros").iter().enumerate() { l.push(json!({"nome": format!("Seletor {}", j + 2), "valor": o})) } els.push(json!({"nome": n, "tipo": "web", "seletores": l, "foto": x["foto"]})); n };
    for x in ev { let p = |t: &str, mut v: Value| { v["navegador"] = nav.clone(); json!({"tipo": t, "params": v, "saidas": {}}) }; let a = match txt(x, "t") {
            "comentario" => json!({"tipo": "comentario", "params": {"texto": x["texto"]}, "saidas": {}}), "vai" if !aberto => { aberto = true; json!({"tipo": format!("nav_{q}"), "params": {"modo": "nova", "url": x["url"]}, "saidas": {"Navegador": "Navegador"}}) } "vai" => p("nav_vai", json!({"modo": "url", "url": x["url"]})),
            t => { let e = el(x); match t { "clica" if matches!(txt(x, "tipo"), "button" | "input submit" | "input button") => p("nav_botao", json!({"elemento": e})), "clica" => p("nav_clica", json!({"elemento": e, "clique": "esquerdo"})), "duplo" => p("nav_clica", json!({"elemento": e, "clique": "duplo"})), "direito" => p("nav_clica", json!({"elemento": e, "clique": "direito"})), "preenche" => { let mut q = json!({"elemento": e, "texto": txt(x, "valor").replace('%', "%%")}); if x["ime"] == true { q["ime"] = json!(true) } p("nav_preenche", q) }, "marca" => p("nav_caixa", json!({"elemento": e, "marcado": if x["valor"] == true { "sim" } else { "nao" }})), "opcao" => p("nav_opcao", json!({"elemento": e})), "lista" => p("nav_lista", json!({"elemento": e, "modo": "nomes", "nomes": lista(x, "valor").iter().map(super::valor::texto).collect::<Vec<_>>().join("\n").replace('%', "%%")})),
                    "senha" => { let ns: Vec<String> = lista(&d["desk"], "vars").iter().chain(&vars).map(|v| txt(v, "nome").to_lowercase()).collect(); let mut n = "Senha".to_owned(); let mut i = 2; while ns.contains(&n.to_lowercase()) { n = format!("Senha{i}"); i += 1 } vars.push(json!({"nome": n, "uso": "entrada", "tipo": "texto", "conf": true})); p("nav_preenche", json!({"elemento": e, "texto": format!("%{n}%")})) }
                    _ => { let mut v = p("nav_el_detalhe", json!({"elemento": e, "atributo": "texto"})); v["saidas"] = json!({"ValorAtributo": "ValorAtributo"}); v } } } }; ac.push(a) }
    (ac, els.split_off(ja), vars)
}
pub fn gravar(c: &Ctx, a: &Value) -> Result<Value> {
    let faz = txt(a, "faz"); let mut g = sessao(); if faz == "iniciar" {
        if g.as_mut().is_some_and(|x| { x.ouve(); !x.fim }) { bail!("já há uma gravação em andamento. Conclua ou cancele a outra primeiro") } let tarefa = txt(a, "tarefa").trim().to_owned(); let n = if tarefa.is_empty() { s(a, "fluxo")? } else { "" }; let d = if tarefa.is_empty() { Loja::new(c).ler(n)? } else { json!({"desk": {}}) }; if !d["desk"].is_object() { bail!("'{n}' não é um fluxo de desktop") } if d["desk"]["powerfx"] == true { bail!("o gravador escreve ações com %variáveis%, e este fluxo usa Power Fx") }
        let q = match txt(a, "navegador") { "chrome" => "chrome", "firefox" => "firefox", _ => "edge" }; let u = s(a, "url")?.trim(); if u.is_empty() { bail!("informe o endereço da página") } let n_ = nav::grava_abre(c, q, u).map_err(er)?; *g = Some(Sessao { id: crate::novo_id("g"), fluxo: n.into(), tarefa, t0: chrono::Utc::now().timestamp_millis() as f64, q, n: n_, ev: vec![json!({"t": "vai", "url": u, "i": "g0", "quando": 0})], pausa: false, fim: false }); return Ok(g.as_ref().unwrap().mostra()) }
    let Some(x) = g.as_mut() else { if faz == "estado" { return Ok(Value::Null) } bail!("nenhuma gravação em andamento") }; x.ouve();
    match faz {
        "estado" => Ok(x.mostra()), "pausar" | "retomar" => { x.pausa = faz == "pausar"; let _ = x.n.marca_gravando(!x.pausa); Ok(x.mostra()) } "comentar" => { let t = s(a, "texto")?.trim(); if t.is_empty() { bail!("escreva o comentário") } x.ev.push(json!({"t": "comentario", "texto": t, "i": crate::novo_id("g"), "quando": 0})); Ok(x.mostra()) }
        "tirar" => { let i = s(a, "i")?; let k = x.ev.len(); x.ev.retain(|y| y["i"] != i || i == "g0"); if x.ev.len() == k { bail!("passo não encontrado") } Ok(x.mostra()) } "limpar" => { x.ev.truncate(1); Ok(x.mostra()) } "cancelar" => { let _ = x.n.marca_gravando(false); *g = None; Ok(json!({"ok": true})) }
        "concluir" if !x.tarefa.is_empty() => { let r = crate::fluxos::lacunas::do_gravador(c, &x.tarefa, x.q, &x.ev, x.t0)?; let _ = x.n.marca_gravando(false); *g = None; Ok(r) }
        "concluir" => { let n = x.fluxo.clone(); let d = Loja::new(c).ler(&n)?; let (ac, els, vars) = converte(&x.ev, x.q, &d); for mut e in els { e["fluxo"] = json!(n); edita::elemento(c, &e)?; } for mut v in vars { v["fluxo"] = json!(n); edita::variavel(c, &v)?; } let mut o = json!({"fluxo": n, "sub": if txt(a, "sub").is_empty() { "Main" } else { txt(a, "sub") }, "acoes": ac}); if a["em"].is_u64() { o["em"] = a["em"].clone() } let r = edita::adicionar(c, &o)?; let _ = x.n.marca_gravando(false); *g = None; Ok(json!({"fluxo": n, "ids": r["ids"], "acoes": lista(&r, "ids").len()})) }
        _ => bail!("faz é iniciar, estado, pausar, retomar, comentar, tirar, limpar, concluir ou cancelar"),
    }
}
