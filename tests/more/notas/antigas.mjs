import { teste, assert, espera, igual, recarrega, PNG } from '../util.mjs';
import { join } from 'node:path'; import { existsSync, readFileSync, writeFileSync } from 'node:fs';
const base = x => ({ arv: () => x.mcp.tool('arvore'), pag: i => x.mcp.tool('pagina_ler', { id: i }) });
export default {
texto: async x => { const { page, mcp, shot, aba, c, t, foco } = x, { arv, pag } = base(x); let tit;
  await page.locator('.rico').first().waitFor(); await shot('0-abertura');
  // marca clicável grava feita
  await page.locator('[data-marca=tarefa]').click({ position: { x: 8, y: 8 } });
  await espera(async () => (await pag('p1')).caixas[0].html.includes('data-feita="1"'), 'marcar tarefa como feita');
  // página nova, título e texto livre
  await c('nova_pagina'); await foco('.cab input'); await page.keyboard.type('Compras do mês'); tit = 'Compras do mês';
  const id = (await espera(async () => (await arv()).paginas.find(p => p.titulo === tit), 'título gravado')).id;
  const tela = await page.locator('.tela').boundingBox();
  await page.mouse.click(tela.x + 60, tela.y + 60); await foco('.rico'); await page.keyboard.type('Orçamento 120*3+40= ');
  await espera(async () => (await pag(id)).texto.includes('40=400'), 'conta no texto');
  // formatação: cada botão muda o HTML gravado
  const sel = async () => { await page.locator('.cx .rico').last().click(); await page.keyboard.press('Control+a'); }, html = async () => (await pag(id)).caixas.map(x => x.html).join('');
  const fmt = async (id2, re, off = true) => { await sel(); await c(id2); await espera(async () => re.test(await html()), id2 + ' aplicado'); if (off) { await sel(); await c(id2); await espera(async () => !re.test(await html()), id2 + ' retirado'); } };
  await fmt('negrito', /<b>/); await fmt('italico', /<i>/); await fmt('sublinhado', /<u>/); await fmt('tachado', /<(s|strike)>/); await fmt('sobrescrito', /<sup>/); await fmt('subscrito', /<sub>/);
  for (const [i, cor, re] of [['cor_marca', '#ffff00', /background-color: ?(rgb\(255, 255, 0|#ffff00)/], ['cor_letra', '#ff0000', /[^-]color: ?(rgb\(255, 0, 0|#ff0000)/]]) { await sel(); await c(i); await page.locator(`.balao.cores [aria-label="Cor ${cor}"]`).first().click(); await espera(async () => re.test(await html()), i); }
  await sel(); await page.getByLabel('Tamanho da fonte').selectOption('28'); await espera(async () => /font-size: ?28px/.test(await html()), 'tamanho');
  await sel(); await page.getByLabel('Fonte', { exact: true }).selectOption('Georgia'); await espera(async () => /Georgia/.test(await html()), 'fonte');
  await sel(); await page.getByLabel('Estilo', { exact: true }).selectOption('h2'); await espera(async () => /<h2/.test(await html()), 'estilo');
  await sel(); await c('limpar_formato'); await espera(async () => !/<h2|font-size/.test(await html()), 'limpar formato');
  await fmt('lista_pontos', /<ul>/); await fmt('lista_num', /<ol>/);
  await sel(); await c('centro'); await espera(async () => /center/.test(await html()), 'centro'); await sel(); await c('direita'); await espera(async () => /right/.test(await html()), 'direita'); await sel(); await c('esquerda'); await espera(async () => /left/.test(await html()), 'esquerda');
  await sel(); await c('recuo_mais'); await espera(async () => /blockquote|margin/.test(await html()), 'recuo'); await sel(); await c('recuo_menos'); await espera(async () => !/blockquote/.test(await html()), 'recuo menos');
  // marcas
  await page.locator('.cx .rico').last().click(); await page.keyboard.press('Control+End'); await page.keyboard.press('Enter'); await page.keyboard.type('Pagar luz'); await t('marcar', 'Importante'); await espera(async () => (await mcp.tool('marcas_listar', { marca: 'importante' })).some(m => m.texto === 'Pagar luz'), 'marca pelo botão');
  await page.keyboard.press('Control+1'); await espera(async () => (await mcp.tool('marcas_listar', { marca: 'tarefa' })).some(m => m.texto === 'Pagar luz'), 'marca pelo teclado');
  await c('tirar_marca'); await espera(async () => !(await html()).includes('data-marca'), 'tirar marca'); await page.keyboard.press('Control+1');
  // inserir
  await aba('Inserir'); await page.keyboard.press('Enter'); await c('tirar_marca').catch(() => {});
  await c('inserir_data'); await espera(async () => (await html()).includes(new Date().toLocaleDateString('pt-BR')), 'data'); await c('inserir_datahora'); await espera(async () => /\d\d:\d\d/.test(await html()), 'data e hora');
  await c('simbolo'); await page.locator('.balao .simb button', { hasText: '√' }).first().click(); await espera(async () => (await html()).includes('√'), 'símbolo'); await page.keyboard.press('Escape');
},
tabelas: async x => { const { page, shot, aba, c, dlg, baixa, escolhe, arrasta, foco } = x, { arv, pag } = base(x); let tit; await page.locator('.rico').first().waitFor();
  // página nova, título e texto livre
  await c('nova_pagina'); await foco('.cab input'); await page.keyboard.type('Compras do mês'); tit = 'Compras do mês';
  const id = (await espera(async () => (await arv()).paginas.find(p => p.titulo === tit), 'título gravado')).id;
  const tela = await page.locator('.tela').boundingBox();
  await page.mouse.click(tela.x + 60, tela.y + 60); await foco('.rico'); await page.keyboard.type('Lista: ');
  const html = async () => (await pag(id)).caixas.map(x => x.html).join('');
  await aba('Inserir');
  await page.locator('.rico').first().click(); await page.keyboard.press('Control+End');
  await c('link'); await dlg({ u: 'https://exemplo.com.br/a', t: 'Exemplo' }); await espera(async () => /href="https:\/\/exemplo.com.br\/a"/.test(await html()), 'link');
  await c('link_pagina'); await dlg({ p: '#p=p1' }); await espera(async () => /href="#p=p1"/.test(await html()), 'link de página');
  await c('separador'); await espera(async () => /<hr/.test(await html()), 'linha');
  await c('tabela'); await page.getByText('Outro tamanho…').click(); await dlg({ l: 3, c: 2 }); await espera(async () => ((await html()).match(/<tr/g) ?? []).length === 3, 'tabela 3x2');
  await page.locator('.rico td').first().click(); for (const x of ['Item', 'Valor', 'pera', '9', 'abacaxi', '12']) { await page.keyboard.type(x); if (x !== '12') await page.keyboard.press('Tab'); }
  const conta = async (r, d) => espera(async () => { const h = await html(); return (h.match(/<tr/g) ?? []).length === r && (h.match(/<td/g) ?? []).length === d; }, `tabela com ${r} linhas e ${d} células`);
  await aba('Tabela'); await page.locator('.rico td').nth(2).click(); await c('ordenar_tabela'); await espera(async () => { const x = (await pag(id)).texto, [i, a, p] = ['Item', 'Abacaxi', 'Pera'].map(t => x.indexOf(t)); return i >= 0 && i < a && a < p; }, 'ordenar tabela');
  await c('linha_acima'); await conta(4, 8); await c('linha_abaixo'); await conta(5, 10); await c('coluna_esq'); await conta(5, 15); await c('coluna_dir'); await conta(5, 20); await shot('1-tabela');
  await c('excluir_coluna'); await conta(5, 15); await page.locator('.rico td').first().click(); await page.locator('.rico td').nth(3).click(); await c('excluir_linha'); await conta(4, 12);
  await aba('Inserir'); await c('tabela'); await page.getByText('Outro tamanho…').click(); await dlg({ l: 1, c: 1 }); await espera(async () => ((await html()).match(/<table/g) ?? []).length === 2, 'segunda tabela'); await aba('Tabela'); await page.locator('.rico table').last().locator('td').first().click(); await c('excluir_tabela'); await espera(async () => ((await html()).match(/<table/g) ?? []).length === 1, 'excluir tabela');
  // anexos
  await aba('Inserir');   await escolhe(() => c('imagem'), [{ name: 'foto.png', mimeType: 'image/png', buffer: PNG }]); await espera(async () => (await pag(id)).caixas.some(x => x.tipo === 'imagem'), 'imagem'); await page.waitForFunction(() => document.querySelector('.cx img')?.naturalWidth > 0);
  await escolhe(() => c('arquivo'), [{ name: 'nota.txt', mimeType: 'text/plain', buffer: Buffer.from('conteúdo') }]); const bx = await baixa(() => c('baixar_anexo')); igual([bx.nome, bx.t], ['nota.txt', 'conteúdo'], 'anexo volta igual');
  // mover, alargar e excluir caixa
  const cx = page.locator('.cx').last(); await cx.scrollIntoViewIfNeeded(); await cx.hover(); let b = await cx.boundingBox(); await arrasta(b.x + 50, b.y + 5, b.x + 130, b.y + 5); await espera(async () => (await pag(id)).caixas.at(-1).x === 120, 'mover caixa');
  b = await cx.boundingBox(); await arrasta(b.x + b.width, b.y + 25, b.x + b.width + 100, b.y + 25); await espera(async () => Math.abs((await pag(id)).caixas.at(-1).l - b.width - 100) < 6, 'largura da caixa').catch(async e => { console.log(b, (await pag(id)).caixas.at(-1)); throw e; });
  const nCx = (await pag(id)).caixas.length; await x.vai('caixa_excluir'); await espera(async () => (await pag(id)).caixas.length === nCx - 1, 'excluir caixa');
  await aba('Página Inicial'); await c('desfazer'); await espera(async () => (await pag(id)).caixas.length === nCx, 'desfazer'); await c('refazer'); await espera(async () => (await pag(id)).caixas.length === nCx - 1, 'refazer');
},
paginas: async x => { const { page, shot, aba, c, dlg, arrasta, foco } = x, { arv, pag } = base(x); let tit;
  // tinta, numa subpágina
  await aba('Inserir'); await c('nova_subpagina'); await page.waitForFunction(() => document.querySelector('.cab input').value === ''); await foco('.cab input'); await page.keyboard.type('Rascunho'); tit = 'Rascunho'; const sub = await espera(async () => (await arv()).paginas.find(p => p.titulo === tit), 'subpágina'); igual(sub.nivel, 1, 'nível da subpágina');
  await aba('Desenhar'); const T = await page.locator('.tela').boundingBox(), X = T.x + 80, Y = T.y + 60; const n = k => espera(async () => (await pag(sub.id)).tracos.length === k, k + ' traços');
  await page.locator('[data-cmd=cor_tinta][title="Cor #2f6fd0"]').click(); await page.getByLabel('Espessura').selectOption('4');
  await c('m_caneta'); await arrasta(X, Y, X + 120, Y + 60, 12); await n(1); await c('m_marca'); await arrasta(X, Y + 100, X + 200, Y + 100); await n(2); await c('m_linha'); await arrasta(X + 250, Y, X + 350, Y + 80); await n(3); await c('m_ret'); await arrasta(X + 250, Y + 100, X + 350, Y + 160); await n(4); await c('m_elipse'); await arrasta(X + 380, Y, X + 500, Y + 80); await n(5);
  let tr = (await pag(sub.id)).tracos; assert(tr[0].cor === '#2f6fd0' && tr[0].e === 4 && tr[1].m && tr[3].p.length === 10, 'cor, espessura, marca-texto e retângulo'); await shot('2-tinta');
  await c('m_borracha'); await arrasta(X + 300, Y + 20, X + 300, Y + 60); await n(4); await c('m_sel'); await page.mouse.click(X + 40, Y + 250); await foco('.rico'); await page.keyboard.type('Texto ao lado'); await espera(async () => (await pag(sub.id)).texto.includes('Texto ao lado'), 'voltar a digitar');
  await c('tinta_apagar'); await n(0);
  // página: nível, fixar, duplicar, mover, papel, cor
  await aba('Página'); const S = async () => (await arv()).paginas.find(p => p.id === sub.id); await c('rebaixar'); await espera(async () => (await S()).nivel === 2, 'rebaixar'); await c('subir_nivel'); await espera(async () => (await S()).nivel === 1, 'promover');
  await c('fixar'); await espera(async () => (await S()).fixada && page.getByText('Fixadas').isVisible(), 'fixar'); await page.getByLabel('Papel', { exact: true }).selectOption('quadriculado'); await espera(async () => (await S()).fundo === 'quadriculado', 'papel'); await page.locator('[data-cmd=cor_pagina][title="Cor #b8860b"]').click(); await espera(async () => (await S()).cor === '#b8860b', 'cor da página');
  await c('duplicar'); const dup = await espera(async () => (await arv()).paginas.find(p => p.titulo === 'Rascunho (cópia)'), 'duplicar');
  await c('copiar_link'); await x.toast('Link copiado'); assert((await page.evaluate(async () => (await (await navigator.clipboard.read())[0].getType('text/html')).text())).includes('#p=' + dup.id), 'link copiado');
  // blocos e seções
  await aba('Seção'); await c('nova_secao'); await dlg({ nome: 'Viagem', cor: '#c4314b', grupo: 'Pessoal' }); const sec = await espera(async () => (await arv()).secoes.find(s => s.nome === 'Viagem' && s.grupo === 'Pessoal'), 'seção'); await c('secao_editar'); await dlg({ nome: 'Viagens' }); await espera(async () => (await arv()).secoes.some(s => s.nome === 'Viagens'), 'editar seção');
  await aba('Inserir'); await c('modelo'); await dlg({ modelo: 'reuniao' }); await espera(async () => (await arv()).paginas.some(p => p.secao === sec.id && p.titulo === 'Reunião'), 'modelo'); await shot('3-modelo');
  await aba('Página'); await c('pagina_mover'); await dlg({ secao: 's1' }); await espera(async () => (await arv()).paginas.find(p => p.titulo === 'Reunião').secao === 's1', 'mover página');
  await page.locator('[data-cmd=abrir_secao]', { hasText: 'Viagens' }).click(); await page.getByText('Esta seção ainda não tem páginas').waitFor();
  await c('trocar_bloco'); await c('novo_bloco'); await dlg({ nome: 'Trabalho', cor: '#0e8a7d' }); const bl = await espera(async () => (await arv()).blocos.find(x => x.nome === 'Trabalho'), 'bloco'); await c('trocar_bloco'); await c('bloco_editar'); await dlg({ nome: 'Empresa' }); await espera(async () => (await arv()).blocos.some(x => x.nome === 'Empresa'), 'renomear bloco');
  await aba('Seção'); await c('secao_mover'); await dlg({ b: 'b1' }); await espera(async () => (await arv()).secoes.filter(s => s.bloco === 'b1').length === 3, 'mover seção'); await c('secao_excluir'); await dlg(); await espera(async () => (await arv()).secoes.filter(s => s.bloco === 'b1').length === 2, 'excluir seção');
  await c('trocar_bloco'); await c('abrir_bloco', 'Empresa'); await c('trocar_bloco'); await c('bloco_excluir'); await dlg({}, false); assert((await arv()).blocos.length === 2, 'cancelar mantém'); await c('trocar_bloco'); await c('bloco_excluir'); await dlg(); await espera(async () => (await arv()).blocos.length === 1, 'excluir bloco');
},
buscas: async x => { const { page, mcp, shot, data, aba, c, dlg, baixa, escolhe, erro } = x, { arv, pag } = base(x);
  await page.locator('.rico').first().waitFor(); const id0 = (await mcp.tool('pagina_criar', { secao: 's1', titulo: 'Compras do mês', html: '<p>Orçamento de peças</p><p data-marca="tarefa">Pagar luz</p>' })).id, dup = await mcp.tool('pagina_criar', { secao: 's1', titulo: 'Rascunho (cópia)' });
  await mcp.tool('caixa_gravar', { pagina: id0, tipo: 'imagem', anexo: (await mcp.tool('anexo_enviar', { nome: 'a.png', base64: PNG.toString('base64') })).id }); await page.locator('.paginas .item', { hasText: 'Rascunho (cópia)' }).waitFor();
  // busca, marcas, lixeira
  await page.locator('[data-cmd=abrir_secao]', { hasText: 'Anotações' }).click(); await aba('Página Inicial'); await c('buscar'); await page.getByLabel('Buscar em todas as notas').fill('ORCAMENTO'); await page.locator('.det .res', { hasText: 'Compras do mês' }).first().click(); await page.waitForFunction(() => document.querySelector('.cab input').value === 'Compras do mês'); await shot('4-busca');
  await c('marcas'); await page.getByLabel('Marca', { exact: true }).selectOption('tarefa'); await page.locator('.det .item', { hasText: 'Pagar luz' }).waitFor(); await page.getByLabel('Só tarefas não feitas').check(); await page.waitForFunction(() => !document.querySelector('.det .riscado')); await shot('5-marcas'); await x.escuro('5-escuro'); await c('fechar_painel'); await page.locator('.det').waitFor({ state: 'hidden' });
  await page.locator('.paginas [data-cmd=abrir_pagina]', { hasText: 'Rascunho (cópia)' }).last().click(); await page.waitForFunction(() => document.querySelector('.cab input').value === 'Rascunho (cópia)'); await aba('Página'); await c('pagina_excluir'); await espera(async () => (await arv()).lixeira.some(p => p.id === dup.id), 'lixeira');
  await c('lixeira'); await page.locator('.det [data-cmd=pagina_restaurar]').first().click(); await espera(async () => (await arv()).paginas.some(p => p.id === dup.id), 'restaurar'); await mcp.tool('pagina_excluir', { id: dup.id }); await c('lixeira_esvaziar'); await dlg(); await espera(async () => !(await arv()).lixeira.length, 'esvaziar'); await c('fechar_painel');
  // zoom, tela limpa
  await aba('Exibir'); const z = () => page.evaluate(() => +document.querySelector('.tela').style.zoom); await c('zoom_mais'); igual(await z(), 1.1, 'zoom +'); await c('zoom_100'); igual(await z(), 1, 'zoom 100'); await c('zoom_menos'); igual(await z(), .9, 'zoom -'); await c('zoom_100'); await c('tela_cheia'); assert(await page.locator('.ribbon').isHidden(), 'tela limpa'); await page.keyboard.press('F11'); assert(await page.locator('.ribbon').isVisible(), 'volta');
  // importar, exportar, imprimir
  await aba('Arquivo'); await escolhe(() => c('importar'), [{ name: 'plano.md', mimeType: 'text/markdown', buffer: Buffer.from('# Plano\n\n- [x] feito\n- [ ] fazer\n\n| a | b |\n|---|---|\n| 1 | 2 |\n\n**forte** e [site](https://a.b)') }]); const im = await espera(async () => (await arv()).paginas.find(p => p.titulo === 'plano'), 'importar md'); const ih = (await pag(im.id)).caixas[0].html; assert(/<h1>Plano/.test(ih) && /data-feita="1"/.test(ih) && /<td>1<\/td>/.test(ih) && /<b>forte/.test(ih), 'markdown virou HTML: ' + ih);
  await page.waitForFunction(() => document.querySelector('.cab input').value === 'plano'); await c('exportar'); let d = await baixa(() => dlg({ id: im.id, formato: 'md' })); assert(d.nome === 'plano.md' && d.t.includes('- [x] feito') && d.t.includes('|---|---|') && d.t.includes('**forte**') && d.t.includes('[site](https://a.b)'), 'md exportado: ' + d.t);
  await c('exportar'); d = await baixa(() => dlg({ id: 's1', formato: 'html' })); assert(d.t.startsWith('<!doctype html>') && d.t.includes('data:image/png;base64,') && d.t.includes('Compras do mês'), 'html exportado com imagem embutida');
  await c('exportar'); d = await baixa(() => dlg({ id: 'b1', formato: 'txt' })); assert(d.t.includes('Orçamento de peças') && !d.t.includes('<p'), 'txt'); await page.evaluate(() => { window.print = () => { window.imp = 1; }; }); await c('imprimir'); await page.locator('.fmini').first().waitFor(); await dlg(); await espera(() => page.evaluate(() => window.imp), 'impressão chamada');
  // arrastar página para outra ordem
  const antes = (await arv()).paginas.filter(p => p.secao === 's1').map(p => p.id); await page.locator('.paginas .item:not([data-n="9"])', { hasText: 'plano' }).dragTo(page.locator('.paginas .item', { hasText: 'Primeira página' }).last()); await espera(async () => (await arv()).paginas.filter(p => p.secao === 's1')[0].titulo === 'plano', 'reordenar arrastando ' + antes);
  // IA e MCP
  await aba('Revisão'); await c('ia'); await dlg({ acao: 'resumir' }); const rd = page.locator('dialog[open]', { hasText: 'Resposta da IA' }); await rd.waitFor({ timeout: 45000 });  const nc = (await pag(im.id)).caixas.length; await dlg(); await espera(async () => (await pag(im.id)).caixas.length === nc + 1, 'inserir resposta da IA');
  const p = await mcp.tool('pagina_criar', { secao: 's1', titulo: 'Do Claude', html: '<p onclick="x()">oi<script>alert(1)</script></p><img src=x onerror=alert(1)>' }); assert(!/script|onclick|onerror/.test(p.caixas[0].html), 'HTML saneado: ' + p.caixas[0].html); await page.locator('.paginas .item', { hasText: 'Do Claude' }).waitFor();
  await mcp.tool('caixa_gravar', { pagina: p.id, id: p.caixas[0].id, html: '<p>texto novo</p>' }); igual((await mcp.tool('buscar', { q: 'texto novo' }))[0].titulo, 'Do Claude', 'busca pelo MCP');
  await mcp.tool('tinta_gravar', { pagina: p.id, pontos: [0, 0, 10, 10] }); const f = join(data, 'saida.html'); await mcp.tool('exportar', { id: p.id, formato: 'html', caminho: f }); assert(existsSync(f) && readFileSync(f, 'utf8').includes('<polyline'), 'exportar em arquivo'); await erro('exportar', { id: p.id, formato: 'html', caminho: f }); await erro('pagina_ler', { id: 'nada' }); await erro('secao_gravar', { nome: 'x', bloco: 'b1', cor: 'vermelho' }); await erro('anexo_ler', { id: '../dados.json' });
  writeFileSync(join(data, 'a.png'), PNG); const a = await mcp.tool('anexo_enviar', { caminho: join(data, 'a.png') }); await mcp.tool('caixa_gravar', { pagina: p.id, tipo: 'imagem', anexo: a.id }); await mcp.tool('desfazer'); igual((await pag(p.id)).caixas.length, 1, 'desfazer pelo MCP');
  await recarrega(page); await page.locator('.paginas .item', { hasText: 'Do Claude' }).click(); await page.getByText('texto novo').waitFor(); await shot('6-reaberto');
} };
