import { testApp, assert } from '../harness.mjs';
await testApp('demo', 'demo', async ({ page, mcp, shot }) => {
  await page.getByLabel('Nota').fill('olá'); await page.click('[data-cmd=gravar]'); await page.getByText('Salvo').waitFor();
  assert((await mcp.tool('ler')).texto === 'olá', 'MCP lê o que a tela gravou');
  await page.waitForTimeout(1200); await mcp.tool('gravar', { texto: 'do claude' });
  await page.waitForFunction(() => document.querySelector('textarea').value === 'do claude');
  await shot('inicio');
  await page.click('[data-cmd=limpar]'); await page.getByRole('button', { name: 'OK' }).click();
  await page.waitForFunction(() => document.querySelector('textarea').value === '');
  const r = await fetch(page.url().replace('/demo/', '/api/demo/ler'), { method: 'POST' }); assert(r.status === 403, 'API recusa sem token');
}, { skip: { resumir: 'testado em base.mjs', parar: 'testado em base.mjs' } });
