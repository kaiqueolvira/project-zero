// Controle de alterações: reescreve o que a pessoa faz como inserção, exclusão, movimentação, formatação, quebra de parágrafo e linha de tabela marcadas; lista e resolve.
import { TextSelection, ReplaceStep, ReplaceAroundStep, Slice } from './lib/prosemirror.js';
import { esquema as S, MC, PROPS } from './modelo.js';
const J = JSON.stringify, tem = (n, t) => S.marks[t].isInSet(n.marks), PA = [...PROPS.filter(k => k !== 'recolhido'), 'estilo', 'lista', 'nivel'];
const formas = n => J(n.marks.filter(m => MC.includes(m.type.name)).map(m => m.toJSON())), attrsPar = a => Object.fromEntries(PA.filter(k => a[k] != null).map(k => [k, a[k]]));
const canoniza = t => J(JSON.parse(t).sort((a, b) => a.type < b.type ? -1 : 1));
/** Transação equivalente com tudo marcado. quem() dá {autor, data}; frente: a tecla foi Delete. */
export const controla = (state, tr, quem, frente = false, opc = {}) => {
  const t = state.tr; let fimSel = null; const q = quem(), mov = tr.getMeta('uiEvent') === 'drop' ? 1 : null, mk = n => S.marks[n].create({ ...q, mov });
  const quebra = (p, tipo) => { const n = t.doc.nodeAt(p); if (n) t.setNodeMarkup(p, null, { ...n.attrs, quebra: tipo ? { t: tipo, ...q } : null }); };
  /** Marca o que entrou entre de e f: texto, fins de parágrafo e linhas de tabela. */
  const entrou = (de, f) => { t.addMark(de, f, mk('ins')); t.removeMark(de, f, S.marks.del); t.removeMark(de, f, S.marks.fmt); const ps = [], ls = []; t.doc.nodesBetween(de, f, (n, p) => { if (n.type === S.nodes.paragraph && p + n.nodeSize <= f && p + n.nodeSize > de && !(n === t.doc.lastChild)) ps.push(p); if (n.type.name === 'table_row' && p >= de && p + n.nodeSize <= f) ls.push(p); }); ps.forEach(p => quebra(p, 'ins')); ls.forEach(p => t.setNodeMarkup(p, null, { ...t.doc.nodeAt(p).attrs, alt: { t: 'ins', ...q } })); };
  for (let i = 0; i < tr.steps.length; i++) {
    const s = tr.steps[i], inv = tr.mapping.slice(0, i).invert(), mp = p => t.mapping.map(inv.map(p));
    if (!(s instanceof ReplaceStep)) {
      const m = s.map(inv)?.map(t.mapping); if (!m) continue; const d0 = t.doc; t.step(m); if (opc.formato === false) continue;
      if (m.mark) { const mudou = []; d0.nodesBetween(m.from, m.to, (n, p) => { if (!n.isInline || tem(n, 'ins')) return; const a = Math.max(p, m.from), b = Math.min(p + n.nodeSize, m.to); t.doc.nodesBetween(a, b, (z, k) => { if (!z.isInline) return; const x = Math.max(k, a), y = Math.min(k + z.nodeSize, b), ja = tem(z, 'fmt'), velho = ja ? ja.attrs.ant : formas(n); if (y > x) mudou.push([x, y, canoniza(velho) === canoniza(formas(z)) ? null : velho]); }); }); for (const [a, b, v] of mudou) { t.removeMark(a, b, S.marks.fmt); if (v != null) t.addMark(a, b, S.marks.fmt.create({ ...q, ant: v })); } }
      else if (m instanceof ReplaceAroundStep || m.attr != null) { const p = m instanceof ReplaceAroundStep ? m.from : m.pos, a = d0.nodeAt(p), b = t.doc.nodeAt(p); if (a?.type === S.nodes.paragraph && b?.type === a.type && a.attrs.quebra?.t !== 'ins') { const ant = a.attrs.altp?.ant ?? attrsPar(a.attrs), igual = J(ant) === J(attrsPar(b.attrs)); if (!igual || a.attrs.altp) t.setNodeMarkup(p, null, { ...b.attrs, altp: igual ? null : { ...q, ant } }); } }
      continue;
    }
    const de = mp(s.from), ate = mp(s.to), corta = []; let texto = false, pars = [], linhas = [];
    if (ate > de) t.doc.nodesBetween(de, ate, (n, p) => { if (n.isInline) texto = true; if (n.type.name === 'table_row' && p >= de && p + n.nodeSize <= ate) linhas.push(p); if (n.type === S.nodes.paragraph && p + n.nodeSize - 1 >= de && p + n.nodeSize <= ate) pars.push(p); });
    if (ate > de && !texto && !pars.length && !linhas.length) { t.replace(de, ate, s.slice); fimSel = t.mapping.slice(t.steps.length - 1).map(ate); if (s.slice.size) entrou(de, fimSel); continue; }
    // O que sai: texto novo some de vez; o resto fica riscado.
    const antes = t.steps.length;
    if (ate > de) {
      t.doc.nodesBetween(de, ate, (n, p) => { if (!n.isInline) return; const a = Math.max(de, p), b = Math.min(ate, p + n.nodeSize); if (tem(n, 'ins')) corta.push([a, b]); else if (!tem(n, 'del')) t.addMark(a, b, mk('del')); });
      const some = []; for (const p of linhas) { const n = t.doc.nodeAt(p); if (n.attrs.alt?.t === 'ins') some.push(p); else t.setNodeMarkup(p, null, { ...n.attrs, alt: { t: 'del', ...q } }); }
      const junta = []; for (const p of pars) { const n = t.doc.nodeAt(p); if (n.attrs.quebra?.t === 'ins') junta.push(p); else if (!n.attrs.quebra && t.doc.nodeAt(p + n.nodeSize)?.type === S.nodes.paragraph) quebra(p, 'del'); }
      const c0 = t.steps.length, m = p => t.mapping.slice(c0).map(p); for (const [a, b] of corta) t.delete(m(a), m(b)); for (const p of junta.reverse()) une(t, m(p)); for (const p of some.reverse()) tiraLinha(t, m(p));
    }
    const fim = t.mapping.slice(antes).map(ate), ini = t.mapping.slice(antes).map(de, -1);
    if (s.slice.size) { const x = t.steps.length; t.replace(fim, fim, s.slice.openStart === s.slice.openEnd ? s.slice : new Slice(s.slice.content, s.slice.openStart, s.slice.openEnd)); const f = t.mapping.slice(x).map(fim); entrou(fim, f); fimSel = f; } else fimSel = frente ? fim : ini;
  }
  if (fimSel != null) t.setSelection(TextSelection.near(t.doc.resolve(Math.min(fimSel, t.doc.content.size)), frente ? 1 : -1)); else if (tr.selectionSet || tr.docChanged) { try { t.setSelection(tr.selection.constructor.fromJSON(t.doc, tr.selection.toJSON())); } catch { /* fica a mapeada */ } }
  if (tr.storedMarks) t.setStoredMarks(tr.storedMarks); return t.scrollIntoView();
};
/** Junta o parágrafo em p com o seguinte. O vazio cede os atributos ao outro. */
export const une = (t, p) => { const n = t.doc.nodeAt(p), b = p + (n?.nodeSize ?? 0), z = t.doc.nodeAt(b); if (n?.type !== S.nodes.paragraph) return; if (z?.type !== S.nodes.paragraph) { t.setNodeMarkup(p, null, { ...n.attrs, quebra: null }); if (!n.content.size && t.doc.resolve(p).parent.childCount > 1 && t.doc.resolve(p).nodeBefore?.type === S.nodes.paragraph) t.delete(p, p + n.nodeSize); return; } const a = n.content.size ? { ...n.attrs, quebra: z.attrs.quebra } : { ...z.attrs, secao: z.attrs.secao ?? n.attrs.secao }; t.join(b); t.setNodeMarkup(p, null, a); };
const tiraLinha = (t, p) => { const r = t.doc.resolve(p), n = t.doc.nodeAt(p); if (!n) return; if (r.parent.childCount > 1) t.delete(p, p + n.nodeSize); else { const a = r.before(); t.delete(a, a + r.parent.nodeSize); } };
/** Todas as alterações em ordem: {t: ins|del|fmt|par|qins|qdel|lins|ldel, a, b, autor, data, mov}. */
export const lista = doc => { const v = []; doc.descendants((n, p) => {
  if (n.isInline) { for (const t of ['ins', 'del', 'fmt']) { const m = tem(n, t); if (!m) continue; const u = v.findLast(x => x.t === t); if (u && u.b === p && u.autor === m.attrs.autor && u.mov === m.attrs.mov) u.b = p + n.nodeSize; else v.push({ t, a: p, b: p + n.nodeSize, autor: m.attrs.autor, data: m.attrs.data, mov: m.attrs.mov, ant: m.attrs.ant }); } return; }
  if (n.type === S.nodes.paragraph) { if (n.attrs.altp) v.push({ t: 'par', a: p + 1, b: p + n.nodeSize - 1, p, ...n.attrs.altp }); const z = n.attrs.quebra; if (z) v.push({ ...z, t: 'q' + z.t, a: p + n.nodeSize - 1, b: p + n.nodeSize - 1, p }); }
  if (n.type.name === 'table_row' && n.attrs.alt) v.push({ ...n.attrs.alt, t: 'l' + n.attrs.alt.t, a: p + 1, b: p + n.nodeSize - 1, p });
}); return v.sort((x, y) => x.a - y.a || x.b - y.b); };
export const tipo = x => ({ ins: 'ins', qins: 'ins', lins: 'ins', del: 'del', qdel: 'del', ldel: 'del', fmt: 'fmt', par: 'par' })[x.t];
export const nomeTipo = x => x.mov ? (x.t === 'ins' ? 'Movido para cá' : 'Movido daqui') : ({ ins: 'Inserido', del: 'Excluído', fmt: 'Formatado', par: 'Parágrafo formatado', qins: 'Parágrafo inserido', qdel: 'Parágrafo juntado', lins: 'Linha inserida', ldel: 'Linha excluída' })[x.t];
/** Aceita ou rejeita as alterações pedidas, de trás para frente. */
export const aplica = (t, v, aceita) => { const m0 = t.steps.length, m = p => t.mapping.slice(m0).map(p), txt = v.filter(x => ['ins', 'del', 'fmt'].includes(x.t)), res = v.filter(x => !txt.includes(x));
  for (const x of txt.filter(x => x.t === 'fmt')) { if (!aceita) { let velhas = []; try { velhas = JSON.parse(x.ant); } catch { /* sem formatação anterior */ } for (const k of MC) t.removeMark(x.a, x.b, S.marks[k]); for (const z of velhas) if (MC.includes(z.type)) t.addMark(x.a, x.b, S.marks[z.type].create(z.attrs)); } t.removeMark(x.a, x.b, S.marks.fmt); }
  for (const x of res.filter(x => x.t === 'par')) { const n = t.doc.nodeAt(x.p); t.setNodeMarkup(x.p, null, aceita ? { ...n.attrs, altp: null } : { ...S.nodes.paragraph.create(x.ant).attrs, secao: n.attrs.secao, quebra: n.attrs.quebra, altp: null }); }
  for (const x of txt.filter(x => x.t !== 'fmt').reverse()) if ((x.t === 'ins') === aceita) t.removeMark(m(x.a), m(x.b), S.marks[x.t]); else t.delete(m(x.a), m(x.b));
  for (const x of res.filter(x => x.t[0] === 'q').reverse()) { const p = m(x.p), n = t.doc.nodeAt(p); if ((x.t === 'qins') === aceita) t.setNodeMarkup(p, null, { ...n.attrs, quebra: null }); else une(t, p); }
  for (const x of res.filter(x => x.t[0] === 'l').reverse()) { const p = m(x.p), n = t.doc.nodeAt(p); if (n?.type.name !== 'table_row') continue; if ((x.t === 'lins') === aceita) t.setNodeMarkup(p, null, { ...n.attrs, alt: null }); else tiraLinha(t, p); } return t; };
