// Campo de anotações com negrito, itálico, sublinhado e tópicos. O texto puro fica em `notas`; a formatação, em `notasF`: [{marc, rs: [{t, neg, ita, sub}]}].
import { el, run } from '/shared/so.js';
const igual = (a, b) => !!a.neg === !!b.neg && !!a.ita === !!b.ita && !!a.sub === !!b.sub, puro = v => v.map(p => p.rs.map(r => r.t).join('')).join('\n');
/** Parágrafos formatados do slide; sem formatação guardada (ou se o texto mudou por fora), o texto puro. */
export const ler = s => { const t = s?.notas ?? ''; return Array.isArray(s?.notasF) && puro(s.notasF) === t ? s.notasF : t.split('\n').map(l => ({ rs: l ? [{ t: l }] : [] })); };
const trecho = r => { let n = document.createTextNode(r.t); for (const [k, g] of [['sub', 'u'], ['ita', 'i'], ['neg', 'b']]) if (r[k]) n = el(g, {}, n); return n; };
/** Desenha as anotações dentro de um elemento, só com nós de texto. */
export const pinta = (e, s) => { const v = ler(s); e.replaceChildren(...(v.length === 1 && !v[0].rs.length && !v[0].marc ? [] : v.map(p => el('div', { class: p.marc ? 'nt-m' : null }, ...(p.rs.length ? p.rs.map(trecho) : [el('br')]))))); };
/** Lê de volta o que a pessoa digitou. */
const colhe = e => {
  const v = []; let p = null; const novo = m => { p = { rs: [] }; if (m) p.marc = true; v.push(p); }, poe = (t, f) => { if (!p) novo(); if (!t) return; const u = p.rs.at(-1); if (u && igual(u, f)) u.t += t; else p.rs.push({ t, ...f }); };
  const anda = (n, f, m) => { for (const c of n.childNodes) {
    if (c.nodeType === 3) { c.data.replace(/\u00a0/g, ' ').split('\n').forEach((l, i) => { if (i) novo(m); poe(l, f); }); continue; } if (c.nodeType !== 1) continue; const g = c.tagName;
    if (g === 'BR') { if (c.nextSibling || c.parentNode === e) { if (!p) novo(m); if (c.nextSibling) novo(m); } continue; }
    const q = { ...f, ...(['B', 'STRONG'].includes(g) || +c.style.fontWeight >= 600 || c.style.fontWeight === 'bold' ? { neg: true } : {}), ...(['I', 'EM'].includes(g) || c.style.fontStyle === 'italic' ? { ita: true } : {}), ...(g === 'U' || c.style.textDecoration.includes('underline') ? { sub: true } : {}) };
    if (['DIV', 'P', 'LI'].includes(g)) { const k = c.classList.contains('nt-m'); novo(k); anda(c, q, k); p = null; } else anda(c, q, m);
  } }; anda(e, {}, false); return v.length ? v : [{ rs: [] }];
};
export const guarda = (s, v) => { s.notas = puro(v); if (v.some(p => p.marc || p.rs.some(r => r.neg || r.ita || r.sub))) s.notasF = v; else delete s.notasF; };
export let ultimo = null;
/** Cria o campo. `slide()` diz de quem são as anotações; `muda(s)` roda antes de cada mudança e `fim()` depois. */
export const campo = ({ rotulo, slide, muda, fim, vazio = 'Clique para adicionar anotações' }) => {
  const e = el('div', { class: 'nt-ed', contenteditable: 'true', role: 'textbox', 'aria-multiline': 'true', 'aria-label': rotulo, 'data-vazio': vazio, tabindex: 0, spellcheck: 'true' });
  const salva = () => { const s = slide(); if (!s) return; muda(s); guarda(s, colhe(e)); fim(); }, faz = k => { e.focus(); if (k === 'marc') { topico(); return; } document.execCommand('styleWithCSS', false, false); document.execCommand({ neg: 'bold', ita: 'italic', sub: 'underline' }[k]); };
  const linhas = () => { const g = getSelection(); if (!g.rangeCount || !e.contains(g.anchorNode)) return []; const r = g.getRangeAt(0); if (![...e.children].length || [...e.childNodes].some(n => n.nodeType === 3)) { const s = slide(); pinta(e, s); if (!e.children.length) e.append(el('div', {}, el('br'))); g.selectAllChildren(e.lastElementChild); return [e.lastElementChild]; } const v = [...e.children].filter(c => r.intersectsNode(c)); return v; };
  const topico = () => { const v = linhas(); if (!v.length) return; const liga = !v.every(d => d.classList.contains('nt-m')); for (const d of v) d.classList.toggle('nt-m', liga); salva(); };
  e.addEventListener('input', salva); e.addEventListener('focus', () => { ultimo = api; }); e.addEventListener('paste', x => { x.preventDefault(); x.stopPropagation(); document.execCommand('insertText', false, x.clipboardData.getData('text/plain').replace(/\r\n?/g, '\n')); });
  e.addEventListener('drop', x => x.preventDefault());
  e.addEventListener('keydown', x => { const k = (x.ctrlKey || x.metaKey) && !x.altKey && !x.shiftKey && { b: 'neg', n: null, i: 'ita', u: 'sub' }[x.key.toLowerCase()]; if (k) { x.preventDefault(); x.stopPropagation(); faz(k); } else if (x.key === 'Backspace' && getSelection().isCollapsed) { const d = linhas()[0]; if (d?.classList.contains('nt-m')) { const r = document.createRange(); r.setStart(d, 0); const g = getSelection(); r.setEnd(g.anchorNode, g.anchorOffset); if (!r.toString()) { x.preventDefault(); d.classList.remove('nt-m'); salva(); } } } });
  const api = { no: e, faz, mostra: () => { const s = slide(); if (document.activeElement !== e || puro(colhe(e)) !== (s?.notas ?? '') || JSON.stringify(colhe(e)) !== JSON.stringify(ler(s))) pinta(e, s); }, tem: k => { try { return document.activeElement === e && document.queryCommandState({ neg: 'bold', ita: 'italic', sub: 'underline' }[k]); } catch { return false; } } };
  return api;
};
/** Comandos e botões de formatação; valem para o último campo de anotações usado. */
export const barra = (cmds, principal) => {
  const de = () => ultimo?.no.isConnected ? ultimo : principal, V = [['nota-negrito', 'Negrito nas anotações', 'text_bold', 'neg'], ['nota-italico', 'Itálico nas anotações', 'text_italic', 'ita'], ['nota-sublinhado', 'Sublinhado nas anotações', 'text_underline', 'sub'], ['nota-topicos', 'Tópicos nas anotações', 'text_bullet_list', 'marc']];
  cmds(V.map(([id, l, i, k]) => [id, l, i, () => de().faz(k), { enabled: () => de().no.offsetParent !== null }]));
  return icon => el('div', { class: 'nt-barra', role: 'toolbar', 'aria-label': 'Formatação das anotações' }, ...V.map(([id, l, i]) => el('button', { type: 'button', class: 'btn-icon', 'data-cmd': id, title: l, 'aria-label': l, onmousedown: e => e.preventDefault(), onclick: () => run(id) }, icon(i))));
};
