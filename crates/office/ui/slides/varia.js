// Opções de efeito das transições (direção, eixo, sentido, raios). Devolve [[elemento, quadros-chave]] ou nada quando vale o desenho padrão.
const pol = v => `polygon(${v.map(p => `${p[0]}% ${p[1]}%`).join(',')})`, giro = a => [50 + 90 * Math.sin(a), 50 - 90 * Math.cos(a)];
const num = '(-?[\\d.]+)', re = (s, f) => new RegExp(s.replace(/#/g, num), f ?? 'g');
/** Espelha um quadro-chave na horizontal: o movimento passa para o outro lado e o conteúdo não vira. */
const espelha = q => { const r = { ...q }; if (q.transform && q.transform !== 'none') r.transform = `scaleX(-1) ${q.transform} scaleX(-1)`; if (q.transformOrigin) r.transformOrigin = q.transformOrigin.replace(re('^#(%?)'), (_, x, p) => 100 - x + (p || '%')); if (q.clipPath?.startsWith('polygon')) r.clipPath = q.clipPath.replace(re('#% #%'), (_, x, y) => `${100 - x}% ${y}%`); return r; };
/** Troca os eixos: o que ia para a esquerda sobe; com `volta`, desce. */
const deita = (q, volta) => { const s = volta ? -1 : 1, r = { ...q }; if (q.transform) r.transform = q.transform.replace(re('translateX\\(#%\\)'), (_, x) => `translateY(${x * s}%)`).replace(re('rotateY\\(#deg\\)'), (_, x) => `rotateX(${-x * s}deg)`); if (q.transformOrigin) { const [x] = q.transformOrigin.match(/[\d.]+/); r.transformOrigin = `50% ${volta ? 100 - x : x}%`; } return r; };
/** Direção para as transições que só foram desenhadas da direita para a esquerda. */
export const orienta = (v, dir) => dir === 'dir' ? v.map(([e, q, o]) => [e, q.map(espelha), o]) : dir === 'cima' || dir === 'baixo' ? v.map(([e, q, o]) => [e, q.map(k => deita(k, dir === 'baixo')), o]) : v;
const DIAG = { ec: [1, 1], dc: [-1, 1], eb: [1, -1], db: [-1, -1] };
export const varia = (tp, dir, n, a) => {
  const op = [{ opacity: 0 }, { opacity: 1 }], cima = () => n.after(a), fora = (d, k) => `translate(${d[0] * k * 100}%,${d[1] * k * 100}%)`, d = DIAG[dir];
  switch (tp) {
    case 'cobrir': return d && [[n, [{ transform: fora(d, 1) }, { transform: 'none' }]]];
    case 'descobrir': return d && (cima(), [[a, [{ transform: 'none' }, { transform: fora(d, -1) }]]]);
    case 'esmaecer': return dir === 'preto' && [[a, [{ opacity: 1 }, { opacity: 0, offset: .5 }, { opacity: 0 }]], [n, [{ opacity: 0 }, { opacity: 0, offset: .5 }, { opacity: 1 }]]];
    case 'recortar': return dir === 'preto' && [[a, [{ opacity: 1 }, { opacity: 0, offset: .01 }, { opacity: 0 }]], [n, [{ opacity: 0 }, { opacity: 0, offset: .5 }, { opacity: 1, offset: .51 }, { opacity: 1 }]]];
    case 'dividir': { const h = dir?.[0] === 'h', m = h ? 'inset(50% 0)' : 'inset(0 50%)'; return dir?.[1] === 'd' ? (cima(), [[a, [{ clipPath: 'inset(0 0)' }, { clipPath: m }]]]) : h && [[n, [{ clipPath: m }, { clipPath: 'inset(0 0)' }]]]; }
    case 'zoom': return dir === 'out' && (cima(), [[a, [{ transform: 'none', opacity: 1 }, { transform: 'scale(.2)', opacity: 0 }]]]);
    case 'portas': return dir === 'horz' && [[n, [{ clipPath: 'inset(50% 0)', transform: 'scale(.7)' }, { clipPath: 'inset(0 0)', transform: 'none' }]]];
    case 'relogio': { if (!dir) return null; const r = +dir.slice(1) || 1, s = dir === 'anti' ? -1 : 1, P = 2 * Math.PI / r; return [[n, Array.from({ length: 17 }, (_, i) => { const p = []; for (let k = 0; k < r; k++) { p.push([50, 50]); for (let j = 0; j <= 16; j++) p.push(giro(s * (k + Math.min(i, j) / 16) * P)); } p.push([50, 50]); return { clipPath: pol(p) }; })]]; }
    case 'ondulacao': return d && [[n, [{ ...op[0], transform: 'scale(1.15)', filter: 'blur(6px)' }, { opacity: 1, transform: 'scale(.99)', filter: 'blur(1px)', offset: .7 }, { ...op[1], transform: 'none', filter: 'none' }].map(q => ({ ...q, transformOrigin: `${50 + d[0] * 50}% ${50 + d[1] * 50}%` }))]];
    case 'voar': { if (!dir) return null; const f = dir.startsWith('out'), x = n.querySelector('svg > g'), y = a?.querySelector('svg > g'), s = dir.endsWith('salto'); const e = [{ transform: `scale(${f ? 1.8 : .4})`, opacity: 0 }, ...(s ? [{ transform: `scale(${f ? .94 : 1.06})`, opacity: 1, offset: .75 }] : []), { transform: 'none', opacity: 1 }], z = [{ transform: 'none', opacity: 1 }, { transform: `scale(${f ? .4 : 1.8})`, opacity: 0 }]; for (const g of [x, y]) if (g) g.style.transformOrigin = '50% 50%', g.style.transformBox = 'view-box'; return [[n, [{ opacity: 0 }, { opacity: 1, offset: .35 }, { opacity: 1 }]], ...(x ? [[x, e]] : []), ...(y ? [[y, z]] : [])]; }
    case 'revelarSuave': { if (!dir) return null; const s = dir.endsWith('dir') ? -1 : 1, p = dir[0] === 'p'; return [[n, [{ opacity: 0, transform: `translateX(${4 * s}%)` }, ...(p ? [{ opacity: 0, transform: `translateX(${4 * s}%)`, offset: .5 }] : []), { opacity: 1, transform: 'none' }]], [a, [{ opacity: 1 }, { opacity: 0, offset: .5 }, { opacity: 0 }]]]; }
    case 'trocar': { const s = dir === 'dir' ? -1 : 1, P = 'perspective(1400px) '; return [[n, [{ transform: `${P}translateX(${20 * s}%) translateZ(-400px) rotateY(${-20 * s}deg)`, zIndex: 0 }, { transform: `${P}translateX(${60 * s}%) translateZ(-200px) rotateY(${-10 * s}deg)`, zIndex: 0, offset: .5 }, { transform: `${P}translateX(${59 * s}%) translateZ(-190px) rotateY(${-10 * s}deg)`, zIndex: 2, offset: .51 }, { transform: 'none', zIndex: 2 }]], [a, [{ transform: 'none', opacity: 1 }, { transform: `${P}translateX(${-60 * s}%) translateZ(-200px) rotateY(${10 * s}deg)`, opacity: 1, offset: .5 }, { transform: `${P}translateX(${-20 * s}%) translateZ(-400px) rotateY(${20 * s}deg)`, opacity: 0 }]]]; }
  }
  return null;
};
/** Transições por pedaços: [colunas, linhas, atraso, vertical]. */
export const grade = (tp, dir) => {
  switch (tp) {
    case 'xadrez': return [8, 6, (x, y) => (x + y) % 2 ? .5 : 0, dir === 'vert']; case 'persianas': return dir === 'horz' ? [1, 6, () => 0, true] : [8, 1, () => 0];
    case 'barras': return dir === 'horz' ? [1, 40, (x, y) => (y * 7) % 11 / 22, true] : [40, 1, x => (x * 13) % 11 / 22]; case 'pente': return dir === 'vert' ? [24, 1, x => x % 2 * .2, true] : [1, 24, (x, y) => y % 2 * .2];
    case 'brilhos': { const l = dir?.[0] === 'l', k = l ? dir.slice(1) : dir || 'esq', n = l ? 14 : 18, m = l ? 10 : 12, u = { esq: (x, y) => (n - x) / n + (y % 3) / 9, dir: (x, y) => x / n + (y % 3) / 9, cima: (x, y) => (m - y) / m + (x % 3) / 9, baixo: (x, y) => y / m + (x % 3) / 9 }[k]; return [n, m, (x, y) => u(x, y) / 2.6]; }
    case 'quadriculado': { const f = dir?.endsWith('out'), p = dir?.[0] === 'p', [nx, ny] = p ? [18, 12] : [24, 3]; return [nx, ny, (x, y) => { const r = Math.min(1, Math.hypot((x + .5) / nx - .5, (y + .5) / ny - .5) * 1.42); return (f ? r : 1 - r) / 2; }, !p]; }
  }
  return null;
};
