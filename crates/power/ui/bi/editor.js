// Teclas de editor de código nos campos de fórmula: linhas, recuo, comentário, parêntese par e vários cursores.
import { el, form, $ } from './pw.js';
import { E } from './estado.js';

const PAR = { '(': ')', '[': ']', '{': '}' }, RAP = { ')': '(', ']': '[', '}': '{' }, PAL = /[\p{L}\d_]/u;
/** Posição do parêntese par do que está ao lado do cursor, ou -1. Ignora textos entre aspas. */
export function parDe(s, p) {
  const fora = []; let aspas = null; for (let i = 0; i < s.length; i++) { if (aspas) { if (s[i] === aspas) aspas = null; } else if (s[i] === '"' || s[i] === "'") aspas = s[i]; else if (PAR[s[i]] || RAP[s[i]]) fora.push(i); }
  const i0 = [p, p - 1].find(i => fora.includes(i)); if (i0 == null) return -1; const c = s[i0], d = PAR[c] ? 1 : -1, o = PAR[c] ?? RAP[c]; let n = 0; for (let k = fora.indexOf(i0); k >= 0 && k < fora.length; k += d) { const x = s[fora[k]]; if (x === c) n++; else if (x === o && !--n) return fora[k]; } return -1;
}
/** Linhas tocadas pela seleção: [início, fim sem a quebra]. */
export const linhasDe = (s, a, b) => { const i = s.lastIndexOf('\n', a - 1) + 1, q = b > a && s[b - 1] === '\n' ? b - 1 : b, f = s.indexOf('\n', q); return [i, f < 0 ? s.length : f]; };

export function editor(t, { recuo = '    ', comenta = '//', alta } = {}) {
  let ex = [], ov = null, meu = false; const sel = () => ({ a: t.selectionStart, b: t.selectionEnd });
  /** Troca o texto guardando o desfazer do próprio campo. */
  const troca = (novo, a, b = a) => { const s = t.value; if (novo !== s) { let i = 0, f = 0; while (i < s.length && i < novo.length && s[i] === novo[i]) i++; while (f < s.length - i && f < novo.length - i && s[s.length - 1 - f] === novo[novo.length - 1 - f]) f++; const x = novo.slice(i, novo.length - f); meu = true; t.focus(); t.setSelectionRange(i, s.length - f); if (!document.execCommand(x ? 'insertText' : 'delete', false, x) || t.value !== novo) { t.value = novo; t.dispatchEvent(new Event('input', { bubbles: true })); } meu = false; } t.setSelectionRange(a, b); };
  const limpa = () => { ex = []; pinta(); };
  const pinta = () => {
    if (!ex.length) { ov?.remove(); ov = null; delete t.dataset.cursores; return; } t.dataset.cursores = ex.length + 1; const cs = getComputedStyle(t); if (!ov) { ov = el('div', { class: 'mc', 'aria-hidden': 'true' }); t.parentElement.append(ov); }
    for (const k of ['fontFamily', 'fontSize', 'fontWeight', 'lineHeight', 'letterSpacing', 'tabSize', 'paddingTop', 'paddingLeft', 'paddingRight', 'paddingBottom', 'borderTopWidth', 'borderLeftWidth', 'whiteSpace', 'overflowWrap', 'wordBreak']) ov.style[k] = cs[k]; Object.assign(ov.style, { left: t.offsetLeft + 'px', top: t.offsetTop + 'px', width: t.clientWidth + 'px', height: t.clientHeight + 'px' });
    const o = []; let p = 0; for (const c of [...ex].sort((x, y) => x.a - y.a)) { o.push(t.value.slice(p, c.a)); if (c.b > c.a) o.push(el('mark', {}, t.value.slice(c.a, c.b))); o.push(el('i')); p = c.b; } o.push(t.value.slice(p) + '\n'); ov.replaceChildren(...o); ov.scrollTop = t.scrollTop; ov.scrollLeft = t.scrollLeft;
  };
  /** Tira cursores repetidos; o do campo é o principal. */
  const junta = l => { const m = l[0], v = new Set([`${m.a}|${m.b}`]); ex = l.slice(1).filter(c => { const k = `${c.a}|${c.b}`; return !v.has(k) && v.add(k); }); t.setSelectionRange(m.a, m.b); pinta(); };
  const todos = () => [sel(), ...ex];
  /** Mesma edição em todos os cursores. `f` devolve [de, até, texto]. */
  const edita = f => { const l = todos().map((c, k) => ({ k, x: f(c) })).sort((p, q) => p.x[0] - q.x[0]); let s = t.value, d = 0, fim = -1; const o = []; for (const { k, x: [a, b, n] } of l) { const de = Math.max(a, fim), ate = Math.max(b, de); s = s.slice(0, de + d) + n + s.slice(ate + d); const p = de + d + n.length; o[k] = { a: p, b: p }; d += n.length - (ate - de); fim = ate; } troca(s, o[0].a); junta(o); };
  const palavraEm = p => { const s = t.value; let a = p, b = p; while (a > 0 && PAL.test(s[a - 1])) a--; while (b < s.length && PAL.test(s[b])) b++; return { a, b }; }, ocorre = x => { const o = [], s = t.value.toLowerCase(), q = x.toLowerCase(); if (!q) return o; for (let i = s.indexOf(q); i >= 0; i = s.indexOf(q, i + q.length)) o.push({ a: i, b: i + q.length }); return o; };
  const vert = (p, d) => { const s = t.value, i = s.lastIndexOf('\n', p - 1) + 1, col = p - i; if (d < 0) { if (!i) return p; const j = s.lastIndexOf('\n', i - 2) + 1; return Math.min(j + col, i - 1); } const f = s.indexOf('\n', p); if (f < 0) return p; const g = s.indexOf('\n', f + 1); return Math.min(f + 1 + col, g < 0 ? s.length : g); };
  const porLinha = f => { const { a, b } = sel(), s = t.value, [i, j] = linhasDe(s, a, b), l = s.slice(i, j).split('\n'), n = l.map(f), d0 = n[0].length - l[0].length, dt = n.join('\n').length - (j - i); troca(s.slice(0, i) + n.join('\n') + s.slice(j), Math.max(i, a + d0), Math.max(i, b + dt)); };
  t.addEventListener('beforeinput', e => { if (meu || !ex.length) return; const k = e.inputType, n = k === 'insertText' ? e.data : k === 'insertLineBreak' || k === 'insertParagraph' ? '\n' : k === 'insertFromPaste' ? e.dataTransfer?.getData('text/plain') ?? e.data ?? '' : null; if (n != null) { e.preventDefault(); edita(c => [c.a, c.b, n]); } else if (k === 'deleteContentBackward') { e.preventDefault(); edita(c => c.a === c.b ? [Math.max(0, c.a - 1), c.b, ''] : [c.a, c.b, '']); } else if (k === 'deleteContentForward') { e.preventDefault(); edita(c => c.a === c.b ? [c.a, Math.min(t.value.length, c.b + 1), ''] : [c.a, c.b, '']); } else limpa(); });
  t.addEventListener('mousedown', e => { if (e.altKey && !e.button) { const v = todos(); setTimeout(() => { const n = sel(); junta([n, ...v]); }); } else if (ex.length) limpa(); }); t.addEventListener('scroll', () => { if (ov) { ov.scrollTop = t.scrollTop; ov.scrollLeft = t.scrollLeft; } }); t.addEventListener('input', () => { if (ex.length && !meu) limpa(); });
  t.addEventListener('keydown', e => {
    if (e.defaultPrevented) return; const c = e.ctrlKey || e.metaKey, s = e.shiftKey, a = e.altKey, k = e.key, m = k.toLowerCase(), v = t.value, { a: p, b: q } = sel(); let ok = true;
    if (a && !c && (k === 'ArrowUp' || k === 'ArrowDown')) { const [i, j] = linhasDe(v, p, q), b = v.slice(i, j), d = k === 'ArrowUp' ? -1 : 1; if (s) { const n = v.slice(0, i) + b + '\n' + b + v.slice(j), z = d > 0 ? b.length + 1 : 0; troca(n, p + z, q + z); } else if (d < 0 && i > 0) { const g = v.lastIndexOf('\n', i - 2) + 1, w = v.slice(g, i - 1); troca(v.slice(0, g) + b + '\n' + w + v.slice(j), p - w.length - 1, q - w.length - 1); } else if (d > 0 && j < v.length) { const h = v.indexOf('\n', j + 1), g = h < 0 ? v.length : h, w = v.slice(j + 1, g); troca(v.slice(0, i) + w + '\n' + b + v.slice(g), p + w.length + 1, q + w.length + 1); } }
    else if (c && a && (k === 'ArrowUp' || k === 'ArrowDown')) { const l = todos(), d = k === 'ArrowUp' ? -1 : 1, x = d < 0 ? Math.min(...l.map(z => z.a)) : Math.max(...l.map(z => z.b)), n = vert(x, d); if (n !== x) junta([...l, { a: n, b: n }]); }
    else if (c && s && k === 'Enter') { const [i] = linhasDe(v, p, q), r = /^[ \t]*/.exec(v.slice(i))[0]; troca(v.slice(0, i) + r + '\n' + v.slice(i), i + r.length); }
    else if (c && s && m === 'k') { const [i, j] = linhasDe(v, p, q), f = j < v.length; troca(v.slice(0, f ? i : Math.max(0, i - 1)) + v.slice(f ? j + 1 : j), Math.min(i, v.length - (j - i) - 1 < 0 ? 0 : i)); }
    else if (c && s && (k === '\\' || k === '|' || e.code === 'Backslash')) { const x = parDe(v, p); if (x >= 0) t.setSelectionRange(x, x); }
    else if (c && !s && !a && m === 'g') { (async () => { const n = v.split('\n').length, r = await form({ titulo: 'Ir para a linha', campos: [{ nome: 'n', rotulo: `Linha, de 1 a ${n}`, tipo: 'numero', valor: v.slice(0, p).split('\n').length }], ok: 'Ir' }); t.focus(); if (!r) return; const l = v.split('\n'), i = l.slice(0, Math.max(0, Math.min(n, r.n) - 1)).reduce((z, x) => z + x.length + 1, 0); t.setSelectionRange(i, i); })(); }
    else if (c && !a && (k === ']' || k === '[')) porLinha(l => k === ']' ? recuo + l : l.replace(new RegExp(`^(\t| {1,${recuo.length}})`), ''));
    else if (c && !a && k === '/') { const [i, j] = linhasDe(v, p, q), l = v.slice(i, j).split('\n').filter(x => x.trim()), tem = l.length > 0 && l.every(x => x.trimStart().startsWith(comenta)); porLinha(x => !x.trim() ? x : tem ? x.replace(new RegExp(`^(\\s*)${comenta.replace(/[/-]/g, '\\$&')} ?`), '$1') : comenta + ' ' + x); }
    else if (c && !s && !a && m === 'l') { const [i, j] = linhasDe(v, p, q); t.setSelectionRange(i, Math.min(v.length, j + 1)); }
    else if (c && !s && !a && m === 'd') { const w = p === q ? palavraEm(p) : { a: p, b: q }; if (p === q) t.setSelectionRange(w.a, w.b); else { const l = todos(), o = ocorre(v.slice(p, q)), ult = Math.max(...l.map(z => z.b)), n = o.find(z => z.a >= ult) ?? o.find(z => !l.some(y => y.a === z.a)); if (n && !l.some(y => y.a === n.a)) junta([...l, n]); } }
    else if (c && s && m === 'l' || c && k === 'F2') { const w = p === q || k === 'F2' ? palavraEm(p) : { a: p, b: q }, o = ocorre(v.slice(w.a, w.b)); if (o.length) { const z = o.findIndex(y => y.a === w.a); junta([o[Math.max(0, z)], ...o.filter((_, i) => i !== Math.max(0, z))]); } }
    else if (c && !s && !a && m === 'i') { E.detSug = !E.detSug; detalhe(); }
    else if (c && !s && !a && m === 'j' && alta) alta();
    else if (c && !s && !a && m === 'm') { E.tabSai = !E.tabSai; t.title = E.tabSai ? 'Tab sai da barra' : 'Tab recua; Ctrl+M solta o Tab'; }
    else if (c && !a && (k === '+' || k === '=' || k === '-')) { const n = Math.max(9, Math.min(32, parseFloat(getComputedStyle(t).fontSize) + (k === '-' ? -1 : 1))); E.tamFormula = n; t.style.fontSize = n + 'px'; pinta(); }
    else if (k === 'Tab' && !c && !a && !E.tabSai) { if (s) porLinha(l => l.replace(new RegExp(`^(\t| {1,${recuo.length}})`), '')); else if (p !== q && v.slice(p, q).includes('\n')) porLinha(l => recuo + l); else edita(x => [x.a, x.b, recuo]); }
    else if (k === 'Escape' && ex.length) limpa();
    else if (ex.length && !c && !a && /^(Arrow|Home|End)/.test(k)) { const w = t.value, mv = (x, y) => k === 'ArrowLeft' ? Math.max(0, x - 1) : k === 'ArrowRight' ? Math.min(w.length, x + 1) : k === 'ArrowUp' ? vert(x, -1) : k === 'ArrowDown' ? vert(x, 1) : linhasDe(w, x, x)[k === 'Home' ? 0 : 1]; junta(todos().map(x => { const n = mv(k === 'ArrowLeft' ? x.a : x.b); return s ? { a: Math.min(x.a, n), b: Math.max(k === 'ArrowLeft' ? x.b : x.a, n) } : { a: n, b: n }; })); }
    else ok = false;
    if (ok) { e.preventDefault(); e.stopPropagation(); }
  });
  /** Sintaxe e explicação da sugestão marcada. */
  const detalhe = () => { document.querySelector('.sug-det')?.remove(); const s = document.querySelector('.sugestoes'); if (!E.detSug || !s) return; const n = $('[aria-selected=true] b', s)?.textContent.replace(/\($/, ''), f = (E.funcs ?? []).find(x => x.nome === n), r = s.getBoundingClientRect(); const d = el('div', { class: 'sug-det', role: 'note' }, el('b', {}, f?.sintaxe ?? n ?? ''), f?.descricao ?? f?.desc ? el('p', {}, f.descricao ?? f.desc) : el('p', {}, $('[aria-selected=true] small', s)?.textContent ?? '')); (t.closest('dialog') ?? document.body).append(d); Object.assign(d.style, { left: Math.min(r.right + 4, innerWidth - 284) + 'px', top: r.top + 'px' }); };
  t.addEventListener('keyup', detalhe); t.addEventListener('blur', () => document.querySelector('.sug-det')?.remove()); if (E.tamFormula) t.style.fontSize = E.tamFormula + 'px'; return t;
}
