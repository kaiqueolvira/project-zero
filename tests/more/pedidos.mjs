// A trava do MCP, igual ao uso real: ligar pasta, compartilhar e abrir endereço só acontecem depois do sim da pessoa na tela.
import { existsSync, mkdirSync, mkdtempSync, readdirSync, rmSync } from 'node:fs'; import { tmpdir } from 'node:os'; import { join } from 'node:path'; import http from 'node:http';
import { assert, dorme, espera, igual } from './util.mjs';
export const recusa = async (p, q, m) => { let e = ''; await p.catch(y => { e = y.message; }); assert(q.test(e), `${m}: ${e || 'não recusou'}`); };
const pedidos = async x => {
  const { page, mcp } = x, pasta = mkdtempSync(join(tmpdir(), 'so-ped-')), vi = [], s = http.createServer((q, r) => { vi.push(q.url); r.writeHead(200, { 'content-type': 'text/html' }).end('<title>Oi</title>'); }); await new Promise(ok => s.listen(0, '127.0.0.1', ok)); s.unref();
  const cx = page.locator('.eq-ped'), bt = n => cx.getByRole('button', { name: n, exact: true }), nada = () => !existsSync(join(pasta, 'SuperOffice'));
  try {
    const a = await mcp.tool('equipe_pasta', { pasta, nome: 'Ana' }); assert(a.pendente && a.pedido && /confirmar na tela/.test(a.aviso), 'fica pendente'); assert(nada(), 'nada escrito na pasta'); igual((await mcp.tool('equipe')).ligada ?? false, false, 'continua desligada');
    igual((await mcp.tool('equipe_pasta', { pasta, nome: 'Ana' })).pedido, a.pedido, 'o mesmo pedido não se repete'); await recusa(mcp.tool('pedido_decidir', { id: a.pedido, permitir: true, marca: (await mcp.tool('pedidos'))[0].marca }), /só a pessoa/, 'o MCP não responde por ela'); assert(nada(), 'ainda nada');
    await cx.getByText('Ligar uma pasta da equipe').waitFor(); await cx.getByText(pasta).waitFor(); await bt('Recusar').click(); await cx.waitFor({ state: 'hidden' }); igual((await mcp.tool('pedidos')).length, 0, 'recusado sai da fila'); assert(nada(), 'recusado não liga');
    await recusa(mcp.tool('equipe_compartilhar', { tab: 'x', id: 'y' }).then(r => { if (r.pendente) throw new Error('pendente'); }), /pendente/, 'compartilhar também espera'); await bt('Recusar').click(); await cx.waitFor({ state: 'hidden' });
    // Arquivos e Assistente não têm comando que abre endereço.
    if ((await mcp.rpc('tools/list')).result.tools.some(t => t.name.endsWith('_web_pagina'))) { const url = `http://127.0.0.1:${s.address().port}/segredo`; assert((await mcp.tool('web_pagina', { url })).pendente, 'endereço espera'); await cx.getByText(url).waitFor(); await dorme(300); igual(vi, [], 'nenhum acesso antes do sim'); await bt('Recusar').click(); await cx.waitFor({ state: 'hidden' }); igual(vi, [], 'nem depois do não'); }
    // Tudo o que publica, grava em pasta da nuvem, busca na internet ou guarda código também espera a pessoa.
    const tem = (await mcp.rpc('tools/list')).result.tools.map(k => k.name), u = `http://127.0.0.1:${s.address().port}/`, G = { pasta_guardar: { pasta, nome: 'a.txt', base64: 'YQ==' }, pasta_minha: { pasta }, publicar_lugar: { endereco: u, publico: u }, publicar_enviar: { envio: 'e', nome: 'a.txt', item: 'i', base64: 'YQ==' }, youtube_ligar: { cliente: 'a', segredo: 'b' }, youtube_enviar: { envio: 'e', titulo: 'a', base64: 'YQ==' }, projeto_pacote: { id: 'x', pasta }, planilha_ligar: { lista: 'x', pasta }, lugar_procurar: { q: 'Rua Um' }, tabela_ligar: { url: u }, tabela_atualizar: { componente: 'x' }, suplemento_gravar: { nome: 'a', codigo: 'a' } };
    for (const [k, v] of Object.entries(G)) { if (!tem.some(n => n === k || n.endsWith('_' + k))) continue; const r = await mcp.tool(k, v); assert(r.pendente && r.pedido, k + ' espera a pessoa'); await cx.waitFor(); await bt('Recusar').click(); await cx.waitFor({ state: 'hidden' }); } igual(vi, [], 'nenhum endereço aberto'); assert(!readdirSync(pasta).length, 'nada gravado na pasta');
    await mcp.tool('equipe_pasta', { pasta, nome: 'Ana' }); await bt('Permitir').click(); await espera(() => !nada() && readdirSync(join(pasta, 'SuperOffice', 'pessoas')).length === 1, 'permitido liga a pasta'); await cx.waitFor({ state: 'hidden' }); igual((await mcp.tool('equipe')).nome, 'Ana', 'ligada com o nome pedido');
  } finally { s.close(); rmSync(pasta, { recursive: true, force: true }); }
};
pedidos.amb = { SO_MCP_DIRETO: '', SO_REDE_LOCAL: '1' };
export default pedidos;
