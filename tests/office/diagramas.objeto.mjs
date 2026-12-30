// Objetos incorporados no Diagramas: planilha, arquivo e modelo 3D, com ida e volta no .vsdx.
import { writeFileSync, readFileSync } from 'node:fs'; import { join } from 'node:path';
import { diagP } from './diagramas.util.mjs'; const J = JSON.stringify;
await diagP('objeto', async ({ page, clicar, dlg, confere, baixado, arquivo, shot, data, sel, D, d, api }) => {
  const O = 'D.paginas[0].objs'; await clicar('objeto'); await clicar('obj-planilha'); await d(O + '[0]?.obj?.nome', v => /xlsx$/.test(v ?? ''), 'planilha nova'); await clicar('desfazer'); await d(O + '.length', 0, 'desfaz'); await clicar('refazer');
  const tx = join(data, 'nota.txt'); writeFileSync(tx, 'medidas da bomba'); await clicar('objeto'); await clicar('obj-arquivo'); await dlg({ de: 'cam', caminho: tx, icone: true }); await d(O + '[1]?.obj?.nome', 'nota.txt', 'arquivo como ícone'); await sel(await D(O + '[1].id')); await clicar('objeto'); const b = await baixado(() => clicar('obj-salvar')); confere(readFileSync(b.caminho, 'utf8') === 'medidas da bomba', 'salva o objeto de volta');
  const obj = join(data, 'peca.obj'); writeFileSync(obj, 'v 0 0 0\nv 1 0 0\nv 0 1 0\nv 0 0 1\nf 1 3 2\nf 1 2 4\nf 1 4 3\nf 2 3 4\n'); await arquivo(() => clicar('modelo-3d'), obj); await d(O + '.length', 3, 'modelo 3D na página'); await shot('objeto');
  // O Visio mostra a figura; aqui o objeto continua editável depois de salvar em .vsdx
  const antes = await D(O + '.map(o => o.obj?.dados?.length)'), r = await api('importar', { nome: 'o.vsdx', dados: (await api('exportar', { modelo: await D('D'), formato: 'vsdx' })).dados }), v = (r.modelo ?? r).paginas[0].objs; confere(v.length === 3 && v.every(o => o.tipo === 'imagem') && J(v.map(o => o.obj?.dados?.length)) === J(antes) && antes.every(n => n > 0), 'objetos voltam do .vsdx ' + J([antes, v.map(o => o.obj?.nome)])); void page;
});
