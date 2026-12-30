# liga calendários, perspectivas, traduções e KPI. Sem --faz só confere.
import sys
B='C:/Users/Kaiqu/Desktop/Claude/pessoal/superoffice/crates/power/'; T={}
def r(p,a,b,n=1):
    if p not in T: T[p]=open(B+p,encoding='utf8',newline='').read()
    s=T[p]; nl='\r\n' if '\r\n' in s else '\n'; a=a.replace('\n',nl); b=b.replace('\n',nl)
    if s.count(a)!=n: print('NÃO ACHEI',s.count(a),p,a[:110]); global ruim; ruim=1; return
    T[p]=s.replace(a,b)
ruim=0; D='src/bi/dax.rs'; Mo='src/bi/modelo.rs'; M='src/bi/mod.rs'; O='src/bi/objetos.rs'; I='src/bi/dax_info.rs'; X='src/bi/dax_mais.rs'; TM='src/bi/tmdl.rs'
r(D,'#[path = "dax_info.rs"] pub mod info;','#[path = "dax_info.rs"] pub mod info;\n#[path = "dax_cal.rs"] pub mod cal;')
r(D,'f.starts_with("INFO.") }','f.starts_with("INFO.") || f.starts_with(\'#\') }')
r(D,'''        let (c, sel, cal) = self.datas(a.first(), f, e)?;''','''        if let Some(k) = self.calendario(a.first()) { return self.cal_fn(&k, f, a, e) } if let Some(X::Id(s)) = a.first() { bail!("{f}: não existe tabela, coluna nem calendário com o nome '{}'", s.to_lowercase()) }
        let (c, sel, cal) = self.datas(a.first(), f, e)?;''')
r(D,'''            _ if FUNCOES[4].1.split(' ').any(|x| x == f) =>''','''            _ if f.starts_with('#') || FUNCOES[4].1.split(' ').any(|x| x == f) =>''')
r(D,'if *tempo || (cs.len() == 1','if *tempo && (cs.len() > 1 || cal::todos(self.m).iter().any(|k| k.tab == t && k.marcadas() == [c0.1])) { if !mantem { self.limpa_cal(cx, t) } } else if *tempo || (cs.len() == 1')
r(X,'''} else { ch("PREVIOUSDAY"''','''} else if self.calendario(Some(&d)).is_some() { ch(&format!("#ANTESDE{u}"), vec![d]) } else { ch("PREVIOUSDAY"''')
r(X,'_ => bail!("NAMEOF espera','x @ X::Id(_) if self.calendario(Some(x)).is_some() => st(format!("\'{}\'", self.calendario(Some(x)).map(|k| k.nome).unwrap_or_default())), _ => bail!("NAMEOF espera')
r(X,'_ => bail!("TABLEOF espera','x @ X::Id(_) if self.calendario(Some(x)).is_some() => self.calendario(Some(x)).map_or(0, |k| k.tab), _ => bail!("TABLEOF espera')
r(I,'("TimeUnit", st(txt(g, "unidade")))','("TimeUnit", super::cal::UNIDADES.iter().find(|u| u.0 == txt(g, "unidade")).map_or(V::Null, |u| st(u.1)))')
r(I,'("IsPrimaryColumn", b(pr))','("IsPrimaryColumn", b(pr && txt(g, "unidade") != "relacionadas"))')
for k in ['"VIEW.MEASURES" => m.meds.iter().enumerate()','        "MEASURES" => m.meds.iter().enumerate()','"PERSPECTIVEMEASURES" => for (j, _) in m.meds.iter().enumerate()']: r(I,k,k+'.filter(|x| x.1.extra["kpi_de"].is_null())')
r(Mo,'''    // Colunas e tabelas calculadas podem depender umas das outras''','''    // meta, situação e tendência de um indicador viram medidas próprias
    for x in arr("medidas").iter().flat_map(super::mobj::do_kpi) { m.meds.push(Medida { extra: x.clone(), tabela: txt(&x, "tabela").into(), nome: txt(&x, "nome").into(), formula: txt(&x, "formula").into(), ast: parse(txt(&x, "formula"), Lang::Dax).map_err(|e| format!("{e:#}")), formato: txt(&x, "formato").into(), oculta: x["oculta"] == true, ..Default::default() }) }
    // Colunas e tabelas calculadas podem depender umas das outras''')
r(Mo,'"detalhe": m.extra["detalhe"]}))','"detalhe": m.extra["detalhe"], "kpi": m.extra["kpi"], "kpi_de": m.extra["kpi_de"], "parte": m.extra["parte"]}))')
r(O,'''if x[k].is_string() { t(&mut x[k], None) } } }
    for g''','''if x[k].is_string() { t(&mut x[k], None) } } if x["kpi"].is_object() { for k in ["meta", "situacao", "tendencia"] { if x["kpi"][k].is_string() { t(&mut x["kpi"][k], None) } } } }
    for g''')
r(M,'''    for h in arr(d, "hierarquias") { if igual(txt(h, "tabela"), t) { for n in arr(h, "niveis")''','''    mobj::renomeia(d, "coluna", t, de, para);
    for h in arr(d, "hierarquias") { if igual(txt(h, "tabela"), t) { for n in arr(h, "niveis")''')
r(M,'''    for h in arr(d, "hierarquias") { if igual(txt(h, "tabela"), de) { h["tabela"] = json!(para) } }''','''    for h in arr(d, "hierarquias") { if igual(txt(h, "tabela"), de) { h["tabela"] = json!(para) } } mobj::renomeia(d, "tabela", de, de, para);''')
r(M,'''        if i.is_some() && ant != n { let (de, pa)''','''        if i.is_some() && ant != n { mobj::renomeia(d, "medida", t, ant, n); for r in ["Meta", "Situação", "Tendência"] { let (de, pa) = (format!("[{ant} {r}]"), format!("[{n} {r}]")); objetos::formulas(d, &|f, _| f.replace(&de, &pa)); let (de, pa) = (format!("{ant} {r}"), format!("{n} {r}")); for k in ["paginas", "filtros"] { anda(&mut d[k], &|m| if m.get("medida").and_then(Value::as_str).is_some_and(|x| igual(x, &de)) { m.insert("medida".into(), json!(pa)); }) } } let (de, pa)''')
r(M,'''        Ok(json!({"ok": true}))
    })
}

// ---------- modelo ----------''','''        if t != "consulta" || !n.is_empty() { mobj::tira(d, if t == "consulta" { "tabela" } else { t }, txt(a, "tabela"), n) }
        Ok(json!({"ok": true}))
    })
}

// ---------- modelo ----------''')
r(M,'''cloned().ok_or_else(|| anyhow!("visual não encontrado: {id}"))? };
    confere_visual(&v, &m)?;''','''cloned().ok_or_else(|| anyhow!("visual não encontrado: {id}"))? };
    let mut v = v; if !txt(a, "idioma").is_empty() { mobj::traduz_visual(&d, txt(a, "idioma"), &mut v) }
    confere_visual(&v, &m)?;''')
r(M,'''        ("tmdl_aplicar",''','''        ("calendario_salvar", "Cria, altera, exclui (excluir) ou só confere (so_conferir) um calendário de uma tabela, para as funções de tempo do DAX. Categorias: {unidade, coluna, associadas}; unidades: ano, trimestre, trimestre_do_ano, mes, mes_do_ano, mes_do_trimestre, semana, semana_do_ano, semana_do_trimestre, semana_do_mes, data, dia_do_ano, dia_do_trimestre, dia_do_mes, dia_da_semana, relacionadas", {"relatorio":{"type":"string"},"tabela":{"type":"string"},"nome":{"type":"string"},"nome_antigo":{"type":"string"},"descricao":{"type":"string"},"categorias":{"type":"array","items":{"type":"object"}},"conferir_dados":{"type":"boolean"},"so_conferir":{"type":"boolean"},"excluir":{"type":"boolean"}}, ["relatorio","tabela","nome"], true, mobj::calendario_salvar),
        ("calendario_sugerir", "Sugere as categorias de um calendário pelas colunas da tabela", {"relatorio":{"type":"string"},"tabela":{"type":"string"}}, ["relatorio","tabela"], false, mobj::calendario_sugerir),
        ("perspectiva_salvar", "Cria, altera ou exclui uma perspectiva: a parte do modelo que interessa a um público. tabelas: {Tabela: {tudo: true}} ou {Tabela: {colunas, medidas, hierarquias}}. Não é segurança", {"relatorio":{"type":"string"},"nome":{"type":"string"},"nome_antigo":{"type":"string"},"descricao":{"type":"string"},"tabelas":{"type":"object"},"excluir":{"type":"boolean"}}, ["relatorio","nome"], true, mobj::perspectiva_salvar),
        ("traducao_salvar", "Cria, altera ou exclui um idioma do modelo. nome: código como en-US; traducoes: {tipo: tabela|coluna|medida|hierarquia|modelo, tabela, nome, propriedade: nome|descricao|pasta, valor}; valor vazio apaga", {"relatorio":{"type":"string"},"nome":{"type":"string"},"traducoes":{"type":"array","items":{"type":"object"}},"linguistica":{"type":"string"},"excluir":{"type":"boolean"}}, ["relatorio","nome"], true, mobj::traducao_salvar),
        ("kpi_salvar", "Liga um indicador (KPI) a uma medida, com meta, situação (-1, 0 ou 1) e tendência em DAX; cria as medidas 'Nome Meta', 'Nome Situação' e 'Nome Tendência'. kpi nulo tira", {"relatorio":{"type":"string"},"medida":{"type":"string"},"kpi":{"type":["object","null"],"properties":{"meta":{"type":"string"},"situacao":{"type":"string"},"tendencia":{"type":"string"},"formato_meta":{"type":"string"},"grafico_situacao":{"type":"string"},"grafico_tendencia":{"type":"string"},"descricao":{"type":"string"},"descricao_meta":{"type":"string"},"descricao_situacao":{"type":"string"},"descricao_tendencia":{"type":"string"}}}}, ["relatorio","medida"], true, mobj::kpi_salvar),
        ("tmdl_aplicar",''')
s=open(B+M,encoding='utf8').read(); i=s.index('mod objetos;'); r(M,'mod objetos;','mod objetos;\nmod mobj;')
r(M,'mod provas12;','mod provas12;\n#[cfg(test)]\nmod provas13;')
i=s.index('("consultar_visual"'); trecho=s[i:s.index('\n',i)]; r(M,trecho,trecho.replace('"visual":{"type":"object"},','"visual":{"type":"object"},"idioma":{"type":"string","description":"Código de um idioma do modelo, como en-US, para trocar os nomes dos campos"},',1))
# TMDL
r(TM,'"multipleOrEmptySelectionExpression"];','"multipleOrEmptySelectionExpression", "calendar", "calendarColumnGroup", "perspective", "perspectiveTable", "perspectiveColumn", "perspectiveMeasure", "perspectiveHierarchy", "cultureInfo", "translations", "linguisticMetadata", "kpi"];\nconst SEM_NOME: &[&str] = &["createOrReplace", "calculationGroup", "noSelectionExpression", "multipleOrEmptySelectionExpression", "calendarColumnGroup", "translations", "linguisticMetadata", "kpi"];')
r(TM,'if !["createOrReplace", "calculationGroup", "noSelectionExpression", "multipleOrEmptySelectionExpression"].contains(k)','if !SEM_NOME.contains(k)')
r(TM,'&& pal != "annotation" { return Err','&& pal != "annotation" && d.tipo != "calendarColumnGroup" { return Err')
r(TM,'"modelPermission", "metadataPermission"];','"modelPermission", "metadataPermission", "primaryColumn", "associatedColumn", "includeAll", "caption", "displayFolderCaption", "description", "contentType", "targetExpression", "targetFormatString", "targetDescription", "statusGraphic", "statusExpression", "statusDescription", "trendGraphic", "trendExpression", "trendDescription"];')
r(TM,'s.expr(n + 1, k, txt(x, c)) } } s.l(0, "") }','s.expr(n + 1, k, txt(x, c)) } } if x["kpi"].is_object() { s.l(0, ""); s.l(n + 1, "kpi"); for (k, c, f) in KPI { let v = txt(&x["kpi"], c); if !v.is_empty() { if *f { s.expr(n + 2, k, v) } else { s.p(n + 2, k, v) } } } } s.l(0, "") }')
r(TM,'fn nm(n: &str)','const KPI: &[(&str, &str, bool)] = &[("targetExpression", "meta", true), ("targetFormatString", "formato_meta", false), ("targetDescription", "descricao_meta", false), ("statusGraphic", "grafico_situacao", false), ("statusExpression", "situacao", true), ("statusDescription", "descricao_situacao", false), ("trendGraphic", "grafico_tendencia", false), ("trendExpression", "tendencia", true), ("trendDescription", "descricao_tendencia", false), ("description", "descricao", false)];\nfn unidade_t(u: &str) -> String { dax::cal::UNIDADES.iter().find(|x| x.0 == u).map_or(String::new(), |x| x.1[..1].to_lowercase() + &x.1[1..]) }\nfn nm(n: &str)')
r(TM,'''    if let Some(x) = lista(d, "tabelas").iter().find(|x| igual(txt(x, "nome"), &t.nome)) { s.l(n + 1, &format!("partition''','''    for k in lista(ct, "calendarios") { s.desc(n + 1, txt(k, "descricao")); s.l(n + 1, &format!("calendar {}", nm(txt(k, "nome")))); s.l(0, ""); for g in lista(k, "categorias") { let u = unidade_t(txt(g, "unidade")); let (a, b) = if u.is_empty() { s.l(n + 2, "calendarColumnGroup"); ("column", "column") } else { s.l(n + 2, &format!("calendarColumnGroup = {u}")); ("primaryColumn", "associatedColumn") }; s.p(n + 3, a, &nm(txt(g, "coluna"))); for y in lista(g, "associadas").iter().filter_map(Value::as_str) { s.p(n + 3, b, &nm(y)) } s.l(0, "") } }
    if let Some(x) = lista(d, "tabelas").iter().find(|x| igual(txt(x, "nome"), &t.nome)) { s.l(n + 1, &format!("partition''')
r(TM,'relacoes(s, d); for p in lista(d, "papeis") { papel(s, p) } }','''relacoes(s, d); for p in lista(d, "papeis") { papel(s, p) } for p in lista(d, "perspectivas") { perspectiva(s, p) } for c in lista(d, "culturas") { cultura(s, c) } }
fn perspectiva(s: &mut Sai, p: &Value) { s.desc(1, txt(p, "descricao")); s.l(1, &format!("perspective {}", nm(txt(p, "nome")))); s.l(0, ""); for (t, x) in p["tabelas"].as_object().into_iter().flatten() { s.l(2, &format!("perspectiveTable {}", nm(t))); if x["tudo"] == true { s.l(3, "includeAll") } for (k, o) in [("colunas", "Column"), ("medidas", "Measure"), ("hierarquias", "Hierarchy")] { for y in lista(x, k).iter().filter_map(Value::as_str) { s.l(3, &format!("perspective{o} {}", nm(y))) } } s.l(0, "") } }
fn cultura(s: &mut Sai, c: &Value) {
    s.l(1, &format!("cultureInfo {}", txt(c, "nome"))); s.l(0, ""); let tr = lista(c, "traducoes"); let val = |s: &mut Sai, n: usize, tp: &str, t: &str, nome: &str| for (k, p) in [("caption", "nome"), ("description", "descricao"), ("displayFolder", "pasta")] { for x in tr.iter().filter(|x| txt(x, "tipo") == tp && igual(txt(x, "tabela"), t) && (tp == "modelo" || igual(txt(x, "nome"), nome)) && txt(x, "propriedade") == p) { s.p(n, k, txt(x, "valor")) } };
    if !tr.is_empty() { s.l(2, "translations"); s.l(3, "model Model"); val(s, 4, "modelo", "", ""); let mut ts: Vec<&str> = vec![]; for x in tr { let t = match txt(x, "tipo") { "tabela" => txt(x, "nome"), "modelo" => continue, _ => txt(x, "tabela") }; if !ts.iter().any(|y| igual(y, t)) { ts.push(t) } }
        for t in ts { s.l(0, ""); s.l(4, &format!("table {}", nm(t))); val(s, 5, "tabela", "", t); for (tp, o) in [("coluna", "column"), ("medida", "measure"), ("hierarquia", "hierarchy")] { let mut ns: Vec<&str> = vec![]; for x in tr.iter().filter(|x| txt(x, "tipo") == tp && igual(txt(x, "tabela"), t)) { if !ns.iter().any(|y| igual(y, txt(x, "nome"))) { ns.push(txt(x, "nome")) } } for y in ns { s.l(0, ""); s.l(5, &format!("{o} {}", nm(y))); val(s, 6, tp, t, y) } } } s.l(0, "") }
    if !txt(c, "linguistica").is_empty() { s.l(2, "linguisticMetadata ="); for l in txt(c, "linguistica").lines() { s.l(4, l) } s.l(3, "contentType: json"); s.l(0, "") }
}
fn le_cultura(n: &No) -> Value {
    let mut tr = vec![]; let mut poe = |tp: &str, t: &str, x: &No| for (k, p) in [("caption", "nome"), ("description", "descricao"), ("displayFolder", "pasta")] { if let Some(v) = x.p(k).filter(|v| !v.is_empty()) { tr.push(json!({"tipo": tp, "tabela": t, "nome": if tp == "modelo" { "" } else { &x.nome }, "propriedade": p, "valor": v})) } };
    for m in n.de("translations").flat_map(|t| t.de("model")) { poe("modelo", "", m); for t in m.de("table") { poe("tabela", "", t); for (o, tp) in [("column", "coluna"), ("measure", "medida"), ("hierarchy", "hierarquia")] { for x in t.de(o) { poe(tp, &t.nome, x) } } } }
    json!({"nome": n.nome, "traducoes": tr, "linguistica": n.de("linguisticMetadata").next().and_then(|x| x.expr.clone()).unwrap_or_default()})
}''')
r(TM,'x["oculta"] = json!(n.liga("isHidden")); match i { Some(i) => l[i] = x, None => l.push(x) } Ok(())','x["oculta"] = json!(n.liga("isHidden")); match n.de("kpi").next() { Some(k) => { let mut q = json!({}); for (p, c, _) in KPI { poe(&mut q, c, k.p(p)) } x["kpi"] = q } None => poe(&mut x, "kpi", None) } match i { Some(i) => l[i] = x, None => l.push(x) } Ok(())')
r(TM,'''    for h in n.de("hierarchy") { let nv''','''    let cals = n.de("calendar").map(|k| { let mut cs = vec![]; for g in k.de("calendarColumnGroup") { let nome = |v: &str| le_nome(v).map(|x| x.0).ok_or_else(|| erro(g.linha, "aspas sem fechar")); let u = match &g.expr { None => "relacionadas", Some(e) => dax::cal::UNIDADES.iter().find(|u| u.1.eq_ignore_ascii_case(e.trim())).map(|u| u.0).ok_or_else(|| erro(g.linha, format!("categoria desconhecida: {e}")))? }; let mut c: Vec<String> = vec![]; if u != "relacionadas" { c.push(nome(g.p("primaryColumn").ok_or_else(|| erro(g.linha, "faltou primaryColumn"))?)?) } for (p, v, _) in &g.props { if p.eq_ignore_ascii_case("associatedColumn") || p.eq_ignore_ascii_case("column") { c.push(nome(v)?) } } if c.is_empty() { return Err(erro(g.linha, "a categoria não tem colunas")) } for y in &c { if !n.de("column").any(|z| igual(&z.nome, y)) && m.campo(&t, y).is_err() { return Err(erro(g.linha, format!("a coluna {t}[{y}] não existe"))) } } cs.push(json!({"unidade": u, "coluna": c[0], "associadas": c[1..]})) } Ok(json!({"nome": k.nome, "descricao": k.desc, "categorias": cs})) }).collect::<Result<Vec<Value>>>()?;
    if !n.refe || !cals.is_empty() { let ct = &mut d["config_tabelas"][&t]; if !ct.is_object() { *ct = json!({}) } let l = arr(ct, "calendarios"); if !n.refe { l.clear() } for k in cals { match l.iter().position(|y| igual(txt(y, "nome"), txt(&k, "nome"))) { Some(i) => l[i] = k, None => l.push(k) } } if l.is_empty() { poe(ct, "calendarios", None) } }
    for h in n.de("hierarchy") { let nv''')
r(TM,'''        "model" | "database" => {} t =>''','''        "perspective" => { let mut ts = serde_json::Map::new(); for t in n.de("perspectiveTable") { let g = |k: &str| t.de(k).map(|x| x.nome.clone()).collect::<Vec<_>>(); ts.insert(t.nome.clone(), if t.liga("includeAll") { json!({"tudo": true}) } else { json!({"colunas": g("perspectiveColumn"), "medidas": g("perspectiveMeasure"), "hierarquias": g("perspectiveHierarchy")}) }); if m.tab(&t.nome).is_none() { return Err(erro(t.linha, format!("tabela não encontrada: {}", t.nome))) } } let x = json!({"nome": n.nome, "descricao": n.desc, "tabelas": ts}); let l = arr(d, "perspectivas"); match l.iter().position(|y| igual(txt(y, "nome"), &n.nome)) { Some(i) => l[i] = x, None => l.push(x) } }
        "cultureInfo" => { let x = le_cultura(n); let l = arr(d, "culturas"); match l.iter().position(|y| igual(txt(y, "nome"), &n.nome)) { Some(i) => l[i] = x, None => l.push(x) } }
        "model" | "database" => {} t =>''')
r(TM,'[("funcoes", "funcao"), ("papeis", "papel")]','[("funcoes", "funcao"), ("papeis", "papel"), ("perspectivas", "perspectiva"), ("culturas", "idioma")]')
r('src/bi/mobj.rs','// ---------- calendários ----------','''/// Tira o objeto excluído do modelo dos calendários, perspectivas e traduções.
pub(super) fn tira(d: &mut Value, tipo: &str, t: &str, n: &str) {
    let e = |x: &Value| x.as_str().is_some_and(|x| igual(x, n));
    if tipo == "coluna" { if let Some(ct) = d["config_tabelas"].as_object_mut().and_then(|o| o.iter_mut().find(|x| igual(x.0, t))).map(|x| x.1) { if ct["calendarios"].is_array() { for c in arr(ct, "calendarios") { let l = arr(c, "categorias"); for g in l.iter_mut() { arr(g, "associadas").retain(|x| !e(x)) } l.retain(|g| !e(&g["coluna"])) } arr(ct, "calendarios").retain(|c| lista(c, "categorias").iter().any(|g| txt(g, "unidade") != "relacionadas")) } } }
    for p in arr(d, "perspectivas") { if let Some(o) = p["tabelas"].as_object_mut() { if tipo == "tabela" { o.retain(|k, _| !igual(k, n)) } else { for (k, v) in o.iter_mut() { if tipo == "medida" { arr(v, "medidas").retain(|x| !e(x)) } else if igual(k, t) { arr(v, "colunas").retain(|x| !e(x)) } } } } }
    for c in arr(d, "culturas") { arr(c, "traducoes").retain(|x| !(tipo == "tabela" && igual(txt(x, "tabela"), n) || txt(x, "tipo") == tipo && igual(txt(x, "nome"), n) && (tipo != "coluna" || igual(txt(x, "tabela"), t)))) }
}
// ---------- calendários ----------''')
# tela
r('ui/bi/bi.js',"'explorador', 'medidas_implicitas')","'explorador', 'medidas_implicitas'), G('Modelo semântico', 'calendarios', 'perspectivas', 'traducoes', 'ver_idioma')")
r('ui/bi/bi.js',"R('consultar_visual', { pagina: E.pag, id: v.id, largura","R('consultar_visual', { idioma: E.idioma || undefined, pagina: E.pag, id: v.id, largura")
r('ui/bi/objetos.js',"g('Funções de segurança', t(E.doc.papeis ?? [], n), n))","g('Funções de segurança', t(E.doc.papeis ?? [], n), n), g('Calendários', t(calendarios(), n), x => `${x.nome} (${x.tabela}): ${x.categorias.map(c => UN[c.unidade] ?? c.unidade).join(', ')}`), g('Indicadores (KPI)', t(E.mod.medidas.filter(m => m.kpi), n), n), g('Perspectivas', t(E.doc.perspectivas ?? [], n), x => `${x.nome}: ${Object.keys(x.tabelas ?? {}).join(', ')}`), g('Idiomas', t(E.doc.culturas ?? [], n), x => `${x.nome}: ${pl((x.traducoes ?? []).length, 'tradução')}`))")
r('ui/bi/objetos.js',"import { R, muda, carregar, sugestoes, desenhar, contexto } from './bi.js';","import { R, muda, carregar, sugestoes, desenhar, contexto } from './bi.js';\nimport { calendarios, UN } from './modelagem.js';")
r('ui/bi/bi.js',"export const menuCampo = (c, x, y) => { ctxC = c;","export const menuCampo = (c, x, y) => { const pai = c.medida && E.mod.medidas.find(m => m.nome === c.medida)?.kpi_de; ctxC = pai ? { ...c, medida: pai } : c; if (pai) return so.menu(x, y, ['kpi_medida', 'campo_editar']);")
r('ui/bi/bi.js',"'campo_hierarquia'] : []), 'campo_propriedades'","'campo_hierarquia'] : []), ...(c.medida ? ['kpi_medida'] : []), 'campo_propriedades'")
if ruim: sys.exit('nada gravado')
if '--faz' in sys.argv:
    for p,s in T.items(): open(B+p,'w',encoding='utf8',newline='').write(s)
    print('gravado',len(T))
else: print('conferido')
