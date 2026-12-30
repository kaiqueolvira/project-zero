# Bloco 4: o que a reauditoria ainda achou parcial em fórmulas e controles. Aplicado uma vez à cópia de trabalho.
import sys
W='target/apcopia/crates/power/'
def ed(p, trocas):
    s=open(W+p,encoding='utf8',newline='').read()
    for a,b in trocas:
        assert s.count(a)==1,(p,s.count(a),a[:90]); s=s.replace(a,b)
    open(W+p,'w',encoding='utf8',newline='').write(s)
ed('src/apps/motor.rs',[
 ('("tabela", "Selected") => match','("tabela", "AllItemsLoaded") => { let m = self.est(k, "_max").and_then(|x| x.num().ok()).unwrap_or(200.0); b(self.prop(i, "Pagination")?.txt() != "None" || self.itens(i)?.len() as f64 <= m) } ("tabela", "Selected") => match'),
 ('        let mut v: Vec<(usize, X)> = l.iter().cloned().enumerate().filter(','        // sem DelegateSearch, a busca só olha as linhas já carregadas\n        let ate = if !bs.is_empty() && self.prop(i, "Pagination")?.txt() == "None" && !self.prop(i, "DelegateSearch")?.bool()? { self.est(&k, "_max").and_then(|x| x.num().ok()).unwrap_or(200.0) as usize } else { usize::MAX };\n        let mut v: Vec<(usize, X)> = l.iter().take(ate).cloned().enumerate().filter('),
 ('if sf.is_empty() && !vf.is_empty() { sf.push(vf) }','if sf.is_empty() && !vf.is_empty() { sf.push(vf) } if let Some(q) = p.get("NumberOfSeries").and_then(Value::as_f64).filter(|q| *q >= 1.0) { sf.truncate(q as usize) }'),
 ('"Select" => { let i = self.ctrl_arg(a.first(), e, f)?;','"Select" => { let i = self.ctrl_arg(a.first(), e, f)?; { let c = &self.app.ctrls[i]; if c.tela != self.tela && !c.nome.contains(\'\\u{1}\') && self.app.telas.get(c.tela).is_some() && self.atual.is_none_or(|q| self.app.ctrls[q].tela == self.tela) { bail!("Select só alcança controles da mesma tela: {} está em {}", c.nome, self.app.telas[c.tela].nome) } }'),
 ("        if let Some(x) = self.fonte(k)? { return Ok(Some(x)) }\n        // variável","        if let Some(x) = self.fonte(k)? { return Ok(Some(x)) } if let Some(x) = self.escolhas_de(k)? { return Ok(Some(x)) }\n        // variável"),
 ("    fn membro(&mut self, c: &str, p: &str) -> Result<X> {","""    /// 'Coluna (Tabela)': as opções da coluna, para comparar pelo nome delas; em sim ou não, os dois rótulos.
    fn escolhas_de(&mut self, k: &str) -> Result<Option<X>> {
        let Some((c, tb)) = k.strip_suffix(')').and_then(|x| x.rsplit_once(" (")) else { return Ok(None) }; let Some(d) = self.def_fonte(tb)? else { return Ok(None) }; let Ok(c) = coluna(&d, c) else { return Ok(None) }; let c = c.clone();
        Ok(match txt(&c, "tipo") {
            "logico" => { let r = |k: &str, p: &str| Arc::from(Some(txt(&c, k)).filter(|x| !x.is_empty()).unwrap_or(p)); Some(X::Rec(Arc::new([(r("sim", "Sim"), b(true)), (r("nao", "Não"), b(false))].into_iter().collect()))) }
            "escolha" | "multipla" => Some(X::Rec(Arc::new(self.bd()?.opcoes(&c)?.iter().map(|o| { let q = o.as_str().map(str::to_owned).unwrap_or_else(|| txt(o, "rotulo").to_owned()); (Arc::from(q.as_str()), t(&q)) }).collect()))),
            _ => None,
        })
    }
    fn membro(&mut self, c: &str, p: &str) -> Result<X> {"""),
])
s=open(W+'src/apps/catalogo.txt',encoding='utf8',newline='').read()
for a,b in [('|AllItemsLoaded:out=true|','|AllItemsLoaded:out=|'),('|SeriesFields:tab=|','|SeriesFields:tab=|NumberOfSeries:num=0|'),('|Report:txt=""|Page:txt=""|Tile:txt=""|','|Report:txt=""|Page:txt=""|Tile:txt=""|Workspace:txt=""|Dashboard:txt=""|TileUrl:txt=""|')]:
    assert s.count(a)==1,(s.count(a),a); s=s.replace(a,b)
open(W+'src/apps/catalogo.txt','w',encoding='utf8',newline='').write(s)
ed('ui/apps/apps.js',[("'ImagePosition.Stretch', 'ImagePosition.Center'","'ImagePosition.Stretch', 'ImagePosition.Tile', 'ImagePosition.Center'")])
ed('ui/apps/mapa.js',[
 ("export const blocopainel = x => {\n  const { p, nd,","""/** TileUrl: Relatório/Página/Bloco, com ?$filter=Tabela/Coluna eq 'valor' no fim, se houver. */
const doEndereco = p => { const r = { ...p, Report: p.Report || p.Dashboard }; if (p.TileUrl) { const [c, f] = p.TileUrl.split('?'), [a, b, d] = c.split('/').map(q => { try { return decodeURIComponent(q); } catch { return q; } }); r.Report = a; r.Page = b ?? ''; r.Tile = d ?? ''; if (f) { let q = f; try { q = decodeURIComponent(f); } catch { /* endereço escrito à mão */ } r.Filter = q; } } return r; };
export const blocopainel = x => {
  const p = doEndereco(x.p), { nd,"""),
 ("if (!p.Report) return sem(","if (p.Workspace && !/^(este computador|meu espaço de trabalho|my workspace)$/i.test(p.Workspace.trim())) return sem(`O espaço de trabalho “${p.Workspace}” não existe: aqui os painéis ficam em Este computador`); if (!p.Report) return sem("),
])
ed('ui/apps/mesa.js',[
 ("virgula = () => localStorage.getItem(LV) === 'virgula';","idiomaComVirgula = () => (1.5).toLocaleString(navigator.language).includes(','), virgula = () => { const q = localStorage.getItem(LV); return q === 'virgula' || q === 'auto' && idiomaComVirgula(); };"),
 ("{ ...on, checked: virgula });","{ ...on, checked: virgula }); cmd('f_separador_auto', 'Separadores pelo idioma de quem edita', 'local_language', () => { const t = J ? guardaF(J.t.value) : ''; localStorage.setItem(LV, localStorage.getItem(LV) === 'auto' ? 'ponto' : 'auto'); N.desenhar(); if (J) J.t.value = mostraF(t); toast(localStorage.getItem(LV) === 'auto' ? `Separadores pelo idioma: decimal com ${virgula() ? 'vírgula' : 'ponto'}` : 'Fórmulas com ponto decimal'); }, { ...on, checked: () => localStorage.getItem(LV) === 'auto' });"),
])
