// Prova de que o programa recém-instalado não fala com a internet sozinho: abre todos os apps e vigia as conexões do processo. Sem janela.
// Uso: node tests/superoffice/rede.mjs [exe]
import { spawn, execFile } from 'node:child_process';
import { mkdtempSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
const exe = process.argv[2] ?? 'target/superoffice/release/superoffice.exe', data = mkdtempSync(join(tmpdir(), 'so-')), roda = promisify(execFile);
const srv = spawn(exe, ['serve', '--data', data], { windowsHide: true, stdio: ['pipe', 'pipe', 'inherit'] }), fora = new Set(); let br, olhadas = 0, locais = 0, fim = false;
const vigia = async () => { while (!fim) { const { stdout } = await roda('netstat', ['-ano'], { windowsHide: true, maxBuffer: 1 << 24 }); olhadas++; for (const l of stdout.split('\n')) { const c = l.trim().split(/\s+/); if (c.at(-1) !== String(srv.pid)) continue; if (/^(127\.|\[::1\])/.test(c[1])) locais++; else fora.add(c.slice(0, 4).join(' ')); if (!/^(127\.|\[::1\]|0\.0\.0\.0|\[::\]|\*)/.test(c[2])) fora.add(c.slice(0, 4).join(' ')); } await new Promise(r => setTimeout(r, 150)); } };
try {
  const url = await new Promise((ok, no) => { srv.stdout.once('data', d => ok(String(d).trim())); srv.once('exit', c => no(new Error('saiu ' + c))); }); const v = vigia();
  br = await chromium.launch({ channel: 'msedge', headless: true }); const p0 = await br.newPage(); await p0.goto(url + '/'); const apps = await p0.evaluate(() => SO.apps.map(a => a.id));
  for (const a of apps) { const p = await br.newPage(); await p.goto(`${url}/${a}/`); await p.waitForLoadState('networkidle'); await p.waitForTimeout(800); await p.close(); }
  fim = true; await v; console.log(`${apps.length} apps, ${olhadas} olhadas, ${locais} linhas locais vistas`); if (!locais) throw new Error('a vigia não viu nem o próprio servidor: o teste não vale');
} catch (e) { fim = true; fora.add(e.message); }
finally { await br?.close(); srv.stdin.end(); await new Promise(r => srv.exitCode !== null ? r() : srv.once('exit', r)); rmSync(data, { recursive: true, force: true, maxRetries: 5, retryDelay: 200 }); }
console.log(fora.size ? 'FALHOU\n' + [...fora].join('\n') : 'NENHUMA CONEXÃO PARA FORA'); process.exitCode = fora.size ? 1 : 0;
