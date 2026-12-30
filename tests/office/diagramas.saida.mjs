import { maisP, testaSaida } from './cena.mais.mjs';
// O TIFF daqui pergunta também a compressão, num segundo diálogo.
await maisP('diagramas', 'saida', c => testaSaida({ ...c, dlg: async (...a) => { const tif = /Exportar TIF/.test(await c.page.locator('dialog[open] h2').first().innerText().catch(() => '')); await c.dlg(...a); if (tif) { await c.page.locator('dialog[open]', { hasText: 'Compressão do TIFF' }).waitFor(); await c.dlg({}); } } }));
