// Macros do Slides: objetos do PowerPoint, desfazer num passo só, editor com parada, bloqueio e ida e volta do .pptm.
import { python } from './util.mjs'; import { cenaP } from './cena.util.mjs'; import { join } from 'node:path';
await cenaP('slides', 'macros', async ({ page, mcp, shot, clicar, dlg, confere, espera, data }) => {
  await page.evaluate(() => { window.AP = __slides.X; }); const J = JSON.stringify;
  const poeM = cod => page.evaluate(c => { AP.D().macros = [{ nome: 'Modulo1', tipo: 'padrao', codigo: c }]; AP.D().vbaMudou = true; }, cod), roda = async (corpo, nome = 'T') => { await poeM(`Sub ${nome}()\n${corpo}\nEnd Sub`); return page.evaluate(n => AP.rodaMacro(n).then(() => '', e => e.message), nome); }, ve = f => page.evaluate(`(() => { const D = AP.D(); return ${f}; })()`); let e, p;
  e = await roda(`Dim s, f, i
Set s = ActivePresentation.Slides.Add(2, ppLayoutBlank)
s.Name = "Relatório"
For i = 1 To 3
  Set f = s.Shapes.AddShape(msoShapeOval, 50 + i * 120, 100, 90, 60)
  f.Name = "Bola " & i
  f.Fill.ForeColor.RGB = RGB(255, 40 * i, 0)
  f.Line.Weight = 3
  f.Line.DashStyle = msoLineDash
  f.TextFrame.TextRange.Text = "N" & i
Next
s.Shapes("Bola 2").Rotation = 45
s.Shapes("Bola 3").Delete`);
  p = await ve('({ n: D.slides.length, nome: D.slides[1].nome, o: D.slides[1].objs })'); confere(!e && p.n === 2 && p.nome === 'Relatório' && p.o.length === 2 && p.o[0].geo === 'ellipse' && p.o[0].x === 170 && p.o[0].fundo.c === '#ff2800' && p.o[0].linha.l === 3 && p.o[0].linha.tr === 'traco' && p.o[0].texto.ps[0].rs[0].t === 'N1' && p.o[1].rot === 45, 'formas ' + e + J(p)); await shot('macro-formas');
  await page.evaluate(() => __slides.C.pag()); await clicar('desfazer'); p = await ve('D.slides.length'); confere(p === 1, 'a macro inteira é um passo do desfazer ' + p); await clicar('refazer'); p = await ve('D.slides[1]?.objs.length'); confere(p === 2, 'refazer ' + p);
  e = await roda(`Dim t, r
Set t = ActivePresentation.Slides(1).Shapes.AddTextbox(msoTextOrientationHorizontal, 60, 60, 400, 80)
Set r = t.TextFrame.TextRange
r.Text = "Vendas do mês" & vbCr & "subiram muito"
r.Paragraphs(1).Font.Bold = True
r.Paragraphs(1).Font.Size = 32
r.Paragraphs(2).ParagraphFormat.Alignment = ppAlignCenter
r.Paragraphs(2).ParagraphFormat.Bullet.Visible = True
r.Words(1).Font.Color.RGB = RGB(0, 0, 255)
r.InsertAfter " em 2026"
r.Replace "muito", "pouco"
r.Find("pouco").Font.Italic = True
t.TextFrame.VerticalAnchor = msoAnchorMiddle
t.TextFrame.MarginLeft = 20
If r.Paragraphs.Count <> 2 Then Err.Raise 5
If r.Characters(1, 6).Text <> "Vendas" Then Err.Raise 5`);
  p = await ve('D.slides[0].objs.at(-1).texto'); confere(!e && p.ps.length === 2 && p.ps[0].rs[0].t.trim() === 'Vendas' && p.ps[0].rs[0].cor === '#0000ff' && p.ps[0].rs.every(r => r.neg && r.tam === 32) && p.ps[1].al === 'c' && p.ps[1].marc.c === '•' && p.ps[1].rs.map(r => r.t).join('') === 'subiram pouco em 2026' && p.ps[1].rs.filter(r => r.ita).map(r => r.t).join('') === 'pouco' && p.v === 'meio' && p.m[0] === 20, 'texto ' + e + J(p)); await shot('macro-texto');
  e = await roda(`Dim t, g, s
Set s = ActivePresentation.Slides(1)
Set t = s.Shapes.AddTable(2, 3, 80, 200, 600, 80)
t.Table.Cell(1, 2).Shape.TextFrame.TextRange.Text = "Meio"
t.Table.Cell(1, 2).Shape.Fill.ForeColor.RGB = RGB(255, 255, 0)
t.Table.Rows.Add
t.Table.Columns(1).Width = 300
s.Shapes.AddLine 10, 10, 200, 100
s.Shapes(s.Shapes.Count).Name = "Risco"
s.Shapes.AddShape(1, 700, 20, 40, 40).Name = "A"
s.Shapes.AddShape(1, 800, 90, 40, 40).Name = "B"
s.Shapes.Range(Array("A", "B")).Align msoAlignTops, msoFalse
Set g = s.Shapes.Range(Array("A", "B")).Group
g.Name = "Par"
g.Left = 600
s.Background.Fill.ForeColor.ObjectThemeColor = msoThemeColorAccent2`);
  p = await ve(`(() => { const o = D.slides[0].objs, t = o.find(x => x.tipo === 'tabela'), g = o.find(x => x.nome === 'Par'), l = o.find(x => x.nome === 'Risco'); return { l: t?.lins.length, c: t?.cols, m: t?.cels[0][1].texto.ps[0].rs[0].t, f: t?.cels[0][1].fundo?.c, w: t?.w, g: g && [g.tipo, g.x, g.objs.map(q => [q.x, q.y])], r: l && [l.x1, l.y2], bg: D.slides[0].fundo?.c }; })()`); confere(!e && p.l === 3 && p.c[0] === 300 && p.w === 700 && p.m === 'Meio' && p.f === '#ffff00' && J(p.g) === J(['grupo', 600, [[600, 20], [700, 20]]]) && J(p.r) === J([10, 100]) && p.bg === '@ac2', 'tabela, grupo e linha ' + e + J(p)); await shot('macro-tabela');
  e = await roda(`ActivePresentation.Slides(1).Duplicate
ActivePresentation.Slides(1).MoveTo 3
ActiveWindow.View.GotoSlide 2
ActivePresentation.Slides(2).Shapes(1).Select
ActiveWindow.Selection.ShapeRange.Top = 5
ActivePresentation.PageSetup.SlideWidth = 720
Application.Comando "duplicar"`); p = await ve('({ n: D.slides.length, w: D.w, t: D.slides[1].objs[0].y, q: D.slides[1].objs.length, at: __slides.X.at() })'); confere(!e && p.n === 3 && p.w === 720 && p.at === 1, 'slides e seleção ' + e + J(p));
  e = await roda('Dim x\nx = 1\nActivePresentation.Slides(1).Inexistente = 2'); confere(/linha 4/.test(e) && /inexistente/i.test(e), 'erro com linha ' + e); e = await roda('Dim s\nSet s = ActivePresentation.Slides(99)'); confere(/não existe/.test(e), 'slide que não existe ' + e); confere(!await page.evaluate(() => __slides.C.umPasso), 'erro não prende o desfazer');
  // ---------- editor, lista e imediato ----------
  await poeM('Sub Conta()\n    Dim i\n    For i = 1 To 3\n        ActivePresentation.Slides(1).Shapes(1).Name = "v" & i\n    Next\nEnd Sub'); await clicar('macro-editor'); const d = page.locator('dialog[open]').last(); await d.locator('.vb-n button').nth(3).click(); await d.getByRole('button', { name: 'Executar (F5)' }).click(); await espera(() => /Parado na linha 4/.test(document.querySelector('.vb-e').textContent)); confere(/i = 1/.test(await d.locator('.vb-loc').textContent()), 'variável na parada'); await shot('macro-editor'); await d.locator('.vb-n button').nth(3).click(); await d.getByRole('button', { name: 'Executar (F5)' }).click(); await espera(() => /Conta terminou/.test(document.querySelector('.vb-e').textContent)); await d.locator('[aria-label="Comando imediato"]').fill('? ActivePresentation.Slides.Count + 1'); await d.locator('[aria-label="Comando imediato"]').press('Enter'); await espera(() => /4$/.test(document.querySelector('.vb-i').textContent.trim())); await d.locator('.actions .primary').click(); p = await ve('D.slides[0].objs[0].nome'); confere(p === 'v3', 'editor rodou ' + p);
  await clicar('macros'); await page.locator('dialog[open] select').selectOption({ index: 0 }); await dlg();
  // ---------- .pptm e bloqueio ----------
  await poeM('Sub Auto_Open()\n    ActivePresentation.Slides(1).Name = "ABRIU"\nEnd Sub'); await clicar('salvar-como'); await dlg({ nome: 'Com macro' }); await page.waitForFunction(() => document.title.includes('Com macro')); for (const f of ['pptm', 'ppsm', 'pptx']) await mcp.tool('exportar', { nome: 'Com macro', formato: f, caminho: join(data, 'm.' + f) }); p = python(`import zipfile,json
r={}
for f in ('pptm','ppsm','pptx'):
  z=zipfile.ZipFile(sys.argv[1]+'/m.'+f);n=z.namelist();r[f]=['ppt/vbaProject.bin' in n and z.read('ppt/vbaProject.bin')[:4].hex(),z.read('[Content_Types].xml').decode().count('macroEnabled'),'vbaProject' in z.read('ppt/_rels/presentation.xml.rels').decode()]
from pptx import Presentation
r['n']=len(Presentation(sys.argv[1]+'/m.pptx').slides)
print(json.dumps(r))`, data); confere(J(p.pptm) === J(['d0cf11e0', 1, true]) && p.ppsm[1] === 1 && J(p.pptx) === J([false, 0, false]) && p.n === 3, 'pacotes ' + J(p));
  const l = await mcp.tool('vba', { caminho: join(data, 'm.pptm') }); confere(l.modulos.some(x => /ABRIU/.test(x.codigo)), 'módulos relidos ' + J(l)); const im = await mcp.tool('importar', { caminho: join(data, 'm.pptm') }); confere(/ABRIU/.test(J((im.modelo ?? im).macros)), 'importar traz as macros ' + J(im.macros ?? Object.keys(im)));
  await page.evaluate(async () => { const s = await import('/shared/so.js'); await s.config.gravar('macrosConfiaveis', []); }); await clicar('novo'); await page.locator('dialog[open]').getByText('Apresentação em branco').first().click(); await page.waitForFunction(() => !document.querySelector('dialog[open]')); await clicar('abrir'); await page.locator('dialog[open] .item button', { hasText: 'Com macro' }).first().click(); await espera(() => /Auto_Open/.test(JSON.stringify(AP.D().macros ?? ''))); await page.waitForTimeout(500); confere(await ve('D.slides[0].nome') !== 'ABRIU', 'não roda sozinha'); await clicar('macro-habilitar'); await dlg(); await espera(() => AP.D().slides[0].nome === 'ABRIU');
});
