// Menção com @ nos comentários, tarefa atribuída e aviso por e-mail. As pessoas conhecidas ficam só neste computador.
import { so, el, icon, dialog } from './comum.js';
import { rascunho } from './correio.js';
const LETRA = /[\p{L}\d._-]/u, norm = s => s.normalize('NFD').replace(/\p{M}/gu, '').toLowerCase();
const guardadas = () => so.config.ler('pessoas', []);
const guarda = (nome, email) => { const v = guardadas().filter(p => norm(p.nome) !== norm(nome)), a = guardadas().find(p => norm(p.nome) === norm(nome)); so.config.gravar('pessoas', [...v, { nome, email: email ?? a?.email ?? '' }].slice(-200)); };
let extras = () => [];
/** Quem já apareceu: os guardados e os autores do arquivo aberto. */
export const pessoas = () => { const m = new Map(); for (const n of [...guardadas().map(p => p.nome), ...extras()]) if (n?.trim() && !m.has(norm(n))) m.set(norm(n), n.trim()); return [...m.values()].sort((a, b) => a.localeCompare(b, 'pt-BR')); };
/** Corta o texto em pedaços: [texto, ehMencao, nome]. */
export const corta = t => { const ps = pessoas().sort((a, b) => b.length - a.length), o = []; let i = 0, ini = 0; t ??= '';
  while (i < t.length) { if (t[i] !== '@' || (i && LETRA.test(t[i - 1]))) { i++; continue } const r = t.slice(i + 1), p = ps.find(n => norm(r.slice(0, n.length)) === norm(n) && !LETRA.test(r[n.length] ?? '')), n = p ?? r.match(/^\p{L}[\p{L}\d_-]*(?:\.[\p{L}\d_-]+)*/u)?.[0]; if (!n) { i++; continue } if (i > ini) o.push([t.slice(ini, i)]); o.push(['@' + r.slice(0, n.length), true, n]); i += n.length + 1; ini = i; }
  if (ini < t.length) o.push([t.slice(ini)]); return o; };
export const mencoes = t => [...new Set(corta(t).filter(x => x[1]).map(x => x[2]))];
/** Texto com as menções em destaque. */
export const comMencao = t => corta(t).map(([x, m]) => m ? el('b', { class: 'mencao' }, x) : x);
let lista = null; const fecha = () => { lista?.remove(); lista = null; };
/** Liga a lista de pessoas aos campos do seletor. `autores` devolve os nomes do arquivo. */
export const ligaMencao = (seletor, autores) => {
  extras = autores; const trecho = c => { const f = c.selectionStart, a = c.value.slice(0, f), m = a.match(/(?:^|[^\p{L}\d._-])@([\p{L}\d._-]*(?: [\p{L}\d._-]+)?)$/u); return m ? { de: f - m[1].length, ate: f, q: m[1] } : null; };
  const poe = (c, n) => { const t = trecho(c); fecha(); if (!t) return; guarda(n); c.setRangeText(n + ' ', t.de, t.ate, 'end'); c.focus(); c.dispatchEvent(new Event('input', { bubbles: true })); };
  addEventListener('input', e => { const c = e.target; if (!c.matches?.(seletor)) return; fecha(); const t = trecho(c); if (!t) return; const q = norm(t.q.trim()), v = pessoas().filter(n => !q || norm(n).split(' ').some(p => p.startsWith(q)) || norm(n).startsWith(q)).slice(0, 8), igual = v.some(n => norm(n) === q);
    const itens = [...v.map(n => [n, n]), ...(q && !igual ? [[`Adicionar “${t.q.trim()}”`, t.q.trim()]] : [])]; if (!itens.length || igual && t.q.endsWith(' ')) return;
    const r = c.getBoundingClientRect(); lista = el('div', { class: 'pop lista-mencao', role: 'listbox', 'aria-label': 'Pessoas' }, ...itens.map(([rot, n], i) => el('button', { type: 'button', role: 'option', class: 'btn', 'aria-selected': String(i === 0), onmousedown: e => { e.preventDefault(); poe(c, n); } }, icon(rot === n ? 'person' : 'person_add'), rot))); lista.campo = c; (c.closest('dialog') ?? document.body).append(lista); lista.style.left = Math.max(4, Math.min(r.left, innerWidth - lista.offsetWidth - 8)) + 'px'; lista.style.top = Math.min(r.bottom + 2, innerHeight - lista.offsetHeight - 8) + 'px'; }, true);
  addEventListener('keydown', e => { if (!lista || e.target !== lista.campo) return; const b = [...lista.children], i = b.findIndex(x => x.getAttribute('aria-selected') === 'true'); if (e.key === 'ArrowDown' || e.key === 'ArrowUp') { const j = (i + (e.key === 'ArrowDown' ? 1 : -1) + b.length) % b.length; b.forEach((x, k) => x.setAttribute('aria-selected', String(k === j))); } else if ((e.key === 'Enter' && !e.ctrlKey) || e.key === 'Tab') b[i].dispatchEvent(new MouseEvent('mousedown', { bubbles: true, cancelable: true })); else if (e.key === 'Escape') fecha(); else return; e.preventDefault(); e.stopImmediatePropagation(); }, true);
  addEventListener('focusout', e => { if (lista && e.target === lista.campo) fecha(); }, true);
};
/** Linha da tarefa de um comentário. `c`: {texto, tarefa}; `muda(tarefa)` grava (null tira). */
export const linhaTarefa = (c, muda, onde) => {
  const quem = mencoes(c.texto), t = c.tarefa; if (!quem.length && !t) return null; const alvo = t?.para ?? quem[0];
  const avisar = async () => { let p = guardadas().find(p => norm(p.nome) === norm(alvo)); if (!p?.email) { const r = await dialog({ title: 'Avisar por e-mail', fields: [{ name: 'email', label: 'E-mail de ' + alvo }], ok: 'Continuar' }); if (!r?.email.trim()) return; guarda(alvo, r.email.trim()); p = { email: r.email.trim() }; } await rascunho({ para: p.email, assunto: `${t ? 'Tarefa' : 'Comentário'} em ${onde}`, corpo: `${alvo},\n\n${t ? 'há uma tarefa para você' : 'você foi mencionado(a)'} em “${onde}”:\n\n${c.texto}` }); };
  return el('div', { class: 'fila tarefa' }, t ? el('label', { class: 'fila' }, (() => { const x = el('input', { type: 'checkbox', 'data-tarefa': t.para, onchange: e => muda({ ...t, feita: e.target.checked }) }); x.checked = !!t.feita; return x; })(), `Tarefa de ${t.para}${t.feita ? ' · concluída' : ''}`) : null, ...(t ? [el('button', { class: 'btn', type: 'button', onclick: () => muda(null) }, 'Tirar tarefa')] : quem.map(n => el('button', { class: 'btn', type: 'button', 'data-atribui': n, onclick: () => muda({ para: n, feita: false }) }, icon('task_list_square_person'), 'Atribuir a ' + n))), el('button', { class: 'btn', type: 'button', 'data-avisa': alvo, title: `Abre um rascunho de e-mail para ${alvo}`, onclick: avisar }, icon('mail'), 'Avisar'));
};
