// Gráficos e transições no formato nativo do PowerPoint, dados do gráfico no app Planilha, conta-gotas e recolher tópicos.
import { cenaP } from './cena.util.mjs'; import { python } from './util.mjs';
await cenaP('slides', 'nativo', async c => {
  const { page, clicar, M, ate, sel, confere, forma, shot, poe, limpa, arquivo, baixado } = c; const D = f => page.evaluate(f => { const v = new Function('D', 'S', 'return ' + f)(__slides.D, __slides); return v === undefined ? null : JSON.parse(JSON.stringify(v)); }, f), K = async k => { await page.keyboard.press(k); await page.waitForTimeout(150); };
  const G = sub => ({ tipo: 'grafico', x: 100, y: 80, w: 500, h: 300, g: { sub, titulo: 'Vendas', legenda: 'baixo', series: [{}, {}, {}, {}] }, dados: [['', 'A', 'B', 'C', 'D'], ['1', 4, 2, 3, 3], ['2', 6, 3, 4, 5], ['3', 5, 1, 2, 4]] });
  // ---------- todos os tipos em um arquivo ----------
  const SUBS = ['coluna', 'coluna3d', 'barraEmp3d', 'linha3d', 'area3d', 'pizza3d', 'pizzaPizza', 'pizzaBarra', 'bolhas', 'radarCheio', 'histograma', 'pareto', 'caixa', 'treemap', 'sunburst', 'cascata', 'funil', 'acoes', 'superficie'];
  await page.evaluate(async ([v, tr]) => { const { D } = __slides, base = JSON.stringify(D.slides[0]); D.slides = v.map((o, i) => ({ ...JSON.parse(base), id: 's' + (i + 1), anim: [], trans: { t: tr[i % tr.length], dur: 1.2 }, objs: [{ ...o, id: 'o9', nome: 'Gráfico ' + i }] })); await __slides.ir(0); await __slides.pinta(); }, [SUBS.map(G), ['ondulacao', 'cubo', 'origami', 'cortinas']]);
  const cam = (await baixado(() => clicar('exportar-pptx'))).caminho; const r = python(`import sys,zipfile,json,posixpath as P,xml.etree.ElementTree as E
z=zipfile.ZipFile(sys.argv[1]);n=set(z.namelist());ruim=[]
for f in n:
    if f.endswith(('.xml','.rels')): E.fromstring(z.read(f))
    if f.endswith('.rels'):
        b=P.dirname(P.dirname(f))
        for q in E.fromstring(z.read(f)):
            if q.get('TargetMode')!='External':
                t=q.get('Target');t=t[1:] if t.startswith('/') else P.normpath(P.join(b,t))
                if t not in n: ruim.append(f+' -> '+t)
ct=E.fromstring(z.read('[Content_Types].xml'));ov={x.get('PartName') for x in ct if x.get('PartName')}
ruim+=[x for x in ov if x[1:] not in n]+['sem tipo '+x for x in n if '/charts/chart' in x and not x.endswith('.rels') and '/'+x not in ov]
s=''.join(z.read(x).decode() for x in n if x.startswith('ppt/slides/slide'));g=''.join(z.read(x).decode() for x in n if x.startswith('ppt/charts/chart') and x.endswith('.xml'))
print(json.dumps([ruim,len([x for x in n if '/chartEx' in x and x.endswith('.xml')]),[t for t in ['bar3DChart','line3DChart','area3DChart','pie3DChart','ofPieChart','bubbleChart','stockChart','surface'] if t not in g],[t for t in ['clusteredColumn','boxWhisker','treemap','sunburst','waterfall','funnel'] if 'layoutId="'+t not in g],[t for t in ['p14:ripple','p14:prism','prst="origami"','prst="curtains"'] if t not in s],g.count('externalData r:id')]))`, cam);
  confere(!r[0].length, 'partes e ligações: ' + r[0].slice(0, 4)); confere(r[1] === 7, 'gráficos novos (chartEx): ' + r[1]); confere(!r[2].length, 'tipos nativos que faltam: ' + r[2]); confere(!r[3].length, 'chartEx que faltam: ' + r[3]); confere(!r[4].length, 'transições nativas que faltam: ' + r[4]); confere(r[5] === SUBS.length, 'planilha embutida em cada um: ' + r[5]);
  await page.evaluate(() => { __slides.D.slides.length = 1; }); await arquivo(() => clicar('importar'), cam); await ate(() => D('D.slides.map(s => s.objs[0]?.g?.sub)'), SUBS, 'volta com os mesmos tipos'); confere((await D('D.slides[16].objs[0].dados[2][1]')) === 6, 'números do funil voltam'); await page.evaluate(() => __slides.ir(16)); await shot('nativo-funil');
  // ---------- dados no app Planilha ----------
  await page.evaluate(() => __slides.ir(0)); await sel(await M('O[0].id')); await clicar('graf-excel'); const f = page.frameLocator('dialog.tela-des iframe'); await f.locator('body').waitFor(); const fr = page.frames().find(x => /planilha/.test(x.url())); await fr.waitForFunction(() => window.__so?.cmds.get('salvar') && document.querySelector('.titlebar')); await page.waitForTimeout(1500); await shot('dados-na-planilha'); await fr.evaluate(async () => { const g = document.querySelector('#nome,.caixa-nome,[aria-label="Caixa de nome"]'); g.focus(); g.value = 'B2'; g.dispatchEvent(new KeyboardEvent('keydown', { key: 'Enter', bubbles: true })); }); await page.waitForTimeout(400); await page.keyboard.type('99'); await K('Enter'); await page.locator('[data-obj=conclui]').click(); await ate('O[0].dados[1][1]', 99, 'valor mudado na Planilha volta ao gráfico'); await clicar('desfazer'); await ate('O[0].dados[1][1]', 4, 'desfaz');
  await clicar('graf-excel'); await page.locator('[data-obj=cancela]').click(); await page.locator('dialog.tela-des').waitFor({ state: 'detached' }); confere(await M('O[0].dados[1][1]') === 4, 'cancelar não muda');
  // ---------- conta-gotas ----------
  await limpa(); const a = await poe(forma(200, 200)); await page.evaluate(() => { window.EyeDropper = class { async open() { return { sRGBHex: '#12ab34' }; } }; }); await sel(a); await clicar('preenche'); await page.locator('[data-cor=gotas]').last().click(); await ate('JSON.stringify(O[0].fundo).toUpperCase().includes("#12AB34")', true, 'conta-gotas pinta a forma');
  // ---------- recolher tópicos ----------
  await clicar('v-topicos'); const s = page.locator('.topicos section'), aberto = () => page.locator('.topicos section:not(.rec)').count(), n = await s.count(); await s.nth(1).locator('input,textarea').first().focus(); await K('Alt+Shift+Minus'); confere(await aberto() === n - 1, 'Alt+Shift+- recolhe'); await K('Alt+Shift+Equal'); confere(await aberto() === n, 'Alt+Shift++ expande'); await K('Alt+Shift+Digit1'); confere(await aberto() === 0, 'Alt+Shift+1 recolhe tudo'); await shot('topicos-recolhidos'); await K('Alt+Shift+KeyA'); confere(await aberto() === n, 'Alt+Shift+A expande tudo'); await s.nth(0).locator('.dobra').click(); confere(await aberto() === n - 1, 'seta recolhe'); await clicar('v-normal');
});
