import { assert, espera, igual } from '../util.mjs';
export default {
  abre: async x => { const { page, shot, aba } = x; await page.locator('.rico').first().waitFor(); await shot('1-inicio');
    const src = await page.evaluate(async () => (await fetch('index.html')).text()), ids = [...src.split('const tabs')[1].split('const ades')[0].matchAll(/'([a-z][a-z_0-9]+)'/g)].map(m => m[1]), falta = await page.evaluate(l => l.filter(i => !window.__so.cmds.has(i)), [...new Set(ids)]); assert(!falta.length, 'comandos da faixa sem registro: ' + falta.join(' '));
    for (const a of ['Inserir', 'Desenhar', 'Tabela', 'Matemática', 'Áudio e vídeo', 'Página', 'Seção', 'Revisão', 'Exibir', 'Arquivo']) { await aba(a); await shot('aba-' + a.toLowerCase().replace(/[^a-z]/g, '')); } }
};
