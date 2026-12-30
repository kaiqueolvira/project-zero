// Biblioteca de interface comum (Fluent). Sem dependências.
import * as idioma from './idioma.js';
const SO = window.SO; SO.config ??= {};
// Idioma da interface, por app. Em português nada é carregado nem vigiado.
if ((SO.config.apps?.[SO.app]?._idioma ?? 'pt') !== 'pt') await idioma.liga(SO.app, SO.config.apps[SO.app]._idioma).catch(() => false);
export const el = (tag, attrs = {}, ...kids) => {
  const e = document.createElement(tag);
  for (const [k, v] of Object.entries(attrs)) {
    if (v == null || v === false) continue;
    if (k.startsWith('on')) e.addEventListener(k.slice(2), v); else e.setAttribute(k, v === true ? (k.startsWith('aria-') ? 'true' : '') : v);
  }
  e.append(...kids.flat().filter(k => k != null)); return e;
};
export const icon = n => el('i', { class: 'ico', 'aria-hidden': 'true', style: `--i:url(/shared/icons/${n}.svg)` });
let lastRev = null, busy = 0, trechos = []; const ouvintes = new Set();
const pedir = async (path, body, extra) => {
  const r = await fetch('/api/' + path, { method: 'POST', headers: { 'X-SO-Token': SO.token, ...extra }, body: JSON.stringify(body ?? {}) });
  const v = await r.json(); if (!r.ok) throw new Error(v.error); return [v, r.headers.get('X-SO-Antes'), r.headers.get('X-SO-Rev')];
};
const post = async (path, body) => (await pedir(path, body))[0];
const maior = (a, b) => a.length - b.length || (a < b ? -1 : a > b ? 1 : 0);
// Cada resposta diz a versão antes e depois dela. Se a corrente não fecha, alguém de fora gravou no meio.
const conferir = () => {
  const t = trechos; trechos = []; if (!t.length) return;
  if (lastRev === null) lastRev = t.map(x => x[0]).sort(maior)[0];
  const vistas = new Set([lastRev]), gravou = t.filter(x => x[0] !== x[1]); let i;
  while ((i = gravou.findIndex(x => x[0] === lastRev)) >= 0) { lastRev = gravou.splice(i, 1)[0][1]; vistas.add(lastRev); }
  const fora = gravou.length > 0 || t.some(x => !vistas.has(x[1]));
  lastRev = [lastRev, ...t.map(x => x[1])].sort(maior).at(-1);
  if (fora) setTimeout(() => ouvintes.forEach(f => f()));
};
// Sem versão na resposta (d null): executável antigo, ainda não recompilado.
export const call = async (cmd, args, extra) => {
  busy++; try { const [v, a, d] = await pedir(`${SO.app}/${cmd}`, args, extra); if (d !== null) trechos.push([a, d]); else lastRev = await post(`${SO.app}/rev`); return v; } finally { if (!--busy) conferir(); }
};
/** Chamadas ainda sem resposta. */
export const ocupado = () => busy;
// IA aos poucos: const p = so.callIA('resumir', args, t => { caixa.textContent = t; }); botão Parar -> p.parar(); resultado -> await p.fim
export const callIA = (cmd, args, aoTexto) => {
  const tarefa = crypto.randomUUID(); let ultimo = '', vivo = true;
  const ver = async () => { while (vivo) { await new Promise(r => setTimeout(r, 150)); const r = vivo && await post('_host/ia_texto', { tarefa }).catch(() => null); if (vivo && r?.texto && r.texto !== ultimo) aoTexto?.(ultimo = r.texto); } };
  const fim = call(cmd, args, { 'X-SO-Tarefa': tarefa }).finally(() => { vivo = false; }); ver();
  return { fim, parar: () => post('_host/ia_parar', { tarefa }) };
};
// Pacote: abrir arquivo no app certo, outra janela ({app, hash, largura, altura, topo, lado}) e o arquivo com que esta janela foi aberta.
export const abrirArquivo = caminho => post('_host/abrir', { caminho });
export const novaJanela = o => post('_host/janela', { app: SO.app, ...o });
export const arquivoInicial = () => { if (!SO.abrir || sessionStorage.soAberto) return null; sessionStorage.soAberto = 1; return SO.abrir; };
// Link externo: sempre pergunta antes, mostrando o endereço inteiro.
export const abrirLink = async url => { if (await dialog({ title: 'Abrir no navegador?', body: el('p', { style: 'word-break:break-all' }, url), ok: 'Abrir' })) return post('_host/link', { url }); };
// Gravar o que está pendente antes de a janela fechar: so.aoFechar(async () => { await gravar(); }). A janela espera até 5 s.
const saidas = new Set(); export const aoFechar = f => { saidas.add(f); return () => saidas.delete(f); };
window.__soFechar = async () => { await Promise.allSettled([...saidas].map(async f => f())); window.ipc?.postMessage('fechar'); };
export const modelosIA = () => post('_host/ia_modelos', { app: SO.app });
// Configurações: `config` é só deste app; `configPacote` vale para todos (tema, ia).
export const configPacote = async parcial => { SO.config = await post('_host/config_gravar', parcial); };
export const config = { ler: (k, padrao) => SO.config.apps?.[SO.app]?.[k] ?? padrao, gravar: (k, v) => configPacote({ apps: { [SO.app]: { [k]: v } } }) };
// Chama fn quando o MCP (ou outra janela) muda os dados deste app.
export const onExternalChange = fn => { ouvintes.add(fn); return () => ouvintes.delete(fn); };
setInterval(async () => {
  if (busy || !ouvintes.size) return; const r = await post(`${SO.app}/rev`).catch(() => null);
  if (busy || r === null) return; if (lastRev === null) lastRev = r; else if (maior(r, lastRev) > 0) { lastRev = r; ouvintes.forEach(f => f()); }
}, 1000);

// Comandos: todo botão nasce de um registro, e o teste cobra que todos foram acionados.
const cmds = new Map(), fired = new Set(), failed = [];
window.__so = { cmds, fired, failed };
export const register = c => { cmds.set(c.id, c); return c; };
export const run = async (id, ev) => {
  const c = cmds.get(id); if (!c) throw new Error('comando não registrado: ' + id);
  if (c.enabled && !c.enabled()) return;
  fired.add(id);
  try { await c.run(ev); } catch (e) { failed.push(`${id}: ${e.message}`); toast(e.message, 'error'); }
  refresh();
};
export const refresh = () => document.querySelectorAll('[data-cmd]').forEach(b => {
  const c = cmds.get(b.dataset.cmd); if (!c) return;
  b.disabled = !!(c.enabled && !c.enabled()); if (c.checked) b.setAttribute('aria-pressed', !!c.checked());
});
// key: 'ctrl+s' e/ou keys: ['f12', { tecla: 'delete', quando: '.grade' }]. `quando` é seletor (onde está o foco) ou função; com contexto ganha do sem contexto.
const teclas = c => [c.key, ...(c.keys ?? [])].filter(Boolean).map(k => typeof k === 'string' ? { tecla: k } : k);
export const button = (id, cls = '') => {
  const c = cmds.get(id); if (!c) throw new Error('comando não registrado: ' + id);
  return el('button', { class: 'btn ' + cls, 'data-cmd': id, title: c.label + (teclas(c)[0] ? ` (${teclas(c)[0].tecla})` : ''), onmousedown: e => e.preventDefault(), onclick: e => run(id, e) }, c.icon ? icon(c.icon) : null, el('span', {}, c.label));
};
const EDICAO = /^(shift\+)?(enter|tab|.)$|^(ctrl\+)?(shift\+)?(delete|backspace|insert|home|end|page(up|down)|arrow(left|right|up|down))$|^ctrl\+(shift\+)?[acvxyz]$/;
addEventListener('keydown', e => {
  const k = [(e.ctrlKey || e.metaKey) && 'ctrl', e.altKey && 'alt', e.shiftKey && 'shift', e.key.toLowerCase()].filter(Boolean).join('+');
  const vale = q => typeof q === 'function' ? q(e) : !!e.target.closest?.(q);
  const l = [...cmds.values()].flatMap(c => teclas(c).filter(t => t.tecla === k && (!t.quando || vale(t.quando))).map(t => [c, !!t.quando]));
  l.sort((a, b) => b[1] - a[1]); const c = (l.find(([c, q]) => q && (!c.enabled || c.enabled())) ?? l.find(x => !x[1]) ?? l[0])?.[0];
  if (c) {
    // Comando desligado não rouba tecla de edição: Delete, Ctrl+C/V/X/Z... seguem para o campo. As outras (Ctrl+S) continuam barradas, senão o navegador age.
    if (c.enabled && !c.enabled() && EDICAO.test(k)) return;
    e.preventDefault(); run(c.id, e); return;
  }
  if (faixa && k === 'alt+q') { e.preventDefault(); faixa.buscar(); } else if (faixa && k === 'ctrl+f1') { e.preventDefault(); faixa.recolher(); }
});

// Barra de título + faixa de opções + conteúdo + barra de status. items aceita id de comando ou elemento.
// `preferencias`: campos do app no diálogo de preferências (mesmo formato de `dialog`), guardados em `config`; `aoMudar` roda ao salvar.
let faixa = null;
export const shell = ({ tabs, content, status, title, preferencias = [], aoMudar }) => {
  const app = SO.apps.find(a => a.id === SO.app); document.documentElement.style.setProperty('--brand', app.color);
  const bar = el('div', { class: 'ribbon', role: 'tabpanel' }), list = el('div', { class: 'tabs', role: 'tablist' });
  let atual = 0; const show = i => {
    atual = i;
    [...list.children].forEach((b, j) => b.setAttribute('aria-selected', i === j));
    bar.replaceChildren(...tabs[i].groups.map(g => el('div', { class: 'group', 'data-grupo': `${tabs[i].label}/${g.label}` }, el('div', { class: 'items' }, ...g.items.map(x => typeof x === 'string' ? button(x) : x)), el('small', {}, g.label)))); ocultar(); refresh();
  };
  tabs.forEach((t, i) => list.append(el('button', { role: 'tab', class: 'tab', onclick: () => { show(i); document.body.classList.add('faixa-temp'); } }, t.label)));
  const name = el('span', { class: 'doc' }, title ?? ''), st = el('footer', { class: 'status' }, status ?? '');
  const rapido = el('span', { class: 'rapido' }), bt = (ic, t, f) => el('button', { class: 'tbtn', type: 'button', title: t, 'aria-label': t, onclick: f }, icon(ic));
  const ocultar = () => { const o = config.ler('_ocultos', []); bar.querySelectorAll('[data-grupo]').forEach(g => { g.hidden = o.includes(g.dataset.grupo); }); };
  const pintarRapido = () => { rapido.replaceChildren(...config.ler('_rapido', []).filter(i => cmds.has(i)).map(i => bt(cmds.get(i).icon ?? 'star', cmds.get(i).label, e => run(i, e)))); };
  const recolher = () => { const r = document.body.classList.toggle('faixa-rec'); document.body.classList.remove('faixa-temp'); return config.gravar('_recolhida', r); };
  // Comandos que estão na faixa, para busca e teclas Alt. Aciona o próprio botão, na aba dele.
  const daFaixa = () => { const volta = atual, r = []; tabs.forEach((t, i) => { show(i); bar.querySelectorAll('[data-cmd]').forEach(b => { if (!b.closest('[hidden]')) r.push({ i, id: b.dataset.cmd, texto: b.textContent.trim() || b.title, aba: t.label, icone: cmds.get(b.dataset.cmd)?.icon, n: [...bar.querySelectorAll('[data-cmd]')].indexOf(b) }); }); }); show(volta); return r; };
  // `itens` no comando (lista ou função que devolve a lista) diz o que o menu dele tem dentro; a busca acha esses também. Desligado fica de fora.
  const dosMenus = r => { const tem = new Set(r.map(x => x.id)); for (const p of r) { const m = cmds.get(p.id), v = (typeof m?.itens === 'function' ? m.itens() : m?.itens) ?? []; for (const id of v) { const c = cmds.get(id); if (!c || tem.has(id) || c.enabled && !c.enabled()) continue; tem.add(id); r.push({ id, texto: c.label, aba: m.label, icone: c.icon, menu: true }); } } return r; };
  const acionar = c => { if (c.menu) return run(c.id); if (c.i !== atual) show(c.i); document.body.classList.add('faixa-temp'); bar.querySelectorAll('[data-cmd]')[c.n]?.click(); };
  const buscar = () => {
    const todos = dosMenus(daFaixa()), sem = s => s.normalize('NFD').replace(/[\u0300-\u036f]/g, '').toLowerCase(), lista = el('div', { class: 'achados', role: 'listbox' }); let vis = [], k = 0;
    const d = el('dialog', { class: 'dialog achar', 'aria-label': 'Achar comando' }), i = el('input', { class: 'input', 'aria-label': 'Nome do comando', placeholder: 'O que você quer fazer?' });
    const ir = c => { d.close(); if (c) acionar(c); };
    const pinta = () => { const q = sem(i.value).split(/\s+/).filter(Boolean); vis = todos.filter(c => q.every(p => sem(c.texto + ' ' + c.aba).includes(p))).slice(0, 12); k = Math.max(0, Math.min(k, vis.length - 1));
      lista.replaceChildren(...vis.map((c, j) => el('button', { class: 'btn', type: 'button', role: 'option', 'aria-selected': String(j === k), onclick: () => ir(c) }, c.icone ? icon(c.icone) : null, el('span', {}, c.texto), el('small', {}, c.aba))), vis.length ? '' : 'Nenhum comando com esse nome.'); };
    i.addEventListener('input', () => { k = 0; pinta(); });
    d.addEventListener('keydown', e => { e.stopPropagation(); if (e.key === 'ArrowDown' || e.key === 'ArrowUp') { e.preventDefault(); k += e.key === 'ArrowDown' ? 1 : -1; pinta(); } else if (e.key === 'Enter' && e.target === i) { e.preventDefault(); ir(vis[k]); } });
    d.addEventListener('close', () => d.remove()); d.append(i, lista); document.body.append(d); d.showModal(); pinta(); i.focus();
  };
  const preferir = async () => {
    const m = await modelosIA().catch(() => ({ modelos: [] })), ops = r => [{ value: '', label: r }, ...m.modelos.map(x => ({ value: x.nome, label: x.nome + (x.imagem ? ' (entende imagem)' : '') }))], c = SO.config;
    const r = await dialog({ title: 'Preferências', ok: 'Salvar', fields: [
      { name: '_tema', label: 'Tema (todos os apps)', value: c.tema ?? 'sistema', options: [{ value: 'sistema', label: 'Igual ao Windows' }, { value: 'light', label: 'Claro' }, { value: 'dark', label: 'Escuro' }] },
      { name: '_ia', label: 'Modelo de IA (todos os apps)', value: c.ia?.modelo ?? '', options: ops('Padrão') },
      { name: '_ia_app', label: `Modelo de IA só no ${app.name}`, value: c.ia?.por_app?.[SO.app] ?? '', options: ops('O mesmo dos outros') },
      ...(idioma.TEM[SO.app] ? [{ name: '_idioma', label: `Idioma do ${app.name}`, value: config.ler('_idioma', 'pt'), options: ['pt', ...idioma.TEM[SO.app]].map(value => ({ value, label: idioma.IDIOMAS[value] })) }] : []),
      ...preferencias.map(f => ({ ...f, value: config.ler(f.name, f.value) }))] });
    if (!r) return; const mudou = r._idioma && r._idioma !== config.ler('_idioma', 'pt'); const { _tema, _ia, _ia_app, ...meus } = r;
    await configPacote({ tema: _tema, ia: { modelo: _ia, por_app: { [SO.app]: _ia_app } }, apps: { [SO.app]: meus } });
    document.documentElement.style.colorScheme = _tema === 'sistema' ? '' : _tema; dispatchEvent(new Event('so-tema')); aoMudar?.(meus); toast('Preferências salvas');
    // O idioma vale desde a primeira tela: grava o que está pendente e recarrega.
    if (mudou) { await Promise.allSettled([...saidas].map(async f => f())); location.reload(); }
  };
  // Botão direito na faixa: acesso rápido e ocultar grupo.
  bar.addEventListener('contextmenu', e => {
    const id = e.target.closest('[data-cmd]')?.dataset.cmd, g = e.target.closest('[data-grupo]')?.dataset.grupo; if (!id && !g) return; e.preventDefault(); document.querySelector('.menu')?.remove();
    const r = config.ler('_rapido', []), o = config.ler('_ocultos', []), it = (t, f) => el('button', { class: 'btn', type: 'button', role: 'menuitem', onclick: f }, t);
    const m = el('div', { class: 'menu', role: 'menu', style: `left:${Math.min(e.clientX, innerWidth - 260)}px;top:${e.clientY}px` },
      id ? it(r.includes(id) ? 'Tirar do acesso rápido' : 'Pôr no acesso rápido', async () => { await config.gravar('_rapido', r.includes(id) ? r.filter(x => x !== id) : [...r, id]); pintarRapido(); }) : null,
      g ? it('Ocultar este grupo', async () => { await config.gravar('_ocultos', [...o, g]); ocultar(); }) : null,
      o.length ? it('Mostrar grupos ocultos', async () => { await config.gravar('_ocultos', []); ocultar(); }) : null);
    document.body.append(m); setTimeout(() => addEventListener('click', () => m.remove(), { once: true }));
  });
  addEventListener('pointerdown', e => { if (!e.target.closest?.('.ribbon,.tabs,.menu,dialog')) document.body.classList.remove('faixa-temp'); }, true);
  // Alt sozinho mostra as letras das abas; a letra abre a aba e mostra as dos botões.
  let dicas = null, soAlt = false; const LET = '1234567890ABCDEFGHIJKLMNOPQRSTUVWXYZ';
  const sair = () => { dicas?.forEach(x => x.d.remove()); dicas = null; };
  const por = (els, f) => { sair(); dicas = els.slice(0, LET.length ** 2).map((b, i) => { const c = els.length <= LET.length ? LET[i] : LET[Math.floor(i / LET.length)] + LET[i % LET.length], q = b.getBoundingClientRect(), d = el('kbd', { class: 'tecla', style: `left:${q.left + q.width / 2 - 8}px;top:${q.bottom - 12}px` }, c); document.body.append(d); return { c, d, f: () => f(b, i) }; }); };
  const abas = () => por([...list.children], (b, i) => { show(i); document.body.classList.add('faixa-temp'); por([...bar.querySelectorAll('button:not(:disabled)')].filter(x => x.offsetParent), x => { sair(); x.click(); }); });
  let lido = '';
  addEventListener('keydown', e => { soAlt = e.key === 'Alt' && !e.ctrlKey && !e.repeat; if (!dicas || e.key === 'Alt') return; e.preventDefault(); e.stopImmediatePropagation(); if (e.key === 'Escape') { lido = ''; return sair(); }
    lido += e.key.toUpperCase(); const x = dicas.find(x => x.c === lido); if (x) { lido = ''; x.f(); } else if (!dicas.some(x => x.c.startsWith(lido))) { lido = ''; sair(); } }, true);
  addEventListener('keyup', e => { if (e.key === 'Alt' && soAlt) { e.preventDefault(); lido = ''; dicas ? sair() : abas(); } soAlt = false; }); addEventListener('pointerdown', () => { soAlt = false; sair(); }, true); addEventListener('blur', sair);
  faixa = { buscar, recolher }; if (config.ler('_recolhida')) document.body.classList.add('faixa-rec');
  document.body.replaceChildren(el('header', { class: 'titlebar' }, icon(app.icon), el('b', {}, app.name), rapido, name, bt('search', 'Achar comando (Alt+Q)', buscar), bt('chevron_up', 'Faixa compacta (Ctrl+F1)', recolher), bt('settings', 'Preferências', preferir)), list, bar, el('main', { class: 'content' }, content), st);
  show(0); pintarRapido(); return { showTab: show, setTitle: t => { name.textContent = t; }, setStatus: t => st.replaceChildren(t) };
};
export const toast = (msg, kind = 'info') => { const t = el('div', { class: 'toast ' + kind, role: 'status' }, msg); let c = document.querySelector('body>.toasts'); if (!c) document.body.append(c = el('div', { class: 'toasts' })); c.append(t); while (c.children.length > 5) c.firstChild.remove(); setTimeout(() => { t.remove(); if (!c.children.length) c.remove(); }, 3500); };
// fields: [{name,label,type,value,options}] -> objeto com os valores, ou null se cancelar.
export const dialog = ({ title, body, fields = [], ok = 'OK', cancel = 'Cancelar' }) => new Promise(res => {
  const inputs = fields.map(f => {
    const i = f.options ? el('select', { class: 'input', name: f.name }, ...f.options.map(o => el('option', { value: o.value ?? o }, o.label ?? o)))
      : el(f.type === 'textarea' ? 'textarea' : 'input', { class: f.type === 'checkbox' ? '' : 'input', name: f.name, type: f.type === 'textarea' ? null : f.type ?? 'text', min: f.min, max: f.max, step: f.step, placeholder: f.placeholder, required: f.required });
    if (f.type === 'checkbox') i.checked = !!f.value; else if (f.value != null) i.value = f.value; return i;
  });
  let out = null;
  const d = el('dialog', { class: 'dialog', 'aria-label': title }, el('form', { method: 'dialog', onsubmit: () => { out = Object.fromEntries(inputs.map(i => [i.name, i.type === 'checkbox' ? i.checked : i.value])); } },
    el('h2', {}, title), body ?? null, ...fields.map((f, i) => el('label', { class: 'field' }, f.label, inputs[i])),
    el('div', { class: 'actions' }, el('button', { class: 'btn primary', value: 'ok' }, ok), cancel ? el('button', { class: 'btn', type: 'button', onclick: () => d.close() }, cancel) : null)));
  d.addEventListener('close', () => { d.remove(); res(out); }); document.body.append(d); d.showModal();
});
export const confirm = async m => (await dialog({ title: 'Confirmar', body: el('p', {}, m) })) !== null;
export const menu = (x, y, ids) => {
  document.querySelector('.menu')?.remove();
  const m = el('div', { class: 'menu', role: 'menu' }, ...ids.map(i => i === '-' ? el('hr') : button(i))); document.body.append(m);
  m.style.left = Math.min(x, innerWidth - m.offsetWidth - 4) + 'px'; m.style.top = Math.min(y, innerHeight - m.offsetHeight - 4) + 'px';
  const abriu = window.event, fecha = e => { if (e === abriu) return; removeEventListener('click', fecha); m.remove(); }; addEventListener('click', fecha); refresh(); return m;
};
