// Segmentações: lista, suspensa, botões, limites com controle deslizante, período relativo, calendário, hierarquia e entrada digitada.
import * as so from '/shared/so.js';
import { el, icon, button, cmd, ib, form, toast, espera, val, secao, prop, $, $$ } from './pw.js';
import { E } from './estado.js';
import { salvaV, umVisual, pg, limpo, desenhar, repinta, tituloV, resumoF, muda } from './bi.js';

const J = x => JSON.stringify(x), erro = e => toast(e.message, 'error');
export const ESTILOS = [['lista', 'Lista vertical'], ['suspensa', 'Lista suspensa'], ['blocos', 'Blocos'], ['botoes', 'Botões'], ['intervalo', 'Entre'], ['antes', 'Antes ou menor que'], ['depois', 'Depois ou maior que'], ['relativa', 'Data relativa'], ['hora', 'Hora relativa'], ['data', 'Seletor de data'], ['entrada', 'Entrada digitada']];
const UN = [['dias', 'Dias'], ['semanas', 'Semanas'], ['semanas_cal', 'Semanas (calendário)'], ['meses', 'Meses'], ['meses_cal', 'Meses (calendário)'], ['trimestres', 'Trimestres'], ['anos', 'Anos'], ['anos_cal', 'Anos (calendário)']], UH = [['minutos', 'Minutos'], ['horas', 'Horas']], QD = [['ultimo', 'Último'], ['este', 'Este'], ['proximo', 'Próximo']];
export const OPT = [['contem_todos', 'contém todos'], ['contem_algum', 'contém algum'], ['nao_contem', 'não contém nenhum'], ['comeca', 'começa com'], ['nao_comeca', 'não começa com'], ['e', 'é'], ['nao_e', 'não é']];
export const PERIODO = { UN, UH, QD };
const sel = (rot, ops, v, mud) => el('select', { class: 'input', 'aria-label': rot, onchange: e => mud(e.target.value) }, ops.map(([k, r]) => el('option', { value: k, selected: k === v }, r)));

/** Com um botão "Aplicar" na página, as escolhas esperam por ele. */
export const temAplicar = () => !!E.doc.opcoes?.aplicar_seg || pg().visuais.some(v => v.acao === 'aplicar' && !v.oculto);
export const filtroDe = v => { const p = E.pendSeg?.[v.id]; return p !== undefined ? p : v.filtro; };
export async function gravaSeg(v, filtro, mais = {}) {
  if (temAplicar()) { (E.pendSeg ??= {})[v.id] = filtro; await repinta(v); so.refresh(); for (const b of pg().visuais.filter(x => x.acao === 'aplicar')) repinta(b); return; }
  return salvaV({ id: v.id, filtro, ...mais });
}
export async function aplicaPendentes() { const p = E.pendSeg ?? {}; E.pendSeg = {}; const l = Object.entries(p).filter(([id]) => pg().visuais.some(v => v.id === id)).map(([id, filtro]) => ({ id, filtro })); if (l.length) await salvaV(l); }
export const haPendentes = () => Object.keys(E.pendSeg ?? {}).some(id => pg().visuais.some(v => v.id === id));

const foto = g => el('img', { class: 'seg-img', [g.startsWith('data:') ? 'src' : 'data-url']: g, alt: '' });
const estilo = (v, n) => { const f = v.formato ?? {}, s = n.style; for (const [k, c] of [['seg_cor', '--sc'], ['seg_fundo', '--sf'], ['seg_sel', '--ss'], ['seg_sel_texto', '--st'], ['seg_borda', '--sb'], ['seg_trilho', '--sr']]) if (f[k]) s.setProperty(c, f[k]); if (f.seg_tamanho) s.fontSize = f.seg_tamanho + 'px'; if (f.seg_fonte) s.fontFamily = f.seg_fonte; return n; };

export function segmentacao(v, d) {
  if (Array.isArray(d.medidas)) d.medidas = Object.fromEntries(d.medidas.map(([x, t]) => [J(x), t]));
  const f = v.formato ?? {}, est = f.estilo ?? 'lista', n = d.hier && !['suspensa'].includes(est) ? hier(v, d) : ({ intervalo: limites, antes: limites, depois: limites, relativa: relativa, hora: relativa, data: calendario, entrada, botoes: lista, blocos: lista, suspensa, lista }[est] ?? lista)(v, d, est);
  if (f.seg_resumo) { const x = filtroDe(v); n.prepend(el('div', { class: 'seg-res' }, x ? resumoF(x) : 'Tudo')); } return estilo(v, n);
}

// ---------- itens ----------
const escolhidos = v => { const x = filtroDe(v); return x?.op === 'em' ? x.valor : []; };
const campo = (v, d) => v.formato?.valores_campo ? d.campo : v.campos.eixo[0];
function alternador(v, d) {
  const f = v.formato ?? {}, on = new Set(escolhidos(v).map(J)), un = f.unica;
  const grava = l => gravaSeg(v, l?.length ? { ...limpo(campo(v, d)), op: 'em', valor: l } : null).catch(erro);
  const alt = (x, e) => {
    const j = J(x), at = escolhidos(v), tem = on.has(j);
    if (un || f.seg_ctrl && !(e?.ctrlKey || e?.metaKey)) { if (tem && at.length === 1 && f.seg_forcar) return repinta(v); return grava(tem && at.length === 1 ? [] : [x]); }
    const l = tem ? at.filter(y => J(y) !== j) : [...at, x]; if (!l.length && f.seg_forcar) return repinta(v); return grava(l);
  };
  return { on, grava, alt, un };
}
const busca = (v, d, n) => v.formato?.seg_busca !== false && v.formato?.seg_busca !== 'nao' && (v.formato?.seg_busca === 'sim' || n > 8 || E.busca2?.[v.id] != null) ? el('input', { class: 'input busca', placeholder: 'Pesquisar', 'aria-label': 'Pesquisar ' + d.nome, value: E.busca2?.[v.id] ?? '', oninput: espera(async e => { (E.busca2 ??= {})[v.id] = e.target.value; await repinta(v); $(`[data-vis="${v.id}"] .busca`)?.focus(); }, 300), onpaste: e => colaValores(v, d, e) }) : null;
/** Valores copiados de uma planilha marcam os itens de mesmo nome. */
async function colaValores(v, d, e) { const t = e.clipboardData?.getData('text/plain') ?? ''; if (!/[\n\t;]/.test(t.trim())) return; e.preventDefault(); await marcaTexto(v, d, t); }
async function marcaTexto(v, d, t) { const q = new Set(t.split(/[\r\n\t;]+/).map(x => x.trim().toLowerCase()).filter(Boolean)), l = d.itens.filter(([x, r]) => q.has(String(r).toLowerCase()) || q.has(String(x).toLowerCase())).map(x => x[0]); if (!l.length) throw new Error('Nenhum item com esses nomes'); delete E.busca2?.[v.id]; await gravaSeg(v, { ...limpo(campo(v, d)), op: 'em', valor: l }); toast(`${l.length} de ${q.size} valores marcados`); }
function lista(v, d, est) {
  const f = v.formato ?? {}, { on, grava, alt, un } = alternador(v, d); let it = d.itens; if (f.seg_marcados && on.size) it = [...it.filter(x => on.has(J(x[0]))), ...it.filter(x => !on.has(J(x[0])))];
  if (est === 'blocos' || est === 'botoes') {
    const b = est === 'botoes', col = f.seg_layout === 'vertical' ? 1 : f.seg_layout === 'horizontal' ? it.length || 1 : +f.seg_colunas || Math.max(1, Math.round((v.w - 18) / 130));
    return el('div', { class: 'seg' }, b ? busca(v, d, d.total) : null, el('div', { class: b ? 'botoes' : 'blocos', style: b ? `grid-template-columns:repeat(${col},${f.seg_fixo ? (+f.seg_largura || 120) + 'px' : 'minmax(0,1fr)'});gap:${f.seg_espaco ?? 6}px${f.seg_fixo && f.seg_altura ? ';grid-auto-rows:' + f.seg_altura + 'px' : ''}` : null },
      it.map(([x, r, g], i) => el('button', { 'aria-pressed': on.has(J(x)), class: g ? 'com-img' : null, title: r, onclick: e => alt(x, e) }, g ? foto(g) : null, g && !b ? null : el('span', {}, r), b && d.medidas ? el('small', {}, d.medidas[J(x)] ?? '') : null))));
  }
  const tudo = f.seg_tudo && !un && !E.busca2?.[v.id] ? el('label', { class: 'tudo' }, el('input', { type: 'checkbox', checked: on.size > 0 && on.size === d.itens.length, onclick: () => grava(on.size === d.itens.length ? [] : d.itens.map(x => x[0])) }), 'Selecionar tudo') : null;
  if (tudo) $('input', tudo).indeterminate = on.size > 0 && on.size < d.itens.length;
  return el('div', { class: 'seg' }, busca(v, d, d.total), tudo, it.map(([x, r, g]) => el('label', {}, el('input', { type: un ? 'radio' : 'checkbox', name: v.id, checked: on.has(J(x)), onclick: e => alt(x, e), 'aria-label': g ? String(r).slice(0, 80) : null }), g ? foto(g) : r)));
}
function suspensa(v, d) {
  const { on, grava } = alternador(v, d); if (d.hier) return el('details', { class: 'seg susp' }, el('summary', { class: 'input' }, filtroDe(v) ? resumoF(filtroDe(v)) : 'Todos'), el('div', { class: 'susp-l' }, hier(v, d)));
  return el('div', { class: 'seg' }, el('select', { class: 'input', 'aria-label': d.nome, onchange: e => grava(e.target.value === '' ? [] : [d.itens[+e.target.value][0]]) }, v.formato?.seg_forcar && on.size ? null : el('option', { value: '' }, 'Todos'), d.itens.map(([x, r], i) => el('option', { value: i, selected: on.has(J(x)) }, r))));
}

// ---------- hierarquia ----------
function hier(v, d) {
  const f = v.formato ?? {}, x = filtroDe(v), marc = (x?.campos ? x.valores : []), ab = (E.segAb ??= {})[v.id] ??= new Set(), ic = { mais: ['subtract_square', 'add_square'], acento: ['caret_down', 'caret_right'] }[f.seg_icone] ?? ['chevron_down', 'chevron_right'];
  const pref = (a, b) => a.length <= b.length && a.every((y, i) => J(y) === J(b[i])), prof = d.campos.length;
  const grava = l => gravaSeg(v, l.length ? { campos: d.campos, valores: l } : null).catch(erro);
  const alt = (cam, no) => { const tem = marc.some(m => pref(m, cam)); if (f.unica) return grava(tem ? [] : [cam]); if (!tem) return grava([...marc.filter(m => !pref(cam, m)), cam]);
    // tirar um filho de um pai marcado: os irmãos continuam
    let l = marc.filter(m => !pref(m, cam) || J(m) === J(cam) ? J(m) !== J(cam) : false); const pai = marc.find(m => pref(m, cam) && m.length < cam.length); if (pai) { let ns = d.hier; for (const y of pai) ns = ns.find(z => J(z.c) === J(y)).f; for (let i = pai.length; i < cam.length; i++) { for (const z of ns) if (J(z.c) !== J(cam[i])) l.push([...cam.slice(0, i), z.c]); ns = ns.find(z => J(z.c) === J(cam[i])).f; } } if (!l.length && f.seg_forcar) return repinta(v); return grava(l); };
  const linhas = (ns, cam, nv) => ns.flatMap(z => { const c = [...cam, z.c], k = J(c), folha = nv === prof - 1, aberto = ab.has(k) || !!E.busca2?.[v.id], on = marc.some(m => pref(m, c)), meio = !on && marc.some(m => pref(c, m)); const i = el('input', { type: f.unica ? 'radio' : 'checkbox', name: v.id, checked: on, disabled: !!f.seg_finais && !folha, 'aria-label': z.r, onclick: () => alt(c, z) }); i.indeterminate = meio;
    return [el('div', { class: 'hl', role: 'treeitem', 'aria-level': nv + 1, 'aria-expanded': folha ? null : aberto, style: `padding-left:${nv * (f.seg_recuo ?? 16)}px` }, folha ? el('span', { class: 'esp' }) : el('button', { class: 'abre', title: aberto ? 'Fechar' : 'Abrir', 'aria-label': `${aberto ? 'Fechar' : 'Abrir'} ${z.r}`, onclick: () => { aberto ? ab.delete(k) : ab.add(k); repinta(v); } }, icon(ic[aberto ? 0 : 1])), el('label', {}, i, z.r)), ...(aberto && !folha ? linhas(z.f, c, nv + 1) : [])]; });
  return el('div', { class: 'seg', role: 'tree' }, busca(v, d, d.total), linhas(d.hier, [], 0));
}

// ---------- limites ----------
const dia = x => x == null ? '' : String(x).slice(0, 10), serie = x => Date.UTC(+x.slice(0, 4), +x.slice(5, 7) - 1, +x.slice(8, 10)) / 864e5, deSerie = n => new Date(n * 864e5).toISOString().slice(0, 10);
function limites(v, d, est) {
  const dt = d.tipo.startsWith('data'), x = filtroDe(v), a = x?.op === 'entre' ? x.valor : [null, null], min = dt ? dia(d.minimo) : d.minimo, max = dt ? dia(d.maximo) : d.maximo, quer = est === 'antes' ? [1] : est === 'depois' ? [0] : [0, 1];
  const at = [0, 1].map(k => { const y = a[k] ?? (k ? max : min) ?? ''; return dt ? dia(y) : y; });
  const grava = l => { l = l.map(y => y === '' || y == null ? null : dt ? y : +y); if (min != null && max != null && min !== '') l = l.map(y => y == null ? y : y < min ? min : y > max ? max : y); if (l[0] != null && l[1] != null && l[0] > l[1]) l = [l[1], l[0]]; if (est === 'antes') l[0] = null; if (est === 'depois') l[1] = null; if (dt && l[1] && d.tipo === 'datahora') l[1] += 'T23:59:59'; return gravaSeg(v, l[0] == null && l[1] == null ? null : { ...limpo(campo(v, d)), op: 'entre', valor: l }).catch(erro); };
  const cx = quer.map(k => el('input', { class: 'input', type: dt ? 'date' : 'number', step: 'any', 'aria-label': k ? 'Até' : 'De', value: at[k], onchange: () => { const l = [null, null]; quer.forEach((q, i) => { l[q] = cx[i].value; }); grava(l); } }));
  const n = el('div', { class: 'seg' }, el('div', { class: 'faixa' }, cx.length > 1 ? [cx[0], 'a', cx[1]] : cx));
  if (v.formato?.seg_deslizante !== false && min != null && max != null && min !== '' && min !== max && v.h > 90) {
    const p = y => dt ? serie(y) : +y, z = y => dt ? deSerie(y) : y, lo = p(min), hi = p(max), int = dt || v.formato?.seg_inteiro || d.tipo === 'inteiro', tr = el('i'), pinta = () => { const w = rs.map(r => (+r.value - lo) / (hi - lo)), [i, f] = est === 'antes' ? [0, w[0]] : est === 'depois' ? [w[0], 1] : [Math.min(...w), Math.max(...w)]; tr.style.setProperty('--a', i); tr.style.setProperty('--b', f); };
    const rs = quer.map((k, i) => el('input', { type: 'range', min: lo, max: hi, step: int ? 1 : (hi - lo) / 200, value: p(at[k]), 'aria-label': k ? 'Fim do intervalo' : 'Início do intervalo', oninput: e => { if (int && !dt) e.target.value = Math.round(+e.target.value); cx[i].value = dt ? z(+e.target.value) : +(+e.target.value).toFixed(2); pinta(); }, onchange: () => { const l = [null, null]; quer.forEach((q, j) => { l[q] = z(dt ? +rs[j].value : +(+rs[j].value).toFixed(int ? 0 : 2)); }); grava(l); } }));
    n.append(el('div', { class: 'desl', onpointerdown: e => e.stopPropagation() }, tr, rs)); pinta();
  }
  return n;
}

// ---------- período relativo ----------
function relativa(v, d, est) {
  const x = filtroDe(v), h = est === 'hora', r = x?.op === 'relativo' ? x.valor : null, at = { quando: 'ultimo', n: 1, unidade: h ? 'horas' : 'dias', incluir_hoje: true, ancora: v.formato?.seg_ancora || 'hoje', desloc: v.formato?.seg_desloc || 0, ...r };
  const grava = m => { Object.assign(at, m); return gravaSeg(v, at.n > 0 ? { ...limpo(campo(v, d)), op: 'relativo', valor: { ...at } } : null).catch(erro); };
  return el('div', { class: 'seg' }, el('div', { class: 'faixa rel' }, sel('Período', [['', '(tudo)'], ...QD], r ? at.quando : '', q => q ? grava({ quando: q }) : gravaSeg(v, null).catch(erro)), at.quando === 'este' ? null : el('input', { class: 'input qt', type: 'number', min: 1, 'aria-label': 'Quantidade', value: at.n, onchange: e => grava({ n: Math.max(1, Math.round(+e.target.value) || 1) }) }), sel('Unidade', h ? UH : UN, at.unidade, u => grava({ unidade: u }))), h || at.quando === 'este' || at.unidade.endsWith('_cal') ? null : el('label', {}, el('input', { type: 'checkbox', checked: at.incluir_hoje !== false, onclick: e => grava({ incluir_hoje: e.target.checked }) }), 'Incluir hoje'));
}

// ---------- calendário ----------
function calendario(v, d) {
  const f = v.formato ?? {}, x = filtroDe(v), a = x?.op === 'entre' ? x.valor.map(dia) : [null, null], anc = f.seg_ancora === 'primeira' ? dia(d.minimo) : f.seg_ancora === 'ultima' ? dia(d.maximo) : (t => `${t.getFullYear()}-${String(t.getMonth() + 1).padStart(2, '0')}-${String(t.getDate()).padStart(2, '0')}`)(new Date()), base = deSerie(serie(anc || deSerie(0)) + (+f.seg_desloc || 0)), mes = (E.segMes ??= {})[v.id] ??= (a[0] || base).slice(0, 7);
  const [y, m] = mes.split('-').map(Number), ini = Date.UTC(y, m - 1, 1) / 864e5, fim = Date.UTC(y, m, 1) / 864e5, vai = k => { const t = new Date(Date.UTC(y, m - 1 + k, 1)); E.segMes[v.id] = t.toISOString().slice(0, 7); repinta(v); };
  const poe = l => gravaSeg(v, l ? { ...limpo(campo(v, d)), op: 'entre', valor: d.tipo === 'datahora' ? [l[0], l[1] + 'T23:59:59'] : l } : null).catch(erro);
  const clica = q => { if (f.seg_um_dia) return poe([q, q]); if (!a[0] || a[0] !== a[1]) return poe([q, q]); return poe(q < a[0] ? [q, a[0]] : [a[0], q]); };
  const pronto = [['Hoje', 0, 0], ['7 dias', -6, 0], ['30 dias', -29, 0], ['Tudo', null]].filter(p => !f.seg_um_dia || p[1] === 0 || p[1] === null).map(([r, i, z]) => el('button', { class: 'btn', onclick: () => poe(i === null ? null : [deSerie(serie(base) + i), deSerie(serie(base) + z)]) }, r === 'Hoje' && f.seg_ancora && f.seg_ancora !== 'hoje' ? 'Data-base' : r));
  const cs = []; for (let q = ini - new Date(ini * 864e5).getUTCDay(); q < fim || cs.length % 7; q++) { const s = deSerie(q), dentro = q >= ini && q < fim; cs.push(el('button', { class: 'dia' + (dentro ? '' : ' fora') + (a[0] && s > a[0] && s < a[1] ? ' entre' : ''), 'aria-pressed': s === a[0] || s === a[1], 'aria-label': s.split('-').reverse().join('/'), onclick: () => clica(s) }, +s.slice(8))); }
  return el('div', { class: 'seg cal' }, el('div', { class: 'cal-t' }, el('button', { class: 'btn ib', title: 'Mês anterior', 'aria-label': 'Mês anterior', onclick: () => vai(-1) }, icon('chevron_left')), el('b', {}, new Date(Date.UTC(y, m - 1, 1)).toLocaleDateString('pt-BR', { month: 'long', year: 'numeric', timeZone: 'UTC' })), el('button', { class: 'btn ib', title: 'Próximo mês', 'aria-label': 'Próximo mês', onclick: () => vai(1) }, icon('chevron_right'))), el('div', { class: 'cal-g' }, 'DSTQQSS'.split('').map(c => el('small', {}, c)), cs), el('div', { class: 'cal-p' }, pronto));
}

// ---------- entrada digitada ----------
/** "10", ">5", "<=8" e "1-2" viram condição de número. */
export function numeroDigitado(t) { t = t.trim().replace(/\s+/g, ' '); const n = x => { const k = Number(x.trim().replace(/\.(?=\d{3}(\D|$))/g, '').replace(',', '.')); if (x.trim() === '' || isNaN(k)) throw new Error('Digite um número, um limite como >10 ou um intervalo como 1-2'); return k; }; const i = t.match(/^(-?[\d.,]+)\s*(?:-|a|\.\.)\s*(-?[\d.,]+)$/i), o = t.match(/^(>=|<=|<>|>|<|=)\s*(.+)$/), m = t.match(/^(maior|menor) que (.+)$/i); return i ? { op: 'entre', valor: [n(i[1]), n(i[2])].sort((a, b) => a - b) } : o ? { op: o[1], valor: n(o[2]) } : m ? { op: m[1].toLowerCase() === 'maior' ? '>' : '<', valor: n(m[2]) } : { op: '=', valor: n(t) }; }
export const deTexto = (op, l) => ({ contem_todos: { conds: l.map(valor => ({ op: 'contem', valor })), juncao: 'e' }, contem_algum: { conds: l.map(valor => ({ op: 'contem', valor })), juncao: 'ou' }, nao_contem: { conds: l.map(valor => ({ op: 'nao_contem', valor })), juncao: 'e' }, comeca: { conds: l.map(valor => ({ op: 'comeca', valor })), juncao: 'ou' }, nao_comeca: { conds: l.map(valor => ({ op: 'nao_comeca', valor })), juncao: 'e' }, e: { op: 'em', valor: l }, nao_e: { op: 'nao_em', valor: l } })[op];
export function entradaLivre(v) { const i = el('input', { class: 'input', 'aria-label': v.titulo || 'Texto', placeholder: v.formato?.seg_dica || 'Digite aqui', value: v.texto_entrada ?? '', onchange: e => salvaV({ id: v.id, texto_entrada: e.target.value }).catch(erro), onkeydown: e => e.stopPropagation() }); return estilo(v, el('div', { class: 'seg' }, i)); }
function entrada(v, d) {
  const num = ['inteiro', 'decimal', 'moeda', 'percentual'].includes(d.tipo), x = filtroDe(v), op = v.formato?.seg_op ?? 'contem_algum', at = x?.entrada ?? [];
  const poe = (l, o = op) => { if (!l.length) return gravaSeg(v, null).catch(erro); try { const b = limpo(campo(v, d)), cs = num ? l.map(numeroDigitado) : null; return gravaSeg(v, { ...b, entrada: l, ...(num ? { conds: cs, juncao: 'ou' } : deTexto(o, l)) }).catch(erro); } catch (e) { erro(e); } };
  const cx = el('input', { class: 'input', 'aria-label': 'Digite o filtro', value: E.segEd?.[v.id] ?? '', oninput: e => { (E.segEd ??= {})[v.id] = e.target.value; }, placeholder: v.formato?.seg_dica || (num ? 'Ex.: 10, >5 ou 1-20' : 'Digite e tecle Enter'), onkeydown: e => { e.stopPropagation(); if (e.key === 'Enter') { const l = e.target.value.split(';').map(t => t.trim()).filter(Boolean); if (l.length) { delete E.segEd?.[v.id]; poe([...at, ...l.filter(t => !at.includes(t))]); } } if (e.key === 'Backspace' && !e.target.value && at.length) poe(at.slice(0, -1)); }, onpaste: e => { const t = e.clipboardData.getData('text/plain'); if (/[\r\n\t]/.test(t.trim())) { e.preventDefault(); poe([...new Set([...at, ...t.split(/[\r\n\t]+/).map(y => y.trim()).filter(Boolean)])]); } } });
  const junto = v.formato?.seg_junta && at.length > 3 && !E.segTudo?.[v.id], chips = (junto ? at.slice(0, 3) : at).map((t, i) => el('span', { class: 'chip' }, el('button', { class: 'tx', title: 'Editar', 'aria-label': 'Editar ' + t, onclick: () => { (E.segEd ??= {})[v.id] = t; poe(at.filter((_, k) => k !== i)).then(() => $(`[data-vis="${v.id}"] .seg input[aria-label="Digite o filtro"]`)?.focus()); } }, t), el('button', { title: 'Remover', 'aria-label': 'Remover ' + t, onclick: () => poe(at.filter((_, k) => k !== i)) }, icon('dismiss'))));
  return el('div', { class: 'seg' }, num || v.formato?.seg_op_fixo ? null : sel('Condição', OPT, op, o => salvaV({ id: v.id, formato: { ...v.formato, seg_op: o }, ...(at.length ? { filtro: { ...limpo(campo(v, d)), entrada: at, ...deTexto(o, at) } } : {}) }).catch(erro)), el('div', { class: 'chips' }, chips, junto ? el('button', { class: 'chip mais', onclick: () => { (E.segTudo ??= {})[v.id] = true; repinta(v); } }, `+${at.length - 3}`) : null), cx);
}

// ---------- comandos ----------
const seg = () => umVisual()?.tipo === 'segmentacao';
cmd('seg_limpar', 'Limpar seleção', 'eraser', async e => { const id = (e?.currentTarget ?? e?.target)?.closest?.('.vis')?.dataset.vis ?? umVisual()?.id, v = pg().visuais.find(x => x.id === id); if (v?.tipo !== 'segmentacao') return; delete E.segTudo?.[id]; delete E.busca2?.[id]; await gravaSeg(v, null, v.texto_entrada ? { texto_entrada: null } : {}); }, { enabled: () => !!E.nome && E.vista === 'relatorio' && !!pg()?.visuais.some(v => v.tipo === 'segmentacao') });
cmd('seg_colar', 'Colar valores', 'clipboard_paste', async () => { const v = umVisual(), r = await form({ titulo: 'Colar valores', campos: [{ nome: 't', rotulo: 'Um por linha, ou separados por ponto e vírgula', tipo: 'area', linhas: 8, obrigatorio: true }], ok: 'Marcar', conferir: async x => { const d = await (await import('./bi.js')).R('consultar_visual', { pagina: E.pag, id: v.id, sem_svg: true }); await marcaTexto(v, d.dados, x.t); } }); if (r) desenhar(); }, { enabled: () => seg() && !!umVisual().campos.eixo?.length && !umVisual().campos.eixo?.[1] });
cmd('seg_sincronizar', 'Sincronizar segmentações', 'arrow_sync', async () => {
  const v = umVisual(), g = v.grupo ?? '', em = p => p.visuais.some(x => x.tipo === 'segmentacao' && x.grupo && x.grupo === v.grupo && x.id !== v.id), linhas = E.doc.paginas.map(p => ({ p, f: el('input', { type: 'checkbox', 'aria-label': `Filtrar ${p.nome}`, checked: p.id === E.pag || !!v.paginas?.includes(p.id) || em(p), disabled: p.id === E.pag }), m: el('input', { type: 'checkbox', 'aria-label': `Mostrar em ${p.nome}`, checked: p.id === E.pag || em(p), disabled: p.id === E.pag }) }));
  const r = await form({ titulo: 'Sincronizar segmentações', corpo: el('table', { class: 'grade' }, el('tr', {}, el('th', {}, 'Página'), el('th', {}, 'Filtra'), el('th', {}, 'Aparece')), linhas.map(l => el('tr', {}, el('td', {}, l.p.nome), el('td', {}, l.f), el('td', {}, l.m)))), campos: [{ nome: 'grupo', rotulo: 'Nome do grupo', valor: g || tituloV(v), ajuda: 'Segmentações com o mesmo nome de grupo andam juntas' }, { nome: 'gf', rotulo: 'Sincronizar a seleção', tipo: 'check', valor: v.grupo_filtro !== false }, { nome: 'gc', rotulo: 'Sincronizar mudança de campo', tipo: 'check', valor: v.grupo_campo === true }] }); if (!r) return;
  const outras = linhas.filter(l => l.p.id !== E.pag), nome = r.grupo.trim() || tituloV(v), { id, paginas, ...base } = v, { R, carregar } = await import('./bi.js');
  await salvaV({ id: v.id, grupo: nome, grupo_filtro: r.gf ? null : false, grupo_campo: r.gc || null, paginas: outras.filter(l => l.f.checked && !l.m.checked).map(l => l.p.id) });
  for (const l of outras) { const ja = l.p.visuais.filter(x => x.tipo === 'segmentacao' && x.grupo === v.grupo && x.grupo && x.id !== v.id); if (l.m.checked && !ja.length) await R('visual_salvar', { pagina: l.p.id, visuais: [{ ...base, grupo: l.f.checked ? nome : null, grupo_filtro: r.gf ? null : false, grupo_campo: r.gc || null }] }); else if (!l.m.checked && ja.length) await R('visual_excluir', { pagina: l.p.id, ids: ja.map(x => x.id) }); else if (ja.length && ja[0].grupo !== nome) await R('visual_salvar', { pagina: l.p.id, visuais: ja.map(x => ({ id: x.id, grupo: nome })) }); } await carregar();
}, { enabled: seg });
/** Segmentação pequena demais vira um botão de filtro que abre a lista ao clicar. */
export function encolhe(v, corpo) {
  const no = corpo.closest('.vis'), mini = v.formato?.responsivo !== false && (v.w < 70 || v.h < 56); no?.classList.toggle('mini', mini); if (!mini) return;
  const s = [...corpo.childNodes], abre = () => { E.segPop = v.id; $('.seg-pop', corpo)?.remove(); const p = el('div', { class: 'filtro-pop seg-pop', popover: 'auto', onpointerdown: e => e.stopPropagation(), ontoggle: e => { if (e.newState === 'closed' && p.isConnected) { if (E.segPop === v.id) E.segPop = null; p.remove(); } } }, s); corpo.append(p); const q = corpo.getBoundingClientRect(); p.style.left = q.left + 'px'; p.style.top = q.bottom + 4 + 'px'; p.showPopover?.(); };
  corpo.replaceChildren(el('button', { class: 'btn ib seg-mini', title: tituloV(v), 'aria-label': 'Abrir ' + tituloV(v), onclick: abre }, icon(filtroDe(v) ? 'filter_dismiss' : 'filter')));
  // a escolha redesenha o visual: a lista continua aberta
  if (E.segPop === v.id) queueMicrotask(() => { if (corpo.isConnected) abre(); else setTimeout(() => corpo.isConnected && abre(), 0); });
}
