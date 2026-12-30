// Módulos: linguagem, objetos do banco, depurador, classes e código de formulário.
import { bd } from './banco.util.mjs'; import { writeFileSync } from 'node:fs'; import { join } from 'node:path';
await bd('codigo', async ({ bloco, page, clicar, dlg, confere, shot, B, um, ate, abre, marca, omenu, cd, calma, q, lido, aviso, data }) => {
  const grava = (n, t) => { const p = join(data, n); writeFileSync(p, t); return p; };
  const mod = async (n, codigo, x = {}) => { await q('guardar', { tipo: 'modulo', objeto: n, dados: { codigo, ...x } }); await page.evaluate(() => __banco.atualiza()); }; const cham = (p, ...a) => page.evaluate(async ([p, a]) => { const m = await import('/banco/modulo.js'); try { return await m.chamaProc(p, a, {}); } catch (e) { return 'ERRO ' + e.message; } }, [p, a]); const saida = () => page.locator('.cod-o').innerText(); const im = async t => { const i = page.getByLabel('Comando imediato'); await i.fill(t); await i.press('Enter'); await calma(150); }; const poe = async t => { const c = page.locator('.cod-t'); await c.fill(t); await calma(60); };
  await bloco('linguagem', async () => {
    await mod('Contas', `Const TAXA = 0.1
Enum Nivel
  baixo = 1
  alto
End Enum
Function Fatorial(n)
  If n <= 1 Then Fatorial = 1 Else Fatorial = n * Fatorial(n - 1)
End Function
Function Soma(ParamArray p())
  Dim x
  For Each x In p: Soma = Soma + x: Next
End Function
Function Laços()
  Dim i, s
  For i = 10 To 1 Step -3: s = s & i & ";": Next
  Do Until i > 5: i = i + 2: Loop
  Select Case i
    Case 1 To 3: s = s & "a"
    Case Is > 5: s = s & "b"
  End Select
  Laços = s
End Function
Function Falha()
  On Error GoTo Trata
  Dim z: z = 1 / 0
  Exit Function
Trata:
  Falha = Err.Number & ":" & Err.Description
End Function
Function Imposto(v): Imposto = Round(v * TAXA * alto, 2): End Function
Function Matriz()
  Dim a(1 To 3, 2) As Integer, d
  a(2, 1) = 7
  Set d = CreateObject("Scripting.Dictionary")
  d("x") = a(2, 1): d.Add "y", UBound(a, 2)
  Matriz = d("x") + d("y") & Join(Split("a-b", "-"), "+") & Format(5, "0,00")
End Function`); const r = [await cham('Fatorial', 6), await cham('Soma', 1, 2, 3.5), await cham('Laços'), await cham('Contas.Falha'), await cham('Imposto', 100), await cham('Matriz')]; confere(JSON.stringify(r) === JSON.stringify([720, 6.5, '10;7;4;1;b', '11:divisão por zero', 20, '9a+b5,00']), 'linguagem: ' + JSON.stringify(r)); confere(/não foi declarado|não encontrado/.test(await cham('Contas.Soma2')), 'procedimento que não existe avisa');
  });
  await bloco('objetos do banco', async () => {
    await mod('Dados', `Function Aumenta(p)
  Dim rs: Set rs = CurrentDb.OpenRecordset("Produtos")
  Do While Not rs.EOF
    rs.Edit
    rs!Preco = rs!Preco * p
    rs.Update
    Aumenta = Aumenta + 1
    rs.MoveNext
  Loop
  rs.Close
End Function
Sub Inclui()
  Dim rs: Set rs = CurrentDb.OpenRecordset("Clientes")
  rs.AddNew: rs!Nome = "Do código": rs.Fields("Cidade") = "Natal": rs.Update
  rs.FindFirst "[Nome]='Do código'"
  If Not rs.NoMatch Then TempVars("achou") = rs!Cidade
End Sub
Sub Apaga()
  CurrentDb.Execute "DELETE FROM Clientes WHERE Nome='Do código'"
End Sub
Function Busca(): Busca = DLookup("[Produto]", "Produtos", "[ID]=2"): End Function
Sub Tela()
  DoCmd.OpenForm "Clientes", , , "[ID]=2"
  Forms!Clientes!Cidade = "Pelo código"
  Forms("Clientes").Dirty = False
  TempVars!nome = Forms!Clientes!Nome
  Forms!Clientes!UF.Visible = False
End Sub`); const t = await um('SELECT SUM(Preco) FROM Produtos'); confere(await cham('Aumenta', 2) === 6, 'percorre os registros'); confere(Math.abs(await um('SELECT SUM(Preco) FROM Produtos') - t * 2) < .05, 'Recordset altera'); await cham('Inclui'); confere(await B('B.temp.achou') === 'Natal' && await um("SELECT COUNT(*) FROM Clientes WHERE Nome='Do código'") === 1, 'AddNew e FindFirst'); await cham('Apaga'); confere(await um("SELECT COUNT(*) FROM Clientes WHERE Nome='Do código'") === 0, 'CurrentDb.Execute'); confere(await cham('Busca') === await um('SELECT Produto FROM Produtos WHERE ID=2'), 'DLookup no código'); confere(await cham('Tela') === null, 'DoCmd'); await ate(() => um('SELECT Cidade FROM Clientes WHERE ID=2'), 'Pelo código', 'Forms!Clientes!Cidade grava'); confere(await B('B.temp.nome') === await um('SELECT Nome FROM Clientes WHERE ID=2') && await page.locator('.fmv .ct[data-campo=UF]').isHidden(), 'lê o controle e muda Visible'); await clicar('fechar');
    await mod('Conta', `Private saldo As Double\nPublic Nome As String\nPrivate Sub Class_Initialize(): saldo = 5: End Sub\nPublic Property Get Total(): Total = saldo: End Property\nPublic Property Let Total(v): saldo = v: End Property\nPublic Sub Deposita(v): saldo = saldo + v: End Sub`, { classe: true }); await mod('UsaClasse', `Function Prova()\n Dim c As New Conta, d: Set d = New Conta\n c.Deposita 10: c.Nome = "Ana": d.Total = 1\n Prova = c.Total & c.Nome & d.Total\nEnd Function`); confere(await cham('Prova') === '15Ana1', 'módulo de classe: ' + await cham('Prova')); await page.evaluate(async () => (await import('/banco/macro.js')).roda([{ a: 'codigo', proc: 'Fatorial', args: '2+2' }], {})); confere(await B('B.temp.Resultado') === 24, 'macro ExecutarCódigo');
  });
  await bloco('editor e depurador', async () => {
    await clicar('c-modulo'); const ls = page.locator('.cod-t'); await poe('Sub Passos()\n    Dim i, t\n    For i = 1 To 3\n        t = t + Dobro(i)\n    Next\n    Debug.Print "total " & t\nEnd Sub\n\nFunction Dobro(x)\n    Dobro = x * 2\nEnd Function\n'); confere(await page.locator('.cod-p b').count() > 5 && await page.locator('.cod-g button').count() >= 11, 'cores e números de linha'); await clicar('cod-verificar'); await ate(() => page.locator('.cod-e').innerText(), 'Sem erros de escrita', 'verificar'); confere((await page.getByLabel('Procedimento').locator('option').allInnerTexts()).join() === '(geral),Passos,Dobro', 'lista de procedimentos'); await page.getByLabel('Procedimento').selectOption({ label: 'Passos' }); await clicar('cod-executar'); await ate(saida, s => /total 12/.test(s), 'executa e escreve na janela imediata');
    await page.locator('.cod-g [data-l="4"]').click(); await page.getByLabel('Procedimento').selectOption({ label: 'Passos' }); await page.evaluate(() => { __banco.at.executa(); }); await ate(() => page.locator('.cod-e').innerText(), 'Parado na linha 4', 'ponto de interrupção'); confere(/i = 1/.test(await page.getByLabel('Variáveis').innerText()), 'variáveis locais'); await shot('depurador'); await clicar('cod-passo'); await ate(() => page.locator('.cod-e').innerText(), 'Parado na linha 10', 'entra na função'); confere(/Dobro[\s\S]*Passos/.test(await page.getByLabel('Pilha de chamadas').innerText()), 'pilha'); await im('? x * 100'); confere(/\n?100\s*$/.test(await saida()), 'janela imediata lê a variável parada'); await clicar('cod-sair'); await ate(() => page.locator('.cod-e').innerText(), s => /linha [45]/.test(s), 'sai do procedimento'); await clicar('cod-sobre'); await ate(() => page.locator('.cod-e').innerText(), s => /Parado na linha/.test(s), 'passa por cima'); await clicar('cod-limpa-pontos'); await clicar('cod-parar'); await ate(() => B('!!v.rodando'), false, 'redefinir'); await im('Debug.Print Dobro(21)'); confere(/42/.test(await saida()), 'comando na janela imediata'); await page.evaluate(() => { __banco.at.ed.vai(2); }); await clicar('cod-ponto'); confere(await page.locator('.cod-g .pt').count() === 1, 'marca ponto pelo comando'); await clicar('cod-ponto'); await clicar('cod-comentar'); confere(/\n    ' Dim i, t/.test(await ls.inputValue()), 'comenta a linha'); await clicar('cod-comentar'); confere(/\n    Dim i, t/.test(await ls.inputValue()), 'descomenta'); await cd('cod-localizar', { d: 'Dobro', p: 'Duplo', t: true }); confere((await ls.inputValue()).match(/Duplo/g).length === 3, 'substituir tudo'); await clicar('cod-imediata'); confere(await page.locator('.cod-i').isHidden(), 'esconde a janela imediata'); await clicar('cod-imediata'); await clicar('cod-referencia'); await page.getByLabel('Buscar na referência').fill('findfirst'); await page.locator('dialog[open] .btn', { hasText: 'FindFirst' }).first().waitFor(); await dlg(); const [d] = await Promise.all([page.waitForEvent('download'), clicar('cod-exportar')]); confere(/\.bas$/.test(d.suggestedFilename()), 'exporta .bas'); const f = grava('m.bas', 'Attribute VB_Name = "X"\r\nSub Veio()\r\nEnd Sub\r\n'); const [ch] = await Promise.all([page.waitForEvent('filechooser'), clicar('cod-importar')]); await ch.setFiles(f); await ate(() => ls.inputValue(), 'Sub Veio()\nEnd Sub\n', 'importa .bas');
    await poe('Sub Erro()\n  x = (1 +\nEnd Sub'); await clicar('cod-verificar'); await ate(() => page.locator('.cod-p .er').count(), 1, 'erro de escrita marca a linha'); await aviso(/Linha 2/); await poe('Sub Ok()\n  MsgBox "Olá"\nEnd Sub\n'); await cd('salvar', { n: 'Salvo' }); confere(/MsgBox/.test((await q('objeto', { tipo: 'modulo', objeto: 'Salvo' })).dados.codigo), 'gravado no banco'); await clicar('cod-executar'); await ate(lido, v => /Procedimento/.test(v), 'cursor fora de um procedimento: pergunta qual'); await dlg({ p: 'Ok' }); await ate(lido, v => /Olá/.test(v), 'MsgBox'); await dlg(); await clicar('fechar'); confere(await page.locator('.ob[data-o="modulo:Salvo"]').count() === 1, 'aparece no painel'); await clicar('c-classe'); confere(/Classe/.test(await page.locator('.cod-b').innerText()), 'módulo de classe'); await page.evaluate(() => { __banco.at.sujo = false; }); await clicar('fechar');
  });
  await bloco('código do formulário', async () => {
    const d = (await q('objeto', { tipo: 'formulario', objeto: 'Clientes' })).dados; d.eventos = { aoAtual: [{ a: 'variavel', nome: 'atual', expr: '[ID]*10' }] }; d.det.objs.push({ id: 'bt', nome: 'Muda', tipo: 'botao', txt: 'Muda', x: 420, y: 10, w: 90, h: 28, acoes: [{ a: 'se', se: '[ID]=1', dentro: [{ a: 'valor', campo: 'Cidade', expr: '"Convertida"' }, { a: 'salvar' }], senao: [] }] }); await q('guardar', { tipo: 'formulario', objeto: 'Clientes', dados: d }); await page.evaluate(() => __banco.atualiza()); await marca('formulario', 'Clientes'); await omenu('o-design'); await clicar('d-converter'); { let n = 1; for (const b of [d.cab, d.det, d.rod]) for (const o of b?.objs ?? []) n += (o.acoes?.length ? 1 : 0) + (Array.isArray(o.aoMudar) && o.aoMudar.length ? 1 : 0) + Object.values(o.ev ?? {}).filter(x => Array.isArray(x) && x.length).length; await aviso(new RegExp(n + ' macros convertidas')); } await clicar('d-codigo'); const t = await page.locator('.cod-t').inputValue(); confere(/Private Sub Form_Current\(\)[\s\S]*TempVars\("atual"\)/.test(t) && /Private Sub Muda_Click\(\)[\s\S]*DoCmd\.valor/.test(t), 'exibir código traz os eventos'); await poe(t.replace('End Sub', '    TempVars("extra") = Me!Nome & Vezes(3)\nEnd Sub') + '\nFunction Vezes(n)\n    Vezes = n * 2\nEnd Function\n\nPrivate Sub Form_BeforeUpdate()\n    If Me!Nome = "Ruim" Then Cancel = True\nEnd Sub\n'); await shot('codigo-form'); await clicar('salvar'); await clicar('fechar'); await ate(() => B('v.kind'), 'des', 'volta ao design'); await clicar('ver-dados'); const nm = await um('SELECT Nome FROM Clientes ORDER BY ID LIMIT 1'); await ate(() => B('[B.temp.atual, B.temp.extra]'), [10, nm + '6'], 'evento em código com função do módulo'); await page.locator('.fmv button', { hasText: 'Muda' }).click(); await ate(() => um('SELECT Cidade FROM Clientes WHERE ID=1'), 'Convertida', 'botão convertido em código'); await page.locator('.fmv .ct[data-campo=Nome] input').fill('Ruim'); await page.evaluate(() => import('/shared/so.js').then(m => m.run('r-salvar'))); await calma(400); confere(await um('SELECT Nome FROM Clientes WHERE ID=1') === nm, 'Cancel = True segura a gravação'); await page.evaluate(() => { __so.failed.length = 0; return __banco.at.F.desfazer(); }); await clicar('fechar');
  });
  await bloco('converter macro', async () => { await q('guardar', { tipo: 'macro', objeto: 'Lote', dados: { acoes: [{ a: 'comentario', txt: 'troca' }, { a: 'repetir', n: '3', dentro: [{ a: 'variavel', nome: 'v', expr: '[Vez]*2' }] }, { a: 'se', se: '[v]=6', dentro: [{ a: 'sql', sql: "UPDATE Clientes SET Email='lote' WHERE ID=3" }], senao: [] }] } }); await page.evaluate(() => __banco.atualiza()); await marca('macro', 'Lote'); await omenu('o-design'); await clicar('m-converter'); await ate(() => B('v.kind+v.nome'), 'moduloMacro convertida Lote', 'cria o módulo'); await cham('Lote'); await ate(() => um('SELECT Email FROM Clientes WHERE ID=3'), 'lote', 'o código convertido faz o mesmo'); });
}, 'Vendas', 'Loja', { allowErrors: ['400 (Bad Request)'] });
