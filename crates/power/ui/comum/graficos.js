// Quadro de gráfico do app Dados: desenho, dica, clique numa parte e detalhamento com trilha.
import { callEm, el, icon } from './pw.js';
const hex = v => { const e = el('i', { style: `color:var(${v})`, hidden: true }); document.body.append(e); const m = getComputedStyle(e).color.match(/[\d.]+/g)?.map(Number) ?? [0, 0, 0]; e.remove(); const u = /srgb/.test(getComputedStyle(document.body).color) && m.every(x => x <= 1) ? 255 : 1; return '#' + m.slice(0, 3).map(x => Math.round(x * u).toString(16).padStart(2, '0')).join(''); };
export const TIPOS = [['colunas', 'Colunas'], ['barras', 'Barras'], ['area', 'Área'], ['linha', 'Linha'], ['pizza', 'Pizza'], ['rosca', 'Rosca'], ['funil', 'Funil']];
export const junta = (...fs) => { const c = fs.flat().filter(f => f && (f.condicoes?.length || f.coluna || f.relacionada)); return c.length ? { juncao: 'e', condicoes: c } : null; };

/** tabela; pega(): id ou definição; pede(): { exibicao, filtro }; acoes(ponto, q): botões do ponto escolhido; clicar(ponto, q): troca o clique padrão. */
export const quadro = ({ tabela, pega, pede = () => ({}), largura = 640, altura = 320, acoes, clicar, fim, titulo = true }) => {
  const no = el('div', { class: 'quadro', 'data-quadro': tabela }), dica = el('div', { class: 'dica-g', hidden: true }), corpo = el('div', { class: 'corpo-g' }), pe = el('div', { class: 'ponto-g', hidden: true }), tr = el('nav', { class: 'trilha-g', 'aria-label': 'Detalhamento', hidden: true }); let seq = 0;
  const q = {
    no, tabela, trilha: [], ponto: null, dados: null,
    filtro: (com = true) => junta(pede().filtro, ...q.trilha.map(t => t.filtro), com ? q.ponto?.filtro : null),
    escolhe: p => { q.ponto = p; corpo.querySelectorAll('.m').forEach(m => m.classList.toggle('fora', !!p && !(+m.dataset.i === p.i && (p.s == null || +m.dataset.s === p.s)))); pe.hidden = !p || !acoes; if (p && acoes) pe.replaceChildren(el('span', {}, el('b', {}, p.rotulo), ' · ' + p.texto), ...acoes(p, q)); },
    detalha: (def) => { q.trilha.push({ filtro: q.ponto.filtro, rotulo: q.ponto.rotulo, def }); q.ponto = null; return q.atualiza(); },
    volta: n => { q.trilha.length = n; q.ponto = null; return q.atualiza(); },
    atualiza: async () => {
      const s = ++seq, g = q.trilha.at(-1)?.def ?? pega(); if (!g) { corpo.replaceChildren(el('p', { class: 'vazio' }, 'Escolha um gráfico.')); return; }
      try {
        const p = pede(), f = q.filtro(false), r = await callEm('dados', 'grafico_calcular', { tabela, grafico: g, ...(p.exibicao ? { exibicao: p.exibicao } : {}), ...(p.inativos ? { inativos: p.inativos } : {}), ...(f ? { filtro: f } : {}), largura, altura, tema: { texto: hex('--fg'), fundo: hex('--card') } }); if (s !== seq) return;
        q.dados = r; const svg = document.importNode(new DOMParser().parseFromString(r.svg, 'image/svg+xml').documentElement, true); svg.setAttribute('role', 'img'); svg.setAttribute('aria-label', r.titulo + ': ' + r.grupos.map(x => `${x.grupo} ${x.texto ?? ''}`).join(', ')); svg.removeAttribute('height'); svg.removeAttribute('width');
        if (r.definicao.cores && r.series.length === 1 && !['pizza', 'rosca'].includes(r.definicao.tipo)) svg.querySelectorAll('.m').forEach(m => { const c = r.grupos[m.dataset.i]?.cor; if (c && m.getAttribute('fill')) m.setAttribute('fill', c); });
        const pt = m => { const i = +m.dataset.i, k = +m.dataset.s || 0, x = r.grupos[i]; if (!x) return null; const dois = r.filtros_series.length; return { i, s: r.series.length > 1 ? k : null, rotulo: x.grupo + (dois ? ' · ' + r.series[k] : ''), texto: (dois ? '' : r.series[k] + ': ') + (x.textos[k] ?? '—'), filtro: dois ? { juncao: 'e', condicoes: [x.filtro, r.filtros_series[k]] } : x.filtro }; };
        svg.querySelectorAll('.m').forEach(m => { const p = pt(m); if (!p) return; m.setAttribute('tabindex', '0'); m.setAttribute('role', 'button'); m.setAttribute('aria-label', `${p.rotulo}, ${p.texto}`); const vai = () => clicar ? clicar(p, q) : q.escolhe(q.ponto?.i === p.i && q.ponto?.s === p.s ? null : p);
          m.addEventListener('click', vai); m.addEventListener('keydown', e => { if (e.key === 'Enter' || e.key === ' ') { e.preventDefault(); vai(); } });
          m.addEventListener('pointermove', e => { dica.replaceChildren(el('b', {}, p.rotulo), el('span', {}, p.texto)); dica.hidden = false; const b = no.getBoundingClientRect(); dica.style.left = Math.max(0, Math.min(e.clientX - b.left + 12, b.width - dica.offsetWidth - 4)) + 'px'; dica.style.top = Math.max(0, e.clientY - b.top - dica.offsetHeight - 8) + 'px'; }); m.addEventListener('pointerleave', () => { dica.hidden = true; }); });
        corpo.replaceChildren(...(titulo ? [el('h3', {}, r.titulo)] : []), svg, ...(r.cortado ? [el('small', {}, `Mostrando ${r.grupos.length} de ${r.categorias} grupos`)] : []));
        tr.hidden = !q.trilha.length; tr.replaceChildren(...(q.trilha.length ? [el('button', { type: 'button', class: 'lk', onclick: () => q.volta(0) }, 'Início'), ...q.trilha.flatMap((t, i) => [icon('chevron_right'), i === q.trilha.length - 1 ? el('b', {}, t.rotulo) : el('button', { type: 'button', class: 'lk', onclick: () => q.volta(i + 1) }, t.rotulo)])] : [])); q.escolhe(null); fim?.(r, q);
      } catch (e) { if (s === seq) { q.dados = null; corpo.replaceChildren(el('p', { class: 'erro' }, e.message)); fim?.(null, q); } }
    },
  };
  no.append(tr, corpo, pe, dica); q.atualiza(); return q;
};
