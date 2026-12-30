// Tabelas de exemplo no app Dados e atalhos do editor. As ferramentas do app Dados são chamadas pela mesma API local da tela.
export const dados = (page, cmd, args) => page.evaluate(async ([c, a]) => { const r = await fetch('/api/dados/' + c, { method: 'POST', headers: { 'X-SO-Token': window.SO.token }, body: JSON.stringify(a) }); const v = await r.json(); if (!r.ok) throw new Error(v.error); return v; }, [cmd, args]);
export async function tabelas(t) {
  const { page } = t, D = (c, a) => dados(page, c, a);
  await D('tabela_salvar', { rotulo: 'Cliente', plural: 'Clientes', colunas: [{ rotulo: 'Cidade', tipo: 'texto' }, { rotulo: 'Status', tipo: 'escolha', opcoes: [{ rotulo: 'Ativo', cor: '#00b894' }, { rotulo: 'Bloqueado', cor: '#ec4647' }] }, { rotulo: 'Limite', tipo: 'moeda', min: 0 }] });
  await D('tabela_salvar', { rotulo: 'Pedido', plural: 'Pedidos', principal: 'Número', colunas: [{ rotulo: 'Cliente', tipo: 'pesquisa', tabela: 'cliente' }, { rotulo: 'Valor', tipo: 'moeda' }] });
  const c = (await D('salvar_varios', { tabela: 'cliente', registros: [['Ana Lima', 'Recife', 'Ativo', 5000], ['Bruno Sá', 'Olinda', 'Ativo', 1000], ['Carla Dias', 'Recife', 'Bloqueado', 0]].map(([nome, cidade, status, limite]) => ({ valores: { nome, cidade, status, limite } })) })).ids;
  await D('salvar_varios', { tabela: 'pedido', registros: [['P1', c[0], 1000], ['P2', c[0], 500], ['P3', c[1], 250]].map(([numero, cliente, valor]) => ({ valores: { numero, cliente, valor } })) });
  await page.reload(); await page.waitForSelector('.inicio'); return c;
}
export function atalhos(t) {
  const { page } = t; t.def = async (app = 'Teste') => t.mcp.tool('abrir', { app }); t.ctl = async (n, app) => (await t.def(app)).telas.flatMap(x => x.controles).find(c => c.nome === n);
  t.novo = async (nome = 'Teste') => { await t.cmd('novo_canvas'); await t.preenche({ nome }); await t.ok(); await page.waitForSelector('.editor'); };
  t.no = (n, op) => page.locator(`[data-no="${n}"]`).click(op);
  // as provas escrevem fórmulas com ponto; o padrão (idioma de quem edita) é provado em arremate, em contextos próprios
  const ponto = () => { try { if (!localStorage.getItem('so.apps.separador')) localStorage.setItem('so.apps.separador', 'ponto'); } catch {} }; page.addInitScript(ponto).catch(() => {}); page.evaluate(ponto).catch(() => {});
  t.formula = async (p, f) => { await page.locator('.barra-f select').selectOption(p); await page.locator('.barra-f textarea').fill(f); await t.cmd('f_aplicar'); await t.ate(async () => (await page.locator('.barra-f select option:checked').textContent()).startsWith(p) && !(await page.locator('.sugestoes').count()), 'fórmula aplicada em ' + p); };
  t.V = n => page.locator(`.vivo [data-ct="${n}"]`);
}
