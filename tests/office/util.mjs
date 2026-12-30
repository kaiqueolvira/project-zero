// Ajudas dos testes do grupo office. Cada app é dividido em partes que rodam em paralelo;
// no fim a união dos comandos acionados precisa cobrir todos os registrados.
import { testApp, assert } from '../harness.mjs';
import { spawn, spawnSync } from 'node:child_process';
import { writeFileSync, readFileSync, mkdirSync, rmSync } from 'node:fs';
import { join, dirname } from 'node:path';
import { freemem } from 'node:os';
import { fileURLToPath, pathToFileURL } from 'node:url';
export { assert };
const aqui = dirname(fileURLToPath(import.meta.url));
/** Como python(), mas devolve o texto impresso, sem interpretar. */
export const pyTexto = (codigo, ...args) => { const r = spawnSync('python', ['-X', 'utf8', '-c', `import sys,json\nsys.path.insert(0,r'${join(aqui, '.pylib')}')\n${codigo}`, ...args], { encoding: 'utf8', windowsHide: true, maxBuffer: 1 << 26 }); if (r.status) throw new Error('python: ' + r.stderr.slice(-1500)); return r.stdout.replace(/^(warning|error|MuPDF|Consider)\b.*\r?\n/gim, ''); };
export const python = (codigo, ...args) => { const r = spawnSync('python', ['-X', 'utf8', '-c', `import sys,json\nsys.path.insert(0,r'${join(aqui, '.pylib')}')\n${codigo}`, ...args], { encoding: 'utf8', windowsHide: true, maxBuffer: 1 << 26 }); if (r.status) throw new Error('python: ' + r.stderr.slice(-1500)); /* o fitz escreve avisos na saída */ return JSON.parse(r.stdout.replace(/^(warning|error|MuPDF|Consider)\b.*\r?\n/gim, '')); };
/** Nenhum pedido sem resposta, em três olhadas seguidas (no máximo 20 s). Pedido à IA com o botão Parar na tela não segura o teste. */
export const respondeu = page => page.evaluate(async () => { const so = await import('/shared/so.js'), fim = Date.now() + 20000; let n = 0; while (n < 3 && Date.now() < fim) { if ([...document.querySelectorAll('button')].some(b => /^Parar/.test(b.textContent.trim()) && b.offsetParent)) return; n = so.ocupado() ? 0 : n + 1; await new Promise(r => setTimeout(r, 25)); } });
/** O arquivo terminou de abrir (ou parou para pedir a senha): antes disso a tela não aceita entrada. */
const carregou = page => page.waitForFunction(() => !document.body.hasAttribute('data-abrindo') || document.querySelector('dialog[open]'), null, { timeout: 45000 });
export const espera = async (page, f, arg, msg) => { try { await page.waitForFunction(f, arg, { timeout: 15000 }); await carregou(page); } catch { throw new Error('FALHOU (tempo): ' + (msg ?? String(f).slice(0, 160))); } };
export const ajuda = page => {
  let nd = 0;
  // O comando continua depois que o diálogo fecha: espera a tela assentar antes de conferir.
  const calma = async () => { await page.evaluate(async () => { await new Promise(r => setTimeout(() => requestAnimationFrame(() => setTimeout(r, 30)), 60)); await window.__texto?.quieto?.(); }); await respondeu(page); await carregou(page); };
  const vis = id => page.locator(`[data-cmd="${id}"]:visible`).first();
  const clicar = async (id, prof = 0) => { await clica(id, prof); await calma(); };
  const clica = async (id, prof = 0) => {
    if (await page.locator('.menu').count()) { const m = page.locator(`.menu [data-cmd="${id}"]`); if (await m.count()) return m.first().click(); await page.locator('.menu').evaluate(m => m.remove()); }
    const f = page.locator(`body > :not(.menu) [data-cmd="${id}"]:visible, .menu [data-cmd="${id}"]:visible`).first();
    if (await f.count()) return f.click();
    const pai = await page.evaluate(i => window.__off?.pai[i], id);
    if (pai && prof < 2) { await clica(pai, prof + 1); return page.locator(`.menu [data-cmd="${id}"]`).click(); }
    const n = await page.locator('.tabs .tab').count(); for (let i = 0; i < n; i++) { const t = page.locator('.tabs .tab').nth(i); if (!await t.isVisible()) continue; await t.click(); if (await vis(id).count()) return vis(id).click(); }
    throw new Error('FALHOU: botão não encontrado na tela: ' + id);
  };
  /** Preenche o diálogo aberto e confirma. */
  const dlg = async (campos = {}, ok = true) => { const ult = page.locator('dialog[open]').last(); await ult.waitFor(); const marca = 'd' + (++nd); await ult.evaluate((e, m) => { e.dataset.teste = m; }, marca); const d = page.locator(`dialog[data-teste="${marca}"]`); for (const [k, v] of Object.entries(campos)) { const i = d.locator(`[name="${k}"]`); if (typeof v === 'boolean') await i.setChecked(v); else if (await i.evaluate(e => e.tagName) === 'SELECT') await i.selectOption(v); else await i.fill(String(v)); } if (ok === null) return d; if (ok) await d.locator('.actions .primary').click(); else await d.locator('.actions .btn:not(.primary)').click(); await d.waitFor({ state: 'detached' }); await calma(); };
  /** Valor fora do limite: o próprio campo barra, o diálogo continua aberto e nada muda. Depois cancela. */
  const recusa = async campos => { const d = await dlg(campos, null); await d.locator('.actions .primary').click(); const ruim = await d.locator(':invalid').evaluateAll(v => v.map(e => e.name).filter(Boolean)); assert(ruim.length && await d.isVisible(), 'o campo devia recusar ' + JSON.stringify(campos)); await d.locator('.actions .btn:not(.primary)').click(); await d.waitFor({ state: 'detached' }); await calma(); };
  const arquivo = async (acao, arq) => { const [fc] = await Promise.all([page.waitForEvent('filechooser'), acao()]); await fc.setFiles(arq); };
  const baixado = async acao => { const [d] = await Promise.all([page.waitForEvent('download'), acao()]); const nome = d.suggestedFilename(), p = await d.path(), ext = /\.\w+$/.exec(nome)?.[0] ?? '', caminho = p + ext; if (ext) (await import('node:fs')).copyFileSync(p, caminho); return { nome, caminho }; };
  return { clicar, dlg, recusa, arquivo, baixado, vis };
};
/** PNG de verdade, pequeno, para testar imagens. */
export const pngTeste = (dir, nome = 'foto.png', cor = '#c00000', w = 120, h = 80) => { const p = join(dir, nome); python(`from PIL import Image\nImage.new('RGB',(${w},${h}),sys.argv[2]).save(sys.argv[1]);print(1)`, p, cor); return p; };
/** Mostra o trecho do teste que falhou (as linhas são longas). */
const onde = (e, app, nome) => { const arq = `${app}.${nome}.mjs`, m = [...String(e.stack).matchAll(/([\w.]+\.mjs):(\d+):(\d+)/g)].find(x => x[1] === arq || x[1] === 'cena.teclas.mjs'); if (m) { const l = readFileSync(join(aqui, m[1]), 'utf8').split('\n')[m[2] - 1]; e.message = e.message.replace(/\x1b\[\d+m/g, '').replace(/\n\s*/g, ' / ').slice(0, 900) + ` @${m[2]}:${m[3]} …${l.slice(Math.max(0, m[3] - 90), +m[3] + 110)}…`; } return e; };
const provas = app => join(aqui, 'saida', app);
/** Roda uma parte: node <app>.<parte>.mjs */
export const parte = (app, nome, fn, opts = {}, tolera = [...(opts.allowErrors ?? [])]) => testApp('office', app, async c => {
  /** Recusa provocada de propósito pelo teste. */ c.tolera = s => tolera.push(s);
  let ok = 0; const falhas = []; /** Falha não para a parte: junta todas, e a parte cai no fim. */ const confere = (x, m) => { if (x) return void ok++; const e = onde(new Error('FALHOU: ' + m), app, nome); falhas.push(e.message); console.log('  ✗ ' + e.message.slice(0, 600)); };
  // Resposta de erro do servidor: o console só mostra o número, aqui sai o motivo.
  c.page.on('response', async r => { if (r.status() >= 400) console.log(`HTTP ${r.status()} ${r.url().split('/').slice(3).join('/')} ${(r.request().postData() ?? '').slice(0, 300)} => ${(await r.text().catch(() => '')).slice(0, 300)}`); });
  c.page.on('pageerror', e => console.log('erro na página: ' + (e.message + ' ' + (e.stack || '')).slice(0, 500)));
  c.page.setDefaultTimeout(45000); // máquina dividida com outros testes
  // Área de transferência de mentira: a do dono não pode ser tocada.
  await c.page.evaluate(() => {
    let mem = { 'text/plain': '', 'text/html': '' }; const cb = { readText: async () => mem['text/plain'], writeText: async t => { mem = { 'text/plain': String(t), 'text/html': '' }; }, read: async () => [{ types: Object.keys(mem).filter(k => mem[k]), getType: async k => new Blob([mem[k]], { type: k }) }], write: async its => { mem = { 'text/plain': '', 'text/html': '' }; for (const i of its) for (const k of i.types) mem[k] = k.startsWith('text') ? await (await i.getType(k)).text() : await i.getType(k); } };
    Object.defineProperty(navigator, 'clipboard', { configurable: true, value: cb });
    const orig = document.execCommand.bind(document); document.execCommand = (c, ...r) => { if (!['copy', 'cut'].includes(c)) return orig(c, ...r); const d = new DataTransfer(); (document.activeElement ?? document.body).dispatchEvent(new ClipboardEvent(c, { clipboardData: d, bubbles: true, cancelable: true })); mem = { 'text/plain': d.getData('text/plain'), 'text/html': d.getData('text/html') }; return true; };
  });
  // Erro na abertura acontece antes de haver quem escute: pedir o módulo de novo devolve o mesmo erro.
  { const e = await c.page.evaluate(a => Promise.race([import(`/${a}/app.js`).then(() => '', e => `${e.message} ${e.stack}`), new Promise(r => setTimeout(r, 9000, ''))]), app).catch(() => ''); if (e) throw new Error(`o app não abriu: ${e.slice(0, 500)}`); }
  // No Texto, a maiúscula automática no início da frase só vale na parte que a testa.
  if (app === 'texto' && !opts.comFrase) await c.page.waitForFunction(() => window.__texto?.pronto, null, { timeout: 15000 }).then(() => c.page.evaluate(() => __texto.semFrase?.())).catch(() => {});
  try { await fn({ ...c, ...ajuda(c.page), confere, espera: async (f, a, m) => { await espera(c.page, f, a, m); ok++; } }); } catch (e) { const er = await c.page.evaluate(() => JSON.stringify(window.__so?.failed ?? [])).catch(() => ''); if (er.length > 2) console.log('comandos com erro: ' + er.slice(0, 600)); await c.page.screenshot({ path: join(aqui, 'saida', `falha-${app}-${nome}.png`) }).catch(() => {}); if (falhas.length) console.log(`(antes disso, ${falhas.length} conferência(s) falharam)`); throw onde(e, app, nome); }
  // A faixa nunca passa de uma altura normal, em nenhum app, seja o que for que a parte tenha feito.
  { await c.page.waitForTimeout(350); const h = await c.page.evaluate(() => document.querySelector('.ribbon')?.getBoundingClientRect().height ?? 0).catch(() => 0); confere(h < 150, 'altura da faixa: ' + h); }
  if (falhas.length) { await c.page.screenshot({ path: join(aqui, 'saida', `falha-${app}-${nome}.png`) }).catch(() => {}); throw new Error(`${falhas.length} conferência(s) falharam`); }
  const r = await c.page.evaluate(() => ({ todos: [...__so.cmds.keys()], acionados: [...__so.fired] }));
  writeFileSync(join(provas(app), nome + '.json'), JSON.stringify({ ...r, ok }));
}, { ...opts, allowErrors: tolera, skip: new Proxy({}, { get: () => 'outra parte' }) });
/** Roda todas as partes (até 3 ao mesmo tempo) e cobra a cobertura total. */
export const todas = async (app, partes, pulados = {}) => {
  mkdirSync(provas(app), { recursive: true }); for (const p of partes) rmSync(join(provas(app), p + '.json'), { force: true });
  const fila = [...partes]; let falhas = 0; const t0 = Date.now();
  const um = async () => { for (let p; (p = fila.shift());) { let s = ''; const c = spawn(process.execPath, [join(aqui, `${app}.${p}.mjs`)], { windowsHide: true, env: process.env }); c.stdout.on('data', d => s += d); c.stderr.on('data', d => s += d); const code = await new Promise(r => c.once('exit', r)); console.log(`[${p}] ${code ? 'FALHOU' : 'ok'}\n${s.trim().replace(/^/gm, '   ')}`); if (code) falhas++; } };
  // Pouca memória livre: menos navegadores ao mesmo tempo, para não derrubar a máquina nem estourar tempos.
  const juntos = freemem() < 1.5e9 ? 1 : freemem() < 3e9 ? 2 : 3; await Promise.all(Array.from({ length: Math.min(juntos, partes.length) }, um));
  let todos = new Set(), feitos = new Set(), ok = 0; for (const p of partes) { try { const j = JSON.parse(readFileSync(join(provas(app), p + '.json'))); j.todos.forEach(x => todos.add(x)); j.acionados.forEach(x => feitos.add(x)); ok += j.ok; } catch { /* parte falhou */ } }
  const falta = [...todos].filter(x => !feitos.has(x) && !pulados[x]); console.log(`${app}: ${feitos.size}/${todos.size} comandos acionados, ${ok} conferências de efeito, ${partes.length - falhas}/${partes.length} partes, ${((Date.now() - t0) / 1000).toFixed(0)}s`); for (const [k, v] of Object.entries(pulados)) console.log(`  pulado ${k}: ${v}`);
  if (falta.length) console.log('sem teste: ' + falta.join(', ')); process.exitCode = falhas || falta.length ? 1 : 0; console.log(app + (process.exitCode ? ': FALHOU' : ': OK'));
};
