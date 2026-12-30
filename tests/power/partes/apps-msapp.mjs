// Arquivo .msapp do Power Apps: telas em YAML ou em JSON antigo, imagem, formulário, aviso do que não veio, e o aplicativo rodando.
import { crc32 } from 'node:zlib'; import { parte, assert } from '../comum.mjs'; import { tabelas, atalhos } from './apps-base.mjs';
const PNG = Buffer.from('iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mP8z8BQDwAEhQGAhKmMIQAAAABJRU5ErkJggg==', 'base64');
const zip = o => { const l = [], c = []; let p = 0; for (const [n, x] of Object.entries(o)) { const nome = Buffer.from(n), b = Buffer.from(x), h = Buffer.alloc(30), k = Buffer.alloc(46), s = crc32(b); h.writeUInt32LE(0x04034b50, 0); h.writeUInt16LE(20, 4); h.writeUInt16LE(0x800, 6); h.writeUInt32LE(s, 14); h.writeUInt32LE(b.length, 18); h.writeUInt32LE(b.length, 22); h.writeUInt16LE(nome.length, 26); k.writeUInt32LE(0x02014b50, 0); k.writeUInt16LE(20, 4); k.writeUInt16LE(20, 6); k.writeUInt16LE(0x800, 8); k.writeUInt32LE(s, 16); k.writeUInt32LE(b.length, 20); k.writeUInt32LE(b.length, 24); k.writeUInt16LE(nome.length, 28); k.writeUInt32LE(p, 42); l.push(h, nome, b); c.push(k, nome); p += 30 + nome.length + b.length; } const d = Buffer.concat(c), f = Buffer.alloc(22), n = Object.keys(o).length; f.writeUInt32LE(0x06054b50, 0); f.writeUInt16LE(n, 8); f.writeUInt16LE(n, 10); f.writeUInt32LE(d.length, 12); f.writeUInt32LE(p, 16); return Buffer.concat([...l, d, f]); };
const TELA = `# comentário do Studio
Screens:
  Tela inicial:
    Properties:
      Fill: =RGBA(240, 248, 255, 1)
    Children:
      - Titulo 1:
          Control: Label@2.5.1
          Properties:
            Text: ="Olá " & nome
            X: =40
            Y: =20
            Width: =400
            Zerado: =1
      - Logo1:
          Control: Image@2.2.3
          Properties:
            Image: ='logo da loja'
            X: =500
      - Botao1:
          Control: Classic/Button@2.2.0
          Properties:
            OnSelect: |-
              =Set(nome, Upper("ana"));
              Set(visto, dobro)
            Text: ="Trocar"
            X: =40
            Y: =80
      - Lista1:
          Control: Gallery@2.15.0
          Variant: Vertical
          Properties:
            Items: =cliente
            TemplateSize: =50
            Y: =150
          Children:
            - Nome1:
                Control: Label@2.5.1
                Properties:
                  Text: =ThisItem.nome
      - Form1:
          Control: Form@2.4.4
          Properties:
            DataSource: =cliente
            Item: =First(cliente)
            X: =700
          Children:
            - Cidade_DataCard1:
                Control: TypedDataCard@1.0.7
                Properties:
                  DataField: ="cidade"
                  DisplayName: ="Onde mora"
                Children:
                  - DataCardValue1:
                      Control: Classic/TextInput@2.3.2
                      Properties:
                        Default: =Parent.Default
      - Estranho1:
          Control: Contoso.Medidor@1.0.0
`;
await parte('apps', 'msapp', async t => {
  const { page, mcp } = t; atalhos(t); await tabelas(t); const { V } = t, dlg = page.locator('dialog[open]').last();
  const novo = zip({ 'Header.json': '{}', 'Properties.json': JSON.stringify({ Name: 'Balcão da loja', DocumentLayoutWidth: 1200, DocumentLayoutHeight: 700 }), 'Src\\App.pa.yaml': 'App:\n  Properties:\n    OnStart: =Set(nome, "Bia")\n    Formulas: =dobro = 21 * 2;\n    Theme: =PowerAppsTheme\n', 'Src\\Tela inicial.pa.yaml': TELA, 'Resources\\PublishedResources.json': JSON.stringify({ Resources: [{ Name: 'logo da loja', FileName: 'logo.png', Path: 'Assets\\Images\\ab.png' }] }), 'Assets\\Images\\ab.png': PNG, 'References\\DataSources.json': JSON.stringify({ DataSources: [{ Name: 'cliente', Type: 'NativeCDSDataSourceInfo' }] }) });
  const [fc] = await Promise.all([page.waitForEvent('filechooser'), t.roda('importar')]); await fc.setFiles({ name: 'balcao.msapp', mimeType: 'application/zip', buffer: novo }); await dlg.waitFor(); const x = await dlg.innerText(); assert(/Arquivo do Power Apps/.test(x), 'diz de onde veio: ' + x); await dlg.locator('.avisos-m').evaluate(e => { e.open = true; }); const av = await dlg.locator('.avisos-m').innerText(); for (const q of ['Contoso.Medidor', 'Zerado', 'Tela_inicial', 'cliente']) assert(av.includes(q), `aviso de ${q}: ${av}`); await t.shot('msapp-avisos'); await t.ok(); await page.waitForSelector('.editor');
  const d = await t.def('Balcão da loja'); assert(d.largura === 1200 && d.telas[0].nome === 'Tela_inicial', 'tamanho e tela'); assert(d.telas[0].controles.find(c => c.nome === 'Nome1').pai === 'Lista1', 'filho da galeria'); await t.shot('msapp-editor');
  await t.cmd('executar'); await V('Titulo_1').waitFor(); await t.ate(async () => await V('Titulo_1').innerText() === 'Olá Bia', 'OnStart'); await V('Botao1').locator('button').click(); await t.ate(async () => await V('Titulo_1').innerText() === 'Olá ANA', 'OnSelect em duas linhas'); await t.ate(() => V('Logo1').locator('img').evaluate(i => i.naturalWidth === 1), 'imagem do arquivo'); assert(await page.locator('.vivo [data-ct="Nome1"]').count() === 3, 'galeria com os três clientes'); assert(/Onde mora/.test(await V('Form1').innerText()) && await V('Form1').locator('[data-col=cidade]').inputValue() === 'Recife', 'cartão do formulário'); await t.shot('msapp-rodando'); await t.cmd('run_fechar');
  const velho = zip({ 'Controls/1.json': JSON.stringify({ TopParent: { Name: 'App', Template: { Name: 'appinfo' }, Rules: [], Children: [] } }), 'Controls/4.json': JSON.stringify({ TopParent: { Name: 'Screen1', Template: { Name: 'screen' }, Rules: [], Children: [{ Name: 'Label1', Template: { Name: 'label' }, Rules: [{ Property: 'Text', InvariantScript: '"antigo"' }], Children: [] }] } }) }); const r = await mcp.tool('importar', { arquivo: 'velho.msapp', conteudo_base64: velho.toString('base64') }); assert((await t.def(r.nome)).telas[0].controles[0].props.Text === '"antigo"', 'formato antigo');
  let e = ''; try { await mcp.tool('importar', { arquivo: 'x.msapp', conteudo_base64: zip({ 'a.txt': 'oi' }).toString('base64') }); } catch (q) { e = q.message; } assert(/não é um arquivo/.test(e), 'recusa o que não é: ' + e);
});
