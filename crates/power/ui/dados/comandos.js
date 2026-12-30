// Comandos próprios da barra: desenhar, ordenar, esconder os prontos e rodar sobre o que está escolhido.
import * as so from '/shared/so.js';
import { button, call, cmd, el, form, icon, toast } from './pw.js';
const op = l => l.map(([value, label]) => ({ value, label }));
const ICONES = ['flash', 'checkmark', 'send', 'mail', 'call', 'calendar', 'money', 'cart', 'star', 'flag', 'warning', 'document', 'print', 'lock_closed', 'person', 'link', 'arrow_up', 'arrow_down', 'edit', 'delete'];
const MOSTRAR = [['sempre', 'Sempre'], ['um', 'Com um registro escolhido'], ['varios', 'Com um ou mais registros escolhidos'], ['formula', 'Quando uma fórmula der verdadeiro']], ONDE = [['lista', 'Na lista'], ['registro', 'No registro aberto']];
/** Botões prontos que a tabela pode esconder. */
const PRONTOS = ['filtrar', 'ia_filtro', 'ia_grafico', 'exib_procurar', 'ver_como', 'registro_novo', 'reg_salvar_novo', 'reg_salvar_fechar', 'ia_preencher', 'reg_ativar', 'reg_excluir', 'reg_historico'];
const NOMES = ['NotificationType.Success', 'NotificationType.Error', 'Self.Selected.Item', 'Self.Selected.AllItems', 'Notify', 'Confirm', 'Navigate', 'Patch', 'Remove', 'Defaults'];

export function comandosUI({ S, T, carregar, desenhar, temT, com, irReg, abrirT, salvar, sairOk, sugerir }) {
  const todos = () => S.d?.comandos ?? [], escolhidos = () => S.reg ? (S.reg.id ? [S.reg.id] : []) : [...S.sel];
  const edita = async x => {
    const ics = [...new Set([...(x?.icone ? [x.icone] : []), ...ICONES])], r = await form({ titulo: x ? 'Comando: ' + x.nome : 'Novo comando', larga: true, ok: 'Salvar', campos: [
      { nome: 'nome', rotulo: 'Nome no botão', obrigatorio: true, valor: x?.nome }, { nome: 'dica', rotulo: 'Dica ao passar o mouse', valor: x?.dica },
      { nome: 'icone', rotulo: 'Ícone', valor: x?.icone ?? 'flash', cria: v => { let k = x?.icone ?? 'flash'; const no = el('div', { class: 'cmd-ics', role: 'radiogroup', 'aria-label': 'Ícone' }), p = () => no.replaceChildren(...ics.map(i => el('button', { type: 'button', class: 'btn ib', role: 'radio', 'aria-checked': String(i === k), 'data-ic': i, title: i.replaceAll('_', ' '), onclick: () => { k = i; p(); } }, icon(i)))); p(); return { no, ler: () => k }; } },
      { nome: 'onde', rotulo: 'Aparece', tipo: 'multi', opcoes: op(ONDE), valor: x?.onde ?? ['lista', 'registro'] }, { nome: 'mostrar', rotulo: 'Mostrar', tipo: 'opcao', opcoes: op(MOSTRAR), valor: x?.mostrar ?? 'varios' },
      { nome: 'visivel', rotulo: 'Fórmula para aparecer', valor: x?.visivel, dica: 'Self.Selected.Item.valor > 1000', se: v => v.mostrar === 'formula' },
      { nome: 'formula', rotulo: 'O que faz', tipo: 'formula', linhas: 6, obrigatorio: true, valor: x?.formula, sugerir: (p, a) => [...NOMES.filter(n => n.toLowerCase().startsWith(p.toLowerCase())).map(n => n), ...(sugerir?.(p, a) ?? [])], dica: `Patch(${S.d.plural}, Self.Selected.Item, {${S.d.principal}: "novo valor"}); Notify("Pronto")`, ajuda: 'Self.Selected.Item é o registro escolhido e Self.Selected.AllItems são todos. Patch, Collect e Remove gravam; Notify avisa, Confirm pergunta e Navigate abre um registro, uma tabela ou Defaults(Tabela).' }],
    conferir: v => T('comando_salvar', { comando: { ...(x ? { id: x.id } : {}), ...v } }) }); if (r) await carregar();
  };
  cmd('comando_novo', 'Novo comando', 'add', () => edita(), { enabled: temT });
  const acha = () => todos().find(x => x.id === S.item);
  cmd('comando_editar', 'Alterar comando', 'edit', () => edita(acha()), { enabled: () => temT() && todos().length > 0 });
  cmd('comando_excluir', 'Excluir comando', 'delete', async () => { const x = acha(); if (x && await so.confirm(`Excluir o comando “${x.nome}”?`)) { await T('comando_excluir', { id: x.id }); await carregar(); } }, { enabled: () => temT() && todos().length > 0 });
  const move = n => async () => { const l = todos().map(x => x.id), i = l.indexOf(S.item), j = i + n; if (i < 0 || j < 0 || j >= l.length) return; [l[i], l[j]] = [l[j], l[i]]; await T('comandos_barra', { ordem: l }); await carregar(); };
  cmd('comando_subir', 'Mover para antes', 'arrow_up', move(-1), { enabled: () => temT() && todos().length > 1 }); cmd('comando_descer', 'Mover para depois', 'arrow_down', move(1), { enabled: () => temT() && todos().length > 1 });
  cmd('comandos_prontos', 'Esconder botões prontos', 'eye_off', async () => { const r = await form({ titulo: 'Botões prontos desta tabela', ok: 'Salvar', campos: [{ nome: 'l', rotulo: 'Esconder da barra', tipo: 'multi', opcoes: PRONTOS.filter(i => __so.cmds.has(i)).map(i => ({ value: i, label: __so.cmds.get(i).label })), valor: S.d.comandos_ocultos ?? [] }], conferir: v => T('comandos_barra', { ocultos: v.l }) }); if (r) await carregar(); }, { enabled: temT });
  cmd('tabela_app', 'Criar aplicativo desta tabela', 'apps_add_in', async () => { const r = await form({ titulo: 'Criar aplicativo', ok: 'Criar', campos: [{ nome: 'nome', rotulo: 'Nome', valor: S.d.plural, obrigatorio: true }, { nome: 'tipo', rotulo: 'Tipo', tipo: 'opcao', opcoes: op([['modelo', 'Pronto, com as listas e formulários da tabela'], ['canvas', 'Telas livres, já com lista, detalhe e edição']]), valor: 'modelo' }], conferir: v => T('tabela_app', v) }); if (r) { toast(`Aplicativo “${r.nome}” criado`); so.novaJanela({ app: 'apps', hash: 'abrir=' + encodeURIComponent(r.nome) }); } }, { enabled: temT });

  // ---------- na barra ----------
  const roda = async x => {
    if (S.reg?.f?.sujo()) { const r = await salvar(); if (!r) return; S.reg.id = r._id; }
    const ids = escolhidos(), t = S.t, respostas = []; let r;
    for (;;) { r = await T('comando_rodar', { comando: x.id, ids, respostas }); if (!r.pergunta) break; const p = r.pergunta; respostas.push(!!await form({ titulo: p.titulo || x.nome, ok: p.sim || 'OK', soOk: false, corpo: el('div', {}, p.subtitulo ? el('b', {}, p.subtitulo) : null, el('p', { 'data-pergunta': '' }, p.texto)) })); }
    for (const e of r.efeitos) if (e.tipo === 'aviso') toast(e.texto, { error: 'error', success: 'success' }[e.nivel] ?? 'info');
    const v = r.efeitos.findLast(e => e.tipo !== 'aviso'); if (v) { if (v.tipo === 'tabela') { S.reg = null; return abrirT(v.tabela, 'dados'); } return irReg(v.tabela, v.id ?? null, v.tipo === 'novo' ? {} : undefined); }
    if (S.t !== t) return; if (S.reg?.id) { const id = S.reg.id; return irReg(t, id).catch(async () => { S.reg = null; await carregar(); }); } await carregar();
  };
  let no = null, vez = 0, chave = '';
  const barra = onde => { const l = todos().filter(x => x.onde.includes(onde)); no = l.length ? el('div', { class: 'barra fina cmd-barra', role: 'toolbar', 'aria-label': 'Comandos da tabela' }, l.map(x => el('button', { type: 'button', class: 'btn', 'data-comando': x.nome, 'data-id-comando': x.id, title: x.dica || x.nome, hidden: x.mostrar !== 'sempre', onclick: async e => { const b = e.currentTarget; b.disabled = true; try { await roda(x); } catch (y) { toast(y.message, 'error'); } b.disabled = false; } }, icon(x.icone), x.nome))) : null; if (no) { no.dataset.onde = onde; for (const b of no.children) { const x = l.find(y => y.id === b.dataset.idComando); b.hidden = x.mostrar !== 'sempre'; } chave = ''; queueMicrotask(atualiza); } return no; };
  /** Confere de novo quais aparecem, quando a escolha ou o registro muda. */
  const atualiza = async () => { if (!no?.isConnected) return; const ids = escolhidos(), k = S.t + '|' + ids.join(); if (k === chave) return; chave = k; const eu = ++vez, n = no; const l = await T('comandos_visiveis', { onde: n.dataset.onde, ids: ids.slice(0, 1000) }).catch(() => null); if (eu !== vez || !l) return; for (const b of n.children) { const x = l.find(y => y.id === b.dataset.idComando); b.hidden = !x?.visivel; } n.hidden = [...n.children].every(b => b.hidden); };
  /** Tira da tela os botões prontos que a tabela esconde. */
  const esconde = raiz => { for (const i of S.d?.comandos_ocultos ?? []) raiz.querySelectorAll(`.barra [data-cmd="${CSS.escape(i)}"]`).forEach(b => { b.hidden = true; }); };
  const vista = () => [el('div', { class: 'barra' }, el('h2', {}, S.d.plural + ': comandos'), button('comando_novo', 'primary'), button('comandos_prontos'), button('tabela_app')), el('div', { class: 'vista' }, todos().length ? todos().map(x => { const c = el('div', { class: 'cartao', 'data-cmd-cartao': x.nome }, el('header', {}, icon(x.icone), el('b', {}, x.nome), ['comando_subir', 'comando_descer', 'comando_editar', 'comando_excluir'].map(i => com(i, x.id))), el('p', {}, `${x.onde.map(o => ONDE.find(y => y[0] === o)[1]).join(' e ')}. ${MOSTRAR.find(m => m[0] === x.mostrar)[1]}${x.mostrar === 'formula' ? ': ' + x.visivel : ''}.`), el('pre', { class: 'frases' }, x.formula)); return c; }) : el('p', { class: 'vazio' }, 'Nenhum comando próprio. Um comando é um botão que aparece na lista ou no registro e roda uma fórmula sobre o que está escolhido.'), (S.d.comandos_ocultos ?? []).length ? el('p', { 'data-escondidos': '' }, 'Botões prontos escondidos: ' + S.d.comandos_ocultos.map(i => __so.cmds.get(i)?.label ?? i).join(', ') + '.') : null)];
  return { vista, barra, atualiza, esconde };
}
