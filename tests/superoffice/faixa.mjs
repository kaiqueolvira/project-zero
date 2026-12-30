// Altura da faixa e da área de trabalho em cada app, em três larguras. Falha se a faixa passar de 150 px. Sem janela, dados temporários.
// Uso: node tests/superoffice/faixa.mjs [exe]
import { spawn } from 'node:child_process';
import { mkdtempSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { chromium } from 'playwright-core';
const exe = process.argv[2] ?? 'target/superoffice/release/superoffice.exe', data = mkdtempSync(join(tmpdir(), 'so-')), falhas = []; let br;
const srv = spawn(exe, ['serve', '--data', data], { windowsHide: true, stdio: ['pipe', 'pipe', 'inherit'] });
try {
  const url = await new Promise((ok, no) => { srv.stdout.once('data', d => ok(String(d).trim())); srv.once('error', no); srv.once('exit', c => no(new Error('saiu ' + c))); });
  br = await chromium.launch({ channel: 'msedge', headless: true }); const p = await br.newPage(); await p.goto(url + '/'); const apps = await p.evaluate(() => SO.apps.map(a => a.id)); await p.close();
  // Quatro apps por vez: mesma medida, em cerca de um quarto do tempo.
  const fila = [...apps]; await Promise.all([1, 2, 3, 4].map(async () => { for (let app; (app = fila.shift());) {
    const p = await br.newPage({ viewport: { width: 1280, height: 800 } }), l = [];
    try { await p.goto(`${url}/${app}/`); await p.locator('.titlebar').waitFor({ timeout: 20000 }); await p.waitForLoadState('networkidle', { timeout: 30000 });
      for (const [w, h] of [[1280, 800], [1920, 1080], [1024, 700]]) { await p.setViewportSize({ width: w, height: h }); await p.waitForTimeout(500);
        const m = await p.evaluate(() => { const r = document.querySelector('.ribbon'); if (!r) return null; const pai = r.parentElement, c = getComputedStyle(pai); return { h: Math.round(r.getBoundingClientRect().height), dentro: Math.max(0, ...[...r.querySelectorAll('.items')].map(i => { const b = [...i.querySelectorAll('*')].map(x => x.getBoundingClientRect()).filter(x => x.height); return b.length ? Math.round(Math.max(...b.map(x => x.bottom)) - Math.min(...b.map(x => x.top))) : 0; })), pai: pai.tagName + '.' + pai.className, linhas: c.gridTemplateRows, filhos: [...pai.children].map(x => (x.className || x.tagName) + ':' + Math.round(x.getBoundingClientRect().height)).join(' ') }; });
        if (!m) { l.push('sem faixa'); break; } l.push(`${w}: ${m.h} (botões ${m.dentro})`); if (m.h > 150) falhas.push(`${app} ${w}x${h}: faixa com ${m.h} px, botões ocupam ${m.dentro}; ${m.pai} [${m.linhas}] ${m.filhos}`); }
    } catch (e) { falhas.push(app + ': ' + e.message.split('\n')[0]); }
    console.log(app.padEnd(12), l.join(' | ')); await p.close();
  } }));
} catch (e) { falhas.push(e.message); }
finally { await br?.close(); srv.stdin.end(); await new Promise(r => srv.exitCode !== null ? r() : srv.once('exit', r)); rmSync(data, { recursive: true, force: true, maxRetries: 5, retryDelay: 200 }); }
console.log(falhas.length ? 'FALHOU\n' + falhas.join('\n') : 'TUDO OK'); process.exitCode = falhas.length ? 1 : 0;
