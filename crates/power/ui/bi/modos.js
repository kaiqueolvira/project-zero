// De onde a tabela responde: importada, direta ou dual; tabelas de resumo; parâmetro ligado a uma coluna; página que se atualiza.
import { el, cmd, form, toast, pl, so } from './pw.js';
import { E } from './estado.js';
import { R, muda, atualizar, pg } from './bi.js';

const consultas = () => (E.doc?.consultas ?? []).filter(q => q.carregar !== false && q.fonte?.tipo !== 'parametro' && E.mod.tabelas.some(t => t.nome === q.nome)).map(q => q.nome);
const tab = n => E.mod.tabelas.find(t => t.nome === n), modo = n => tab(n)?.modo ?? 'importar', podeTab = () => !!E.nome && !E.leitura && consultas().length > 0;
const MODOS = [{ value: 'importar', label: 'Importar: copia os dados e lê de novo na atualização' }, { value: 'direto', label: 'Direto: vai à fonte a cada consulta' }, { value: 'dual', label: 'Dual: importada, mas acompanha as tabelas diretas' }];
const nomeModo = { importar: 'Importada', direto: 'Direta', dual: 'Dual' };

cmd('modo_tabela', 'Modo de armazenamento', 'database_switch', async () => {
  const ts = consultas(), at = ts.includes(E.tab) ? [E.tab] : [];
  const r = await form({ titulo: 'Modo de armazenamento', larga: true, corpo: el('div', { class: 'modos-l' }, el('table', { class: 'grade' }, el('thead', {}, el('tr', {}, el('th', {}, 'Tabela'), el('th', {}, 'Modo'), el('th', { class: 'num' }, 'Linhas'))), el('tbody', {}, ts.map(n => el('tr', {}, el('td', {}, n), el('td', {}, nomeModo[modo(n)] + (tab(n).resumo_de ? `, resumo de ${tab(n).resumo_de}` : '')), el('td', { class: 'num' }, tab(n).linhas.toLocaleString('pt-BR'))))))),
    campos: [{ nome: 'tabelas', rotulo: 'Mudar as tabelas', tipo: 'multi', opcoes: ts.map(value => ({ value, label: value })), valor: at }, { nome: 'modo', rotulo: 'Novo modo', tipo: 'opcao', opcoes: MODOS, valor: modo(at[0]) }], ok: 'Aplicar', conferir: v => R('modo_salvar', v) });
  if (!r) return; const { carregar } = await import('./bi.js'); await carregar(); toast(`${pl(r.tabelas.length, 'tabela')}: ${nomeModo[r.modo].toLowerCase()}${r.limitadas?.length ? `. ${pl(r.limitadas.length, 'relação', 'limitada')} por ligar fontes diferentes` : ''}`, 'success');
}, { enabled: podeTab });

const FUN = [['', 'Não usar'], ['agrupar', 'Agrupar por'], ['soma', 'Soma'], ['minimo', 'Mínimo'], ['maximo', 'Máximo'], ['contagem', 'Contagem'], ['linhas', 'Contar linhas do detalhe']].map(([value, label]) => ({ value, label }));
cmd('agregacoes', 'Gerenciar agregações', 'stack', async () => {
  const dir = consultas().filter(n => modo(n) === 'direto'), imp = consultas().filter(n => modo(n) !== 'direto'); if (!dir.length) return toast('Primeiro ponha a tabela detalhada no modo direto, em Modo de armazenamento.');
  const a = await form({ titulo: 'Gerenciar agregações', corpo: el('p', {}, 'Uma tabela de resumo responde às contas no lugar da detalhada, sem ir à fonte.'), ok: 'Continuar', campos: [{ nome: 'como', rotulo: 'O que fazer', tipo: 'opcao', opcoes: [{ value: 'auto', label: 'Criar o resumo a partir do uso' }, ...(imp.length ? [{ value: 'tab', label: 'Escolher uma tabela de resumo' }] : [])] }, { nome: 'det', rotulo: 'Tabela detalhada', tipo: 'opcao', opcoes: dir }, { nome: 'tab', rotulo: 'Tabela de resumo', tipo: 'opcao', opcoes: imp.length ? imp : [''], valor: imp.find(n => tab(n).resumo_de) ?? imp[0], se: v => v.como === 'tab' }] }); if (!a) return;
  if (a.como === 'auto') { const r = await muda('agregacoes_auto', { tabela: a.det }); return void toast(`${r.tabela}: ${pl(r.linhas, 'linha')} no lugar de ${pl(r.detalhe, 'linha')}`, 'success'); }
  const g = E.doc.config_tabelas?.[a.tab]?.agregacoes, cs = tab(a.tab).colunas.filter(c => !c.parte_de), outras = E.mod.tabelas.filter(t => t.nome !== a.tab).sort((x, y) => (y.nome === a.det) - (x.nome === a.det)).flatMap(t => t.colunas.filter(c => !c.parte_de).map(c => ({ value: JSON.stringify([t.nome, c.nome]), label: `${t.nome} · ${c.nome}` })));
  const itens = cs.map(c => { const i = g?.detalhe === a.det ? g.itens.find(x => x.coluna === c.nome) : null, mesma = outras.find(o => JSON.parse(o.value)[1].toLowerCase() === c.nome.toLowerCase()); const f = el('select', { class: 'input', 'aria-label': `Resumo de ${c.nome}` }, FUN.map(o => el('option', { value: o.value }, o.label))), d = el('select', { class: 'input', 'aria-label': `Coluna de detalhe de ${c.nome}` }, outras.map(o => el('option', { value: o.value }, o.label))); f.value = i?.funcao ?? (i === null && mesma && !g ? (c.numerica || ['inteiro', 'decimal', 'moeda'].includes(c.tipo) ? 'soma' : 'agrupar') : ''); d.value = i?.de_coluna ? JSON.stringify([i.de_tabela, i.de_coluna]) : mesma?.value ?? outras[0]?.value; const ve = () => { d.disabled = !f.value || f.value === 'linhas'; }; f.addEventListener('change', ve); ve(); return { c, f, d }; });
  const corpo = el('table', { class: 'grade agreg' }, el('thead', {}, el('tr', {}, el('th', {}, 'Coluna do resumo'), el('th', {}, 'Resumo'), el('th', {}, 'Coluna de detalhe'))), el('tbody', {}, itens.map(i => el('tr', {}, el('td', {}, i.c.nome), el('td', {}, i.f), el('td', {}, i.d)))));
  const r = await form({ titulo: `Agregações: ${a.tab}`, larga: true, corpo, campos: [{ nome: 'precedencia', rotulo: 'Precedência', tipo: 'numero', valor: g?.precedencia ?? 0, ajuda: 'Com mais de um resumo, o de número maior é tentado antes.' }, ...(g ? [{ nome: 'excluir', rotulo: 'Desligar estas agregações', tipo: 'check' }] : [])], ok: 'Aplicar', conferir: v => R('agregacoes_salvar', { tabela: a.tab, ...(v.excluir ? { excluir: true } : { detalhe: a.det, precedencia: +v.precedencia || 0, itens: itens.filter(i => i.f.value).map(i => { const [de_tabela, de_coluna] = JSON.parse(i.d.value); return { coluna: i.c.nome, funcao: i.f.value, ...(i.f.value === 'linhas' ? {} : { de_tabela, de_coluna }) }; }) }) }) });
  if (r) { const { carregar } = await import('./bi.js'); await carregar(); toast('Agregações salvas', 'success'); }
}, { enabled: podeTab });

cmd('parametro_coluna', 'Ligar parâmetro a coluna', 'database_link', async () => {
  const ps = (E.doc.consultas ?? []).filter(q => q.fonte?.tipo === 'parametro').map(q => q.nome), cs = E.mod.tabelas.flatMap(t => t.colunas.filter(c => !c.parte_de).map(c => ({ value: JSON.stringify([t.nome, c.nome]), label: `${t.nome} · ${c.nome}` }))); if (!ps.length) return toast('O relatório ainda não tem parâmetros de consulta.');
  const ja = cs.find(o => { const [t, c] = JSON.parse(o.value); return E.doc.config?.[t]?.[c]?.parametro; }), x = ja ? E.doc.config[JSON.parse(ja.value)[0]][JSON.parse(ja.value)[1]] : {};
  const r = await form({ titulo: 'Ligar parâmetro a coluna', corpo: el('p', {}, 'Escolher um valor na segmentação muda o parâmetro enviado à fonte. A tabela que usa o parâmetro precisa estar no modo direto.'), campos: [{ nome: 'col', rotulo: 'Coluna', tipo: 'opcao', opcoes: cs, valor: ja?.value ?? (E.coluna && E.tab ? JSON.stringify([E.tab, E.coluna]) : cs[0]?.value) }, { nome: 'parametro', rotulo: 'Parâmetro', tipo: 'opcao', opcoes: [{ value: '', label: 'Nenhum' }, ...ps.map(value => ({ value, label: value }))], valor: x.parametro ?? ps[0] }, { nome: 'varios', rotulo: 'Aceitar vários valores (o parâmetro vira uma lista)', tipo: 'check', valor: x.parametro_varios }, { nome: 'tudo', rotulo: 'Valor que significa todos', valor: x.parametro_tudo ?? '', dica: 'Opcional' }], ok: 'Aplicar', conferir: v => { const [tabela, coluna] = JSON.parse(v.col); return R('parametro_coluna', { tabela, coluna, parametro: v.parametro, varios: v.varios, tudo: v.tudo || null }); } });
  if (r) { const { carregar } = await import('./bi.js'); await carregar(); toast(r.parametro ? `${r.tabela}[${r.coluna}] muda ${r.parametro}` : 'Parâmetro desligado', 'success'); }
}, { enabled: podeTab });

cmd('modelo_opcoes', 'Opções do modelo', 'database_settings', async () => {
  const o = await R('modelo_opcoes', {}); if (await form({ titulo: 'Opções do modelo', campos: [{ nome: 'filtro_valor', rotulo: 'Filtros em colunas da mesma tabela', tipo: 'opcao', valor: o.filtro_valor, opcoes: [{ value: 'automatico', label: 'Automático (combinado)' }, { value: 'combinado', label: 'Combinado: só as combinações que existem' }, { value: 'independente', label: 'Independente: cada coluna por si' }], ajuda: 'Muda o resultado de medidas que tiram o filtro de uma das colunas.' }, { nome: 'limite', rotulo: 'Limite de linhas por consulta direta', tipo: 'numero', min: 1, valor: o.limite }], conferir: v => R('modelo_opcoes', { filtro_valor: v.filtro_valor, limite: +v.limite }) })) { const { carregar } = await import('./bi.js'); await carregar(); }
}, { enabled: podeTab });

// ---------- página que se atualiza ----------
const UN = [['1', 'Segundos'], ['60', 'Minutos'], ['3600', 'Horas'], ['86400', 'Dias']].map(([value, label]) => ({ value, label }));
cmd('pagina_auto', 'Atualização automática da página', 'timer', async () => {
  const p = pg(), x = p.atualizar_auto ?? {}, s = x.segundos ?? 1800, u = ['86400', '3600', '60', '1'].find(k => s % +k === 0);
  const r = await form({ titulo: 'Atualização automática da página', campos: [{ nome: 'on', rotulo: 'Atualizar os visuais desta página sozinha', tipo: 'check', valor: !!x.segundos }, { nome: 'tipo', rotulo: 'Quando', tipo: 'opcao', opcoes: [{ value: 'fixo', label: 'Em intervalo fixo' }, { value: 'medida', label: 'Quando uma medida mudar' }], valor: x.medida ? 'medida' : 'fixo', se: v => v.on }, { nome: 'medida', rotulo: 'Medida vigiada', tipo: 'opcao', opcoes: E.mod.medidas.map(m => m.nome), valor: x.medida, se: v => v.on && v.tipo === 'medida' }, { nome: 'n', rotulo: 'A cada', tipo: 'numero', min: 1, valor: s / +u, se: v => v.on }, { nome: 'un', rotulo: 'Unidade', tipo: 'opcao', opcoes: UN, valor: u, se: v => v.on }],
    conferir: v => { if (v.on && !(+v.n * +v.un >= 1)) throw new Error('O intervalo mínimo é de 1 segundo.'); if (v.on && v.tipo === 'medida' && !v.medida) throw new Error('Crie uma medida para vigiar.'); return R('pagina_salvar', { pagina: { id: p.id, atualizar_auto: v.on ? { segundos: +v.n * +v.un, medida: v.tipo === 'medida' ? v.medida : null } : null } }); } });
  if (r) { rel.k = null; const { carregar } = await import('./bi.js'); await carregar(); }
}, { enabled: () => !!E.nome && !E.leitura && !!pg() });
const rel = { k: null, em: 0, v: undefined, vez: 0 }; let ocupado = false;
/** Um relógio só: confere a página aberta e respeita o que a pessoa está fazendo. */
async function bate() {
  const p = E.nome && E.vista === 'relatorio' ? pg() : null, x = p?.atualizar_auto; if (!x?.segundos) { rel.k = null; return; }
  const k = `${E.nome}|${p.id}`; if (rel.k !== k) { Object.assign(rel, { k, em: Date.now(), v: undefined }); if (x.medida) rel.v = await medida(x.medida); return; }
  if (ocupado || document.hidden || document.querySelector('dialog[open]') || E.ed || E.pausa || Date.now() - rel.em < x.segundos * 1000) return; ocupado = true;
  try { rel.em = Date.now(); if (x.medida) { const v = await medida(x.medida); if (v === rel.v) return; rel.v = v; } if (rel.k === `${E.nome}|${pg()?.id}`) { rel.vez++; document.documentElement.dataset.vezes = rel.vez; atualizar(); } } catch { /* a próxima batida tenta de novo */ } finally { ocupado = false; }
}
const medida = async m => JSON.stringify((await R('avaliar_dax', { consulta: `EVALUATE ROW("v", [${m.replaceAll(']', ']]')}])` })).linhas);
setInterval(() => bate().catch(() => {}), 500);
