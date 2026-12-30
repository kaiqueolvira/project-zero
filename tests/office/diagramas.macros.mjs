// Macros do Diagramas: objetos do Visio, unidades (polegadas, Y para cima), um passo do desfazer, segurança e ida e volta no .vsdm.
import { diagP } from './diagramas.util.mjs'; const J = JSON.stringify;
await diagP('macros', async ({ page, mcp, clicar, dlg, confere, ate, shot, D, d, api, novo }) => {
  const poeM = cod => page.evaluate(c => { __diagramas.D.macros = [{ nome: 'Modulo1', tipo: 'padrao', codigo: c }]; __diagramas.D.vbaMudou = true; }, cod), roda = async corpo => { await poeM(`Sub T()\n${corpo}\nEnd Sub`); return page.evaluate(() => __diagramas.rodaMacro('T').then(() => '', e => e.message)); }, O = 'D.paginas[0].objs', perto = (a, b, t = .1) => Math.abs(a - b) <= t; let e, v;
  // Página de 10 x 8 polegadas: o Y do Visio sobe, o daqui desce
  e = await roda(`Dim s, o, l
Set s = ActivePage.DrawRectangle(1, 1, 3, 2)
s.Text = "Bomba"
s.Name = "Principal"
s.CellsU("FillForegnd").FormulaU = "RGB(255,192,0)"
s.CellsU("LineWeight").FormulaU = "3 pt"
s.CellsU("Char.Size").FormulaU = "14 pt"
Set o = ActivePage.DrawOval(5, 5, 7, 6)
o.Cells("PinX") = 8
o.Cells("PinY").Result("cm") = 2.54
o.Cells("Angle").Formula = "30 deg"
Set l = ActivePage.DrawLine(0, 0, 1, 8)`);
  v = await D(O); confere(!e && v.length === 3, 'três desenhos ' + e); const [a, b, l] = v; confere(perto(a.x, 72) && perto(a.y, 432) && perto(a.w, 144) && perto(a.h, 72) && a.nome === 'Principal' && J(a.texto).includes('Bomba'), 'retângulo no lugar ' + J([a.x, a.y, a.w, a.h, a.nome])); confere(/ffc000/i.test(a.fundo.c) && a.linha.l === 3 && J([a.est, a.texto]).includes('"tam":14'), 'cor, linha e letra ' + J([a.fundo, a.linha, a.est]));
  confere(perto(b.x + b.w / 2, 576) && perto(b.y + b.h / 2, 576 - 72) && perto(b.rot, 330), 'pino, centímetros e ângulo ' + J([b.x, b.y, b.w, b.h, b.rot])); confere(J([l.x1, l.y1, l.x2, l.y2]) === J([0, 576, 72, 0]), 'linha ' + J(l)); await shot('macro-visio');
  await clicar('desfazer'); await d(O + '.length', 0, 'a macro inteira é um passo'); await clicar('refazer'); await d(O + '.length', 3, 'refaz');
  // Leitura das células, laço e página nova
  e = await roda(`Dim p, s, t, n
Set s = ActivePage.Shapes("Principal")
t = s.Cells("PinX").ResultIU & "|" & s.Cells("Width").Result("cm") & "|" & s.CellsU("Height").FormulaU & "|" & s.CellExists("Prop.Custo", 0) & "|" & s.OneD
Set p = ActiveDocument.Pages.Add
p.Name = "Resumo"
For Each s In ActiveDocument.Pages(1).Shapes
  n = n + 1
Next
p.DrawRectangle(1, 1, 5, 2).Text = t & "|" & n
p.PageSheet.CellsU("PageWidth").FormulaU = "20 cm"
ActiveDocument.Title = "Planta"`); v = await D('[D.paginas.length, D.paginas[1].nome, D.paginas[1].objs[0].texto.ps.map(p => p.rs.map(r => r.t).join("")).join(), D.paginas[1].w, D.props.titulo]'); confere(!e && v[0] === 2 && v[1] === 'Resumo' && v[2] === '2|5,08|1 in|0|0|3' && perto(v[3], 566.93) && v[4] === 'Planta', 'lê células e cria página ' + e + J(v));
  // Mestres, ligação, dados da forma, grupo, camada, ordem e exclusão
  await novo({ w: 720, h: 576 }); e = await roda(`Dim st, a, b, c, g, sel, i
Set st = Documents.OpenEx("BASFLO_M.VSSX", visOpenHidden)
Set a = ActivePage.Drop(st.Masters("Process"), 2, 6)
Set b = ActivePage.Drop(st.Masters("Decision"), 6, 6)
a.Text = "Início"
a.AutoConnect b, visAutoConnectDirNone
Set c = ActivePage.Drop(ActiveDocument.Masters("Dynamic connector"), 4, 2)
c.CellsU("BeginX").GlueTo b.CellsU("PinX")
c.CellsU("EndX").GlueTo a.CellsU("PinX")
i = a.AddNamedRow(visSectionProp, "Custo", visTagDefault)
a.CellsU("Prop.Custo.Value").FormulaU = """120"""
a.AddNamedRow visSectionUser, "Etapa", 0
ActivePage.Layers.Add("Hidráulica").Add a, 0
a.Data1 = UBound(Array(1, 2)) & "/" & a.ConnectedShapes(visConnectedShapesAllNodes, "").Count
a.SetCenter 3, 5`); v = await D(O); confere(!e && v.length === 4, 'mestres ' + e + v.length); confere(v[0].geo === 'flowChartProcess' && v[1].geo === 'flowChartDecision', 'formas certas ' + J(v.map(q => q.geo))); const [p1, p2, k1, k2] = v; confere(k1.de.id === p1.id && k1.para.id === p2.id && k2.de.id === p2.id && k2.para.id === p1.id, 'conectores grudados ' + J([k1, k2])); confere(String(p1.dadosForma.Custo) === '120' && 'Etapa' in p1.usuario && p1.usuario.data1 === '1/1' && p1.camada, 'dados, usuário e camada ' + J([p1.dadosForma, p1.usuario, p1.camada])); confere(perto(p1.x + p1.w / 2, 216) && perto(p1.y + p1.h / 2, 576 - 360), 'SetCenter'); confere((await D('D.paginas[0].camadas')).some(c => c.nome === 'Hidráulica'), 'camada criada');
  e = await roda(`Dim s, g
ActiveWindow.DeselectAll
ActiveWindow.Select ActivePage.Shapes(1), visSelect
ActiveWindow.Select ActivePage.Shapes(2), visSelect
Set g = ActiveWindow.Selection.Group
g.Name = "Conjunto"
g.Shapes(1).Text = "Dentro"
ActivePage.Shapes(2).Delete`); v = await D(O); confere(!e && v.length === 2 && v.some(q => q.nome === 'Conjunto' && q.objs.length === 2 && J(q.objs[0].texto).includes('Dentro')), 'grupo ' + e + J(v.map(q => [q.nome, q.tipo])));
  // Erros claros, sem deixar nada pela metade no histórico
  e = await roda('ActivePage.Shapes("nada").Delete'); confere(/não existe/.test(e), 'forma que não existe: ' + e); e = await roda('ActivePage.Shapes(1).CellsU("Inventada").FormulaU = "1"'); confere(/não tem a célula/.test(e), 'célula que não existe: ' + e); e = await roda('ActivePage.Coisa'); confere(/coisa/i.test(e), 'membro que não existe: ' + e);
  // Vai e volta no .vsdm como projeto VBA; chega bloqueada e só roda depois do sim
  await poeM('Sub Document_Open()\n    ActivePage.Name = "ABRIU"\nEnd Sub'); await clicar('macro-editor'); await shot('macro-editor'); await page.locator('dialog[open] .actions .primary').click(); const r = await api('importar', { nome: 'm.vsdm', dados: (await api('exportar', { modelo: await D('D'), formato: 'vsdm' })).dados }), m = r.modelo ?? r; confere(/ABRIU/.test(J(m.macros)) && m.vba?.length > 100, 'macro no .vsdm ' + J(m.macros)); const s = await api('importar', { nome: 'm.vsdx', dados: (await api('exportar', { modelo: await D('D'), formato: 'vsdx' })).dados }); confere(!(s.modelo ?? s).macros?.length, '.vsdx sai sem macro');
  await page.evaluate(async () => { const s = await import('/shared/so.js'); await s.config.gravar('macrosConfiaveis', []); }); await mcp.tool('salvar', { nome: 'Recebido', modelo: m }); await clicar('abrir'); await page.locator('dialog[open] .item button', { hasText: 'Recebido' }).first().click(); await page.waitForFunction(() => document.title.includes('Recebido')); await page.waitForTimeout(600); confere(await D('D.paginas[0].nome') !== 'ABRIU', 'não roda sozinha'); await clicar('macro-habilitar'); await dlg({}); await d('D.paginas[0].nome', 'ABRIU', 'roda depois do sim'); void ate;
}, { w: 720, h: 576 });
