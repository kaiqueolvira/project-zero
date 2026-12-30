//! Limites que faltavam provar: 600 fluxos, descrição da ação, espera mínima e pausa de 28 dias entre avisos.
use super::*;
fn cmd(n: &str, c: &Ctx, a: Value) -> Result<Value> { (app().cmds.iter().find(|k| k.name == n).unwrap().run)(c, &a) }
#[test]
fn seiscentos_descricao_espera_e_avisos() {
    let d = std::env::temp_dir().join(format!("so-flc-{}", novo_id("t"))); let c = Ctx { dir: d.join("fluxos"), headless: true }; let a = |tipo: &str, p: Value| json!([{"tipo": tipo, "nome": "A", "params": p}]);
    cmd("criar", &c, json!({"nome": "N", "acoes": a("compor", json!({"valor": 1}))})).unwrap(); let id = Loja::new(&c).ler("N").unwrap()["acoes"][0]["id"].clone(); assert!(cmd("acao_alterar", &c, json!({"fluxo": "N", "id": id, "nota": "x".repeat(257)})).unwrap_err().to_string().contains("256")); cmd("acao_alterar", &c, json!({"fluxo": "N", "id": id, "nota": "x".repeat(256)})).unwrap();
    cmd("criar", &c, json!({"nome": "E", "acoes": a("esperar", json!({"quanto": 0.5}))})).unwrap(); let r = executar(&c, &json!({"fluxo": "E", "esperar_s": 10})).unwrap(); assert!(r["estado"] == "falha" && txt(&r, "mensagem").contains("1 segundo"), "{r}");
    // o aviso de falha não se repete por 28 dias
    cmd("criar", &c, json!({"nome": "F", "acoes": a("arq_ler", json!({"caminho": "nada.txt"})), "gatilho": {"tipo": "arquivo", "params": {"pasta": "entra"}}})).unwrap(); ativar(&c, &json!({"fluxo": "F", "ativo": true})).unwrap(); let p = d.join("fluxos/arquivos/entra"); std::fs::create_dir_all(&p).unwrap(); gatilhos::tique(&c).unwrap(); let s = d.join("fluxos/estado/F.saude"); let n = || notificacoes(&c, &json!({})).unwrap().as_array().unwrap().iter().filter(|x| x.to_string().contains("O fluxo 'F' falhou")).count();
    let vezes = |q: usize| { std::fs::write(p.join(format!("{q}.txt")), "x").unwrap(); let t = std::time::Instant::now(); loop { gatilhos::tique(&c).unwrap(); if execucoes(&c, &json!({"fluxo": "F"})).unwrap().as_array().unwrap().iter().filter(|x| x["estado"] == "falha").count() >= q { break } assert!(t.elapsed().as_secs() < 20, "falha {q}"); std::thread::sleep(std::time::Duration::from_millis(80)); } std::thread::sleep(std::time::Duration::from_millis(300)); n() };
    assert_eq!(vezes(1), 1); assert_eq!(vezes(2), 1, "calado nos 28 dias"); let mut v = ler(&s).unwrap(); v["avisado"] = json!(crate::dados::banco::iso(expr::agora() - 29.0)); std::fs::write(&s, v.to_string()).unwrap(); assert_eq!(vezes(3), 2, "volta a avisar");
    // 600 fluxos: o de número 601 não entra
    let m = Loja::new(&c).ler("N").unwrap(); for i in 0..597 { let mut x = m.clone(); x["nome"] = json!(format!("Z{i}")); Loja::new(&c).criar(&format!("Z{i}"), &x).unwrap(); } assert_eq!(Loja::new(&c).listar().len(), 600); assert!(cmd("criar", &c, json!({"nome": "Mais um"})).unwrap_err().to_string().contains("600")); let _ = std::fs::remove_dir_all(d);
}
