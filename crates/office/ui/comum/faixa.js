// Personalizar a faixa e a barra de acesso rápido: guias e grupos próprios, ordem e guias escondidas. Vale para qualquer app do grupo.
import { so, el, icon, toast, dialog, register } from './comum.js';

/** so.shell que guarda a lista de guias, para a faixa própria. */
let abre; const regista = () => { if (!window.__so.cmds.has('personalizar-faixa')) register({ id: 'personalizar-faixa', label: 'Personalizar a faixa…', icon: 'options', run: () => abre?.() }); };
// F10 sozinho faz o mesmo que Alt: mostra as letras da faixa.
addEventListener('keydown', e => { if (e.key !== 'F10' || e.shiftKey || e.ctrlKey || e.altKey || e.metaKey || e.defaultPrevented || document.querySelector('dialog[open]')) return; e.preventDefault(); for (const t of ['keydown', 'keyup']) dispatchEvent(new KeyboardEvent(t, { key: 'Alt' })); });
export const shellCom = cfg => { regista(); const sh = so.shell(cfg); sh.tabs = cfg.tabs; return sh; };
/** `sh` é o que so.shell devolveu e `tabs` a mesma lista passada a ele. */
export const faixaPropria = (sh, tabs) => {
  const lst = document.querySelector('.tabs'), postas = [], originais = [...lst.children]; const C = () => window.__so.cmds;
  const monta = () => {
    for (const p of postas.splice(0)) { tabs.splice(tabs.indexOf(p.g), 1); p.b.remove(); }
    const f = so.config.ler('faixa', {}) ?? {}, fora = f.fora ?? []; originais.forEach(b => { b.classList.toggle('faixa-fora', fora.includes(b.textContent.trim())); });
    for (const t of f.guias ?? []) { const g = { label: t.nome, groups: (t.grupos ?? []).map(q => ({ label: q.nome, get items() { return q.itens.filter(i => C().has(i)); } })) }; tabs.push(g); const b = el('button', { role: 'tab', class: 'tab propria', type: 'button', onclick: () => { sh.showTab(tabs.indexOf(g)); document.body.classList.add('faixa-temp'); } }, t.nome); lst.append(b); postas.push({ g, b }); }
    const vivas = [...lst.children]; if (vivas.find(b => b.getAttribute('aria-selected') === 'true')?.classList.contains('faixa-fora') || !vivas.some(b => b.getAttribute('aria-selected') === 'true')) sh.showTab(Math.max(0, vivas.findIndex((b, i) => i && !b.classList.contains('faixa-fora'))));
  };
  const rapido = v => document.querySelector('.titlebar .rapido')?.replaceChildren(...v.filter(i => C().has(i)).map(i => el('button', { class: 'tbtn', type: 'button', title: C().get(i).label, 'aria-label': C().get(i).label, onclick: e => so.run(i, e) }, icon(C().get(i).icon ?? 'star'))));
  const personaliza = async () => {
    const f = structuredClone(so.config.ler('faixa', {}) ?? {}); f.guias ??= []; f.fora ??= []; const rap = [...so.config.ler('_rapido', [])]; const L = [...C()].filter(([, c]) => c.label).map(([i, c]) => [i, c.label]).sort((a, b) => a[1].localeCompare(b[1], 'pt-BR')), nome = i => C().get(i)?.label ?? i;
    const cx = el('div', { class: 'faixa-ed' }), bt = (t, ic, fn, off) => el('button', { class: 'btn mini', type: 'button', title: t, 'aria-label': t, disabled: !!off, onclick: () => { fn(); pinta(); } }, icon(ic)); const anda = (v, i, d) => v.splice(i + d, 0, v.splice(i, 1)[0]); let busca = '';
    const sobe = (v, i, q) => [bt(`Subir ${q}`, 'arrow_up', () => anda(v, i, -1), !i), bt(`Descer ${q}`, 'arrow_down', () => anda(v, i, 1), i === v.length - 1)];
    const junta = (rot, fn) => { const s = el('select', { class: 'input', 'aria-label': rot, onchange: () => { if (s.value) { fn(s.value); pinta(); } } }, el('option', { value: '' }, rot + '…'), ...L.filter(c => !busca || c[1].toLowerCase().includes(busca)).map(c => el('option', { value: c[0] }, c[1]))); return s; };
    const texto = (v, k, rot) => el('input', { class: 'input', value: v[k], 'aria-label': rot, maxlength: 40, onchange: e => { v[k] = e.target.value.trim() || v[k]; } });
    const linha = (v, i, rec) => el('div', { class: 'fila', style: `padding-left:${rec}px` }, el('span', { style: 'flex:1' }, nome(v[i])), ...sobe(v, i, nome(v[i])), bt('Tirar ' + nome(v[i]), 'dismiss', () => v.splice(i, 1)));
    const pinta = () => { const y = cx.scrollTop; cx.replaceChildren(
      el('input', { class: 'input', type: 'search', placeholder: 'Filtrar os comandos das listas', 'aria-label': 'Filtrar comandos', value: busca, onchange: e => { busca = e.target.value.trim().toLowerCase(); pinta(); } }),
      el('b', {}, 'Barra de acesso rápido'), ...rap.map((_, i) => linha(rap, i, 0)), junta('Pôr no acesso rápido', c => { if (!rap.includes(c)) rap.push(c); }),
      el('b', {}, 'Guias do app'), el('div', { class: 'faixa-guias' }, ...originais.map((b, i) => b.textContent.trim()).map((n, i) => el('label', { class: 'fila' }, el('input', { type: 'checkbox', checked: !f.fora.includes(n) || null, disabled: i < 2 || null, onchange: e => { f.fora = e.target.checked ? f.fora.filter(x => x !== n) : [...f.fora, n]; } }), n))),
      el('b', {}, 'Guias próprias'), ...f.guias.map((t, i) => el('fieldset', { 'data-guia': t.nome }, el('div', { class: 'fila' }, texto(t, 'nome', 'Nome da guia'), ...sobe(f.guias, i, 'guia ' + t.nome), bt('Excluir guia ' + t.nome, 'delete', () => f.guias.splice(i, 1))),
        ...t.grupos.map((g, j) => el('div', { class: 'faixa-grupo' }, el('div', { class: 'fila' }, texto(g, 'nome', 'Nome do grupo'), ...sobe(t.grupos, j, 'grupo ' + g.nome), bt('Excluir grupo ' + g.nome, 'delete', () => t.grupos.splice(j, 1))), ...g.itens.map((_, k) => linha(g.itens, k, 14)), junta(`Pôr comando em ${g.nome}`, c => { if (!g.itens.includes(c)) g.itens.push(c); }))),
        el('button', { class: 'btn', type: 'button', onclick: () => { t.grupos.push({ nome: 'Grupo ' + (t.grupos.length + 1), itens: [] }); pinta(); } }, 'Novo grupo em ' + t.nome))),
      el('button', { class: 'btn', type: 'button', onclick: () => { let n = 1; while (f.guias.some(t => t.nome === 'Minha guia' + (n > 1 ? ' ' + n : ''))) n++; f.guias.push({ nome: 'Minha guia' + (n > 1 ? ' ' + n : ''), grupos: [{ nome: 'Grupo 1', itens: [] }] }); pinta(); } }, icon('add'), 'Nova guia'),
      el('button', { class: 'btn', type: 'button', onclick: () => { f.guias = []; f.fora = []; rap.length = 0; pinta(); } }, icon('arrow_reset'), 'Voltar ao padrão')); cx.scrollTop = y; }; pinta();
    if (!await dialog({ title: 'Personalizar a faixa de opções', body: cx, ok: 'Salvar' })) return; await so.config.gravar('faixa', f); await so.config.gravar('_rapido', rap); rapido(rap); monta(); };
  abre = personaliza; regista(); monta(); return monta;
};
