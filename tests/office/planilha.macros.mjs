// Macros: editor, execução, objetos da planilha, gravador, depuração, eventos, arquivo .xlsm, bloqueio e suplementos.
import { plan } from './planilha.util.mjs'; import { python } from './util.mjs';
import { writeFileSync } from 'node:fs'; import { join } from 'node:path';
await plan('macros', async ({ page, clicar, dlg, confere, shot, q, op, M, ate, poe, nova, cd, sel, data, ler, val, est, aviso, arquivo, tolera }) => {
  const D = () => page.locator('dialog[open]').last(), cod = () => D().getByLabel('Código', { exact: true }), fecha = async () => { await dlg({}); await ate(() => page.locator('dialog[open]').count(), 0, 'diálogo fechado'); };
  const mod = async (nome, codigo, tipo) => op({ op: 'modulo', nome, codigo, ...(tipo ? { tipo } : {}) }), roda = async n => page.evaluate(async n => (await import('/planilha/macros.js')).roda(n), n);
  const erroDe = async n => page.evaluate(async n => (await import('/planilha/macros.js')).roda(n).then(() => '', e => e.message), n);
  // Editor: escreve, executa com F5, resultado na planilha, desfazer volta tudo de uma vez
  await clicar('macro-editor'); await cod().fill('Sub Preenche()\n    Dim i As Long\n    For i = 1 To 5\n        Cells(i, 1).Value = i * i\n    Next i\n    Range("A6").Formula = "=SUM(A1:A5)"\n    With Range("A6")\n        .Font.Bold = True\n        .Interior.Color = RGB(255, 255, 0)\n        .NumberFormat = "0.00"\n    End With\n    Debug.Print "soma", Range("A6").Value\nEnd Sub');
  await D().getByRole('button', { name: 'Executar (F5)' }).click(); await ate(() => D().locator('.vb-e').textContent(), 'Preenche terminou', 'executou'); await ate(() => D().getByLabel('Janela imediata').textContent(), s => /soma\s+55/.test(s), 'Debug.Print');
  const im = D().getByLabel('Comando imediato'); await im.fill('? Range("A5").Value * 2'); await im.press('Enter'); await ate(() => D().getByLabel('Janela imediata').textContent(), s => /\n\s*50\s*$/.test(s), 'janela imediata'); await shot('macro-editor');
  // Passo a passo e ponto de parada
  await D().getByRole('button', { name: 'Passo a passo (F8)' }).click(); await ate(() => D().locator('.vb-e').textContent(), s => s.startsWith('Parado na linha'), 'parou'); await D().getByRole('button', { name: 'Passo a passo (F8)' }).click(); await ate(() => D().locator('.vb-n .aq').count(), 1, 'linha atual marcada'); await D().getByRole('button', { name: 'Continuar' }).click(); await ate(() => D().locator('.vb-e').textContent(), 'Preenche terminou', 'continuou até o fim');
  await D().locator('.vb-n button').nth(3).click(); await cod().click(); await D().getByRole('button', { name: 'Executar (F5)' }).click(); await ate(() => D().locator('.vb-e').textContent(), s => /linha 4.*i = 1/.test(s), 'ponto de parada mostra variáveis'); await D().locator('.vb-n button').nth(3).click(); await D().getByRole('button', { name: 'Continuar' }).click(); await ate(() => D().locator('.vb-e').textContent(), 'Preenche terminou', 'fim depois da parada');
  await fecha(); await ate(async () => (await ler('A1:A6')).map(l => l[0]), [1, 4, 9, 16, 25, 55], 'células escritas pela macro'); const e = await est('A6'); confere(e.neg === true && /ffff00/i.test(e.fundo) && e.fmt === '0.00', 'formato pela macro: ' + JSON.stringify(e));
  // Erro com número da linha
  await mod('Módulo2', 'Sub Quebra()\n    Dim x\n    x = 1 / 0\nEnd Sub\nFunction Dobro(n)\n    Dobro = n * 2\nEnd Function\nSub Usa()\n    Range("C1").Value = Dobro(21)\n    Call Preenche\nEnd Sub'); confere(/Módulo2, linha 3/.test(await erroDe('Quebra')), 'erro diz módulo e linha'); await roda('Usa'); await ate(() => val('C1'), 42, 'função de outro procedimento');
  // Objetos: planilhas, Find, classificar, copiar, linhas, nomes, WorksheetFunction, With, On Error, matrizes
  await nova(); await mod('Módulo3', `Sub Objetos()
    Dim ws As Worksheet, c As Range, v, t As Double, d As Object
    Set ws = ActiveSheet
    ws.Range("A1:C1").Value = Array("Nome", "Qtd", "Grupo")
    ws.Range("A2:C2").Value = Array("Beto", 3, "x")
    ws.Range("A3:C3").Value = Array("Ana", 7, "y")
    ws.Range("A4:C4").Value = Array("Caio", 5, "x")
    ws.Range("A1:C4").Sort Key1:=ws.Range("B1"), Order1:=xlDescending, Header:=xlYes
    ws.Range("E1").Value = ws.Cells(Rows.Count, 1).End(xlUp).Row
    Set c = ws.Range("A:A").Find("Caio")
    ws.Range("E2").Value = c.Address
    For Each c In ws.Range("B2:B4")
        t = t + c.Value
    Next c
    ws.Range("E3").Value = t
    ws.Range("E4").Value = WorksheetFunction.Max(ws.Range("B2:B4"))
    v = ws.Range("A2:B4").Value
    ws.Range("E5").Value = UBound(v, 1) & "-" & v(1, 1)
    ws.Range("A1:C1").Copy Destination:=ws.Range("G1")
    ws.Rows("1:1").Insert
    Set d = CreateObject("Scripting.Dictionary")
    d("a") = 1
    d("b") = 2
    ws.Range("E8").Value = d.Count
    On Error Resume Next
    t = 1 / 0
    ws.Range("E9").Value = Err.Number
    On Error GoTo 0
    ws.Range("E10").Value = Format(DateSerial(2026, 2, 5), "dd/mm/yyyy")
    ws.Columns("A:A").ColumnWidth = 30
    Worksheets.Add After:=Sheets(Sheets.Count)
    ActiveSheet.Name = "Da macro"
    ActiveSheet.Range("A1").Value = ThisWorkbook.Sheets.Count
    ws.Activate
End Sub`); await roda('Objetos'); await ate(async () => (await ler('A2:C5')).map(l => l.join('|')), ['Nome|Qtd|Grupo', 'Ana|7|y', 'Caio|5|x', 'Beto|3|x'], 'classificou e inseriu linha');
  confere((await ler('E2:E6')).map(l => l[0]).join('|') === '4|$A$3|15|7|3-Ana', 'objetos: ' + JSON.stringify(await ler('E2:E6'))); confere((await ler('E8:E9')).map(l => l[0]).join() === '2,11', 'Dictionary e Err'); await ate(() => val('E10', 'texto'), '05/02/2026', 'Format e DateSerial'); await ate(() => val('G2'), 'Nome', 'copiou'); await ate(() => M('M.abas.map(a => a.nome).includes("Da macro")'), true, 'planilha criada pela macro');
  // MsgBox e InputBox
  await mod('Módulo4', 'Sub Pergunta()\n    Dim s\n    s = InputBox("Quanto?", "Valor")\n    If MsgBox("Gravar " & s & "?", vbYesNo, "Confirma") = vbYes Then Range("K1").Value = s\nEnd Sub'); await clicar('macros'); await D().getByLabel('Macros').selectOption({ label: 'Pergunta (Módulo4)' }); await dlg({}); await D().locator('[name="v"]').fill('77'); await dlg({}); await D().getByText('Gravar 77?').waitFor(); await dlg({}); await ate(async () => String(await val('K1')), '77', 'InputBox e MsgBox');
  // Gravador, com e sem referência relativa
  await nova(); await cd('macro-gravar', { n: 'Gravada', d: 'teste' }); await sel('B2'); await poe('B2', 'Olá'); await clicar('negrito'); await poe('B3', '=2+3'); await clicar('macro-gravar'); await aviso('Macro Gravada gravada'); const g = (await q('macros')).modulos.find(m => m.nome === 'Módulo1').codigo; confere(/Range\("B2"\)\.Value = "Olá"/.test(g) && /Font\.Bold = True/.test(g) && /FormulaLocal = "=2\+3"/.test(g), 'código gravado: ' + g.slice(-300)); await nova(); await roda('Gravada'); await ate(async () => (await ler('B2:B3')).map(l => l[0]), ['Olá', 5], 'a macro gravada repete'); confere((await est('B2')).neg === true, 'negrito repetido');
  await clicar('macro-relativa'); await sel('D4'); await cd('macro-gravar', { n: 'Rel' }); await poe('D4', 'r'); await clicar('macro-gravar'); await clicar('macro-relativa'); await sel('F6'); await roda('Rel'); await ate(() => val('F6'), 'r', 'referência relativa');
  // Atribuir a uma forma e clicar
  await op({ op: 'objeto', valor: { tipo: 'forma', forma: 'rect', l: 9, c: 1, dx: 0, dy: 0, w: 120, h: 50, texto: 'Rodar' } }); const id = await M('M.obj.at(-1).id'), ob = page.locator(`.obj[data-o="${id}"]`); await ob.click(); await cd('macro-atribuir', { m: 'Módulo2.Usa' }); await ate(() => M(`M.obj.find(o => o.id === ${id}).macro`), 'Módulo2.Usa', 'macro atribuída'); await sel('H1'); await ob.click(); await ate(() => val('C1'), 42, 'clicar na forma executa');
  // Evento da planilha
  const cn = (await q('macros')).codinomes[await M('G.aba')]; await mod(cn, 'Private Sub Worksheet_Change(ByVal Target As Range)\n    If Target.Address = "$J$1" Then Range("J2").Value = Target.Value * 10\nEnd Sub'); await sel('J1'); await page.keyboard.type('6'); await page.keyboard.press('Enter'); await ate(() => val('J2'), 60, 'Worksheet_Change'); await shot('macros');
  // .xlsm: projeto gravado, lido por nós e com a estrutura certa; bloqueio ao abrir
  const r = await page.evaluate(async () => (await import('/shared/so.js')).call('exportar', { modelo: { sessao: __planilha.G.ses }, formato: 'xlsm', titulo: 'T' })), arq = join(data, 'macros.xlsm'); writeFileSync(arq, Buffer.from(r.dados, 'base64'));
  const p = python(`import zipfile,re\nz=zipfile.ZipFile(sys.argv[1]);b=z.read('xl/vbaProject.bin')\nprint(json.dumps(dict(cfb=b[:8].hex(),dir=('dir'.encode('utf-16le') in b),ct='macroEnabled' in z.read('[Content_Types].xml').decode(),pasta=re.findall('codeName="([^"]+)"',z.read('xl/workbook.xml').decode()),abas=[re.findall('codeName="([^"]+)"',z.read(n).decode()) for n in sorted(z.namelist()) if n.startswith('xl/worksheets/sheet')])))`, arq); confere(p.cfb === 'd0cf11e0a1b11ae1' && p.dir && p.ct && p.pasta.length === 1 && p.abas.every(a => a.length === 1), 'projeto no arquivo: ' + JSON.stringify(p));
  const antes = (await q('macros')).modulos.filter(m => m.codigo).map(m => m.nome + m.codigo.length).sort().join(); await arquivo(() => clicar('importar'), arq); await aviso('Este arquivo tem macros'); const m2 = (await q('macros')).modulos; confere(m2.filter(m => m.codigo).map(m => m.nome + m.codigo.length).sort().join() === antes, 'módulos relidos: ' + JSON.stringify(m2.map(m => [m.nome, m.codigo.length])));
  await nova(); const p1 = page.evaluate(async () => (await import('/planilha/macros.js')).roda('Usa')); await D().getByText('Este arquivo veio com macros').waitFor(); await dlg({}, false); await p1; await page.waitForTimeout(200); confere(await val('C1') === null || await val('C1') === '', 'sem habilitar não executa'); await clicar('macro-habilitar'); await dlg({}); await ate(() => page.evaluate(() => __planilha.G.macroBloq), null, 'habilitada'); await roda('Usa'); await ate(() => val('C1'), 42, 'depois de habilitar executa');
  // Excluir módulo e desfazer
  await op({ op: 'excluirModulo', nome: 'Módulo4' }); confere(!(await q('macros')).modulos.some(m => m.nome === 'Módulo4'), 'módulo excluído'); await clicar('desfazer'); await ate(async () => (await q('macros')).modulos.some(m => m.nome === 'Módulo4'), true, 'desfazer traz o módulo');
  // Suplemento: as macros valem em outra pasta
  const xlam = arq.replace(/[^\\/]*$/, 'Minhas.xlam'); confere(python(`import zipfile
a=zipfile.ZipFile(sys.argv[1]);b=zipfile.ZipFile(sys.argv[2],'w')
for n in a.namelist():
  d=a.read(n)
  if n=='[Content_Types].xml': d=d.replace(b'application/vnd.ms-excel.sheet.macroEnabled.main+xml',b'application/vnd.ms-excel.addin.macroEnabled.main+xml')
  b.writestr(n,d)
b.close();print(json.dumps(b'addin' in zipfile.ZipFile(sys.argv[2]).read('[Content_Types].xml')))`, arq, xlam) === true, 'arquivo de suplemento .xlam'); await clicar('suplementos'); await arquivo(() => D().getByRole('button', { name: /Adicionar arquivo/ }).click(), xlam); await ate(() => D().getByText('Minhas.xlam').count(), 1, 'suplemento .xlam na lista'); await shot('suplementos'); await fecha(); await clicar('novo'); await page.locator('.modelos button', { hasText: 'Em branco' }).click(); await ate(async () => (await q('macros')).modulos.filter(m => m.codigo).length, 0, 'pasta nova sem macro'); await roda('Usa'); await ate(() => val('C1'), 42, 'macro do suplemento'); await clicar('suplementos'); await D().getByRole('button', { name: 'Remover' }).click(); await ate(() => D().getByText('Minhas.xlam').count(), 0, 'suplemento removido'); await fecha();
  // Laço sem fim: interromper
  await mod('Módulo1', 'Sub Eterno()\n    Do\n        DoEvents\n    Loop\nEnd Sub'); const pe = erroDe('Eterno'); await page.waitForTimeout(300); await clicar('macro-parar'); confere((await pe) !== '', 'interrompida');
  // Suplementos COM: só a lista do que está instalado, com o motivo de não rodarem aqui
  await clicar('suplementos-com'); const dc = page.locator('dialog[open]').last(); await dc.getByText('só funcionam nele').waitFor(); const tc = await dc.textContent(); confere(/Nenhum suplemento COM instalado para o Excel/.test(tc) || await dc.locator('.supl-com-item').count() > 0, 'lista de suplementos COM: ' + tc.slice(0, 200)); await shot('suplementos-com'); await dc.getByRole('button', { name: 'Fechar' }).last().click();
});
