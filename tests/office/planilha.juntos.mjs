// Duas janelas na mesma pasta de trabalho partilhada: as edições se juntam sozinhas; na mesma célula, o app pergunta.
import { plan } from './planilha.util.mjs'; import { python } from './util.mjs'; import { join } from 'node:path'; import { mkdirSync } from 'node:fs';
await plan('juntos', async ({ page, confere, shot, nova, data, tolera }) => {
  tolera('400 (Bad Request)'); /* o conflito ao gravar é esperado e resolvido pela tela */ const J = JSON.stringify, fora = join(data, 'rede'), cam = join(fora, 'Junto.xlsx'); mkdirSync(fora, { recursive: true }); await nova();
  const chama = (p, c, a) => p.evaluate(async ([c, a]) => { const { call } = await import('/shared/so.js'); return call(c, { nome: '', aba: 0, modelo: { sessao: __planilha.G.ses }, ...a }); }, [c, a]);
  const poe = (p, ...ops) => p.evaluate(async ops => { (await import('/planilha/grade.js')).tela && await (await import('/planilha/grade.js')).tela({ ops: ops.map(o => ({ aba: 0, ...o })) }); __planilha.arq.marcar(); }, ops), cel = (r, t) => ({ op: 'escrever', ref: r, valor: t });
  const v = (p, ref, planilha) => chama(p, 'ler', { ref, planilha }).then(r => r.linhas[0][0], () => 'erro');
  const espera = async (fs, m, t = 40000) => { const fim = Date.now() + t; let x; while (Date.now() < fim) { x = await Promise.all(fs.map(f => f())); if (x.every(y => y === true)) return confere(true, m); await page.waitForTimeout(250); } confere(false, m + ': ' + J(x)); };
  await poe(page, cel('A1', '1'), cel('A2', '2'), cel('A3', '=SOMA(A1:A2)')); confere(await v(page, 'A3') === 3, 'conta de partida');
  await page.evaluate(async cam => { const { arq, G } = __planilha, { call } = await import('/shared/so.js'); await call('salvar', { nome: cam, modelo: { sessao: G.ses }, forcar: true }); await arq.abrir(cam); }, cam);
  const p2 = await page.context().browser().newPage(); await p2.goto(page.url().split('?')[0] + '?arquivo=' + encodeURIComponent(cam)); await p2.waitForFunction(() => window.__planilha?.pronto && __planilha.arq.st.nome, null, { timeout: 20000 }); await page.waitForTimeout(500);
  const dois = f => [page, p2].flatMap(p => f(p)), limpo = p => p.evaluate(() => !__planilha.arq.st.sujo), sem = async () => !await page.locator('.aviso').count() && !await p2.locator('.aviso').count();
  const n0 = await page.locator('[data-i][aria-selected]').count();
  // células, formato, coluna e planilha nova ao mesmo tempo
  await Promise.all([poe(page, cel('A1', '10'), { op: 'formatar', ref: 'A1', estilo: { neg: true } }), poe(p2, cel('A2', '20'), cel('C5', 'do Rui'), { op: 'largura', ref: 'C:C', valor: 30 }, { op: 'abaNova' })]);
  await espera(dois(p => [async () => await v(p, 'A3') === 30, async () => await v(p, 'C5') === 'do Rui', async () => await p.locator('[data-i][aria-selected]').count() === n0 + 1, () => limpo(p)]), 'edições das duas pessoas nas duas janelas, com a conta refeita'); confere(await sem(), 'sem pergunta'); await shot('juntos');
  const py = python(`from openpyxl import load_workbook as L\nw=L(sys.argv[1]);s=w.worksheets[0]\nprint(json.dumps([s['A1'].value,s['A1'].font.b,s['A2'].value,s['C5'].value,s.column_dimensions['C'].width>15,len(w.worksheets)]))`, cam); confere(J(py) === J([10, true, 20, 'do Rui', true, n0 + 1]), 'arquivo com tudo, lido por outra biblioteca: ' + J(py));
  // a mesma célula nos dois lados: pergunta e não escolhe por ninguém
  await page.waitForTimeout(3500); await Promise.all([poe(page, cel('A1', '111')), poe(p2, cel('A1', '222'))]); await espera([async () => await page.locator('.aviso').count() + await p2.locator('.aviso').count() >= 1], 'choque na mesma célula pergunta');
  const a = await v(page, 'A1'), b = await v(p2, 'A1'); confere([111, 222].includes(a) && [111, 222].includes(b), `ninguém perde o que digitou: ${a} e ${b}`); await p2.close(); const bt = page.locator('.aviso button', { hasText: 'Carregar a versão nova' }); if (await bt.count()) await bt.click();
});
