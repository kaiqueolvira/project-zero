// Serviços da base: IA aos poucos, Parar, resposta vazia, versão dos dados, avisos, teclas, faixa, preferências, janelas.
import { createServer } from 'node:http';
import { readFileSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
// Ollama de mentira: o comportamento sai do texto do pedido.
let pedidos = [], cortados = 0;
const fake = createServer((q, r) => {
  if (q.url === '/api/tags') return r.end(JSON.stringify({ models: [{ name: 'a:1b', capabilities: ['completion'] }, { name: 'b:4b', capabilities: ['completion', 'vision'] }] }));
  let b = ''; q.on('data', d => b += d).on('end', () => {
    const m = JSON.parse(b), t = m.messages[1].content; pedidos.push(m); const n = pedidos.filter(x => x.messages[1].content === t).length;
    const diz = (c, done = false) => r.write(JSON.stringify({ message: { content: c }, done }) + '\n');
    if (t === 'vazio' || (t === 'vazio uma vez' && n === 1)) { diz('', true); return r.end(); }
    if (t === 'erro') { r.write(JSON.stringify({ error: 'modelo quebrou' }) + '\n'); return r.end(); }
    if (t === 'longo') { let i = 0; const k = setInterval(() => diz(`p${i++} `), 100); r.on('close', () => { clearInterval(k); cortados++; }); return; }
    let i = 0; const k = setInterval(() => { if (i < 5) diz(`parte${i++} `); else { diz('', true); r.end(); clearInterval(k); } }, 200);
  });
});
await new Promise(r => fake.listen(0, '127.0.0.1', r)); process.env.SO_OLLAMA_PORTA = fake.address().port;
process.env.SO_AI_MODEL = ''; // vale o modelo escolhido na tela
const { testApp, assert } = await import('../harness.mjs');
await testApp('demo', 'demo', async ({ page, mcp, data, shot }) => {
  const nota = page.getByLabel('Nota'), saida = () => page.evaluate(() => document.querySelector('output').value), pede = async t => { await nota.fill(t); await page.keyboard.press('F8'); };
  // IA
  await pede('normal'); await page.waitForFunction(() => (v => v.includes('parte0') && !v.includes('parte4'))(document.querySelector('output').value)); await page.waitForFunction(() => document.querySelector('output').value.includes('parte4'));
  assert(pedidos.at(-1).messages[1].images[0] === 'aW1n', 'imagem vai em base64');
  await pede('longo'); await page.waitForFunction(() => document.querySelector('output').value.includes('p3')); await page.keyboard.press('Escape');
  for (let i = 0; i < 80 && !(cortados && await page.evaluate(() => so.ocupado() === 0)); i++) await page.waitForTimeout(100);
  assert(cortados === 1, 'Parar fecha a conexão com o Ollama'); const a = await saida(); await page.waitForTimeout(500); assert(a.includes('p3'), 'Parar mantém o que saiu: ' + a); assert(a === await saida(), 'Parar congela');
  await pede('vazio uma vez'); await page.waitForFunction(() => document.querySelector('output').value.trim().endsWith('parte4')); assert(pedidos.filter(m => m.messages[1].content === 'vazio uma vez').length === 2, 'tentou de novo');
  await pede('vazio'); await page.getByText('respondeu vazio duas vezes').waitFor(); await pede('erro'); await page.getByText('modelo quebrou').waitFor();
  // Versão: gravação do MCP colada na da tela não passa despercebida, e a própria não avisa à toa
  await page.evaluate(() => { window.n = 0; so.onExternalChange(() => { window.n++; }); });
  await page.evaluate(async () => { await so.call('ler'); await Promise.all([1, 2, 3].map(i => so.call('gravar', { texto: 't' + i }))); }); await page.waitForTimeout(1500); assert(await page.evaluate(() => window.n) === 0, 'gravação própria não avisa');
  let perdidas = 0; for (let i = 0; i < 8; i++) { const antes = await page.evaluate(() => window.n); await Promise.all([mcp.tool('gravar', { texto: 'mcp' + i }), page.evaluate(i => so.call('gravar', { texto: 'tela' + i }), i)]); try { await page.waitForFunction(a => window.n > a, antes, { timeout: 2500 }); } catch { perdidas++; } }
  assert(perdidas === 0, `avisos perdidos: ${perdidas}/8`);
  assert((await mcp.tool('via_outro')).texto === (await mcp.tool('ler')).texto, 'outro_app');
  // Avisos empilham
  await page.waitForFunction(() => !document.querySelector('.toast')); await page.evaluate(() => { so.toast('um'); so.toast('dois'); });
  const [y1, y2] = await page.locator('.toast').evaluateAll(l => l.map(x => x.getBoundingClientRect()).map(r => [r.top, r.bottom])); assert(y1[1] <= y2[0], 'avisos não se sobrepõem');
  // Tecla com contexto
  const fired = id => page.evaluate(i => __so.fired.delete(i), id); await fired('resumir'); await page.evaluate(() => document.activeElement.blur()); await page.keyboard.press('F9'); assert(!await fired('resumir'), 'F9 fora do contexto'); await nota.fill('normal'); await nota.focus(); await page.keyboard.press('F9'); assert(await fired('resumir'), 'F9 no contexto'); await page.evaluate(() => __so.fired.add('resumir'));
  // Comando desligado deixa a tecla de edição para o campo; ligado, captura
  await page.evaluate(() => { window.liga = false; window.pegou = 0; for (const k of ['delete', 'ctrl+z', 'ctrl+a']) so.register({ id: 'x_' + k, label: k, key: k, enabled: () => window.liga, run: () => { window.pegou++; } }); });
  await nota.fill('abc'); await nota.press('Control+a'); await nota.press('Delete'); assert(await nota.inputValue() === '', 'Ctrl+A e Delete no campo'); await nota.press('Control+z'); assert(await nota.inputValue() === 'abc', 'Ctrl+Z no campo'); assert(await page.evaluate(() => window.pegou) === 0, 'desligado não roda');
  await page.evaluate(() => { window.liga = true; }); await nota.press('Delete'); assert(await page.evaluate(() => window.pegou) === 1 && await nota.inputValue() === 'abc', 'ligado captura');
  await page.evaluate(() => { for (const k of ['delete', 'ctrl+z', 'ctrl+a']) __so.cmds.delete('x_' + k); });
  // Achar comando, Alt, faixa compacta
  await page.keyboard.press('Alt+q'); await page.getByLabel('Nome do comando').fill('limp'); await shot('achar'); await page.keyboard.press('Enter'); await page.getByText('Limpar a nota?').waitFor(); await page.getByRole('button', { name: 'Cancelar' }).click();
  // A busca acha o que está dentro dos menus (e nos submenus), sem repetir nem mostrar o desligado
  await page.evaluate(() => { window.achou = []; const c = __so.cmds.get('gravar'), r = (id, x) => so.register({ id, label: id.replaceAll('_', ' '), run: () => { window.achou.push(id); }, ...x }); c.itens = () => ['zz_dentro', '-', 'zz_sub', 'zz_desligado', 'limpar', 'zz_nao_existe']; r('zz_dentro'); r('zz_sub', { itens: ['zz_fundo', 'zz_dentro'] }); r('zz_fundo'); r('zz_desligado', { enabled: () => false }); });
  await page.keyboard.press('Alt+q'); const busca = page.getByLabel('Nome do comando'), op = page.locator('.achados [role=option]'); await busca.fill('zz'); assert((await op.locator('span:not(.icon)').allTextContents()).filter(x => x.startsWith('zz')).join() === 'zz dentro,zz sub,zz fundo', 'itens dos menus: ' + await op.allTextContents());
  await busca.fill('limpar'); assert(await op.count() === 1, 'comando da faixa não repete'); await busca.fill('fundo'); await page.keyboard.press('Enter'); await page.waitForFunction(() => window.achou.join() === 'zz_fundo');
  await page.evaluate(() => { delete __so.cmds.get('gravar').itens; for (const k of ['zz_dentro', 'zz_sub', 'zz_fundo', 'zz_desligado']) { __so.cmds.delete(k); __so.fired.delete(k); } });
  await page.keyboard.press('Alt'); assert(await page.locator('.tecla').count() === 2, 'letras das abas'); await page.keyboard.press('2'); await page.locator('.ribbon [data-cmd=parar]').waitFor(); await shot('alt'); await page.keyboard.press('2'); assert(await page.locator('.tecla').count() === 0, 'letra aciona e some');
  await page.keyboard.press('Control+F1'); await page.locator('.ribbon').waitFor({ state: 'hidden' }); await page.getByRole('tab', { name: 'Página Inicial' }).click(); await page.locator('.ribbon').waitFor(); await nota.click(); await page.locator('.ribbon').waitFor({ state: 'hidden' }); await page.keyboard.press('Control+F1');
  // Acesso rápido e grupos
  await page.click('.ribbon [data-cmd=gravar]', { button: 'right' }); await page.getByText('Pôr no acesso rápido').click(); await page.locator('.rapido button').waitFor();
  await page.click('.ribbon [data-cmd=gravar]', { button: 'right' }); await page.getByText('Ocultar este grupo').click(); await page.locator('.ribbon [data-cmd=gravar]').waitFor({ state: 'hidden' });
  // Preferências ficam guardadas depois de recarregar
  await page.getByRole('button', { name: 'Preferências' }).click(); await page.getByLabel('Tema (todos os apps)').selectOption('dark'); await page.getByLabel('Modelo de IA (todos os apps)').selectOption('b:4b'); await page.getByLabel('Autor').fill('Kai'); await shot('preferencias'); await page.getByRole('button', { name: 'Salvar' }).last().click(); await page.getByText('Preferências salvas').waitFor();
  await page.evaluate(() => { window.velha = [...__so.fired]; sessionStorage.f = JSON.stringify(window.velha); }); await page.reload(); await page.evaluate(() => JSON.parse(sessionStorage.f).forEach(x => __so.fired.add(x)));
  assert(await page.evaluate(() => getComputedStyle(document.documentElement).colorScheme === 'dark' && so.config.ler('autor') === 'Kai'), 'tema e preferência voltam'); assert(await page.locator('.rapido button').count() === 1 && await page.locator('.ribbon [data-cmd=gravar]').isHidden(), 'faixa personalizada volta'); await shot('escuro');
  await pede('normal'); await page.waitForFunction(() => document.querySelector('output').value.includes('parte4')); assert(pedidos.at(-1).model === 'b:4b', 'modelo escolhido é usado');
  // Janelas: sem tela só registra
  const arq = join(data, 'x.docx'); writeFileSync(arq, 'x'); await page.evaluate(c => so.abrirArquivo(c), arq); await page.evaluate(() => so.novaJanela({ hash: 'nota/1', topo: true, largura: 300, altura: 300, lado: 'direita' }));
  const log = readFileSync(join(data, '.janelas.log'), 'utf8').trim().split('\n').map(JSON.parse); assert(log[0][0] === 'texto' && log[0][2] === arq, 'docx vai para o Texto'); assert(log[1].join(' ') === 'demo --hash nota/1 --tam 300x300 --lado direita --topo', 'janela: ' + log[1]);
  await page.evaluate(() => { window.pl = so.abrirLink('https://exemplo.com/a?b=1'); }); await page.getByText('https://exemplo.com/a?b=1').waitFor(); await page.getByRole('button', { name: 'Abrir', exact: true }).click(); await page.evaluate(() => window.pl);
  assert(readFileSync(join(data, '.janelas.log'), 'utf8').includes('exemplo.com/a?b=1'), 'link só abre depois do sim'); for (const u of ['file:///C:/x.exe', 'javascript:alert(1)', 'https://a b', 'C:\\x.exe']) assert(await page.evaluate(u => { const p = so.abrirLink(u); document.querySelector('dialog .primary').click(); return p.then(() => false, () => true); }, u), 'recusa link ' + u);
  assert(await page.evaluate(async () => { let g = 0; so.aoFechar(async () => { g++; }); so.aoFechar(() => { throw 1; }); await window.__soFechar(); return g === 1; }), 'aoFechar roda mesmo se outro falhar');
  assert(await page.evaluate(() => so.el('b', { 'aria-selected': true }).getAttribute('aria-selected') === 'true'), 'aria true');
  for (const c of ['C:\\nao\\existe.docx', 'x.docx']) assert(await page.evaluate(c => so.abrirArquivo(c).then(() => false, () => true), c), 'recusa ' + c);
}, { allowErrors: ['respondeu vazio', 'modelo quebrou', '400 (Bad Request)'], skip: { gravar: 'testado em demo.mjs' } });
fake.close(); fake.closeAllConnections();
