// Mala direta com contatos .vcf exportados do Outlook: colunas usadas, acentos antigos e registro na página.
import { pubP } from './publicador.util.mjs'; import { writeFileSync } from 'node:fs'; import { join } from 'node:path';
await pubP('contatos', async c => {
  const { clicar, d, confere, arquivo, data, shot, mcp } = c, J = JSON.stringify, f = join(data, 'contatos.vcf');
  writeFileSync(f, ['BEGIN:VCARD', 'VERSION:2.1', 'N;LANGUAGE=pt-br;CHARSET=Windows-1252:Conceição;João', 'FN:João Conceição', 'ORG:Padaria Sol', 'EMAIL;PREF;INTERNET:joao@exemplo.com', 'ADR;WORK:;;Rua A, 10;Santos;SP;11000-000;Brasil', 'END:VCARD', 'BEGIN:VCARD', 'VERSION:2.1', 'N:Lima;Ana', 'END:VCARD', ''].join('\r\n'), 'latin1');
  await arquivo(() => clicar('mala-dados'), f); await d('D.mala?.cols', ['Nome', 'Sobrenome', 'Empresa', 'Endereço', 'Cidade', 'Estado', 'CEP', 'País', 'E-mail'], 'só as colunas usadas'); await d('D.mala.linhas.map(l => [l[0], l[1], l[4]])', [['João', 'Conceição', 'Santos'], ['Ana', 'Lima', '']], 'contatos com acento'); await shot('contatos');
  const r = await mcp.tool('dados', { arquivo: f }); confere(r.linhas.length === 2 && r.tabela === 'Contatos', 'pelo MCP: ' + J(r)); writeFileSync(f, 'nada'); const e = await mcp.tool('dados', { arquivo: f }).catch(e => e.message); confere(/nenhum contato/.test(e), 'arquivo sem contatos: ' + J(e));
});
