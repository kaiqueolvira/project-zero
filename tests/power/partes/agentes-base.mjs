/** Atalhos do teste de Agentes: f chama o MCP, campo mexe no painel, diz conversa pelo painel de teste. */
export const base = t => {
  const { page, mcp } = t, f = (c, a = {}) => mcp.tool(c, a), p = '.painel.acao';
  const cartao = n => page.locator('.cartao', { has: page.locator('.tx b', { hasText: new RegExp('^' + n + '$') }) }).first(), cv = page.locator('.cv');
  return { f, cartao, cv, agente: n => f('abrir', { agente: n }), topico: async (n, x) => (await f('abrir', { agente: n })).topicos.find(t => t.nome === x),
    campo: async (n, v) => { const c = page.locator(`${p} [data-campo="${n}"] [name="${n}"]`); const tg = await c.evaluate(e => e.tagName + e.type); if (tg.startsWith('SELECT')) await c.selectOption(typeof v === 'object' ? v : { label: v }); else if (tg === 'INPUTcheckbox') await c.setChecked(v); else { await c.fill(String(v)); await c.press('Escape').catch(() => {}); await c.blur(); } await t.calma(); },
    poe: async tipo => { await t.cmd('no_novo'); await page.locator(`.catalogo [data-tipo="${tipo}"]`).click(); await page.locator(p).waitFor(); await t.calma(); },
    abreT: async n => { await page.locator('tr', { has: page.locator('b', { hasText: new RegExp('^' + n + '$') }) }).first().click(); await page.locator('.mesa').waitFor(); await t.calma(); },
    diz: async (m, espera) => { await cv.locator('[name=fala]').fill(m); await cv.locator('[name=fala]').press('Enter'); if (espera) await cv.locator('.bal.agente').last().filter({ hasText: espera }).waitFor(); await t.calma(); } };
};
