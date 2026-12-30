// Avisos com a Agenda fechada e troca de regras por arquivo.
import { assert, base, dorme, espera, exe, f, igual, iso } from './base.mjs'; import { spawn } from 'node:child_process'; import { readFileSync } from 'node:fs'; import { join } from 'node:path';
const ini = m => { const d = new Date(Date.now() + m * 6e4), p = v => String(v).padStart(2, '0'); return `${d.getFullYear()}-${p(d.getMonth() + 1)}-${p(d.getDate())}T${p(d.getHours())}:${p(d.getMinutes())}`; };
export default {
  fundo: async x => {
    const { page, mcp, vai, dlg, data, toast } = x, anotado = () => { try { return JSON.parse(readFileSync(join(data, 'agenda', '.fundo-teste.json'), 'utf8')); } catch { return {}; } };
    assert(!anotado().ligado, 'nasce desligado'); await vai('opcoes'); await page.evaluate(() => document.querySelectorAll('dialog[open] details').forEach(e => { e.open = true; })); await dlg({ fundo: true }); await toast('Opções salvas'); await espera(() => anotado().ligado === true, 'ligar pela tela');
    assert(/agenda-fundo --data /.test(anotado().linha), 'linha do início com o Windows');
    const [a] = [await mcp.tool('evento_gravar', { titulo: 'Dentista', inicio: ini(10), lembrete: 15, local: 'Centro' })]; await mcp.tool('evento_gravar', { titulo: 'Longe', inicio: ini(300), lembrete: 15 });
    // O programa de verdade, no modo que escreve o aviso em vez de mostrar.
    const saiu = [], p = spawn(exe, ['agenda-fundo', '--data', data, '--sem-tela'], { windowsHide: true, stdio: ['ignore', 'pipe', 'inherit'] }); let buf = '', fim = false; p.stdout.on('data', d => { buf += d; const l = buf.split(/\r?\n/); buf = l.pop(); saiu.push(...l); }); p.on('exit', () => { fim = true; });
    try {
      await espera(() => saiu.length === 1, 'aviso com o app fechado'); const v = JSON.parse(saiu[0]); igual(v.titulo, 'Dentista', 'título'); assert(/^\d\d:\d\d · Centro$/.test(v.texto), 'hora e local: ' + v.texto); await dorme(900); igual(saiu.length, 1, 'avisa uma vez só');
      const q = spawn(exe, ['agenda-fundo', '--data', data, '--sem-tela'], { windowsHide: true, stdio: 'ignore' }); await espera(() => q.exitCode === 0, 'uma cópia só');
      await mcp.tool('evento_gravar', { titulo: 'Outro', inicio: ini(5), lembrete: 15 }); await espera(() => saiu.length === 2 && JSON.parse(saiu[1]).titulo === 'Outro', 'evento novo avisa'); igual(await mcp.tool('fundo_ronda'), [], 'nada repetido pelo MCP');
      await mcp.tool('config', { fundo: false }); await espera(() => fim && saiu.at(-1) === 'fim', 'desligar encerra o programa'); igual(anotado().ligado, false, 'sai do início do Windows'); assert(a, 'evento');
    } finally { if (!fim) p.kill(); }
  },
  regras_arquivo: async x => {
    const { page, mcp, aba, vai, c, dlg, baixa, escolhe, erro, toast } = x, { est } = base(x), rs = async () => (await est()).regras;
    const pt = await mcp.tool('pasta_gravar', { nome: 'Loja' }), pasta = pt.id ?? (await est()).pastas.find(p => p.nome === 'Loja').id; await mcp.tool('regra_gravar', { nome: 'Ofertas', se: { assunto: ['oferta'] }, acoes: [{ tipo: 'mover', valor: pasta }] }); await mcp.tool('regra_gravar', { nome: 'Lidas', de: 'zé', marcar_lido: true });
    await aba('Organizar'); await vai('regras'); await page.getByLabel('Marcar Ofertas', { exact: true }).waitFor(); const a = await baixa(() => c('regras_exportar')); igual(a.nome, 'regras.json', 'nome do arquivo'); const j = JSON.parse(a.b); igual(j.regras.length, 2, 'as duas'); igual(j.nomes.pastas[pasta], 'Loja', 'nome da pasta');
    await mcp.tool('regra_excluir', { ids: (await rs()).map(r => r.id) }); await mcp.tool('pasta_excluir', { id: pasta });
    await escolhe(() => vai('regras_importar'), f('regras.json', a.b, 'application/json')); await page.locator('dialog[open]', { hasText: 'não existe aqui: Loja' }).waitFor(); await dlg(); igual((await rs()).map(r => r.nome), ['Lidas'], 'a que dá entra, a outra explica');
    await mcp.tool('regra_excluir', { ids: (await rs()).map(r => r.id) }); await mcp.tool('pasta_gravar', { nome: 'Loja' }); const nova = (await est()).pastas.find(p => p.nome === 'Loja').id; assert(nova !== pasta, 'pasta nova'); await escolhe(() => vai('regras_importar'), f('regras.json', a.b, 'application/json')); await toast('2 regra(s)');
    const r = (await rs()).find(r => r.nome === 'Ofertas'); igual(r.acoes[0].valor, nova, 'liga na pasta de mesmo nome'); igual(r.se.assunto, ['oferta'], 'condição'); await erro('regras_importar', { nome: 'x', base64: Buffer.from('{}').toString('base64') });
  },
};
