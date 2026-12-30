//! Tarefas: listas, Meu Dia, etapas, lembretes, repetição, etiquetas e busca.
use crate::base::*;
use anyhow::{bail, Result};
use chrono::{Datelike, Days, NaiveDate};
use serde_json::{json, Value};
use so_core::{cmd, s, App, Ctx};

const LISTA: &[Campo] = &[("nome", T::Txt, "nome da lista"), ("cor", T::Cor, "cor"), ("simbolo", T::Txt, "emoji opcional"), ("grupo", T::Txt, "grupo de listas (vazio = nenhum)"), ("ordem", T::Op(&["manual", "importancia", "vencimento", "meudia", "alfabetica", "criacao"]), "ordenação"), ("inverso", T::Bool, "ordena ao contrário"), ("fundo", T::Txt, "imagem de fundo: cena1 a cena8, ou o id de um anexo"), ("vista", T::Op(&["lista", "grade"]), "como mostrar")];
const TAREFA: &[Campo] = &[("titulo", T::Txt, "título"), ("lista", T::Txt, "id da lista"), ("nota", T::Txt, "anotação em texto puro"), ("nota_html", T::Html, "anotação formatada"), ("quem", T::Txt, "a quem está atribuída: o nome da pessoa na equipe, ou vazio"), ("importante", T::Bool, "com estrela"), ("vence", T::Data, "vencimento"), ("lembrete", T::DataHora, "lembrete mostrado dentro do app"), ("etiquetas", T::Textos, "etiquetas"), ("inicio", T::Data, "começo"), ("prioridade", T::Op(&["urgente", "importante", "media", "baixa"]), "prioridade"), ("estado", T::Op(&["nao_iniciada", "em_andamento", "aguardando", "adiada"]), "andamento de tarefa aberta"), ("pct", T::Num, "porcentagem feita, 0 a 100"), ("repete", T::Json, "")];
const VISOES: &[&str] = &["meudia", "importante", "planejado", "todas", "concluidas"];

pub fn semente() -> Value { json!({"listas":[{"id":"tarefas","nome":"Tarefas","cor":"#2f6fd0","simbolo":"","grupo":"","ordem":"manual"}],"tarefas":[]}) }
fn p_tarefa(extra: Value) -> Value { let mut p = mais(TAREFA, extra); p["repete"] = p_repete(); p["meu_dia"] = json!({"type":"boolean","description":"põe ou tira do Meu Dia de hoje"}); p }
fn p_ids() -> Value { json!({"id":t(),"ids":{"type":"array","items":{"type":"string"}}}) }
pub fn hj() -> String { hoje().to_string() }

pub fn app() -> App {
    let mut cmds = vec![
        cmd("listas", "Listas com contagem de abertas, e contagem das visões prontas", json!({}), &[], false, |c, _| {
            let mut v = ler(c, semente)?; let ts = linhas(&v, "tarefas").to_vec();
            for l in tab(&mut v, "listas") { l["abertas"] = json!(ts.iter().filter(|t| t["lista"] == l["id"] && !sim(t, "feita")).count()); }
            let vis: serde_json::Map<_, _> = VISOES.iter().map(|x| (x.to_string(), json!(ts.iter().filter(|t| na_visao(t, x) && (*x == "concluidas" || !sim(t, "feita"))).count()))).collect();
            let mut e: Vec<&str> = ts.iter().flat_map(|t| linhas(t, "etiquetas")).filter_map(Value::as_str).collect(); e.sort(); e.dedup();
            let g = crate::tarefas_mais::grupos(&v); let lx = linhas(&v, "lixeira").len(); Ok(json!({"listas":v["listas"],"visoes":vis,"etiquetas":e,"grupos":g,"lixeira":lx}))
        }),
        cmd("listar", "Tarefas de uma lista, de uma visão ou de uma busca, com etapas", json!({"lista":t(),"visao":{"type":"string","enum":VISOES},"q":{"type":"string","description":"busca em título, nota, etapas e etiquetas"},"etiqueta":t(),"quem":{"type":"string","description":"só as atribuídas a esta pessoa"},"feitas":{"type":"boolean","description":"inclui concluídas (padrão sim)"},"ordem":{"type":"string","description":"importancia, vencimento, meudia, alfabetica ou criacao; padrão, a da lista"},"inverso":{"type":"boolean"}}), &[], false, |c, a| {
            let v = ler(c, semente)?; if let Some(l) = a["lista"].as_str() { ver(&v, "listas", l)?; } if a["visao"].as_str().is_some_and(|x| !VISOES.contains(&x)) { bail!("visão inválida. Use {}", VISOES.join(", ")) }
            let mut o: Vec<Value> = linhas(&v, "tarefas").iter().filter(|t| a["lista"].as_str().is_none_or(|l| t["lista"] == l) && a["visao"].as_str().is_none_or(|x| na_visao(t, x)) && (a["feitas"] != false || !sim(t, "feita"))
                && a["etiqueta"].as_str().is_none_or(|e| linhas(t, "etiquetas").iter().any(|x| x == e)) && a["quem"].as_str().is_none_or(|q| !q.is_empty() && plano(txt(t, "quem")) == plano(q)) && a["q"].as_str().is_none_or(|q| casa(&tudo(t), q))).cloned().collect();
            let ordem = a["ordem"].as_str().map(str::to_owned).or(a["lista"].as_str().map(|l| txt(ver(&v, "listas", l).unwrap(), "ordem").to_owned())).unwrap_or_default(); ordenar(&mut o, if a["visao"] == "planejado" { "vencimento" } else { &ordem }); if ordem != "manual" && (sim(a, "inverso") || a["lista"].as_str().is_some_and(|l| sim(ver(&v, "listas", l).unwrap(), "inverso"))) { o.reverse() } Ok(json!(o))
        }),
        cmd("lista_gravar", "Cria (sem id) ou edita (com id) uma lista", com_id(LISTA), &[], true, |c, a| gravar_em(c, semente, "listas", LISTA, a, json!({"nome":"","cor":"#2f6fd0","simbolo":"","grupo":"","ordem":"manual"}), |v, x| { exige(x, "nome")?; let f = txt(x, "fundo"); if !f.is_empty() && !f.starts_with("cena") { so_core::safe_name(f)?; } let _ = v; Ok(()) })),
        cmd("lista_excluir", "Manda para a lixeira a lista e as tarefas dela", json!({"id":t()}), &["id"], true, |c, a| tx(c, semente, "", |v| { let i = s(a, "id")?; if i == "tarefas" { bail!("a lista padrão não pode ser excluída") } let l = tirar(v, "listas", i)?; let (vao, ficam): (Vec<Value>, Vec<Value>) = std::mem::take(tab(v, "tarefas")).into_iter().partition(|t| t["lista"] == i); v["tarefas"] = json!(ficam); crate::tarefas_mais::jogar(v, "lista", l, vao); Ok(json!({"ok":true})) })),
        cmd("lista_duplicar", "Duplica a lista com as tarefas em aberto", json!({"id":t()}), &["id"], true, |c, a| tx(c, semente, "", |v| {
            let i = s(a, "id")?; let mut l = ver(v, "listas", i)?.clone(); let n = id(); l["id"] = json!(n); l["nome"] = json!(format!("{} (cópia)", txt(&l, "nome"))); tab(v, "listas").push(l.clone());
            let ts: Vec<Value> = linhas(v, "tarefas").iter().filter(|t| t["lista"] == i && !sim(t, "feita")).cloned().map(|mut t| { t["id"] = json!(id()); t["lista"] = json!(n); t }).collect(); tab(v, "tarefas").extend(ts); Ok(l)
        })),
        cmd("mover", "Reordena lista ou tarefa, pondo antes de outra (sem 'antes' = no fim)", json!({"tipo":{"type":"string","enum":["listas","tarefas"]},"id":t(),"antes":t()}), &["tipo", "id"], true, |c, a| tx(c, semente, "", |v| { let q = s(a, "tipo")?; if !["listas", "tarefas"].contains(&q) { bail!("tipo inválido") } mover(v, q, s(a, "id")?, a["antes"].as_str())?; Ok(json!({"ok":true})) })),
        cmd("criar", "Cria uma tarefa. Com 'rapida', entende no título: hoje, amanhã, segunda, 25/12, 15h30, todo dia, toda semana, #etiqueta e ! (importante)", p_tarefa(json!({"rapida":{"type":"boolean"},"ignorar":{"type":"array","items":{"type":"string"},"description":"na entrada rápida, trechos que ficam como texto"},"etapas":{"type":"array","items":{"type":"string"}}})), &["titulo"], true, |c, a| tx(c, semente, "", |v| {
            let mut x = json!({"id":id(),"titulo":"","lista":"tarefas","nota":"","importante":false,"feita":false,"meu_dia":null,"vence":null,"lembrete":null,"repete":null,"etiquetas":[],"etapas":[],"anexos":[],"criada":agora(),"feita_em":null});
            let g = crate::tarefas_mais::cfg(c); if sim(a, "rapida") && g["entender"] != false { let ig: Vec<String> = linhas(a, "ignorar").iter().filter_map(|x| x.as_str().map(plano)).collect(); entender(s(a, "titulo")?, &mut x, &ig); if sim(&g, "manter_data") { x["titulo"] = json!(s(a, "titulo")?.trim()) } let mut b = a.clone(); b.as_object_mut().unwrap().remove("titulo"); aplicar(&mut x, &b, TAREFA)?; } else { aplicar(&mut x, a, TAREFA)?; }
            for e in linhas(a, "etapas") { if let Some(e) = e.as_str() { tab(&mut x, "etapas").push(json!({"id":id(),"titulo":e,"feita":false})) } }
            confere(v, a, &mut x)?; if sim(&g, "nova_fim") { tab(v, "tarefas").push(x.clone()) } else { tab(v, "tarefas").insert(0, x.clone()) } Ok(x)
        })),
        cmd("editar", "Edita campos de uma ou várias tarefas", p_tarefa(p_ids()), &[], true, |c, a| { let k = a["id"].as_str().map(|i| format!("t{i}")).unwrap_or_default(); tx(c, semente, &k, |v| {
            for i in ids(a)? { let mut x = ver(v, "tarefas", &i)?.clone(); aplicar(&mut x, a, TAREFA)?; confere(v, a, &mut x)?; let sobe = a["importante"] == true && crate::tarefas_mais::cfg(c)["estrela_topo"] == true; if sobe { tirar(v, "tarefas", &i)?; tab(v, "tarefas").insert(0, x) } else { *achar(v, "tarefas", &i)? = x } } Ok(json!({"ok":true}))
        }) }),
        cmd("concluir", "Conclui ou reabre tarefas. Se a tarefa se repete, cria a próxima", { let mut p = p_ids(); p["feita"] = json!({"type":"boolean","description":"padrão true"}); p }, &[], true, |c, a| tx(c, semente, "", |v| {
            let f = a["feita"].as_bool().unwrap_or(true); let mut novas = vec![];
            for i in ids(a)? { let x = achar(v, "tarefas", &i)?; if sim(x, "feita") == f { continue } x["feita"] = json!(f); x["feita_em"] = if f { json!(agora()) } else { Value::Null }; if x["pct"].is_number() { x["pct"] = json!(if f { 100 } else { 0 }) }
                if f && !x["repete"].is_null() { let n = repetir(x)?; x["repete"] = Value::Null; novas.push(n); } }
            let r = json!({"ok":true,"proximas":novas}); for n in novas { tab(v, "tarefas").insert(0, n); } Ok(r)
        })),
        cmd("excluir", "Manda tarefas para a lixeira, onde ficam por 60 dias", p_ids(), &[], true, |c, a| tx(c, semente, "", |v| { for i in ids(a)? { let x = tirar(v, "tarefas", &i)?; crate::tarefas_mais::jogar(v, "tarefa", x, vec![]); } Ok(json!({"ok":true})) })),
        cmd("duplicar", "Copia tarefas, para outra lista se informada", { let mut p = p_ids(); p["lista"] = t(); p }, &[], true, |c, a| tx(c, semente, "", |v| {
            if let Some(l) = a["lista"].as_str() { ver(v, "listas", l)?; } let mut o = vec![];
            for i in ids(a)? { let mut x = ver(v, "tarefas", &i)?.clone(); x["id"] = json!(id()); x["criada"] = json!(agora()); if let Some(l) = a["lista"].as_str() { x["lista"] = json!(l) } o.push(x["id"].clone()); tab(v, "tarefas").insert(0, x); } Ok(json!({"ids":o}))
        })),
        cmd("etapa_gravar", "Cria (sem id) ou edita (com id) uma etapa da tarefa", json!({"tarefa":t(),"id":t(),"titulo":t(),"feita":{"type":"boolean"},"antes":{"type":"string","description":"põe antes desta etapa"}}), &["tarefa"], true, |c, a| tx(c, semente, "", |v| {
            let x = achar(v, "tarefas", s(a, "tarefa")?)?; let i = match a["id"].as_str() { Some(i) => i.to_owned(), None => { let i = id(); tab(x, "etapas").push(json!({"id":i,"titulo":"","feita":false})); i } };
            let e = achar(x, "etapas", &i)?; aplicar(e, a, &[("titulo", T::Txt, ""), ("feita", T::Bool, "")])?; exige(e, "titulo")?; let r = e.clone(); if let Some(b) = a["antes"].as_str() { mover(x, "etapas", &i, Some(b))?; } Ok(r)
        })),
        cmd("etapa_excluir", "Exclui uma etapa", json!({"tarefa":t(),"id":t()}), &["tarefa", "id"], true, |c, a| tx(c, semente, "", |v| { tirar(achar(v, "tarefas", s(a, "tarefa")?)?, "etapas", s(a, "id")?)?; Ok(json!({"ok":true})) })),
        cmd("etapa_promover", "Transforma a etapa em tarefa da mesma lista", json!({"tarefa":t(),"id":t()}), &["tarefa", "id"], true, |c, a| tx(c, semente, "", |v| {
            let x = achar(v, "tarefas", s(a, "tarefa")?)?; let e = tirar(x, "etapas", s(a, "id")?)?; let mut n = x.clone(); for (k, z) in [("id", json!(id())), ("titulo", e["titulo"].clone()), ("feita", e["feita"].clone()), ("etapas", json!([])), ("nota", json!("")), ("anexos", json!([])), ("repete", Value::Null), ("criada", json!(agora()))] { n[k] = z; } tab(v, "tarefas").insert(0, n.clone()); Ok(n)
        })),
        cmd("anexar", "Anexa um arquivo já enviado (anexo_enviar) à tarefa, ou tira com remover=true", json!({"id":t(),"anexo":t(),"nome":t(),"remover":{"type":"boolean"}}), &["id", "anexo"], true, |c, a| { let i = s(a, "anexo")?; anexo(c, i)?; tx(c, semente, "", |v| { let x = achar(v, "tarefas", s(a, "id")?)?; if sim(a, "remover") { tirar(x, "anexos", i)?; } else { tab(x, "anexos").push(json!({"id":i,"nome":a["nome"].as_str().unwrap_or(i)})); } Ok(json!({"ok":true})) }) }),
        cmd("lembretes", "Lembretes já vencidos de tarefas abertas", json!({}), &[], false, |c, _| { let v = ler(c, semente)?; let a = agora(); Ok(json!(linhas(&v, "tarefas").iter().filter(|t| !sim(t, "feita") && t["lembrete"].as_str().is_some_and(|l| l <= &a[..16]) && t["avisado"] != t["lembrete"]).collect::<Vec<_>>())) }),
        cmd("lembrete_resolver", "Adia o lembrete em minutos, ou dispensa sem 'adiar'", json!({"id":t(),"adiar":{"type":"integer"}}), &["id"], true, |c, a| tx(c, semente, "", |v| {
            let x = achar(v, "tarefas", s(a, "id")?)?; match a["adiar"].as_i64() { Some(m) if (1..=10080).contains(&m) => x["lembrete"] = json!((chrono::Local::now().naive_local() + chrono::Duration::minutes(m)).format("%Y-%m-%dT%H:%M").to_string()), Some(_) => bail!("adie de 1 a 10080 minutos"), None => x["avisado"] = x["lembrete"].clone() } Ok(json!({"ok":true}))
        })),
        cmd("sugestoes", "Sugestões para o Meu Dia: atrasadas, vencem hoje, estavam no Meu Dia de ontem, importantes e recentes", json!({}), &[], false, |c, _| {
            let v = ler(c, semente)?; let h = hj(); let mut o = vec![];
            for t in linhas(&v, "tarefas") { if sim(t, "feita") || t["meu_dia"] == h { continue }
                let m = match t["vence"].as_str() { Some(d) if d < h.as_str() => "Atrasada", Some(d) if d == h => "Vence hoje", _ if t["meu_dia"].as_str().is_some() => "Do dia anterior", _ if sim(t, "importante") => "Importante", _ => "Recente" };
                o.push((["Atrasada", "Vence hoje", "Do dia anterior", "Importante", "Recente"].iter().position(|x| *x == m), json!({"id":t["id"],"titulo":t["titulo"],"motivo":m,"vence":t["vence"]}))); }
            o.sort_by_key(|x| x.0); Ok(json!(o.into_iter().take(12).map(|x| x.1).collect::<Vec<_>>()))
        }),
        cmd("exportar", "Exporta uma lista (ou tudo, sem lista) em csv, md ou ics", p_saida(json!({"lista":t(),"formato":{"type":"string","enum":["csv","md","ics"]}})), &["formato"], false, exportar),
        cmd("importar", "Importa tarefas de .csv (cabeçalho com Título e, se houver, Vencimento, Importante, Nota, Feita) ou .txt/.md, uma por linha", { let mut p = p_entrada(); p["lista"] = t(); p }, &[], true, importar),
        cmd("ia", "IA local: 'etapas' divide uma tarefa em etapas (e grava); 'dia' sugere a ordem do Meu Dia (só texto)", json!({"acao":{"type":"string","enum":["etapas","dia"]},"id":t()}), &["acao"], true, |c, a| match s(a, "acao")? {
            "etapas" => { let v = ler(c, semente)?; let x = ver(&v, "tarefas", s(a, "id")?)?; let r = c.ai("Divida a tarefa em 3 a 6 etapas curtas e práticas, em português. Uma por linha, sem numeração nem comentários.", &format!("{}\n{}", txt(x, "titulo"), txt(x, "nota")))?;
                let e: Vec<String> = r.lines().map(limpa_linha).filter(|l| !l.is_empty()).take(8).collect(); if e.is_empty() { bail!("a IA local não sugeriu etapas") }
                tx(c, semente, "", |v| { let x = achar(v, "tarefas", s(a, "id")?)?; for t in &e { tab(x, "etapas").push(json!({"id":id(),"titulo":t,"feita":false})) } Ok(json!({"etapas":e})) }) }
            "dia" => { let v = ler(c, semente)?; let l: Vec<String> = linhas(&v, "tarefas").iter().filter(|t| na_visao(t, "meudia") && !sim(t, "feita")).map(|t| format!("- {}{}", txt(t, "titulo"), t["vence"].as_str().map(|d| format!(" (vence {d})")).unwrap_or_default())).collect(); if l.is_empty() { bail!("o Meu Dia está vazio") }
                Ok(json!({"texto":c.ai("Sugira em português uma ordem para fazer estas tarefas hoje, com o motivo em poucas palavras. Use só as tarefas da lista.", &l.join("\n"))?})) }
            _ => bail!("ação inválida") }),
    ];
    cmds.extend(crate::tarefas_mais::comandos()); cmds.extend(comuns());
    App { id: "tarefas", name: "Tarefas", desc: "Listas, Meu Dia e lembretes", color: "#3b5bdb", icon: "task_list_square_ltr", assets: crate::ui, cmds }
}
pub fn limpa_linha(l: &str) -> String { l.trim().trim_start_matches(|c: char| c.is_ascii_digit() || "-*•.)# []".contains(c)).replace("**", "").trim().to_owned() }
fn tudo(t: &Value) -> String { format!("{} {} {} {}", txt(t, "titulo"), txt(t, "nota"), linhas(t, "etapas").iter().map(|e| txt(e, "titulo")).collect::<Vec<_>>().join(" "), linhas(t, "etiquetas").iter().filter_map(Value::as_str).collect::<Vec<_>>().join(" ")) }
fn na_visao(t: &Value, x: &str) -> bool { match x { "meudia" => t["meu_dia"] == hj(), "importante" => sim(t, "importante"), "planejado" => !t["vence"].is_null(), "concluidas" => sim(t, "feita"), _ => true } }
fn confere(v: &Value, a: &Value, x: &mut Value) -> Result<()> { exige(x, "titulo")?; if a["nota_html"].is_string() { x["nota"] = json!(texto(txt(x, "nota_html"))) } else if a["nota"].is_string() { x["nota_html"] = json!("") } ver(v, "listas", txt(x, "lista"))?; if a.get("vence").is_some_and(Value::is_null) && a["repete"].is_null() { x["repete"] = Value::Null } repete_ok(&x["repete"])?; if x["pct"].as_f64().is_some_and(|p| !(0. ..=100.).contains(&p)) { bail!("a porcentagem vai de 0 a 100") } if let (Some(i), Some(f)) = (x["inicio"].as_str(), x["vence"].as_str()) { if i > f { bail!("o início não pode ser depois do vencimento") } } if a["pct"].as_f64() == Some(100.) && !sim(x, "feita") { x["feita"] = json!(true); x["feita_em"] = json!(agora()) } else if a["pct"].is_number() && a["pct"].as_f64() < Some(100.) { x["feita"] = json!(false); x["feita_em"] = Value::Null; if a["estado"].is_null() && a["pct"].as_f64() > Some(0.) { x["estado"] = json!("em_andamento") } } if !x["repete"].is_null() && x["vence"].is_null() { x["vence"] = json!(hj()) } if let Some(m) = a["meu_dia"].as_bool() { x["meu_dia"] = if m { json!(hj()) } else { Value::Null } } Ok(()) }
fn repetir(x: &Value) -> Result<Value> {
    let mut n = x.clone(); let v = data(txt(x, "vence")).unwrap_or_else(|_| hoje()); let dia = x["dia_base"].as_u64().unwrap_or(v.day() as u64) as u32; let mut p = proxima(v, &x["repete"], dia).ok_or_else(|| anyhow::anyhow!("repetição inválida"))?;
    while p < hoje() { p = proxima(p, &x["repete"], dia).ok_or_else(|| anyhow::anyhow!("repetição inválida"))? }
    if let Some(l) = x["lembrete"].as_str().and_then(|l| datahora(l).ok()) { n["lembrete"] = json!((l + (p - v)).format("%Y-%m-%dT%H:%M").to_string()); }
    for (k, z) in [("id", json!(id())), ("feita", json!(false)), ("feita_em", Value::Null), ("vence", json!(p.to_string())), ("dia_base", json!(dia)), ("meu_dia", Value::Null), ("criada", json!(agora()))] { n[k] = z; }
    for e in tab(&mut n, "etapas") { e["feita"] = json!(false) } Ok(n)
}
fn ordenar(o: &mut [Value], por: &str) {
    match por { "importancia" => o.sort_by_key(|t| !sim(t, "importante")), "vencimento" => o.sort_by_key(|t| t["vence"].as_str().unwrap_or("9999").to_owned()), "meudia" => o.sort_by_key(|t| !na_visao(t, "meudia")), "alfabetica" => o.sort_by_key(|t| plano(txt(t, "titulo"))), "criacao" => o.sort_by(|a, b| txt(b, "criada").cmp(txt(a, "criada"))), _ => {} }
}
/// Tira do título as pistas de data, hora, repetição, etiqueta e importância.
/// Devolve onde está cada trecho entendido (posições em UTF-16, como na tela) e o tipo. O que está em `ig` fica como texto.
pub fn entender(tit: &str, x: &mut Value, ig: &[String]) -> Vec<(usize, usize, &'static str)> {
    let mut tr = vec![]; let onde = |p: &str| { let i = p.as_ptr() as usize - tit.as_ptr() as usize; (tit[..i].encode_utf16().count(), tit[..i + p.len()].encode_utf16().count()) };
    let h = hoje(); let mut quando: Option<NaiveDate> = None; let mut hora = None; let mut fica: Vec<&str> = vec![]; let ps: Vec<&str> = tit.split_whitespace().collect(); let mut i = 0;
    const SEM: &[(&str, u64)] = &[("domingo", 0), ("segunda", 1), ("terca", 2), ("quarta", 3), ("quinta", 4), ("sexta", 5), ("sabado", 6)];
    let sem = |p: &str| SEM.iter().find(|s| p == s.0 || p.strip_suffix("-feira") == Some(s.0)).map(|s| s.1);
    let ate = |n: u64| { let a = h.weekday().num_days_from_sunday() as u64; h + Days::new((n + 7 - a - 1) % 7 + 1) };
    while i < ps.len() {
        let p = plano(ps[i].trim_end_matches([',', '.'])); let q = ps.get(i + 1).map(|q| plano(q.trim_end_matches([',', '.']))).unwrap_or_default(); let mut usa = 1; let mut tp = "data"; let mut ini = i;
        if ig.iter().any(|g| *g == p || g.split(' ').next() == Some(&p) && g.contains(' ')) { fica.push(ps[i]); i += 1; continue }
        if p == "hoje" { quando = Some(h) } else if p == "amanha" { quando = Some(h + Days::new(1)) }
        else if p == "depois" && ps.get(i + 2).is_some_and(|z| q == "de" && plano(z) == "amanha") { quando = Some(h + Days::new(2)); usa = 3 }
        else if (p == "todo" || p == "toda") && ["dia", "mes", "ano", "semana"].contains(&q.as_str()) { x["repete"] = json!({"freq":match q.as_str() { "dia" => "diaria", "mes" => "mensal", "ano" => "anual", _ => "semanal" },"cada":1}); usa = 2; tp = "repete" }
        else if let (true, Some(n)) = (p == "todo" || p == "toda", sem(&q)) { x["repete"] = json!({"freq":"semanal","cada":1,"dias":[n]}); quando = Some(ate(n)); usa = 2; tp = "repete" }
        else if let Some(n) = sem(&p) { quando = Some(ate(n)) }
        else if let Some(d) = dma(&p, h) { quando = Some(d) }
        else if let Some(t) = hm(&p) { hora = Some(t); tp = "hora"; if matches!(fica.last().map(|z| plano(z)).as_deref(), Some("as" | "a")) { fica.pop(); ini = i - 1; } }
        else if p == "!" { x["importante"] = json!(true); tp = "importante" } else if p.len() > 1 && ps[i].starts_with('#') { tab(x, "etiquetas").push(json!(ps[i][1..])); tp = "etiqueta" }
        else { fica.push(ps[i]); i += 1; continue }
        tr.push((onde(ps[ini]).0, onde(ps[(i + usa - 1).min(ps.len() - 1)]).1, tp)); i += usa;
    }
    if let Some(t) = hora { let d = quando.unwrap_or(h); quando = Some(d); x["lembrete"] = json!(format!("{d}T{t}")); }
    if let Some(d) = quando { x["vence"] = json!(d.to_string()) }
    let r = fica.join(" "); x["titulo"] = json!(if r.is_empty() { tit.trim().to_owned() } else { r }); tr
}
fn dma(p: &str, h: NaiveDate) -> Option<NaiveDate> { let n: Vec<u32> = p.split('/').map(|x| x.parse().ok()).collect::<Option<_>>()?; match n[..] { [d, m] => { let x = NaiveDate::from_ymd_opt(h.year(), m, d)?; if x < h { NaiveDate::from_ymd_opt(h.year() + 1, m, d) } else { Some(x) } } [d, m, a] => NaiveDate::from_ymd_opt(if a < 100 { 2000 + a as i32 } else { a as i32 }, m, d), _ => None } }
fn hm(p: &str) -> Option<String> { let (a, b) = p.split_once(['h', ':'])?; let h: u32 = a.parse().ok()?; let m: u32 = if b.is_empty() && p.ends_with('h') { 0 } else if b.len() == 2 { b.parse().ok()? } else { return None }; (h < 24 && m < 60).then(|| format!("{h:02}:{m:02}")) }

fn exportar(c: &Ctx, a: &Value) -> Result<Value> {
    let v = ler(c, semente)?; let nome = match a["lista"].as_str() { Some(l) => txt(ver(&v, "listas", l)?, "nome").to_owned(), None => "Todas as tarefas".into() };
    let ts: Vec<&Value> = linhas(&v, "tarefas").iter().filter(|t| a["lista"].as_str().is_none_or(|l| t["lista"] == l)).collect(); let sn = |b| if b { "Sim" } else { "Não" }; let f = s(a, "formato")?;
    let o = match f {
        "csv" => { let mut w = csv::Writer::from_writer(vec![]); w.write_record(["Lista", "Título", "Feita", "Importante", "Vencimento", "Lembrete", "Etiquetas", "Etapas", "Nota"])?;
            for t in ts { w.write_record([txt(ver(&v, "listas", txt(t, "lista"))?, "nome"), txt(t, "titulo"), sn(sim(t, "feita")), sn(sim(t, "importante")), txt(t, "vence"), txt(t, "lembrete"), &linhas(t, "etiquetas").iter().filter_map(Value::as_str).collect::<Vec<_>>().join("; "), &linhas(t, "etapas").iter().map(|e| txt(e, "titulo")).collect::<Vec<_>>().join("; "), txt(t, "nota")])?; } [b"\xef\xbb\xbf".to_vec(), w.into_inner()?].concat() }
        "md" => { let mut o = format!("# {nome}\n\n"); for t in ts { o += &format!("- [{}] {}{}\n", if sim(t, "feita") { "x" } else { " " }, txt(t, "titulo"), t["vence"].as_str().map(|d| format!(" ({d})")).unwrap_or_default()); for e in linhas(t, "etapas") { o += &format!("  - [{}] {}\n", if sim(e, "feita") { "x" } else { " " }, txt(e, "titulo")) } } o.into_bytes() }
        "ics" => { let e = |t: &str| t.replace('\\', "\\\\").replace(';', "\\;").replace(',', "\\,").replace('\n', "\\n"); let mut o = String::from("BEGIN:VCALENDAR\r\nVERSION:2.0\r\nPRODID:-//SuperOffice//Tarefas//PT\r\n");
            for t in ts { o += &format!("BEGIN:VTODO\r\nUID:{}@superoffice\r\nDTSTAMP:{}\r\nSUMMARY:{}\r\n", txt(t, "id"), chrono::Utc::now().format("%Y%m%dT%H%M%SZ"), e(txt(t, "titulo"))); if let Some(d) = t["vence"].as_str() { o += &format!("DUE;VALUE=DATE:{}\r\n", d.replace('-', "")) } if !txt(t, "nota").is_empty() { o += &format!("DESCRIPTION:{}\r\n", e(txt(t, "nota"))) } if sim(t, "importante") { o += "PRIORITY:1\r\n" } o += if sim(t, "feita") { "STATUS:COMPLETED\r\nEND:VTODO\r\n" } else { "STATUS:NEEDS-ACTION\r\nEND:VTODO\r\n" } } (o + "END:VCALENDAR\r\n").into_bytes() }
        _ => bail!("formato inválido"),
    };
    saida(a, &format!("{nome}.{f}"), &o)
}
fn importar(c: &Ctx, a: &Value) -> Result<Value> {
    let (nome, b) = entrada(a)?; let t = para_texto(&b); let mut novas = vec![];
    let base = |tit: &str| json!({"id":id(),"titulo":tit,"lista":a["lista"].as_str().unwrap_or("tarefas"),"nota":"","importante":false,"feita":false,"meu_dia":null,"vence":null,"lembrete":null,"repete":null,"etiquetas":[],"etapas":[],"anexos":[],"criada":agora(),"feita_em":null});
    if nome.to_lowercase().ends_with(".csv") {
        let sep = if t.lines().next().unwrap_or("").matches(';').count() > t.lines().next().unwrap_or("").matches(',').count() { b';' } else { b',' };
        let mut r = csv::ReaderBuilder::new().delimiter(sep).flexible(true).from_reader(t.as_bytes()); let cab: Vec<String> = r.headers()?.iter().map(plano).collect(); let col = |ns: &[&str]| cab.iter().position(|c| ns.contains(&c.trim()));
        let Some(ct) = col(&["titulo", "tarefa", "title", "nome", "assunto"]) else { bail!("o CSV precisa de uma coluna Título") }; let (cv, ci, cn, cf) = (col(&["vencimento", "vence", "prazo", "due date"]), col(&["importante"]), col(&["nota", "notas", "descricao"]), col(&["feita", "concluida"]));
        for l in r.records() { let l = l?; let g = |i: Option<usize>| i.and_then(|i| l.get(i)).unwrap_or("").trim().to_owned(); let tit = g(Some(ct)); if tit.is_empty() { continue } let mut x = base(&tit); let sim = |t: String| ["sim", "x", "1", "true", "yes"].contains(&plano(&t).as_str());
            x["importante"] = json!(sim(g(ci))); x["feita"] = json!(sim(g(cf))); x["nota"] = json!(g(cn)); let d = g(cv); if let Some(d) = data(&d).ok().or_else(|| dma(&d, NaiveDate::MIN)) { x["vence"] = json!(d.to_string()) } novas.push(x); }
    } else { for l in t.lines() { let p = l.trim(); if p.starts_with('#') { continue } let recuo = l.starts_with("  ") || l.starts_with('\t'); let feita = p.to_lowercase().contains("[x]"); let tit = limpa_linha(&p.replacen("[x]", "", 1).replacen("[X]", "", 1)); if tit.is_empty() { continue }
        if let Some(u) = novas.last_mut().filter(|_| recuo) { tab(u, "etapas").push(json!({"id":id(),"titulo":tit,"feita":feita})); continue } let mut x = base(&tit); x["feita"] = json!(feita); novas.push(x); } }
    if novas.is_empty() { bail!("nenhuma tarefa encontrada no arquivo") }
    tx(c, semente, "", |v| { ver(v, "listas", a["lista"].as_str().unwrap_or("tarefas"))?; let n = novas.len(); tab(v, "tarefas").extend(novas); Ok(json!({"importadas":n})) })
}
