// Monta telas cheias de controles e confere cada efeito, juntando todas as falhas numa lista só.
import { assert } from '../comum.mjs';
export const P = (x, y, w, h, o = {}) => ({ X: `${x}`, Y: `${y}`, Width: `${w}`, Height: `${h}`, ...o });
export async function bancada(t, telas) {
  const { page, mcp } = t, falhas = [], V = n => page.locator(`.vivo [data-ct="${n}"]`).first();
  const add = (tela, tipo, nome, props, x = {}) => mcp.tool('controle_adicionar', { app: 'Teste', tela, tipo, nome, props, ...x }).catch(e => { falhas.push(`${nome}: ${e.message}`); });
  for (const n of telas) { await mcp.tool('tela_adicionar', { app: 'Teste', nome: n }); await add('Tela1', 'botao', 'Vai' + n, P(20 + 110 * +n.slice(1), 720, 100, 32, { Text: `"${n}"`, OnSelect: `Navigate(${n})` })); await add(n, 'botao', 'Volta' + n, P(1250, 720, 100, 32, { Text: '"Volta"', OnSelect: 'Back()' })); }
  return { add, V, tx: n => V(n).innerText(), css: (l, p, q = null) => l.evaluate((e, [p, q]) => { const s = getComputedStyle(e, q); return s[p] || s.getPropertyValue(p); }, [p, q]),
    c: async (nome, f, ms = 5000) => { try { await t.ate(f, nome, ms); } catch (e) { falhas.push(e.message.slice(0, 260)); } }, faz: async (nome, f) => { try { await f(); } catch (e) { falhas.push(`${nome}: ${e.message.slice(0, 260)}`); } },
    roda: async () => { assert(!falhas.length, 'montagem:\n' + falhas.join('\n')); await page.waitForTimeout(1200); await t.cmd('executar'); await page.waitForSelector('.vivo'); },
    vai: async n => { await V('Vai' + n).locator('button').click(); await V('Volta' + n).waitFor(); await t.calma(); }, volta: async n => { if (await page.locator('.combo-op,.cal-op').count()) await page.keyboard.press('Escape'); await V('Volta' + n).locator('button').click(); await V('VaiS1').waitFor(); }, fim: () => assert(!falhas.length, `${falhas.length} conferência(s):\n` + falhas.join('\n')) };
}
