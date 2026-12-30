//! Provas das ações do computador. Rodam de verdade só as que não aparecem na tela: scripts, sessão CMD, OCR e imagem em arquivo,
//! processos, serviços e variáveis lidas. Nada aqui toca janela, mouse, teclado, área de transferência ou configuração do Windows.
use super::{edita, pc, provas::{a, def, mesa, Me}};
use crate::{fluxos, txt};
use serde_json::{json, Value};
use std::sync::atomic::Ordering::Relaxed;
fn sai(t: &str, p: Value, s: Value) -> Value { let mut x = a(t, p); x["saidas"] = s; x }
fn autoriza(m: &Me, f: &str) { fluxos::autorizar(&m.1, &json!({"fluxo": f, "autorizado": true})).unwrap(); }
/// Liga o modo real só durante a prova.
struct Real; impl Real { fn liga() -> Real { pc::REAL.store(true, Relaxed); Real } } impl Drop for Real { fn drop(&mut self) { pc::REAL.store(false, Relaxed) } }
fn erro(t: &str, p: Value, c: &str, n: &str) -> Value { json!({"tipo": t, "params": p, "erro": {"depois": "parar", "por": {c: {"depois": "seguir", "regras": [{"faz": "definir", "var": n, "valor": "sim"}]}}}}) }

#[test]
fn tudo_simulado_em_teste_e_pelo_claude() {
    // toda ação que mexe no computador: sem autorização é barrada; autorizada, em teste não roda
    let l: Vec<&Value> = super::cat::CAT.iter().filter(|x| x["pc"] == true).collect(); assert!(l.len() >= 88); let m = mesa("p", false); let mut v = vec![];
    for x in &l { let mut p = json!({}); for q in x["params"].as_array().unwrap() { if q["obrigatorio"] == true && q["padrao"].is_null() { p[txt(q, "nome")] = match txt(q, "tipo") { "n" => json!(1), "o" => json!(q["opcoes"][0]["value"]), _ => json!("x") } } } v.push(a(txt(x, "tipo"), p)); if x["bloco"] == true { v.push(def("Entrou", json!("sim"))); v.push(a("fim", json!({}))) } }
    m.poe("p", "", json!(v)); assert!(txt(&m.roda("p", json!({})), "mensagem").contains("autorizad")); autoriza(&m, "p"); let r = m.roda("p", json!({})); assert_eq!(txt(&r, "estado"), "ok", "{}", txt(&r, "mensagem")); assert!(r["variaveis"]["Entrou"].is_null());
    let ps: Vec<&Value> = r["passos"].as_array().unwrap().iter().filter(|p| super::cat::acao(txt(p, "tipo")).is_some_and(|x| x["pc"] == true)).collect(); assert_eq!(ps.len(), l.len()); for p in ps { assert_eq!(p["simulado"], true, "{}", txt(p, "tipo")) } assert!(!m.1.dir.join("ajuda").exists());
}
#[test]
fn scripts() {
    let _r = Real::liga(); let m = mesa("s", false); let net = "resultado = nome.ToUpper() + n; quando = dia.AddDays(1); tabela = t; tabela.Rows.Add(9, \"z\"); foreach (var x in nomes) resultado += x;";
    m.poe("s", "", json!([a("dos", json!({"comando": "echo ação & echo ruim 1>&2 & exit /b 3"})), sai("dos", json!({"comando": "set A=um\necho %%A%% dois\ncd"}), json!({"CommandOutput": "Varias", "CommandErrorOutput": false, "CommandExitCode": false})), sai("dos", json!({"comando": "echo maçã", "pagina": 850}), json!({"CommandOutput": "Velha", "CommandErrorOutput": false, "CommandExitCode": false})),
        erro("dos", json!({"comando": "ping -n 30 127.0.0.1 >nul", "limite": 1}), "tempo", "Demorou"),
        a("vbs", json!({"script": "WScript.Echo \"olá \" & (2+3)"})), sai("jscript", json!({"script": "WScript.Echo('ção ' + [1,2].length); nada();"}), json!({"JavascriptOutput": "Js", "ScriptError": "JsErro"})), sai("powershell", json!({"script": "Write-Output ('é ' + (6*7)); [Console]::Error.WriteLine('avisô')"}), json!({"PowershellOutput": "Ps", "ScriptError": "PsErro"})),
        def("T", json!("%{ [1, 'a'], [2, 'b'] }%")),
        a("dotnet", json!({"script": net, "parametros": [{"nome": "nome", "tipo": "String", "direcao": "entrada", "valor": "ação "}, {"nome": "n", "tipo": "Int32", "direcao": "entrada", "valor": 7}, {"nome": "dia", "tipo": "DateTime", "direcao": "entrada", "valor": "2026-12-31"}, {"nome": "nomes", "tipo": "List", "direcao": "entrada", "valor": "%['x', 'y']%"}, {"nome": "t", "tipo": "DataTable", "direcao": "entrada", "valor": "%T%"}, {"nome": "resultado", "tipo": "String", "direcao": "saida"}, {"nome": "quando", "tipo": "DateTime", "direcao": "saida"}, {"nome": "tabela", "tipo": "DataTable", "direcao": "saida"}]})),
        sai("dotnet", json!({"linguagem": "vb", "script": "k = k * 2", "parametros": [{"nome": "k", "tipo": "Int32", "direcao": "ambos", "valor": 21}]}), json!({"DotNetOutput": "Vb"})), erro("dotnet", json!({"script": "isto nao compila"}), "script", "NaoCompila")])); autoriza(&m, "s");
    let v = m.ok("s"); assert_eq!((&v["CommandOutput"], &v["CommandErrorOutput"], &v["CommandExitCode"]), (&json!("ação "), &json!("ruim  "), &json!(3))); assert!(txt(&v, "Varias").starts_with("um dois\r\n") && txt(&v, "Varias").contains("arquivos"), "{}", v["Varias"]); assert_eq!((&v["Velha"], &v["Demorou"]), (&json!("maçã"), &json!("sim")));
    assert_eq!((&v["VBScriptOutput"], &v["Js"], &v["Ps"], &v["PsErro"]), (&json!("olá 5"), &json!("ção 2"), &json!("é 42"), &json!("avisô"))); assert!(!txt(&v, "JsErro").is_empty()); let o = &v["DotNetOutput"]; assert_eq!(o["resultado"], "AÇÃO 7xy"); assert!(o["quando"]["$data"].as_str().unwrap().starts_with("2027-01-01")); assert_eq!(o["tabela"]["$tabela"]["linhas"], json!([[1, "a"], [2, "b"], [9, "z"]])); assert_eq!((&v["Vb"]["k"], &v["NaoCompila"]), (&json!(42), &json!("sim")));
    assert_eq!(std::fs::read_dir(m.1.dir.join("ajuda")).map_or(0, |x| x.count()), 0, "os scripts temporários ficaram");
}
#[test]
fn python() {
    let _r = Real::liga(); let m = mesa("y", false); let q = m.1.dir.join("mods"); std::fs::create_dir_all(&q).unwrap(); std::fs::write(q.join("meu.py"), "def f(): return 'módulo'").unwrap(); m.poe("y", "", json!([a("python", json!({"script": "import meu, sys\nprint(meu.f(), 1+1)\nprint('fora', file=sys.stderr)", "pastas": q.to_string_lossy()}))])); autoriza(&m, "y"); let r = m.roda("y", json!({})); if txt(&r, "mensagem").contains("não tem o Python") { eprintln!("sem Python: teste não rodou"); return } assert_eq!((&r["variaveis"]["PythonScriptOutput"], &r["variaveis"]["ScriptError"]), (&json!("módulo 2"), &json!("fora")), "{}", txt(&r, "mensagem"));
}
#[test]
fn sessao_cmd() {
    let _r = Real::liga(); let m = mesa("c", false);
    m.poe("c", "", json!([a("cmd_abre", json!({})), a("cmd_grava", json!({"sessao": "%CmdSession%", "comando": "set X=ação"})), a("cmd_grava", json!({"sessao": "%CmdSession%", "comando": "echo fim-%%X%%"})), a("cmd_espera", json!({"sessao": "%CmdSession%", "texto": "fim-\\w+", "regex": true, "limite": 15})), a("cmd_le", json!({"sessao": "%CmdSession%", "separa": true})), a("cmd_grava", json!({"sessao": "%CmdSession%", "comando": "echo e1 1>&2"})), sai("cmd_le", json!({"sessao": "%CmdSession%", "separa": true}), json!({"CmdOutput": "O2", "CmdError": "E2"})),
        erro("cmd_espera", json!({"sessao": "%CmdSession%", "texto": "nunca", "limite": 0.5}), "tempo", "Tarde"), a("cmd_fecha", json!({"sessao": "%CmdSession%"})), erro("cmd_grava", json!({"sessao": "%CmdSession%", "comando": "x"}), "sessao", "Fechou")])); autoriza(&m, "c");
    let v = m.ok("c"); assert!(txt(&v, "CmdOutput").contains("fim-ação"), "{}", v["CmdOutput"]); assert!(txt(&v, "E2").contains("e1")); assert_eq!((&v["Tarde"], &v["Fechou"]), (&json!("sim"), &json!("sim")));
}
#[test]
fn ajudante_do_windows() {
    let _r = Real::liga(); let m = mesa("w", false); let d = m.1.dir.join("arquivos"); std::fs::create_dir_all(&d).unwrap(); std::fs::write(d.join("tela.png"), include_bytes!("provas-img/tela.png")).unwrap();
    m.poe("w", "", json!([a("ocr_extrai", json!({"origem": "arquivo", "arquivo": "tela.png", "idioma": "pt-BR"})), a("se_processo", json!({"nome": "nao-existe-isso", "existe": "nao"})), def("P", json!("sem")), a("fim", json!({})), a("se_servico", json!({"nome": "nao-existe-isso", "estado": "ausente"})), def("Sv", json!("ausente")), a("fim", json!({})), a("se_servico", json!({"nome": "Winmgmt", "estado": "instalado"})), def("Si", json!("instalado")), a("fim", json!({})),
        erro("espera_processo", json!({"nome": "nao-existe-isso", "limite": 0.5}), "tempo", "Tarde"), a("espera_processo", json!({"nome": "nao-existe-isso", "existe": "nao", "limite": 5})), a("amb_obtem", json!({"nome": "SystemRoot"})), a("resolucao", json!({})), a("ping", json!({"servidor": "127.0.0.1"})), erro("amb_obtem", json!({"nome": "NAO_HA_ISSO_AQUI"}), "falhou", "SemVar"), erro("proc_encerra", json!({"nome": "nao-existe-isso"}), "processo", "SemProc"), erro("serv_inicia", json!({"nome": "nao-existe-isso"}), "servico", "SemServ"),
        erro("teclas", json!({"teclas": "{Contr", "para": "titulo", "titulo": "janela que não existe 123"}), "falhou", "Teclas"), erro("jan_foca", json!({"titulo": "janela que não existe 123"}), "janela", "SemJanela"), a("se_janela", json!({"titulo": "janela que não existe 123", "estado": "fechada"})), def("Jf", json!("sim")), a("fim", json!({}))])); autoriza(&m, "w");
    let v = m.ok("w"); assert!(txt(&v, "OcrText").contains("1234 aprovado") && txt(&v, "OcrText").contains("98,50"), "{}", v["OcrText"]); assert_eq!((&v["P"], &v["Sv"], &v["Si"], &v["Tarde"], &v["SemVar"], &v["SemProc"], &v["SemServ"], &v["Teclas"], &v["SemJanela"], &v["Jf"]), (&json!("sem"), &json!("ausente"), &json!("instalado"), &json!("sim"), &json!("sim"), &json!("sim"), &json!("sim"), &json!("sim"), &json!("sim"), &json!("sim")));
    assert!(txt(&v, "EnvironmentVariableValue").to_lowercase().contains("windows")); assert!(v["MonitorWidth"].as_i64().unwrap() > 300); assert_eq!(v["PingResult"], "Success"); assert_eq!(std::fs::read_dir(m.1.dir.join("ajuda")).map_or(0, |x| x.count()), 0, "o ajudante ficou aberto");
}
#[test]
fn contas_sem_windows() {
    let l = vec![("Pedido 1234 ok".to_owned(), vec![100.0, 50.0, 140.0, 20.0]), ("Total".to_owned(), vec![0.0, 90.0, 50.0, 20.0])]; assert_eq!(pc::onde_texto(&l, "1234", false).unwrap(), vec![vec![170.0, 50.0, 40.0, 20.0]]); assert_eq!(pc::onde_texto(&l, r"\d{4}", true).unwrap().len(), 1); assert!(pc::onde_texto(&l, "nada", false).unwrap().is_empty()); assert_eq!(pc::onde_texto(&l, "(", true).unwrap_err().cod, "regex");
    let t = "level\tpage_num\tblock_num\tpar_num\tline_num\tword_num\tleft\ttop\twidth\theight\tconf\ttext\n5\t1\t1\t1\t1\t1\t10\t10\t30\t12\t96\tOlá\n5\t1\t1\t1\t1\t2\t50\t8\t40\t14\t90\tmundo\n5\t1\t1\t1\t2\t1\t10\t40\t30\t12\t96\tfim\n"; assert_eq!(pc::de_tsv(t, 5.0, 0.0), vec![("Olá mundo".into(), vec![15.0, 8.0, 80.0, 14.0]), ("fim".into(), vec![15.0, 40.0, 30.0, 12.0])]);
    assert_eq!(pc::de_pagina(&pc::para_pagina("maçã", 850), 850), "maçã"); assert_ne!(pc::para_pagina("ç", 850), "ç".as_bytes());
}
#[test]
fn elementos_guardados() {
    let m = mesa("e", false); let el = |v: Value| { let mut v = v; v["fluxo"] = json!("e"); edita::elemento(&m.1, &v) }; let x = el(json!({"nome": "Botão", "seletor": "window[Name=\"X\"] > button[Id=\"ok\"]"})).unwrap(); assert_eq!(x["tipo"], "elemento"); assert!(el(json!({"nome": "botão2", "seletor": "div"})).is_err()); el(json!({"nome": "Tela", "seletor": "window[Name=\"X\"]"})).unwrap(); assert!(el(json!({"id": x["id"], "nome": "tela"})).is_err());
    m.poe("e", "", json!([a("el_aperta", json!({"elemento": "Botão"}))])); el(json!({"id": x["id"], "nome": "Confirmar"})).unwrap(); let d = fluxos::abrir(&m.1, &json!({"fluxo": "e"})).unwrap(); assert_eq!(d["desk"]["subs"][0]["acoes"][0]["params"]["elemento"], "Confirmar"); el(json!({"nome": "Confirmar", "excluir": true})).unwrap(); let d = fluxos::abrir(&m.1, &json!({"fluxo": "e"})).unwrap(); assert_eq!(d["desk"]["elementos"].as_array().unwrap().len(), 1);
    assert_eq!(edita::janelas(&m.1, &json!({})).unwrap()["simulado"], true);
}
