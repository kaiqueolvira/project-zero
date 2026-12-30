// Letra capitular, referência cruzada a notas e itens numerados e imagem vinculada a um arquivo do disco.
import { so, el, call, toast, dialog, cmds, drop, pop, medir } from './_c/comum.js'; import { registraAcervo } from './_c/acervo.js';
import { Decoration, DecorationSet, Plugin, PluginKey } from './lib/prosemirror.js';
import { esquema as S, carFinal, parFinal, listaDe } from './modelo.js';
import { ficha } from './ficha.js';
import { notasDe } from './refs.js';

const op = v => v.map(([value, label]) => ({ value: String(value), label })), num = v => parseFloat(String(v).replace(',', '.'));
const tela = document.createElement('canvas').getContext('2d'), guarda = new Map();
/** Medidas da fonte por ponto: subida, descida e altura das maiúsculas. */
const met = c => { const k = `${c.ita ? 'italic ' : ''}${c.neg ? 'bold ' : ''}100px "${(c.fonte ?? 'Calibri').replace(/"/g, '')}"`; if (!guarda.has(k)) { tela.font = k; const m = tela.measureText('H'); guarda.set(k, { a: m.fontBoundingBoxAscent / 100, d: m.fontBoundingBoxDescent / 100, h: m.actualBoundingBoxAscent / 100 || .65 }); } return guarda.get(k); };
document.fonts?.addEventListener?.('loadingdone', () => guarda.clear());
/** A letra (com a pontuação colada nela): [início, fim] dentro do parágrafo. */
const letraDe = p => { let r = null, off = 0; p.forEach((n, o, i) => { if (r !== null) return; if (n.type.name === 'indicador') return; r = false; off = o; if (!n.isText) return; const m = /^[^\p{L}\p{N}\s]*[\p{L}\p{N}]/u.exec(n.text); if (m) r = [off, off + m[0].length, n, i]; }); return r || null; };
const ch = new PluginKey('capitular');
const deco = doc => { const d = [], est = doc.attrs.estilos;
  const um = (p, pos) => { const q = p.attrs.capit, l = q && letraDe(p); if (!l) return; const n = Math.min(10, Math.max(1, q.l ?? 3)); const id = p.attrs.estilo; let corpo = null; if (l[1] - l[0] < l[2].text.length) corpo = l[2].marks; else p.forEach((x, _, i) => { if (!corpo && i > l[3] && x.isText) corpo = x.marks; });
    const co = carFinal(est, id, corpo ?? []), le = carFinal(est, id, l[2].marks), P = parFinal(est, p.attrs), z = co.tam ?? 11, mc = met(co), ml = met(le), lh = P.exata > 1 ? P.exata : (mc.a + mc.d) * z * Math.max(.5, P.linha ?? 1);
    const tam = ((n - 1) * lh + mc.h * z) / ml.h, H = lh * n - .5, base = (n - 1) * lh + lh / 2 + (mc.a - mc.d) / 2 * z, ja = H / 2 + (ml.a - ml.d) / 2 * tam, f = v => v.toFixed(2) + 'pt';
    d.push(Decoration.inline(pos + 1 + l[0], pos + 1 + l[1], { class: 'capit-l' + (q.m ? ' margem' : ''), style: `font-size:${f(tam)};line-height:${f(H)};height:${f(H)};${q.m ? `right:100%;margin-right:${f(q.d ?? 0)};` : `margin-right:${f(q.d ?? 0)};`}--cy:${f(base - ja + (q.m ? P.antes ?? 0 : 0))}` })); };
  doc.descendants((n, pos) => { if (n.type.name === 'paragraph') { if (n.attrs.capit) um(n, pos); return false; } }); return d.length ? DecorationSet.create(doc, d) : DecorationSet.empty; };
export const plCap = new Plugin({ key: ch, state: { init: (_, s) => deco(s.doc), apply: (tr, v) => tr.docChanged || tr.before.attrs !== tr.doc.attrs || tr.getMeta(ch) ? deco(tr.doc) : v }, props: { decorations(s) { return this.getState(s); } } });

export const registraCap = X => {
  const { V, main, est, par, foco, semCtl } = X, I = S.nodes.indicador, C = S.nodes.campo;
  // ---------- letra capitular ----------
  const pode = { enabled: () => !!main() && !!par() && !!letraDe(par().n) }, atual = () => par()?.n.attrs.capit ?? null;
  const poe = (c, fonte) => { const { n, pos } = par(), tr = V().state.tr.setNodeMarkup(pos, null, { ...n.attrs, capit: c }); const l = letraDe(n); if (fonte && l) tr.addMark(pos + 1 + l[0], pos + 1 + l[1], S.marks.fonte.create({ f: fonte })); V().dispatch(tr); foco(); };
  const opcoes = async () => { const c = atual(), { n } = par(), l = letraDe(n), f0 = carFinal(est(), n.attrs.estilo, l[2].marks).fonte ?? 'Calibri'; const fs = await call('fontes', {}).then(r => (r.fontes ?? r).map(f => f.nome ?? f)).catch(() => [f0]); if (!fs.includes(f0)) fs.unshift(f0);
    const r = await ficha({ title: 'Letra capitular', secoes: [['Letra', [{ name: 'p', label: 'Posição', options: op([['', 'Nenhuma'], ['dentro', 'Dentro do texto'], ['margem', 'Na margem']]), value: c ? c.m ? 'margem' : 'dentro' : 'dentro' }, { name: 'f', label: 'Fonte', options: fs.map(f => ({ value: f, label: f })), value: f0 }, { name: 'l', label: 'Altura em linhas', type: 'number', min: 1, max: 10, value: c?.l ?? 3 }, { name: 'd', label: 'Distância do texto (cm)', value: String(Math.round((c?.d ?? 0) / 72 * 2.54 * 100) / 100).replace('.', ',') }]]] }); if (!r) return;
    if (!r.p) return poe(null); const L = Math.floor(+r.l), d = num(r.d || 0); if (!(L >= 1 && L <= 10)) throw new Error('a altura vai de 1 a 10 linhas'); if (!(d >= 0 && d <= 10)) throw new Error('distância inválida'); poe({ l: L, d: Math.round(d / 2.54 * 72 * 20) / 20, m: r.p === 'margem' }, r.f !== f0 ? r.f : null); };
  cmds([
    ['cap-nada', 'Nenhuma', 'text_clear_formatting', () => poe(null), { ...pode, checked: () => !atual() }],
    ['cap-dentro', 'Capitular', 'text_font_size', () => poe({ l: atual()?.l ?? 3, d: atual()?.d ?? 0, m: false }), { ...pode, checked: () => !!atual() && !atual().m }],
    ['cap-margem', 'Na margem', 'text_indent_increase_ltr', () => poe({ l: atual()?.l ?? 3, d: atual()?.d ?? 0, m: true }), { ...pode, checked: () => !!atual()?.m }],
    ['cap-opcoes', 'Opções de letra capitular…', 'options', opcoes, pode]]);
  drop('capitular', 'Letra capitular', 'text_font_size', ['cap-nada', 'cap-dentro', 'cap-margem', '-', 'cap-opcoes'], { enabled: pode.enabled });

  // ---------- lista de fontes: cada nome na própria letra, com prévia no texto ao passar o mouse ----------
  let faces = null; const lista = async () => { faces ??= await call('fontes', {}).then(r => (r.fontes ?? r).map(f => f.nome ?? f)); const some = () => X.previaFim(), rec = (so.config.ler('fontes_rec', []) ?? []).filter(f => faces.includes(f)); let q; const usa = f => { some(); q.fechar(); X.poe('fonte', { f }); so.config.gravar('fontes_rec', [f, ...rec.filter(x => x !== f)].slice(0, 8)); foco(); };
    const it = f => el('button', { type: 'button', role: 'option', 'data-fonte': f, style: `font-family:${JSON.stringify(f)}`, onmousedown: e => e.preventDefault(), onmouseenter: () => X.previa(null, { fonte: f }), onfocus: () => X.previa(null, { fonte: f }), onmouseleave: some, onblur: some, onclick: () => usa(f) }, f);
    q = pop('fonte-lista', el('div', { class: 'lista-fontes', role: 'listbox', 'aria-label': 'Fontes' }, ...(rec.length ? [el('small', {}, 'Usadas há pouco'), ...rec.map(it), el('hr'), el('small', {}, 'Todas')] : []), ...faces.map(it))); };
  cmds([['fonte-lista', 'Lista de fontes com prévia', 'text_font', lista, { enabled: () => !!V() }]]);

  // ---------- referência cruzada a notas e itens numerados ----------
  const tx = n => n.textContent.trim().slice(0, 60);
  X.refExtras = () => { const d = main().state.doc, v = []; notasDe(d).forEach((n, i) => v.push({ k: 'n', pos: n.pos, label: `${n.t === 'fim' ? 'Nota de fim' : 'Nota de rodapé'} ${n.r}: ${String(n.n.attrs.texto ?? '').slice(0, 60)}` })); d.descendants((n, pos) => { if (n.type.name !== 'paragraph') return; const li = listaDe(d.attrs.estilos, n.attrs)?.[0]; if (li && li.fmt !== 'marcador' && tx(n)) v.push({ k: 'm', pos, label: 'Item numerado: ' + tx(n) }); return false; }); return v; };
  /** Marca o alvo com um indicador e põe o campo no cursor. `como`: num, onde, tx ou pg. */
  X.refPara = async (x, como) => { const v = main(), d = v.state.doc; let nome = null; const nota = x.k === 'n';
    if (nota) { const $p = d.resolve(x.pos), a = $p.nodeBefore; if (a?.type === I && a.attrs.x !== 'fim') nome = a.attrs.nome; } else if (x.nome) nome = x.nome; else d.nodeAt(x.pos).forEach(c => { if (!nome && c.type === I && c.attrs.x !== 'fim' && /^_?ref/i.test(c.attrs.nome)) nome = c.attrs.nome; });
    const novo = !nome; nome ??= 'ref' + Math.random().toString(36).slice(2, 8); const cod = nota ? como === 'onde' ? `NOTEREF ${nome} \\p \\h` : `NOTEREF ${nome} \\h` : como === 'onde' ? `REF ${nome} \\p \\h` : `REF ${nome} \\r \\h`;
    const lk = [S.marks.link.create({ href: '#' + nome })], simples = !nota && ['tx', 'pg'].includes(como) || nota && como === 'pg'; const cp = simples ? C.create({ tipo: como === 'pg' ? 'refpag' : 'ref', rotulo: nome }, null, lk) : C.create({ tipo: 'livre', rotulo: cod, n: null, x: { r: '' } }, null, lk);
    const tr = v.state.tr; tr.replaceSelectionWith(cp, false); if (novo) { const p = tr.mapping.map(nota ? x.pos : x.pos + 1, nota ? 1 : -1); if (nota) tr.insert(p + 1, I.create({ nome, x: 'fim' })); tr.insert(p, I.create(nota ? { nome, x: 'ini' } : { nome })); } v.dispatch(tr); if (!simples) await X.calculaLivres(c => c.attrs.rotulo.includes(nome)); foco(); };

  // ---------- imagens de outros formatos e vinculadas ----------
  const todas = () => { const v = []; main().state.doc.descendants((n, pos) => { if (n.type.name === 'imagem' && n.attrs.vinc) v.push({ n, pos }); }); return v; };
  const vincular = async () => { const r = await dialog({ title: 'Inserir imagem com vínculo', fields: [{ name: 'c', label: 'Caminho da imagem neste computador', placeholder: 'C:\\Fotos\\praia.jpg' }] }); if (!r) return; const c = r.c.trim().replace(/^"|"$/g, ''); if (!/^[a-z]:[\\/]/i.test(c)) throw new Error('escreva o caminho completo, como C:\\Fotos\\praia.jpg'); const i = await call('imagem_importar', { caminho: c }); X.poeSrc(i.src, i, c.split(/[\\/]/).at(-1), { vinc: c }); };
  X.atualizaVinc = async () => { const vs = todas(), novo = new Map(), falhas = []; for (const c of new Set(vs.map(x => x.n.attrs.vinc))) try { novo.set(c, await call('imagem_importar', { caminho: c })); } catch { falhas.push(c); } const tr = main().state.tr; let k = 0; for (const { n, pos } of todas()) { const i = novo.get(n.attrs.vinc); if (i && i.src !== n.attrs.src) { tr.setNodeMarkup(pos, null, { ...n.attrs, src: i.src, h: Math.round(n.attrs.w * i.h / i.w) }, n.marks); k++; } } if (k) main().dispatch(tr.setMeta(semCtl, 1)); return { k, falhas, total: vs.length }; };
  const img = () => { const s = V()?.state.selection; return s?.node?.type.name === 'imagem' ? s : null; }, temVinc = { enabled: () => !!main() && todas().length > 0 };
  cmds([
    ['imagem-vinculada', 'Imagem com vínculo…', 'image_add', vincular],
    ['vinculos-atualizar', 'Atualizar imagens vinculadas', 'arrow_sync', async () => { const r = await X.atualizaVinc(); toast(r.falhas.length ? `Não foi possível ler: ${r.falhas.join(', ')}` : r.k ? `${r.k} imagem(ns) atualizada(s)` : 'As imagens vinculadas já estão em dia'); }, temVinc],
    ['vinculo-quebrar', 'Remover o vínculo da imagem', 'link_dismiss', () => { const s = img(); V().dispatch(V().state.tr.setNodeMarkup(s.from, null, { ...s.node.attrs, vinc: null }, s.node.marks)); foco(); }, { enabled: () => !!img()?.node.attrs.vinc }]]);
  registraAcervo({ poeImagem: async (src, nome, link) => { X.poeSrc(src, await medir(src), nome); const v = X.V(), p = v.state.selection.$from; if (!link) return; const q = v.state.selection.node?.type.name === 'imagem' ? v.state.selection.from : p.nodeBefore?.type.name === 'imagem' ? p.pos - p.nodeBefore.nodeSize : null; if (q === null) throw new Error('não achei a imagem inserida'); v.dispatch(v.state.tr.addMark(q, q + 1, v.state.schema.marks.link.create({ href: link }))); } });
  drop('imagem-mais', 'Imagem do disco', 'image_multiple', ['imagem', 'imagem-vinculada', '-', 'imagem-banco', 'imagem-online', 'video-site', '-', 'vinculos-atualizar', 'vinculo-quebrar']);
};
