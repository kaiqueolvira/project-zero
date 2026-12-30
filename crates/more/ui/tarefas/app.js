// Tarefas: comandos, opções, impressão, avisos e partida.
import * as C from './comum.js';
import { S, VIS, el, icon, call, dialog, toast, acao, $, lista, T, um, tema, carregar, ir, ed, cfg, lerCfg, R, P, sino, itensPrazo, itensLembrete } from './base.js';
import { nav, meio, corpo, busca, entrada, add, E, limparE, relerEntrada, marcarSel, ordem, ORD, comApp } from './lista.js';
import { det, desenharDet, menuGrupo } from './painel.js';
import { comandosNota } from './tarefa.js';
C.estilo(''); S.carregar = carregar; C.historico(carregar);
const L = (id, l, i, r, o = {}) => R(id, l, i, r, { enabled: () => !!lista(), ...o }), Li = a => S.info.listas.find(l => l.id === (typeof a === 'string' ? a : S.onde.lista)), limpaBusca = () => { busca.value = ''; };
busca.addEventListener('input', C.depois(() => C.tentar(() => busca.value.trim() ? ir({ q: busca.value.trim() }) : ir({ visao: 'meudia' })), 200));

// ---------- navegar ----------
R('visao', 'Abrir visão', null, v => { limpaBusca(); return ir({ visao: v }); }); R('abrir_lista', 'Abrir lista', null, i => { limpaBusca(); return ir({ lista: i }); }); R('ver_etiqueta', 'Ver categoria', null, e => { limpaBusca(); return ir({ etiqueta: e }); }); R('lixeira', 'Lixeira', 'delete', () => { limpaBusca(); return ir({ lixeira: true }); });
R('dobrar', 'Recolher ou abrir', 'chevron_down', async k => { const r = S.cfg.recolhidos; await cfg({ recolhidos: r.includes(k) ? r.filter(x => x !== k) : [...r, k] }); S.desenhar(); });
R('filtro', 'Período do Planejado', 'filter', k => { S.filtro = k; S.desenhar(); });
R('compacta', 'Barra lateral compacta', 'navigation', () => cfg({ compacta: !S.cfg.compacta }), { checked: () => !!S.cfg.compacta });
R('buscar', 'Buscar', 'search', async () => { if (S.cfg.compacta) await cfg({ compacta: false }); busca.focus(); busca.select(); }); R('ver_feitas', 'Mostrar concluídas', 'eye', () => { S.verFeitas = !S.verFeitas; S.desenhar(); }, { checked: () => S.verFeitas });

// ---------- criar ----------
const alvoNovo = () => S.onde.lista ? { lista: S.onde.lista } : S.onde.visao === 'meudia' ? { meu_dia: true } : S.onde.visao === 'importante' ? { importante: true } : {};
R('nova_tarefa', 'Nova tarefa', 'add', async () => { if (add.hidden) await ir({ lista: 'tarefas' }); entrada.focus(); });
R('adicionar', 'Adicionar', null, async () => {
  const v = entrada.value.trim(); if (!v) return entrada.focus(); const x = { titulo: v, rapida: true, ignorar: E.ignorar, ...alvoNovo() }; for (const k of ['vence', 'lembrete', 'repete']) if (E[k] !== undefined) x[k] = E[k]; if (E.quem && v.includes('@' + E.quem)) { x.quem = E.quem; x.titulo = v.replace('@' + E.quem, '').replace(/\s+/g, ' ').trim() || v; }
  const t = await call('criar', x); if (S.onde.visao === 'planejado' && !t.vence) await call('editar', { id: t.id, vence: C.hoje() }); entrada.value = ''; limparE(); await relerEntrada(); await carregar(); entrada.focus(); });
R('colar', 'Colar como tarefas', 'clipboard_paste', async texto => {
  const ls = (typeof texto === 'string' ? texto : await navigator.clipboard.readText()).split(/\r?\n/).map(x => x.replace(/^\s*(?:[-*•]|\d+[.)])\s+(?:\[[ xX]?\]\s*)?/, '').trim()).filter(Boolean).slice(0, 200); if (!ls.length) return toast('Nada para colar');
  if (ls.length > 1 && !await C.confirm(`Criar ${ls.length} tarefas, uma por linha?`)) return; for (const titulo of S.cfg.nova_fim ? ls : ls.toReversed()) await call('criar', { titulo: titulo.slice(0, 500), ...alvoNovo() }); if (add.hidden) S.onde = { lista: 'tarefas' }; await carregar(); toast(ls.length > 1 ? `${ls.length} tarefas criadas` : 'Tarefa criada'); });
document.addEventListener('paste', e => { if (C.digitando() || $('dialog[open]')) return; const t = e.clipboardData.getData('text/plain'); if (t.trim()) { e.preventDefault(); C.run('colar', t); } });

// ---------- tarefas ----------
const depoisDeConcluir = async (f, r) => { if (f) sino(); await carregar(); if (r.proximas?.length) toast('Próxima em ' + C.fmt(r.proximas[0].vence)); };
R('concluir', 'Concluir', 'checkmark_circle', async i => { const f = !T(i).feita; await depoisDeConcluir(f, await call('concluir', { id: i, feita: f })); });
R('importante', 'Importante', 'star', async i => { await call('editar', { id: i, importante: !T(i).importante }); await carregar(); });
const todos = f => [...S.sel].every(i => f(T(i)));
P('s_concluir', 'Concluir ou reabrir', 'checkmark_circle', async () => { const f = !todos(t => t.feita); await depoisDeConcluir(f, await call('concluir', { ids: [...S.sel], feita: f })); });
P('s_estrela', 'Importante', 'star', () => ed({ importante: !todos(t => t.importante) })); P('s_meudia', 'Meu Dia', 'weather_sunny', () => ed({ meu_dia: !todos(t => t.meu_dia === C.hoje()) }));
P('s_hoje', 'Vence hoje', 'calendar_today', () => ed({ vence: C.hoje() })); P('s_amanha', 'Vence amanhã', 'calendar_arrow_right', () => ed({ vence: C.mais(C.hoje(), 1) })); P('s_sem_data', 'Sem vencimento', 'calendar_cancel', () => ed({ vence: null }));
const qualLista = t => dialog({ title: t, fields: [{ name: 'lista', label: 'Lista', options: S.info.listas.map(l => ({ value: l.id, label: l.nome })) }] });
P('s_mover', 'Mover para…', 'folder_arrow_right', async () => { const r = await qualLista('Mover tarefas'); if (r) await ed(r); }); P('s_copiar', 'Copiar para…', 'copy', async () => { const r = await qualLista('Copiar tarefas'); if (r) { await call('duplicar', { ids: [...S.sel], ...r }); await carregar(); toast('Copiado'); } });
P('s_nova_lista', 'Criar lista com estas tarefas', 'task_list_add', async () => { const t = T([...S.sel][0]), l = await call('lista_gravar', { nome: S.sel.size === 1 ? t.titulo : 'Nova lista', cor: C.cores[S.info.listas.length % C.cores.length] }); await call('editar', { ids: [...S.sel], lista: l.id }); await ir({ lista: l.id }); });
P('s_copiar_texto', 'Copiar o texto', 'clipboard', async () => { await navigator.clipboard.writeText([...S.sel].map(i => T(i).titulo).join('\n')); toast('Texto copiado'); });
P('s_excluir', 'Excluir', 'delete', async () => { const n = S.sel.size; if (S.cfg.confirmar && !await C.confirm(n === 1 ? `Excluir "${T([...S.sel][0]).titulo}"? Ela fica na lixeira por 60 dias.` : `Excluir ${n} tarefas? Elas ficam na lixeira por 60 dias.`)) return; await call('excluir', { ids: [...S.sel] }); S.sel.clear(); await carregar(); toast(n === 1 ? 'Tarefa na lixeira' : `${n} tarefas na lixeira`); });
R('fechar_det', 'Fechar', 'dismiss', () => { S.sug = false; S.sel.clear(); marcarSel(); });
R('etapa_feita', 'Concluir etapa', 'checkmark', async ({ t, e }) => { await call('etapa_gravar', { tarefa: t.id, id: e.id, feita: !e.feita }); await carregar(); }); R('etapa_excluir', 'Excluir etapa', 'dismiss', async ({ t, e }) => { if (S.cfg.confirmar && !await C.confirm(`Excluir a etapa "${e.titulo}"?`)) return; await call('etapa_excluir', { tarefa: t.id, id: e.id }); await carregar(); }); R('etapa_promover', 'Promover a tarefa', 'arrow_up', async ({ t, e }) => { await call('etapa_promover', { tarefa: t.id, id: e.id }); await carregar(); });
R('dia_semana', 'Dia da semana', null, i => { const r = um().repete, d = new Set(r.dias ?? []); d.has(i) ? d.delete(i) : d.add(i); return ed({ repete: { ...r, dias: [...d].sort() } }); });
const pop = (id, itens) => { const [x, y] = C.abaixo(id); C.menu(x, y, itens); }, set = k => v => C.tentar(() => ed({ [k]: v }));
R('d_prazo', 'Datas prontas', 'chevron_down', () => pop('d_prazo', itensPrazo(set('vence'), um()?.vence)), { enabled: () => !!um() }); R('d_lembrete', 'Lembretes prontos', 'chevron_down', () => pop('d_lembrete', itensLembrete(set('lembrete'), um()?.lembrete)), { enabled: () => !!um() });
P('anexar', 'Anexar arquivo', 'attach', async () => { const t = um(); if (!t) throw new Error('escolha uma tarefa só'); for (const f of await C.escolher('', true)) await call('anexar', { id: t.id, anexo: await C.enviar(f), nome: f.name }); await carregar(); });
R('baixar_anexo', 'Baixar anexo', 'arrow_download', async a => { const x = el('a', { href: await C.urlAnexo(a.id), download: a.nome }); document.body.append(x); x.click(); x.remove(); }); R('tirar_anexo', 'Remover anexo', 'dismiss', async ({ t, a }) => { await call('anexar', { id: t.id, anexo: a.id, remover: true }); await carregar(); });

// ---------- categorias (as mesmas da Agenda) ----------
const poeCat = n => { const e = um()?.etiquetas ?? []; return ed({ etiquetas: e.includes(n) ? e.filter(x => x !== n) : [...e, n] }); };
R('cat_tirar', 'Tirar categoria', 'dismiss', poeCat, { enabled: () => !!um() }); R('cat_por', 'Pôr ou tirar categoria', 'tag', poeCat, { enabled: () => !!um() });
R('cat_nova', 'Nova categoria…', 'add', async () => { const r = await dialog({ title: 'Nova categoria', ok: 'Criar', fields: [{ name: 'nome', label: 'Nome', required: true }, { name: 'cor', label: 'Cor', type: 'color', value: C.cores[S.cats.length % C.cores.length] }] }); if (r?.nome.trim()) { await call('categoria_criar', { nome: r.nome.trim(), cor: r.cor }); await poeCat(r.nome.trim()); } }, { enabled: () => !!um() });
R('cat_escolher', 'Escolher categorias', 'add', () => { const e = um().etiquetas, nomes = [...new Set([...S.cats.map(c => c.nome), ...S.info.etiquetas])]; pop('cat_escolher', [...nomes.map(n => ({ id: 'cat_por', arg: n, rotulo: n, cor: S.cats.find(c => c.nome === n)?.cor, marcado: e.includes(n) })), '-', 'cat_nova']); }, { enabled: () => !!um() });

// ---------- anotação ----------
comandosNota(() => !!um());

// ---------- sugestões ----------
R('sugestoes', 'Sugestões', 'lightbulb', async () => { S.sug = !S.sug; if (S.sug) S.sugs = await call('sugestoes'); desenharDet(); C.refresh(); }, { checked: () => S.sug }); R('por_meudia', 'Pôr no Meu Dia', 'add', async i => { await call('editar', { id: i, meu_dia: true }); S.sugs = await call('sugestoes'); await carregar(); });

// ---------- listas e grupos ----------
const dlgLista = (t, l) => dialog({ title: t, fields: [{ name: 'nome', label: 'Nome', value: l.nome }, { name: 'simbolo', label: 'Emoji (opcional)', value: l.simbolo }, { name: 'cor', label: 'Cor', type: 'color', value: l.cor }, { name: 'grupo', label: 'Grupo (opcional)', value: l.grupo }] });
R('nova_lista', 'Nova lista', 'add_square_multiple', async g => { const r = await dlgLista('Nova lista', { nome: '', simbolo: '', cor: C.cores[S.info.listas.length % C.cores.length], grupo: typeof g === 'string' ? g : '' }); if (r) { limpaBusca(); await ir({ lista: (await call('lista_gravar', r)).id }); } });
L('lista_editar', 'Editar lista', 'rename', async i => { const l = Li(i), r = await dlgLista('Lista', l); if (r) { await call('lista_gravar', { id: l.id, ...r }); await carregar(); } }); L('lista_duplicar', 'Duplicar lista', 'copy', async i => ir({ lista: (await call('lista_duplicar', { id: Li(i).id })).id }));
L('lista_excluir', 'Excluir lista', 'delete', async i => { const l = Li(i); if (S.cfg.confirmar && !await C.confirm(`Excluir a lista "${l.nome}" e as tarefas dela? Tudo fica na lixeira por 60 dias.`)) return; await call('lista_excluir', { id: l.id }); if (S.onde.lista === l.id) await ir({ visao: 'meudia' }); else await carregar(); toast('Lista na lixeira'); });
R('lista_grupo', 'Mover para o grupo', 'folder', async ([id, grupo]) => { await call('lista_gravar', { id, grupo }); await carregar(); });
R('novo_grupo', 'Novo grupo', 'folder_add', async () => { const n = await C.pedir('Novo grupo de listas', 'Nome do grupo', '', 'Criar'); if (n) { await call('grupo_gravar', { nome: n }); await carregar(); } });
R('grupo_renomear', 'Renomear grupo', 'rename', async g => { const n = await C.pedir('Renomear grupo', 'Nome do grupo', g, 'Renomear'); if (n && n !== g) { await call('grupo_gravar', { nome: g, novo: n }); if (S.cfg.recolhidos.includes('g:' + g)) await cfg({ recolhidos: S.cfg.recolhidos.map(k => k === 'g:' + g ? 'g:' + n : k) }); await carregar(); } });
R('grupo_desfazer', 'Desagrupar listas', 'folder_open', async g => { await call('grupo_excluir', { nome: g }); await carregar(); }); R('grupo_menu', 'Opções do grupo', 'more_horizontal', g => { const r = $(`[data-grupo="${CSS.escape(g)}"]`).getBoundingClientRect(); C.menu(r.right - 40, r.bottom, menuGrupo(g)); });

// ---------- ordem, grade e tema: na lista ficam nela; na visão, nas opções ----------
const mudaOnde = async m => { if (S.onde.lista) await call('lista_gravar', { id: S.onde.lista, ...m }); else await cfg({ temas: { ...S.cfg.temas, [S.onde.visao]: { ...S.cfg.temas[S.onde.visao], ...m } } }); await carregar(); }, tem = () => !!lista() || ['meudia', 'importante', 'todas', 'concluidas'].includes(S.onde.visao);
R('ordenar', 'Ordenar', 'arrow_sort', () => pop('ordenar', [...ORD.map(([k, n, i]) => ({ id: 'ordenar_por', arg: k, rotulo: n, icone: i })), '-', { id: 'ordem_tirar', rotulo: 'Ordem manual' }]), { enabled: tem });
R('ordenar_por', 'Ordenar por', 'arrow_sort', k => { const o = ordem(); return mudaOnde({ ordem: k, inverso: o.ordem === k ? !o.inverso : false }); }, { enabled: tem }); R('ordem_inverter', 'Inverter a ordem', 'arrow_sort', () => mudaOnde({ inverso: !ordem().inverso }), { enabled: tem }); R('ordem_tirar', 'Tirar a ordenação', 'dismiss', () => mudaOnde({ ordem: 'manual', inverso: false }), { enabled: tem });
R('grade', 'Ver em grade', 'table', () => mudaOnde({ vista: ordem().vista === 'grade' ? 'lista' : 'grade' }), { enabled: tem, checked: () => ordem().vista === 'grade' });
const temTema = () => !!lista() || !!VIS[S.onde.visao] && !['planos', 'sinalizados'].includes(S.onde.visao);
R('tema_cor', 'Cor da lista', 'color', cor => mudaOnde({ cor }), { enabled: temTema }); R('tema_cena', 'Fundo da lista', 'image', fundo => mudaOnde({ fundo }), { enabled: temTema });
R('tema_imagem', 'Imagem do computador…', 'image_add', async () => { const [f] = await C.escolher('image/*'); if (f) await mudaOnde({ fundo: await C.enviar(f) }); }, { enabled: temTema });
R('tema_lista', 'Tema da lista', 'paint_brush', () => { const t = tema(), [x, y] = C.abaixo('tema_lista'); C.balao(x, y, el('b', {}, 'Cor'), C.paleta('tema_cor', t.cor), el('b', {}, 'Fundo'), el('div', { class: 'cenas' }, ...['Mar ao amanhecer', 'Pôr do sol', 'Mata', 'Noite roxa', 'Colinas', 'Faixas', 'Estrelas', 'Pedra'].map((n, i) => acao('tema_cena', 'cena' + (i + 1), { rotulo: '', icone: null, cls: 'cena' + (i + 1), title: n, 'aria-pressed': t.fundo === 'cena' + (i + 1) }))), el('div', { class: 'linha', style: 'margin-top:8px' }, acao('tema_imagem'), acao('tema_cena', '', { rotulo: 'Sem fundo', icone: 'dismiss' }))); }, { enabled: temTema });

// ---------- Agenda e Planos ----------
R('sinal_concluir', 'Concluir mensagem sinalizada', 'checkmark', async id => { await call('sinalizado_concluir', { id }); sino(); await carregar(); }); R('cartao_concluir', 'Concluir cartão do Planos', 'checkmark', async id => { const f = S.cartoes.find(x => x.id === id).progresso !== 'feito'; await call('atribuida_editar', { id, feita: f }); if (f) sino(); await carregar(); });
R('cartao_prazo', 'Mudar o prazo do cartão', 'calendar', id => { const r = $(`[data-k="${CSS.escape(id)}"] [data-cmd=cartao_prazo]`).getBoundingClientRect(); C.menu(r.left, r.bottom, itensPrazo(v => C.tentar(async () => { await call('atribuida_editar', { id, vence: v }); await carregar(); }), S.cartoes.find(x => x.id === id)?.vence)); });
R('abrir_agenda', 'Abrir a Agenda', 'open', () => C.novaJanela({ app: 'agenda' })); R('abrir_planos', 'Abrir o Planos', 'open', () => C.novaJanela({ app: 'planos' }));

// ---------- lixeira ----------
R('lixo_voltar', 'Restaurar', 'arrow_undo', async id => { const r = await call('lixeira_restaurar', { id }); await carregar(); toast('Voltou para ' + (S.info.listas.find(l => l.id === r.lista)?.nome ?? 'as listas')); });
R('lixo_apagar', 'Apagar de vez', 'delete_dismiss', async id => { if (!await C.confirm('Apagar de vez? Não fica na lixeira.')) return; await call('lixeira_esvaziar', { id }); await carregar(); }); R('lixo_esvaziar', 'Esvaziar a lixeira', 'delete_dismiss', async () => { if (!await C.confirm(`Apagar de vez os ${S.lixo.length} itens da lixeira?`)) return; await call('lixeira_esvaziar'); await carregar(); });

// ---------- arquivo ----------
R('importar', 'Importar', 'arrow_import', async () => { let n = 0; for (const f of await C.escolher('.csv,.txt,.md', true)) n += (await call('importar', { nome: f.name, base64: await C.paraB64(f), lista: S.onde.lista ?? 'tarefas' })).importadas; if (n) { await carregar(); toast(`${n} tarefa(s) importada(s)`); } });
R('exportar', 'Exportar', 'arrow_export', async () => { const r = await dialog({ title: 'Exportar', ok: 'Exportar', fields: [{ name: 'o', label: 'O quê', value: S.onde.lista ? 'l' : 't', options: [...(S.onde.lista ? [{ value: 'l', label: lista().nome }] : []), { value: 't', label: 'Todas as listas' }] }, { name: 'formato', label: 'Formato', options: [{ value: 'csv', label: 'Planilha (.csv)' }, { value: 'md', label: 'Markdown (.md)' }, { value: 'ics', label: 'Calendário (.ics)' }] }] }); if (r) C.baixar(await call('exportar', { formato: r.formato, ...(r.o === 'l' ? { lista: S.onde.lista } : {}) })); });
R('imprimir', 'Imprimir', 'print', async i => {
  const l = typeof i === 'string' ? Li(i) : lista(), ts = typeof i === 'string' ? await call('listar', { lista: i }) : S.tars, titulo = l?.nome ?? VIS[S.onde.visao]?.[0] ?? 'Tarefas';
  const montar = o => { const linha = t => el('div', { 'data-junto': 1, style: 'margin:0 0 7px;break-inside:avoid' }, el('div', {}, el('span', { style: 'display:inline-block;width:1.6em' }, t.feita ? '☑' : '☐'), el('span', { style: t.feita ? 'text-decoration:line-through' : null }, t.titulo), t.importante ? ' ★' : '', t.vence ? el('span', { style: 'color:#555' }, ' · ' + C.fmt(t.vence, { day: '2-digit', month: '2-digit', year: 'numeric' })) : ''), ...(o.etapas ? t.etapas.map(e => el('div', { class: 'imp-etapa', style: 'margin-left:2.4em' }, (e.feita ? '☑ ' : '☐ ') + e.titulo)) : []), o.notas && t.nota ? el('div', { class: 'imp-nota', style: 'margin-left:1.6em;color:#444;white-space:pre-wrap' }, t.nota) : null); const v = ts.filter(t => o.feitas || !t.feita); return [el('h1', {}, titulo), ...(v.length ? v.map(linha) : [el('p', {}, 'Nenhuma tarefa.')])]; };
  await C.imprimir({ titulo, padrao: { etapas: true, notas: true, feitas: true }, estilos: [{ id: 'lista', nome: 'Lista', montar, campos: (o, faz, { chk }) => [chk('etapas', 'Imprimir as etapas'), chk('notas', 'Imprimir as anotações'), chk('feitas', 'Imprimir as concluídas')] }] }); });

// ---------- opções ----------
R('opcoes', 'Opções', 'settings', async () => {
  const chk = (k, t) => C.marcar(S.cfg[k], async v => { await cfg({ [k]: v }); S.desenhar(); relerEntrada(); }, t), av = await call('avisar_fechado').catch(() => ({ ligado: false }));
  await dialog({ title: 'Opções do Tarefas', cancel: null, ok: 'Fechar', body: el('div', { class: 'opt' }, el('h3', {}, 'Geral'), chk('nova_fim', 'Pôr a tarefa nova no fim da lista'), chk('estrela_topo', 'Subir para o topo a tarefa com estrela'), chk('som', 'Tocar um som ao concluir'), chk('confirmar', 'Confirmar antes de excluir'), chk('menus', 'Mostrar menus com o botão direito'), chk('agrupar', 'Agrupar por lista em Todas e Concluídas'),
    el('h3', {}, 'Datas escritas no título'), chk('entender', 'Reconhecer data, hora e repetição ao digitar'), chk('manter_data', 'Manter no título o texto reconhecido'),
    el('h3', {}, 'Listas prontas'), ...Object.entries(VIS).filter(([k]) => k !== 'meudia').map(([k, v]) => C.marcar(!S.cfg.fora.includes(k), async m => { await cfg({ fora: m ? S.cfg.fora.filter(x => x !== k) : [...S.cfg.fora, k] }); if (!m && S.onde.visao === k) S.onde = { visao: 'meudia' }; await carregar(); }, v[0])),
    C.rotulado('Seu nome no Planos (vazio mostra todos os cartões com responsável)', C.campo(S.cfg.eu, async v => { await cfg({ eu: v.trim() }); await carregar(); }, { 'aria-label': 'Seu nome no Planos' })),
    el('h3', {}, 'Windows'), C.rotulado('Número no ícone da barra de tarefas', C.escolha(S.cfg.emblema, [['hoje', 'Para hoje e atrasadas'], ['todas', 'Todas em aberto'], ['nenhum', 'Não mostrar']], async v => { await cfg({ emblema: v }); await call('emblema'); }, { 'aria-label': 'Número no ícone' })),
    C.marcar(av.ligado, v => call('avisar_fechado', { ligar: v }), 'Avisar no Windows na hora do lembrete, mesmo com o app fechado'), el('p', { class: 'fg2' }, 'O aviso é o mesmo da Agenda. Ligado, um programa pequeno começa junto com o Windows.'), el('div', { class: 'linha' }, acao('fixar', 'area', { rotulo: 'Atalho na área de trabalho' }), acao('fixar', 'iniciar', { rotulo: 'Atalho no menu Iniciar' })), el('p', { class: 'fg2' }, 'Para fixar na barra, clique com o botão direito no atalho e escolha "Fixar na barra de tarefas". O tema claro ou escuro fica em Preferências.')) }); });
R('fixar', 'Criar atalho no Windows', 'pin', async onde => { await call('atalho', { onde }); toast(onde === 'area' ? 'Atalho na área de trabalho' : 'Atalho no menu Iniciar'); }, { solto: true });

// ---------- IA local ----------
R('ia_etapas', 'Dividir em etapas com IA', 'sparkle', async () => { await C.pensando(() => call('ia', { acao: 'etapas', id: um().id })); await carregar(); }, { solto: true, enabled: () => !!um() });
R('ia_dia', 'Planejar o dia com IA', 'sparkle', async () => { const r = await C.pensando(() => call('ia', { acao: 'dia' })); await dialog({ title: 'Ordem sugerida', cancel: null, ok: 'Fechar', body: C.textoIA(r.texto) }); }, { solto: true, enabled: () => !!S.info.visoes.meudia });

// ---------- lembretes ----------
const avisos = el('div', { class: 'aviso', hidden: true, role: 'alert' });
const lembrar = async () => { const [l] = await call('lembretes').catch(() => []); avisos.hidden = !l; const k = l && l.id + l.lembrete; if (l && avisos.dataset.id !== k) { avisos.dataset.id = k; avisos.replaceChildren(el('div', { class: 'linha' }, icon('alert'), el('b', {}, l.titulo)), el('p', { class: 'fg2' }, 'Lembrete das ' + new Date(l.lembrete).toLocaleString('pt-BR', { dateStyle: 'short', timeStyle: 'short' })), el('div', { class: 'linha' }, acao('lem_concluir', l.id), acao('lem_adiar', l.id), acao('lem_dispensar', l.id))); } };
const lem = (id, t, i, f) => R(id, t, i, async a => { await f(a); await carregar(); await lembrar(); }); lem('lem_concluir', 'Concluir', 'checkmark', i => call('concluir', { id: i })); lem('lem_adiar', 'Adiar 10 min', 'snooze', i => call('lembrete_resolver', { id: i, adiar: 10 })); lem('lem_dispensar', 'Dispensar', 'dismiss', i => call('lembrete_resolver', { id: i }));

// ---------- atalhos ----------
const Y = (k, id, grupo = 'Tarefas', o = {}) => C.atalho(k, id, { em: 'tudo', grupo, ...o });
Y(['ctrl+n', 'ctrl+alt+n'], 'nova_tarefa'); Y('ctrl+l', 'nova_lista', 'Listas'); Y('ctrl+t', 's_meudia'); Y('ctrl+d', 's_concluir'); Y('ctrl+f', 'buscar', 'Listas'); Y('ctrl+1', 'compacta', 'Listas'); Y('ctrl+p', 'imprimir', 'Listas'); C.atalho('delete', 's_excluir', { grupo: 'Tarefas' }); C.atalho('escape', 'fechar_det', { grupo: 'Tarefas', quando: () => !det.hidden }); C.atalho('ctrl+c', 's_copiar_texto', { grupo: 'Tarefas', quando: () => getSelection().isCollapsed });
corpo.addEventListener('keydown', e => { if (!['ArrowDown', 'ArrowUp'].includes(e.key)) return; const l = C.$$('.meio [data-id]').map(x => x.dataset.id), n = l.indexOf([...S.sel].at(-1)), i = l[Math.max(0, Math.min(l.length - 1, n + (e.key === 'ArrowDown' ? 1 : -1)))]; if (i) { e.preventDefault(); if (!e.shiftKey) S.sel.clear(); S.sel.add(i); marcarSel(); $(`.meio [data-id="${CSS.escape(i)}"]`)?.scrollIntoView({ block: 'nearest' }); corpo.focus(); } });

const app = C.shell({ content: el('div', { style: 'display:flex;flex:1;min-width:0' }, nav, meio, det), tabs: [
  { label: 'Tarefas', groups: [{ label: 'Histórico', items: ['desfazer', 'refazer'] }, { label: 'Criar', items: ['nova_tarefa', 'colar'] }, { label: 'Seleção (Ctrl+clique soma)', items: ['s_concluir', 's_estrela', 's_meudia', 's_hoje', 's_amanha', 's_sem_data', 's_mover', 's_copiar', 's_nova_lista', 's_copiar_texto'] }, { label: 'Excluir', items: ['s_excluir'] }] },
  { label: 'Lista', groups: [{ label: 'Criar', items: ['nova_lista', 'novo_grupo'] }, { label: 'Lista atual', items: ['lista_editar', 'lista_duplicar', 'lista_excluir'] }, { label: 'Exibir', items: ['ordenar', 'grade', 'tema_lista', 'ver_feitas', 'buscar', 'compacta'] }] },
  { label: 'Arquivo', groups: [{ label: 'Trocar arquivos', items: ['importar', 'exportar', 'imprimir'] }, { label: 'App', items: ['opcoes', 'lixeira'] }] }],
  ajuda: [['Escrever a data no título', 'Digite "pagar luz amanhã 15h toda semana". O que foi entendido fica marcado. Backspace logo depois da marca deixa como texto comum.'], ['Dividir com alguém', 'Numa lista compartilhada, digite @ e escolha a pessoa. Ela vê a tarefa em "Atribuídas a mim".'], ['Meu Dia', 'Começa vazio todo dia. O que sobrou de ontem aparece em Sugestões.'], ['Categorias', 'São as mesmas da Agenda: criar aqui cria lá.'], ['Recuperar o que excluiu', 'A Lixeira guarda tarefas e listas por 60 dias.']] });
comApp(app); document.body.append(avisos); C.leituras('listas', 'listar', 'lembretes', 'sugestoes', 'exportar', 'anexo_ler', 'reconhecer', 'categorias', 'sinalizados', 'atribuidas', 'lixeira', 'emblema'); C.sincronizar(async () => { await carregar(); await lembrar(); }, () => document.activeElement?.classList.contains('nota'));
await C.lerPrefs(); lerCfg(); window.__tar = S;
const doHash = async () => { const i = new URLSearchParams(location.hash.slice(1)).get('t'); if (!i) return false; const t = (await call('listar')).find(x => x.id === i); if (!t) return false; await ir({ lista: t.lista }); S.sel = new Set([i]); marcarSel(); return true; };
if (!await doHash()) await carregar(); await lembrar(); addEventListener('hashchange', () => C.tentar(doHash));
// Vira o dia com o app aberto: Meu Dia, prazos e sugestões mudam sozinhos.
let dia = C.hoje(); setInterval(() => { lembrar(); if (dia !== C.hoje()) { dia = C.hoje(); C.tentar(carregar); } }, 15000); let sumiu = 0; document.addEventListener('visibilitychange', () => { if (document.hidden) sumiu = Date.now(); else if (Date.now() - sumiu > 5000) C.tentar(carregar); });
import * as EQ from './equipe.js'; EQ.equipe({ atual: () => { const l = S.info.listas.find(l => l.id === S.onde.lista); return l && l.id !== 'tarefas' ? { tab: 'listas', id: l.id, titulo: l.nome } : null; }, abrir: a => C.direto('abrir_lista', a.id), sinc: ['ctrl+r'] });
