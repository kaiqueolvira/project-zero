// Regressão: rajada de conexões keep-alive num servidor RECÉM-ABERTO, como ao abrir um app.
// Servidor novo a cada rodada: depois da primeira rajada sobram threads e o defeito se esconde.
// Uso: node tests/demo/conexoes.mjs [exe] [rodadas]
import { spawn } from 'node:child_process';
import { connect } from 'node:net';
import { mkdtempSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
const exe = process.argv[2] ?? 'target/demo/debug/so-demo.exe', rounds = +(process.argv[3] ?? 100);
const data = mkdtempSync(join(tmpdir(), 'so-')), t0 = Date.now();
let stuck = 0, bad = 0, total = 0, done = 0, hit = 0;
for (; done < rounds && Date.now() - t0 < 50000; done++) {
  const srv = spawn(exe, ['serve', '--data', data], { windowsHide: true, stdio: ['pipe', 'pipe', 'inherit'] });
  const port = await new Promise((ok, no) => { srv.once('error', no); srv.stdout.once('data', d => ok(+String(d).trim().split(':').pop())); });
  const socks = [];
  const res = await Promise.all(Array.from({ length: 8 }, () => new Promise(ok => {
    const s = connect(port, '127.0.0.1'); socks.push(s);
    const t = setTimeout(() => ok('travou'), 3000), end = v => { clearTimeout(t); ok(v); };
    s.on('error', e => end(e.message)); s.once('data', d => end(String(d).startsWith('HTTP/1.1 200') ? 'ok' : 'ruim'));
    s.write(`GET /shared/icons/save.svg HTTP/1.1\r\nHost: 127.0.0.1:${port}\r\n\r\n`);
  })));
  const n = res.filter(x => x === 'travou').length;
  total += res.length; stuck += n; hit += n > 0; bad += res.filter(x => x !== 'ok' && x !== 'travou').length;
  socks.forEach(s => s.destroy()); srv.stdin.end();
  await new Promise(r => srv.exitCode !== null ? r() : srv.once('exit', r));
}
rmSync(data, { recursive: true, force: true, maxRetries: 5, retryDelay: 200 });
console.log(`${done} aberturas, ${hit} com trava; ${total} conexões, ${stuck} travadas, ${bad} com erro, ${((Date.now() - t0) / 1000).toFixed(1)}s`);
process.exitCode = stuck || bad ? 1 : 0;
