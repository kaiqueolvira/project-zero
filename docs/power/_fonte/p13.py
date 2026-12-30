# liga medidas rápidas e atualização incremental. Rodar depois de p12 e p10. Sem --faz só confere (sobre p12 aplicado).
import sys
B='C:/Users/Kaiqu/Desktop/Claude/pessoal/superoffice/crates/power/'; T={}
def r(p,a,b,n=1):
    if p not in T: T[p]=open(B+p,encoding='utf8',newline='').read()
    s=T[p]; nl='\r\n' if '\r\n' in s else '\n'; a=a.replace('\n',nl); b=b.replace('\n',nl)
    if s.count(a)!=n: print('NÃO ACHEI',s.count(a),p,a[:110]); global ruim; ruim=1; return
    T[p]=s.replace(a,b)
ruim=0; Mo='src/bi/modelo.rs'; M='src/bi/mod.rs'; TM='src/bi/tmdl.rs'; J='ui/bi/bi.js'
r(M,'mod objetos;','mod objetos;\nmod rapidas;\nmod incremental;')
r(M,'mod provas12;','mod provas12;\n#[cfg(test)]\nmod provas14;\n#[cfg(test)]\nmod provas15;')
r(M,'''        ("tmdl_aplicar",''','''        ("rapidas_tipos", "Lista os cálculos prontos de medida rápida e os campos que cada um pede", {}, [], false, rapidas::tipos),
        ("rapida_criar", "Cria uma medida rápida: escreve a fórmula DAX do cálculo escolhido (veja bi_rapidas_tipos). so_formula mostra sem gravar", {"relatorio":{"type":"string"},"tipo":{"type":"string"},"tabela":{"type":"string","description":"Onde a medida fica"},"nome":{"type":"string"},"valor":{"type":"object","description":"{medida} ou {tabela, coluna, agregacao}"},"valor2":{"type":"object"},"categoria":{"type":"object","description":"{tabela, coluna}"},"data":{"type":"object"},"filtro":{"type":"object","description":"{tabela, coluna, valores}"},"periodos":{"type":["integer","null"]},"unidade":{"type":"string","enum":["dia","mes","trimestre","ano"]},"antes":{"type":["integer","null"]},"depois":{"type":["integer","null"]},"ordem":{"type":"string","enum":["asc","desc"]},"estrelas":{"type":["integer","null"]},"baixo":{"type":["number","null"]},"alto":{"type":["number","null"]},"mostrar":{"type":["integer","null"]},"so_formula":{"type":"boolean"}}, ["relatorio","tipo"], true, rapidas::criar),
        ("incremental_ver", "Política de atualização incremental de uma tabela e as partes guardadas", {"relatorio":{"type":"string"},"tabela":{"type":"string"}}, ["relatorio","tabela"], false, incremental::ver),
        ("incremental_salvar", "Liga, muda ou desliga (excluir) a atualização incremental: guarda a tabela em partes por data e relê só as recentes. Cria RangeStart e RangeEnd se faltarem", {"relatorio":{"type":"string"},"tabela":{"type":"string"},"coluna":{"type":"string","description":"Coluna de data do filtro"},"guardar":{"type":"integer"},"guardar_unidade":{"type":"string","enum":["dia","mes","trimestre","ano"]},"atualizar":{"type":"integer"},"atualizar_unidade":{"type":"string","enum":["dia","mes","trimestre","ano"]},"so_completos":{"type":"boolean"},"detectar":{"type":"string","description":"Coluna de data que muda quando a linha muda"},"tempo_real":{"type":"boolean"},"tudo":{"type":"boolean","description":"Lê a tabela inteira de novo"},"excluir":{"type":"boolean"}}, ["relatorio","tabela"], true, incremental::salvar),
        ("tmdl_aplicar",''')
r(M,'''    let (mut ok, mut er) = (vec![], vec![]);
    Loja::new(c).editar(rel(a)?, |d| {''','''    let (mut ok, mut er, mut inc) = (vec![], vec![], vec![]);
    Loja::new(c).editar(rel(a)?, |d| {''')
r(M,'''er.push(json!({"onde": n, "erro": e.to_string()})) } }
        Ok(())''','''er.push(json!({"onde": n, "erro": e.to_string()})) } }
        let (i, e) = incremental::todas(c, d, &so); inc = i; er.extend(e); Ok(())''')
r(M,'Ok(json!({"atualizadas": ok, "erros": er, "avisos": av}))','Ok(json!({"atualizadas": ok, "erros": er, "avisos": av, "incremental": inc}))')
r(M,'''    for q in lista(&d, "consultas") { let id = txt(&q["fonte"], "id"); if !id.is_empty() {''','''    for x in d["config_tabelas"].as_object().into_iter().flatten().flat_map(|t| lista(&t.1["incremental"], "partes")) { let id = txt(x, "id"); f.insert(id.into(), json!(base64::engine::general_purpose::STANDARD.encode(std::fs::read(c.dir.join("fontes").join(so_core::safe_name(id)?))?))); }
    for q in lista(&d, "consultas") { let id = txt(&q["fonte"], "id"); if !id.is_empty() {''')
r(Mo,'''        match avaliar(doc, txt(&q, "nome"), usize::MAX, dir) {''','''        if let Some(t) = super::incremental::tabela(doc, &q, dir) { match t { Ok(t) => m.tabs.push(Tabela::de(txt(&q, "nome"), &t)), Err(e) => er.push((format!("consulta {}", txt(&q, "nome")), format!("{e:#}"))) } continue }
        match avaliar(doc, txt(&q, "nome"), usize::MAX, dir) {''')
r(TM,'"linguisticMetadata", "kpi"];','"linguisticMetadata", "kpi", "refreshPolicy"];')
r(TM,'const SEM_NOME: &[&str] = &[','const POLITICA: [(&str, &str); 4] = [("day", "dia"), ("month", "mes"), ("quarter", "trimestre"), ("year", "ano")];\nconst SEM_NOME: &[&str] = &["refreshPolicy", ')
r(TM,'"targetExpression", "targetFormatString"','"policyType", "rollingWindowGranularity", "rollingWindowPeriods", "incrementalGranularity", "incrementalPeriods", "incrementalPeriodsOffset", "pollingExpression", "sourceExpression", "targetExpression", "targetFormatString"')
r(TM,'''    let gr = lista(d, "grupos_calculo").iter().find(|g| igual(txt(g, "nome"), &t.nome));
''','''    let pl = &ct["incremental"]; if pl.is_object() { let u = |k: &str| POLITICA.iter().find(|x| x.1 == txt(pl, k)).map_or("day", |x| x.0); s.l(n + 1, "refreshPolicy"); s.p(n + 2, "policyType", "basic"); if pl["tempo_real"] == true { s.p(n + 2, "mode", "hybrid") } s.p(n + 2, "rollingWindowGranularity", u("guardar_unidade")); s.p(n + 2, "rollingWindowPeriods", &pl["guardar"].to_string()); s.p(n + 2, "incrementalGranularity", u("atualizar_unidade")); s.p(n + 2, "incrementalPeriods", &pl["atualizar"].to_string()); if pl["so_completos"] == true { s.p(n + 2, "incrementalPeriodsOffset", "-1") } s.p(n + 2, "pollingExpression", txt(pl, "detectar")); s.l(0, "") }
    let gr = lista(d, "grupos_calculo").iter().find(|g| igual(txt(g, "nome"), &t.nome));
''')
r(TM,'''    for c in n.de("measure") { aplica_medida(d, &t, c)? }''','''    if let Some(p) = n.de("refreshPolicy").next() { let num = |k: &str| p.p(k).and_then(|x| x.parse::<i64>().ok()).filter(|x| *x > 0).ok_or_else(|| erro(p.linha, format!("refreshPolicy precisa de {k}"))); let un = |k: &str| p.p(k).and_then(|x| POLITICA.iter().find(|y| y.0.eq_ignore_ascii_case(x))).map(|x| x.1).ok_or_else(|| erro(p.linha, format!("{k}: use day, month, quarter ou year")));
        let v = json!({"guardar": num("rollingWindowPeriods")?, "guardar_unidade": un("rollingWindowGranularity")?, "atualizar": num("incrementalPeriods")?, "atualizar_unidade": un("incrementalGranularity")?, "so_completos": p.p("incrementalPeriodsOffset").is_some_and(|x| x.starts_with('-')), "tempo_real": p.p("mode") == Some("hybrid"), "detectar": p.p("pollingExpression").unwrap_or("")}); let c = &mut d["config_tabelas"][&t]; if !c.is_object() { *c = json!({}) } if !c["incremental"].is_object() { c["incremental"] = json!({}) } for (k, x) in v.as_object().into_iter().flatten() { c["incremental"][k] = x.clone() }
    } else if !n.refe { if let Some(o) = d["config_tabelas"][&t].as_object_mut() { o.remove("incremental"); } }
    for c in n.de("measure") { aplica_medida(d, &t, c)? }''')
s=T.get(J) or open(B+J,encoding='utf8',newline='').read(); T[J]=s
i=s.index("const RAP = {"); j=s.index("cmd('confirmar_formula'"); T[J]=s[:i]+s[j:]
r(J,"import { faixaComo, editarHierarquia } from './objetos.js';","import { faixaComo, editarHierarquia } from './objetos.js';\nimport './rapidas.js';\nimport './incremental.js';")
r(J,"'perspectivas', 'traducoes', 'ver_idioma')","'perspectivas', 'traducoes', 'ver_idioma', 'incremental')")
C='ui/bi/bi.css'; s=open(B+C,encoding='utf8',newline='').read(); T[C]=s.rstrip()+'\n.rapida-dax{margin:0;padding:8px;border:1px solid var(--line);border-radius:6px;background:var(--bg);font-size:12px;max-height:190px;overflow:auto;white-space:pre-wrap}.rapida-dax.erro{color:var(--err)}.inc-partes .grade{margin-top:6px}.inc-partes{max-height:200px;overflow:auto}\n'
if ruim: sys.exit('nada gravado')
if '--faz' in sys.argv:
    for p,s in T.items(): open(B+p,'w',encoding='utf8',newline='').write(s)
    print('gravado',len(T))
else: print('conferido')
