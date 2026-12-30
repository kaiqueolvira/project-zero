// Macros do Publicador: objetos do Publisher, desfazer num passo só e gravação no arquivo.
import { pubP } from './publicador.util.mjs';
await pubP('macros', async ({ page, mcp, shot, clicar, dlg, confere, espera }) => {
  await page.evaluate(() => { window.AP = __publicador.XV; }); const J = JSON.stringify;
  const poeM = cod => page.evaluate(c => { AP.D().macros = [{ nome: 'Modulo1', tipo: 'padrao', codigo: c }]; AP.D().vbaMudou = true; }, cod), roda = async (corpo, nome = 'T') => { await poeM(`Sub ${nome}()\n${corpo}\nEnd Sub`); return page.evaluate(n => AP.rodaMacro(n).then(() => '', e => e.message), nome); }, ve = f => page.evaluate(`(() => { const D = AP.D(); return ${f}; })()`); let e, p;
  e = await roda(`Dim p, t, i
Set p = ActiveDocument.Pages(1)
Set t = p.Shapes.AddTextbox(pbTextOrientationHorizontal, 72, 72, 300, 60)
t.TextFrame.TextRange.Text = "Boletim"
t.TextFrame.TextRange.Font.Size = 28
t.TextFrame.TextRange.ParagraphFormat.Alignment = pbParagraphAlignmentCenter
ActiveDocument.Pages.Add 2, 1
For i = 1 To ActiveDocument.Pages.Count
  With ActiveDocument.Pages(i).Shapes.AddShape(msoShape5pointStar, CentimetersToPoints(2), 300, 60, 60)
    .Name = "Estrela " & i
    .Fill.ForeColor.RGB = RGB(255, 192, 0)
    .Fill.Transparency = 0.5
  End With
Next`); p = await ve('({ n: D.paginas.length, t: D.paginas[0].objs[0], e: D.paginas.map(p => p.objs.at(-1)) })'); confere(!e && p.n === 3 && p.t.texto.ps[0].rs[0].t === 'Boletim' && p.t.texto.ps[0].rs[0].tam === 28 && p.t.texto.ps[0].al === 'c' && p.e.every((o, i) => o.geo === 'star5' && o.nome === 'Estrela ' + (i + 1) && o.fundo.c === '#ffc000,a=50' && Math.abs(o.x - 56.69) < .02), 'páginas e formas ' + e + J(p)); await shot('macro-pagina');
  await clicar('desfazer'); p = await ve('[D.paginas.length, D.paginas[0].objs.length]'); confere(J(p) === J([1, 0]), 'um passo só ' + J(p)); await clicar('refazer'); p = await ve('D.paginas.length'); confere(p === 3, 'refaz ' + p);
  e = await roda(`Dim s
ActiveDocument.Pages(3).Delete
ActiveDocument.Pages(2).Duplicate
ActiveDocument.Pages(1).Shapes(1).Name = "Título"
ActiveDocument.MasterPages(1).Shapes.AddShape msoShapeRectangle, 0, 0, 100, 20
ActiveDocument.PageSetup.PageWidth = 500
ActiveDocument.ActiveView.ActivePage = ActiveDocument.Pages(2)
For Each s In ActiveDocument.Pages(1).Shapes
  s.IncrementLeft 10
Next
ActiveDocument.Pages(1).Shapes("Título").TextFrame.Story.TextRange.InsertAfter " da semana"`); p = await ve('({ n: D.paginas.length, w: D.w, m: D.mestres[0].objs.length, x: D.paginas[0].objs[0].x, t: D.paginas[0].objs[0].texto.ps[0].rs.map(r => r.t).join("") })'); confere(!e && J(p) === J({ n: 3, w: 500, m: 1, x: 82, t: 'Boletim da semana' }), 'documento ' + e + J(p));
  e = await roda('ActiveDocument.Pages(1).Shapes("nada").Delete'); confere(/não existe/.test(e), 'erro claro ' + e);
  await poeM('Sub Document_Open()\n    ActiveDocument.Pages(1).Name = "ABRIU"\nEnd Sub'); await clicar('macro-editor'); await shot('macro-editor'); await page.locator('dialog[open] .actions .primary').click(); await clicar('macros'); await dlg({}, false); await clicar('salvar-como'); await dlg({ nome: 'Com macro' }); await page.waitForFunction(() => document.title.includes('Com macro')); const m = await mcp.tool('abrir', { nome: 'Com macro' }); confere(/ABRIU/.test(J((m.modelo ?? m).macros)), 'macro no arquivo');
  await page.evaluate(async () => { const s = await import('/shared/so.js'); await s.config.gravar('macrosConfiaveis', []); }); await mcp.tool('salvar', { nome: 'Outra', modelo: m.modelo ?? m }); await clicar('abrir'); await page.locator('dialog[open] .item button', { hasText: 'Outra' }).first().click(); await page.waitForFunction(() => document.title.includes('Outra')); await page.waitForTimeout(500); confere(await ve('D.paginas[0].nome') !== 'ABRIU', 'não roda sozinha'); await clicar('macro-habilitar'); await dlg(); await espera(() => AP.D().paginas[0].nome === 'ABRIU');
});
