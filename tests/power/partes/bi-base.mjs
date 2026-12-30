// Dados de exemplo: vendas de 2024 e 2025, com totais calculados aqui para conferir o motor.
export const produtos = [[1, 'Caneta', 'Papelaria', 2.5], [2, 'Caderno', 'Papelaria', 18], [3, 'Mouse', 'Informática', 60], [4, 'Teclado', 'Informática', 120], [5, 'Cadeira', 'Móveis', 450]];
export const vendas = Array.from({ length: 240 }, (_, i) => { const m = i % 24, p = produtos[(i * 7) % 5], q = 1 + (i * 3) % 6; return [i + 1, `${String(1 + (i * 5) % 28).padStart(2, '0')}/${String(1 + m % 12).padStart(2, '0')}/${m < 12 ? 2024 : 2025}`, p[0], ['Norte', 'Sul', 'Leste'][i % 3], q, q * p[3]]; });
const br = n => String(n).replace('.', ',');
export const csvV = '\ufeffID;Data;Produto ID;Região;Quantidade;Valor\r\n' + vendas.map(v => v.map(br).join(';')).join('\r\n'), csvP = 'ID;Produto;Categoria;Preço\r\n' + produtos.map(v => v.map(br).join(';')).join('\r\n');
export const soma = (f = () => true) => vendas.filter(f).reduce((s, v) => s + v[5], 0), cat = v => produtos.find(p => p[0] === v[2])[2];
export const fmt = n => n.toLocaleString('pt-BR', { minimumFractionDigits: 2, maximumFractionDigits: 2 });
export const arquivos = [{ name: 'Vendas.csv', mimeType: 'text/csv', buffer: Buffer.from(csvV) }, { name: 'Produtos.csv', mimeType: 'text/csv', buffer: Buffer.from(csvP) }];
/** Cria um relatório pronto pelo MCP e abre na tela. */
export async function pronto({ mcp, page }) {
  await mcp.tool('criar_relatorio', { nome: 'Vendas' }); for (const [n, t] of [['Produtos', csvP], ['Vendas', csvV]]) await mcp.tool('importar', { relatorio: 'Vendas', conteudo_base64: Buffer.from(t).toString('base64'), arquivo: n + '.csv' });
  await mcp.tool('medida_salvar', { relatorio: 'Vendas', tabela: 'Vendas', nome: 'Total', formula: 'SUM(Vendas[Valor])', formato: 'R$ #,##0.00' }); await page.reload(); await page.click('[data-doc="Vendas"]'); await page.waitForSelector('.folha');
}

/** No editor de consultas cada comando mora numa guia, às vezes dentro de um menu: vai até ele e clica. */
export const naFaixa = t => async id => {
  const { page } = t, alvo = page.locator(`[data-cmd="${id}"]:visible, .trans [data-itens~="${id}"]:visible`).first();
  if (!await alvo.count()) for (const a of ['inicio', 'transformar', 'adicionar', 'exibicao', 'ferramentas']) { await page.click(`[data-aba-t="${a}"]`); await t.calma(); if (await alvo.count()) break; }
  const menu = await alvo.getAttribute('data-itens').catch(() => null); await alvo.click(); if (menu && (await alvo.getAttribute('data-cmd')) !== id) await page.click(`.menu [data-cmd="${id}"]`); await t.calma();
};
