import { mcpClient } from '../../harness.mjs';
import { abertos } from '../comum.mjs';
import { join, dirname } from 'node:path';
import { fileURLToPath } from 'node:url';
const raiz = join(dirname(fileURLToPath(import.meta.url)), '..', '..', '..');
/** Atalhos: f(cmd,args) chama o MCP do app; campo/expr mexem no painel. */
export const base = t => {
  const { page, mcp, ate } = t, f = (c, a = {}) => mcp.tool(c, a), painel = '.painel.acao';
  const calma = t.calma, cartao = n => page.locator('.cartao', { has: page.locator('.tx b', { hasText: new RegExp('^' + n.replace(/[()]/g, '\\$&') + '$') }) }).first();
  return { f, cartao, sel: async n => { await cartao(n).click(); await page.locator(`${painel} h3`, { hasText: n }).waitFor(); },
    campo: async (n, v) => { const c = page.locator(`${painel} [data-campo="${n}"] [name="${n}"]`); const tg = await c.evaluate(e => e.tagName + e.type); if (tg.startsWith('SELECT')) await c.selectOption(typeof v === 'object' ? v : { label: v }); else if (tg === 'INPUTcheckbox') await c.setChecked(v); else { await c.fill(String(v)); await c.press('Escape').catch(() => {}); await c.blur(); } await calma(); },
    poe: async (tipo, onde) => { if (onde) await page.locator('.mais').nth(onde).click(); else await t.cmd('acao_nova'); await page.locator('.catalogo .input').fill(''); await page.locator(`.catalogo [data-tipo="${tipo}"]`).first().click(); await page.locator('.painel.acao').waitFor(); await calma(); },
    abre: async n => { await page.reload(); await page.locator(`[data-doc="${n}"]`).click(); await page.locator('.mesa').waitFor(); await calma(); },
    cria: async (nome, acoes, gatilho) => { await f('criar', { nome, acoes, ...(gatilho ? { gatilho } : {}) }); },
    roda: async (nome, entradas) => { const r = await f('executar', { fluxo: nome, entradas, esperar_s: 40 }); return { ...r, p: n => r.passos.find(p => p.nome === n) }; },
    fluxo: n => f('abrir', { fluxo: n }) };
};
/** Cliente MCP do app Dados na mesma pasta de teste. */
export const dados = async data => { const m = mcpClient(join(process.env.CARGO_TARGET_DIR ?? join(raiz, 'target/power'), 'debug/so-power.exe'), 'dados', data); abertos.push(() => m.close()); await m.rpc('initialize', { protocolVersion: '2025-06-18', capabilities: {}, clientInfo: { name: 'teste', version: '1' } }); return Object.assign((c, a = {}) => m.tool(c, a), { fecha: () => m.close() }); };
