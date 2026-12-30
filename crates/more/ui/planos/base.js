// Planos: estado, leitura dos dados e peças usadas pelas outras partes.
import * as C from './comum.js';
import { FREQ, fraseRepete, pedirRepete } from './tarefa.js';
export const { el, icon, call, button, dialog, toast, acao, soIcone, $, $$ } = C;
export const PROG = { nao: ['Não iniciado', 'circle', '#8a8886'], andamento: ['Em andamento', 'circle_half_fill', '#2f6fd0'], feito: ['Concluído', 'checkmark_circle', '#31752f'] }, PRIO = { urgente: ['Urgente', 'alert_urgent', '#c4314b'], importante: ['Importante', 'important', '#d1690e'], media: ['Média', 'circle_small', '#5f6b76'], baixa: ['Baixa', 'arrow_down', '#2f6fd0'] };
export const ST = { feito: ['Concluído', '#4b8b3b'], andamento: ['Em andamento', '#2f6fd0'], atrasado: ['Atrasado', '#c4314b'], nao: ['Não iniciado', '#9a9896'] };
export const SITM = { nao_iniciada: ['Não iniciada', '#8a8886'], no_rumo: ['No rumo', '#31752f'], em_risco: ['Em risco', '#b8860b'], atrasada: ['Atrasada', '#c4314b'], concluida: ['Concluída', '#2f6fd0'] }, SITP = { nao_iniciado: ['Não iniciado', '#8a8886'], no_rumo: ['No rumo', '#31752f'], em_risco: ['Em risco', '#b8860b'], atrasado: ['Atrasado', '#c4314b'], pausado: ['Pausado', '#5f6b76'], concluido: ['Concluído', '#2f6fd0'] };
export const VIS = { quadro: ['Quadro', 'board'], grade: ['Grade', 'table'], linha: ['Linha do tempo', 'gantt_chart'], agenda: ['Agenda', 'calendar'], graficos: ['Gráficos', 'data_pie'], pessoas: ['Pessoas', 'people'], metas: ['Metas', 'flag'], sprints: ['Sprints', 'arrow_repeat_all'], situacao: ['Situação', 'gauge'] };
export const AGR = { balde: 'Balde', progresso: 'Progresso', prazo: 'Vencimento', prioridade: 'Prioridade', etiqueta: 'Etiqueta', pessoa: 'Responsável', meta: 'Meta', sprint: 'Sprint' };
export const PRAZO = { atrasado: 'Atrasado', hoje: 'Hoje', amanha: 'Amanhã', semana: 'Próximos 7 dias', proxima: 'Próxima semana', futuro: 'Futuro', sem: 'Sem data' };
export const CASA = { meudia: ['Meu Dia', 'weather_sunny'], todas: ['Minhas tarefas', 'person_board'], particulares: ['Particulares', 'lock_closed'], atribuidas: ['Atribuídas a mim', 'person'], sinalizados: ['E-mails sinalizados', 'flag'], portfolios: ['Portfólios', 'briefcase'] };
export const FIL0 = () => ({ q: '', progresso: [], prioridade: [], prazo: [], etiqueta: [], pessoa: [], balde: [], meta: [], sprint: [], critico: false, campos: {} });
export const S = { planos: [], particular: null, modelos: [], meus: [], eu: '', agendas: {}, pid: null, casa: '', cs: [], tudo: [], minhas: [], ports: [], vis: 'quadro', agr: 'balde', agrCasa: 'plano', visCasa: 'quadro', fil: FIL0(), sel: new Set(), aberto: null, extra: null, criandoEm: null, ord: null, cel: null, fechados: new Set(), sub: 'carga', subgrupo: '', por: 'semana', de: null, mes: C.hoje(), semana: false, escala: 'semana', critico: false, metaAberta: null, hist: null };
export const op = o => Object.entries(o).map(([k, v]) => ({ value: k, label: Array.isArray(v) ? v[0] : v }));
export const P = () => S.planos.find(p => p.id === S.pid), K = i => S.tudo.find(c => c.id === i) ?? S.minhas.find(c => c.id === i), PL = c => S.planos.find(p => p.id === c?.plano) ?? S.particular;
export const de = (p, t, i) => p[t].find(x => x.id === i), nomeEt = e => e.nome || 'Etiqueta ' + e.id.slice(1), fimDe = c => c.fim ?? c.vence;
export const lp = v => [...new Set(v.split(';').map(x => x.trim()).filter(Boolean))], cor = n => C.cores[[...n].reduce((a, c) => a + c.charCodeAt(0), 0) % C.cores.length];
export const gente = () => [...new Set([S.eu, ...S.tudo.flatMap(c => c.pessoas), ...Object.keys(S.agendas)].filter(Boolean))].sort((a, b) => a.localeCompare(b));
export const horas = h => (Math.round(h * 10) / 10).toLocaleString('pt-BR') + ' h';
/** Só os filtros em uso, no formato que o servidor espera. */
export const filtro = () => Object.fromEntries(Object.entries(S.fil).filter(([k, v]) => Array.isArray(v) ? v.length : k === 'campos' ? Object.keys(v).length : v)), nFil = () => Object.keys(filtro()).filter(k => k !== 'q').length;

export const R = (id, label, icon, run, o = {}) => C.register({ id, label, icon, run, ...o }), Q = (id, l, i, r, o = {}) => R(id, l, i, r, { enabled: () => !!K(S.aberto), ...o });
/** Comando que age na seleção ou, sem ela, na tarefa aberta. */
export const alvos = () => S.sel.size ? [...S.sel] : S.aberto ? [S.aberto] : [], um = () => K(S.sel.size === 1 ? [...S.sel][0] : S.aberto), M = (id, l, i, r) => R(id, l, i, r, { enabled: () => alvos().length > 0 });
export const carregar = async () => {
  const r = await call('planos'); Object.assign(S, { planos: r.planos, particular: r.particular, modelos: r.modelos, meus: r.meus_modelos, eu: r.eu, agendas: r.agendas }); if (!P()) S.pid = S.planos[0].id;
  if (S.casa === 'portfolios') { S.ports = await call('portfolios'); S.minhas = S.ports.flatMap(p => p.roteiro); } else if (S.casa) S.minhas = await call('minhas', { vista: S.casa, ...(S.fil.q ? { q: S.fil.q } : {}) }); else S.minhas = [];
  if (S.casa) { const c = S.aberto && K(S.aberto); S.tudo = c ? await call('cartoes', { plano: c.plano }) : []; S.cs = S.minhas; }
  else {
    const f = filtro(), base = { plano: S.pid, ...(S.vis === 'agenda' ? { repeticoes_ate: C.mais(S.mes, 45) } : {}) }; if (f.sprint) f.sprint = f.sprint.filter(i => !i || de(P(), 'sprints', i)); S.tudo = await call('cartoes', base); S.cs = Object.keys(f).length ? await call('cartoes', { ...base, ...f }) : S.tudo;
    S.extra = S.vis === 'graficos' ? await call('graficos', { plano: S.pid, ...f }) : S.vis === 'situacao' ? await call('variacao', { plano: S.pid }) : S.vis === 'pessoas' ? await (S.sub === 'carga' ? call('pessoas', { plano: S.pid, ...f }) : S.sub === 'capacidade' ? call('capacidade', { plano: S.pid, por: S.por, periodos: 8, todos: !!S.todosPlanos, ...(S.de ? { de: S.de } : {}) }) : call('atribuicoes', { plano: S.pid, por: S.por, periodos: 12, ...(S.de ? { de: S.de } : {}) })) : null;
  }
  if (S.aberto && !K(S.aberto)) S.aberto = null; S.hist = S.aberto && S.verHist ? await call('historico', { id: S.aberto }) : null; S.sel = new Set([...S.sel].filter(i => S.cs.some(c => c.id === i))); S.desenhar();
};
export const ed = async (id, a) => { await call('editar', { ...(Array.isArray(id) ? { ids: id } : { id }), ...a }); await carregar(); };
/** Muda o vencimento ou, na tarefa agendada, o término; anda com o início para manter a duração. */
export const remarcar = async (c, d) => { const f = fimDe(c), k = c.fim ? 'fim' : 'vence', a = { [k]: d }; if (c.inicio && f) a.inicio = C.mais(c.inicio, Math.round((C.dia(d) - C.dia(f)) / 864e5)); await ed(c.id, a); };

// ---------- peças ----------
export const avat = n => el('span', { class: 'av', style: `--c:${cor(n)}`, title: n }, n.split(/\s+/).map(x => x[0]).slice(0, 2).join('').toUpperCase());
export const pill = e => el('span', { class: 'pill', style: `--c:${e.cor}` }, nomeEt(e));
export const etsDe = c => c.etiquetas_ver ?? c.etiquetas.map(i => de(PL(c), 'etiquetas', i)).filter(Boolean);
export const bola = c => acao('concluir', c.id, { rotulo: '', icone: 'checkmark', cls: 'bola' + (c.progresso === 'feito' ? ' sim' : c.progresso === 'andamento' ? ' meio' : ''), title: (c.progresso === 'feito' ? 'Reabrir ' : 'Concluir ') + c.titulo });
export const atrasada = c => fimDe(c) && fimDe(c) < C.hoje() && c.progresso !== 'feito';
export const itensRepete = (pôr, atual) => [...FREQ.map(([f, t]) => ({ rotulo: t, icone: null, marcado: atual?.freq === f && !(atual.cada > 1) && !atual.dias && !atual.dia, faz: () => pôr({ freq: f, cada: 1 }) })), '-', { rotulo: 'Personalizar…', icone: 'options', faz: async () => { const r = await pedirRepete(atual); if (r) pôr(r); } }, atual ? { rotulo: 'Não repetir', icone: 'dismiss', faz: () => pôr(null) } : null];
export { fraseRepete };

// ---------- colunas da grade: nome, tipo de edição e leitura ----------
export const COLS = { titulo: ['Título', 'texto'], balde: ['Balde', 'escolha'], progresso: ['Progresso', 'escolha'], pct: ['% concluído', 'numero'], prioridade: ['Prioridade', 'escolha'], inicio: ['Início', 'data'], fim: ['Término', 'data'], vence: ['Vencimento', 'data'], duracao: ['Duração', 'numero'], esforco: ['Esforço', 'numero'], pessoas: ['Responsáveis', 'gente'], etiquetas: ['Etiquetas', 'varias'], metas: ['Meta', 'varias'], sprint: ['Sprint', 'escolha'], depende: ['Depende de', 'texto'], itens: ['Checklist', null], criado: ['Criada em', null], feito_em: ['Concluída em', null], base_inicio: ['Início na linha de base', null], base_fim: ['Término na linha de base', null], var_inicio: ['Variação do início', null], var_fim: ['Variação do término', null], var_duracao: ['Variação da duração', null], var_esforco: ['Variação do esforço', null] };
const PADRAO = ['titulo', 'balde', 'progresso', 'prioridade', 'inicio', 'vence', 'pessoas'];
export const campo1 = k => k.startsWith('c:') ? de(P(), 'campos', k.slice(2)) : null, colunas = () => (P().colunas ?? PADRAO).filter(k => k.startsWith('c:') ? campo1(k) : COLS[k]), todasCols = () => [...Object.keys(COLS), ...P().campos.map(f => 'c:' + f.id)];
export const nomeCol = k => campo1(k)?.nome ?? COLS[k][0], tipoCol = k => { const f = campo1(k); return f ? { texto: 'texto', data: 'data', numero: 'numero', simnao: 'simnao', escolha: 'escolha' }[f.tipo] : COLS[k][1]; };
export const opsCol = k => { const p = P(), f = campo1(k), l = t => p[t].map(x => ({ value: x.id, label: x.nome })); return f ? [{ value: '', label: '—' }, ...f.opcoes.map(o => ({ value: o.id, label: o.nome }))] : k === 'balde' ? l('baldes') : k === 'progresso' ? op(PROG) : k === 'prioridade' ? op(PRIO) : k === 'sprint' ? [{ value: '', label: 'Pendências' }, ...l('sprints')] : k === 'metas' ? l('metas') : k === 'etiquetas' ? p.etiquetas.map(e => ({ value: e.id, label: nomeEt(e), cor: e.cor })) : []; };
const dma = d => d ? C.fmt(d, { day: '2-digit', month: '2-digit', year: 'numeric' }) : '', sinal = (n, u) => n == null ? '' : (n > 0 ? '+' : '') + n.toLocaleString('pt-BR') + u;
/** Valor cru (para ordenar e editar) e texto (para mostrar e imprimir). */
export const cru = (c, k) => { const f = campo1(k); return f ? c.campos[f.id] ?? null : k === 'depende' ? c.depende_txt : k.startsWith('base_') ? c.base?.[k.slice(5)] ?? null : k.startsWith('var_') ? c.var?.[k.slice(4)] ?? null : k === 'itens' ? c.itens.length ? c.itens.filter(i => i.feito).length / c.itens.length : null : c[k] ?? null; };
export const texto = (c, k) => { const v = cru(c, k), f = campo1(k), p = PL(c); if (v == null || v === '') return ''; if (f) return f.tipo === 'data' ? dma(v) : f.tipo === 'simnao' ? v ? 'Sim' : 'Não' : f.tipo === 'escolha' ? de(f, 'opcoes', v)?.nome ?? '' : f.tipo === 'numero' ? v.toLocaleString('pt-BR') : v;
  switch (k) { case 'balde': return de(p, 'baldes', v)?.nome ?? ''; case 'progresso': return PROG[v][0]; case 'prioridade': return PRIO[v][0]; case 'pct': return v + '%'; case 'duracao': return v === 0 ? 'Marco' : v + (v === 1 ? ' dia' : ' dias'); case 'esforco': return horas(v); case 'pessoas': return v.join('; '); case 'etiquetas': return etsDe(c).map(nomeEt).join('; '); case 'metas': return v.map(i => de(p, 'metas', i)?.nome).filter(Boolean).join('; '); case 'sprint': return de(p, 'sprints', v)?.nome ?? ''; case 'itens': return `${c.itens.filter(i => i.feito).length}/${c.itens.length}`; case 'var_inicio': case 'var_fim': case 'var_duracao': return sinal(v, ' d'); case 'var_esforco': return sinal(v, ' h'); case 'inicio': case 'fim': case 'vence': case 'criado': case 'feito_em': case 'base_inicio': case 'base_fim': return dma(v); default: return String(v); } };
