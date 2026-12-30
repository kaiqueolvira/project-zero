// Formulários de macro (UserForm): desenho pela tela, controles, eventos, janela aberta por macro, recusa de fechar, New, erro com linha e volta do arquivo.
import { plan } from './planilha.util.mjs'; import { python } from './util.mjs'; import { join } from 'node:path'; import { writeFileSync } from 'node:fs';
await plan('formulario', async ({ page, clicar, dlg, confere, shot, q, op, ate, nova, data, ler, val, aviso, tolera }) => {
  const J = JSON.stringify, D = () => page.locator('dialog[open]').last(), cod = () => D().getByLabel('Código', { exact: true }), est = () => D().locator('.vb-e').textContent(), U = n => page.locator(`dialog.uf[data-form="${n}"]`).last(), ct = (f, n) => U(f).locator(`[data-ctl="${n}"]`), en = (f, n) => ct(f, n).locator('xpath=descendant-or-self::*[self::input or self::select or self::textarea]').first();
  const mod = async (nome, codigo, x = {}) => op({ op: 'modulo', nome, codigo, ...x }), roda = n => page.evaluate(async n => (await import('/planilha/macros.js')).roda(n).then(() => 'ok', e => e.message), n), v = async r => { const l = await ler(r); return l?.length ? l : [[]]; };
  // ---------- desenho ----------
  await clicar('macro-editor'); await D().getByRole('button', { name: 'Novo formulário' }).click(); await D().locator('.uf-d').waitFor(); const p = n => D().locator('.uf-p').getByLabel(n, { exact: true }), novo = k => D().locator(`[data-novo=${k}]`).click(), muda = async (n, t) => { await p(n).fill(String(t)); await p(n).press('Tab'); await page.waitForTimeout(60); };
  await muda('Título', 'Cadastro'); await muda('Largura', 260); await muda('Altura', 200); await novo('rotulo'); await muda('Texto', 'Nome:'); await novo('texto'); await muda('Nome', 'txtNome'); await muda('Esquerda', 90); await muda('Topo', 12);
  await novo('combo'); await muda('Nome', 'cboCidade'); await muda('Esquerda', 90); await muda('Topo', 40); await muda('Itens (um por linha)', 'Santos\nRecife'); await novo('caixa'); await muda('Nome', 'chkAtivo'); await muda('Texto', 'Ativo'); await muda('Esquerda', 90); await muda('Topo', 68); await novo('lista'); await muda('Nome', 'lstTudo'); await muda('Esquerda', 90); await muda('Topo', 92); await muda('Altura', 60); await novo('botao'); await muda('Nome', 'cmdGravar'); await muda('Texto', 'Gravar'); await muda('Esquerda', 90); await muda('Topo', 164);
  // arrastar, redimensionar e teclado
  const n = D().locator('.uf-d [data-ctl=cmdGravar]'), b = await n.boundingBox(); await page.mouse.move(b.x + 20, b.y + 10); await page.mouse.down(); await page.mouse.move(b.x + 60, b.y + 10, { steps: 4 }); await page.mouse.up(); await ate(() => p('Esquerda').inputValue(), '120', 'arrastar move 30 pontos'); const h = await D().locator('.uf-h').boundingBox(); await page.mouse.move(h.x + 4, h.y + 4); await page.mouse.down(); await page.mouse.move(h.x + 28, h.y + 4, { steps: 3 }); await page.mouse.up(); await ate(() => p('Largura').inputValue(), '90', 'a alça alarga 18 pontos'); await page.keyboard.press('ArrowLeft'); await ate(() => p('Esquerda').inputValue(), '117', 'seta move');
  await p('Nome').fill('txtNome'); await p('Nome').press('Tab'); await aviso('já existe um controle'); await ate(() => p('Nome').inputValue(), 'cmdGravar', 'nome repetido recusado'); await shot('form-desenho'); await n.dblclick(); await ate(() => cod().inputValue(), s => /Private Sub cmdGravar_Click\(\)\n\s+\nEnd Sub/.test(s), 'duplo clique cria o evento');
  // ---------- código e execução ----------
  await cod().fill(`Dim quantos As Long
Private Sub UserForm_Initialize()
    lstTudo.AddItem "um"
    lstTudo.AddItem "dois"
    cboCidade.AddItem "Natal"
    Me.txtNome = "Ana"
    cmdGravar.Enabled = False
End Sub
Private Sub chkAtivo_Click()
    cmdGravar.Enabled = chkAtivo.Value
End Sub
Private Sub txtNome_Change()
    Me.Caption = "Cadastro de " & txtNome.Text
End Sub
Private Sub lstTudo_Click()
    Range("D1").Value = lstTudo.ListIndex & ":" & lstTudo.Value
End Sub
Private Sub cmdGravar_Click()
    quantos = quantos + 1
    Dim l As Long
    l = quantos
    Cells(l, 1).Value = txtNome.Value
    Cells(l, 2).Value = Me.Controls("cboCidade").Value
    Cells(l, 3).Value = chkAtivo.Value
    If quantos = 2 Then Unload Me
End Sub
Private Sub UserForm_QueryClose(Cancel As Integer, CloseMode As Integer)
    If CloseMode = 0 And quantos = 0 Then Cancel = True
End Sub`); await D().getByRole('button', { name: 'Executar (F5)' }).click(); await U('UserForm1').waitFor(); await ate(() => U('UserForm1').locator('header b').textContent(), 'Cadastro de Ana', 'Initialize e Change'); confere(await ct('UserForm1', 'lstTudo').locator('option').count() === 2 && await ct('UserForm1', 'cmdGravar').isDisabled(), 'listas e botão desligado');
  await U('UserForm1').getByTitle('Fechar').click(); await page.waitForTimeout(250); confere(await U('UserForm1').isVisible(), 'QueryClose recusa fechar'); await en('UserForm1', 'txtNome').fill('Beto'); await en('UserForm1', 'cboCidade').fill('Recife'); await en('UserForm1', 'chkAtivo').check(); await ate(() => ct('UserForm1', 'cmdGravar').isDisabled(), false, 'a caixa liga o botão'); await en('UserForm1', 'lstTudo').selectOption('dois'); await shot('form-aberto'); await ct('UserForm1', 'cmdGravar').click(); await ate(async () => (await v('A1:D1'))[0], x => x[0] === 'Beto' && x[1] === 'Recife' && x[2] === true && x[3] === '1:dois', 'grava na planilha'); await en('UserForm1', 'txtNome').fill('Caio'); await ct('UserForm1', 'cmdGravar').click(); await ate(() => page.locator('dialog.uf').count(), 0, 'Unload Me fecha'); await ate(est, 'UserForm1 fechado', 'editor livre de novo'); confere((await v('A2'))[0][0] === 'Caio', 'segunda linha'); await dlg({}); await ate(() => page.locator('dialog[open]').count(), 0, 'editor fechado');
  // ---------- aberto por macro ----------
  await mod('Chama', `Sub Abre()
    UserForm1.txtNome.Value = "Duda"
    UserForm1.Show
    Range("F1").Value = "depois"
End Sub
Sub Solto()
    Dim f As New UserForm1
    f.txtNome.Text = "Nova"
    f.Show vbModeless
    Range("F2").Value = f.Controls.Count
End Sub`); const r = roda('Chama.Abre'); await U('UserForm1').waitFor(); confere((await v('F1'))[0][0] == null && await en('UserForm1', 'txtNome').inputValue() === 'Duda', 'a macro espera o formulário'); await en('UserForm1', 'chkAtivo').check(); await ct('UserForm1', 'cmdGravar').click(); await ate(async () => (await v('A1'))[0][0], 'Duda', 'primeira'); await U('UserForm1').getByTitle('Fechar').click(); confere(await r === 'ok' && (await v('F1'))[0][0] === 'depois', 'e segue depois de fechar');
  confere(await roda('Chama.Solto') === 'ok' && (await v('F2'))[0][0] === 6 && await en('UserForm1', 'txtNome').inputValue() === 'Nova', 'sem prender a tela: a macro termina com ele aberto'); await en('UserForm1', 'chkAtivo').check(); await ct('UserForm1', 'cmdGravar').click(); await ct('UserForm1', 'cmdGravar').click(); await ate(() => page.locator('dialog.uf').count(), 0, 'fecha sozinho');
  // ---------- outros controles, erro com linha e recusas ----------
  await mod('Painel', 'Private Sub SpinButton1_Change()\n    Label1.Caption = SpinButton1.Value\nEnd Sub\nPrivate Sub OptionButton2_Click()\n    Label1.Caption = "dois"\nEnd Sub\nPrivate Sub ScrollBar1_Change()\n    Label1.Caption = "r" & ScrollBar1.Value\nEnd Sub\nPrivate Sub CommandButton1_Click()\n    x = 1\n    y = Range("ZZ").NaoExiste\nEnd Sub', { tipo: 'formulario', form: { titulo: 'Painel', w: 240, h: 160, ctl: [['Label1', 'rotulo', 10], ['SpinButton1', 'girar', 30], ['OptionButton1', 'opcao', 64], ['OptionButton2', 'opcao', 84], ['ScrollBar1', 'rolagem', 104], ['CommandButton1', 'botao', 126]].map(([nome, tipo, y]) => ({ nome, tipo, x: 10, y, w: 100, h: 18, txt: nome, ...(tipo === 'girar' ? { max: 2, h: 30, w: 20 } : {}) })) } });
  const s = roda('Painel.Show'); await U('Painel').waitFor(); const L = () => ct('Painel', 'Label1').textContent(); for (let i = 0; i < 3; i++) await ct('Painel', 'SpinButton1').getByLabel('Aumentar').click(); await ate(L, '2', 'rotação para no máximo'); await ct('Painel', 'SpinButton1').getByLabel('Diminuir').click(); await ate(L, '1', 'e desce'); await en('Painel', 'OptionButton1').check(); await en('Painel', 'OptionButton2').check(); await ate(L, 'dois', 'opção'); confere(!await en('Painel', 'OptionButton1').isChecked(), 'uma opção por vez'); await en('Painel', 'ScrollBar1').fill('40'); await ate(L, 'r40', 'barra de rolagem'); await ct('Painel', 'CommandButton1').click(); await aviso('Painel, linha 12'); await shot('form-painel'); await U('Painel').getByTitle('Fechar').click(); await s;
  tolera('400 (Bad Request)'); tolera('nome de controle inválido'); confere(/inválido ou repetido/.test(await op({ op: 'modulo', nome: 'Ruim', tipo: 'formulario', codigo: '', form: { w: 200, h: 100, ctl: [{ nome: 'a', tipo: 'texto', x: 0, y: 0, w: 50, h: 20 }, { nome: 'A', tipo: 'texto', x: 0, y: 0, w: 50, h: 20 }] } }).then(() => '', x => x.message)), 'controles repetidos recusados');
  // ---------- volta do arquivo ----------
  await clicar('salvar-como'); await page.locator('dialog[open] [name=nome]').waitFor(); await dlg({ nome: 'ComForm' }); await ate(() => page.evaluate(() => document.title), t => /ComForm/.test(t), 'salvo'); const l = await page.evaluate(async () => { const { call } = await import('/shared/so.js'); return call('macros', { nome: 'ComForm' }); }); confere(l.modulos.filter(m => m.tipo === 'formulario').map(m => m.nome).sort().join() === 'Painel,UserForm1' && l.modulos.find(m => m.nome === 'UserForm1').form.ctl.length === 6 && l.modulos.some(m => m.nome === 'Chama'), 'desenho e código voltam do arquivo: ' + J(l.modulos.map(m => [m.nome, m.tipo])));
  const ex = await page.evaluate(async () => { const { call } = await import('/shared/so.js'); return call('exportar', { modelo: { sessao: __planilha.G.ses }, formato: 'xlsm', titulo: 'ComForm' }); }), fx = join(data, 'ComForm.xlsm'); writeFileSync(fx, Buffer.from(ex.dados, 'base64')); const z = python(`import zipfile,openpyxl\nf=sys.argv[1]\nb=zipfile.ZipFile(f).read('xl/vbaProject.bin')\nw=openpyxl.load_workbook(f,keep_vba=True);print(json.dumps([b'Chama' in b,b'UserForm1' in b,w.active['A1'].value]))`, fx); confere(z[0] && z[1] && z[2] != null, 'arquivo com macros lido por outra biblioteca, com o formulário dentro do projeto VBA: ' + J(z));
});
