//! Duas janelas no mesmo arquivo: junta o que outra pessoa gravou com o que está aberto aqui.
//! A base guarda a última versão gravada de dois jeitos: os bytes (comparados com o arquivo de agora, que também foi relido)
//! e a pasta em memória (comparada com a daqui). Assim uma diferença só de escrita do arquivo não vira edição de ninguém.
use super::formula::{Id, P, V}; use super::livro::{Aba, Cel, Livro}; use super::*;
use std::collections::{BTreeMap, BTreeSet, HashMap}; use std::sync::{Arc, Mutex, MutexGuard, OnceLock};

pub struct Base { bytes: Vec<u8>, mem: Livro }
#[derive(Default)] struct Bases { espera: HashMap<String, Base>, vale: HashMap<String, Base> }
fn bases() -> MutexGuard<'static, Bases> { static B: OnceLock<Mutex<Bases>> = OnceLock::new(); B.get_or_init(Default::default).lock().unwrap_or_else(|e| e.into_inner()) }
/// O arquivo acabou de ser lido ou montado: vira base só depois que a tela confirmar que é isso que está no disco.
pub fn espera(id: &str, bytes: &[u8], l: &Livro) { let mut b = bases(); b.espera.remove(id); if l.trancado.is_some() || !l.senha.is_empty() || bytes.len() > 40 << 20 { b.vale.remove(id); return } b.espera.insert(id.into(), Base { bytes: bytes.to_vec(), mem: l.copia_leve() }); }
pub fn confirma(id: &str, disco: &[u8]) -> bool { let mut b = bases(); match b.espera.remove(id) { Some(x) if x.bytes == disco => { b.vale.insert(id.into(), x); true } _ => false } }
pub fn esquece(vivas: impl Fn(&str) -> bool) { let mut b = bases(); b.espera.retain(|k, _| vivas(k)); b.vale.retain(|k, _| vivas(k)); }

type R<T> = std::result::Result<T, String>;
/// Leva para `eu` e `bm` o que mudou de `bb` para `fo`; se eu também mudei a mesma chave para outra coisa, é choque.
fn mapa<K: Ord + Clone, X: Clone + PartialEq>(bb: &BTreeMap<K, X>, fo: &BTreeMap<K, X>, bm: &mut BTreeMap<K, X>, eu: &mut BTreeMap<K, X>, que: &str) -> R<()> {
    let ks: BTreeSet<K> = bb.keys().chain(fo.keys()).filter(|k| bb.get(*k) != fo.get(*k)).cloned().collect();
    for k in ks { let n = fo.get(&k).cloned(); if bm.get(&k) != eu.get(&k) && eu.get(&k) != n.as_ref() { return Err(que.into()) } for m in [&mut *bm, &mut *eu] { match &n { Some(v) => { m.insert(k.clone(), v.clone()); } None => { m.remove(&k); } } } } Ok(())
}
fn conj<K: Ord + Clone>(bb: &BTreeSet<K>, fo: &BTreeSet<K>, bm: &mut BTreeSet<K>, eu: &mut BTreeSet<K>, que: &str) -> R<()> { let m = |s: &BTreeSet<K>| s.iter().map(|k| (k.clone(), ())).collect::<BTreeMap<_, _>>(); let (mut a, mut b) = (m(bm), m(eu)); mapa(&m(bb), &m(fo), &mut a, &mut b, que)?; *bm = a.into_keys().collect(); *eu = b.into_keys().collect(); Ok(()) }
/// Campo inteiro: quem mudou sozinho ganha.
fn campo<X: Clone>(bb: &X, fo: &X, bm: &mut X, eu: &mut X, ig: impl Fn(&X, &X) -> bool, que: &str) -> R<()> { if ig(bb, fo) { return Ok(()) } if !ig(bm, eu) && !ig(eu, fo) { return Err(que.into()) } *bm = fo.clone(); *eu = fo.clone(); Ok(()) }
/// Lista em ordem: quem mudou sozinho ganha; se os dois só acrescentaram, ficam os dois acréscimos (com número novo quando têm "id").
fn fila(bb: &[Value], fo: &[Value], bm: &mut Vec<Value>, eu: &mut Vec<Value>, que: &str) -> R<()> {
    if bb == fo { return Ok(()) } if bm == eu || eu.as_slice() == fo { *bm = fo.to_vec(); *eu = fo.to_vec(); return Ok(()) }
    if !fo.starts_with(bb) || !eu.starts_with(bm) { return Err(que.into()) }
    let mut id = eu.iter().chain(bm.iter()).filter_map(|o| o["id"].as_u64()).max().unwrap_or(0); let novos: Vec<Value> = fo[bb.len()..].iter().cloned().map(|mut o| { if o["id"].is_u64() { id += 1; o["id"] = json!(id) } o }).collect();
    bm.extend(novos.iter().cloned()); eu.extend(novos); Ok(())
}
fn objeto(v: &Value) -> BTreeMap<String, Value> { v.as_object().map(|o| o.iter().map(|(k, v)| (k.clone(), v.clone())).collect()).unwrap_or_default() }

/// O que a pessoa pôs na célula, sem o resultado do cálculo. Célula preenchida pelo derrame de outra não conta.
fn conteudo(c: Option<&Cel>) -> String {
    let Some(c) = c.filter(|c| c.pai.is_none()) else { return String::new() }; let r = c.r.as_ref().map_or(String::new(), |r| json!(r.as_ref()).to_string());
    match &c.f { Some(f) => format!("={}|{}|{:?}|{r}", f.ex.txt(Id::En), f.imp, f.mat), None => match &c.v { V::Vazio => String::new(), V::N(n) => format!("n{}", n.to_bits()), V::T(t) => format!("t{t}|{r}"), V::B(b) => format!("b{b}"), v => format!("{v:?}") } }
}
fn est_num(a: &Aba, p: P) -> u32 { a.get(p).map(|c| c.e).or_else(|| a.est_l.get(&p.0).copied()).or_else(|| a.est_c.get(&p.1).copied()).unwrap_or(0) }
fn est<'a>(l: &'a Livro, a: &Aba, p: P) -> &'a Value { &l.estilos[est_num(a, p) as usize] }
fn nomes(l: &Livro) -> Vec<String> { l.abas.iter().map(|a| a.nome.to_lowercase()).collect() }

/// Junta sobre cópias; só devolve as novas (daqui e da base em memória) se nada chocou.
fn junta(bb: &Livro, fo: &Livro, bm0: &Livro, eu0: &Livro) -> R<(Livro, Livro)> {
    let (mut bm, mut eu) = (bm0.copia_leve(), eu0.copia_leve()); let nb = nomes(bb); let da_base = |l: &Livro| nomes(l).into_iter().filter(|n| nb.contains(n)).collect::<Vec<_>>();
    if nomes(bm0) != nb || da_base(fo) != nb || da_base(eu0) != nb { return Err("as planilhas da pasta".into()) }
    for (ib, b) in bb.abas.iter().enumerate() {
        let ach = |l: &Livro| l.idx(&b.nome).ok_or_else(|| b.nome.clone()); let (fi, mi, ei) = (ach(fo)?, ach(&bm)?, ach(&eu)?); let f = fo.abas[fi].clone(); let onde = |q: &str| format!("{} em {}", q, b.nome); let _ = ib;
        // células
        let ks: BTreeSet<P> = b.cel.keys().chain(f.cel.keys()).copied().collect();
        for k in ks {
            let p = (k.1, k.0); let (cb, cf) = (b.get(p), f.get(p)); let (tb, tf) = (conteudo(cb), conteudo(cf)); let (sb, sf) = (est(bb, b, p), est(fo, &f, p)); let (mc, ms) = (tb != tf, sb != sf); if !mc && !ms { continue }
            let (am, ae) = (bm.abas[mi].clone(), eu.abas[ei].clone()); let em = || format!("{}!{}", b.nome, a1(p));
            if mc { let te = conteudo(ae.get(p)); if te != conteudo(am.get(p)) && te != tf { return Err(em()) } }
            if ms { let se = est(&eu, &ae, p); if se != est(&bm, &am, p) && se != sf { return Err(em()) } }
            drop((am, ae)); let sf = sf.clone();
            for (l, i) in [(&mut bm, mi), (&mut eu, ei)] {
                if mc { let c = cf.filter(|c| c.pai.is_none()); l.poe(i, p, c.map_or(V::Vazio, |c| c.v.clone()), c.and_then(|c| c.f.clone())); let r = c.and_then(|c| c.r.clone()); if r.is_some() || l.abas[i].get(p).is_some_and(|c| c.r.is_some()) { l.ab(i).mutc(p).r = r } }
                if ms { let e = l.estilo(sf.clone()); l.ab(i).mutc(p).e = e }
            }
        }
        // estilos de linha e de coluna: o número só vale dentro de cada pasta
        for col in [false, true] {
            let v = |l: &Livro, a: &Aba| -> BTreeMap<u32, Value> { (if col { &a.est_c } else { &a.est_l }).iter().map(|(k, e)| (*k, l.estilos[*e as usize].clone())).collect() };
            let (mut m, mut e) = (v(&bm, &bm.abas[mi]), v(&eu, &eu.abas[ei])); let (vb, vf) = (v(bb, b), v(fo, &f)); if vb == vf { continue } mapa(&vb, &vf, &mut m, &mut e, &onde("o formato de linhas ou colunas"))?;
            for (l, i, x) in [(&mut bm, mi, m), (&mut eu, ei, e)] { let n: BTreeMap<u32, u32> = x.into_iter().map(|(k, v)| (k, l.estilo(v))).collect(); let a = l.ab(i); if col { a.est_c = n } else { a.est_l = n } }
        }
        let (m, e) = (bm.ab(mi), eu.ab(ei));
        mapa(&b.larg, &f.larg, &mut m.larg, &mut e.larg, &onde("a largura das colunas"))?; mapa(&b.alt, &f.alt, &mut m.alt, &mut e.alt, &onde("a altura das linhas"))?;
        mapa(&b.nv_l, &f.nv_l, &mut m.nv_l, &mut e.nv_l, &onde("os níveis"))?; mapa(&b.nv_c, &f.nv_c, &mut m.nv_c, &mut e.nv_c, &onde("os níveis"))?;
        mapa(&b.com, &f.com, &mut m.com, &mut e.com, &onde("as anotações"))?; mapa(&b.link, &f.link, &mut m.link, &mut e.link, &onde("os links"))?;
        conj(&b.oc_l, &f.oc_l, &mut m.oc_l, &mut e.oc_l, &onde("as linhas ocultas"))?; conj(&b.oc_c, &f.oc_c, &mut m.oc_c, &mut e.oc_c, &onde("as colunas ocultas"))?;
        campo(&(b.filt.clone(), b.filtro.clone()), &(f.filt.clone(), f.filtro.clone()), &mut (m.filt.clone(), m.filtro.clone()), &mut (e.filt.clone(), e.filtro.clone()), |a, b| a == b, &onde("o filtro"))?; if (&b.filt, &b.filtro) != (&f.filt, &f.filtro) { for a in [&mut *m, &mut *e] { a.filt = f.filt.clone(); a.filtro = f.filtro.clone() } }
        campo(&b.mescl, &f.mescl, &mut m.mescl, &mut e.mescl, |a, b| a == b, &onde("as células mescladas"))?; campo(&b.cong, &f.cong, &mut m.cong, &mut e.cong, |a, b| a == b, &onde("os painéis congelados"))?;
        campo(&b.tabelas, &f.tabelas, &mut m.tabelas, &mut e.tabelas, |a, b| format!("{a:?}") == format!("{b:?}"), &onde("as tabelas"))?;
        for (q, x, y, z, w) in [("a formatação condicional", &b.cf, &f.cf, &mut m.cf, &mut e.cf), ("a validação", &b.val, &f.val, &mut m.val, &mut e.val), ("os objetos", &b.obj, &f.obj, &mut m.obj, &mut e.obj), ("os minigráficos", &b.mini, &f.mini, &mut m.mini, &mut e.mini), ("as tabelas dinâmicas", &b.din, &f.din, &mut m.din, &mut e.din)] { fila(x, y, z, w, &onde(q))? }
        let v = |a: &Aba| objeto(&Value::Object(a.op.clone())); let (mut x, mut y) = (v(m), v(e)); mapa(&v(b), &v(&f), &mut x, &mut y, &onde("as opções da planilha"))?; m.op = x.into_iter().collect(); e.op = y.into_iter().collect();
    }
    // planilhas novas de lá entram no fim
    for a in fo.abas.iter().filter(|a| !nb.contains(&a.nome.to_lowercase())) {
        if eu.idx(&a.nome).is_some() { return Err(format!("a planilha {}", a.nome)) }
        for l in [&mut bm, &mut eu] { let mut n = (**a).clone(); let mut t = |e: &mut u32| *e = l.estilo(fo.estilos[*e as usize].clone()); n.cel.values_mut().for_each(|c| t(&mut c.e)); n.est_l.values_mut().for_each(&mut t); n.est_c.values_mut().for_each(&mut t); l.abas.push(Arc::new(n)); }
    }
    // nomes, opções da pasta e tema
    let mut ks: Vec<String> = bb.nomes.keys().chain(fo.nomes.keys()).cloned().collect(); ks.sort(); ks.dedup();
    for k in ks { let d = |l: &Livro| l.nomes.get(&k).map(|n| format!("{n:?}")); let nv = d(fo); if d(bb) == nv { continue } if d(&bm) != d(&eu) && d(&eu) != nv { return Err(format!("o nome {k}")) } for l in [&mut bm, &mut eu] { match fo.nomes.get(&k) { Some(n) => { l.nomes.insert(k.clone(), n.clone()); } None => { l.nomes.remove(&k); } } } }
    let (mut x, mut y) = (objeto(&bm.cfg), objeto(&eu.cfg)); mapa(&objeto(&bb.cfg), &objeto(&fo.cfg), &mut x, &mut y, "as opções da pasta")?; bm.cfg = json!(x); eu.cfg = json!(y);
    campo(&bb.tema, &fo.tema, &mut bm.tema, &mut eu.tema, |a, b| a == b, "o tema")?; Ok((bm, eu))
}
/// Junta na sessão. Err = os dois mexeram na mesma coisa (diz qual) e nada foi trocado aqui.
pub fn na_sessao(id: &str, eu: &mut Livro, disco: &[u8]) -> R<()> {
    let b = bases().vale.remove(id).ok_or("não há versão anterior para comparar")?; let r = (|| { let bb = super::le::ler(&b.bytes).map_err(|e| e.to_string())?.0; let fo = super::le::ler(disco).map_err(|e| e.to_string())?.0; if fo.trancado.is_some() { return Err("a senha do arquivo".to_string()) } junta(&bb, &fo, &b.mem, eu) })();
    match r { Err(e) => { bases().vale.insert(id.into(), b); Err(e) } Ok((bm, n)) => { eu.abas = n.abas; eu.nomes = n.nomes; eu.estilos = n.estilos; eu.cfg = n.cfg; eu.tema = n.tema; eu.limpa_hist(); eu.rev += 1; if eu.manual { eu.estrutura() } else { eu.tudo() } bases().vale.insert(id.into(), Base { bytes: disco.to_vec(), mem: bm }); Ok(()) } }
}

#[cfg(test)] mod testes {
    use super::*;
    fn l(c: &[(&str, &str)]) -> Livro { let mut l = Livro::novo(); poe(&mut l, c); l }
    fn poe(l: &mut Livro, c: &[(&str, &str)]) { for (r, t) in c { let (v, f, _) = l.entrada(t, false).unwrap(); let p = le_ref(r).unwrap().a; l.poe(0, p, v, f); } l.tudo(); }
    fn val(l: &Livro, r: &str) -> V { l.abas[0].valor(le_ref(r).unwrap().a) }
    fn rele(l: &Livro) -> Vec<u8> { super::super::grava::gravar(l).unwrap() }
    fn caso(id: &str, eu: &[(&str, &str)], la: &[(&str, &str)]) -> (Livro, R<()>) { let mut a = l(&[("A1", "1"), ("A2", "2"), ("A3", "=SOMA(A1:A2)")]); let d = rele(&a); espera(id, &d, &a); assert!(confirma(id, &d)); let mut b = super::super::le::ler(&d).unwrap().0; poe(&mut a, eu); poe(&mut b, la); let r = na_sessao(id, &mut a, &rele(&b)); (a, r) }
    #[test] fn junta_celulas_diferentes() { let (a, r) = caso("t1", &[("A1", "10")], &[("A2", "20"), ("C5", "oi")]); r.unwrap(); assert_eq!(val(&a, "A3"), V::N(30.)); assert_eq!(val(&a, "C5"), V::T("oi".into())); }
    #[test] fn choque_nao_mexe() { let (a, r) = caso("t2", &[("A1", "10")], &[("A1", "11"), ("A2", "9")]); assert!(r.unwrap_err().contains("A1")); assert_eq!(val(&a, "A1"), V::N(10.)); assert_eq!(val(&a, "A2"), V::N(2.)); }
    #[test] fn apagar_e_igual() { let (a, r) = caso("t3", &[("A1", "7")], &[("A1", "7"), ("A2", "")]); r.unwrap(); assert_eq!(val(&a, "A2"), V::Vazio); assert_eq!(val(&a, "A3"), V::N(7.)); }
    #[test] fn sem_confirmar_nao_junta() { let mut a = l(&[("A1", "1")]); let d = rele(&a); espera("t4", &d, &a); assert!(!confirma("t4", b"outro")); assert!(na_sessao("t4", &mut a, &d).is_err()); }
}
