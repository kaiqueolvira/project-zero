// Janela de uma ação de desktop: parâmetros, variáveis produzidas e o que fazer em caso de erro.
import { el, icon, form, formula, call } from './pw.js';
import { E, sem } from './base.js';
import { escolheWeb, escolheEl, scriptIA } from './desk-pc.js';
import { previa } from './desk-msg.js';
import { gereImagens } from './imagens.js';
export const K = { cat: null, sub: 'Main', sel: [], aba: 'vars', busca: '', pontos: [], run: null, est: null, abertos: new Set(), verif: null, achou: null, fluxograma: false };
export const tipoK = t => K.cat.acoes.find(a => a.tipo === t), subs = () => E.d?.desk?.subs ?? [], subK = n => subs().find(s => s.nome === (n ?? K.sub)) ?? subs()[0], pfx = () => !!E.d.desk.powerfx;
export const varsK = () => E.d.desk.lista ?? [];
export const marca = n => pfx() ? '${' + n + '}' : `%${n}%`;
const opt = (l, v) => l.map(o => el('option', { value: o.value ?? o[0], selected: (o.value ?? o[0]) === v }, o.label ?? o[1])), btn = (t, i, f, m = {}) => el('button', { type: 'button', class: 'btn ib', title: t, 'aria-label': t, onclick: f, ...m }, icon(i));
const locais = () => { const s = subK(); return s?.escopo === 'local' ? (s.entradas ?? []).map(e => e.nome ?? e) : []; };
/** Lista flutuante de variáveis, para pôr no ponto do cursor. */
const pegaVar = (i, soNome) => {
  document.querySelector('.pega-var')?.remove();
  const todos = [...new Set([...locais(), ...varsK().map(v => v.nome)])], lst = el('div', { class: 'pv-l' });
  const usa = n => { if (soNome) i.value = n; else i.setRangeText(pfx() && i.value.trimStart().startsWith('=') ? n : marca(n), i.selectionStart ?? i.value.length, i.selectionEnd ?? i.value.length, 'end'); i.dispatchEvent(new Event('input', { bubbles: true })); cx.remove(); i.focus(); };
  const enche = q => lst.replaceChildren(...todos.filter(n => sem(n).includes(sem(q))).map(n => el('button', { type: 'button', class: 'acao-c', 'data-var': n, onclick: () => usa(n) }, el('b', {}, n))));
  const cx = el('div', { class: 'pega-var card', onkeydown: e => { if (e.key === 'Escape') { e.preventDefault(); e.stopPropagation(); cx.remove(); i.focus(); } } }, el('input', { class: 'input', type: 'search', placeholder: 'Procurar variável', 'aria-label': 'Procurar variável', oninput: e => enche(e.target.value) }), lst, todos.length ? null : el('small', {}, 'O fluxo ainda não tem variáveis.'), pfx() && !soNome ? el('button', { type: 'button', class: 'btn', 'data-fx-ia': '', onclick: async () => { const r = await scriptIA('powerfx'); if (r) { i.value = '=' + r.trim().replace(/^=/, ''); i.dispatchEvent(new Event('input', { bubbles: true })); cx.remove(); i.focus(); } } }, icon('sparkle'), 'Escrever com a IA local') : null);
  enche(''); i.closest('.com-fx').after(cx); cx.querySelector('input').focus();
};
const sugere = p => { const q = sem(String(p).replace(/^%/, '')); return [...locais(), ...varsK().map(v => v.nome)].filter(n => sem(n).startsWith(q)).map(n => ({ texto: n, tipo: 'variável', inserir: n })); };
const caixa = (v, { nome, rotulo, area, dica, tipo, soNome }) => {
  const i = el(area ? 'textarea' : 'input', { class: 'input', name: nome, 'aria-label': rotulo, rows: area ? 4 : null, placeholder: dica, type: area ? null : tipo ?? 'text', autocomplete: 'off' });
  i.value = v == null ? '' : typeof v === 'object' ? JSON.stringify(v) : String(v);
  const no = el('div', { class: 'com-fx' }, i, btn('Escolher variável', 'braces_variable', () => pegaVar(i, soNome), { 'data-pega': nome }));
  if (tipo !== 'password') formula(i, sugere);
  return { i, no };
};
/** Linhas repetidas com botão de acrescentar; `faz(x)` devolve {no, ler}. */
const linhas = (l, faz, novo, rot) => {
  const its = [], c = el('div', { class: 'mapa' });
  const add = x => { const r = faz(x); r.cx = el('div', { class: 'cond' }, el('div', { class: 'linha-k' }, r.no), btn('Remover', 'dismiss', () => { its.splice(its.indexOf(r), 1); r.cx.remove(); })); its.push(r); c.append(r.cx); };
  l.forEach(add);
  return { no: el('div', {}, c, el('button', { type: 'button', class: 'btn', 'data-mais': '', onclick: () => add(novo()) }, icon('add'), rot)), ler: () => its.map(x => x.ler()) };
};
const seletor = (l, v, nome, rotulo) => el('select', { class: 'input', name: nome, 'aria-label': rotulo }, opt(l, v)), SEMB = ['vazio', 'nao_vazio', 'branco', 'nao_branco'];
const regrasE = v => linhas(v ?? [], r => {
  const cx = el('div', { class: 'linha-k' }), s = seletor([['definir', 'Definir variável'], ['sub', 'Executar subfluxo']], r.faz ?? 'definir', 'regra_faz', 'O que fazer'); let ler;
  const pinta = () => {
    if (s.value === 'sub') { const q = seletor(subs().map(x => [x.nome, x.nome]), r.sub, 'regra_sub', 'Subfluxo'); cx.replaceChildren(q); ler = () => ({ faz: 'sub', sub: q.value }); }
    else { const a = caixa(r.var, { nome: 'regra_var', rotulo: 'Variável', dica: 'Variável', soNome: true }), b = caixa(r.valor, { nome: 'regra_valor', rotulo: 'Valor', dica: 'Valor' }); cx.replaceChildren(a.no, b.no); ler = () => ({ faz: 'definir', var: a.i.value.trim(), valor: b.i.value }); }
  };
  s.onchange = pinta; pinta(); return { no: [s, cx], ler: () => ler() };
}, () => ({}), 'Nova regra');
const DEP = [['parar', 'Gerar erro'], ['seguir', 'Ir para a próxima ação'], ['repetir', 'Repetir a ação'], ['rotulo', 'Ir para o rótulo']], DEPB = [['parar', 'Gerar erro'], ['seguir', 'Ir para a próxima ação'], ['inicio', 'Ir para o início do bloco'], ['fim', 'Ir para o fim do bloco'], ['rotulo', 'Ir para o rótulo']];
const rotulos = () => (subK()?.acoes ?? []).filter(a => a.tipo === 'rotulo').map(a => [a.params.nome, a.params.nome]);
const depoisE = (x, ops) => {
  const s = seletor(ops, x.depois || 'parar', 'depois', 'Depois'), r = seletor([['', 'Escolha o rótulo'], ...rotulos()], x.rotulo ?? '', 'depois_rotulo', 'Rótulo'), v = () => { r.hidden = s.value !== 'rotulo'; };
  s.addEventListener('change', v); v();
  return { no: el('div', { class: 'linha-k' }, s, r), ler: () => ({ depois: s.value, ...(s.value === 'rotulo' ? { rotulo: r.value } : {}) }) };
};
const tabelaE = v => {
  const t = v?.colunas ? structuredClone(v) : { colunas: ['Column1', 'Column2'], linhas: [['', '']] }, c = el('div', { class: 'tab-k' });
  const cel = (rot, val, poe) => el('input', { class: 'input', 'aria-label': rot, value: val ?? '', onchange: e => poe(e.target.value) });
  const BOT = [['Mais uma linha', () => t.linhas.push(t.colunas.map(() => ''))], ['Mais uma coluna', () => { t.colunas.push('Column' + (t.colunas.length + 1)); t.linhas.forEach(l => l.push('')); }], ['Tirar linha', () => t.linhas.length > 1 && t.linhas.pop()], ['Tirar coluna', () => { if (t.colunas.length > 1) { t.colunas.pop(); t.linhas.forEach(l => l.pop()); } }]];
  const pinta = () => c.replaceChildren(el('table', { class: 'grade' }, el('thead', {}, el('tr', {}, t.colunas.map((n, j) => el('th', {}, cel(`Nome da coluna ${j + 1}`, n, x => { t.colunas[j] = x; }))))), el('tbody', {}, t.linhas.map((l, i) => el('tr', {}, l.map((x, j) => el('td', {}, cel(`Linha ${i + 1}, coluna ${j + 1}`, x, y => { l[j] = y; }))))))), el('div', { class: 'linha-b' }, BOT.map(([r, f]) => el('button', { type: 'button', class: 'btn', onclick: () => { f(); pinta(); } }, r))));
  pinta(); return { no: c, ler: () => t };
};
/** Entradas (e saídas) do subfluxo ou do fluxo escolhido no outro campo. */
const argsE = (p, a, v, todos) => {
  const c = el('div', { class: 'mapa' }), k = p.tipo === 'args' ? 'sub' : 'fluxo'; let cs = {}, cv = {};
  const pinta = () => {
    const alvo = todos[k]?.i.value, s = k === 'sub' ? subs().find(x => x.nome.toLowerCase() === String(alvo).toLowerCase()) : null, loc = s?.escopo === 'local';
    const es = k === 'sub' ? loc ? (s.entradas ?? []).map(e => typeof e === 'string' ? { nome: e } : e) : [] : E.docs.find(d => d.nome === alvo)?.entradas ?? []; cs = {}; cv = {};
    c.replaceChildren(...es.map(e => { const q = cs[e.nome] = caixa(v?.[e.nome], { nome: 'arg_' + e.nome, rotulo: e.nome, dica: e.padrao != null ? String(e.padrao) : '' }); return el('div', { class: 'col-t' }, el('span', {}, e.nome), q.no); }), ...(loc ? s.saidas ?? [] : []).map(o => { const n = o.nome ?? o, q = cv[n] = caixa(a.voltas?.[n] ?? n, { nome: 'volta_' + n, rotulo: `Guardar ${n} em`, soNome: true }); return el('div', { class: 'col-t' }, el('span', {}, `Guardar ${n} em`), q.no); }));
    if (!c.children.length) c.append(el('small', {}, alvo ? 'Não tem entradas nem saídas.' : 'Escolha antes o destino.'));
  };
  // só redesenha quando o destino muda: sair do campo não pode tirar o foco de quem já digita na entrada
  let ult; const muda = () => { const x = todos[k]?.i.value; if (x !== ult) { ult = x; pinta(); } }, liga = () => { for (const ev of ['change', 'input']) todos[k]?.i.addEventListener(ev, muda); ult = todos[k]?.i.value; pinta(); };
  return { no: c, liga, ler: () => Object.fromEntries(Object.entries(cs).filter(([, q]) => q.i.value !== '').map(([n, q]) => [n, q.i.value])), voltas: () => Object.fromEntries(Object.entries(cv).filter(([, q]) => q.i.value.trim()).map(([n, q]) => [n, q.i.value.trim()])) };
};
const ORD = [['', 'Nenhum'], ['Name', 'Nome'], ['Size', 'Tamanho'], ['CreationTime', 'Data de criação'], ['LastModified', 'Data de modificação'], ['Extension', 'Extensão'], ['FullName', 'Caminho completo']];
/** Um campo do catálogo: {no, ler}. */
const TIPOS_F = [['texto', 'Texto'], ['area', 'Várias linhas'], ['numero', 'Número'], ['data', 'Data'], ['hora', 'Hora'], ['senha', 'Senha'], ['marca', 'Caixa de seleção'], ['alterna', 'Alternância'], ['lista', 'Lista'], ['escolha', 'Opções, uma só'], ['varios', 'Opções, várias'], ['arquivo', 'Arquivo'], ['rotulo', 'Texto fixo'], ['separador', 'Separador'], ['imagem', 'Imagem']], FIXO = ['rotulo', 'separador', 'imagem'];
/** Regras de cada campo do formulário: [chave, rótulo, tipos em que aparece, tipo do valor]. */
const REGRAS_F = [['dica', 'Texto de exemplo', 'texto area numero senha', ''], ['max', 'Tamanho máximo', 'texto area senha', 'n'], ['molde', 'Precisa combinar com (expressão regular)', 'texto senha', ''], ['de', 'Mínimo', 'numero data hora', 'v'], ['ate', 'Máximo', 'numero data hora', 'v'], ['ligado', 'Valor quando ligado', 'alterna', ''], ['desligado', 'Valor quando desligado', 'alterna', ''], ['filtro', 'Tipos de arquivo', 'arquivo', ''], ['aviso', 'Mensagem de erro', 'texto area numero data hora senha lista escolha varios arquivo', '']];
const formularioE = (v, a, todos) => {
  const r = linhas(v ?? [{}], x => {
    const t = seletor(TIPOS_F, x.tipo ?? 'texto', 'fc_tipo', 'Tipo do campo'), c = (n, r, m = {}) => caixa(x[n], { nome: 'fc_' + n, rotulo: r, dica: r, ...m }), i = c('id', 'ID'), ro = c('rotulo', 'Rótulo'), p = c('padrao', 'Valor inicial'), o = c('opcoes', 'Opções', { area: true, dica: 'Uma opção por linha' }), b = el('input', { type: 'checkbox', name: 'fc_obrigatorio', checked: !!x.obrigatorio }), bl = el('label', { class: 'ck' }, b, 'Obrigatório');
    const mais = REGRAS_F.map(([k, r, ts, tp]) => ({ k, ts: ts.split(' '), tp, c: c(k, r) })), es = seletor([['', 'Normal'], ['titulo', 'Título'], ['pequeno', 'Pequeno']], x.estilo ?? '', 'fc_estilo', 'Estilo'), dt = el('details', { class: 'fc-mais', open: mais.some(m => x[m.k]) }, el('summary', {}, 'Regras do campo'), ...mais.map(m => el('label', { class: 'col-t' }, REGRAS_F.find(q => q[0] === m.k)[1], m.c.no)));
    const m = () => { const k = t.value; o.no.hidden = !['lista', 'varios', 'escolha'].includes(k); i.no.hidden = bl.hidden = FIXO.includes(k); ro.no.hidden = k === 'separador'; p.no.hidden = ['rotulo', 'separador'].includes(k); p.i.placeholder = k === 'imagem' ? 'Arquivo da imagem' : 'Valor inicial'; es.hidden = k !== 'rotulo'; for (const q of mais) q.c.no.closest('label').hidden = !q.ts.includes(k); dt.hidden = !mais.some(q => q.ts.includes(k)); }; t.onchange = m; m();
    return { no: [t, i.no, ro.no, p.no, es, o.no, bl, dt], ler: () => ({ id: i.i.value.trim(), tipo: t.value, rotulo: ro.i.value, padrao: p.i.value, opcoes: o.i.value, obrigatorio: b.checked, ...(t.value === 'rotulo' && es.value ? { estilo: es.value } : {}), ...Object.fromEntries(mais.filter(q => q.ts.includes(t.value) && q.c.i.value.trim()).map(q => [q.k, q.c.i.value])) }) };
  }, () => ({}), 'Novo campo'), todosF = r.ler; r.ler = () => todosF().filter(x => x.id || x.rotulo || x.tipo === 'separador' || x.tipo === 'imagem');
  r.no.append(btn('Ver como fica', 'eye', async () => { const l = k => todos[k]?.ler() ?? ''; await previa({ titulo: l('titulo'), mensagem: l('mensagem'), campos: r.ler(), ...Object.fromEntries(['ok', 'cancela', 'largura', 'altura', 'espaco', 'fonte', 'cor', 'fundo'].map(k => [k, l(k)])) }); }, { 'data-previa': '' })); return r;
};
/** Campos das ações de conectores: o que já existe aparece como sugestão, e uma variável também serve. */
const daNuvem = (p, tx, todos) => {
  const kon = () => { const v = todos.conector?.ler(); return E.kons?.find(k => k.id === v || k.nome === v); }, L = { tabela: () => E.tabs.map(t => [t.nome, t.rotulo]), conector: () => (E.kons ?? []).map(k => [k.id, k.nome]), operacao: () => (kon()?.operacoes ?? []).map(o => [o.id, o.nome]), conexao: () => (E.con ?? []).map(c => [c.id, c.nome]), agente: () => (E.ags ?? []).map(a => [a, '']), fluxo: () => E.docs.filter(d => !d.desk).map(d => [d.nome, '']) }[p.nuvem];
  const c = tx(); if (!L) return c; const id = 'dk-nv-' + p.nome, l = el('datalist', { id }); c.i.setAttribute('list', id); c.no.append(l); const enche = () => l.replaceChildren(...L().map(([v, t]) => el('option', { value: v }, t))); c.i.addEventListener('focus', enche); enche(); return c;
};
const campoK = (p, a, todos) => {
  const v = a.params[p.nome] ?? p.padrao, base = { nome: p.nome, rotulo: p.rotulo };
  const cx = no => el('div', { class: 'field', 'data-campo': p.nome }, el('span', {}, p.rotulo, p.obrigatorio ? el('span', { class: 'obr', title: 'Obrigatório' }, ' *') : null), no);
  const tx = (o = {}) => { const c = caixa(v, { ...base, ...o }); return { no: cx(c.no), ler: () => c.i.value, i: c.i }; };
  const sel = (l, solto) => { const at = v ?? '', fora = at !== '' && !l.some(o => (o.value ?? o[0]) === at), s = seletor([...(solto ? [['', 'Escolha']] : []), ...(fora ? [[at, String(at)]] : []), ...l], at, p.nome, p.rotulo); return { no: cx(s), ler: () => s.value, i: s }; };
  const lin = (r, vale) => ({ no: cx(r.no), ler: () => vale ? r.ler().filter(vale) : r.ler() });
  switch (p.tipo) {
    case 'b': { const i = el('input', { type: 'checkbox', name: p.nome, checked: v === true || v === 'true' }); return { no: el('label', { class: 'ck', 'data-campo': p.nome }, i, p.rotulo), ler: () => i.checked, i }; }
    case 'o': return sel(p.opcoes);
    case 'op': return sel(K.cat.operadores);
    case 'cod': return sel(K.cat.codificacoes);
    case 'fuso': return sel([['', 'O deste computador'], ...K.cat.fusos]);
    case 'rot': return sel(rotulos(), true);
    case 'fluxo': return sel(E.docs.filter(d => d.desk && d.nome !== E.nome).map(d => [d.nome, d.nome]), true);
    case 'ordem': return sel(a.tipo === 'pasta_subpastas' ? ORD.filter(o => !['Size', 'Extension'].includes(o[0])) : ORD);
    case 'wq': { const c = tx({ dica: 'Nome da fila' }); c.i.setAttribute('list', 'dk-filas'); const l = el('datalist', { id: 'dk-filas' }); c.no.append(l); call('filas').then(r => l.replaceChildren(...r.filas.map(f => el('option', { value: f.nome })))).catch(() => {}); return c; }
    case 'sub': { const c = tx(); c.i.setAttribute('list', 'dk-subs'); c.no.append(el('datalist', { id: 'dk-subs' }, subs().map(s => el('option', { value: s.nome })))); return c; }
    case 'senha': { const g = v?.cofre, c = caixa(g ? '' : v, { ...base, tipo: 'password', dica: g ? 'Guardada. Digite para trocar' : '' }); c.no.append(btn('Mostrar o que digitei', 'eye', () => { c.i.type = c.i.type === 'password' ? 'text' : 'password'; })); return { no: cx(c.no), ler: () => c.i.value === '' && g ? v : c.i.value, i: c.i }; }
    case 'var': return tx({ soNome: true, dica: 'Nome da variável' });
    case 'a': if (p.nome === 'imagens') { const c = tx({ area: true, dica: 'Nome de uma imagem do fluxo ou arquivo.png, um por linha' }); c.i.closest('.com-fx').append(btn('Escolher imagens', 'image', async () => { const l = c.i.value.split('\n').map(x => x.trim()).filter(Boolean), r = await gereImagens(true, l); if (r) c.i.value = r.join('\n'); }, { 'data-escolhe': p.nome })); return c; } if (p.nome === 'sql') { const c = tx({ area: true }); c.i.closest('.com-fx').append(btn('Gerar com a IA local', 'sparkle', async () => { const r = await scriptIA('sql'); if (r) c.i.value = pfx() ? r : r.replace(/%/g, '%%'); }, { 'data-ia': p.nome })); return c; } return tx({ area: true });
    case 'html': return tx({ area: true });
    case 'pas': return tx({ dica: 'pasta/subpasta' });
    case 'arq': case 'cam': return tx({ dica: 'pasta/arquivo.txt' });
    case 'tabela': return lin(tabelaE(v));
    case 'args': case 'argsf': { const r = argsE(p, a, v, todos); return { ...r, no: cx(r.no) }; }
    case 'regras': return lin(regrasE(v));
    case 'filtros': return lin(linhas(v ?? [{}], x => { const j = seletor([['e', 'E'], ['ou', 'Ou']], x.junta ?? 'e', 'junta', 'Juntar com'), c = caixa(x.coluna, { nome: 'f_coluna', rotulo: 'Coluna', dica: 'Coluna' }), o = seletor(K.cat.operadores, x.op ?? 'igual', 'f_op', 'Operador'), b = caixa(x.valor, { nome: 'f_valor', rotulo: 'Valor', dica: 'Valor' }), m = () => { b.no.hidden = SEMB.includes(o.value); }; o.onchange = m; m(); return { no: [j, c.no, o, b.no], ler: () => ({ junta: j.value, coluna: c.i.value, op: o.value, valor: b.i.value }) }; }, () => ({}), 'Nova regra'), x => x.coluna !== '');
    case 'juncao': return lin(linhas(v ?? [{}], x => { const c = caixa(x.a, { nome: 'j_a', rotulo: 'Coluna da primeira tabela', dica: 'Primeira tabela' }), o = seletor(K.cat.operadores.filter(o => !SEMB.includes(o.value)), x.op ?? 'igual', 'j_op', 'Operador'), b = caixa(x.b, { nome: 'j_b', rotulo: 'Coluna da segunda tabela', dica: 'Segunda tabela' }); return { no: [c.no, o, b.no], ler: () => ({ a: c.i.value, op: o.value, b: b.i.value }) }; }, () => ({}), 'Nova regra'), x => x.a !== '' && x.b !== '');
    case 'ordens': return lin(linhas(v ?? [{}], x => { const c = caixa(x.coluna, { nome: 'o_coluna', rotulo: 'Coluna', dica: 'Nome ou letra' }), d = seletor([['', 'Crescente'], ['1', 'Decrescente']], x.desc ? '1' : '', 'o_desc', 'Ordem'); return { no: [c.no, d], ler: () => ({ coluna: c.i.value, desc: !!d.value }) }; }, () => ({}), 'Nova regra'), x => x.coluna !== '');
    case 'web': { const c = tx({ dica: 'Elemento guardado, seletor CSS ou XPath' }); c.i.closest('.com-fx').append(btn('Escolher elemento da página', 'cursor_click', async () => { const r = await escolheWeb(); if (r) c.i.value = r.replace(/%/g, '%%'); }, { 'data-escolhe': p.nome })); return c; }
    case 'jan': case 'elem': { const c = tx({ dica: p.tipo === 'jan' ? 'Janela guardada ou seletor' : 'Elemento guardado ou seletor' }); c.i.closest('.com-fx').append(btn(p.tipo === 'jan' ? 'Escolher janela' : 'Escolher elemento', 'cursor_click', async () => { const r = await escolheEl(p.tipo === 'jan'); if (r) c.i.value = r.replace(/%/g, '%%'); }, { 'data-escolhe': p.nome })); return c; }
    case 'cod-script': { const c = tx({ area: true }); c.i.rows = 9; c.i.classList.add('mono'); c.i.spellcheck = false; c.i.closest('.com-fx').append(btn('Gerar com a IA local', 'sparkle', async () => { const r = await scriptIA(a.tipo, todos.linguagem?.i.value); if (r) c.i.value = pfx() ? r : r.replace(/%/g, '%%'); }, { 'data-ia': p.nome })); return c; }
    case 'parnet': return lin(linhas(v ?? [], x => { const n = caixa(x.nome, { nome: 'pn_nome', rotulo: 'Nome', dica: 'Nome' }), t = seletor([['String', 'Texto'], ['Int32', 'Inteiro'], ['Int64', 'Inteiro longo'], ['Double', 'Número'], ['Decimal', 'Decimal'], ['Boolean', 'Lógico'], ['DateTime', 'Data e hora'], ['List', 'Lista de textos'], ['DataTable', 'Tabela de dados'], ['Object', 'Objeto']], x.tipo ?? 'String', 'pn_tipo', 'Tipo'), d = seletor([['entrada', 'Entrada'], ['saida', 'Saída'], ['ambos', 'Entrada e saída']], x.direcao ?? 'entrada', 'pn_direcao', 'Direção'), w = caixa(x.valor, { nome: 'pn_valor', rotulo: 'Valor', dica: 'Valor' }), m = () => { w.no.hidden = d.value === 'saida'; }; d.onchange = m; m(); return { no: [n.no, t, d, w.no], ler: () => ({ nome: n.i.value.trim(), tipo: t.value, direcao: d.value, ...(d.value === 'saida' ? {} : { valor: w.i.value }) }) }; }, () => ({}), 'Novo parâmetro'), x => x.nome);
    case 'formulario': return lin(formularioE(v, a, todos));
    case 'porerro': return lin(linhas(v ?? [], x => { const n = el('input', { class: 'input', name: 'pe_nome', 'aria-label': 'Nome do erro', placeholder: 'Nome do erro', value: x.nome ?? '' }), g = regrasE(x.regras), d = depoisE(x, DEPB); return { no: el('div', { class: 'mapa' }, n, g.no, d.no), ler: () => ({ nome: n.value.trim(), regras: g.ler(), ...d.ler() }) }; }, () => ({}), 'Erro personalizado'), x => x.nome);
    case 't': if (p.nuvem && p.nuvem !== 'texto') return daNuvem(p, tx, todos); return tx(); default: return tx(p.tipo === 'n' ? { dica: 'Número ou variável' } : {});
  }
};
const visK = (d, t, ler) => { const m = d.mostra, q = m && t.params.find(x => x.nome === m.campo); if (q && !visK(q, t, ler)) return false; return !m || m.valores.includes(ler(m.campo)) !== !!m.nao; };
const padraoK = (p, t) => k => { const v = p[k] ?? t.params.find(x => x.nome === k)?.padrao; return v == null ? '' : String(v); };
/** Uma linha que diz o que a ação faz: [texto, saídas, voltas]. */
export const resumoK = a => {
  const t = tipoK(a.tipo), p = a.params ?? {};
  const x = k => { const d = t.params.find(q => q.nome === k), v = p[k] ?? d?.padrao; if (v == null || v === '') return '…'; if (d?.tipo === 'op') return (K.cat.operadores.find(o => o.value === v)?.label ?? v).replace(/ \(.*/, '').toLowerCase(); if (d?.tipo === 'o') return d.opcoes.find(o => o.value === v)?.label.toLowerCase() ?? v; if (d?.tipo === 'senha') return typeof v === 'object' ? '••••' : v; if (typeof v === 'object') return Array.isArray(v) ? `${v.length} ${v.length === 1 ? 'regra' : 'regras'}` : 'dados'; const s = String(v); return s.length > 90 ? s.slice(0, 88) + '…' : s; };
  const b = () => SEMB.includes(p.op) ? '' : ' ' + x('b'), c = () => `${x('a')} ${x('op')}${b()}`;
  const m = { definir: () => `${x('para')} recebe ${x('valor')}`, aumentar: () => `${x('para')} em ${x('por')}`, diminuir: () => `${x('para')} em ${x('por')}`, se: c, senao_se: c, laco_cond: c, caso: () => x('op') + b(), laco: () => `de ${x('de')} até ${x('ate')}, passo ${x('passo')}`, comentario: () => p.texto ?? '', esperar: () => `${x('segundos')} s`, regiao: () => x('nome'), erro_bloco: () => x('nome') };
  const s = m[a.tipo]?.() ?? t.params.filter(d => (d.obrigatorio || d.tipo === 'o' && p[d.nome]) && d.tipo !== 'senha' && visK(d, t, padraoK(p, t))).map(d => x(d.nome)).join(' · ');
  return [s, t.saidas.map(q => a.saidas?.[q.nome]).filter(q => typeof q === 'string' && q), Object.values(a.voltas ?? {})];
};
const SEM_ERRO = ['comentario', 'fim', 'fim_regiao', 'regiao', 'rotulo', 'senao', 'caso_padrao', 'erro_bloco', 'proximo', 'sair_laco', 'sair_sub', 'ir_para', 'parar', 'erro_lanca', 'ultimo_erro'], regraOk = r => r.faz === 'sub' || r.var;
/** Parte "Em caso de erro": repetir, regras gerais e regras por erro. */
const erroE = (t, a) => {
  const g = a.erro ?? {}, rep = el('input', { type: 'checkbox', name: 'repetir', checked: !!g.repetir }), num = (n, r, v, min) => el('input', { class: 'input', type: 'number', min, name: n, 'aria-label': r, value: v }), vz = num('vezes', 'Vezes', g.vezes ?? 1, 1), iv = num('intervalo', 'Intervalo em segundos', g.intervalo ?? 2, 0), rg = regrasE(g.regras), dp = depoisE(g, DEP);
  const por = t.erros.map(e => { const x = g.por?.[e.value], k = el('input', { type: 'checkbox', name: 'por_' + e.value, checked: !!x }), r = regrasE(x?.regras), d = depoisE(x ?? {}, DEP), c = el('div', { class: 'mapa', hidden: !x }, r.no, d.no); k.onchange = () => { c.hidden = !k.checked; }; return { e, k, r, d, no: el('div', {}, el('label', { class: 'ck' }, k, e.label), c) }; });
  const rp = t.params.some(p => ['jan', 'elem', 'web'].includes(p.tipo)) ? seletor([['', 'Dar erro'], ['perguntar', 'Procurar o mais parecido e me perguntar'], ['uma', 'Usar o mais parecido nesta execução'], ['sempre', 'Usar o mais parecido e continuar com ele']], a.reparo ?? '', 'reparo', 'Se o elemento mudou') : null;
  const no = el('details', { class: 'avanc', 'data-erro': '', open: !!a.erro || !!a.reparo }, el('summary', {}, 'Em caso de erro'), el('label', { class: 'ck' }, rep, 'Tentar de novo se der erro'), el('div', { class: 'linha-k' }, el('label', { class: 'col-t' }, 'Vezes', vz), el('label', { class: 'col-t' }, 'Intervalo (segundos)', iv)), rp ? el('label', { class: 'col-t' }, 'Se o elemento mudou', rp) : null, el('h4', {}, 'Todos os erros'), rg.no, dp.no, por.length ? [el('h4', {}, 'Tratar de forma própria'), por.map(x => x.no)] : null);
  const ler = () => { const o = { ...(rep.checked ? { repetir: true, vezes: +vz.value || 1, intervalo: +iv.value || 0 } : {}), regras: rg.ler().filter(regraOk), ...dp.ler() }, q = Object.fromEntries(por.filter(x => x.k.checked).map(x => [x.e.value, { regras: x.r.ler().filter(regraOk), ...x.d.ler() }])); if (Object.keys(q).length) o.por = q; return o.repetir || o.regras.length || o.depois !== 'parar' || o.por ? o : {}; };
  return { no, ler, reparo: () => rp ? { reparo: rp.value } : {} };
};
export const janela = (a, nova) => {
  const t = tipoK(a.tipo), campos = {}; a.params ??= {}; a.saidas ??= {};
  for (const p of t.params) campos[p.nome] = campoK(p, a, campos);
  for (const c of Object.values(campos)) c.liga?.();
  const caixas = el('div', { class: 'dk-params' }, t.params.map(p => campos[p.nome].no)), le = k => String(campos[k]?.ler() ?? ''), mostra = () => { for (const p of t.params) campos[p.nome].no.hidden = !visK(p, t, le); };
  caixas.addEventListener('change', mostra); mostra();
  const sai = t.saidas.map(s => { const v = a.saidas[s.nome], i = el('input', { class: 'input', name: 'saida_' + s.nome, 'aria-label': 'Variável de ' + s.rotulo, value: typeof v === 'string' ? v : s.nome }), k = el('input', { type: 'checkbox', name: 'usa_' + s.nome, 'aria-label': 'Guardar ' + s.rotulo, checked: v !== false, onchange: () => { i.disabled = !k.checked; } }); i.disabled = v === false; return { s, i, k, no: el('div', { class: 'par-k' }, k, i, el('small', {}, s.rotulo)) }; });
  const er = SEM_ERRO.includes(a.tipo) ? null : erroE(t, a), ar = t.params.find(p => p.tipo === 'args');
  const conferir = async () => {
    const params = {};
    for (const p of t.params) { if (campos[p.nome].no.hidden) { params[p.nome] = null; continue; } const v = campos[p.nome].ler(); params[p.nome] = v === '' ? null : v; if (p.obrigatorio && (v === '' || v == null || Array.isArray(v) && !v.length)) throw new Error('Preencha ' + p.rotulo); }
    const saidas = Object.fromEntries(sai.map(x => { const n = x.i.value.trim().replace(/^%|%$/g, ''); if (x.k.checked && !n) throw new Error('Dê um nome para a variável ' + x.s.rotulo); return [x.s.nome, x.k.checked ? n : false]; }));
    return { params, saidas, ...(ar ? { voltas: campos[ar.nome].voltas() } : {}), ...(er ? { erro: er.ler(), ...er.reparo() } : {}) };
  };
  return form({ titulo: (nova ? 'Nova ação: ' : '') + t.nome, larga: true, ok: 'Salvar', conferir, corpo: el('div', { class: 'dk-jan' }, t.params.length ? null : el('p', { class: 'dica-p' }, 'Esta ação não tem parâmetros.'), caixas, sai.length ? el('details', { class: 'avanc', open: true }, el('summary', {}, 'Variáveis produzidas'), sai.map(x => x.no)) : null, (K.abreErro && er?.no && (er.no.open = true), K.abreErro = false, er?.no)) });
};
