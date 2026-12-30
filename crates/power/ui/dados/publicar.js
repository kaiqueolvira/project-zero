// Rascunhos de exibições e formulários, publicação, dependências e pesquisa avançada a partir de qualquer tela.
import * as so from '/shared/so.js';
import { el, call, button, cmd, form, toast, pl } from './pw.js';

const TELA = matchMedia('(max-width: 700px)');
/** Como a tabela se comporta em tela pequena. */
export const noCelular = t => TELA.matches ? t?.celular || '' : '';
/** O formulário inteiro travado, para tabelas que no celular só se consultam. */
export const travado = fm => ({ ...fm, cabecalho_fixo: true, abas: fm.abas.map(a => ({ ...a, secoes: a.secoes.map(s => ({ ...s, campos: s.campos.map(c => ({ ...c, somente_leitura: true })) })) })) });
/** Junta as tabelas pela área de cada uma, na ordem em que as áreas aparecem; sem áreas, um grupo só. */
export const porArea = l => { const as = [...new Set(l.map(t => t.area || ''))]; if (as.length === 1 && !as[0]) return [['', l]]; as.sort((a, b) => !a - !b || a.localeCompare(b)); return as.map(a => [a || 'Outras', l.filter(t => (t.area || '') === a)]); };

export function publicarUI({ S, T, carregar, desenhar, abrirT, sairOk, editaX, com, cartao, temT, abreForm, atual }) {
  const lista = t => (S.d?.rascunhos ?? []).filter(r => !t || r.tipo === t), item = () => lista().find(r => r.id === S.item);
  const conta = r => { const n = r.publicados.length; if (n) toast(`${pl(n, 'rascunho')} no ar`); if (r.falhas.length) toast(r.falhas.map(f => `${f.nome}: ${f.erro}`).join(' · '), 'error'); else if (!n) toast('Nenhum rascunho para publicar'); };
  cmd('rascunho_publicar', 'Publicar rascunho', 'arrow_upload', async () => { const r = item(); conta(await call('publicar', { tabela: S.t, id: r.id })); S.ed = null; await carregar(); });
  cmd('rascunho_descartar', 'Descartar rascunho', 'delete_dismiss', async () => { const r = item(); if (!await so.confirm(`Descartar o rascunho “${r.nome}”? A versão que está no ar não muda.`)) return; await T('rascunho_descartar', { id: r.id }); S.ed = null; await carregar(); });
  cmd('rascunho_editar', 'Alterar rascunho', 'edit', async () => { const r = item(); if (r.tipo === 'exibicao') return editaX(r.novo ? null : S.d.exibicoes.find(e => e.id === r.id), r.item, r); if (!await sairOk()) return; abreForm(r); desenhar(); });
  cmd('publicar_tudo', 'Publicar todos os rascunhos', 'arrow_upload', async () => { if (!await sairOk()) return; S.ed = null; conta(await call('publicar', {})); await carregar(); }, { enabled: () => S.ts.some(t => t.rascunhos) });

  const deps = async (titulo, a) => {
    const r = await call('dependencias', a), nome = n => S.ts.find(t => t.nome === n)?.plural ?? '';
    await form({ titulo, larga: true, soOk: true, ok: 'Fechar', corpo: el('div', { 'data-dep': '' }, el('p', {}, r.itens.length ? r.impedem ? `${pl(r.impedem, 'item')} ${r.impedem === 1 ? 'impede' : 'impedem'} a exclusão até ser${r.impedem === 1 ? '' : 'em'} resolvido${r.impedem === 1 ? '' : 's'}.` : 'Nada impede a exclusão, mas estes itens deixam de mostrar o que for excluído.' : 'Nada depende disto.'),
      r.itens.length ? el('div', { class: 'rola' }, el('table', { class: 'grade' }, el('thead', {}, el('tr', {}, ['O que é', 'Nome', 'Onde', 'Impede excluir'].map(x => el('th', {}, x)))), el('tbody', {}, r.itens.map(i => el('tr', {}, el('td', {}, i.tipo), el('td', {}, i.nome || '(sem nome)'), el('td', {}, nome(i.tabela)), el('td', {}, i.impede ? 'Sim' : 'Não')))))) : null) });
  };
  cmd('coluna_dependencias', 'Ver dependências', 'branch_fork', () => { const c = S.d.colunas.find(c => c.nome === S.col); return deps(`Quem usa a coluna ${c.rotulo}`, { tabela: S.t, coluna: c.nome }); }, { enabled: () => temT() && (S.v === 'colunas' || !!S.col) });
  cmd('tabela_dependencias', 'Dependências da tabela', 'branch_fork', () => { const n = S.t ?? S.item; return deps(`Quem usa ${S.ts.find(t => t.nome === n)?.plural}`, { tabela: n }); }, { enabled: () => !!(S.t || S.item) });
  cmd('localizar', 'Localização avançada', 'book_search', async () => { if (!await sairOk()) return; const r = await form({ titulo: 'Localização avançada', ok: 'Continuar', campos: [{ nome: 't', rotulo: 'Procurar em', tipo: 'opcao', opcoes: S.ts.map(t => ({ value: t.nome, label: t.plural })), valor: S.t ?? S.ts[0].nome }] }); if (!r) return; await abrirT(r.t); const v = S.d.vistas?.find(x => x.uso === 'avancada'); if (v?.colunas.length) { S.g.cs = v.colunas.map(nome => ({ nome })); S.ordem = v.ordem?.length ? v.ordem : null; await atual(); } await so.run('filtrar'); }, { enabled: () => S.ts.length > 0 });

  /** Parte da tela de exibições ou de formulários com o que ainda não está no ar. */
  const secao = tipo => { const l = lista(tipo); return l.length ? el('div', { class: 'rascunhos', 'data-rascunhos': tipo }, el('h3', {}, 'Rascunhos'), l.map(r => cartao(r.nome, `${r.novo ? 'Ainda não existe para quem usa.' : 'Muda uma versão que já está no ar.'} Guardado em ${new Date(r.quando).toLocaleString('pt-BR', { dateStyle: 'short', timeStyle: 'short' })}.`, com('rascunho_editar', r.id), com('rascunho_publicar', r.id), com('rascunho_descartar', r.id)))) : null; };
  return { secao, botao: () => S.ts.some(t => t.rascunhos) ? button('publicar_tudo') : null, conta };
}
