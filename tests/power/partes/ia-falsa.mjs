import { execFileSync } from 'node:child_process';
// IA de mentira nesta máquina, com respostas em fila. Importe antes de comum.mjs: o harness copia o ambiente ao carregar.
import { createServer } from 'node:http';
export const ia = { fila: [], pedidos: [] };
const s = createServer((q, r) => { let b = ''; q.on('data', d => { b += d; }); q.on('end', async () => {
  r.setHeader('Content-Type', 'application/json'); if (q.url.endsWith('/tags')) return r.end(JSON.stringify({ models: [{ name: 'teste:1b', capabilities: ['completion'] }] }));
  ia.pedidos.push(JSON.parse(b || '{}')); let x = ia.fila.shift(); if (typeof x === 'function') x = await x(ia.pedidos.at(-1)); r.end(JSON.stringify(x === undefined ? { error: 'fila vazia' } : { message: { content: typeof x === 'string' ? x : JSON.stringify(x) }, done: true }) + '\n');
}); });
// sem await: quem espera aqui deixa comum.mjs copiar o ambiente antes da hora
const porta = +execFileSync(process.execPath, ['-e', "const s=require('net').createServer().listen(0,'127.0.0.1',()=>{process.stdout.write(String(s.address().port));s.close()})"], { windowsHide: true }); process.env.SO_OLLAMA_PORTA = String(porta); s.on('error', e => { throw e; }); s.listen(porta, '127.0.0.1'); s.unref();
/** Servidor local para API e MCP. f(pedido, corpo) devolve o objeto da resposta. */
export const servidor = async f => { const visto = [], z = createServer((q, r) => { let b = ''; q.on('data', d => { b += d; }); q.on('end', () => { visto.push({ metodo: q.method, url: q.url, cab: q.headers, corpo: b }); r.setHeader('Content-Type', 'application/json'); r.end(JSON.stringify(f(q, b ? JSON.parse(b) : null))); }); }); await new Promise(x => z.listen(0, '127.0.0.1', x)); z.unref(); return { url: `http://127.0.0.1:${z.address().port}`, visto }; };
