// Teste SEM janela: servidor escondido + Edge headless + dados temporários.
import { spawn } from 'node:child_process';
import { mkdtempSync, rmSync, mkdirSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, dirname } from 'node:path';
import { fileURLToPath } from 'node:url';
import { createInterface } from 'node:readline';
import { chromium } from 'playwright-core';
const root = dirname(dirname(fileURLToPath(import.meta.url)));
const env = { ...process.env, SO_AI_MODEL: process.env.SO_AI_MODEL ?? 'gemma3:270m' };
export const assert = (c, m) => { if (!c) throw new Error('FALHOU: ' + m); };

export function mcpClient(exe, app, data) {
  const p = spawn(exe, ['mcp', app, '--data', data], { windowsHide: true, env, stdio: ['pipe', 'pipe', 'inherit'] });
  const wait = new Map(); let n = 0;
  createInterface({ input: p.stdout }).on('line', l => { const m = JSON.parse(l); wait.get(m.id)?.(m); wait.delete(m.id); });
  const rpc = (method, params = {}) => new Promise((ok, no) => { const id = ++n; const t = setTimeout(() => no(new Error('MCP sem resposta: ' + method)), 50000); wait.set(id, m => { clearTimeout(t); ok(m); }); p.stdin.write(JSON.stringify({ jsonrpc: '2.0', id, method, params }) + '\n'); });
  return { rpc, tool: async (c, a = {}) => { const { result: r } = await rpc('tools/call', { name: `${app}_${c}`, arguments: a }); if (r.isError) throw new Error(r.content[0].text); try { return JSON.parse(r.content[0].text); } catch { return r.content[0].text; } }, close: () => p.stdin.end() };
}
// group: demo|power|office|more. fn({page, mcp, shot, data}). Cobra todos os comandos registrados.
export async function testApp(group, app, fn, { allowErrors = [], skip = {} } = {}) {
  const exe = join(process.env.CARGO_TARGET_DIR ?? join(root, 'target', group), 'debug', `so-${group}.exe`);
  const data = mkdtempSync(join(tmpdir(), 'so-')), out = join(root, 'tests', group, 'saida', app); mkdirSync(out, { recursive: true });
  const srv = spawn(exe, ['serve', '--data', data], { windowsHide: true, env, stdio: ['pipe', 'pipe', 'inherit'] });
  let br, mcp, code = 0; const errs = [], t0 = Date.now();
  try {
    const url = await new Promise((ok, no) => { srv.stdout.once('data', d => ok(String(d).trim())); srv.once('error', no); srv.once('exit', c => no(new Error('servidor saiu ' + c))); });
    br = await chromium.launch({ channel: 'msedge', headless: true });
    const page = await br.newPage({ viewport: { width: 1280, height: 800 } }); page.setDefaultTimeout(5000); page.setDefaultNavigationTimeout(+(process.env.SO_ABRIR ?? 30000));
    page.on('pageerror', e => errs.push(e.message)); page.on('console', m => m.type() === 'error' && errs.push(m.text()));
    mcp = mcpClient(exe, app, data);
    await mcp.rpc('initialize', { protocolVersion: '2025-06-18', capabilities: {}, clientInfo: { name: 'teste', version: '1' } });
    await page.goto(`${url}/${app}/`);
    await fn({ page, mcp, data, url, shot: n => page.screenshot({ path: join(out, n + '.png') }) });
    const c = await page.evaluate(() => ({ all: [...__so.cmds.keys()], fired: [...__so.fired], failed: __so.failed }));
    const miss = c.all.filter(x => !c.fired.includes(x) && !skip[x]);
    const bad = [...errs, ...c.failed].filter(e => !allowErrors.some(a => e.includes(a)));
    console.log(`${app}: ${c.fired.length}/${c.all.length} comandos acionados em ${((Date.now() - t0) / 1000).toFixed(1)}s`);
    for (const [k, v] of Object.entries(skip)) console.log(`  pulado ${k}: ${v}`);
    assert(!miss.length, 'botões sem teste: ' + miss.join(', ')); assert(!bad.length, 'erros: ' + bad.join(' | '));
    console.log(app + ': OK');
  } catch (e) { console.error(app + ': ' + e.message + '\n' + (e.stack ?? '').split('\n').filter(l => l.includes('tests/')).slice(0, 2).join('\n')); code = 1; }
  finally { mcp?.close(); await br?.close(); srv.stdin.end(); await new Promise(r => srv.exitCode !== null ? r() : srv.once('exit', r)); rmSync(data, { recursive: true, force: true, maxRetries: 5, retryDelay: 200 }); }
  process.exitCode = code;
}
