//! Inteligência de tempo por calendário: categorias ligadas a colunas da tabela, sem supor nada sobre as datas.
//! Serve a calendário fiscal, 4-4-5, 13 meses ou lunar, com dias faltando e contas por semana.
use super::*;
use super::super::consulta::lista;
use crate::txt;
use serde_json::Value;

/// Categorias: as completas identificam o período sozinhas; as parciais precisam das de cima.
pub const UNIDADES: &[(&str, &str, bool)] = &[("ano", "Year", true), ("trimestre", "Quarter", true), ("trimestre_do_ano", "QuarterOfYear", false), ("mes", "Month", true), ("mes_do_ano", "MonthOfYear", false), ("mes_do_trimestre", "MonthOfQuarter", false), ("semana", "Week", true), ("semana_do_ano", "WeekOfYear", false), ("semana_do_trimestre", "WeekOfQuarter", false), ("semana_do_mes", "WeekOfMonth", false), ("data", "Date", true), ("dia_do_ano", "DayOfYear", false), ("dia_do_trimestre", "DayOfQuarter", false), ("dia_do_mes", "DayOfMonth", false), ("dia_da_semana", "DayOfWeek", false)];
const CAMINHOS: &[(&str, &[(&str, &str)])] = &[("ano", &[]), ("trimestre", &[("trimestre_do_ano", "ano")]), ("mes", &[("mes_do_ano", "ano"), ("mes_do_trimestre", "trimestre")]), ("semana", &[("semana_do_ano", "ano"), ("semana_do_trimestre", "trimestre"), ("semana_do_mes", "mes")]), ("data", &[("dia_do_ano", "ano"), ("dia_do_trimestre", "trimestre"), ("dia_do_mes", "mes"), ("dia_da_semana", "semana")])];
pub const NIVEIS: [&str; 5] = ["ano", "trimestre", "mes", "semana", "data"];
/// Calendário já ligado às colunas: (categoria, principal, associadas) e as colunas só relacionadas ao tempo.
#[derive(Debug, Clone)]
pub struct Cal { pub nome: String, pub tab: usize, pub cats: Vec<(String, usize, Vec<usize>)>, pub rel: Vec<usize> }
impl Cal {
    pub fn de(m: &Modelo, tab: usize, c: &Value) -> Cal {
        let t = &m.tabs[tab]; let col = |x: &Value| x.as_str().and_then(|x| t.col(x)); let (mut cats, mut rel) = (vec![], vec![]);
        for g in lista(c, "categorias") { let mut l: Vec<usize> = lista(g, "associadas").iter().filter_map(col).collect(); if txt(g, "unidade") == "relacionadas" { rel.extend(col(&g["coluna"])); rel.append(&mut l) } else if let Some(p) = col(&g["coluna"]) { cats.push((txt(g, "unidade").to_owned(), p, l)) } }
        Cal { nome: txt(c, "nome").into(), tab, cats, rel }
    }
    fn cat(&self, u: &str) -> Option<usize> { self.cats.iter().find(|c| c.0 == u).map(|c| c.1) }
    /// Colunas que identificam o período do nível `u`, da maior para a menor.
    pub fn caminho(&self, u: &str) -> Option<Vec<usize>> { if let Some(c) = self.cat(u) { return Some(vec![c]) } CAMINHOS.iter().find(|x| x.0 == u)?.1.iter().find_map(|(p, cima)| { let c = self.cat(p)?; let mut v = self.caminho(cima)?; v.push(c); Some(v) }) }
    pub fn marcadas(&self) -> Vec<usize> { let mut v: Vec<usize> = self.cats.iter().flat_map(|c| std::iter::once(c.1).chain(c.2.iter().copied())).chain(self.rel.iter().copied()).collect(); v.sort(); v.dedup(); v }
    /// Número do período de cada linha no nível `u`, em ordem; linhas com branco ficam de fora.
    fn ordem(&self, m: &Modelo, u: &str) -> Option<Vec<Option<usize>>> {
        let t = &m.tabs[self.tab]; let cs: Vec<usize> = self.caminho(u)?.into_iter().map(|c| c).collect(); let chave = |l: usize| -> Option<Vec<&V>> { cs.iter().map(|&c| { let v = t.cols[c].v(l); if matches!(v, V::Null) { return None } Some(t.cols[c].ordem.filter(|o| *o < t.cols.len()).map_or(v, |o| t.cols[o].v(l))) }).collect() };
        let cmp = |a: &Vec<&V>, z: &Vec<&V>| a.iter().zip(z).map(|(x, y)| ord(x, y)).find(|o| o.is_ne()).unwrap_or(std::cmp::Ordering::Equal);
        let ks: Vec<Option<Vec<&V>>> = (0..t.n).map(chave).collect(); let mut un: Vec<&Vec<&V>> = ks.iter().flatten().collect(); un.sort_by(|a, z| cmp(a, z)); un.dedup_by(|a, z| cmp(a, z).is_eq()); Some(ks.iter().map(|k| k.as_ref().and_then(|k| un.binary_search_by(|x| cmp(x, k)).ok())).collect())
    }
}
pub fn todos(m: &Modelo) -> Vec<Cal> { m.meta["config_tabelas"].as_object().into_iter().flatten().filter(|x| x.1["calendarios"].is_array()).filter_map(|(t, x)| Some((m.tab(t)?, x))).flat_map(|(t, x)| lista(x, "calendarios").iter().map(move |c| (t, c)).collect::<Vec<_>>()).map(|(t, c)| Cal::de(m, t, c)).collect() }
fn nivel(f: &str) -> &'static str { if f.ends_with("YEAR") || f.ends_with("YTD") { "ano" } else if f.ends_with("QUARTER") || f.ends_with("QTD") { "trimestre" } else if f.ends_with("MONTH") || f.ends_with("MTD") { "mes" } else if f.ends_with("WEEK") || f.ends_with("WTD") { "semana" } else { "data" } }
fn rot(u: &str) -> &'static str { match u { "ano" => "Ano", "trimestre" => "Trimestre", "mes" => "Mês", "semana" => "Semana", _ => "Data" } }

impl Ev<'_> {
    /// O calendário citado como argumento, se for um.
    pub(super) fn calendario(&self, x: Option<&X>) -> Option<Cal> { let X::Id(s) = x? else { return None }; todos(self.m).into_iter().find(|c| igual(&c.nome, s)) }
    /// Tira os filtros das colunas marcadas em qualquer calendário da tabela.
    pub(super) fn limpa_cal(&self, cx: &mut Cx, t: usize) { cx.lin.remove(&t); for c in todos(self.m).iter().filter(|c| c.tab == t) { for k in c.marcadas() { cx.f.remove(&(t, k)); if let Some(o) = self.m.tabs[t].cols[k].ordem { cx.f.remove(&(t, o)); } } } }
    pub(super) fn cal_fn(&self, k: &Cal, f: &str, a: &[X], e: &Env) -> Result<Val> {
        let cx = if e.rc.is_some() { self.transicao(e) } else { (*e.cx).clone() }; let sel = self.reais(k.tab, &cx); let lateral = matches!(f, "DATEADD" | "SAMEPERIODLASTYEAR");
        // as linhas de chegada ignoram o filtro do próprio calendário; deslocar mantém o das colunas só relacionadas
        let base = { let mut c = cx.clone(); let rel: Vec<_> = if lateral { k.rel.iter().filter_map(|r| cx.f.get(&(k.tab, *r)).map(|f| ((k.tab, *r), f.clone()))).collect() } else { vec![] }; self.limpa_cal(&mut c, k.tab); c.f.extend(rel); self.reais(k.tab, &c) };
        let ni = |u: &str| k.ordem(self.m, u).ok_or_else(|| anyhow!("{f}: o calendário '{}' não tem a categoria {} nem as que a formam", k.nome, rot(u)));
        let fim = |ls: Vec<u32>| -> Val { let mut cs: Vec<usize> = k.cats.iter().map(|c| c.1).chain(k.rel.iter().copied()).collect(); let mut v = HashSet::new(); cs.retain(|c| v.insert(*c)); let t = &self.m.tabs[k.tab]; let mut vistos = HashSet::new(); let rows = ls.into_iter().map(|l| cs.iter().map(|c| t.cols[*c].v(l as usize).clone()).collect::<Vec<V>>()).filter(|r| vistos.insert(r.clone())).collect(); Val::T(Rc::new(Tb::Virt { cols: Rc::new(cs.iter().map(|c| self.cr((k.tab, *c))).collect()), rows, tempo: true })) };
        let int = |i: usize| -> Result<i64> { Ok(n(&self.s(a.get(i).ok_or_else(|| anyhow!("{f} espera o número de intervalos"))?, e)?)? as i64) };
        let un = |i: usize| -> Result<&'static str> { match a.get(i) { Some(X::Id(s)) => match &**s { "DAY" => Ok("data"), "WEEK" => Ok("semana"), "MONTH" => Ok("mes"), "QUARTER" => Ok("trimestre"), "YEAR" => Ok("ano"), _ => bail!("{f}: informe DAY, WEEK, MONTH, QUARTER ou YEAR") }, _ => bail!("{f}: informe DAY, WEEK, MONTH, QUARTER ou YEAR") } };
        let quero = |i: usize, l: &[&'static str]| -> Result<&'static str> { match a.get(i) { None => Ok(l[0]), Some(X::Id(s)) => l.iter().find(|x| *x == s).copied().ok_or_else(|| anyhow!("{f}: use {}", l.join(", "))), _ => bail!("{f}: use {}", l.join(", ")) } };
        if sel.is_empty() { return Ok(fim(vec![])) }
        let fino = NIVEIS.iter().rev().find(|u| k.caminho(u).is_some()).ok_or_else(|| anyhow!("o calendário '{}' não tem categoria que identifique um período", k.nome))?; let fo = ni(fino)?;
        let ex = |o: &[Option<usize>], ls: &[u32]| -> Option<(usize, usize)> { let v: Vec<usize> = ls.iter().filter_map(|l| o[*l as usize]).collect(); Some((*v.iter().min()?, *v.iter().max()?)) }; let Some((mi, ma)) = ex(&fo, &sel) else { return Ok(fim(vec![])) };
        let pega = |g: &dyn Fn(usize) -> bool| fim(base.iter().copied().filter(|l| g(*l as usize)).collect());
        // período de nível `o` onde está a linha mais fina `x`
        let em = |o: &[Option<usize>], x: usize| (0..fo.len()).find(|l| fo[*l] == Some(x)).and_then(|l| o[l]);
        Ok(match f {
            "DATESYTD" | "DATESQTD" | "DATESMTD" | "DATESWTD" => { if a.len() > 1 { bail!("{f}: com calendário, o fim do ano vem do próprio calendário") } let o = ni(nivel(f))?; let p = em(&o, ma); pega(&|l| o[l].is_some() && o[l] == p && fo[l] <= Some(ma)) }
            "PARALLELPERIOD" => { let (q, o) = (int(1)?, ni(un(2)?)?); let Some((i, z)) = ex(&o, &sel) else { return Ok(fim(vec![])) }; pega(&|l| o[l].is_some_and(|x| (i as i64 + q..=z as i64 + q).contains(&(x as i64)))) }
            f if f.starts_with("PREVIOUS") => { let o = ni(nivel(f))?; let p = em(&o, mi); pega(&|l| p.is_some_and(|p| p > 0 && o[l] == Some(p - 1))) }
            f if f.starts_with("NEXT") => { let o = ni(nivel(f))?; let p = em(&o, ma); pega(&|l| p.is_some() && o[l] == p.map(|p| p + 1)) }
            "FIRSTDATE" => pega(&|l| fo[l] == Some(mi)), "LASTDATE" => pega(&|l| fo[l] == Some(ma)),
            f if f.starts_with("STARTOF") || f.starts_with("ENDOF") || f.starts_with("#ANTESDE") => { let o = ni(nivel(f))?; let ini = !f.starts_with("ENDOF"); let p = em(&o, if ini { mi } else { ma }); let v = base.iter().map(|l| *l as usize).filter(|l| p.is_some() && o[*l] == p).filter_map(|l| fo[l]); let x = if ini { v.min() } else { v.max() }; let x = if f.starts_with('#') { x.and_then(|x| base.iter().filter_map(|l| fo[*l as usize]).filter(|y| *y < x).max()) } else { x }; pega(&|l| x.is_some() && fo[l] == x) }
            "DATESBETWEEN" => { let c = k.cat("data").ok_or_else(|| anyhow!("{f}: o calendário '{}' não tem a categoria Data", k.nome))?; let g = |i: usize| -> Result<Option<V>> { match a.get(i) { Some(x) => Ok(Some(self.s(x, e)?).filter(|v| !matches!(v, V::Null))), None => Ok(None) } }; let (i, z) = (g(1)?, g(2)?); let t = &self.m.tabs[k.tab]; pega(&|l| { let v = t.cols[c].v(l); !matches!(v, V::Null) && i.as_ref().is_none_or(|i| ord(v, i).is_ge()) && z.as_ref().is_none_or(|z| ord(v, z).is_le()) }) }
            "DATESINPERIOD" => {
                let c = k.cat("data").ok_or_else(|| anyhow!("{f}: o calendário '{}' não tem a categoria Data", k.nome))?; let ini = self.s(a.get(1).ok_or_else(|| anyhow!("DATESINPERIOD(calendário, início, quantidade, intervalo)"))?, e)?; let (q, u, alinha) = (int(2)?, un(3)?, quero(4, &["PRECISE", "ENDALIGNED"])? == "ENDALIGNED"); if matches!(ini, V::Null) || q == 0 { return Ok(fim(vec![])) }
                let d = ni("data")?; let t = &self.m.tabs[k.tab]; let Some(x) = (0..t.n).filter(|l| ord(t.cols[c].v(*l), &ini).is_le()).filter_map(|l| d[l]).max() else { return Ok(fim(vec![])) };
                if u == "data" { let (i, z) = if q > 0 { (x as i64, x as i64 + q - 1) } else { (x as i64 + q + 1, x as i64) }; return Ok(pega(&|l| d[l].is_some_and(|y| (i..=z).contains(&(y as i64))))) }
                let o = ni(u)?; let dias = |p: i64| -> Vec<usize> { let mut v: Vec<usize> = (0..t.n).filter(|l| o[*l].map(|x| x as i64) == Some(p)).filter_map(|l| d[l]).collect(); v.sort(); v.dedup(); v }; let p = (0..t.n).find(|l| d[*l] == Some(x)).and_then(|l| o[l]).unwrap_or(0) as i64; let de = dias(p); let i = de.iter().position(|y| *y == x).unwrap_or(0); let para = dias(p + q);
                // além do que o calendário tem, vai até a ponta
                let alvo = if para.is_empty() { if q > 0 { usize::MAX } else { 0 } } else if alinha && i + 1 == de.len() { para[para.len() - 1] } else { para[i.min(para.len() - 1)] }; let cheio = para.is_empty() && q < 0;
                pega(&|l| d[l].is_some_and(|y| if q > 0 { y >= x && y < alvo } else { y <= x && (y > alvo || cheio) }))
            }
            "DATEADD" | "SAMEPERIODLASTYEAR" => {
                let (q, u) = if lateral && f == "DATEADD" { (int(1)?, un(2)?) } else { (-1, "ano") }; let (es, tr) = if f == "DATEADD" { (quero(3, &["EXTENDING", "PRECISE", "ENDALIGNED"])?, quero(4, &["BLANKS", "ANCHORED"])?) } else { ("EXTENDING", "BLANKS") };
                let o = ni(u)?; let i0 = NIVEIS.iter().position(|x| *x == u).unwrap_or(0); let dentro: HashSet<u32> = sel.iter().copied().collect();
                // maior nível, do pedido para baixo, em que a seleção é feita de períodos inteiros e cada um cabe num só período pedido
                let mut nv = fo.clone(); for x in &NIVEIS[i0..] { let Some(w) = k.ordem(self.m, x) else { continue }; let toc: HashSet<usize> = sel.iter().filter_map(|l| w[*l as usize]).collect(); let inteiro = base.iter().all(|l| !w[*l as usize].is_some_and(|y| toc.contains(&y)) || dentro.contains(l)); let mut dono: HashMap<usize, usize> = HashMap::new(); let cabe = base.iter().all(|l| match (w[*l as usize], o[*l as usize]) { (Some(y), Some(p)) => *dono.entry(y).or_insert(p) == p, _ => true }); if inteiro && cabe { nv = w; break } }
                let mut filhos: BTreeMap<usize, Vec<usize>> = BTreeMap::new(); for l in base.iter() { if let (Some(p), Some(y)) = (o[*l as usize], nv[*l as usize]) { filhos.entry(p).or_default().push(y) } } for v in filhos.values_mut() { v.sort(); v.dedup() }
                let mut tocados: BTreeMap<usize, Vec<usize>> = BTreeMap::new(); for l in sel.iter() { if let (Some(p), Some(y)) = (o[*l as usize], nv[*l as usize]) { tocados.entry(p).or_default().push(y) } } let mut alvo: HashSet<usize> = HashSet::new();
                for (p, mut ys) in tocados { ys.sort(); ys.dedup(); let (Some(de), Ok(d)) = (filhos.get(&p), usize::try_from(p as i64 + q)) else { continue }; let Some(para) = filhos.get(&d) else { continue }; let ult = ys.last() == de.last();
                    if ys.len() == de.len() { alvo.extend(para); continue }
                    for y in &ys { let Ok(i) = de.binary_search(y) else { continue }; if ult && es == "ENDALIGNED" && i + 1 == de.len() { alvo.extend(para.last()); continue } match para.get(i) { Some(z) => { alvo.insert(*z); } None => if tr == "ANCHORED" { alvo.extend(para.last()) } } }
                    if ult && es == "EXTENDING" && para.len() > de.len() { alvo.extend(&para[de.len()..]) } }
                pega(&|l| nv[l].is_some_and(|y| alvo.contains(&y)))
            }
            _ => bail!("{f} não aceita calendário"),
        })
    }
}
/// Confere o calendário. `dados` liga as conferências que leem a tabela inteira.
pub fn valida(m: &Modelo, tab: usize, c: &Value, dados: bool) -> Vec<String> {
    let k = Cal::de(m, tab, c); let t = &m.tabs[tab]; let mut o = vec![]; let nu = |u: &str| UNIDADES.iter().find(|x| x.0 == u);
    for (u, ..) in &k.cats { if nu(u).is_some_and(|x| !x.2) { let nv = CAMINHOS.iter().find(|x| x.1.iter().any(|y| y.0 == u)); if let Some((_, l)) = nv { let cima = l.iter().find(|y| y.0 == u).map_or("", |y| y.1); if k.caminho(cima).is_none() { o.push(format!("{u}: falta a categoria {cima} para saber de qual período se trata")) } } } }
    if !dados { return o } if t.n > 20_000 { o.push("a tabela passa de 20.000 linhas; os dados não são conferidos".into()); return o }
    for (u, p, l) in &k.cats { for c in std::iter::once(p).chain(l) { if t.cols[*c].cod[..t.n].contains(&0) { o.push(format!("{u}: a coluna {} tem valores em branco", t.cols[*c].nome)) } }
        for c in l { let par: HashSet<(u32, u32)> = (0..t.n).map(|r| (t.cols[*p].cod[r], t.cols[*c].cod[r])).collect(); let n1: HashSet<u32> = par.iter().map(|x| x.0).collect(); let n2: HashSet<u32> = par.iter().map(|x| x.1).collect(); if par.len() != n1.len() || par.len() != n2.len() { o.push(format!("{u}: {} e {} não combinam um a um", t.cols[*p].nome, t.cols[*c].nome)) } } }
    let os: Vec<(&str, Vec<Option<usize>>)> = NIVEIS.iter().filter_map(|u| Some((*u, k.ordem(m, u)?))).collect();
    for (i, (a, x)) in os.iter().enumerate() { for (z, y) in &os[i + 1..] { if *z == "semana" { continue } let mut d: HashMap<usize, usize> = HashMap::new(); if (0..t.n).any(|l| matches!((x[l], y[l]), (Some(p), Some(q)) if *d.entry(q).or_insert(p) != p)) { o.push(format!("um mesmo valor de {z} aparece em mais de um valor de {a}")) } } }
    // categoria completa e as parciais do mesmo nível precisam contar os mesmos períodos
    for (u, l) in CAMINHOS { let Some(c) = k.cat(u) else { continue }; for (p, cima) in *l { if let (Some(pc), Some(mut v)) = (k.cat(p), k.caminho(cima)) { v.push(pc); let par: HashSet<(u32, Vec<u32>)> = (0..t.n).map(|r| (t.cols[c].cod[r], v.iter().map(|x| t.cols[*x].cod[r]).collect())).collect(); let a: HashSet<&u32> = par.iter().map(|x| &x.0).collect(); let z: HashSet<&Vec<u32>> = par.iter().map(|x| &x.1).collect(); if a.len() != par.len() || z.len() != par.len() { o.push(format!("{u} e {p} com {cima} não contam os mesmos períodos")) } } } }
    o
}
