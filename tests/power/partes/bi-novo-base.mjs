// Ajudas das partes novas do BI: visuais prontos, seleção e leitura do relatório gravado.
import { pronto } from './bi-base.mjs';
export const f = (tabela, coluna, op) => ({ tabela, coluna, ...(op ? { op } : {}) }), T = { medida: 'Total' };
export async function base(t, novos = []) {
  await pronto(t); const { page, mcp } = t, R = 'Vendas', doc = async () => (await mcp.tool('abrir_relatorio', { nome: R })).doc, pg = async (i = 0) => (await doc()).paginas[i], pid = (await pg()).id;
  const poe = async (l, pagina = pid) => { const { ids } = await mcp.tool('visual_salvar', { relatorio: R, pagina, visuais: l.map(([tipo, campos, x, y, w, h, mais]) => ({ tipo, campos, x, y, w, h, ...mais })) }); return ids; };
  const ids = novos.length ? await poe(novos) : []; if (ids.length) await page.waitForFunction(n => document.querySelectorAll('.vis').length === n && !document.querySelector('.vis .corpo:empty'), ids.length, { timeout: 15000 });
  const vis = id => page.locator(`[data-vis="${id}"]`), sel = async (id, op = {}) => { await vis(id).locator('header').click({ force: true, position: { x: 6, y: 4 }, ...op }); await t.calma(); }, fundo = () => page.locator('.palco').click({ position: { x: 4, y: 4 } });
  const um = async (id, i = 0) => (await pg(i)).visuais.find(v => v.id === id), txt = id => vis(id).locator('.corpo').innerText(), salva = (v, pagina = pid) => mcp.tool('visual_salvar', { relatorio: R, pagina, visuais: [v] }), dlg = page.locator('dialog[open]').last();
  return { R, doc, pg, pid, poe, ids, vis, sel, fundo, um, txt, salva, dlg };
}
