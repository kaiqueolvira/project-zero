// .pub do Publisher (texto e figuras) e scanner. O .pub é montado à mão com o contêiner e os registros de figura das especificações abertas; o scanner é de mentira, pela variável SO_SCANNER_TESTE.
import { mkdtempSync, readFileSync, writeFileSync } from 'node:fs'; import { tmpdir } from 'node:os'; import { join } from 'node:path';
const dir = mkdtempSync(join(tmpdir(), 'so-pub-')), foto = join(dir, 'folha.png'); process.env.SO_SCANNER_TESTE = foto;
const { cenaP } = await import('./cena.util.mjs'); const { pngTeste } = await import('./util.mjs');
pngTeste(dir, 'folha.png');
await cenaP('publicador', 'antigos', async c => {
  const { page, clicar, dlg, confere, ate, M, quieto, limpa, shot, tolera } = c;
  // Scanner: opções, uma folha e várias pelo alimentador
  await limpa(); await clicar('scanner'); await dlg({ cor: 'cinza', dpi: '150' }); await ate('O.map(o => o.tipo)', ['imagem'], 'folha digitalizada entra na página'); await quieto();
  await limpa(); await clicar('scanner'); confere(await page.locator('dialog select').nth(1).inputValue() === 'cinza', 'lembra as opções da última vez'); await dlg({ ali: true }); await ate('O.length', 2, 'alimentador traz as folhas'); await shot('scanner');
  // .pub
  const arq = join(dir, 'Verão.pub'); writeFileSync(arq, readFileSync(join(import.meta.dirname, 'dados', 'verao.pub'))); const [fc] = await Promise.all([page.waitForEvent('filechooser'), clicar('importar').then(async () => { const b = page.locator('dialog .btn', { hasText: 'Descartar' }); if (await b.count()) await b.first().click(); })]); await fc.setFiles(arq);
  await page.locator('.toast').getByText('sem a posição, as cores e as fontes').first().waitFor(); await ate("O[0]?.texto?.ps?.map(p => p.rs.map(r => r.t).join('')).slice(0, 2)", ['Promoção de verão', 'Tudo pela metade do preço até sexta-feira.'], 'texto do .pub'); await shot('pub-texto');
  confere(await page.evaluate(() => __publicador.arq.modelo().paginas[1]?.objs[0]?.tipo) === 'imagem', 'figura do .pub na página seguinte'); confere(!(await page.evaluate(() => JSON.stringify(__publicador.arq.modelo()))).includes('Times New Roman\"'), 'nome de fonte do arquivo não vira texto');
  tolera?.('400 (Bad Request)'); void M;
});
