# liga modo direto e dual, agregações, relação limitada, filtro de valor, parâmetro por coluna e atualização da página. Rodar depois de p14.
import sys
B='C:/Users/Kaiqu/Desktop/Claude/pessoal/superoffice/crates/power/'; T={}
def r(p,a,b,n=1):
    if p not in T: T[p]=open(B+p,encoding='utf8',newline='').read()
    s=T[p]; nl='\r\n' if '\r\n' in s else '\n'; a=a.replace('\n',nl); b=b.replace('\n',nl)
    if s.count(a)!=n: print('NÃO ACHEI',s.count(a),p,a[:110]); global ruim; ruim=1; return
    T[p]=s.replace(a,b)
ruim=0; Mo='src/bi/modelo.rs'; M='src/bi/mod.rs'; D='src/bi/dax.rs'; J='ui/bi/bi.js'
r(M,'mod incremental;','mod incremental;\npub mod modos;')
r(M,'#[cfg(test)]\nmod provas16;','#[cfg(test)]\nmod provas16;\n#[cfg(test)]\nmod provas17;')
r(D,'#[path = "caminhos.rs"] pub mod caminhos;','#[path = "caminhos.rs"] pub mod caminhos;\n#[path = "agreg.rs"] pub mod agreg;')
R='{"relatorio":{"type":"string"},'
r(M,'''        ("incremental_ver",''','''        ("modo_salvar", "Modo de armazenamento de tabelas: importar (cópia lida na atualização), direto (vai à fonte a cada consulta) ou dual (importada, mas segue a fonte quando o visual também usa tabela direta)", '''+R+'''"tabelas":{"type":"array","items":{"type":"string"}},"modo":{"type":"string","enum":["importar","direto","dual"]}}, ["relatorio","tabelas","modo"], true, modos::modo_salvar),
        ("modelo_opcoes", "Lê ou muda opções do modelo: limite (linhas que uma consulta direta pode trazer) e filtro_valor (automatico, independente ou combinado: se filtros em colunas da mesma tabela valem pelas combinações que existem)", '''+R+'''"limite":{"type":"integer"},"filtro_valor":{"type":"string","enum":["automatico","independente","combinado"]}}, ["relatorio"], true, modos::opcoes),
        ("parametro_coluna", "Liga um parâmetro M a uma coluna: escolher um valor na segmentação muda o parâmetro antes de ir à fonte. A tabela que usa o parâmetro precisa estar no modo direto. parametro vazio desliga. varios: o parâmetro recebe uma lista. tudo: valor que significa todos", '''+R+'''"tabela":{"type":"string"},"coluna":{"type":"string"},"parametro":{"type":"string"},"varios":{"type":"boolean"},"tudo":{}}, ["relatorio","tabela","coluna"], true, modos::parametro_coluna),
        ("agregacoes_salvar", "Faz uma tabela de resumo responder no lugar da detalhada. itens: [{coluna, funcao: agrupar|soma|minimo|maximo|contagem|linhas, de_tabela, de_coluna}]. A detalhada precisa estar no modo direto. excluir desliga", '''+R+'''"tabela":{"type":"string"},"detalhe":{"type":"string"},"precedencia":{"type":"integer"},"itens":{"type":"array","items":{"type":"object"}},"excluir":{"type":"boolean"}}, ["relatorio","tabela"], true, modos::agregacoes_salvar),
        ("agregacoes_auto", "Cria ou refaz sozinho a tabela de resumo de uma tabela direta, a partir dos campos e medidas que os visuais usam", '''+R+'''"tabela":{"type":"string"}}, ["relatorio","tabela"], true, modos::agregacoes_auto),
        ("incremental_ver",''')
# leitura
r(M,'let m = modelo::carregar_como(&d, &c.dir, &a["como"])?; Ok((d, m)) }','modos::prepara(&mut d, a); let m = modelo::carregar_como(&d, &c.dir, &a["como"])?; Ok((d, m)) }')
r(M,'fn consultar_visual(c: &Ctx, a: &Value) -> Result<Value> {\n','''/// Tenta primeiro só com a estrutura da tabela detalhada; se o resumo não bastar, lê tudo e refaz.
fn consultar_visual(c: &Ctx, a: &Value) -> Result<Value> {
    let mut b = a.clone(); b["_casca"] = json!(true); dax::agreg::tocou(); dax::agreg::acertos(); let r = consulta_visual_uma(c, &b); if !dax::agreg::tocou() { if let Ok(mut v) = r { let n = dax::agreg::acertos(); if n > 0 { v["agregacoes"] = json!(n) } return Ok(v) } }
    b["_casca"] = json!(false); let r = consulta_visual_uma(c, &b); dax::agreg::tocou(); dax::agreg::acertos(); r
}
fn consulta_visual_uma(c: &Ctx, a: &Value) -> Result<Value> {
''')
r(M,'let (i, e) = incremental::todas(c, d, &so); inc = i; er.extend(e);','let (i, e) = incremental::todas(c, d, &so); inc = i; er.extend(e); er.extend(modos::renova(d, &c.dir));')
r(M,'"seguranca": a["seguranca"] == true, "ativa": a["ativa"].as_bool().unwrap_or(!outra)});','"seguranca": a["seguranca"] == true, "integridade": a["integridade"] == true, "ativa": a["ativa"].as_bool().unwrap_or(!outra)}); if a["integridade"] == true && [&de.0, &pa.0].iter().all(|t| modos::modo(d, t) == "importar") { bail!("pressupor integridade referencial só vale quando uma das tabelas está no modo direto") } let v = arr(d, "relacoes");')
# modelo
r(Mo,'Vec<Option<u32>>, pub volta: Vec<Option<u32>>,\n}','Vec<Option<u32>>, pub volta: Vec<Option<u32>>,\n    /** Entre fontes diferentes: sem linha em branco e sem RELATED. */ pub limitada: bool, /** A pessoa garante que toda linha tem par. */ pub integra: bool,\n}')
r(Mo,'impl Rel { pub fn nn(&self) -> bool { self.card == "*:*" } }','impl Rel { pub fn nn(&self) -> bool { self.card == "*:*" || self.limitada } pub fn sem_branco(&self) -> bool { self.nn() || self.integra } }')
r(Mo,'seg: r["seguranca"] == true, card, mapa, volta })','seg: r["seguranca"] == true, card, mapa, volta, limitada: super::modos::limitada(doc, &self.tabs[de.0].nome, &self.tabs[para.0].nome), integra: r["integridade"] == true })')
r(Mo,'if r.nn() { continue }','if r.sem_branco() { continue }')
r(Mo,'pub param: bool,','pub param: bool, /** Só a estrutura foi lida; as linhas ficaram na fonte. */ pub casca: bool,')
r(Mo,'param: false, datas: None }','param: false, casca: false, datas: None }')
r(Mo,'pub grupos: Vec<dax::Grupo>, pub erros','pub grupos: Vec<dax::Grupo>, pub agregs: Vec<dax::agreg::Agreg>, pub erros')
r(Mo,'    let mut n = m.clone();\n','    let mut n = m.clone(); n.agregs.clear(); // o resumo não conhece as linhas negadas\n')
r(Mo,'"seguranca": r.seg, "cardinalidade": r.card}','"seguranca": r.seg, "cardinalidade": r.card, "limitada": r.limitada, "integridade": r.integra}')
r(Mo,'    if !doc["privacidade"].is_null() { s += &doc["privacidade"].to_string() }','    if let Some(k) = doc["_raiz"].as_u64().or_else(|| if prof == 0 { super::modos::carimbo(doc, n) } else { None }) { s += &format!("|d{k}") }\n    if !doc["privacidade"].is_null() { s += &doc["privacidade"].to_string() }')
r(Mo,'pub fn avaliar(doc: &Value, n: &str, ate: usize, dir: &Path) -> Result<Arc<Tab>> { avaliar_p(doc, n, ate, dir, 0) }','''pub fn avaliar(doc: &Value, n: &str, ate: usize, dir: &Path) -> Result<Arc<Tab>> {
    // a leitura direta vale para a consulta inteira, com as outras de que ela depende
    if doc["_raiz"].is_null() { if let Some(k) = super::modos::carimbo(doc, n) { let mut d = doc.clone(); d["_raiz"] = json!(k); return avaliar_p(&d, n, ate, dir, 0) } }
    avaliar_p(doc, n, ate, dir, 0)
}''')
r(Mo,'    guardado(&CONSULTAS, 48, k, || {','    let (onde, max) = if doc["_raiz"].is_null() { (&CONSULTAS, 48) } else { (&DIRETAS, 10) };\n    guardado(onde, max, k, || {')
r(Mo,'static MODELOS: Cache<Modelo> = Mutex::new(vec![]);','static MODELOS: Cache<Modelo> = Mutex::new(vec![]);\n/// Leituras diretas giram depressa; separadas, não empurram para fora o que foi importado.\nstatic DIRETAS: Cache<Tab> = Mutex::new(vec![]);\nstatic MODELOS_DIRETOS: Cache<Modelo> = Mutex::new(vec![]);\n/// Colunas e tipos da última leitura inteira de cada tabela direta.\nstatic ESTRUTURA: Mutex<Vec<(u64, Tab)>> = Mutex::new(vec![]);')
r(Mo,'    guardado(&MODELOS, 6, hash(s), || Ok(montar(doc, dir)))','''    s += &doc["_casca"].to_string(); let direto = doc["config_tabelas"].as_object().is_some_and(|o| o.values().any(|x| txt(x, "modo") == "direto"));
    if direto { guardado(&MODELOS_DIRETOS, 4, hash(s), || Ok(montar(doc, dir))) } else { guardado(&MODELOS, 6, hash(s), || Ok(montar(doc, dir))) }''')
r(Mo,'"cultura", "descricao"]','"cultura", "descricao", "direto", "filtro_valor"]',2)
r(Mo,'''        match avaliar(doc, txt(&q, "nome"), usize::MAX, dir) { Ok(t) if t.forma == "funcao" => {} Ok(t) => m.tabs.push(Tabela::de(txt(&q, "nome"), &t)),''','''        let nq = txt(&q, "nome"); let ke = hash(format!("{}{}{}", dir.display(), q["fonte"], q["etapas"]));
        if super::modos::casca(doc, nq) { let e = ESTRUTURA.lock().unwrap_or_else(|e| e.into_inner()); if let Some((_, t)) = e.iter().find(|x| x.0 == ke) { let mut t = Tabela::de(nq, t); t.casca = true; m.tabs.push(t); continue } }
        match avaliar(doc, nq, usize::MAX, dir).and_then(|t| { super::modos::confere(doc, nq, t.rows.len())?; if super::modos::modo(doc, nq) == "direto" { let mut u = Tab::new(t.cols.clone()); u.tipos = t.tipos.iter().enumerate().map(|(i, x)| if x == "qualquer" { tb::tipo_de(&t.rows.iter().map(|r| r[i].clone()).collect::<Vec<_>>()).to_owned() } else { x.clone() }).collect(); let mut e = ESTRUTURA.lock().unwrap_or_else(|e| e.into_inner()); e.retain(|x| x.0 != ke); if e.len() > 40 { e.remove(0); } e.push((ke, u)); } Ok(t) }) { Ok(t) if t.forma == "funcao" => {} Ok(t) => m.tabs.push(Tabela::de(nq, &t)),''')
r(Mo,'    er.extend(ult); er.extend(rel_er);\n','''    er.extend(ult); er.extend(rel_er);
    let (g, e) = super::modos::agregs(doc, &m); er.extend(e); m.agregs = g;
    // sem as linhas do detalhe, a chave do resumo diz se a dimensão tem linha em branco
    let bs: Vec<usize> = m.agregs.iter().filter(|g| m.tabs[g.det].casca).flat_map(|g| m.rels.iter().filter(|r| r.de.0 == g.det && !r.sem_branco()).filter(|r| g.itens.iter().find(|i| i.fun == dax::agreg::Fun::Grupo && i.org == Some(r.de)).is_some_and(|i| { let d: std::collections::HashSet<&V> = m.tabs[r.para.0].cols[r.para.1].dict.iter().skip(1).collect(); let a = &m.tabs[g.tab]; (0..a.n).any(|l| !d.contains(a.cols[i.col].v(l))) })).map(|r| r.para.0)).collect(); for t in bs { m.tabs[t].branco = true }
''')
r(Mo,'"categoria": c.categoria,','"categoria": c.categoria, "parametro": PARAM,')
s=T[Mo]; T[Mo]=s.replace('"parametro": PARAM','"parametro": self.meta["config"][&t.nome][&c.nome]["parametro"]')
r(Mo,'json!({"nome": t.nome, "linhas": t.n,','json!({"nome": t.nome, "modo": super::modos::modo(&self.meta, &t.nome), "resumo_de": self.agregs.iter().find(|a| a.tab == i).map(|a| self.tabs[a.det].nome.clone()), "linhas": t.n,')
r('src/bi/caminhos.rs',"if rel.nn() { 'M' }","if rel.card == \"*:*\" { 'M' }")
# motor
r(D,'None => ok[0] && !rel.nn() }','None => ok[0] && !rel.sem_branco() }')
r(D,'        let tab = &self.m.tabs[t];\n        let mut fs: Vec<(usize, F)>','        let tab = &self.m.tabs[t]; agreg::marca_toque(tab);\n        let mut fs: Vec<(usize, F)>')
r(D,'let c = self.c_de(a.first(), f)?; let k = self.col(c); let r = self.reais(c.0, &e.cx);\n','let c = self.c_de(a.first(), f)?; if let Some(r) = self.agregado(op, Some(c), c.0, &e.cx) { return r } let k = self.col(c); let r = self.reais(c.0, &e.cx);\n')
r(D,'            "COUNTROWS" => {','            "COUNTROWS" if matches!(a.first(), Some(X::Tab(t)) if self.m.agregs.iter().any(|g| g.det == *t)) => { let Some(X::Tab(t)) = a.first() else { bail!("COUNTROWS espera uma tabela") }; match self.agregado("linhas", None, *t, &e.cx) { Some(r) => r?, None => { let k = self.tam(&*self.t(arg(0)?, e)?); if k == 0 { V::Null } else { V::Num(k as f64) } } } }\n            "COUNTROWS" => {')
r(D,'"DISTINCTCOUNT" | "DISTINCTCOUNTNOBLANK" => { let c = self.c_de(a.first(), f)?;','"DISTINCTCOUNT" | "DISTINCTCOUNTNOBLANK" => { let c = self.c_de(a.first(), f)?; if f == "DISTINCTCOUNT" { if let Some(r) = self.agregado("distintos", Some(c), c.0, &e.cx) { return r.map(Val::S) } }')
r('src/bi/consulta.rs','    Ok((cx, pos))\n}\n/// Filtro por medida','    if txt(&ev.m.meta, "filtro_valor") != "independente" { ev.combina(&mut cx) }\n    Ok((cx, pos))\n}\n/// Filtro por medida')
r('src/bi/consulta.rs','Q::Col(c, op) => { let t = &self.m.tabs[c.0]; let k = &t.cols[c.1]; let r = self.linhas','Q::Col(c, op) => { if let Some(r) = self.agregado(op, Some(*c), c.0, cx) { return r } let t = &self.m.tabs[c.0]; let k = &t.cols[c.1]; let r = self.linhas')
r('src/bi/passos.rs','fn valor_parametro(f: &Value)','pub fn valor_parametro(f: &Value)')
# opções da página
r(J,"import './regional.js';","import './regional.js';\nimport './modos.js';")
r(J,"'incremental', 'regional')","'incremental', 'regional', 'modo_tabela', 'agregacoes', 'parametro_coluna', 'pagina_auto', 'modelo_opcoes')")
r(J,"{ nome: 'ativa', rotulo: 'Relação ativa', tipo: 'check', valor: r?.ativa ?? true }]","{ nome: 'integridade', rotulo: 'Pressupor integridade referencial (toda linha tem par)', tipo: 'check', valor: r?.integridade, se: v => [v.de, v.para].some(i => (E.mod.tabelas.find(t => t.nome === op[+i]?.value.tabela)?.modo ?? 'importar') !== 'importar') }, { nome: 'ativa', rotulo: 'Relação ativa', tipo: 'check', valor: r?.ativa ?? true }]")
r(J,"ativa: x.ativa ? undefined : false })","integridade: !!x.integridade, ativa: x.ativa ? undefined : false })")
if ruim: sys.exit('nada gravado')
if '--faz' in sys.argv:
    for p,s in T.items(): open(B+p,'w',encoding='utf8',newline='').write(s)
    print('gravado',len(T))
else: print('conferido')
