// Peças de tarefa usadas pelo Tarefas e pelo Planos: repetição, datas prontas e anotação formatada.
import * as C from './comum.js';
const { el, dialog } = C;
export const FREQ = [['diaria', 'Todo dia'], ['uteis', 'Dias úteis'], ['semanal', 'Toda semana'], ['mensal', 'Todo mês'], ['anual', 'Todo ano']], DIAS = ['domingo', 'segunda', 'terça', 'quarta', 'quinta', 'sexta', 'sábado'];
export const fraseRepete = r => { if (!r) return ''; const n = r.cada > 1 ? r.cada : 0, f = { diaria: ['Todo dia', 'dias'], uteis: ['Dias úteis', ''], semanal: ['Toda semana', 'semanas'], mensal: ['Todo mês', 'meses'], anual: ['Todo ano', 'anos'] }[r.freq]; return (n && f[1] ? `A cada ${n} ${f[1]}` : f[0]) + (r.dias?.length ? ': ' + r.dias.map(d => DIAS[d].slice(0, 3)).join(', ') : '') + (r.dia ? `, no dia ${r.dia}` : ''); };
/** Várias caixas de marcar dentro de um diálogo. `ler()` devolve os valores marcados. */
export const marcas = (nome, titulo, ops, sel) => { const e = el('fieldset', { class: 'marcas' }, el('legend', {}, titulo), ...ops.map(([v, t, cor]) => { const i = el('input', { type: 'checkbox', name: `${nome}_${v}` }); i.checked = sel.includes(v); i.valor = v; return el('label', { class: 'marcar' }, i, cor ? el('i', { class: 'pingo', style: `--c:${cor}` }) : null, t); })); e.ler = () => [...e.querySelectorAll('input')].filter(i => i.checked).map(i => i.valor); return e; };
/** Repetição personalizada: de quantos em quantos, dias da semana e dia do mês. */
export const pedirRepete = async atual => {
  const S = el('select', { class: 'input', name: 'freq' }, ...[['diaria', 'dias'], ['semanal', 'semanas'], ['mensal', 'meses'], ['anual', 'anos']].map(([v, t]) => el('option', { value: v }, t))), N = el('input', { class: 'input', type: 'number', name: 'cada', min: 1, max: 999 }), D = marcas('dia', 'Nos dias', DIAS.map((d, i) => [i, d]), atual?.dias ?? []), M = el('input', { class: 'input', type: 'number', name: 'dia_mes', min: 1, max: 31, placeholder: 'o mesmo do vencimento' }), ML = el('label', { class: 'field' }, 'No dia do mês', M);
  S.value = atual?.freq && atual.freq !== 'uteis' ? atual.freq : 'semanal'; N.value = atual?.cada ?? 1; M.value = atual?.dia ?? ''; const ver = () => { D.hidden = S.value !== 'semanal'; ML.hidden = S.value !== 'mensal'; }; S.addEventListener('change', ver); ver();
  if (!await dialog({ title: 'Repetir', body: el('div', {}, el('div', { class: 'linha' }, 'A cada', N, S), D, ML) })) return undefined; const d = D.ler(); return { freq: S.value, cada: Math.max(1, Math.round(+N.value || 1)), ...(S.value === 'semanal' && d.length ? { dias: d } : {}), ...(S.value === 'mensal' && +M.value ? { dia: +M.value } : {}) };
};
const escH = s => s.replace(/[&<>"]/g, c => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;' })[c]);
/** Endereços da web escritos na anotação viram links. */
const ligarLinks = r => { const w = document.createTreeWalker(r, NodeFilter.SHOW_TEXT), ns = []; while (w.nextNode()) if (!w.currentNode.parentElement.closest('a') && /https?:\/\//.test(w.currentNode.data)) ns.push(w.currentNode); for (const n of ns) n.replaceWith(...n.data.split(/(https?:\/\/[^\s<>"]+)/).filter(Boolean).map(x => /^https?:/.test(x) ? el('a', { href: x }, x) : document.createTextNode(x))); };
/** Caixa de anotação formatada. `html` já vem limpo do servidor; `salvar(html)` grava ao sair. */
export const caixaNota = ({ id, html, texto, salvar }) => {
  const n = el('div', { class: 'nota rico', contenteditable: 'true', role: 'textbox', 'aria-multiline': 'true', 'aria-label': 'Anotação', 'data-dica': 'Escreva uma anotação', 'data-t': id }); n.innerHTML = html || (texto ? escH(texto).split('\n').map(x => `<p>${x || '<br>'}</p>`).join('') : ''); n.antes = n.innerHTML;
  n.salva = () => { if (n.innerHTML === n.antes) return; ligarLinks(n); if (!n.textContent.trim()) n.replaceChildren(); n.antes = n.innerHTML; const h = n.innerHTML; return C.naFila(() => salvar(h)); };
  n.addEventListener('blur', n.salva); n.addEventListener('paste', e => { e.preventDefault(); document.execCommand('insertText', false, e.clipboardData.getData('text/plain')); });
  n.addEventListener('click', e => { const a = e.target.closest('a'); if (a) { e.preventDefault(); C.tentar(() => C.abrirLink(a.href)); } }); return n;
};
/** Mantém a caixa em uso (com o cursor no lugar) quando o painel é redesenhado. Devolve [caixa, devolverFoco]. */
export const notaViva = (painel, o) => { const ja = C.$('.nota', painel), uso = ja && ja.dataset.t === o.id && document.activeElement === ja, sel = uso && getSelection().rangeCount ? getSelection().getRangeAt(0).cloneRange() : null; return [uso ? ja : caixaNota(o), () => { if (!uso) return; ja.focus(); if (sel) { getSelection().removeAllRanges(); getSelection().addRange(sel); } }]; };
/** Comandos de formatação da anotação, iguais nos dois apps. */
export const comandosNota = ligado => {
  for (const [id, label, icon, c] of [['nota_negrito', 'Negrito', 'text_bold', 'bold'], ['nota_italico', 'Itálico', 'text_italic', 'italic'], ['nota_sublinhado', 'Sublinhado', 'text_underline', 'underline'], ['nota_lista', 'Lista com marcadores', 'text_bullet_list_ltr', 'insertUnorderedList'], ['nota_numeros', 'Lista numerada', 'text_number_list_ltr', 'insertOrderedList']]) C.register({ id, label, icon, enabled: ligado, run: () => { const n = C.$('.nota'); if (!n) return; if (document.activeElement !== n) { n.focus(); getSelection().selectAllChildren(n); } document.execCommand('styleWithCSS', false, false); document.execCommand(c); } });
  for (const [k, i] of [['ctrl+b', 'nota_negrito'], ['ctrl+i', 'nota_italico'], ['ctrl+u', 'nota_sublinhado']]) C.atalho(k, i, { em: 'texto', grupo: 'Anotação' });
};
export const barraNota = () => el('div', { class: 'barra-nota', role: 'toolbar', 'aria-label': 'Formatar anotação', onmousedown: e => e.preventDefault() }, el('small', { class: 'fg2', style: 'flex:1' }, 'Anotação'), ...['nota_negrito', 'nota_italico', 'nota_sublinhado', 'nota_lista', 'nota_numeros'].map(i => C.soIcone(i)));
