// Atalhos das provas do Notas.
import { espera } from '../util.mjs'; export { assert, dorme, espera, exe, foto, igual, PNG, recarrega, wav, webm } from '../util.mjs';
export const f = (name, buffer, mimeType) => [{ name, mimeType, buffer: Buffer.isBuffer(buffer) ? buffer : Buffer.from(buffer) }];
export const base = x => {
  const { page, mcp, vai } = x, arv = () => mcp.tool('arvore'), pag = i => mcp.tool('pagina_ler', { id: i }), alvo = '.tela .rico';
  const atual = () => page.evaluate(() => window.__notas.pag?.id), ler = async () => pag(await atual()), html = async () => (await ler()).caixas.map(c => c.html).join('');
  const k = {
    arv, pag, atual, ler, html, alvo, tamanho: 'Tamanho da fonte', semCaptura: true, ed: page.locator(alvo).first(), p: s => page.keyboard.press(s), dig: s => page.keyboard.type(s),
    acha: async t => (await arv()).paginas.find(p => p.titulo === t), pronto: () => page.waitForFunction(() => window.__so?.pronto && window.__notas?.pag),
    c: async (id, com) => { if (com != null) return x.c(id, com); const m = page.locator(`.menu [data-cmd="${id}"]:visible`); if (await m.count()) return m.first().click(); return vai(id); },
    equacao: async t => { await page.getByLabel('Equação em uma linha').fill(t); await page.locator('dialog[open] button.primary').click(); },
    tem: (re, m) => espera(async () => { const h = await html(); if (!re.test(h)) throw new Error(h.replace(/base64,[^"]*/g, 'base64,…').slice(0, 500)); return true; }, m), sem: (re, m) => espera(async () => !re.test(await html()), m),
    /** Escolhe um pedaço do texto da página. */
    sel: t => page.evaluate(([t, a]) => { for (const e of document.querySelectorAll(a)) { const w = document.createTreeWalker(e, NodeFilter.SHOW_TEXT); for (let n; (n = w.nextNode());) { const i = n.data.indexOf(t); if (i >= 0) { e.focus(); getSelection().setBaseAndExtent(n, i, n, i + t.length); return; } } } throw new Error('não achei ' + t); }, [t, alvo]).then(() => page.waitForTimeout(80)),
    /** Põe o cursor no fim do trecho. */
    cur: async t => { await k.sel(t); await page.evaluate(() => getSelection().collapseToEnd()); await page.waitForTimeout(80); },
    fim: async () => { await k.ed.evaluate(e => { e.focus(); const u = e.lastElementChild ?? e; getSelection().selectAllChildren(u); getSelection().collapseToEnd(); }); await page.waitForTimeout(80); },
    poe: async h => { await k.ed.evaluate((e, h) => { e.innerHTML = h; e.dispatchEvent(new InputEvent('input', { bubbles: true, inputType: 'x' })); }, h); await page.waitForTimeout(80); },
    /** Página nova com uma caixa de texto. */
    nova: async (titulo = 'Teste', h = '<p><br></p>', extra = {}) => { await k.pronto(); const n = await mcp.tool('pagina_criar', { secao: (await arv()).secoes[0].id, titulo, html: h, ...extra }); await vai('abrir_pagina', n.id); await espera(async () => await atual() === n.id, 'abrir ' + titulo); await page.locator('.tela').waitFor(); return n.id; },
    novo: async () => { await k.nova(); await k.ed.click(); await page.waitForTimeout(80); }, img: t => page.locator(`${alvo} img[data-tipo=${t}]`),
    tabela: async (l, c) => { await k.c('tabela'); const g = page.locator('.grade-tab'); await g.waitFor(); await g.locator(`[data-l="${l}"][data-c="${c}"]`).click(); },
    porImagem: (nome, b) => page.evaluate(async ([a, nome, b]) => { const d = new DataTransfer(); d.items.add(new File([Uint8Array.from(atob(b), c => c.charCodeAt(0))], nome, { type: 'image/png' })); document.querySelector(a).dispatchEvent(new ClipboardEvent('paste', { clipboardData: d, bubbles: true, cancelable: true })); }, [alvo, nome, b.toString('base64')]),
    /** Diálogo com campos sem nome: preenche pelo rótulo. */
    rot: async (v, ok = true) => { const d = page.locator('dialog[open]').last(); await d.waitFor(); for (const [n, t] of Object.entries(v)) await d.getByLabel(n, { exact: true }).fill(String(t)); await d.locator(ok ? 'button.primary' : 'button[type=button]').last().click(); await page.waitForTimeout(60); },
    menu: async (id, texto) => { await vai(id); await page.locator('.menu .btn, .menu button', { hasText: texto }).first().click(); },
    painel: page.locator('.det'), cfg: () => page.evaluate(() => window.__notas.cfg), tela: async (dx = 0, dy = 0) => { const b = await page.locator('.tela').boundingBox(); return [b.x + dx, b.y + dy]; },
  };
  return k;
};
