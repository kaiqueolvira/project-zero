// Peças de tela comuns aos apps deste grupo.
import { DENTRO } from './dentro.js';
import * as so from '/shared/so.js';
export * from '/shared/so.js';
export { prefs, lerPrefs, gravarPrefs, menu, comMenu, atalho, atalhos, teclaDe, aplicarTema, shell, escolherCor, abaixo, PAPEL, paginar, imprimir, achar, localizar, fecharLocalizar, vozes, ouvir, calar, leitura, simbolos } from './pecas.js';
import { atalhos } from './pecas.js';
const { el, icon, run } = so;
// Enquanto o mouse está pressionado ninguém redesenha: senão o clique cai num botão que já não existe.
let apertado = false, soltos = [];
const soltou = () => setTimeout(() => { apertado = false; soltos.splice(0).forEach(f => f()); });
addEventListener('pointerdown', () => { apertado = true; }, true); for (const e of ['pointerup', 'pointercancel', 'dragend', 'drop']) addEventListener(e, soltou, true); addEventListener('blur', soltou); addEventListener('pointermove', e => { if (apertado && !e.buttons) soltou(); }, true);
// Chamada ao Rust. `visto` é a versão dos dados que a tela mostra; diferente disso, alguém de fora (MCP) mudou algo.
// Cada resposta traz a versão de antes e a de depois. A leitura principal vale pela de antes; a gravação daqui só avança quando
// partiu do que a tela já mostrava. Assim, mudança de fora que chegue no meio de uma gravação nunca passa despercebida.
let visto = null, ocupada = 0, principal = null; const minhas = new Map();
export const leituras = p => { principal = p; };
const pede = async (c, a) => { const r = await fetch(`/api/${window.SO.app}/${c}`, { method: 'POST', headers: { 'X-SO-Token': window.SO.token }, body: JSON.stringify(a ?? {}) }), v = await r.json(); if (!r.ok) throw new Error(v.error); return [v, r.headers.get('X-SO-Antes'), r.headers.get('X-SO-Rev')]; }, post = async (c, a) => (await pede(c, a))[0];
export const call = async (c, a) => {
  ocupada++; let v; try { let antes, dep; [v, antes, dep] = await pede(c, a); if (c === principal) { visto = antes; minhas.clear(); } else if (antes != null && antes !== dep) { minhas.set(antes, dep); while (minhas.has(visto)) { const n = minhas.get(visto); minhas.delete(visto); visto = n; } } } finally { ocupada--; }
  if (apertado) await new Promise(f => { soltos.push(f); setTimeout(f, 1500); }); return v;
};
// Comandos rodam um de cada vez, na ordem dos cliques: o próximo já vê o resultado do anterior.
// `solto: true` para os demorados (IA). Um comando não pode esperar por run() de outro.
let fila = Promise.resolve();
// Quem abriu um diálogo ocupa a fila até ele fechar. Por isso cada diálogo aberto tem fila própria: vale a do que está por cima.
const filas = new WeakMap(); const entra = f => { const d = [...document.querySelectorAll('dialog[open]')].at(-1), p = ((d ? filas.get(d) : fila) ?? Promise.resolve()).then(f), q = p.catch(() => {}); if (d) filas.set(d, q); else fila = q; return p; };
/** Chama um comando de dentro de outro. `run` aqui travaria: esperaria a fila que ele mesmo ocupa. */
export const direto = (id, a) => { const c = so.cmds?.get(id) ?? window.__so.cmds.get(id); return (c.cru ?? c.run)(a); };
export const register = c => so.register(c.solto ? { itens: DENTRO[c.id], ...c } : { itens: DENTRO[c.id], ...c, cru: c.run, run: a => { const d = document.activeElement; if (d?.ini !== undefined && d.value !== d.ini) d.blur(); return entra(() => c.run(a)); } });
// Gravação de campo entra na mesma fila dos comandos.
export const naFila = f => entra(() => tentar(f));
export const $ = (s, r = document) => r.querySelector(s);
export const $$ = (s, r = document) => [...r.querySelectorAll(s)];
// Botão de um comando registrado, com argumento (item da lista, cor...).
export const acao = (id, arg, { icone, rotulo, cls = '', conteudo, ...at } = {}) => {
  const c = window.__so.cmds.get(id); if (!c) throw new Error('comando não registrado: ' + id);
  for (const k in at) if (k.startsWith('aria-') && typeof at[k] === 'boolean') at[k] = String(at[k]);
  const ic = icone === undefined ? c.icon : icone, t = rotulo === undefined ? c.label : rotulo;
  return el('button', { type: 'button', class: 'btn ' + cls, 'data-cmd': id, title: at.title ?? c.label, 'aria-label': t ? null : at.title ?? c.label, ...at, onclick: e => { e.stopPropagation(); run(id, arg); } }, conteudo ?? [ic ? icon(ic) : null, t ? el('span', {}, t) : null]);
};
export const soIcone = (id, arg, o = {}) => acao(id, arg, { rotulo: '', cls: 'ic', ...o });
// Campo que grava ao sair ou no Enter; Esc volta ao valor anterior.
export const campo = (valor, salvar, at = {}) => {
  const i = el(at.type === 'textarea' ? 'textarea' : 'input', { class: 'input', ...at, type: at.type === 'textarea' ? null : at.type ?? 'text' });
  i.value = i.ini = String(valor ?? '');
  const ver = () => { if (i.isConnected && i.value !== i.ini) { i.ini = i.value; naFila(() => salvar(i.value)); } };
  i.addEventListener('change', ver); i.addEventListener('blur', ver);
  i.addEventListener('keydown', e => { if (e.key === 'Enter' && at.type !== 'textarea') i.blur(); if (e.key === 'Escape') { i.value = i.ini; i.blur(); } });
  return i;
};
// Redesenha sem roubar o foco nem perder o que está sendo digitado (acha o campo pelo aria-label).
export const repor = (caixa, ...k) => {
  const a = document.activeElement, r = a?.ariaLabel && caixa.contains(a) && !a.isContentEditable ? { l: a.ariaLabel, n: $$('[aria-label]', caixa).filter(x => x.ariaLabel === a.ariaLabel).indexOf(a), v: a.value, sujo: a.ini !== undefined ? a.value !== a.ini : /^(INPUT|TEXTAREA)$/.test(a.tagName) && a.type !== 'checkbox' && !!a.value, s: a.selectionStart, e: a.selectionEnd } : null;
  // Item de lista sem rótulo próprio: o foco volta pelo id, senão as teclas param de valer a cada redesenho.
  const at = !r && a && a !== caixa && caixa.contains(a) && ['data-id', 'data-k'].find(k => a.hasAttribute(k)), alvo = at && `[${at}="${CSS.escape(a.getAttribute(at))}"]`;
  if (r) a.ini = a.value; const y = caixa.scrollTop; caixa.replaceChildren(...k.flat().filter(x => x != null && x !== false)); caixa.scrollTop = y;
  if (r) { const n = $$('[aria-label]', caixa).filter(x => x.ariaLabel === r.l)[r.n]; if (n) { if (r.sujo) n.value = r.v; n.focus(); if (r.s != null) try { n.setSelectionRange(r.s, r.e); } catch { } } } else if (alvo) caixa.querySelector(alvo)?.focus({ preventScroll: true });
};
export const escolha = (valor, ops, mudar, at = {}) => {
  const i = el('select', { class: 'input', ...at }, ...ops.map(o => Array.isArray(o) ? el('option', { value: o[0] }, o[1]) : el('option', { value: o.value ?? o }, o.label ?? o))); i.value = valor ?? '';
  i.addEventListener('change', () => naFila(() => mudar(i.value))); return i;
};
export const marcar = (valor, mudar, rotulo) => { const i = el('input', { type: 'checkbox' }); i.checked = !!valor; i.addEventListener('change', () => naFila(() => mudar(i.checked))); return el('label', { class: 'marcar' }, i, rotulo); };
export const rotulado = (t, c) => el('label', { class: 'field' }, el('span', {}, t), c);
export const tentar = async f => { try { return await f(); } catch (e) { window.__so.failed.push(e.message); so.toast(e.message, 'error'); } };
export const depois = (f, ms = 500) => { let t; const g = (...a) => { clearTimeout(t); t = setTimeout(() => { t = 0; f(...a); }, ms); }; g.ja = (...a) => { if (t) { clearTimeout(t); t = 0; return f(...a); } }; g.pendente = () => !!t; return g; };
export const vazio = (ic, t, ...k) => el('div', { class: 'vazio' }, icon(ic), el('p', {}, t), ...k);

// Arquivos
export const paraB64 = b => new Promise((ok, no) => { const r = new FileReader(); r.onload = () => ok(r.result.slice(r.result.indexOf(',') + 1)); r.onerror = () => no(r.error); r.readAsDataURL(b); });
export const deB64 = t => { const s = atob(t), b = new Uint8Array(s.length); for (let i = 0; i < s.length; i++) b[i] = s.charCodeAt(i); return b; };
// O navegador só abre a escolha de arquivo logo após o clique; se a fila demorou, pede outro clique em vez de falhar calado.
let entregues = null;
/** O próximo `escolher` devolve estes arquivos, sem abrir a janela (usado pelo acervo da internet). */
export const entregar = fs => { entregues = fs; };
export const escolher = async (accept, multiple) => { if (entregues) { const l = entregues; entregues = null; return l; } return escolherAqui(accept, multiple); };
const escolherAqui = async (accept, multiple) => navigator.userActivation?.isActive === false && !await so.dialog({ title: 'Escolher arquivo', ok: 'Escolher', body: el('p', { class: 'fg2' }, 'Tudo pronto. Escolha o arquivo para continuar.') }) ? [] : new Promise(ok => { const i = el('input', { type: 'file', accept, multiple, hidden: true }); i.onchange = () => { ok([...i.files]); i.remove(); }; i.oncancel = () => { ok([]); i.remove(); }; document.body.append(i); i.click(); });
let desvio = null;
/** Leva a próxima exportação para outro lugar em vez de baixar. Devolve como desistir. */
export const desviar = f => { desvio = f; return () => { if (desvio === f) desvio = null; }; };
export const baixar = r => { if (desvio) { const f = desvio; desvio = null; return tentar(() => f(r)); } const b = r.blob ?? new Blob([r.base64 != null ? deB64(r.base64) : r.conteudo], { type: r.tipo }), a = el('a', { href: URL.createObjectURL(b), download: r.nome }); document.body.append(a); a.click(); a.remove(); setTimeout(() => URL.revokeObjectURL(a.href), 60000); so.toast('Exportado: ' + r.nome); };
/** `via` troca quem atende: os anexos de uma tarefa moram no app Tarefas. */
export const enviar = async (f, prog, via = call) => { let id; const P = 4 << 20; for (let i = 0; i === 0 || i < f.size; i += P) { id = (await via('anexo_enviar', { nome: f.name || 'imagem.png', base64: await paraB64(f.slice(i, i + P)), ...(id ? { id } : {}) })).id; prog?.(Math.min(1, (i + P) / f.size)); } return id; };
const urls = new Map();
export const urlAnexo = (id, via = call) => { if (!urls.has(id)) urls.set(id, (async () => { const ps = []; let n = 0, r; do { r = await via('anexo_ler', { id, inicio: n }); const b = deB64(r.base64); ps.push(b); n += b.length; if (!b.length) break; } while (n < r.total); return URL.createObjectURL(new Blob(ps, { type: r.tipo })); })().catch(e => { urls.delete(id); throw e; })); return urls.get(id); };
export const hidratar = async r => { for (const i of $$('img[data-anexo]:not([src])', r)) i.src = await urlAnexo(i.dataset.anexo).catch(() => ''); };

// Datas
const p2 = n => String(n).padStart(2, '0');
export const iso = d => `${d.getFullYear()}-${p2(d.getMonth() + 1)}-${p2(d.getDate())}`;
export const isoH = d => `${iso(d)}T${p2(d.getHours())}:${p2(d.getMinutes())}`;
export const dia = s => { const [a, m, d] = s.slice(0, 10).split('-').map(Number); return new Date(a, m - 1, d); };
export const mais = (s, n) => { const d = dia(s); d.setDate(d.getDate() + n); return iso(d); };
export const hoje = () => iso(new Date());
export const fmt = (s, o = { day: '2-digit', month: 'short' }) => dia(s).toLocaleDateString('pt-BR', o);
export const relativo = s => { const n = Math.round((dia(s) - dia(hoje())) / 864e5); return n === 0 ? 'Hoje' : n === 1 ? 'Amanhã' : n === -1 ? 'Ontem' : fmt(s, { weekday: 'short', day: '2-digit', month: 'short' }); };
export const semanas = (s, seg = false) => { const d = dia(s); d.setDate(1); d.setDate(1 - (d.getDay() + (seg ? 6 : 0)) % 7); return Array.from({ length: 42 }, (_, i) => mais(iso(d), i)); };

export const cores = ['#c4314b', '#d1690e', '#b8860b', '#4b8b3b', '#0e8a7d', '#2f6fd0', '#7552c4', '#b03a9b', '#5f6b76'];
export const paleta = (id, atual, extra = [], arg = c => c) => el('div', { class: 'paleta' }, ...[...cores, ...extra].map(c => acao(id, arg(c), { rotulo: '', icone: null, cls: 'cor' + (c === atual ? ' on' : ''), style: `--c:${c}`, title: 'Cor ' + c })));

// Desfazer/refazer e atualização externa, iguais em todos os apps.
export const historico = recarregar => {
  const f = c => async () => { const r = await call(c); if (!r.ok) so.toast(r.aviso); await recarregar(); };
  register({ id: 'desfazer', label: 'Desfazer', icon: 'arrow_undo', run: f('desfazer') });
  register({ id: 'refazer', label: 'Refazer', icon: 'arrow_redo', run: f('refazer') });
  atalhos({ 'ctrl+z': 'desfazer', 'ctrl+y': 'refazer', 'ctrl+shift+z': 'refazer' });
};
// Só recarrega quando não há edição aberta; se houver, espera ela terminar.
export const sincronizar = (recarregar, ocupado = () => false) => {
  let pend = false; const edit = () => ocupado() || document.querySelector('dialog[open]') || /^(INPUT|TEXTAREA|SELECT)$/.test(document.activeElement?.tagName) && document.activeElement.type !== 'checkbox' && document.activeElement.dataset.livre == null;
  const vai = () => { if (edit()) { pend = true; return; } pend = false; tentar(recarregar); };
  setInterval(async () => { if (ocupada) return; if (pend) return vai(); const r = await post('rev').catch(() => visto); if (!ocupada && r !== visto) { visto = r; vai(); } }, 800);
};
// Arrastar e soltar: item leva um dado; alvo recebe.
let levando = null;
export const arrastavel = (e, tipo, id) => { e.draggable = true; e.addEventListener('dragstart', v => { v.stopPropagation(); levando = { tipo, id }; v.dataTransfer.setData('text/plain', id); v.dataTransfer.effectAllowed = 'move'; e.classList.add('indo'); }); e.addEventListener('dragend', () => { levando = null; e.classList.remove('indo'); }); return e; };
export const alvo = (e, tipo, soltar) => { e.addEventListener('dragover', v => { if (levando?.tipo === tipo) { v.preventDefault(); v.stopPropagation(); e.classList.add('sobre'); } }); e.addEventListener('dragleave', () => e.classList.remove('sobre')); e.addEventListener('drop', v => { if (levando?.tipo !== tipo) return; v.preventDefault(); v.stopPropagation(); e.classList.remove('sobre'); const id = levando.id; naFila(() => soltar(id, v)); }); return e; };
// Painel flutuante ancorado; fecha ao clicar fora ou Esc.
/** Onde pôr o que flutua: no diálogo aberto, senão ficaria atrás dele e sem clique. */
export const topo = () => $$('dialog[open]').at(-1) ?? document.body;
export const balao = (x, y, ...k) => { $('.balao')?.remove(); const b = el('div', { class: 'balao', role: 'dialog' }, ...k); topo().append(b); b.style.left = Math.max(4, Math.min(x, innerWidth - b.offsetWidth - 8)) + 'px'; b.style.top = Math.max(4, Math.min(y, innerHeight - b.offsetHeight - 8)) + 'px'; const f = e => { if (e.type === 'keydown' ? e.key === 'Escape' : !b.contains(e.target) && !e.target.closest('dialog')) { b.remove(); removeEventListener('pointerdown', f, true); removeEventListener('keydown', f, true); } }; addEventListener('keydown', f, true); setTimeout(() => { if (b.isConnected) addEventListener('pointerdown', f, true); }); return b; };
export const estilo = h => { if (!document.querySelector('link[href="comum.css"]')) document.head.append(el('link', { rel: 'stylesheet', href: 'comum.css' })); document.head.append(el('style', {}, h)); }; // uma vez só: repetida no fim, vencia o estilo próprio de cada app

// Atalhos que não podem roubar a tecla de quem está digitando.
export const digitando = () => { const a = document.activeElement; return !!a && (a.isContentEditable || /^(TEXTAREA|SELECT)$/.test(a.tagName) || a.tagName === 'INPUT' && !/^(checkbox|radio|range|color|button)$/.test(a.type)); };
// Conta simples (+ - * / ^ % parênteses), com interpretador próprio. null se não for conta.
export const conta = t => {
  const s = t.replace(/\s/g, '').replace(/,/g, '.').replace(/[×x]/g, '*').replace(/÷/g, '/'); let i = 0;
  if (!/^[\d.()+\-*/^%]+$/.test(s) || !/[+\-*/^%]/.test(s)) return null;
  const at = () => { if (s[i] === '-') { i++; return -at(); } if (s[i] === '(') { i++; const v = so1(); if (s[i++] !== ')') throw 0; return v; } const m = /^\d*\.?\d+/.exec(s.slice(i)); if (!m) throw 0; i += m[0].length; let v = +m[0]; if (s[i] === '%') { i++; v /= 100; } return v; };
  const po = () => { const b = at(); if (s[i] === '^') { i++; return b ** po(); } return b; };
  const mu = () => { let v = po(); while ('*/'.includes(s[i] || ' ')) { const o = s[i++], r = po(); v = o === '*' ? v * r : v / r; } return v; };
  const so1 = () => { let v = mu(); while ('+-'.includes(s[i] || ' ')) { const o = s[i++], r = mu(); v = o === '+' ? v + r : v - r; } return v; };
  try { const v = so1(); return i === s.length && isFinite(v) ? Math.round(v * 1e10) / 1e10 : null; } catch { return null; }
};
// Markdown simples da IA local em HTML seguro (o Rust saneia de novo ao gravar).
export const mdSimples = t => { const e = s => s.replace(/[&<>]/g, c => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;' })[c]).replace(/\*\*(.+?)\*\*/g, '<b>$1</b>').replace(/(^|\W)\*([^*\s][^*]*)\*/g, '$1<i>$2</i>').replace(/`([^`]+)`/g, '<code>$1</code>'); let o = '', l = null; const f = () => { if (l) o += `</${l}>`; l = null; };
  for (const x of t.split('\n')) { let m; if ((m = /^\s*(?:[-*•]|(\d+)[.)])\s+(.*)/.exec(x))) { const n = m[1] ? 'ol' : 'ul'; if (l !== n) { f(); o += `<${n}>`; l = n; } o += `<li>${e(m[2])}</li>`; } else { f(); if ((m = /^(#{1,4})\s+(.*)/.exec(x))) o += `<h${m[1].length}>${e(m[2])}</h${m[1].length}>`; else if (x.trim()) o += `<p>${e(x)}</p>`; } } f(); return o; };
export const textoIA = t => { const d = el('div', { class: 'rico textoia' }); d.innerHTML = mdSimples(t); return d; };
// Escolha de um item numa lista de opções com rótulo, em diálogo.
export const pedir = async (title, label, value = '', ok = 'OK') => { const r = await so.dialog({ title, ok, fields: [{ name: 'v', label, value }] }); return r && r.v.trim() ? r.v.trim() : null; };
// Pergunta à IA local sem travar a tela, mostrando que está pensando.
export const pensando = async (f, msg = 'A IA local está pensando…') => { const t = el('div', { class: 'toast pensando', role: 'status' }, msg); document.body.append(t); try { return await f(); } finally { t.remove(); } };
