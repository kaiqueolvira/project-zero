// O programa único: todos os apps abrem sem erro, sem nada da internet, e o MCP responde por todos. Sem janela, dados temporários.
// Uso: node tests/superoffice/tudo.mjs [exe]
import { spawn } from 'node:child_process';
import { mkdtempSync, rmSync, mkdirSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { createInterface } from 'node:readline';
import { chromium } from 'playwright-core';
const exe = process.argv[2] ?? 'target/superoffice/release/superoffice.exe', data = mkdtempSync(join(tmpdir(), 'so-')), out = 'tests/superoffice/saida'; mkdirSync(out, { recursive: true });
const env = { ...process.env, SO_AI_MODEL: 'gemma3:270m' }, falhas = [], t0 = Date.now();
const srv = spawn(exe, ['serve', '--data', data], { windowsHide: true, env, stdio: ['pipe', 'pipe', 'inherit'] });
const mcp = spawn(exe, ['mcp', '--data', data], { windowsHide: true, env, stdio: ['pipe', 'pipe', 'inherit'] });
const esperas = new Map(); let n = 0; createInterface({ input: mcp.stdout }).on('line', l => { const m = JSON.parse(l); esperas.get(m.id)?.(m); });
const rpc = (method, params = {}) => new Promise((ok, no) => { const id = ++n; esperas.set(id, ok); setTimeout(() => no(new Error('MCP sem resposta: ' + method)), 20000).unref(); mcp.stdin.write(JSON.stringify({ jsonrpc: '2.0', id, method, params }) + '\n'); });
let br;
try {
  const url = await new Promise((ok, no) => { srv.stdout.once('data', d => ok(String(d).trim())); srv.once('error', no); srv.once('exit', c => no(new Error('saiu ' + c))); });
  await rpc('initialize', { protocolVersion: '2025-06-18' }); const { tools } = (await rpc('tools/list')).result;
  const nomes = tools.map(t => t.name), rep = nomes.filter((x, i) => nomes.indexOf(x) !== i), ruins = nomes.filter(x => !/^[a-zA-Z0-9_-]{1,64}$/.test(x));
  if (rep.length) falhas.push('ferramentas repetidas: ' + rep); if (ruins.length) falhas.push('nomes que o Claude recusa: ' + ruins);
  for (const t of tools) if (t.inputSchema?.type !== 'object' || typeof t.inputSchema.properties !== 'object') falhas.push('schema de ' + t.name);
  br = await chromium.launch({ channel: 'msedge', headless: true });
  const ini = await br.newPage({ viewport: { width: 1280, height: 800 } }); await ini.goto(url + '/'); const apps = await ini.evaluate(() => SO.apps.map(a => a.id)); await ini.screenshot({ path: out + '/inicio.png' }); await ini.close();
  if (apps.length !== 24) falhas.push('esperava 24 apps, há ' + apps.length);
  for (const app of apps) {
    const p = await br.newPage({ viewport: { width: 1280, height: 800 } }), er = [];
    p.on('pageerror', e => er.push(e.message)); p.on('console', m => m.type() === 'error' && er.push(m.text())); p.on('request', r => { if (!/^(http:\/\/127\.0\.0\.1:|data:|blob:|about:)/.test(r.url())) er.push('rede: ' + r.url()); });
    try { const t = Date.now(); await p.goto(`${url}/${app}/`); await p.locator('.titlebar').waitFor({ timeout: 15000 }); // Só vale a tela pronta: sem pedido pendente e com dois prints seguidos iguais. Print cedo demais esconde defeito e erro tardio.
      await p.waitForLoadState('networkidle', { timeout: 30000 }); let foto = await p.screenshot(), igual = false; for (let i = 0; i < 20 && !igual; i++) { await p.waitForTimeout(600); const f = await p.screenshot({ path: `${out}/${app}.png` }); igual = f.equals(foto); foto = f; } if (!igual) console.log(`aviso  ${app}: a tela não parou de mudar`); const pronta = Date.now() - t;
      const cs = await p.evaluate(() => __so.cmds.size), fs = tools.filter(x => x.name.startsWith(app + '_')); if (!cs) er.push('sem comandos'); if (!fs.length) er.push('sem MCP');
      // Uma leitura sem argumentos por app prova que o MCP chega ao Rust de cada um.
      const l = fs.find(x => x.annotations?.readOnlyHint && !(x.inputSchema.required ?? []).length && !/_(ia|ia_.*|resumir.*|sugerir.*|abrir.*|exportar.*)$/.test(x.name)); let r = 'sem leitura livre'; if (l) { const v = await rpc('tools/call', { name: l.name, arguments: {} }); r = l.name + (v.result?.isError ? ' ERRO ' + v.result.content[0].text.slice(0, 120) : ' ok'); if (v.result?.isError) er.push('MCP ' + r); }
      console.log(`${er.length ? 'FALHOU' : 'ok    '} ${app}: ${cs} comandos, ${fs.length} ferramentas, ${r}, pronta em ${pronta} ms`);
    } catch (e) { er.push(e.message.split('\n')[0]); console.log('FALHOU ' + app); }
    er.forEach(e => falhas.push(`${app}: ${e.slice(0, 250)}`)); await p.close();
  }
  console.log(`${apps.length} apps, ${tools.length} ferramentas, lista de ${(JSON.stringify(tools).length / 1024).toFixed(0)} KB, ${((Date.now() - t0) / 1000).toFixed(0)}s`);
} catch (e) { falhas.push(e.message); }
finally { await br?.close(); mcp.stdin.end(); srv.stdin.end(); await new Promise(r => srv.exitCode !== null ? r() : srv.once('exit', r)); rmSync(data, { recursive: true, force: true, maxRetries: 5, retryDelay: 200 }); }
console.log(falhas.length ? 'FALHOU\n' + falhas.join('\n') : 'TUDO OK'); process.exitCode = falhas.length ? 1 : 0;
