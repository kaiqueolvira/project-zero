// Biblioteca de tela do grupo power: formulários, arquivos, editor de fórmula, grade de dados e tela inicial.
import * as so from '/shared/so.js';
export const { icon, call, register, button, toast } = so;
/** Como so.el, mas aria-* recebe 'true'/'false' por extenso (vazio não vale para leitor de tela nem para o CSS). */
export const el = (t, a = {}, ...f) => { for (const k in a) if (typeof a[k] === 'boolean' && (k.startsWith('aria-') || k === 'draggable')) a[k] = String(a[k]); return so.el(t, a, ...f.flat(Infinity)); };
export const $ = (s, p = document) => p.querySelector(s), $$ = (s, p = document) => [...p.querySelectorAll(s)];
// Gravações em sequência: um comando espera o anterior terminar de gravar e recarregar, senão partiria de um estado velho e desfaria a mudança dele.
let apertado = false; addEventListener('pointerdown', () => { apertado = true; }, true); for (const e of ['pointerup', 'pointercancel', 'blur', 'dragend']) addEventListener(e, () => { apertado = false; }, true);
/** Espera soltar o mouse: redesenhar entre apertar e soltar faria o clique se perder. */
export const solto = async () => { while (apertado) await new Promise(r => setTimeout(r, 15)); await new Promise(r => setTimeout(r)); };
const emCurso = new Set();
export const ocupa = p => { if (p?.finally) { emCurso.add(p); p.finally(() => emCurso.delete(p)).catch(() => {}); } return p; };
/** Recargas em fila: a mais nova manda, e uma recarga ultrapassada (o usuário já foi para outro lugar) não vira erro. */
export const emFila = f => { let fila = Promise.resolve(), n = 0; return (...a) => { const eu = ++n, p = fila.then(() => f(...a)).catch(e => { if (eu === n) throw e; }); fila = p.catch(() => {}); return p; }; };
// Uma recarga pode trocar o campo em que a pessoa digita: o texto, a seleção e o foco passam para o campo igual que entrou no lugar.
let vivo = null; const chaveDe = t => JSON.stringify([t.type, t.name, t.ariaLabel, t.placeholder, { ...t.dataset }]), iguais = t => $$(t.localName).filter(x => chaveDe(x) === chaveDe(t));
const depois = (t, f) => setTimeout(() => { if (t.isConnected) f(); });
addEventListener('focusin', e => { const t = e.target; vivo = t.matches?.('input:not([type=checkbox],[type=radio],[type=file]),textarea,select') ? { t, q: iguais(t).indexOf(t) } : null; });
addEventListener('focusout', e => depois(e.target, () => { if (vivo?.t === e.target && document.activeElement !== e.target) vivo = null; }));
addEventListener('input', e => { e.target._ed = true; }, true);
addEventListener('change', e => { const t = e.target; t._mudou = true; depois(t, () => { t._ed = false; }); }, true);
addEventListener('keydown', e => { if (e.key === 'Escape' || (e.key === 'Enter' && e.target.localName === 'input')) e.target._ed = false; }, true);
new MutationObserver(() => {
  if (!vivo || vivo.t.isConnected) return;
  const { t, q } = vivo, a = document.activeElement, n = iguais(t)[q]; vivo = null;
  if (!n || n.disabled || apertado || (a && a !== document.body && a !== n)) return;
  if (t._ed && t.localName !== 'select' && n.value !== t.value) {
    n.value = t.value; n._ed = true; n._mudou = false;
    n.addEventListener('blur', () => { if (n._ed && !n._mudou && n.isConnected) n.dispatchEvent(new Event('change', { bubbles: true })); }, { once: true });
  }
  if (a !== n) n.focus({ preventScroll: true }); else vivo = { t: n, q };
  try { n.setSelectionRange(t.selectionStart, t.selectionEnd); } catch { /* número e data não têm seleção */ }
}).observe(document.documentElement, { childList: true, subtree: true });
export const cmd = (id, label, ic, run, extra = {}) => register({ id, label, icon: ic, ...extra, run: e => {
  vivo = null;
  if (!emCurso.size || $('dialog[open]')) return ocupa(run(e));
  return (async () => { const z = Date.now() + 5000; while (emCurso.size && !$('dialog[open]') && Date.now() < z) await Promise.race([...emCurso, new Promise(r => setTimeout(r, 50))]).catch(() => {}); if (extra.enabled && !extra.enabled()) return; return ocupa(run(e)); })();
} });
/** Botão só com ícone, ainda ligado a um comando. */
export const ib = (id, cls = '') => { const b = button(id, 'ib ' + cls); b.ariaLabel = b.title; return b; };

export const escolher = (accept, varios = false) => new Promise(ok => {
  const i = el('input', { type: 'file', accept, multiple: varios, style: 'display:none', 'data-escolher': '' }); document.body.append(i);
  i.addEventListener('change', () => { ok([...i.files]); i.remove(); }); i.addEventListener('cancel', () => { ok([]); i.remove(); }); i.click();
});
export const b64 = f => new Promise((ok, no) => { const r = new FileReader(); r.onload = () => ok(r.result.slice(r.result.indexOf(',') + 1)); r.onerror = () => no(new Error('não consegui ler o arquivo')); r.readAsDataURL(f); });
/** Número com as palavras no singular ou plural. */
export const pl = (n, ...ps) => n + ' ' + ps.map(x => n === 1 ? x : x.replace(/ão$/, 'ões').replace(/al$/, 'ais').replace(/m$/, 'ns').replace(/r$/, 'res').replace(/([^s])$/, '$1s')).join(' ');
export const baixar = r => { const u = URL.createObjectURL(new Blob([Uint8Array.from(atob(r.base64), c => c.charCodeAt(0))], { type: r.tipo })); el('a', { href: u, download: r.arquivo }).click(); setTimeout(() => URL.revokeObjectURL(u), 10000); toast('Baixado: ' + r.arquivo); };

// ---------- editor de fórmula ----------
/** Autocompletar numa caixa de texto. sugerir(palavra, textoAntes) -> [{texto, tipo, inserir?, dica?}] */
export const formula = (t, sugerir) => {
  t.spellcheck = false; t.classList.add('formula'); let cx = null, it = [], k = 0;
  const fecha = () => { cx?.remove(); cx = null; };
  const palavra = () => /(?:'[^']*'?|[\p{L}_][\p{L}\d_.]*)?(?:\[[^\]]*)?$/u.exec(t.value.slice(0, t.selectionStart))?.[0] ?? '';
  const aplica = i => { const s = it[i]; if (!s) return; const p = palavra(), a = t.selectionStart, tx = s.inserir ?? s.texto; t.setRangeText(tx, a - p.length, a, 'end'); fecha(); t.dispatchEvent(new Event('input', { bubbles: true })); fecha(); t.focus(); };
  const mostra = forca => {
    fecha(); const p = palavra(); if (!p && forca !== true || document.activeElement !== t) return; it = sugerir(p, t.value.slice(0, t.selectionStart)).slice(0, 12); if (!it.length || (it.length === 1 && it[0].texto === p)) return; k = 0;
    cx = el('div', { class: 'sugestoes', role: 'listbox' }, it.map((s, i) => el('div', { role: 'option', 'aria-selected': i === 0, onmousedown: e => { e.preventDefault(); aplica(i); } }, el('b', {}, s.texto), el('small', {}, s.tipo ?? ''))));
    (t.closest('dialog') ?? document.body).append(cx); const r = t.getBoundingClientRect(); cx.style.left = r.left + 'px'; cx.style.top = Math.min(r.bottom + 2, innerHeight - cx.offsetHeight - 4) + 'px'; cx.style.minWidth = Math.min(r.width, 320) + 'px';
  };
  t.addEventListener('input', mostra); t.addEventListener('blur', fecha);
  t.addEventListener('keydown', e => { if (e.ctrlKey && e.code === 'Space') { e.preventDefault(); return mostra(true); } if (!cx) return; if (e.key === 'ArrowDown' || e.key === 'ArrowUp') { k = (k + (e.key === 'ArrowDown' ? 1 : it.length - 1)) % it.length; [...cx.children].forEach((c, i) => c.setAttribute('aria-selected', i === k)); } else if (e.key === 'Tab' || e.key === 'Enter') aplica(k); else if (e.key === 'Escape') fecha(); else return; e.preventDefault(); e.stopPropagation(); });
  return t;
};

// ---------- formulário ----------
const rot = o => typeof o === 'object' ? o : { value: o, label: o };
/** Cria um controle. Tipos: texto, numero, area, check, opcao, multi, formula, cor, data, lista. */
export const controle = (c, val) => {
  const v = val ?? c.valor, base = { name: c.nome, 'aria-label': c.rotulo, class: 'input', placeholder: c.dica };
  if (c.cria) return c.cria(v, c);
  if (c.tipo === 'oculto') { const i = el('input', { type: 'hidden' }); return { no: i, ler: () => v, i }; }
  if (c.tipo === 'check') { const i = el('input', { type: 'checkbox', name: c.nome, 'aria-label': c.rotulo }); i.checked = !!v; return { no: i, ler: () => i.checked, i }; }
  if (c.tipo === 'opcao') { const ops = c.opcoes.map(rot), i = el('select', base, ops.map(o => el('option', { value: o.value }, o.label))); i.selectedIndex = Math.max(0, v == null ? 0 : ops.findIndex(o => o.value === v || String(o.value) === String(v))); return { no: i, ler: () => { const o = ops[i.selectedIndex]; return o ? o.value : ''; }, i }; }
  if (c.tipo === 'multi') { const ops = c.opcoes.map(rot), s = new Set(v ?? []); const no = el('div', { class: 'multi', role: 'group', 'aria-label': c.rotulo }, ops.map(o => { const i = el('input', { type: 'checkbox', onchange: () => i.checked ? s.add(o.value) : s.delete(o.value) }); i.checked = s.has(o.value); return el('label', {}, i, o.label); })); return { no, ler: () => [...s].filter(x => ops.some(o => o.value === x)) }; }
  if (c.tipo === 'lista') {
    const linhas = [], corpo = el('div', { class: 'linhas' });
    const add = l => { const cs = c.campos.map(k => [k, controle(k, l?.[k.nome])]), ve = () => { const x = Object.fromEntries(cs.map(([k, z]) => [k.nome, z.ler()])); for (const [k, z] of cs) if (k.se) (k.tipo === 'check' ? z.no.closest('label') : z.no).hidden = !k.se(x); }; const r = { cs, no: el('div', { class: 'linha' }, cs.map(([k, x]) => k.tipo === 'check' ? el('label', { class: 'mini', title: k.rotulo }, x.no, k.rotulo) : x.no), c.ordenar ? [['Subir linha', 'arrow_up', -1], ['Descer linha', 'arrow_down', 1]].map(([t, ic, n]) => el('button', { type: 'button', class: 'btn ib', title: t, onclick: () => { const i = linhas.indexOf(r), j = i + n; if (j < 0 || j >= linhas.length) return; linhas.splice(i, 1); linhas.splice(j, 0, r); n < 0 ? r.no.previousElementSibling.before(r.no) : r.no.nextElementSibling.after(r.no); } }, icon(ic))) : null, el('button', { type: 'button', class: 'btn ib', title: 'Remover linha', onclick: () => { linhas.splice(linhas.indexOf(r), 1); r.no.remove(); } }, icon('dismiss'))) }; if (c.campos.some(k => k.se)) { r.no.addEventListener('input', ve); r.no.addEventListener('change', ve); ve(); } linhas.push(r); corpo.append(r.no); };
    (v?.length ? v : c.vazia ? [] : [null]).forEach(add);
    return { no: el('div', { class: 'lista' }, corpo, el('button', { type: 'button', class: 'btn', onclick: () => add() }, icon('add'), c.adicionar ?? 'Adicionar')), add, ler: () => linhas.map(l => Object.fromEntries(l.cs.map(([k, x]) => [k.nome, x.ler()]))) };
  }
  const area = c.tipo === 'area' || c.tipo === 'formula', i = el(area ? 'textarea' : 'input', { ...base, type: area ? null : { numero: 'number', cor: 'color', data: 'date', datahora: 'datetime-local', senha: 'password' }[c.tipo] ?? 'text', step: c.tipo === 'numero' ? 'any' : null, rows: area ? c.linhas ?? 3 : null, required: c.obrigatorio, min: c.min, max: c.max });
  if (v != null) i.value = v; if (c.tipo === 'cor' && !v) i.value = '#ffffff'; if (c.tipo === 'formula' && c.sugerir) formula(i, c.sugerir);
  return { no: i, ler: () => c.tipo === 'numero' ? (i.value === '' ? null : +i.value) : i.value, i };
};
/** Janela com campos; devolve os valores ou null. `conferir(valores)` pode lançar erro e a janela continua aberta. */
export const FICA = Symbol('fica');
export const form = ({ titulo, campos = [], ok = 'OK', corpo, valores = {}, conferir, larga, soOk }) => new Promise(res => {
  const cs = campos.map(c => [c, controle(c, valores[c.nome])]); let out = null; const er = el('p', { class: 'erro', role: 'alert' });
  const visivel = () => { const v = Object.fromEntries(cs.map(([c, x]) => [c.nome, x.ler()])); cs.forEach(([c, x]) => { if (c.se) { const s = !!c.se(v); x.caixa.hidden = !s; if (x.i) x.i.disabled = !s; } }); };
  const envia = async e => { e.preventDefault(); const v = Object.fromEntries(cs.map(([c, x]) => [c.nome, x.ler()])); er.textContent = ''; try { const r = conferir ? await conferir(v) : v; if (r === FICA) return; out = r ?? v; d.close(); } catch (x) { er.textContent = x.message; } };
  const d = el('dialog', { class: 'dialog' + (larga ? ' larga' : ''), 'aria-label': titulo }, el('form', { onsubmit: envia, onchange: visivel }, el('h2', {}, titulo), corpo ?? null,
    cs.map(([c, x]) => x.caixa = c.tipo === 'check' ? el('label', { class: 'field check' }, x.no, c.rotulo) : el(c.cria || c.tipo === 'multi' || c.tipo === 'lista' ? 'div' : 'label', { class: 'field' }, el('span', {}, c.rotulo), x.no, c.ajuda ? el('small', {}, c.ajuda) : null)), er,
    el('div', { class: 'actions' }, el('button', { class: 'btn primary', type: 'submit' }, ok), soOk ? null : el('button', { class: 'btn', type: 'button', onclick: () => d.close() }, 'Cancelar'))));
  d.addEventListener('close', () => { d.remove(); res(out); }); document.body.append(d); visivel(); d.showModal(); $('.field:not([hidden]) input:not([type=checkbox]),.field textarea', d)?.focus();
});

// ---------- grade ----------
/** Tabela simples. colunas: [{nome, num, ...}]; linhas: [[texto]]. */
export const grade = ({ colunas, linhas, cab, celula, aoClicar }) => el('table', { class: 'grade' },
  el('thead', {}, el('tr', {}, colunas.map((c, i) => cab ? cab(c, i) : el('th', { class: c.num ? 'num' : null }, c.nome)))),
  el('tbody', {}, linhas.map((l, r) => el('tr', { onclick: aoClicar ? e => aoClicar(r, e) : null }, l.map((v, i) => celula ? celula(v, i, r) : el('td', { class: colunas[i]?.num ? 'num' : null, title: String(v ?? '') }, String(v ?? '')))))));
export const val = v => v == null ? '' : typeof v === 'object' ? 'Erro: ' + v.erro : typeof v === 'boolean' ? (v ? 'Verdadeiro' : 'Falso') : typeof v === 'number' ? v.toLocaleString('pt-BR', { maximumFractionDigits: 10, useGrouping: false }) : /^\d{4}-\d\d-\d\d(T|$)/.test(v) ? v.slice(8, 10) + '/' + v.slice(5, 7) + '/' + v.slice(0, 4) + (v.length > 10 ? ' ' + v.slice(11) : '') : String(v);
/** Bloco recolhível de painel. */
export const secao = (t, aberta, ...f) => { const d = el('details', { class: 'secao' }, el('summary', {}, t), el('div', {}, ...f)); d.open = aberta; return d; };
export const prop = (r, no) => el('label', { class: 'prop' }, el('span', {}, r), no);
/** Tela inicial: lista de documentos com abrir, renomear, duplicar e excluir. */
export const inicio = ({ titulo, texto, itens, icone, acoes, abrir, menu }) => el('div', { class: 'home inicio' }, el('h1', {}, titulo), el('p', {}, texto), el('div', { class: 'acoes' }, acoes.map(a => button(a))),
  itens.length ? el('div', { class: 'tiles' }, itens.map(i => el('div', { class: 'card tile doc-item', tabindex: 0, 'data-doc': i.nome, onclick: () => abrir(i.nome), onkeydown: e => { if (e.key === 'Enter' && e.target === e.currentTarget) abrir(i.nome); }, oncontextmenu: e => { e.preventDefault(); menu(i.nome, e.clientX, e.clientY); } }, icon(icone), el('b', {}, i.nome), el('span', {}, i.detalhe ?? 'Alterado em ' + val(i.modificado)), el('button', { class: 'btn ib mais', title: 'Mais opções', 'aria-label': 'Opções de ' + i.nome, onclick: e => { e.stopPropagation(); menu(i.nome, e.clientX, e.clientY); } }, icon('more_horizontal'))))) : el('p', { class: 'vazio' }, 'Nada aqui ainda. Comece criando um novo.'));
/** Arrastar com o mouse: mover(dx, dy) durante e fim(dx, dy, mexeu). */
export const arrastar = (e, mover, fim) => { const x = e.clientX, y = e.clientY; let m = false; const mv = v => { const dx = v.clientX - x, dy = v.clientY - y; if (!m && Math.abs(dx) + Math.abs(dy) < 4) return; m = true; mover(dx, dy); }; const up = v => { removeEventListener('pointermove', mv); removeEventListener('pointerup', up); fim(v.clientX - x, v.clientY - y, m); }; addEventListener('pointermove', mv); addEventListener('pointerup', up); };
/** Segundo clique no mesmo ponto. O navegador zera `detail` quando a linha foi redesenhada no primeiro. */
let ult = { t: -1e9 };
addEventListener('keydown', () => { ult = { t: -1e9 }; }, true); // clicar, usar o teclado e clicar de novo são dois cliques
// clicar em outro lugar entre os dois cliques desfaz o duplo
document.addEventListener('click', e => { if (Math.abs(e.clientX - ult.x) >= 5 || Math.abs(e.clientY - ult.y) >= 5) ult = { t: -1e9 }; }, true);
export const duplo = e => { const d = e.timeStamp - ult.t < 500 && Math.abs(e.clientX - ult.x) < 5 && Math.abs(e.clientY - ult.y) < 5; ult = d ? { t: -1e9 } : { t: e.timeStamp, x: e.clientX, y: e.clientY }; return d; };
export const espera = (f, ms = 250) => { let t; return (...a) => { clearTimeout(t); t = setTimeout(() => f(...a), ms); }; };
export const digitando = () => /^(INPUT|TEXTAREA|SELECT)$/.test(document.activeElement?.tagName) || document.activeElement?.isContentEditable || !!$('dialog[open]');
/** Mudança feita fora da tela (Claude, outro app): recarrega já, ou assim que a pessoa sair do campo que está editando. Busca não conta como edição. */
export const aoMudarFora = (recarrega, { livre = () => false, pula = () => false } = {}) => {
  let falta = false;
  const chega = async () => {
    await solto(); if (pula()) return;
    const a = document.activeElement, busca = !$('dialog[open]') && a?.matches?.('input[type=search]');
    if (digitando() && !busca && !livre(a)) { falta = true; return; }
    falta = false; const v = busca && [a.getAttribute('aria-label'), a.selectionStart]; await recarrega();
    if (v) { const i = $$('input[type=search]').find(x => x.getAttribute('aria-label') === v[0]); if (i && document.activeElement !== i) { i.focus(); i.setSelectionRange(v[1], v[1]); } }
  };
  so.onExternalChange(chega); const tenta = () => { if (falta) setTimeout(chega, 200); }; addEventListener('focusout', tenta); addEventListener('close', tenta, true);
};
/** Comando de outro app do grupo, pela mesma API local (o app Dados é a fonte dos demais). */
export const callEm = async (app, c, a = {}) => { const r = await fetch(`/api/${app}/${c}`, { method: 'POST', headers: { 'X-SO-Token': window.SO.token }, body: JSON.stringify(a) }); const v = await r.json(); if (!r.ok) throw new Error(v.error); return v; };
/** Ligações do formulário de registro com o app Dados. */
export const apiDados = (tabela, id, extra = {}) => ({
  regras: (valores, novo, formulario = '') => callEm('dados', 'avaliar_regras', { tabela, valores, novo, formulario }),
  buscar: async (t, busca) => { const d = await callEm('dados', 'ver_tabela', { tabela: t }); return (await callEm('dados', 'consultar', { tabela: t, busca, n: 12 })).registros.map(r => ({ _id: r._id, texto: r._texto[d.principal] ?? '' })); },
  baixar: coluna => callEm('dados', 'baixar_anexo', { tabela, id, coluna }), baixarArquivo: async coluna => baixar(await callEm('dados', 'baixar_anexo', { tabela, id, coluna })), ...extra });
/** HTML de conteúdo não confiável: só marcas de texto e estilos simples. */
export const htmlSeguro = s => {
  const ok = new Set('B I U S EM STRONG P BR DIV SPAN H1 H2 H3 H4 UL OL LI TABLE THEAD TBODY TR TD TH HR SMALL SUB SUP CODE PRE BLOCKQUOTE A IMG DETAILS SUMMARY'.split(' ')), fora = new Set('SCRIPT STYLE IFRAME OBJECT EMBED TEMPLATE SVG MATH NOSCRIPT'.split(' ')), est = /^(color|background|background-color|font-size|font-weight|font-style|text-align|padding|margin|border|border-radius|width|height)$/;
  const cp = (n, p) => { for (const f of n.childNodes) { if (f.nodeType === 3) p.append(f.data); else if (f.nodeType === 1) { if (fora.has(f.tagName.toUpperCase())) continue; if (!ok.has(f.tagName)) { cp(f, p); continue; } const e = document.createElement(f.tagName); for (const k of f.style ?? []) { const v = f.style.getPropertyValue(k); if (est.test(k.replace(/-(top|left|right|bottom)(-.*)?$|-(style|color)$/, m => k.startsWith('border') || /^(margin|padding)/.test(k) ? '' : m)) && !/url|expression/i.test(v)) e.style.setProperty(k, v); } if (f.tagName === 'IMG') { if (!/^data:image\/(png|jpeg|gif|webp);base64,/.test(f.getAttribute('src') ?? '')) continue; e.src = f.getAttribute('src'); e.alt = f.alt; } if (f.tagName === 'A' && /^(https?|mailto):/i.test(f.getAttribute('href') ?? '')) { e.href = f.getAttribute('href'); e.rel = 'noopener noreferrer'; e.target = '_blank'; } cp(f, e); p.append(e); } } };
  const o = document.createDocumentFragment(); cp(new DOMParser().parseFromString(String(s), 'text/html').body, o); return o;
};
