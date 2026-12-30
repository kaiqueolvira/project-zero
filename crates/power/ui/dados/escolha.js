// Escolha avançada de registros, filtro por período, criação e edição em janela e a lista de todas as atividades.
import * as so from '/shared/so.js';
import { call, cmd, el, espera, form, icon, pl, toast, val } from './pw.js';
import { modoFiltro } from './filtro.js';
import { formDe, formulario } from './registro.js';

const PERIODOS = [['hoje', 'Hoje'], ['ontem', 'Ontem'], ['amanha', 'Amanhã'], ['esta_semana', 'Esta semana'], ['semana_passada', 'Semana passada'], ['proxima_semana', 'Próxima semana'], ['este_mes', 'Este mês'], ['mes_passado', 'Mês passado'], ['proximo_mes', 'Próximo mês'], ['este_trimestre', 'Este trimestre'], ['trimestre_passado', 'Trimestre passado'], ['proximo_trimestre', 'Próximo trimestre'], ['este_ano', 'Este ano'], ['ano_passado', 'Ano passado'], ['proximo_ano', 'Próximo ano'], ['este_ano_fiscal', 'Este ano fiscal'], ['ano_fiscal_passado', 'Ano fiscal passado'], ['proximo_ano_fiscal', 'Próximo ano fiscal'], ['em_data', 'No dia'], ['desde_data', 'No dia ou depois'], ['ate_data', 'No dia ou antes'], ['vazio', 'Sem data'], ['nao_vazio', 'Com data']];
const COM_DIA = ['em_data', 'desde_data', 'ate_data'];
/** `x`: {S, tab, rot, colDef, atual, apiReg, rapido, irReg, vistaDe, abrirT}. */
export const escolhaUI = x => {
  const { S, tab, rot, colDef, atual, apiReg, irReg } = x;
  /** Lista com busca e troca de exibição. Devolve os registros marcados, ou null. `t`: tabela; `varios`: até 100. */
  const registros = async ({ t, titulo, varios = false, exibicao = '', exibicoes, filtro, marcados = [] }) => {
    const d = await call('ver_tabela', { tabela: t }), exs = d.exibicoes.filter(e => !e.desligada && (!exibicoes?.length || exibicoes.includes(e.id))), sel = new Map(marcados.map(m => [m._id, m])); let ex = exs.find(e => e.id === exibicao) ?? exs.find(e => e.padrao) ?? exs[0], q = '', vez = 0;
    const lista = el('div', { class: 'esc-l' }), conta = el('small', { role: 'status', 'data-esc-conta': '' }), sx = el('select', { class: 'input', 'aria-label': 'Exibição', onchange: () => { ex = exs.find(e => e.id === sx.value); pinta(); } }, exs.map(e => el('option', { value: e.id }, e.nome)));
    const pinta = async () => {
      const n = ++vez; let r; try { r = await call('consultar', { tabela: t, exibicao: ex.id, ...(q ? { busca: q } : {}), ...(filtro ? { filtro } : {}), n: 100 }); } catch (e) { lista.replaceChildren(el('p', { class: 'erro' }, e.message)); return; } if (n !== vez) return;
      const cs = ex.colunas.map(c => d.colunas.find(k => k.nome === c.nome) ?? { nome: c.nome, rotulo: { _criado: 'Criado em', _modificado: 'Modificado em' }[c.nome] ?? c.nome }).slice(0, 5), grupo = 'esc' + n;
      lista.replaceChildren(r.registros.length ? el('table', { class: 'grade' }, el('thead', {}, el('tr', {}, el('th', {}), cs.map(c => el('th', {}, c.rotulo)))), el('tbody', {}, r.registros.map(l => { const nome = l._texto?.[d.principal] || '(sem nome)', i = el('input', { type: varios ? 'checkbox' : 'radio', name: grupo, 'aria-label': 'Escolher ' + nome, onchange: () => { if (!varios) sel.clear(); if (i.checked) { if (sel.size >= 100) { i.checked = false; return toast('Dá para escolher até 100.', 'error'); } sel.set(l._id, { _id: l._id, texto: nome }); } else sel.delete(l._id); diz(r); } }); i.checked = sel.has(l._id); return el('tr', { 'data-esc': l._id, onclick: e => { if (e.target !== i) i.click(); } }, el('td', {}, i), cs.map(c => el('td', {}, l._texto?.[c.nome] ?? (l[c.nome] == null ? '' : val(l[c.nome]))))); }))) : el('p', { class: 'vazio' }, 'Nada encontrado.')); diz(r);
    };
    const diz = r => { conta.textContent = `${pl(r.total, 'registro')}${r.total > r.registros.length ? `, mostrando ${r.registros.length}` : ''}. ${sel.size ? pl(sel.size, 'escolhido') : 'Nenhum escolhido'}.`; };
    const corpo = el('div', { class: 'esc' }, el('div', { class: 'junto' }, el('input', { class: 'input', type: 'search', placeholder: 'Procurar em ' + d.plural, 'aria-label': 'Procurar em ' + d.plural, oninput: espera(e => { q = e.target.value.trim(); pinta(); }, 200) }), exs.length > 1 ? sx : null), lista, conta); sx.value = ex?.id; await pinta();
    return form({ titulo: titulo || 'Pesquisa avançada: ' + d.plural, larga: true, corpo, ok: 'Escolher', conferir: () => { if (!sel.size) throw new Error('Escolha ao menos um registro.'); return [...sel.values()]; } });
  };
  // valor de uma condição sobre pesquisa: escolhe na lista em vez de digitar
  modoFiltro.escolher = async (caminho, varios) => { const [a, b] = caminho.split('.'), c = S.d?.colunas.find(k => k.nome === a), k = b ? tab(c?.tabela)?.colunas.find(y => y.nome === b) : c; if (k?.tipo !== 'pesquisa') return null; const r = await registros({ t: k.tabela, titulo: 'Valor de ' + k.rotulo, varios }); return r && r.map(y => y.texto); };

  cmd('filtrar_registros', 'Escolher registros', 'multiselect_ltr', async () => {
    const c = S.col, d = colDef(c), r = await registros({ t: d.tabela, titulo: 'Mostrar só: ' + rot(c), varios: true }); if (!r) return;
    S.filtro = { juncao: 'e', condicoes: [{ coluna: c, op: 'em', valor: r.map(y => y._id) }, ...(S.filtro ? [S.filtro] : [])] }; S.nomesF = { ...S.nomesF, ...Object.fromEntries(r.map(y => [y._id, y.texto])) }; S.de = 0; await atual();
  }, { enabled: () => !!S.col && !S.col.includes('.') && colDef(S.col)?.tipo === 'pesquisa' });
  cmd('filtrar_periodo', 'Filtrar por período', 'calendar', async () => {
    const c = S.col, r = await form({ titulo: 'Período de ' + rot(c), ok: 'Aplicar', campos: [{ nome: 'op', rotulo: 'Mostrar', tipo: 'opcao', opcoes: PERIODOS.map(([value, label]) => ({ value, label })) }, { nome: 'valor', rotulo: 'Dia (para “no dia”, “ou depois” e “ou antes”)', tipo: 'data' }], conferir: v => { if (COM_DIA.includes(v.op) && !v.valor) throw new Error('Escolha o dia.'); return v; } }); if (!r) return;
    S.filtro = { juncao: 'e', condicoes: [{ coluna: c, op: r.op, ...(COM_DIA.includes(r.op) ? { valor: r.valor } : {}) }, ...(S.filtro ? [S.filtro] : [])] }; S.de = 0; await atual();
  }, { enabled: () => !!S.col && (S.col === '_criado' || S.col === '_modificado' || ['data', 'datahora'].includes(colDef(S.col)?.tipo)) });

  /** Formulário principal numa janela por cima, para criar (sem id) ou alterar. Devolve o registro gravado. */
  const janela = async (t, id, ini = {}) => {
    const d = await call('ver_tabela', { tabela: t }), r = id ? await call('ler_registro', { tabela: t, id }) : ini, fm = formDe(d, 'principal'), f = formulario({ def: d, form: fm, reg: r, api: { ...apiReg(), abrir: null, regras: (valores, novo) => call('avaliar_regras', { tabela: t, valores, novo, formulario: fm.id }), baixar: coluna => call('baixar_anexo', { tabela: t, id, coluna }) } });
    return form({ titulo: id ? r._texto?.[d.principal] || d.rotulo : 'Novo: ' + d.rotulo, larga: true, corpo: f.no, ok: 'Salvar', conferir: () => call('salvar_registro', { tabela: t, ...(id ? { id } : {}), valores: { ...Object.fromEntries(Object.entries(ini).filter(([k]) => !k.startsWith('_'))), ...f.valores() }, formulario: fm.id }) });
  };

  // ---------- todas as atividades ----------
  let A = { tipos: new Set(), estado: 'abertas', q: '' };
  const atividades = () => {
    const ts = S.ts.filter(t => t.atividade); if (!ts.length) return null; const corpo = el('div', { 'data-atividades': '' }), chips = el('div', { class: 'junto filtro-t', role: 'group', 'aria-label': 'Tipos de atividade' }); let vez = 0;
    const pinta = async () => {
      const n = ++vez, quais = ts.filter(t => !A.tipos.size || A.tipos.has(t.nome)); chips.replaceChildren(...[['', 'Todos os tipos'], ...ts.map(t => [t.nome, t.plural])].map(([v, l]) => el('button', { type: 'button', class: 'btn', 'data-tipo-at': v, 'aria-pressed': v ? A.tipos.has(v) : !A.tipos.size, onclick: () => { v ? A.tipos.has(v) ? A.tipos.delete(v) : A.tipos.add(v) : A.tipos.clear(); pinta(); } }, l)));
      const ls = await Promise.all(quais.map(async t => { const r = await call('consultar', { tabela: t.nome, n: 100, ordem: [{ coluna: '_modificado', desc: true }], ...(A.q ? { busca: A.q } : {}), ...(A.estado === 'abertas' ? {} : { inativos: true }) }); return { total: r.total, rs: r.registros.map(y => ({ t, y, quando: y.inicio ?? y.prazo ?? y._modificado ?? '' })) }; })).catch(e => { corpo.replaceChildren(el('p', { class: 'erro' }, e.message)); return null; }); if (!ls || n !== vez) return;
      const l = ls.flatMap(q => q.rs).filter(q => A.estado !== 'encerradas' || q.y._ativo === false).sort((a, b) => String(b.quando).localeCompare(String(a.quando))).slice(0, 200);
      corpo.replaceChildren(l.length ? el('table', { class: 'grade cheia' }, el('thead', {}, el('tr', {}, ['Assunto', 'Tipo', 'Sobre', 'Data', 'Situação'].map(h => el('th', {}, h)))), el('tbody', {}, l.map(({ t, y, quando }) => el('tr', { 'data-at': y._id }, el('td', {}, el('button', { type: 'button', class: 'lk', onclick: () => { S.pilha = []; irReg(t.nome, y._id).catch(e => toast(e.message, 'error')); } }, y._texto?.[t.principal] || '(sem assunto)')), el('td', {}, t.rotulo), el('td', {}, y._texto?.sobre ?? ''), el('td', {}, val(String(quando)).slice(0, 16)), el('td', {}, y._ativo === false ? 'Encerrada' : 'Aberta'))))) : el('p', { class: 'vazio' }, 'Nenhuma atividade com esse filtro.'));
    };
    const se = el('select', { class: 'input curta', 'aria-label': 'Situação das atividades', onchange: () => { A.estado = se.value; pinta(); } }, [['abertas', 'Abertas'], ['todas', 'Todas'], ['encerradas', 'Encerradas']].map(([v, l]) => el('option', { value: v }, l))); se.value = A.estado; pinta();
    return el('section', {}, el('h2', {}, 'Todas as atividades'), el('div', { class: 'junto quebra' }, chips, se, el('input', { class: 'input busca', type: 'search', value: A.q, placeholder: 'Procurar', 'aria-label': 'Procurar atividades', oninput: espera(e => { A.q = e.target.value.trim(); pinta(); }, 250) })), corpo);
  };
  return { registros, janela, atividades };
};
