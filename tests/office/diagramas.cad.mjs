// Desenho do AutoCAD (.dwg) e Visio antigo (.vsd): abrir, inserir, exportar, converter vários de uma vez e estêncil; margens do texto no .vsdx.
import { join } from 'node:path'; import { readFileSync, writeFileSync } from 'node:fs';
import { diagP } from './diagramas.util.mjs'; import { dirname } from 'node:path'; import { fileURLToPath } from 'node:url';
const root = dirname(dirname(dirname(fileURLToPath(import.meta.url))));
await diagP('cad', async c => {
  const { confere, page, api, novo, clicar, dlg, d, D, arquivo, baixado, poe, forma, data, shot } = c, T = t => ({ texto: { ps: [{ rs: [{ t }] }] } }), am = n => join(root, 'tests', 'office', 'amostras-visio', n), b64 = f => readFileSync(f).toString('base64');
  const abre = async (nome, dados) => { const r = await api('importar', { nome, dados }); return r.modelo ?? r; }, plano = v => v.flatMap(o => [o, ...plano(o.objs ?? [])]), txt = o => (o.texto?.ps ?? []).map(p => p.rs.map(r => r.t).join('')).join('\n');
  const li = (c, x, y, X, Y) => ['0', 'LINE', '8', c, '10', x, '20', y, '11', X, '21', Y].join('\n'), dxf = (...v) => ['0', 'SECTION', '2', 'ENTITIES', ...v, '0', 'ENDSEC', '0', 'EOF'].join('\n');
  // Exportar pela tela e em cada versão; o tamanho e o texto voltam
  await novo({ w: 500, h: 300 }); await poe(forma(40, 40, 120, 60, T('Sala é ampla')), forma(300, 160, 100, 80, { geo: 'ellipse' })); const m0 = await D('D');
  // DWG: só com a biblioteca aprovada pelo dono (rode com DWG=1). Sem ela, o arquivo é recusado com o caminho a seguir.
  const DWG = !!process.env.DWG, ex = DWG ? 'dwg' : 'dxf'; let x;
  if (DWG) {
  for (const [ano, cab] of [['2000', 'AC1015'], ['2004', 'AC1018'], ['2007', 'AC1021'], ['2010', 'AC1024'], ['2013', 'AC1027'], ['2018', 'AC1032']]) {
    const x = await api('exportar', { modelo: m0, formato: 'dwg', ano }), bin = Buffer.from(x.dados, 'base64'); confere(bin.toString('latin1', 0, 6) === cab, `cabeçalho de ${ano}: ${bin.toString('latin1', 0, 6)}`);
    const v = plano((await abre('volta.dwg', x.dados)).paginas[0].objs); confere(v.some(o => txt(o) === 'Sala é ampla'), `texto na versão ${ano}`); confere(v.length >= 3, `formas na versão ${ano}: ${v.length}`);
  }
  x = await baixado(async () => { await clicar('exportar-dwg'); await dlg({ ano: '2007' }); }); confere(x.caminho.endsWith('.dwg') && readFileSync(x.caminho).toString('latin1', 0, 6) === 'AC1021', 'exportado pela faixa');
  // Desenhos gravados pelo próprio AutoCAD
  for (const f of ['CIRCLE1.DWG', 'poly_self_intersection.dwg']) { const m = await abre(f, readFileSync(join(root, 'tests', 'office', 'amostras-cad', f)).toString('base64')); confere(plano(m.paginas[0].objs).length > 0, 'arquivo real: ' + f); }
  } else { let e = ''; await abre('a.dwg', Buffer.from('AC1027 qualquer coisa').toString('base64')).catch(y => { e = y.message; }); confere(/salve como \.dxf/.test(e), 'DWG recusado com orientação: ' + e); confere(!await page.evaluate(() => window.__so.cmds.has('exportar-dwg')), 'sem botão de DWG'); }
  // Inserir um DWG com camadas como objeto só
  const planta = join(data, 'planta.' + ex), outro = join(data, 'corte.' + ex), emDwg = async (tx, f) => writeFileSync(f, !DWG ? tx : Buffer.from((await api('exportar', { modelo: await abre('a.dxf', Buffer.from(tx).toString('base64')), formato: 'dwg' })).dados, 'base64')); await emDwg(dxf(li('Paredes', 0, 0, 100, 0), li('Paredes', 100, 0, 100, 50), li('Portas', 20, 0, 20, 10)), planta); await emDwg(dxf(li('Eixo', 0, 0, 0, 90)), outro);
  await novo({ w: 500, h: 300 }); await arquivo(() => clicar('cad-inserir'), planta); await dlg({ como: 'objeto' }); await d('[D.paginas[0].objs.length, D.paginas[0].objs[0].objs.length, D.paginas[0].objs[0].cad.camadas.map(c => c.nome).sort()]', [1, 3, ['Paredes', 'Portas']], 'DWG como objeto, com camadas');
  // Vários de uma vez: páginas e estêncil; o que não abre é avisado
  const ruim = join(data, 'ruim.' + ex); writeFileSync(ruim, 'AC1027 nada disto'); await arquivo(() => clicar('cad-varios'), [planta, outro, ruim]); await dlg({ como: 'paginas' }); await d('D.paginas.map(p => [p.nome, p.objs.length]).slice(1)', [['planta', 3], ['corte', 1]], 'uma página para cada'); await page.locator('.toast', { hasText: 'ruim.' + ex }).first().waitFor();
  await arquivo(() => clicar('cad-varios'), [planta, outro]); await dlg({ como: 'estencil', nome: 'Peças' }); await page.locator('.painel.esq [data-forma]').first().waitFor(); const es = (await api('estenceis', {})).estenceis.find(e => e.nome === 'Peças'); confere(es?.formas.map(f => f.nome).join() === 'planta,corte', 'estêncil: ' + es?.formas.map(f => f.nome));
  // Visio 2003: texto, setas, tamanho de letra e formas de mestre
  let v = await abre('linhas.vsd', b64(am('Visio11FormatLine.vsd'))), o = plano(v.paginas[0].objs); confere(o.length === 100, 'formas do .vsd: ' + o.length); confere(o.some(q => txt(q) === 'Weight 3 pt'), 'texto do .vsd'); confere(o.filter(q => q.linha?.ini || q.linha?.fim).length > 20, 'setas'); { const tm = [...new Set(o.flatMap(q => (q.texto?.ps ?? []).flatMap(p => p.rs.map(r => r.tam))))].sort(); confere(tm.join() === '6,8', 'tamanhos de letra do arquivo: ' + tm); } const mg = o.find(q => txt(q) === '23 end').texto.m; confere(mg?.every(z => Math.abs(z - 1) < .1), 'margens: ' + mg);
  v = await abre('mestres.vsd', b64(am('fdo86729-ms1252.vsd'))); confere(v.paginas[0].objs.length === 3, 'formas que só existem no mestre: ' + v.paginas[0].objs.length); v = await abre('2000.vsd', b64(am('Visio6PlanWithDimensions.vsd'))); confere(plano(v.paginas[0].objs).length > 3, 'Visio 2000: ' + plano(v.paginas[0].objs).length);
  let er = ''; await abre('5.vsd', b64(am('Visio5PlanWithDimensions.vsd'))).catch(e => { er = e.message; }); confere(/Visio 5/.test(er), 'versão antiga recusada: ' + er);
  await arquivo(() => clicar('est-importar'), am('fdo86729-ms1252.vsd')); await c.ate(async () => (await api('estenceis', {})).estenceis.some(e => e.formas.map(f => f.nome).join() === 'Rectangle,Circle,Right Triangle'), true, 'estêncil do arquivo antigo');
  await shot('cad-vsd');
  // .mpp do Project vira Gantt, com ligação entre as tarefas; arquivo estragado é recusado com motivo
  await novo({ w: 960, h: 540 }); await arquivo(() => clicar('gantt-projeto'), join(root, 'tests', 'more', 'amostras', 'plano.mpp')); await dlg({}); await c.ate(() => D("[D.paginas[0].objs.filter(o => /Comprar aço|Montar/.test(JSON.stringify(o.texto ?? ''))).length >= 2, D.paginas[0].objs.some(o => o.de && o.para)]"), [true, true], 'Gantt do .mpp'); er = ''; await api('projeto_mpp', { nome: 'x.mpp', dados: Buffer.from('nada').toString('base64') }).catch(e => { er = e.message; }); confere(er.length > 5, 'recusa o que não é .mpp'); await shot('cad-mpp');
}, { allowErrors: ["400"] });
