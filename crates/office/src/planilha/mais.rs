//! Operações de dados do segundo lote: ordenar colunas, filtro avançado, coluna calculada, totais por coluna, cenários e tabela de dados.
use super::{avalia::{compara, Crit}, formula::*, livro::*, ops::Ed};
use crate::comum::{b, lista, t};
use anyhow::{anyhow, bail, Result};
use serde_json::{json, Value};
use std::{cmp::Ordering, collections::{BTreeMap, HashSet}, sync::Arc};

/// Desempate de "diferenciar maiúsculas": minúscula vem antes, como no original.
pub fn caixa(a: &V, b: &V) -> Ordering { match (a, b) { (V::T(x), V::T(y)) => x.chars().zip(y.chars()).map(|(p, q)| p.is_uppercase().cmp(&q.is_uppercase())).find(|o| o.is_ne()).unwrap_or(Ordering::Equal), _ => Ordering::Equal } }
const FUNS: [(&str, u32); 9] = [("media", 101), ("contagem", 103), ("contagemNum", 102), ("maximo", 104), ("minimo", 105), ("produto", 106), ("desvpad", 107), ("soma", 109), ("var", 110)];

impl Ed<'_> {
    /// Classifica da esquerda para a direita pelas linhas informadas (número da linha na planilha).
    pub(super) fn ordena_colunas(&mut self, aba: usize, o: &Value) -> Result<Value> {
        let (a, z) = self.rf(o, "ref")?; let (a, z) = self.regiao(aba, a, z); let s = &self.l.abas[aba]; if s.mescl.iter().any(|m| m.0.0 <= z.0 && m.1.0 >= a.0 && m.0.1 <= z.1 && m.1.1 >= a.1) { bail!("desfaça as células mescladas antes de classificar") } if s.tabelas.iter().any(|t| t.a.0 <= z.0 && t.b.0 >= a.0 && t.a.1 <= z.1 && t.b.1 >= a.1) { bail!("não é possível trocar a ordem das colunas de uma tabela") }
        let ini = a.1 + b(o, "cabecalho") as u32; let ks: Vec<(u32, bool)> = lista(&o["chaves"]).iter().map(|k| { let l = k["linha"].as_u64().ok_or_else(|| anyhow!("informe a linha da chave"))? as u32; if l < 1 || l - 1 < a.0 || l - 1 > z.0 { bail!("a linha {l} está fora do intervalo") } Ok((l - 1, b(k, "desc"))) }).collect::<Result<_>>()?; if ks.is_empty() { bail!("informe as chaves") } let ma = b(o, "maiusculas");
        let mut cs: Vec<u32> = (ini..=z.1).collect(); cs.sort_by(|&x, &y| { for (l, d) in &ks { let (p, q) = (s.valor((*l, x)), s.valor((*l, y))); let mut r = compara(&p, &q); if ma && r.is_eq() { r = caixa(&p, &q) } if r.is_ne() { return if *d && p != V::Vazio && q != V::Vazio { r.reverse() } else { r } } } Ordering::Equal });
        let v: Vec<(P, Cel)> = s.faixa((a.0, ini), z).filter(|x| x.1.pai.is_none()).map(|(p, c)| (p, c.clone())).collect(); let coms: Vec<(P, String)> = s.com.iter().filter(|c| c.0.0 >= a.0 && c.0.0 <= z.0 && c.0.1 >= ini && c.0.1 <= z.1).map(|c| (*c.0, c.1.clone())).collect(); self.limpa(aba, (a.0, ini), z); { let s = self.l.ab(aba); for c in &coms { s.com.remove(&c.0); } for (p, _) in &v { s.cel.remove(&(p.1, p.0)); } }
        for (i, de) in cs.iter().enumerate() { let d = ini + i as u32; for (p, x) in v.iter().filter(|x| x.0.1 == *de) { let f = x.f.as_ref().map(|f| { let mut n = (**f).clone(); n.ex.desloca(0, d as i64 - *de as i64); Arc::new(n) }); if x.v != V::Vazio || f.is_some() { self.poe(aba, (p.0, d), x.v.clone(), f) } self.l.ab(aba).mutc((p.0, d)).e = x.e } for c in coms.iter().filter(|c| c.0.1 == *de) { self.l.ab(aba).com.insert((c.0.0, d), c.1.clone()); } } self.l.estrutura(); Ok(json!({"ref":area_txt(a, z),"colunas":cs.len()}))
    }
    /// Filtro avançado: condições na mesma linha valem juntas (E); linhas diferentes são alternativas (OU).
    pub(super) fn filtro_avancado(&mut self, aba: usize, o: &Value) -> Result<Value> {
        let (a, z) = self.rf(o, "ref")?; let (a, z) = self.regiao(aba, a, z); if z.0 <= a.0 { bail!("a lista precisa de cabeçalho e de pelo menos uma linha") } let cab: Vec<String> = (a.1..=z.1).map(|c| self.l.mostra(aba, (a.0, c)).trim().to_lowercase()).collect();
        let mut regras: Vec<Vec<(u32, Crit)>> = vec![]; if !o["criterios"].is_null() { let (p, q) = self.rf(o, "criterios")?; if q.0 <= p.0 { bail!("os critérios precisam do nome da coluna e, embaixo, das condições") } let cs: Vec<Option<u32>> = (p.1..=q.1).map(|c| { let nm = self.l.mostra(aba, (p.0, c)).trim().to_lowercase(); if nm.is_empty() { return Ok(None) } cab.iter().position(|x| *x == nm).map(|i| Some(a.1 + i as u32)).ok_or_else(|| anyhow!("a coluna \"{nm}\" dos critérios não existe na lista")) }).collect::<Result<_>>()?; for l in p.0 + 1..=q.0 { let r: Vec<(u32, Crit)> = cs.iter().enumerate().filter_map(|(i, c)| { let v = self.l.abas[aba].valor((l, p.1 + i as u32)); if v == V::Vazio { return None } let v = match &v { V::T(s) if !s.starts_with(['<', '>', '=']) && !s.contains(['*', '?']) => tx(format!("{s}*")), _ => v }; c.map(|c| (c, Crit::novo(&v))) }).collect(); regras.push(r) } }
        let mut visto = HashSet::new(); let uni = b(o, "unicos"); let fica: Vec<u32> = (a.0 + 1..=z.0).filter(|l| (regras.is_empty() || regras.iter().any(|r| r.iter().all(|(c, k)| k.ok(&self.l.abas[aba].valor((*l, *c)))))) && (!uni || visto.insert((a.1..=z.1).map(|c| self.l.mostra(aba, (*l, c)).to_lowercase()).collect::<Vec<_>>()))).collect();
        if o["para"].is_null() { let s = self.l.ab(aba); if s.filtro.is_some() { bail!("desligue o filtro automático antes") } s.filt = (a.0 + 1..=z.0).filter(|l| !fica.contains(l)).collect(); self.tudo = true } else {
            let (d, _) = self.rf(o, "para")?; if d.0 + fica.len() as u32 >= ML || d.1 + z.1 - a.1 >= MC { bail!("não cabe na planilha") } let fim = (d.0 + fica.len() as u32, d.1 + z.1 - a.1); if d.0 <= z.0 && fim.0 >= a.0 && d.1 <= z.1 && fim.1 >= a.1 { bail!("o destino não pode ficar em cima da lista") } self.livre(aba, d, fim)?; let v: Vec<Vec<Cel>> = std::iter::once(a.0).chain(fica.iter().copied()).map(|l| (a.1..=z.1).map(|c| self.l.abas[aba].get((l, c)).cloned().unwrap_or_default()).collect()).collect();
            for (i, l) in v.into_iter().enumerate() { for (j, c) in l.into_iter().enumerate() { let p = (d.0 + i as u32, d.1 + j as u32); self.poe(aba, p, c.v, None); self.l.ab(aba).mutc(p).e = c.e } }
        } Ok(json!({"linhas":fica.len()}))
    }
    /// Fórmula digitada em uma coluna de tabela ainda vazia se repete na coluna toda.
    pub(super) fn coluna_calculada(&mut self, aba: usize, p: P) -> Result<bool> {
        let Some(t) = self.l.abas[aba].tabelas.iter().find(|t| p.0 > t.a.0 && p.0 <= t.b.0 - t.totais as u32 && p.1 >= t.a.1 && p.1 <= t.b.1).cloned() else { return Ok(false) }; let (i, f) = (t.a.0 + 1, t.b.0 - t.totais as u32); let s = &self.l.abas[aba]; let Some(fm) = s.get(p).and_then(|c| c.f.clone()) else { return Ok(false) }; if i == f || (i..=f).any(|l| l != p.0 && s.get((l, p.1)).is_some_and(|c| c.v != V::Vazio || c.f.is_some())) { return Ok(false) }
        for l in (i..=f).filter(|l| *l != p.0) { let mut n = (*fm).clone(); n.ex.desloca(l as i64 - p.0 as i64, 0); self.poe(aba, (l, p.1), V::Vazio, Some(Arc::new(n))) } Ok(true)
    }
    pub(super) fn total_da_coluna(&mut self, aba: usize, i: usize, o: &Value) -> Result<()> {
        let x = self.l.abas[aba].tabelas[i].clone(); if !x.totais { bail!("ligue a linha de totais primeiro") } let c = self.coluna(aba, &o["coluna"], x.a, x.b)?; let f = t(o, "funcao"); let p = (x.b.0, c); if f == "nenhuma" { self.limpa(aba, p, p); return Ok(()) } let n = FUNS.iter().find(|q| q.0 == f).ok_or_else(|| anyhow!("função desconhecida: {f}"))?.1; self.digita(aba, p, &format!("=SUBTOTAL({n};[{}])", x.cols[(c - x.a.1) as usize]))
    }
    /// Cenários ficam guardados na aba. acao: gravar {nome, ref, valores?}, aplicar, excluir ou resumo {resultado}.
    pub(super) fn cenario(&mut self, aba: usize, o: &Value) -> Result<Value> {
        let mut v = self.l.abas[aba].op.get("cenarios").and_then(Value::as_array).cloned().unwrap_or_default(); let nm = t(o, "nome").trim().to_string(); let ach = v.iter().position(|c| t(c, "nome").to_lowercase() == nm.to_lowercase());
        let r = match t(o, "acao") {
            "gravar" => { if nm.is_empty() { bail!("dê um nome ao cenário") } let (a, z) = self.rf(o, "ref")?; if (z.0 - a.0 + 1) as u64 * (z.1 - a.1 + 1) as u64 > 32 { bail!("um cenário aceita até 32 células") } let mut k = 0; let dados = lista(&o["valores"]); let mut cs = vec![]; for l in a.0..=z.0 { for c in a.1..=z.1 { let s = match dados.get(k) { Some(Value::String(s)) => s.clone(), Some(x) => x.to_string().replace('.', ","), None => { let q = self.l.abas[aba].get((l, c)); if q.is_some_and(|q| q.f.is_some()) { bail!("as células variáveis não podem ter fórmula") } match self.l.abas[aba].valor((l, c)) { V::N(n) => n.to_string().replace('.', ","), _ => self.l.mostra(aba, (l, c)) } } }; k += 1; cs.push(json!([l, c, s])) } } let c = json!({"nome":nm,"cels":cs}); match ach { Some(i) => v[i] = c, None => v.push(c) } json!({"cenarios":v.len()}) }
            "aplicar" => { let i = ach.ok_or_else(|| anyhow!("cenário não encontrado: {nm}"))?; for c in lista(&v[i]["cels"]).to_vec() { let p = (c[0].as_u64().unwrap_or(0) as u32, c[1].as_u64().unwrap_or(0) as u32); self.livre(aba, p, p)?; self.digita(aba, p, c[2].as_str().unwrap_or(""))? } return Ok(Value::Null) }
            "excluir" => { let i = ach.ok_or_else(|| anyhow!("cenário não encontrado: {nm}"))?; v.remove(i); Value::Null }
            x => bail!("ação desconhecida: {x}"),
        }; let s = self.l.ab(aba); if v.is_empty() { s.op.remove("cenarios"); } else { s.op.insert("cenarios".into(), json!(v)); } Ok(r)
    }
    /// Tabela de dados: troca a entrada pelos valores da borda e anota o resultado da fórmula do canto (ou do topo).
    pub(super) fn tabela_dados(&mut self, aba: usize, o: &Value) -> Result<Value> {
        let (a, z) = self.rf(o, "ref")?; if z.0 == a.0 || z.1 == a.1 { bail!("selecione os valores e a fórmula") } if (z.0 - a.0) as u64 * (z.1 - a.1) as u64 > 5000 { bail!("tabela grande demais (limite: 5000 resultados)") } let el = if o["linha"].is_null() { None } else { Some(self.rf(o, "linha")?.0) }; let ec = if o["coluna"].is_null() { None } else { Some(self.rf(o, "coluna")?.0) }; if el.is_none() && ec.is_none() { bail!("informe a célula de entrada da linha ou da coluna") } self.livre(aba, (a.0 + 1, a.1 + 1), z)?;
        let guarda: BTreeMap<P, Cel> = [el, ec].into_iter().flatten().map(|p| (p, self.l.abas[aba].get(p).cloned().unwrap_or_default())).collect(); if guarda.values().any(|c| c.f.is_some()) { bail!("a célula de entrada não pode ter fórmula") } let mut saida = vec![];
        for l in a.0 + 1..=z.0 { for c in a.1 + 1..=z.1 { let mut m = vec![]; if let Some(p) = el { let v = self.l.abas[aba].valor((a.0, c)); m.extend(self.l.poe(aba, p, v, None)) } if let Some(p) = ec { let v = self.l.abas[aba].valor((l, a.1)); m.extend(self.l.poe(aba, p, v, None)) } self.l.recalcula(m); let f = if el.is_some() && ec.is_some() { a } else if el.is_some() { (l, a.1) } else { (a.0, c) }; saida.push(((l, c), self.l.abas[aba].valor(f))) } }
        for (p, c) in guarda { let m = self.l.poe(aba, p, c.v, None); self.l.recalcula(m) } let n = saida.len(); for (p, v) in saida { self.poe(aba, p, v, None) } if !crate::comum::b(o, "_viva") { let nv = json!({"r":jret(a, z),"el":el.map(|p| jret(p, p)),"ec":ec.map(|p| jret(p, p))}); let s = self.l.ab(aba); let mut v = s.op.get("tdados").and_then(Value::as_array).cloned().unwrap_or_default(); v.retain(|q| q["r"] != nv["r"]); v.push(nv); s.op.insert("tdados".into(), json!(v)); } Ok(json!({"resultados":n}))
    }
}
