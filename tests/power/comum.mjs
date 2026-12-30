// Apoio dos testes do grupo power: app grande vira partes que rodam ao mesmo tempo; a união cobra todos os comandos.
import { spawn } from 'node:child_process';
import { mkdirSync, readFileSync, rmSync, writeFileSync, existsSync } from 'node:fs';
import { join, dirname } from 'node:path';
import { fileURLToPath } from 'node:url';
import { testApp } from '../harness.mjs';
export { assert } from '../harness.mjs';
const aqui = dirname(fileURLToPath(import.meta.url)), arq = (app, p) => join(aqui, 'saida', app, `acionados-${p}.json`);

/** O que a parte abriu por fora do harness: fecha mesmo quando ela falha, senão o processo nunca termina. */
export const abertos = [];
/** Uma parte do teste: grava quais comandos acionou, para a conferência final. */
export const parte = (app, nome, fn, op = {}) => testApp('power', app, async t => {
  const { page } = t, errs = []; page.on('pageerror', e => errs.push(e.message)); page.on('console', m => m.type() === 'error' && errs.push(m.text())); page.setDefaultTimeout(12000); const negados = []; process.on('exit', x => { if (x || process.exitCode) for (const n of negados) console.log('  recusado: ' + n); }); page.on('response', async r => { if (r.status() >= 400) negados.push(`${new URL(r.url()).pathname} ${(r.request().postData() ?? '').slice(0, 160)} → ${(await r.text().catch(() => '')).slice(0, 160)}`); });
  // recarregar ou trocar de página zera a contagem de comandos: guarda antes
  const antes = new Set(), ruins = [], guarda = async () => { const x = await page.evaluate(() => window.__so ? { f: [...__so.fired], r: __so.failed } : { f: [], r: [] }); x.f.forEach(i => antes.add(i)); ruins.push(...x.r); }; for (const k of ['reload', 'goto']) { const vai = page[k].bind(page); page[k] = async (...a) => { await guarda(); return vai(...a); }; }
  // espera a tela receber as respostas em andamento (menos a consulta periódica e a IA): sem isso o teste clica antes da tela
  const voo = new Set(), conta = r => /\/api\//.test(r.url()) && !/\/rev$|\/(ia_|perguntar|narrativa|desk_estado)/.test(r.url()); page.on('request', r => conta(r) && voo.add(r)); for (const e of ['requestfinished', 'requestfailed']) page.on(e, r => voo.delete(r));
  t.calma = async (ms = 15000) => { const z = Date.now() + ms; let q = 0; while (q < 3 && Date.now() < z) { q = voo.size ? 0 : q + 1; await page.waitForTimeout(20); } };
  await page.reload(); t.cmd = async id => { const q = `[data-cmd="${id}"]:visible`, tem = () => page.locator(q).count(); // o botão pode estar em outra aba da faixa
    for (let i = 0; i < 5 && !await tem(); i++) await page.waitForTimeout(60); if (!await tem() && !await page.locator('dialog[open]').count()) { const abas = page.locator('header [role=tab],.ribbon [role=tab],.tabs [role=tab]'), n = await abas.count(); for (let i = 0; i < n && !await tem(); i++) { await abas.nth(i).click(); await page.waitForTimeout(40); } }
    await page.click(q); await t.calma(); }; t.aba = n => page.getByRole('tab', { name: n, exact: true }).click();
  /** Aciona um comando sem depender de onde o botão está (menus e atalhos). */
  t.roda = id => page.evaluate(i => { const b = document.createElement('button'); b.dataset.cmd = i; return import('/shared/so.js').then(s => { s.run(i); }); }, id);
  t.menu = async (sel, id, op) => { await page.locator(sel).first().click({ button: 'right', ...op }); await page.click(`.menu [data-cmd="${id}"]`); await t.calma(); };
  t.ok = async () => { const d = page.locator('dialog[open]').last(); const h = await d.elementHandle(); await d.locator('.btn.primary').last().click(); await h.waitForElementState('hidden'); await t.calma(); };
  t.preenche = async v => { const d = page.locator('dialog[open]').last(); await d.waitFor(); for (const [k, x] of Object.entries(v)) { const c = d.locator(`[name="${k}"]`).first(); const tg = await c.evaluate(e => e.tagName + ':' + e.type); if (tg.startsWith('SELECT')) await c.selectOption(typeof x === 'object' ? x : await c.evaluate((e, x) => [...e.options].some(o => o.label === x), String(x)) ? { label: String(x) } : { value: String(x) }); else if (tg.endsWith(':checkbox')) await c.setChecked(x); else await c.fill(String(x)); } };
  t.arquivo = async (id, arquivos) => { const [fc] = await Promise.all([page.waitForEvent('filechooser'), t.cmd(id)]); await fc.setFiles(arquivos); };
  t.baixa = async f => { const [d] = await Promise.all([page.waitForEvent('download', { timeout: 20000 }), f()]); return { nome: d.suggestedFilename(), dados: readFileSync(await d.path()) }; };
  t.ate = async (f, m, ms = 12000) => { const z = Date.now() + ms; let e; for (;;) { try { const r = await f(); if (r) { await t.calma(); return r; } e = null; } catch (x) { e = x; } if (Date.now() > z) throw new Error('FALHOU: ' + m + (e ? ` (${e.message})` : '')); await page.waitForTimeout(80); } };
  let erro; try { await fn(t); } catch (e) { erro = e; await t.shot('erro-' + nome).catch(() => {}); } finally { abertos.splice(0).forEach(f => f()); }
  const c = await page.evaluate(async () => { if (!window.__so) return { all: [], fired: [], falta: [] }; const falta = []; for (const [k, v] of __so.cmds) if (v.icon && !(await fetch(`/shared/icons/${v.icon}.svg`)).ok) falta.push(`${k}:${v.icon}`); return { all: [...__so.cmds.keys()], fired: [...__so.fired], falta }; });
  c.fired = [...new Set([...antes, ...c.fired])]; const nao = ruins.filter(e => !(op.allowErrors ?? []).some(a => e.includes(a))); if (nao.length && !erro) throw new Error('erros: ' + nao.join(' | '));
  mkdirSync(join(aqui, 'saida', app), { recursive: true }); writeFileSync(arq(app, nome), JSON.stringify(c)); if (erro) { const f = await page.evaluate(() => [...__so.failed, ...[...document.querySelectorAll('.toast,.erro:not(:empty),.msg')].map(x => x.innerText)]).catch(() => []); erro.message += '\n  página: ' + JSON.stringify([...errs, ...f]).slice(0, 900) + '\n  ' + (erro.stack.split('\n').find(l => l.includes('/partes/')) ?? '').trim(); throw erro; } if (c.falta.length) throw new Error('FALHOU: ícones inexistentes: ' + c.falta.join(', '));
}, { ...op, skip: new Proxy({}, { get: (_, k) => k !== Symbol.iterator, ownKeys: () => [] }) });

/** Roda as partes (duas ao mesmo tempo: a máquina é dividida com outros testes) e cobra que, juntas, acionem todos os comandos. */
export async function junta(app, partes, skip = {}) {
  const t0 = Date.now(); let ruim = 0; const fila = [...partes];
  for (const p of partes) if (existsSync(arq(app, p))) rmSync(arq(app, p));
  await Promise.all(Array.from({ length: +(process.env.SO_FILAS ?? 2) }, async () => { for (let p; (p = fila.shift());) { const s = spawn(process.execPath, [join(aqui, 'partes', `${app}-${p}.mjs`)], { windowsHide: true }); let o = ''; s.stdout.on('data', d => { o += d; }); s.stderr.on('data', d => { o += d; }); const c = await new Promise(r => s.once('exit', r)); if (c) ruim++; console.log(`[${p}] ${c ? 'FALHOU' : 'ok'}\n${o.trimEnd().replace(/^/gm, '  ')}`); } }));
  const todos = new Set(), foi = new Set(); for (const p of partes) if (existsSync(arq(app, p))) { const j = JSON.parse(readFileSync(arq(app, p))); j.all.forEach(x => todos.add(x)); j.fired.forEach(x => foi.add(x)); }
  const falta = [...todos].filter(x => !foi.has(x) && !skip[x]); console.log(`${app}: ${foi.size}/${todos.size} comandos, ${partes.length - ruim}/${partes.length} partes, ${((Date.now() - t0) / 1000).toFixed(1)}s`); for (const [k, v] of Object.entries(skip)) console.log(`  pulado ${k}: ${v}`); if (falta.length) console.log('  sem teste: ' + falta.join(', ')); process.exitCode = ruim || falta.length ? 1 : 0;
}
