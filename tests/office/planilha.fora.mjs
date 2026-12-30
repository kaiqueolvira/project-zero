// O que sai do app pela Planilha: CHAMAR e IDENT.REGISTRO, arquivos, DLL, COM, DDE e Shell. Só com o sim na tela; pelo MCP, nunca.
import { existsSync, readFileSync } from 'node:fs'; import { join } from 'node:path';
process.env.SO_FORA_TESTE = '1'; const { plan } = await import('./planilha.util.mjs');
await plan('fora', async ({ page, clicar, confere, shot, q, op, ate, poe, col, data, tolera }) => {
  const D = () => page.locator('dialog[open]').last(), sim = async re => { await D().getByText(re).first().waitFor(); await D().getByRole('button', { name: 'Permitir' }).click(); }, nao = async re => { await D().getByText(re).first().waitFor(); await D().getByRole('button', { name: 'Cancelar' }).click(); };
  const roda = async n => { await page.evaluate(n => { window.__r = null; import('/planilha/macros.js').then(m => m.roda(n)).then(() => { window.__r = 'ok'; }, e => { window.__r = e.message; }); }, n); }, fim = (e, m) => ate(() => page.evaluate(() => window.__r), e, m);
  // Funções de DLL na célula
  await poe('A1', [['=CALL("kernel32","MulDiv","JJJJ",21,4,2)'], ['=REGISTER.ID("kernel32","MulDiv","JJJJ")'], ['=CALL(A2,A1,2,1)'], ['=CALL("kernel32","lstrlenW","JC%","ação")'], ['=CALL("kernel32","MulDiv","JK",1)']]);
  confere(/N\/[AD]/.test((await col('A1:A1'))[0]) && /VAL/.test((await col('A5:A5'))[0]), 'sem licença não chama: ' + await col('A1:A5'));
  await clicar('funcoes-dll'); await D().getByText('MulDiv em kernel32').waitFor(); await shot('fora-dll'); await nao(/função do Windows/); await page.locator('.toast').getByText('não autorizada').first().waitFor(); confere(/N\/[AD]/.test((await col('A1:A1'))[0]), 'recusou, continua sem valor');
  await clicar('funcoes-dll'); await sim('MulDiv em kernel32'); await sim('lstrlenW em kernel32'); await ate(async () => (await col('A1:A4')).filter((_, i) => i !== 1).map(Number), [42, 84, 4], 'CHAMAR pelo nome, pelo registro e com texto');
  // Macros
  const nada = join(data, 'nota.txt'); await op({ op: 'modulo', nome: 'Fora', codigo: `Private Declare PtrSafe Function MulDiv Lib "kernel32" (ByVal a As Long, ByVal b As Long, ByVal c As Long) As Long
Private Declare PtrSafe Function GetWindowsDirectory Lib "kernel32" Alias "GetWindowsDirectoryA" (ByVal b As String, ByVal n As Long) As Long
Sub Arquivo()
  Dim s As String
  Open "${nada}" For Output As #1
  Print #1, "olá"; 5
  Close #1
  Open "${nada}" For Input As #1
  Line Input #1, s
  Close #1
  Range("C1").Value = s
  Range("C2").Value = FileLen("${nada}")
End Sub
Sub Dll()
  Dim b As String, n As Long
  b = Space(260)
  n = GetWindowsDirectory(b, 260)
  Range("C3").Value = MulDiv(10, 3, 2)
  Range("C4").Value = LCase(Left(b, n))
End Sub
Sub Xml()
  Dim d As Object, x As Object, s As String
  Set d = CreateObject("MSXML2.DOMDocument.6.0")
  d.async = False
  If d.LoadXML("<a><b n='1'>um</b><b n='2'>dois</b></a>") Then
    For Each x In d.documentElement.childNodes
      s = s & x.Text & x.getAttribute("n") & ";"
    Next
  End If
  Range("C5").Value = s
  Range("C6").Value = d.selectNodes("//b").Length
End Sub
Sub Programa()
  Range("C7").Value = Shell("notepad.exe C:\\x y.txt", 1)
End Sub
Sub Conversa()
  Dim c
  c = Application.DDEInitiate("NinguemAqui", "x")
End Sub` });
  await roda('Arquivo'); await nao(/mudar arquivos/); await fim(s => /não autorizou/.test(s ?? ''), 'recusa vira erro da macro'); confere(!existsSync(nada), 'nada foi gravado');
  await roda('Arquivo'); await D().getByText(nada).waitFor(); await shot('fora-arquivo'); await sim(/mudar arquivos/); await fim('ok', 'macro de arquivo'); await ate(() => col('C1:C2'), v => v[0] === 'olá 5 ' && +v[1] === 8, 'leu o que gravou'); confere(readFileSync(nada, 'latin1') === 'olá 5 \r\n', 'arquivo em ANSI, como no VBA');
  await roda('Dll'); await sim('GetWindowsDirectoryA em kernel32'); await fim('ok', 'macro com Declare'); await ate(() => col('C3:C4'), v => +v[0] === 15 && /windows$/.test(v[1]), 'função de DLL e texto devolvido');
  await roda('Xml'); await sim('MSXML2.DOMDocument.6.0'); await fim('ok', 'macro COM'); await ate(() => col('C5:C6'), v => v[0] === 'um1;dois2;' && +v[1] === 2, 'objeto COM: propriedade, método, coleção');
  await roda('Programa'); await D().getByText('notepad.exe').waitFor(); await shot('fora-programa'); await sim(/abrir um programa/); await fim('ok', 'Shell'); const log = readFileSync(join(data, 'planilha', '.fora.log'), 'utf8').trim().split('\n').map(JSON.parse); confere(log.at(-1).executar === 'notepad.exe' && log.at(-1).args === 'C:\\x y.txt', 'sem tela o programa só é anotado');
  tolera('400 (Bad Request)'); tolera('nenhum programa respondeu'); await roda('Conversa'); await sim('NinguemAqui | x'); await fim(s => /nenhum programa respondeu/.test(s ?? ''), 'DDE sem ninguém do outro lado'); await page.evaluate(() => { __so.failed.length = 0; });
});
delete process.env.SO_FORA_TESTE;
await plan('fora', async ({ confere, mcp }) => { for (const a of [{ acao: 'executar', args: { comando: 'notepad.exe' } }, { acao: 'disco', op: 'le', args: { caminho: 'C:\\Windows\\win.ini' } }, { acao: 'dll', args: {} }, { acao: 'com', args: {} }, { acao: 'dde', args: {} }]) { const e = await mcp.tool('fora', a).then(r => JSON.stringify(r), x => x.message); confere(/só com a janela aberta/.test(e), `MCP recusa ${a.acao}: ${e.slice(0, 120)}`); } });
