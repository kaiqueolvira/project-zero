// Visualização de coluna na grade: anel, minilinha, mapa de calor e estrelas. O número continua escrito ao lado.
import { el } from './pw.js';
const NS = 'http://www.w3.org/2000/svg', sv = (n, a, ...f) => { const x = document.createElementNS(NS, n); for (const [k, v] of Object.entries(a)) x.setAttribute(k, v); x.append(...f); return x; }, lim = (v, a, b) => Math.min(b, Math.max(a, v));
const NUM = ['inteiro', 'decimal', 'moeda', 'percentual', 'formula', 'acumulada'];
/** [valor, rótulo, serve para a coluna] */
export const VISUAIS = [['anel', 'Anel de 0 a 100', c => NUM.includes(c.tipo)], ['linha', 'Minilinha (números separados por vírgula)', c => ['texto', 'longo'].includes(c.tipo)], ['calor', 'Mapa de calor de 0 a 100', c => NUM.includes(c.tipo) || c.tipo === 'escolha'], ['estrelas', 'Estrelas de 0 a 5', c => NUM.includes(c.tipo)]];
export const visuaisDe = c => VISUAIS.filter(v => v[2](c)).map(([value, label]) => ({ value, label }));
const pct = (c, v) => c.tipo === 'percentual' ? v * 100 : v;
const FEITOS = {
  anel: (c, v, t) => { const p = lim(pct(c, v), 0, 100), r = 13, f = 2 * Math.PI * r; return sv('svg', { viewBox: '0 0 34 34', width: 34, height: 34, role: 'img', 'aria-label': t }, sv('circle', { cx: 17, cy: 17, r, class: 'vz-t' }), sv('circle', { cx: 17, cy: 17, r, class: 'vz-a', 'stroke-dasharray': `${f * p / 100} ${f}`, transform: 'rotate(-90 17 17)' }), (() => { const x = sv('text', { x: 17, y: 20.5, 'text-anchor': 'middle' }); x.textContent = Math.round(pct(c, v)); return x; })()); },
  linha: (c, v, t) => { const n = String(v).split(/[;,]\s*/).map(x => parseFloat(x)).filter(Number.isFinite); if (n.length < 2) return null; const a = Math.min(...n), b = Math.max(...n), p = n.map((y, i) => [3 + i * 84 / (n.length - 1), b === a ? 12 : 21 - (y - a) * 18 / (b - a)]); return sv('svg', { viewBox: '0 0 90 24', width: 90, height: 24, role: 'img', 'aria-label': 'Valores: ' + t }, sv('polyline', { points: p.map(q => q.map(z => z.toFixed(1)).join(',')).join(' '), class: 'vz-l' }), sv('circle', { cx: p.at(-1)[0], cy: p.at(-1)[1], r: 2.5, class: 'vz-p' })); },
  calor: (c, v, t) => { let p; if (c.tipo === 'escolha') { const l = c.opcoes ?? [], i = l.findIndex(o => o.valor === v); if (i < 0) return null; p = l.length < 2 ? 100 : i * 100 / (l.length - 1); } else p = lim(pct(c, v), 0, 100); const n = p < 34 ? ['baixo', 'Baixo'] : p < 67 ? ['medio', 'Médio'] : ['alto', 'Alto']; return el('span', { class: 'vz-calor', 'data-nivel': n[0], title: `${n[1]}: ${t}` }, el('i', { style: `width:${Math.max(4, p)}%` }), el('b', {}, t)); },
  estrelas: (c, v, t) => { const p = lim(+v, 0, 5); return el('span', { class: 'vz-est', role: 'img', 'aria-label': `${t} de 5 estrelas`, title: t }, el('i', { style: `width:${p * 20}%` })); },
};
/** Devolve a visualização da célula, ou null para mostrar o texto. */
export const visual = (c, v, t) => { const f = FEITOS[c.visual_grade]; if (!f || v == null || v === '' || v.erro) return null; if (c.visual_grade !== 'linha' && c.tipo !== 'escolha' && !Number.isFinite(+v)) return null; return f(c, v, String(t ?? v)); };
