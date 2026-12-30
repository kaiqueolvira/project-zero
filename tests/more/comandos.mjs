// Lista os comandos MCP de um app em uma linha cada: node tests/more/comandos.mjs agenda [filtro]
import { mkdtempSync, rmSync } from 'node:fs'; import { tmpdir } from 'node:os'; import { join } from 'node:path';
import { mcpClient } from './mcp.mjs'; import { exe } from './util.mjs';
const [app, q = ''] = process.argv.slice(2), d = mkdtempSync(join(tmpdir(), 'so-cmd-')), m = mcpClient(exe, app, d);
await m.rpc('initialize', { protocolVersion: '2025-06-18', capabilities: {}, clientInfo: { name: 'lista', version: '1' } });
const r = await m.rpc('tools/list', {}); const tipo = p => p.enum ? p.enum.join('/') : p.type === 'array' ? `[${p.items ? tipo(p.items) : ''}]` : p.type === 'object' && p.properties ? `{${Object.keys(p.properties)}}` : ({ string: 's', integer: 'n', number: 'n', boolean: 'b', object: 'obj' })[p.type] ?? '*';
for (const t of (r.tools ?? r.result?.tools).filter(t => t.name.includes(q))) console.log(`${t.name.replace(app + '_', '')}(${Object.entries(t.inputSchema.properties ?? {}).map(([k, p]) => k + (t.inputSchema.required?.includes(k) ? '!' : '') + ':' + tipo(p)).join(', ')}) — ${t.description.slice(0, 260)}`);
m.close(); setTimeout(() => { try { rmSync(d, { recursive: true, force: true }); } catch { } process.exit(); }, 300);
