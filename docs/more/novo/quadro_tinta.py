# tinta.js do Quadro: contas puras de traço. O reconhecedor de formas é o mesmo do Notas.
import re
n=open('crates/more/ui/notas/tinta.js',encoding='utf8').read()
a=n.index('const simplificar ='); b=n.index('const ehRabisco')
rec=n[a:b].rstrip()
base='''// Contas de traço do Quadro: tintas especiais, setas, corte, régua e forma a partir do desenho. Nada aqui mexe em dados.
import { el } from './comum.js';
const NS = 'http://www.w3.org/2000/svg', sv = (t, a = {}) => { const e = document.createElementNS(NS, t); for (const [n, v] of Object.entries(a)) if (v != null) e.setAttribute(n, v); return e; };
const r1 = n => Math.round(n * 10) / 10;
export const risco = p => { let d = `M${p[0]} ${p[1]}`; if (p.length < 6) return d + `L${p[2]} ${p[3]}`; for (let i = 2; i < p.length - 2; i += 2) d += `Q${p[i]} ${p[i + 1]} ${(p[i] + p[i + 2]) / 2} ${(p[i + 1] + p[i + 3]) / 2}`; return d + `L${p.at(-2)} ${p.at(-1)}`; };

// ---- tintas especiais (a mesma conta existe no Rust, para exportar)
const h2 = l => '#' + l.map(x => Math.round(x).toString(16).padStart(2, '0')).join(''), GAL = [[43, 16, 85], [95, 44, 130], [181, 23, 158], [58, 134, 255], [43, 16, 85]];
export const corTinta = (k, f) => {
  if (k === 'arco') { const h = (f * 720) % 360, x = n => { const q = (n + h / 30) % 12; return (.5 - .5 * Math.max(-1, Math.min(1, q - 3, 9 - q))) * 255; }; return h2([x(0), x(8), x(4)]); }
  const p = ((f * 2) % 1) * 4, i = Math.floor(p), r = p - i; return h2([0, 1, 2].map(j => GAL[i][j] + (GAL[i + 1][j] - GAL[i][j]) * r));
};
const brilho = i => [Math.sin(i * 2.4), Math.cos(i * 2.4 * 1.7)];
const setas = (o, cor) => {
  const q = []; for (let i = 0; i < o.pts.length; i += 2) q.push([o.pts[i], o.pts[i + 1]]); if (!o.pontas || q.length < 2) return []; const t = 6 + o.esp * 2.5;
  const faz = (a, l, c) => { const b = l.find(b => Math.hypot(b[0] - a[0], b[1] - a[1]) >= t) ?? l.at(-1), m = Math.hypot(a[0] - b[0], a[1] - b[1]) || 1, x = (a[0] - b[0]) / m, y = (a[1] - b[1]) / m; return sv('path', { class: 'pt', fill: c, d: `M${a[0] + x * t * .4} ${a[1] + y * t * .4}L${a[0] - x * t * .7 - y * t * .6} ${a[1] - y * t * .7 + x * t * .6}L${a[0] - x * t * .7 + y * t * .6} ${a[1] - y * t * .7 - x * t * .6}Z` }); };
  return [faz(q.at(-1), [...q].reverse(), cor ?? corTinta(o.tinta, .99)), ...(o.pontas === 'ambas' ? [faz(q[0], q, cor ?? corTinta(o.tinta, 0))] : [])];
};
/** Desenho do traço na tela. `cor` já vem ajustada ao fundo. */
export const pecasTraco = (o, cor) => {
  if (!o.tinta) return [sv('path', { class: 'ti', d: risco(o.pts), fill: 'none', stroke: cor, 'stroke-width': o.esp, 'stroke-linecap': 'round', 'stroke-linejoin': 'round', 'stroke-opacity': o.marca ? .4 : null }), ...setas(o, cor)];
  const n = o.pts.length / 2, k = Math.max(1, Math.ceil(n / 80)), l = []; for (let i = 0; i + 1 < n;) { const j = Math.min(i + k, n - 1); l.push(sv('polyline', { class: 'ti', points: o.pts.slice(i * 2, j * 2 + 2).join(' '), fill: 'none', stroke: corTinta(o.tinta, i / n), 'stroke-width': o.esp, 'stroke-linecap': 'round', 'stroke-linejoin': 'round' })); i = j; }
  if (o.tinta === 'galaxia') for (let i = 0; i < n; i += 3) { const [a, b] = brilho(i); l.push(sv('circle', { class: 'br', cx: o.pts[i * 2] + a * o.esp * .35, cy: o.pts[i * 2 + 1] + b * o.esp * .35, r: Math.max(.5, o.esp * .09), fill: '#ffffff' })); } return [...l, ...setas(o)];
};

// ---- posições
/** Pontos do traço no quadro, já com posição e giro. */
export const absoluto = o => { const a = (o.giro ?? 0) * Math.PI / 180, c = Math.cos(a), s = Math.sin(a), cx = o.x + o.w / 2, cy = o.y + o.h / 2, r = []; for (let i = 0; i < o.pts.length; i += 2) { const x = o.x + o.pts[i] - cx, y = o.y + o.pts[i + 1] - cy; r.push(cx + x * c - y * s, cy + x * s + y * c); } return r; };
const denso = (p, passo) => { const r = [p[0], p[1]]; for (let i = 2; i < p.length; i += 2) { const d = Math.hypot(p[i] - p[i - 2], p[i + 1] - p[i - 1]), n = Math.max(1, Math.ceil(d / passo)); for (let k = 1; k <= n; k++) r.push(p[i - 2] + (p[i] - p[i - 2]) * k / n, p[i - 1] + (p[i + 1] - p[i - 1]) * k / n); } return r; };
const aoSeg = (x, y, a, b, c, d) => { const L = (c - a) ** 2 + (d - b) ** 2, t = L ? Math.max(0, Math.min(1, ((x - a) * (c - a) + (y - b) * (d - b)) / L)) : 0; return Math.hypot(x - a - t * (c - a), y - b - t * (d - b)); };
/** Pedaços que sobram do traço depois de a borracha passar pelo caminho `g`. null se ela não encostou. */
export const partir = (o, g, raio) => { const p = absoluto(o), R = raio + o.esp / 2, q = denso(p, Math.max(.5, raio / 3)); let tocou = false, at = []; const l = []; for (let i = 0; i < q.length; i += 2) { let some = false; for (let k = 0; k < Math.max(1, g.length - 1) && !some; k++) { const a = g[k], b = g[k + 1] ?? a; some = aoSeg(q[i], q[i + 1], ...a, ...b) < R; } if (some) { tocou = true; if (at.length > 2) l.push(at); at = []; } else at.push(r1(q[i]), r1(q[i + 1])); } if (at.length > 2) l.push(at); return tocou ? l : null; };
/** Segura a reta em 0, 45 e 90 graus quando está perto. */
export const reto = (x0, y0, x, y) => { const a = Math.atan2(y - y0, x - x0), p = Math.PI / 4, k = Math.round(a / p) * p, d = Math.hypot(x - x0, y - y0); return Math.abs(a - k) < .18 ? [x0 + Math.cos(k) * d, y0 + Math.sin(k) * d] : [x, y]; };

// ---- régua: posição do centro e ângulo em pixels da tela
export const LARG = 560, ALT = 74;
export const desenhaRegua = r => { const g = sv('g', { class: 'regua', transform: `translate(${r.x} ${r.y}) rotate(${r.a})`, role: 'img', 'aria-label': `Régua a ${Math.round(r.a)} graus` }); g.append(sv('rect', { x: -LARG / 2, y: -ALT / 2, width: LARG, height: ALT, rx: 4, fill: '#f7f7f7d9', stroke: '#8a8a8a' })); let d = ''; for (let i = 0; i <= LARG; i += 10) { const h = i % 50 ? 7 : 14, x = i - LARG / 2; d += `M${x} ${-ALT / 2}v${h}M${x} ${ALT / 2}v${-h}`; } g.append(sv('path', { d, stroke: '#616161', fill: 'none' })); const t = sv('text', { 'text-anchor': 'middle', y: 5, 'font-size': 14, fill: '#1f1f1f' }); t.textContent = `${Math.round(((r.a % 180) + 180) % 180)}°`; g.append(t); return g; };
/** De que lado da régua o risco começou: -1, 1 ou 0 quando longe dela. */
export const lado = (r, x, y) => { const a = -r.a * Math.PI / 180, dx = x - r.x, dy = y - r.y, lx = dx * Math.cos(a) - dy * Math.sin(a), ly = dx * Math.sin(a) + dy * Math.cos(a); return Math.abs(lx) > LARG / 2 + 10 ? 0 : Math.abs(ly + ALT / 2) < 22 ? -1 : Math.abs(ly - ALT / 2) < 22 ? 1 : 0; };
/** Traz o ponto da tela para a borda da régua, com a folga da espessura. */
export const naRegua = (r, l, x, y, folga) => { const a = -r.a * Math.PI / 180, dx = x - r.x, dy = y - r.y, lx = Math.max(-LARG / 2, Math.min(LARG / 2, dx * Math.cos(a) - dy * Math.sin(a))), ly = l * (ALT / 2 + folga); return [r.x + lx * Math.cos(-a) - ly * Math.sin(-a), r.y + lx * Math.sin(-a) + ly * Math.cos(-a)]; };

// ---- desenho vira forma
const caixaDos = l => { let a = [1 / 0, 1 / 0, -1 / 0, -1 / 0]; for (const t of l) for (let i = 0; i < t.p.length; i += 2) a = [Math.min(a[0], t.p[i]), Math.min(a[1], t.p[i + 1]), Math.max(a[2], t.p[i]), Math.max(a[3], t.p[i + 1])]; return { x: a[0], y: a[1], l: a[2] - a[0], a: a[3] - a[1] }; }, daForma = (f, ...p) => p;
'''
fim='''
/** Objeto do Quadro que o desenho quis ser, ou null. `p` são pontos no quadro. */
export const virar = (p, estilo) => {
  const r = reconhecer(p); if (!r) return null; const b = caixaDos([{ p }]);
  if (r.f === 'reta' || r.f === 'seta') { const [x0, y0, x, y] = r.p, [a, c] = reto(x0, y0, x, y); return { tipo: 'conector', de: { x: r1(x0), y: r1(y0) }, para: { x: r1(a), y: r1(c) }, estilo: 'reta', pontas: r.f === 'seta' ? 'fim' : 'nenhuma', ...estilo }; }
  let { x, y, l: w, a: h } = b; if (['elipse', 'retangulo', 'losango'].includes(r.f) && Math.abs(w - h) < Math.max(w, h) * .12) { const m = (w + h) / 2; x += (w - m) / 2; y += (h - m) / 2; w = h = m; } const o = { tipo: 'forma', forma: r.f, x: r1(x), y: r1(y), w: r1(w), h: r1(h), cor: '', ...estilo };
  // Triângulo com a base em cima fica de cabeça para baixo.
  if (r.f === 'triangulo') { const ys = [r.p[1], r.p[3], r.p[5]].sort((a, b) => a - b); if (ys[1] - ys[0] < ys[2] - ys[1]) o.giro = 180; } return o;
};
'''
s=base+rec+fim
s=s.replace("import { el } from './comum.js';\n",'')
open('docs/more/novo/quadro/tinta.js','w',encoding='utf8',newline='\n').write(s)
