//! Planos: lê o arquivo do Project 2010 em diante (.mpp), convertendo para o mesmo XML que o Project exporta.
use crate::base::esc;
use alterion_mpp_parser::{Constraint, LinkKind, MppError, Plan};
use anyhow::{anyhow, bail, Result};

pub(crate) fn eh(b: &[u8]) -> bool { b.starts_with(&[0xd0, 0xcf, 0x11, 0xe0]) }
/// O formato é fechado e o arquivo pode vir estragado: uma parada da biblioteca vira um erro comum.
pub(crate) fn em_xml(b: &[u8]) -> Result<String> {
    let p = std::panic::catch_unwind(|| alterion_mpp_parser::read_bytes(b)).map_err(|_| anyhow!("o .mpp está danificado"))?.map_err(|e| match e { MppError::PasswordProtected => anyhow!("o .mpp está protegido por senha; tire a senha no Project e tente de novo"), e => anyhow!("não consegui ler o .mpp ({e}). No Project, use Salvar como e escolha XML") })?;
    if p.tasks.iter().all(|t| t.uid == 0 || t.name.as_deref().unwrap_or("").trim().is_empty()) { bail!("o .mpp não tem tarefas com nome") } Ok(xml(&p))
}
fn xml(p: &Plan) -> String {
    let d = |t: Option<chrono::NaiveDateTime>, k: &str| t.map(|t| format!("<{k}>{}</{k}>", t.format("%Y-%m-%dT%H:%M:%S"))).unwrap_or_default(); let e = |t: &Option<String>| esc(t.as_deref().unwrap_or(""));
    let mut o = format!("<Project xmlns=\"http://schemas.microsoft.com/project\"><Title>{}</Title><MinutesPerDay>{}</MinutesPerDay><Tasks>", e(&p.properties.title), p.properties.minutes_per_day.filter(|m| (30..=1440).contains(m)).unwrap_or(480));
    let ts = p.ordered_tasks(); let nv = |i: usize| ts.get(i).and_then(|t| t.outline_level).unwrap_or(1);
    for (i, t) in ts.iter().enumerate() { let resumo = t.is_summary || nv(i + 1) > nv(i); // a biblioteca não marca os resumos: quem tem tarefa abaixo é um
        o += &format!("<Task><UID>{}</UID><Name>{}</Name><OutlineLevel>{}</OutlineLevel>{}{}{}<Milestone>{}</Milestone><Summary>{}</Summary><PercentComplete>{}</PercentComplete><Notes>{}</Notes>", t.uid, e(&t.name), t.outline_level.unwrap_or(1).max(1), d(t.start, "Start"), d(t.finish, "Finish"), d(t.deadline, "Deadline"), (t.is_milestone && !resumo) as u8, resumo as u8, t.percent_complete.unwrap_or(0).min(100), e(&t.notes));
        if let Some(m) = t.duration_minutes.filter(|m| *m >= 0) { o += &format!("<Duration>PT{}H{}M0S</Duration>", m / 60, m % 60) }
        if t.constraint == Some(Constraint::StartNoEarlierThan) { o += &format!("<ConstraintType>4</ConstraintType>{}", d(t.constraint_date, "ConstraintDate")) }
        for q in &t.predecessors { o += &format!("<PredecessorLink><PredecessorUID>{}</PredecessorUID><Type>{}</Type><LinkLag>{}</LinkLag></PredecessorLink>", q.uid, match q.kind { LinkKind::FinishToFinish => 0, LinkKind::FinishToStart => 1, LinkKind::StartToFinish => 2, LinkKind::StartToStart => 3 }, q.lag_minutes * 10) }
        o += "</Task>"
    }
    o += "</Tasks><Resources>"; for r in p.resources.iter().filter(|r| r.name.is_some()) { o += &format!("<Resource><UID>{}</UID><Name>{}</Name></Resource>", r.uid, e(&r.name)) }
    o += "</Resources><Assignments>"; for b in &p.bookings { o += &format!("<Assignment><TaskUID>{}</TaskUID><ResourceUID>{}</ResourceUID></Assignment>", b.task_uid, b.resource_uid) } o + "</Assignments></Project>"
}

#[cfg(test)]
pub(crate) mod testes {
    use super::*;
    use std::io::Write;
    /// Um .mpp do Project 2016 montado campo a campo: Fase > Comprar (2 dias, 50%, Ana) e Montar (1 dia, depois de Comprar com 1 dia de espera).
    pub(crate) fn amostra() -> Vec<u8> {
        let mut f = cfb::CompoundFile::create(std::io::Cursor::new(vec![])).unwrap(); let r = "/   114";
        let props = |v: &[(u32, Vec<u8>)]| { let mut o = vec![0u8; 16]; o[12] = v.len() as u8; for (k, b) in v { o.extend((b.len() as u32).to_le_bytes()); o.extend(k.to_le_bytes()); o.extend([0; 4]); o.extend(b); if b.len() % 2 == 1 { o.push(0) } } o };
        let mapa = |base: u32, c: &[(u16, u16)]| -> Vec<u8> { c.iter().flat_map(|(campo, em)| { let mut e = vec![0u8; 28]; e[4..6].copy_from_slice(&em.to_le_bytes()); e[12..16].copy_from_slice(&(base | *campo as u32).to_le_bytes()); e }).collect() };
        let mut tab = |nome: &str, linhas: Vec<Vec<u8>>, var: Vec<(u32, u16, &str)>| { let d = format!("{r}/{nome}"); f.create_storage_all(&d).unwrap(); let mut meta = vec![0u8; 16]; meta[8] = linhas.len() as u8; let mut em = 0u32; for l in &linhas { meta.extend([0; 4]); meta.extend(em.to_le_bytes()); em += l.len() as u32 } let (mut vm, mut vd) = (vec![0u8; 32], vec![]); for (id, campo, t) in var { vm.extend((0x0B40_0000 | campo as u32).to_le_bytes()); vm.extend(id.to_le_bytes()); vm.extend((vd.len() as u32).to_le_bytes()); let b: Vec<u8> = t.encode_utf16().chain([0]).flat_map(u16::to_le_bytes).collect(); vd.extend((b.len() as u32).to_le_bytes()); vd.extend(b) } for (n, b) in [("FixedMeta", meta), ("FixedData", linhas.concat()), ("VarMeta", vm), ("Var2Data", vd)] { f.create_stream(format!("{d}/{n}")).unwrap().write_all(&b).unwrap() } };
        let dia = |a: u32, m: u32, d: u32| (chrono::NaiveDate::from_ymd_opt(a as i32, m, d).unwrap() - chrono::NaiveDate::from_ymd_opt(1984, 1, 1).unwrap()).num_days() as u16;
        let tarefa = |id: u32, i: u16, f: u16, min: i32, pct: u16, nv: u16, prazo: u16| { let mut o = [id.to_le_bytes(), id.to_le_bytes()].concat(); for (h, d) in [(4800u16, i), (10200, f)] { o.extend(h.to_le_bytes()); o.extend(d.to_le_bytes()) } o.extend((min * 10).to_le_bytes()); o.extend(pct.to_le_bytes()); o.extend(nv.to_le_bytes()); o.extend(10200u16.to_le_bytes()); o.extend(prazo.to_le_bytes()); o };
        let (a, b, c) = (dia(2030, 1, 7), dia(2030, 1, 8), dia(2030, 1, 10));
        tab("TBkndTask", vec![tarefa(1, a, c, 1920, 0, 1, 0), tarefa(2, a, b, 960, 50, 2, dia(2030, 1, 9)), tarefa(3, c, c, 480, 0, 2, 0)], vec![(1, 6, "Fase & preparo"), (2, 6, "Comprar aço"), (2, 15, "Pedir três orçamentos"), (3, 6, "Montar")]);
        tab("TBkndCons", vec![[1u32, 2, 3].iter().flat_map(|x| x.to_le_bytes()).chain(1u16.to_le_bytes()).chain(4800i32.to_le_bytes()).chain([0; 2]).collect()], vec![]);
        tab("TBkndRsc", vec![[1u32, 1].iter().flat_map(|x| x.to_le_bytes()).collect()], vec![(1, 739, "Ana Souza")]);
        tab("TBkndAssn", vec![[1u32, 1, 2, 1].iter().flat_map(|x| x.to_le_bytes()).collect()], vec![]);
        let campos = props(&[(131_092, mapa(0x0B40_0000, &[(35, 8), (36, 12), (29, 16), (32, 20), (249, 22), (437, 24)])), (131_093, vec![0; 2]), (131_095, mapa(0x0F40_0000, &[(1, 8), (2, 12)]))]);
        let mut co = vec![0u8; 28]; for t in ["Microsoft.Project 16.0", "MSProject.MPP14", "MSProject.Project.9"] { co.extend((t.len() as u32 + 1).to_le_bytes()); co.extend(t.bytes()); co.push(0) }
        for (n, b) in [("/\u{1}CompObj".to_owned(), co), ("/Props114".into(), props(&[])), (format!("{r}/Props"), campos)] { f.create_stream(n).unwrap().write_all(&b).unwrap() }
        f.flush().unwrap(); f.into_inner().into_inner()
    }
    #[test] fn mpp_vira_o_xml_do_project() {
        let x = em_xml(&amostra()).unwrap();
        for t in ["<Name>Fase &amp; preparo</Name><OutlineLevel>1</OutlineLevel>", "<Summary>1</Summary>", "<Name>Comprar aço</Name><OutlineLevel>2</OutlineLevel><Start>2030-01-07T08:00:00</Start><Finish>2030-01-08T17:00:00</Finish><Deadline>2030-01-09T17:00:00</Deadline><Milestone>0</Milestone><Summary>0</Summary><PercentComplete>50</PercentComplete><Notes>Pedir três orçamentos</Notes><Duration>PT16H0M0S</Duration>", "<PredecessorUID>2</PredecessorUID><Type>1</Type><LinkLag>4800</LinkLag>", "<Resource><UID>1</UID><Name>Ana Souza</Name></Resource>", "<Assignment><TaskUID>2</TaskUID><ResourceUID>1</ResourceUID></Assignment>"] { assert!(x.contains(t), "faltou {t}\nem {x}") }
        assert!(em_xml(&[0xd0, 0xcf, 0x11, 0xe0, 1, 2]).is_err()); let mut b = amostra(); for i in (600..b.len()).step_by(97) { b[i] ^= 0x5a } let _ = em_xml(&b);
    }
}
