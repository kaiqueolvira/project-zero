// Uso só pelo teclado: seções, visuais, pontos do gráfico, células, segmentações, painéis, modelo e a lista de atalhos.
import * as so from '/shared/so.js';
import { el, icon, cmd, $, $$ } from './pw.js';
import { E } from './estado.js';
import { pg, desenhar, atualizar, umVisual, tituloV, nomeTipo, SOLTOS } from './bi.js';

const rel = () => !!E.nome && E.vista === 'relatorio', digita = e => !!e.target.closest?.('input:not([type=checkbox]):not([type=radio]),textarea,select,[contenteditable=true]'), semJanela = () => !document.querySelector('dialog[open]');
// ---------- seções ----------
const FOCA = 'button:not([disabled]):not([hidden]),a[href],input:not([disabled]),select,textarea,[tabindex]:not([tabindex="-1"])';
const secoes = () => $$('.tabs,.ribbon,.barra-formula,.trilho,.palco,.vis-dados,.modelo,.painel,.paginas,.status,.casa').filter(n => n.offsetParent && !n.hidden && (n.matches(FOCA) || n.querySelector(FOCA)));
const primeiro = n => [...n.querySelectorAll(FOCA)].find(x => x.offsetParent || x.closest('svg'));
function vaiSecao(d) { const l = secoes(), a = document.activeElement; let i = l.findIndex(n => n.contains(a)); i = i < 0 ? (d > 0 ? 0 : l.length - 1) : (i + d + l.length) % l.length; const n = l[i]; (n?.classList.contains('palco') ? $(`[data-vis="${[...E.sel][0] ?? $('.folha')?.dataset.primeiro}"]`) ?? primeiro(n) : n && primeiro(n))?.focus(); }
cmd('secao_prox', 'Ir para a próxima seção', 'arrow_right', () => vaiSecao(1), { keys: [{ tecla: 'ctrl+f6', quando: semJanela }] }); cmd('secao_ant', 'Ir para a seção anterior', 'arrow_left', () => vaiSecao(-1), { keys: [{ tecla: 'ctrl+shift+f6', quando: semJanela }] });
cmd('foca_selecao', 'Ir para o painel Seleção', 'layer', () => { if (!E.paineis.selecao) { E.paineis.selecao = true; desenhar(); } setTimeout(() => ($('[aria-label="Seleção"] [data-sel][aria-current=true]') ?? $('[aria-label="Seleção"] [data-sel]'))?.focus(), 60); }, { enabled: rel, keys: [{ tecla: 'f6', quando: () => rel() && semJanela() }] });

// ---------- pontos do gráfico ----------
const marcasDe = n => $$('.corpo svg .m', n), ondeM = m => ({ i: +m.dataset.i, s: +(m.dataset.s ?? 0), g: m.closest('[data-mult]')?.dataset.mult });
/** Nome falado do ponto: categoria, série e valor. */
function nomeM(v, m) { const D0 = E.dados[v.id], { i, s, g } = ondeM(m), D = g != null ? D0?.multiplos?.[g]?.dados ?? D0 : D0, sr = D?.series?.[s], c = D?.categorias?.[i]; if (sr) return [D.series.length > 1 ? sr.nome : null, c, sr.textos?.[i] ?? 'em branco'].filter(Boolean).join(', '); return m.querySelector('title')?.textContent || m.getAttribute('aria-label') || m.textContent.trim() || `Item ${i + 1}`; }
const foca = (v, m) => { if (!m) return; m.setAttribute('tabindex', '-1'); m.setAttribute('role', 'graphics-symbol'); m.setAttribute('aria-label', nomeM(v, m) + (m.classList.contains('on') ? ', marcado' : '')); m.focus({ preventScroll: true }); E.ponto = { v: v.id, ...ondeM(m) }; };
/** Depois de recalcular o desenho, devolve o foco ao mesmo ponto ou à mesma célula. */
export function refoca(v, no) { const p = E.ponto, a = document.activeElement; if (!p || p.v !== v.id || a !== document.body && !no.contains(a)) return; if (p.cel) return focaCel(v, $('table.grade', no), p.cel); foca(v, marcasDe(no).find(m => { const o = ondeM(m); return o.i === p.i && o.s === p.s && o.g === p.g; })); }
function andaM(v, n, m, k) { const l = marcasDe(n), o = ondeM(m), par = x => x.filter(y => ondeM(y).g === o.g), mesma = par(l).filter(y => ondeM(y).s === o.s).sort((a, b) => ondeM(a).i - ondeM(b).i), ip = mesma.indexOf(m); if (k === 'ArrowRight' || k === 'ArrowLeft') { const q = mesma[ip + (k === 'ArrowRight' ? 1 : -1)]; return foca(v, q ?? l[(l.indexOf(m) + (k === 'ArrowRight' ? 1 : l.length - 1)) % l.length]); } if (k === 'Home') return foca(v, mesma[0]); if (k === 'End') return foca(v, mesma.at(-1)); const ss = [...new Set(par(l).map(y => ondeM(y).s))].sort((a, b) => a - b), s = ss[ss.indexOf(o.s) + (k === 'ArrowDown' ? 1 : -1)]; foca(v, par(l).find(y => ondeM(y).s === s && ondeM(y).i === o.i) ?? m); }
const meio = n => { const r = n.getBoundingClientRect(); return { bubbles: true, cancelable: true, clientX: r.left + r.width / 2, clientY: r.top + r.height / 2, view: window }; };

// ---------- células ----------
const linhasG = t => [...t.rows], posC = c => ({ l: [...c.closest('table').rows].indexOf(c.parentElement), c: c.cellIndex });
function focaCel(v, t, { l, c }) { if (!t) return; const r = linhasG(t)[Math.max(0, Math.min(l, t.rows.length - 1))], x = r?.cells[Math.max(0, Math.min(c, r.cells.length - 1))]; if (!x) return; x.tabIndex = -1; x.focus({ preventScroll: true }); x.scrollIntoView({ block: 'nearest', inline: 'nearest' }); E.ponto = { v: v.id, cel: posC(x) }; }
function naGrade(e, v, c) {
  const t = c.closest('table'), p = posC(c), k = e.key, n = t.rows.length - 1, ctrl = e.ctrlKey, dado = r => t.tBodies[0]?.contains(r); let q = null;
  if (ctrl && e.altKey && k.toLowerCase() === 'o') { const a = $('a[href]', c); if (!a) return false; a.click(); return true; }
  if (e.shiftKey && (k === 'ArrowRight' || k === 'ArrowLeft')) { const b = $('button.exp', c.parentElement); if (!b) return false; if (b.getAttribute('aria-expanded') === String(k === 'ArrowLeft')) { E.ponto = { v: v.id, cel: p }; b.click(); } return true; }
  if (e.shiftKey && (k === 'ArrowDown' || k === 'ArrowUp')) { const r = t.rows[p.l + (k === 'ArrowDown' ? 1 : -1)]; if (!r || !dado(r)) return true; const l = [...(E.selecao[v.id] ? [] : [c]), r.cells[Math.min(p.c, r.cells.length - 1)]]; focaCel(v, t, { l: p.l + (k === 'ArrowDown' ? 1 : -1), c: p.c }); for (const x of l) x.dispatchEvent(new MouseEvent('click', { ...meio(x), ctrlKey: true })); return true; }
  if (k === 'ArrowRight') q = { l: p.l, c: p.c + 1 }; else if (k === 'ArrowLeft') q = { l: p.l, c: p.c - 1 }; else if (k === 'ArrowDown') q = { l: p.l + 1, c: p.c }; else if (k === 'ArrowUp') q = { l: p.l - 1, c: p.c }; else if (k === 'Home') q = ctrl ? { l: 0, c: 0 } : { l: p.l, c: 0 }; else if (k === 'End') q = ctrl ? { l: n, c: 1e9 } : { l: p.l, c: 1e9 };
  else if (k === 'PageDown' || k === 'PageUp') { const cx = t.closest('.corpo') ?? t.parentElement, R = cx.getBoundingClientRect(), vis = linhasG(t).filter(r => { const b = r.getBoundingClientRect(); return dado(r) && b.bottom > R.top + 1 && b.bottom <= R.bottom + 1; }); let r = k === 'PageDown' ? vis.at(-1) : vis[0]; if (!r) return true; let i = linhasG(t).indexOf(r); if (i === p.l) i += (k === 'PageDown' ? 1 : -1) * Math.max(1, vis.length - 1); q = { l: Math.max(t.tHead?.rows.length ?? 0, i), c: p.c }; }
  else if (k === 'Enter' || k === ' ') { E.ponto = { v: v.id, cel: p }; c.dispatchEvent(new MouseEvent('click', { ...meio(c), ctrlKey: ctrl })); return true; } if (!q) return false; focaCel(v, t, q); return true;
}

// ---------- teclas dentro da página ----------
addEventListener('keydown', e => {
  if (!rel() || !semJanela() || e.defaultPrevented) return; const n = e.target.closest?.('.vis'), k = e.key, fim = () => { e.preventDefault(); e.stopPropagation(); };
  if (!n) { const it = e.target.closest?.('[data-sel]'); if (it && (k === 'Enter' || k === ' ')) { fim(); const id = it.dataset.sel; if (e.ctrlKey) E.sel.has(id) ? E.sel.delete(id) : E.sel.add(id); else E.sel = new Set([id]); desenhar(); setTimeout(() => $(`[data-sel="${id}"]`)?.focus(), 30); } return; }
  const v = pg().visuais.find(x => x.id === n.dataset.vis); if (!v) return; const m = e.target.closest('.m'), cel = e.target.closest('td,th');
  if (digita(e)) return;
  // segmentação: setas, Home e End andam entre os itens
  if (v.tipo === 'segmentacao' && e.target !== n && /^(ArrowUp|ArrowDown|ArrowLeft|ArrowRight|Home|End)$/.test(k)) { const l = $$('.corpo input,.corpo button,.corpo summary', n).filter(x => x.offsetParent && !x.disabled), i = l.indexOf(e.target); if (i >= 0) { fim(); l[k === 'Home' ? 0 : k === 'End' ? l.length - 1 : Math.max(0, Math.min(l.length - 1, i + (/Down|Right/.test(k) ? 1 : -1)))].focus(); return; } }
  if (e.target === n) {
    if ((k === 'Enter' || k === ' ') && !(E.leitura && (v.acao || v.tipo === 'fluxo'))) { fim(); if (e.ctrlKey) E.sel.has(v.id) ? E.sel.delete(v.id) : E.sel.add(v.id); else E.sel = E.sel.has(v.id) && E.sel.size === 1 ? new Set() : new Set([v.id]); desenhar(); setTimeout(() => $(`[data-vis="${v.id}"]`)?.focus(), 30); }
    else if (e.ctrlKey && k === 'ArrowRight') { fim(); const t = $('table.grade', n), l = marcasDe(n); if (t) focaCel(v, t, { l: t.tHead?.rows.length ?? 0, c: 0 }); else if (l.length) foca(v, l[0]); else $('.corpo input,.corpo button,.corpo a[href],.corpo [tabindex]', n)?.focus(); }
    else if (k === 'F10' && e.shiftKey && !e.altKey) { fim(); n.dispatchEvent(new MouseEvent('contextmenu', meio(n))); } return;
  }
  if (k === 'Escape') { fim(); E.ponto = null; $$('.dica').forEach(x => x.remove()); n.focus(); return; }
  if (m) {
    if (/^(ArrowUp|ArrowDown|ArrowLeft|ArrowRight|Home|End)$/.test(k) && !e.ctrlKey) { fim(); andaM(v, n, m, k); }
    else if (k === 'Enter' || k === ' ') { fim(); E.ponto = { v: v.id, ...ondeM(m) }; m.dispatchEvent(new MouseEvent('click', { ...meio(m), ctrlKey: e.ctrlKey })); }
    else if (k === 'F10' && e.shiftKey) { fim(); m.dispatchEvent(new MouseEvent('contextmenu', meio(m))); }
    else if (e.ctrlKey && k.toLowerCase() === 'h') { fim(); if ($('.dica')) $$('.dica').forEach(x => x.remove()); else m.dispatchEvent(new MouseEvent('mousemove', meio(m))); }
  } else if (cel) { if (k === 'F10' && e.shiftKey) { fim(); cel.dispatchEvent(new MouseEvent('contextmenu', meio(cel))); } else if (naGrade(e, v, cel)) fim(); }
}, true);
const noVisual = e => rel() && semJanela() && !!e.target.closest?.('.vis');
cmd('foca_menu', 'Ir para os botões do visual', 'more_horizontal', e => { const n = (e?.target ?? document.activeElement)?.closest?.('.vis') ?? $(`[data-vis="${umVisual()?.id}"]`); $('.ferr button:not([disabled])', n)?.focus(); }, { enabled: () => rel() && (!!umVisual() || !!document.activeElement?.closest('.vis')), keys: [{ tecla: 'alt+shift+f10', quando: noVisual }] });
cmd('tec_dados', 'Dados do visual', 'table', e => { const n = (e?.target ?? document.activeElement)?.closest?.('.vis'), id = n?.dataset.vis ?? umVisual()?.id; if (id) { E.sel = new Set([id]); so.run('ver_dados'); } }, { enabled: () => rel() && (!!umVisual() || !!document.activeElement?.closest('.vis')), keys: [{ tecla: 'alt+shift+f11', quando: noVisual }] });
cmd('limpar_selecoes', 'Limpar a seleção', 'select_all_off', () => { E.sel.clear(); E.selecao = {}; E.ponto = null; desenhar(); }, { enabled: () => rel() && (E.sel.size > 0 || Object.keys(E.selecao).length > 0), keys: [{ tecla: 'ctrl+shift+c', quando: e => rel() && semJanela() && !digita(e) }] });
// ---------- zoom e rolagem ----------
const zoom = d => () => { const a = typeof E.zoom === 'number' ? E.zoom : E.escala || 1; E.zoom = Math.max(0.1, Math.min(4, Math.round((d > 0 ? a * 1.1 : a / 1.1) * 100) / 100)); desenhar(); }, livre = e => rel() && semJanela() && !digita(e);
cmd('zoom_mais', 'Aumentar o zoom', 'zoom_in', zoom(1), { enabled: rel, keys: [{ tecla: 'ctrl++', quando: livre }, { tecla: 'ctrl+=', quando: livre }] }); cmd('zoom_menos', 'Diminuir o zoom', 'zoom_out', zoom(-1), { enabled: rel, keys: [{ tecla: 'ctrl+-', quando: livre }] });
const rola = d => () => $('.palco')?.scrollBy({ left: d * $('.palco').clientWidth * 0.8 }); cmd('rolar_dir', 'Rolar para a direita', 'arrow_right', rola(1), { enabled: rel, keys: [{ tecla: 'alt+pagedown', quando: livre }] }); cmd('rolar_esq', 'Rolar para a esquerda', 'arrow_left', rola(-1), { enabled: rel, keys: [{ tecla: 'alt+pageup', quando: livre }] });
// ---------- painéis ----------
const noSel = e => rel() && !!e.target.closest?.('[aria-label="Seleção"]'), comItem = id => () => { const s = document.activeElement?.closest('[data-sel]')?.dataset.sel; if (s && !E.sel.has(s)) E.sel = new Set([s]); so.run(id); if (s) setTimeout(() => $(`[data-sel="${s}"]`)?.focus(), 400); };
cmd('sel_sobe', 'Subir uma camada', 'arrow_up', comItem('frente_um'), { enabled: () => rel() && !E.leitura, keys: [{ tecla: 'ctrl+shift+f', quando: noSel }] }); cmd('sel_desce', 'Descer uma camada', 'arrow_down', comItem('tras_um'), { enabled: () => rel() && !E.leitura, keys: [{ tecla: 'ctrl+shift+b', quando: noSel }] }); cmd('sel_olho', 'Mostrar ou ocultar o objeto', 'eye', comItem('ocultar_visual'), { enabled: () => rel() && !E.leitura, keys: [{ tecla: 'ctrl+shift+s', quando: noSel }] });
const tabelas = f => () => { f ? E.mod.tabelas.forEach(t => E.abertas.add(t.nome)) : (E.abertas = new Set(['\u0000'])); desenhar(); }; cmd('dados_recolher', 'Recolher todas as tabelas', 'arrow_collapse_all', tabelas(false), { enabled: () => !!E.nome && E.mod?.tabelas.length > 0, keys: [{ tecla: 'alt+shift+1' }, { tecla: 'alt+shift+!' }] }); cmd('dados_expandir', 'Expandir todas as tabelas', 'arrow_expand_all', tabelas(true), { enabled: () => !!E.nome && E.mod?.tabelas.length > 0, keys: [{ tecla: 'alt+shift+9' }, { tecla: 'alt+shift+(' }] });
// ---------- modelo ----------
const noMod = () => !!E.nome && E.vista === 'modelo'; let voltaM = null;
cmd('modelo_relacao', 'Ir do cartão para a relação', 'link', () => { const c = document.activeElement?.closest('[data-mtab]'), n = c?.dataset.mtab ?? E.tab, l = E.mod.relacoes.filter(r => r.de.tabela === n || r.para.tabela === n), at = document.activeElement?.dataset?.rel, r = l[(l.findIndex(x => x.id === at) + 1) % l.length]; if (!r) return; voltaM = n; $(`.relh[data-rel="${r.id}"]`)?.focus(); }, { enabled: () => noMod() && E.mod.relacoes.length > 0, keys: [{ tecla: 'ctrl+alt+r', quando: noMod }] });
cmd('modelo_cartao', 'Voltar ao cartão', 'arrow_reply', () => { const n = $(`[data-mtab="${CSS.escape(voltaM ?? E.mod.tabelas[0].nome)}"]`); if (n) { n.tabIndex = 0; n.focus(); } }, { enabled: () => noMod() && E.mod.tabelas.length > 0, keys: [{ tecla: 'alt+shift+r', quando: noMod }] });
// na caixa de colar dados, Tab separa colunas e Ctrl+Tab sai
addEventListener('keydown', e => { if (e.key !== 'Tab' || !e.target.matches?.('dialog[open] textarea[name=t][aria-label=Dados]')) return; e.preventDefault(); e.stopPropagation(); const t = e.target; if (!e.ctrlKey) { t.setRangeText('\t', t.selectionStart, t.selectionEnd, 'end'); return; } const l = $$(FOCA, t.closest('dialog')).filter(x => x.offsetParent); l[(l.indexOf(t) + (e.shiftKey ? l.length - 1 : 1)) % l.length].focus(); }, true);

// ---------- leitor de tela ----------
/** Nome falado do visual: título, tipo e texto alternativo. */
export const falado = v => [tituloV(v), SOLTOS.includes(v.tipo) && tituloV(v) === nomeTipo(v.tipo) ? null : nomeTipo(v.tipo), v.formato?.alt].filter((x, i, l) => x && l.indexOf(x) === i).join('. ');

// ---------- lista de atalhos ----------
const LISTA = [['Andar pela tela', [['Ctrl+F6', 'Próxima seção'], ['Ctrl+Shift+F6', 'Seção anterior'], ['Tab / Shift+Tab', 'Próximo ou anterior dentro da seção'], ['Alt', 'Dicas de tecla da faixa'], ['F6', 'Painel Seleção'], ['?', 'Esta lista']]],
  ['Visuais', [['Enter ou Espaço', 'Marcar ou desmarcar'], ['Ctrl+Espaço', 'Marcar vários'], ['Ctrl+Seta direita', 'Entrar no visual'], ['Esc', 'Sair do visual'], ['Setas', 'Mover pouco; com Shift, mais'], ['Ctrl+G', 'Agrupar'], ['Alt+Shift+F10', 'Botões do visual'], ['Alt+Shift+F11', 'Dados do visual'], ['Shift+F10', 'Menu de contexto'], ['Ctrl+Shift+F11', 'Mostrar os visuais como tabelas'], ['Ctrl+Shift+C', 'Limpar a seleção'], ['Ctrl+Mais / Ctrl+Menos', 'Zoom'], ['Alt+Page Up / Alt+Page Down', 'Rolar para os lados']]],
  ['Dentro do gráfico', [['Setas, Home e End', 'Andar entre os pontos'], ['Enter ou Espaço', 'Marcar o ponto'], ['Ctrl+Enter', 'Marcar vários pontos'], ['S', 'Seleção por retângulo'], ['Ctrl+H', 'Mostrar ou ocultar a dica']]],
  ['Tabela e matriz', [['Ctrl+Home / Ctrl+End', 'Primeira ou última célula'], ['Page Up / Page Down', 'Primeira ou última linha visível'], ['Shift+Setas para cima e para baixo', 'Marcar linhas seguidas'], ['Ctrl+Alt+O', 'Abrir o link da célula'], ['Shift+Seta direita / esquerda', 'Expandir ou recolher']]],
  ['Painéis e modelo', [['Ctrl+Shift+F / Ctrl+Shift+B', 'Subir ou descer uma camada'], ['Ctrl+Shift+S', 'Mostrar ou ocultar o objeto'], ['Alt+Shift+1 / Alt+Shift+9', 'Recolher ou expandir as tabelas'], ['Ctrl+Alt+R / Alt+Shift+R', 'Do cartão à relação e de volta']]],
  ['Fórmulas', [['Enter ou Ctrl+Enter', 'Confirmar'], ['Shift+Enter / Ctrl+Shift+Enter', 'Nova linha abaixo ou acima'], ['Alt+Setas / Shift+Alt+Setas', 'Mover ou copiar a linha'], ['Ctrl+Shift+K', 'Apagar a linha'], ['Ctrl+] / Ctrl+[', 'Recuo'], ['Ctrl+/', 'Comentar'], ['Ctrl+D', 'Marcar a próxima ocorrência'], ['Ctrl+Shift+L / Ctrl+F2', 'Marcar todas as ocorrências'], ['Alt+Clique / Ctrl+Alt+Setas', 'Mais cursores'], ['Ctrl+L', 'Marcar a linha'], ['Ctrl+G', 'Ir para a linha'], ['Ctrl+Shift+\\', 'Parêntese par'], ['Ctrl+Espaço / Ctrl+I', 'Sugestões e detalhes'], ['Ctrl+J', 'Expandir a barra'], ['Ctrl+M', 'Soltar o Tab'], ['Ctrl+Mais / Ctrl+Menos', 'Tamanho da letra']]]];
cmd('atalhos', 'Atalhos do teclado', 'keyboard', () => so.dialog({ title: 'Atalhos do teclado', body: el('div', { class: 'atalhos', tabindex: 0 }, LISTA.map(([t, l]) => el('section', {}, el('h3', {}, t), el('dl', {}, l.flatMap(([k, d]) => [el('dt', {}, k.split(/( \/ | ou |, )/).map(x => /^( \/ | ou |, )$/.test(x) ? x : el('kbd', {}, x))), el('dd', {}, d)]))))), cancel: null, ok: 'Fechar' }), { keys: [{ tecla: 'shift+?', quando: e => semJanela() && !digita(e) }, { tecla: '?', quando: e => semJanela() && !digita(e) }] });
void icon; void atualizar;
