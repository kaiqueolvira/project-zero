// O que o PowerPoint precisa ler sozinho: sem a cópia interna do app, tudo volta pelos elementos próprios do .pptx.
import { cenaP } from './cena.util.mjs'; import { python } from './util.mjs'; import { join } from 'node:path'; import { readFileSync } from 'node:fs';
await cenaP('slides', 'nativo2', async c => {
  const { page, clicar, ate, confere, forma, shot, arquivo, baixado, png, data } = c; const D = f => page.evaluate(f => { const v = new Function('D', 'S', 'return ' + f)(__slides.D, __slides); return v === undefined ? null : JSON.parse(JSON.stringify(v)); }, f);
  const foto = 'data:image/png;base64,' + readFileSync(png(data, 'f.png', '#c04010', 120, 80)).toString('base64');
  const objs = [
    { tipo: 'imagem', id: 'o2', nome: 'Foto', geo: 'rect', x: 40, y: 40, w: 240, h: 160, src: 'm:ft', ajuste: { arte: 'lapisCinza', forca: 80, nitidez: 40, temperatura: -30, saturacao: 200 } },
    { tipo: 'midia', id: 'o3', nome: 'Filme', midia: 'video', x: 320, y: 40, w: 240, h: 160, src: 'm:vd', iniT: 1.5, fimT: 8, durT: 10, surge: .5, some: 2, marcas: [{ n: 'Refrão', t: 3.25 }], volume: 40, mudo: true, repetir: true, rebobina: true, esconde: true, segue: true, cheia: true, auto: true },
    { ...forma(600, 40, 120, 80), id: 'o4', nome: 'Botão', acao: '#proximo', acaoSom: 'sino', acaoPassa: '#som:laser', dicaTela: 'Vai adiante' },
    { tipo: 'texto', id: 'o5', nome: 'Letreiro', x: 40, y: 240, w: 500, h: 90, texto: { ps: [{ marc: { img: 'm:ft', tam: 100 }, rs: [{ t: 'Letras com sombra', tam: 32 }] }], ef: { sombra: { b: 4, d: 3, ang: 45, c: '#000000', a: .4 }, brilho: { r: 8, c: '@ac2', a: .6 }, reflexo: 50, chanfro: { t: 'circle', l: 6, a: 6 } } } },
    { tipo: 'grafico', id: 'o6', nome: 'Vendas', x: 580, y: 240, w: 320, h: 220, g: { sub: 'coluna' }, dados: [['', 'A', 'B'], ['1', 4, 2], ['2', 6, 3]] }];
  const anim = [{ obj: 'o4', e: 'surgir', cl: 'ent', ini: 'clique', dur: .5, som: 'tambor', depois: '#00FF00', rebobina: true }, { obj: 'o3', e: 'pausar', cl: 'mid', ini: 'clique', dur: .01 }, { obj: 'o3', e: 'buscar', marca: 'Refrão', cl: 'mid', ini: 'apos', dur: .01 }, { obj: 'o5', e: 'esmaecer', cl: 'ent', ini: 'clique', dur: .5, uni: 'letra', passo: .2 }, { obj: 'o6', e: 'revelar', cl: 'ent', ini: 'clique', dur: .5, parte: 'serie' }, { obj: 'o4', e: 'pulsar', cl: 'enf', ini: 'clique', dur: .5, gat: 'o4', rep: 1000, ate: 'clique' }];
  await page.evaluate(async ([objs, anim, ft]) => { const { D } = __slides; D.midia = { ...D.midia, ft, vd: 'data:video/mp4;base64,AAAAIGZ0eXBpc29t' }; D.slides = [{ ...D.slides[0], id: 's1', objs, anim, trans: { t: 'transformar', dur: 1, uni: 'palavra', som: 'aplauso' } }]; await __slides.ir(0); await __slides.pinta(); }, [objs, anim, foto]);
  const cam = (await baixado(() => clicar('exportar-pptx'))).caminho, limpo = join(data, 'so-nativo.pptx');
  const r = python(`import sys,zipfile,json,posixpath as P,xml.etree.ElementTree as E
z=zipfile.ZipFile(sys.argv[1]);n=z.namelist();ruim=[];o=zipfile.ZipFile(sys.argv[2],'w',zipfile.ZIP_DEFLATED)
for f in n:
    d=z.read(f)
    if f.endswith(('.xml','.rels')): E.fromstring(d)
    if f.endswith('.rels'):
        b=P.dirname(P.dirname(f))
        for x in E.fromstring(d):
            if x.get('TargetMode')!='External':
                q=x.get('Target');q=q[1:] if q.startswith('/') else P.normpath(P.join(b,q))
                if q not in n: ruim.append(f+' > '+q)
fora=[f for f in n if 'superoffice' in f.lower() or f.startswith('customXml')]
for f in n:
    if f not in fora:
        d=z.read(f)
        if f=='_rels/.rels' or f=='[Content_Types].xml' or f.endswith('presentation.xml.rels'):
            for q in fora:
                import re
                t=d.decode();t=re.sub('<(Relationship|Override) [^>]*'+re.escape(q.split('/')[-1])+'[^>]*/>','',t);d=t.encode()
        o.writestr(f,d)
o.close();s=z.read('ppt/slides/slide1.xml').decode()
quer=['a14:artisticPencilGrayscale','a14:sharpenSoften','a14:colorTemperature','a14:saturation','p14:trim','p14:fade','p14:bmk ','p:cMediaNode','fullScrn','a:buBlip','p:iterate','p:sndAc','p:subTnLst','mediacall','interactiveSeq','p:bldGraphic','a:hlinkHover','byWord','a:reflection']
print(json.dumps([ruim,fora,[q for q in quer if q not in s],len([f for f in n if f.endswith('.wav')]),len([f for f in n if f.endswith('.wdp')])]))`, cam, limpo);
  confere(!r[0].length, 'ligações inteiras: ' + r[0].slice(0, 4)); confere(r[1].length > 0, 'a cópia interna foi tirada: ' + r[1]); confere(!r[2].length, 'elementos nativos que faltam: ' + r[2]); confere(r[3] >= 4, 'sons em .wav: ' + r[3]); confere(r[4] === 1, 'original da foto guardado: ' + r[4]);
  await page.evaluate(() => { __slides.D.slides[0].objs = []; __slides.D.slides[0].anim = []; }); await arquivo(() => clicar('importar'), limpo); await ate(() => D('D.slides[0].objs.length'), 5, 'reabre sem a cópia interna'); const o = await D('D.slides[0].objs'), a = await D('D.slides[0].anim'), tr = await D('D.slides[0].trans'), acha = n => o.find(x => x.nome === n) ?? {}, J = JSON.stringify;
  const f = acha('Foto').ajuste ?? {}; confere(f.arte === 'lapisCinza' && f.forca === 80, 'efeito artístico volta: ' + J(f)); confere(f.nitidez === 40, 'nitidez volta'); confere(f.temperatura === -30 && f.saturacao === 200, 'temperatura e saturação voltam');
  const m = acha('Filme'); confere(m.iniT === 1.5 && m.corteFim === 2, 'corte da mídia volta: ' + J([m.iniT, m.corteFim])); confere(m.surge === .5 && m.some === 2, 'aparecer e sumir da mídia voltam'); confere(m.volume === 40 && m.mudo, 'volume da mídia volta'); confere(m.marcas?.[0]?.n === 'Refrão', 'indicador da mídia volta'); confere(m.segue && m.esconde && m.cheia && m.rebobina && m.repetir && m.auto, 'opções de reprodução voltam: ' + J(m).slice(0, 300));
  const b = acha('Botão'); confere(b.acao === '#proximo' && b.acaoSom === 'sino', 'som da ação volta: ' + J([b.acao, b.acaoSom])); confere(b.acaoPassa === '#som:laser', 'ação ao passar o mouse volta'); confere(b.dicaTela === 'Vai adiante', 'dica de tela volta');
  const t = acha('Letreiro').texto ?? {}; confere(t.ef?.reflexo === 50 && !!t.ef.brilho && !!t.ef.sombra && !!t.ef.chanfro, 'efeitos das letras voltam: ' + J(t.ef)); confere(/^m:/.test(t.ps?.[0]?.marc?.img ?? ''), 'marcador com imagem volta');
  confere(tr.som === 'aplauso', 'som da transição volta'); confere(tr.uni === 'palavra', 'transformar por palavras volta');
  const id = n => acha(n).id, de = n => a.filter(x => x.obj === id(n)); confere(a.length === 6, 'as seis animações voltam: ' + J(a)); confere(de('Botão')[0]?.som === 'tambor', 'som da animação volta'); confere(de('Botão')[0]?.depois?.toUpperCase() === '#00FF00' && de('Botão')[0].rebobina, 'cor depois da animação volta'); confere(de('Botão')[1]?.gat === id('Botão'), 'gatilho volta'); confere(de('Botão')[1]?.ate === 'clique', 'repetir até o clique volta'); confere(J(de('Filme').map(x => [x.cl, x.e, x.marca ?? null])) === J([['mid', 'pausar', null], ['mid', 'buscar', 'Refrão']]), 'pausar e buscar voltam: ' + J(de('Filme'))); confere(de('Letreiro')[0]?.uni === 'letra' && de('Letreiro')[0].passo === .2, 'animação por letra volta'); confere(de('Vendas')[0]?.parte === 'serie', 'gráfico por série volta'); await shot('volta-nativa');
});
