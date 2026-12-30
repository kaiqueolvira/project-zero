// Campos que apontam para qualquer tabela: um registro (`referencia`) ou uma lista de registros e endereços (`partes`).
import { el, icon, toast } from './pw.js';
import { campo } from './registro.js';

const parte = v => { const i = String(v ?? '').indexOf(':'); return i > 0 ? [v.slice(0, i), v.slice(i + 1)] : [null, null]; };
/** Escolha da tabela + busca nela. `api.tabelas()` -> [{nome, rotulo}]. */
const seletor = (c, v, texto, api, mudou, extra = {}) => {
  const ts = (api.tabelas?.() ?? []).filter(t => (c.tabelas?.length ? c.tabelas.includes(t.nome) : true) && !(c.nome === 'sobre' && (t.atividade || t.aceita_atividades === false)));
  let [t] = parte(v), dentro = null; t ??= ts[0]?.nome ?? ''; const caixa = el('span', { class: 'ref-c' }), s = el('select', { class: 'input curta', 'aria-label': 'Tabela de ' + c.rotulo, 'data-ref-tabela': c.nome, onchange: () => { t = s.value; monta(null, ''); mudou(); } }, ts.map(x => el('option', { value: x.nome }, x.rotulo)));
  let travado = false; const monta = (id, tx) => { dentro = campo({ nome: c.nome, rotulo: c.rotulo, tipo: 'pesquisa', tabela: t }, id, tx, { ...api, ...extra }, mudou); caixa.replaceChildren(dentro.no); dentro.trava(travado); };
  s.value = t; if (t) monta(parte(v)[1], texto ?? ''); else caixa.append(el('small', {}, 'Crie uma tabela antes.'));
  return { no: el('div', { class: 'junto ref' }, s, caixa), ler: () => { const id = dentro?.ler(); return id ? `${t}:${id}` : null; }, por: (x, tx) => { const [a, id] = parte(x); if (a) { t = a; s.value = a; } monta(id, tx ?? ''); }, trava: b => { travado = b; s.disabled = b; dentro?.trava(b); }, texto: () => caixa.querySelector('input')?.value ?? '' };
};
export const campoRef = (c, v, texto, api, mudou) => {
  if (c.tipo === 'referencia') return seletor(c, v, texto, api, mudou);
  const nomes = new Map(), tx = String(texto ?? '').split('; '); let l = [...(v ?? [])], travado = false; l.forEach((x, i) => nomes.set(x, tx[i] || x)); const lista = el('span', { class: 'ref-l' });
  const pinta = () => lista.replaceChildren(...l.map(x => el('span', { class: 'chip', 'data-parte': x }, nomes.get(x) ?? x, travado ? null : el('button', { type: 'button', class: 'btn ib', title: 'Tirar ' + (nomes.get(x) ?? x), onclick: () => { l = l.filter(y => y !== x); pinta(); mudou(); } }, icon('dismiss')))));
  const poe = (x, n) => { if (!l.includes(x)) { l.push(x); nomes.set(x, n || x); } pinta(); mudou(); };
  const sel = seletor({ ...c, tipo: 'referencia' }, null, '', api, () => { const x = sel.ler(); if (x) { poe(x, sel.texto()); sel.por(x.split(':')[0] + ':', ''); } });
  const em = el('input', { class: 'input', placeholder: 'ou um e-mail e Enter', 'aria-label': 'Endereço em ' + c.rotulo, 'data-parte-email': c.nome, onkeydown: e => { if (e.key !== 'Enter') return; e.preventDefault(); const t = em.value.trim(); if (!t) return; if (!/^[^\s@]+@[^\s@]+\.[^\s@]+$/.test(t)) return toast('Digite um e-mail válido.', 'error'); em.value = ''; poe(t, t); } }); pinta();
  return { no: el('div', { class: 'partes', role: 'group', 'aria-label': c.rotulo, 'data-col': c.nome }, lista, sel.no, em), ler: () => l.length ? [...l] : null, por: (x, t) => { l = [...(x ?? [])]; const n = String(t ?? '').split('; '); l.forEach((y, i) => { if (n[i]) nomes.set(y, n[i]); }); pinta(); }, trava: b => { travado = b; sel.trava(b); em.disabled = b; pinta(); } };
};
