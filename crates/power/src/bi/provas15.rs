//! Atualização incremental: partes por data, janela relida, histórico preservado, juntada, descarte e parte ao vivo.
use super::testes::*;
use super::*;
use chrono::NaiveDate as D;

fn r(mut x: Value) -> Value { x["relatorio"] = json!("R"); x }
fn dt(y: i32, m: u32, d: u32) -> D { D::from_ymd_opt(y, m, d).unwrap() }
fn soma(c: &Ctx) -> f64 { avaliar_dax(c, &r(json!({"consulta": "EVALUATE { SUM(Mov[Valor]) }"}))).unwrap()["linhas"][0][0].as_f64().unwrap_or(0.0) }
#[test]
fn periodos_da_politica() {
    let p = json!({"guardar": 2, "guardar_unidade": "ano", "atualizar": 3, "atualizar_unidade": "dia"}); let l = incremental::periodos(&p, dt(2026, 5, 10)); let t: Vec<String> = l.iter().map(|x| format!("{}>{}{}", x.0, x.1, if x.2 { "*" } else { "" })).collect();
    assert_eq!(t[..5], ["2024-01-01>2025-01-01", "2025-01-01>2026-01-01", "2026-01-01>2026-04-01", "2026-04-01>2026-05-01", "2026-05-01>2026-05-02"]); assert_eq!(t[t.len() - 3..], ["2026-05-08>2026-05-09*", "2026-05-09>2026-05-10*", "2026-05-10>2026-05-11*"]); assert!(l.windows(2).all(|x| x[0].1 == x[1].0), "sem buraco");
    let p = json!({"guardar": 1, "guardar_unidade": "ano", "atualizar": 1, "atualizar_unidade": "mes", "so_completos": true}); let l = incremental::periodos(&p, dt(2026, 5, 10)); assert_eq!(l.last().unwrap(), &(dt(2026, 4, 1), dt(2026, 5, 1), true), "o mês de hoje fica de fora");
}
/// Arquivo que muda no disco. Cada parte lida é conferida pela soma que sobra no modelo.
#[test]
fn atualizacao_incremental() {
    let (c, d) = base(); let arq = d.join("mov.csv"); let grava = |l: &[(D, i32, &str)]| std::fs::write(&arq, "Quando;Valor;Mudou\n".to_owned() + &l.iter().map(|x| format!("{};{};{}\n", x.0, x.1, x.2)).collect::<String>()).unwrap();
    let hoje = dt(2026, 5, 10); let (a, b, k, z) = (dt(2024, 3, 1), dt(2026, 4, 20), dt(2026, 5, 8), dt(2026, 5, 10)); let velho = dt(2020, 1, 1);
    grava(&[(velho, 1000, "2026-01-01"), (a, 1, "2026-01-01"), (b, 10, "2026-01-01"), (k, 100, "2026-01-01"), (z, 500, "2026-01-01")]);
    importar(&c, &r(json!({"caminho": arq.to_string_lossy(), "nome": "Mov"}))).unwrap(); assert_eq!(soma(&c), 1611.0);
    let pol = |x: Value| { let mut p = r(json!({"tabela": "Mov", "coluna": "Quando", "guardar": 2, "guardar_unidade": "ano", "atualizar": 3, "atualizar_unidade": "dia"})); for (k, v) in x.as_object().unwrap() { p[k] = v.clone() } incremental::salvar(&c, &p) };
    let e = |x: Value| pol(x).unwrap_err().to_string(); assert!(e(json!({"guardar_unidade": "seculo"})).contains("use dia")); assert!(e(json!({"guardar": 1, "guardar_unidade": "dia"})).contains("maior")); assert!(e(json!({"coluna": "Valor"})).contains("não é uma coluna de data")); assert!(e(json!({"coluna": ""})).contains("escolha a coluna"));
    pol(json!({})).unwrap(); let doc = Loja::new(&c).ler("R").unwrap(); for n in ["RangeStart", "RangeEnd"] { assert_eq!(modelo::consulta(&doc, n).unwrap()["fonte"]["tipo"], "parametro") } let v = incremental::ver(&c, &r(json!({"tabela": "Mov"}))).unwrap(); assert_eq!((&v["filtro_pronto"], &v["consulta_mudou"]), (&json!(true), &json!(false)));
    let vai = |h: D, tudo: bool| { atualizar(&c, &r(json!({"consultas": ["Mov"]}))).unwrap(); Loja::new(&c).editar("R", |d| incremental::aplica(&c, d, "Mov", h, tudo)).unwrap() };
    // primeira carga na data da prova: o que passa de dois anos fica fora
    let v = vai(hoje, true); assert_eq!((&v["linhas"], soma(&c)), (&json!(4), 611.0), "{v}");
    // muda o passado e o recente: só o recente entra
    grava(&[(a, 2, "2026-05-10"), (b, 20, "2026-05-10"), (k, 200, "2026-05-10"), (z, 500, "2026-01-01")]); let v = Loja::new(&c).editar("R", |d| { let p = arq.to_string_lossy().to_string(); let id = guarda_fonte(&c, &std::fs::read(&p)?)?; for q in arr(d, "consultas") { if q["nome"] == "Mov" { q["fonte"]["id"] = json!(id) } } incremental::aplica(&c, d, "Mov", hoje, false) }).unwrap(); assert_eq!((&v["lidas"], soma(&c)), (&json!(3), 711.0), "{v}");
    // um mês depois: dias viram meses sem ler a fonte de novo; quatro anos depois o antigo sai
    let em = |h: D| Loja::new(&c).editar("R", |d| incremental::aplica(&c, d, "Mov", h, false)).unwrap(); em(dt(2026, 6, 2)); let v = em(dt(2026, 6, 5)); assert_eq!((&v["juntadas"], soma(&c)), (&json!(31), 711.0), "{v}"); let v = Loja::new(&c).editar("R", |d| incremental::aplica(&c, d, "Mov", dt(2029, 1, 5), false)).unwrap(); assert!(v["descartadas"].as_u64().unwrap() >= 3, "{v}"); assert_eq!(soma(&c), 0.0);
}
#[test]
fn incremental_detecta_e_ao_vivo() {
    let (c, _d) = base(); let hoje = dt(2026, 5, 10); let troca = |l: Value| Loja::new(&c).editar("R", |d| { let mut t = Tab::new(vec!["Quando".into(), "Valor".into(), "Mudou".into()]); t.tipos = vec!["data".into(), "inteiro".into(), "data".into()]; t.rows = l.as_array().unwrap().iter().map(|x| vec![tb::de_js(&x[0], true), tb::de_js(&x[1], false), tb::de_js(&x[2], true)]).collect(); let id = guarda_fonte(&c, tb::guardar(&t).to_string().as_bytes())?; for q in arr(d, "consultas") { if q["nome"] == "Mov" { q["fonte"]["id"] = json!(id) } } Ok(()) }).unwrap();
    inserir(&c, &r(json!({"nome": "Mov", "colunas": ["Quando", "Valor", "Mudou"], "linhas": [["2026-05-09", 1, "2026-05-01"], ["2026-05-10", 10, "2026-05-01"], ["2026-05-20", 100, "2026-05-01"]]}))).unwrap();
    let p = |x: Value| { let mut p = r(json!({"tabela": "Mov", "coluna": "Quando", "guardar": 1, "guardar_unidade": "ano", "atualizar": 2, "atualizar_unidade": "dia", "detectar": "Mudou"})); for (k, v) in x.as_object().unwrap() { p[k] = v.clone() } incremental::salvar(&c, &p).unwrap(); }; let vai = || Loja::new(&c).editar("R", |d| incremental::aplica(&c, d, "Mov", hoje, false)).unwrap();
    p(json!({})); Loja::new(&c).editar("R", |d| incremental::aplica(&c, d, "Mov", hoje, true)).unwrap(); assert_eq!(soma(&c), 11.0, "o dia 20 ainda não chegou");
    // o valor mudou nos dois dias, mas só um tem a coluna de alteração nova: o outro continua como estava
    troca(json!([["2026-05-09", 5, "2026-05-01"], ["2026-05-10", 50, "2026-05-10"], ["2026-05-20", 100, "2026-05-01"]])); let v = vai(); assert_eq!((&v["lidas"], &v["sem_mudanca"], soma(&c)), (&json!(1), &json!(1), 51.0));
    // ao vivo: o que vem depois da última parte entra sem atualizar
    p(json!({"tempo_real": true})); Loja::new(&c).editar("R", |d| incremental::aplica(&c, d, "Mov", hoje, true)).unwrap(); assert_eq!(soma(&c), 155.0); troca(json!([["2026-05-09", 5, "2026-05-01"], ["2026-05-20", 700, "2026-05-01"]])); assert_eq!(soma(&c), 755.0);
    // editar a consulta desliga as partes guardadas até a próxima atualização
    Loja::new(&c).editar("R", |d| { for q in arr(d, "consultas") { if q["nome"] == "RangeStart" { q["fonte"]["valor"] = json!("2020-01-01") } if q["nome"] == "RangeEnd" { q["fonte"]["valor"] = json!("2030-01-01") } if q["nome"] == "Mov" { let mut e = lista(q, "etapas").to_vec(); e.push(json!({"tipo": "manter_linhas", "n": 1})); passos::arruma(q, &e) } } Ok(()) }).unwrap(); assert_eq!(soma(&c), 5.0); assert_eq!(incremental::ver(&c, &r(json!({"tabela": "Mov"}))).unwrap()["consulta_mudou"], true);
    let l = avaliar_dax(&c, &r(json!({"consulta": "EVALUATE INFO.REFRESHPOLICIES()"}))).unwrap(); assert_eq!(l["linhas"].as_array().unwrap().len(), 1);
    // sai pela exportação e volta com as partes
    let e = |x: Value| incremental::salvar(&c, &r(x)); e(json!({"tabela": "Mov", "excluir": true})).unwrap(); assert!(incremental::ver(&c, &r(json!({"tabela": "Mov"}))).unwrap()["politica"].is_null()); assert!(e(json!({"tabela": "Cal"})).unwrap_err().to_string().contains("vêm de uma consulta"));
}
#[test]
fn politica_no_codigo_do_modelo() {
    let (c, _d) = base(); inserir(&c, &r(json!({"nome": "Mov", "colunas": ["Quando", "Valor"], "linhas": [["2026-05-09", 1], ["2026-05-10", 10]]}))).unwrap(); let ler = || Loja::new(&c).ler("R").unwrap()["config_tabelas"]["Mov"]["incremental"].clone();
    incremental::salvar(&c, &r(json!({"tabela": "Mov", "coluna": "Quando", "guardar": 3, "guardar_unidade": "ano", "atualizar": 10, "atualizar_unidade": "dia", "tempo_real": true}))).unwrap(); let partes = ler()["partes"].clone();
    let t = tmdl::gerar(&c, &r(json!({}))).unwrap()["texto"].as_str().unwrap().to_owned(); for x in ["refreshPolicy", "policyType: basic", "mode: hybrid", "rollingWindowGranularity: year", "rollingWindowPeriods: 3", "incrementalGranularity: day", "incrementalPeriods: 10"] { assert!(t.contains(x), "{x}\n{t}") }
    tmdl::aplicar(&c, &r(json!({"texto": t.replace("incrementalPeriods: 10", "incrementalPeriods: 5").replace("incrementalGranularity: day", "incrementalGranularity: month")}))).unwrap(); let p = ler(); assert_eq!((&p["atualizar"], &p["atualizar_unidade"], &p["partes"]), (&json!(5), &json!("mes"), &partes));
    let e = tmdl::aplicar(&c, &r(json!({"texto": t.replace("rollingWindowGranularity: year", "rollingWindowGranularity: century")}))).unwrap_err().to_string(); assert!(e.contains("day, month"), "{e}");
}
