// Prova que o executável abre de verdade: sobe o servidor sem janela, com dados temporários, e pede a página inicial. Uso: node tools/abre.mjs EXE
import { spawn } from 'node:child_process';
import { mkdtempSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
const data = mkdtempSync(join(tmpdir(), 'so-')); let p, erro;
try {
  p = spawn(process.argv[2], ['serve', '--data', data], { windowsHide: true, stdio: ['pipe', 'pipe', 'inherit'] });
  const url = await new Promise((ok, no) => { p.stdout.once('data', d => ok(String(d).trim())); p.once('error', no); p.once('exit', c => no(new Error('saiu com 0x' + (c >>> 0).toString(16)))); setTimeout(() => no(new Error('não respondeu em 40 s')), 40000).unref(); });
  const r = await fetch(url + '/', { signal: AbortSignal.timeout(20000) }); if (!r.ok) throw new Error('página inicial: ' + r.status); await r.text();
} catch (e) { erro = e; }
if (p?.pid && p.exitCode === null) { const fim = new Promise(r => p.once('exit', r)); p.stdin.end(); const t = setTimeout(() => p.kill(), 5000); await fim; clearTimeout(t); }
rmSync(data, { recursive: true, force: true, maxRetries: 5, retryDelay: 200 });
console.log(erro ? 'NÃO ABRE: ' + erro.message : 'abre'); process.exit(erro ? 1 : 0);
