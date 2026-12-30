// Fontes dentro do .pptx: gravadas (conferidas pelo fontTools) e usadas ao abrir mesmo sem estar instaladas.
import { cenaP } from './cena.util.mjs';
import { python } from './util.mjs';
import { join } from 'node:path';
await cenaP('slides', 'fontes', async c => {
  const { page, clicar, dlg, ate, confere, shot, baixado, arquivo, data } = c;
  await page.evaluate(async () => { __slides.D.slides[0].objs = [{ id: 'o9', tipo: 'texto', x: 60, y: 60, w: 600, h: 120, nome: 'Texto', texto: { ps: [{ rs: [{ t: 'abc abc', tam: 60, fonte: 'Consolas' }] }] } }]; await __slides.pinta(); });
  await clicar('opcoes'); await dlg({ embute: true }); await ate(() => page.evaluate(() => __slides.D.embute), true, 'opção ligada'); const a = (await baixado(() => clicar('exportar-pptx'))).caminho, b = join(data, 'caixote.pptx');
  // Confere cada .fntdata e troca a Consolas por uma fonte que não existe no computador.
  const r = python(`import zipfile,io,struct,re
from fontTools.ttLib import TTFont
from fontTools.fontBuilder import FontBuilder
from fontTools.pens.ttGlyphPen import TTGlyphPen
from pptx import Presentation
z=zipfile.ZipFile(sys.argv[1]);px=z.read('ppt/presentation.xml').decode();rx=z.read('ppt/_rels/presentation.xml.rels').decode();out={}
for n in z.namelist():
  if n.endswith('.fntdata'):
    d=z.read(n);tot,tam,ver,fl=struct.unpack('<4I',d[:16]);assert tot==len(d) and fl==0 and struct.unpack('<H',d[34:36])[0]==0x504c;f=TTFont(io.BytesIO(d[-tam:]));out[n]=[f['name'].getDebugName(1),ord('a') in f.getBestCmap()]
def caixa(w):
  p=TTGlyphPen(None);p.moveTo((50,0));p.lineTo((50,700));p.lineTo((w-50,700));p.lineTo((w-50,0));p.closePath();return p.glyph()
fb=FontBuilder(1000,isTTF=True);g=['.notdef','space','a','b','c'];fb.setupGlyphOrder(g);fb.setupCharacterMap({32:'space',97:'a',98:'b',99:'c'});fb.setupGlyf({k:caixa(900) for k in g});fb.setupHorizontalMetrics({k:(900,50) for k in g});fb.setupHorizontalHeader(ascent=800,descent=-200);fb.setupNameTable(dict(familyName='Caixote Teste',styleName='Regular',uniqueFontIdentifier='cx',fullName='Caixote Teste',psName='CaixoteTeste-Regular',version='Version 1.0'));fb.setupOS2(sTypoAscender=800,usWinAscent=800,usWinDescent=200);fb.setupPost();o=io.BytesIO();fb.save(o);f=o.getvalue()
i=re.search(r'typeface="Consolas"/><p:regular r:id="(\\w+)"',px).group(1);alvo='ppt/'+re.search(r'Id="'+i+r'"[^>]*Target="([^"]+)"|Target="([^"]+)"[^>]*Id="'+i+'"',rx).group(1)
velho=z.read(alvo);t0=struct.unpack('<I',velho[4:8])[0];novo=velho[:-t0]+bytes(x^0x50 for x in f);novo=struct.pack('<4I',len(novo),len(f),0x20001,0x10000000)+novo[16:]
s=zipfile.ZipFile(sys.argv[2],'w')
for q in z.namelist():
  d=z.read(q)
  if q==alvo: d=novo
  elif q.endswith('.xml') and not q.startswith('customXml'): d=d.replace(b'Consolas','Caixote Teste'.encode())
  if q.startswith('customXml/item1'): d=d.replace(b'Consolas',b'Caixote Teste')
  s.writestr(q,d)
s.close();Presentation(sys.argv[2]);print(json.dumps(out))`, a, b);
  const v = Object.values(r); confere(v.length >= 2 && v.every(x => x[1]) && v.some(x => x[0] === 'Consolas'), 'fontes no arquivo: ' + JSON.stringify(r));
  await arquivo(() => clicar('importar'), b); await ate(() => page.evaluate(() => [...document.fonts].map(f => f.family.replace(/"/g, ''))), v => v.includes('Caixote Teste'), 'a tela usa a fonte do arquivo'); await ate(() => page.evaluate(() => __slides.D.embute), true, 'a opção volta do arquivo'); await shot('fonte-do-arquivo');
  const p = await baixado(async () => { await clicar('exportar-pdf'); await dlg({}); }); const f = python(`import pymupdf\nd=pymupdf.open(sys.argv[1]);print(json.dumps([x[3] for x in d[0].get_fonts()]))`, p.caminho); confere(f.some(x => /Caixote/.test(x)), 'fonte do arquivo no PDF: ' + f);
});
