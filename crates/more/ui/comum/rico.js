// Edição de texto rico comum: comandos sobre o [contenteditable] ativo, tabelas e colagem limpa.
import * as so from '/shared/so.js';
import { register } from './comum.js';
const { el } = so;
let faixa = null, ultimo = null, mudou = () => {};
const doNo = n => (n?.nodeType === 1 ? n : n?.parentElement);
export const editor = () => { const e = doNo(getSelection().anchorNode)?.closest('[contenteditable=true]'); return e ?? (ultimo?.isConnected ? ultimo : null); };
let t = 0;
document.addEventListener('selectionchange', () => {
  const s = getSelection(), e = doNo(s.anchorNode)?.closest('[contenteditable=true]');
  if (e && s.rangeCount) { ultimo = e; faixa = s.getRangeAt(0).cloneRange(); }
  clearTimeout(t); t = setTimeout(() => { so.refresh(); mostraAtual(); }, 60);
});
// As listas de fonte, tamanho e estilo mostram o que vale onde está o cursor.
const mostraAtual = () => { const n = doNo(getSelection().anchorNode), ls = document.querySelectorAll('select[data-lista]'); if (!ls.length || !n?.closest('[contenteditable=true]')) return; const s = getComputedStyle(n), v = { fonte: s.fontFamily.split(',')[0].replace(/["']/g, '').replace(/^Segoe UI Variable.*/, 'Segoe UI'), tamanho: String(Math.round(parseFloat(s.fontSize))), estilo_texto: (n.closest('h1,h2,h3,h4,blockquote,pre')?.tagName ?? 'P').toLowerCase() }; for (const l of ls) if (l !== document.activeElement && v[l.dataset.lista] != null) { const q = v[l.dataset.lista]; if (![...l.options].some(o => o.value === q)) l.add(new Option(q, q)); l.value = q; } };
export const restaurar = () => { const e = editor(); if (!e) throw new Error('clique antes no texto que quer mudar'); if (!e.contains(document.activeElement) && document.activeElement !== e) e.focus(); if (faixa && e.contains(faixa.startContainer)) { const s = getSelection(); s.removeAllRanges(); s.addRange(faixa); } return e; };
export const esquecer = () => { ultimo = null; faixa = null; };
// Linha, coluna ou tabela escolhida inteira: o comando vale para cada célula.
let celulas = []; export const celulasEscolhidas = () => celulas.filter(c => c.isConnected);
export const escolherCelulas = l => { celulas = l; CSS.highlights?.set('celulas', new Highlight(...l.map(c => { const r = document.createRange(); r.selectNodeContents(c); return r; }))); l.length || CSS.highlights?.delete('celulas'); };
export const exec = (c, v, css = false) => { const e = restaurar(), l = celulasEscolhidas(); document.execCommand('styleWithCSS', false, css); if (l.length && !/^insert(HTML|Text)$/.test(c)) { for (const x of l) { getSelection().selectAllChildren(x); document.execCommand(c, false, v); } escolherCelulas(l); } else document.execCommand(c, false, v); guardar(e); mudou(e); };
export const avisar = () => { const e = editor(); if (e) mudou(e); };
/** Guarda o ponto do texto antes de um diálogo; chame o retorno para voltar a ele. */
export const marca = () => { const g = faixa, u = ultimo; return () => { faixa = g; ultimo = u; }; };
export const selecionar = r => { const s = getSelection(); s.removeAllRanges(); s.addRange(r); const e = editor(); if (e) guardar(e); };
// O comando pode trocar os nós do texto: a faixa guardada precisa seguir a seleção na hora.
const guardar = e => { const s = getSelection(); if (s.rangeCount && e.contains(s.anchorNode)) { ultimo = e; faixa = s.getRangeAt(0).cloneRange(); } };
// 'selectionchange' chega atrasado: um atalho logo depois de selecionar precisa da seleção de agora.
addEventListener('keydown', () => { const e = document.activeElement?.closest?.('[contenteditable=true]'); if (e) guardar(e); }, true);
export const inserir = h => exec('insertHTML', h);
export const estado = c => { try { return !!editor() && document.queryCommandState(c); } catch { return false; } };
export const blocoAtual = () => { const e = editor(); let n = doNo(getSelection().anchorNode); while (n && n !== e && !/^(P|DIV|LI|H[1-6]|BLOCKQUOTE|PRE|TD|TH)$/.test(n.tagName)) n = n.parentElement; return n && n !== e ? n : null; };
export const celula = () => doNo(getSelection().anchorNode)?.closest('td,th');
export const escH = s => s.replace(/[&<>"]/g, c => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;' })[c]);
// HTML de fora: monta em documento inerte e deixa só o permitido (o Rust saneia de novo ao gravar).
const OK = /^(P|DIV|BR|B|STRONG|I|EM|U|S|STRIKE|DEL|A|UL|OL|LI|H[1-6]|BLOCKQUOTE|PRE|CODE|TABLE|THEAD|TBODY|TR|TD|TH|SUB|SUP|MARK|HR|SPAN|FONT)$/;
export const limpar = h => {
  const d = new DOMParser().parseFromString(h, 'text/html'); d.querySelectorAll('script,style,meta,link,title,iframe,object,svg,math,template').forEach(x => x.remove());
  for (const x of [...d.body.querySelectorAll('*')].reverse()) {
    for (const a of [...x.attributes]) if (!(a.name === 'href' && /^(https?:|mailto:|#)/i.test(a.value)) && !/^(colspan|rowspan|data-marca|data-feita)$/.test(a.name)) x.removeAttribute(a.name);
    if (!OK.test(x.tagName) || /^(SPAN|FONT)$/.test(x.tagName)) x.replaceWith(...x.childNodes);
  }
  return d.body.innerHTML;
};
export const colagem = (e, imagem) => e.addEventListener('paste', ev => {
  const f = [...ev.clipboardData.files].find(f => f.type.startsWith('image/'));
  if (f && imagem) { ev.preventDefault(); imagem(f); return; }
  const h = ev.clipboardData.getData('text/html'); if (h) { ev.preventDefault(); document.execCommand('insertHTML', false, limpar(h)); }
});
document.execCommand('defaultParagraphSeparator', false, 'p');

const tem = () => !!editor(), emCelula = () => !!celula();
const coluna = f => { const c = celula(), i = c.cellIndex; for (const r of c.closest('table').rows) f(r, i); mudou(editor()); };
const por = c => { if (c?.isConnected) getSelection().collapse(c, 0); };
const nova = () => el('td', {}, el('br'));
/// Registra os comandos de texto. `aoMudar(editor)` roda depois de cada um.
export const registrar = aoMudar => {
  mudou = aoMudar; const R = (id, label, icon, run, o = {}) => register({ id, label, icon, enabled: tem, run, ...o });
  const est = (id, l, ic, c, key) => R(id, l, ic, () => exec(c), { checked: () => estado(c), key });
  est('negrito', 'Negrito', 'text_bold', 'bold', 'ctrl+b'); est('italico', 'Itálico', 'text_italic', 'italic', 'ctrl+i'); est('sublinhado', 'Sublinhado', 'text_underline', 'underline', 'ctrl+u'); est('tachado', 'Tachado', 'text_strikethrough', 'strikeThrough');
  est('sobrescrito', 'Sobrescrito', 'text_superscript', 'superscript'); est('subscrito', 'Subscrito', 'text_subscript', 'subscript');
  est('lista_pontos', 'Marcadores', 'text_bullet_list_ltr', 'insertUnorderedList'); est('lista_num', 'Numeração', 'text_number_list_ltr', 'insertOrderedList');
  est('esquerda', 'Alinhar à esquerda', 'text_align_left', 'justifyLeft'); est('centro', 'Centralizar', 'text_align_center', 'justifyCenter'); est('direita', 'Alinhar à direita', 'text_align_right', 'justifyRight');
  R('recuo_mais', 'Aumentar recuo', 'text_indent_increase_ltr', () => exec('indent')); R('recuo_menos', 'Diminuir recuo', 'text_indent_decrease_ltr', () => exec('outdent'));
  R('limpar_formato', 'Limpar formatação', 'text_clear_formatting', () => { exec('removeFormat'); exec('formatBlock', 'p'); });
  R('cor_texto', 'Cor do texto', 'text_color', c => exec('foreColor', typeof c === 'string' ? c : '#c4314b', true));
  R('realce', 'Realce', 'highlight', c => exec('hiliteColor', typeof c === 'string' ? c : '#fff176', true));
  R('tamanho', 'Tamanho da fonte', null, v => { let a, z; const e = restaurar(); document.execCommand('styleWithCSS', false, false); document.execCommand('fontSize', false, '7'); e.querySelectorAll('font[size="7"]').forEach(f => { const s = el('span', { style: `font-size:${v}px` }); s.append(...f.childNodes); f.replaceWith(s); if (!a) a = s; z = s; }); if (a) { const g = document.createRange(); g.setStartBefore(a); g.setEndAfter(z); const q = getSelection(); q.removeAllRanges(); q.addRange(g); } guardar(e); mudou(e); });
  R('fonte', 'Fonte', null, v => exec('fontName', v, true));
  R('estilo_texto', 'Estilo', null, v => exec('formatBlock', v));
  R('link', 'Link', 'link', async () => { const s = getSelection().toString(); const guarda = faixa; const r = await so.dialog({ title: 'Inserir link', fields: [{ name: 'u', label: 'Endereço', value: 'https://' }, { name: 't', label: 'Texto', value: s }, { name: 'as', label: 'Assunto da mensagem, se for link de e-mail', value: '' }] }); if (!r) return; r.u = r.u.trim().replace(/^https?:\/\/(?=[^\s/@]+@[^\s/@]+$)/i, ''); if (/^[^\s@:/]+@[^\s@/]+\.[^\s@/]+$/.test(r.u)) r.u = 'mailto:' + r.u; if (r.as?.trim() && /^mailto:/i.test(r.u) && !/[?&]subject=/i.test(r.u)) r.u += (r.u.includes('?') ? '&' : '?') + 'subject=' + encodeURIComponent(r.as.trim()); if (!/^(https?:\/\/|mailto:|#)\S+/i.test(r.u.trim())) throw new Error('endereço inválido: use http(s):// ou mailto:'); faixa = guarda; inserir(`<a href="${escH(r.u.trim())}">${escH(r.t || r.u)}</a>&nbsp;`); });
  R('separador', 'Linha', 'line_horizontal_1', () => inserir('<hr><p><br></p>'));
  R('tabela', 'Tabela', 'table', async () => { const guarda = faixa; const r = await so.dialog({ title: 'Inserir tabela', fields: [{ name: 'l', label: 'Linhas', type: 'number', value: 3 }, { name: 'c', label: 'Colunas', type: 'number', value: 3 }] }); if (!r) return; const l = +r.l, c = +r.c; if (!(l >= 1 && l <= 100 && c >= 1 && c <= 30)) throw new Error('use de 1 a 100 linhas e de 1 a 30 colunas'); faixa = guarda; inserir(`<table><tbody>${('<tr>' + '<td><br></td>'.repeat(c) + '</tr>').repeat(l)}</tbody></table><p><br></p>`); });
  const C = (id, label, icon, run) => R(id, label, icon, () => run(celula()), { enabled: emCelula });
  const linha = (c, d) => { const r = c.parentElement, n = el('tr'); for (let i = 0; i < r.cells.length; i++) n.append(nova()); d ? r.after(n) : r.before(n); mudou(editor()); };
  C('linha_acima', 'Linha acima', 'table_stack_above', c => linha(c, false)); C('linha_abaixo', 'Linha abaixo', 'table_stack_below', c => linha(c, true));
  C('coluna_esq', 'Coluna à esquerda', 'table_stack_left', () => coluna((r, i) => r.cells[i].before(nova()))); C('coluna_dir', 'Coluna à direita', 'table_stack_right', () => coluna((r, i) => r.cells[i].after(nova())));
  C('excluir_linha', 'Excluir linha', 'table_delete_row', c => { const e = editor(), t = c.closest('table'); const i = c.cellIndex, r = c.parentElement, v = r.nextElementSibling ?? r.previousElementSibling; r.remove(); if (!t.rows.length) t.remove(); por(v?.cells[i]); mudou(e); });
  C('excluir_coluna', 'Excluir coluna', 'table_delete_column', () => { const e = editor(), c = celula(), t = c.closest('table'), v = c.nextElementSibling ?? c.previousElementSibling; coluna((r, i) => r.cells[i]?.remove()); if (!t.rows[0]?.cells.length) t.remove(); por(v); mudou(e); });
  C('excluir_tabela', 'Excluir tabela', 'table_dismiss', c => { const e = editor(); c.closest('table').remove(); mudou(e); });
  C('ordenar_tabela', 'Ordenar pela coluna', 'text_sort_ascending', c => { const i = c.cellIndex, b = c.closest('tbody,table'), rs = [...c.closest('table').rows]; const v = r => r.cells[i]?.textContent.trim() ?? ''; rs.slice(1).sort((a, z) => v(a).localeCompare(v(z), 'pt-BR', { numeric: true })).forEach(r => b.append(r)); por(c); mudou(editor()); });
};
export const listaDe = (id, ops, rot, ini) => { const s = el('select', { class: 'input', 'aria-label': rot, title: rot, 'data-livre': 1, 'data-lista': id }, ...ops.map(o => el('option', { value: Array.isArray(o) ? o[0] : o }, Array.isArray(o) ? o[1] : o))); if (ini != null) s.value = ini; s.addEventListener('change', () => so.run(id, s.value)); return s; };
export const ESTILOS = [['p', 'Normal'], ['h1', 'Título 1'], ['h2', 'Título 2'], ['h3', 'Título 3'], ['h4', 'Título 4'], ['blockquote', 'Citação'], ['pre', 'Código']];
export const FONTES = ['Segoe UI', 'Arial', 'Calibri', 'Cambria', 'Consolas', 'Georgia', 'Times New Roman', 'Verdana'];
export const TAMANHOS = [10, 11, 12, 14, 16, 18, 20, 24, 28, 36, 48, 72].map(n => [n, String(n)]);
// Tab navega nas células e recua listas; na última célula cria linha.
export const teclaTab = e => { if (e.key !== 'Tab') return; const c = celula(); e.preventDefault(); if (!c) { document.execCommand(e.shiftKey ? 'outdent' : 'indent'); mudou(editor()); return; } const cs = [...c.closest('table').querySelectorAll('td,th')]; let n = cs[cs.indexOf(c) + (e.shiftKey ? -1 : 1)]; if (!n && !e.shiftKey) { const r = c.parentElement, x = el('tr'); for (let i = 0; i < r.cells.length; i++) x.append(nova()); r.after(x); n = x.cells[0]; mudou(editor()); } if (n) getSelection().selectAllChildren(n); };
