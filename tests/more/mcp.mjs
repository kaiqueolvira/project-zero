// Cliente do MCP dos testes. O ambiente protege o computador da pessoa: cofre de senhas numa pasta de teste e nunca a área de transferência verdadeira.
import { spawn } from 'node:child_process'; import { mkdtempSync } from 'node:fs'; import { tmpdir } from 'node:os'; import { join } from 'node:path'; import { createInterface } from 'node:readline';
export const amb = { ...process.env, SO_AI_MODEL: process.env.SO_AI_MODEL ?? 'gemma3:270m', SO_AREA_HTML: 'Version:0.9', SO_COFRE: mkdtempSync(join(tmpdir(), 'so-cofre-')) };
/** `extra` muda o ambiente. Por padrão sem a confirmação na tela (só vale em pasta temporária); `{ SO_MCP_DIRETO: "" }` liga a trava, como no uso real (parte `pedidos`). */
export function mcpClient(exe, app, data, extra = {}) {
  const p = spawn(exe, ['mcp', app, '--data', data], { windowsHide: true, env: { ...amb, SO_MCP_DIRETO: '1', ...extra }, stdio: ['pipe', 'pipe', 'inherit'] }); const wait = new Map(); let n = 0;
  createInterface({ input: p.stdout }).on('line', l => { const m = JSON.parse(l); wait.get(m.id)?.(m); wait.delete(m.id); });
  const rpc = (method, params = {}) => new Promise((ok, no) => { const id = ++n; const t = setTimeout(() => no(new Error('MCP sem resposta: ' + method)), 50000); wait.set(id, m => { clearTimeout(t); ok(m); }); p.stdin.write(JSON.stringify({ jsonrpc: '2.0', id, method, params }) + '\n'); });
  return { rpc, tool: async (c, a = {}) => { const { result: r } = await rpc('tools/call', { name: `${app}_${c}`, arguments: a }); if (r.isError) throw new Error(r.content[0].text); try { return JSON.parse(r.content[0].text); } catch { return r.content[0].text; } }, close: () => p.stdin.end() };
}
