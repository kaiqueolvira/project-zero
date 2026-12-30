//! Tarefas, segunda parte: lixeira, grupos, categorias da Agenda, e-mails sinalizados, cartões do Planos, número no ícone e atalho do Windows.
use crate::base::*;
use crate::tarefas::{entender, hj, semente};
use anyhow::{anyhow, bail, Result};
use serde_json::{json, Value};
use so_core::{cmd, s, Cmd, Ctx};

/// Configurações da tela, guardadas nas preferências.
pub fn cfg(c: &Ctx) -> Value { std::fs::read(c.dir.join("prefs.json")).ok().and_then(|b| serde_json::from_slice::<Value>(&b).ok()).map(|v| v["cfg"].clone()).filter(Value::is_object).unwrap_or(json!({})) }
pub(crate) fn tem(c: &Ctx, app: &str) -> bool { c.dir.parent().is_some_and(|d| d.join(app).join("dados.json").is_file()) }

// ---------- lixeira ----------
const DIAS_LIXEIRA: i64 = 60;
pub fn jogar(v: &mut Value, tipo: &str, item: Value, dentro: Vec<Value>) {
    let corte = (chrono::Local::now().naive_local() - chrono::Duration::days(DIAS_LIXEIRA)).format("%Y-%m-%dT%H:%M:%S").to_string();
    let l = tab(v, "lixeira"); l.retain(|x| txt(x, "quando") >= corte.as_str()); l.insert(0, json!({"id":item["id"],"tipo":tipo,"quando":agora(),"item":item,"tarefas":dentro}));
}
fn restaurar(v: &mut Value, i: &str) -> Result<Value> {
    let x = tirar(v, "lixeira", i)?; let mut item = x["item"].clone();
    if x["tipo"] == "lista" { tab(v, "listas").push(item); let l = linhas(&x, "tarefas").to_vec(); tab(v, "tarefas").extend(l); return Ok(json!({"lista":i})) }
    // A lista de origem pode ter ido embora: a tarefa volta na lista padrão.
    if ver(v, "listas", txt(&item, "lista")).is_err() { item["lista"] = json!("tarefas") } let l = item["lista"].clone(); tab(v, "tarefas").insert(0, item); Ok(json!({"lista":l}))
}

// ---------- grupos de listas ----------
/// Nomes dos grupos na ordem da tela: os criados à parte e os que aparecem nas listas.
pub fn grupos(v: &Value) -> Vec<String> {
    let mut o: Vec<String> = linhas(v, "grupos").iter().filter_map(|x| x.as_str().map(str::to_owned)).collect();
    for l in linhas(v, "listas") { let g = txt(l, "grupo"); if !g.is_empty() && !o.iter().any(|x| x == g) { o.push(g.to_owned()) } } o
}

// ---------- ligação com a Agenda e o Planos ----------
fn sinalizados(c: &Ctx) -> Result<Vec<Value>> {
    if !tem(c, "agenda") { return Ok(vec![]) } let r = so_core::outro_app("agenda", "emails", &json!({"filtro":"sinalizados","limite":500,"ordem":"sinal"}))?;
    Ok(linhas(&r, "emails").iter().map(|e| json!({"id":e["id"],"titulo":if txt(e, "assunto").is_empty() { json!("(sem assunto)") } else { e["assunto"].clone() },"de":e["de"],"data":e["data"],"vence":e["sinal"]["vence"],"categorias":e["categorias"]})).collect())
}
fn dos_planos(c: &Ctx) -> Result<Vec<Value>> { if !tem(c, "planos") { return Ok(vec![]) } let r = so_core::outro_app("planos", "atribuidas", &json!({"pessoa":txt(&cfg(c), "eu")}))?; Ok(r.as_array().cloned().unwrap_or_default()) }

// ---------- Windows ----------
/// Número sobre o ícone na barra de tarefas. Zero tira.
fn emblema(c: &Ctx, n: u64) -> Result<()> {
    if c.headless { std::fs::write(c.dir.join(".emblema"), n.to_string())?; return Ok(()) }
    use windows::{core::BOOL, Win32::{Foundation::{HWND, LPARAM}, System::Com::{CoCreateInstance, CoInitializeEx, CLSCTX_ALL, COINIT_MULTITHREADED}, UI::{Shell::{ITaskbarList3, TaskbarList}, WindowsAndMessaging::{CreateIconFromResourceEx, DestroyIcon, EnumWindows, GetWindowThreadProcessId, IsWindowVisible, HICON, LR_DEFAULTCOLOR}}}};
    unsafe extern "system" fn cada(h: HWND, p: LPARAM) -> BOOL { unsafe { let mut pid = 0; GetWindowThreadProcessId(h, Some(&mut pid)); if pid == std::process::id() && IsWindowVisible(h).as_bool() { (*(p.0 as *mut Vec<HWND>)).push(h) } true.into() } }
    unsafe {
        crate::base::com_vivo(); let _ = CoInitializeEx(None, COINIT_MULTITHREADED); let mut l: Vec<HWND> = vec![]; let _ = EnumWindows(Some(cada), LPARAM(&mut l as *mut _ as isize)); if l.is_empty() { return Ok(()) }
        let b: ITaskbarList3 = CoCreateInstance(&TaskbarList, None, CLSCTX_ALL)?; b.HrInit()?;
        let ic = if n == 0 { HICON::default() } else { let p = png_de_svg(&figura(n), 1.)?; CreateIconFromResourceEx(&p, true, 0x30000, 32, 32, LR_DEFAULTCOLOR)? };
        let d = windows::core::HSTRING::from(if n == 0 { String::new() } else { format!("{n} tarefa(s) pendente(s)") }); for h in l { let _ = b.SetOverlayIcon(h, ic, &d); } if n > 0 { let _ = DestroyIcon(ic); }
    } Ok(())
}
fn figura(n: u64) -> String { let t = if n > 99 { "99".into() } else { n.to_string() }; format!("<svg xmlns='http://www.w3.org/2000/svg' width='32' height='32'><circle cx='16' cy='16' r='16' fill='#c4314b'/><text x='16' y='23' text-anchor='middle' font-family='Segoe UI' font-weight='700' font-size='{}' fill='white'>{t}</text></svg>", if t.len() > 1 { 17 } else { 21 }) }
/// Atalho (.lnk) que abre direto neste app, na área de trabalho ou no menu Iniciar. De lá a pessoa fixa na barra de tarefas.
pub fn atalho(c: &Ctx, app: &str, nome: &str, onde: &str) -> Result<Value> {
    use windows::{core::{Interface, HSTRING}, Win32::{System::Com::{CoCreateInstance, CoInitializeEx, CoTaskMemFree, IPersistFile, CLSCTX_ALL, COINIT_MULTITHREADED}, UI::Shell::{FOLDERID_Desktop, FOLDERID_Programs, IShellLinkW, SHGetKnownFolderPath, ShellLink, KF_FLAG_DEFAULT}}};
    let qual = match onde { "area" => &FOLDERID_Desktop, "iniciar" => &FOLDERID_Programs, _ => bail!("onde: area ou iniciar") };
    unsafe {
        crate::base::com_vivo(); let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        let d = if c.headless { let d = c.dir.join("atalhos"); std::fs::create_dir_all(&d)?; d } else { let p = SHGetKnownFolderPath(qual, KF_FLAG_DEFAULT, None)?; let t = p.to_string(); CoTaskMemFree(Some(p.0 as _)); std::path::PathBuf::from(t.map_err(|_| anyhow!("pasta do Windows ilegível"))?) };
        let exe = std::env::current_exe()?; let l: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_ALL)?; l.SetPath(&HSTRING::from(exe.as_os_str()))?; l.SetArguments(&HSTRING::from(app))?; l.SetDescription(&HSTRING::from(nome))?; if let Some(p) = exe.parent() { l.SetWorkingDirectory(&HSTRING::from(p.as_os_str()))?; }
        let f = d.join(format!("{nome}.lnk")); l.cast::<IPersistFile>()?.Save(&HSTRING::from(f.as_os_str()), true)?; Ok(json!({"arquivo":f}))
    }
}

pub fn comandos() -> Vec<Cmd> { vec![
    cmd("reconhecer", "Mostra o que a entrada rápida entende num título: data, hora, repetição, etiquetas e importância, com a posição de cada trecho", json!({"texto":t(),"ignorar":{"type":"array","items":{"type":"string"},"description":"trechos que devem ficar como texto"}}), &["texto"], false, |_, a| { let ig: Vec<String> = linhas(a, "ignorar").iter().filter_map(|x| x.as_str().map(plano)).collect(); let mut x = json!({"etiquetas":[]}); let tr = entender(s(a, "texto")?, &mut x, &ig); x["trechos"] = json!(tr.iter().map(|t| json!({"ini":t.0,"fim":t.1,"tipo":t.2})).collect::<Vec<_>>()); Ok(x) }),
    cmd("lixeira", "Tarefas e listas excluídas nos últimos 60 dias", json!({}), &[], false, |c, _| { let v = ler(c, semente)?; Ok(json!(linhas(&v, "lixeira").iter().map(|x| json!({"id":x["id"],"tipo":x["tipo"],"quando":x["quando"],"nome":if x["tipo"] == "lista" { &x["item"]["nome"] } else { &x["item"]["titulo"] },"tarefas":linhas(x, "tarefas").len()})).collect::<Vec<_>>())) }),
    cmd("lixeira_restaurar", "Traz de volta uma tarefa ou uma lista com as tarefas dela", json!({"id":t()}), &["id"], true, |c, a| tx(c, semente, "", |v| restaurar(v, s(a, "id")?))),
    cmd("lixeira_esvaziar", "Apaga de vez um item da lixeira, ou tudo sem 'id'", json!({"id":t()}), &[], true, |c, a| tx(c, semente, "", |v| { match a["id"].as_str() { Some(i) => { tirar(v, "lixeira", i)?; } None => v["lixeira"] = json!([]) } Ok(json!({"ok":true})) })),
    cmd("grupo_gravar", "Cria um grupo de listas, ou troca o nome com 'novo'", json!({"nome":t(),"novo":t()}), &["nome"], true, |c, a| tx(c, semente, "", |v| {
        let n = s(a, "nome")?.trim().to_owned(); if n.is_empty() { bail!("dê um nome ao grupo") } let mut gs = grupos(v); let ja = gs.iter().position(|g| *g == n);
        match a["novo"].as_str().map(str::trim) { None => { if ja.is_some() { bail!("já existe um grupo com esse nome") } gs.push(n) }
            Some("") => bail!("dê um nome ao grupo"), Some(d) => { let i = ja.ok_or_else(|| anyhow!("esse grupo não existe"))?; if d != n && gs.iter().any(|g| g == d) { bail!("já existe um grupo com esse nome") } gs[i] = d.to_owned(); for l in tab(v, "listas") { if l["grupo"] == n.as_str() { l["grupo"] = json!(d) } } } }
        v["grupos"] = json!(gs); Ok(json!({"grupos":gs})) })),
    cmd("grupo_excluir", "Desfaz o grupo. As listas ficam, fora de grupo", json!({"nome":t()}), &["nome"], true, |c, a| tx(c, semente, "", |v| { let n = s(a, "nome")?; let mut gs = grupos(v); if !gs.iter().any(|g| g == n) { bail!("esse grupo não existe") } gs.retain(|g| g != n); v["grupos"] = json!(gs); for l in tab(v, "listas") { if l["grupo"] == n { l["grupo"] = json!("") } } Ok(json!({"ok":true})) })),
    cmd("categorias", "Categorias coloridas, as mesmas da Agenda. Uma tarefa usa a categoria pelo nome, em 'etiquetas'", json!({}), &[], false, |c, _| { if !tem(c, "agenda") { return Ok(json!([])) } Ok(so_core::outro_app("agenda", "estado", &json!({}))?["categorias"].clone()) }),
    cmd("categoria_criar", "Cria uma categoria colorida, que também aparece na Agenda", json!({"nome":t(),"cor":t()}), &["nome", "cor"], true, |c, a| em_outro(c, "agenda", "categoria_gravar", &json!({"nome":a["nome"],"cor":a["cor"]}))),
    cmd("sinalizados", "Mensagens sinalizadas na Agenda, como tarefas", json!({}), &[], false, |c, _| Ok(json!(sinalizados(c)?))),
    cmd("sinalizado_concluir", "Marca a mensagem sinalizada como feita, na Agenda", json!({"id":t()}), &["id"], true, |c, a| em_outro(c, "agenda", "email_sinalizar", &json!({"id":a["id"],"concluir":true}))),
    cmd("atribuidas", "Cartões do app Planos com você como responsável (nome em 'eu', nas configurações), em todos os planos", json!({}), &[], false, |c, _| Ok(json!(dos_planos(c)?))),
    cmd("atribuida_editar", "Muda um cartão do Planos daqui: feito ou não, prazo e prioridade", json!({"id":t(),"feita":{"type":"boolean"},"vence":{"type":["string","null"]},"prioridade":t()}), &["id"], true, |c, a| { let mut p = json!({"id":a["id"]}); if let Some(f) = a["feita"].as_bool() { p["progresso"] = json!(if f { "feito" } else { "nao" }) } for k in ["vence", "prioridade"] { if a.get(k).is_some() { p[k] = a[k].clone() } } em_outro(c, "planos", "editar", &p) }),
    cmd("emblema", "Mostra o número de pendências sobre o ícone do app na barra de tarefas. Conta conforme a configuração: hoje, todas ou nenhum", json!({}), &[], false, |c, _| {
        let v = ler(c, semente)?; let h = hj(); let q = cfg(c); let n = match txt(&q, "emblema") { "nenhum" => 0, "todas" => linhas(&v, "tarefas").iter().filter(|t| !sim(t, "feita")).count(), _ => linhas(&v, "tarefas").iter().filter(|t| !sim(t, "feita") && (t["meu_dia"] == h || t["vence"].as_str().is_some_and(|d| d <= h.as_str()))).count() }; emblema(c, n as u64)?; Ok(json!({"n":n})) }),
    cmd("atalho", "Cria um atalho do Windows que abre direto no Tarefas, na área de trabalho ou no menu Iniciar", json!({"onde":{"type":"string","enum":["area","iniciar"]}}), &["onde"], true, |c, a| atalho(c, "tarefas", "Tarefas", s(a, "onde")?)),
    cmd("avisar_fechado", "Liga ou desliga o aviso do Windows na hora do lembrete com os apps fechados (o mesmo da Agenda). Sem 'ligar', só diz como está", json!({"ligar":{"type":"boolean"}}), &[], true, |c, a| { let r = match a["ligar"].as_bool() { Some(l) => so_core::outro_app("agenda", "config", &json!({"fundo":l}))?, None if tem(c, "agenda") => so_core::outro_app("agenda", "config", &json!({}))?, None => json!({}) }; Ok(json!({"ligado":r["fundo"] == true || r["config"]["fundo"] == true})) }),
] }

#[cfg(test)]
mod testes { use super::*;
    #[test] fn lixeira_e_grupos() {
        let mut v = json!({"listas":[{"id":"tarefas","grupo":""},{"id":"a","grupo":"Casa"}],"grupos":["Vazio"],"tarefas":[]}); assert_eq!(grupos(&v), ["Vazio", "Casa"]);
        jogar(&mut v, "tarefa", json!({"id":"t1","lista":"sumiu"}), vec![]); assert_eq!(restaurar(&mut v, "t1").unwrap()["lista"], "tarefas"); assert_eq!(v["tarefas"][0]["lista"], "tarefas"); assert!(linhas(&v, "lixeira").is_empty());
        tab(&mut v, "lixeira").push(json!({"id":"velho","quando":"2001-01-01T00:00:00"})); jogar(&mut v, "lista", json!({"id":"b"}), vec![json!({"id":"t2"})]); assert_eq!(linhas(&v, "lixeira").len(), 1); restaurar(&mut v, "b").unwrap(); assert_eq!(linhas(&v, "tarefas").len(), 2);
    }
    #[test] fn numero_no_icone() { for n in [1, 42, 250] { let p = png_de_svg(&figura(n), 1.).unwrap(); let i = image::load_from_memory(&p).unwrap().to_rgba8(); assert_eq!(i.dimensions(), (32, 32)); assert!(i.pixels().any(|p| p.0[0] > 240 && p.0[1] > 240), "o número aparece"); } }
}
