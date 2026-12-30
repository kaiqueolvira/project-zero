// Confere um SmartArt gravado (pptx, xlsx, docx) direto no pacote, sem usar o nosso leitor: relações, tipos, ids, ordem e nomes do ECMA-376 (21.4).
import { python } from './util.mjs';
const PY = String.raw`
import sys,zipfile,re,json,posixpath
import xml.etree.ElementTree as E
z=zipfile.ZipFile(sys.argv[1]); nomes=z.namelist(); er=[]; D='{http://schemas.openxmlformats.org/drawingml/2006/diagram}'; S='{http://schemas.microsoft.com/office/drawing/2008/diagram}'; A='{http://schemas.openxmlformats.org/drawingml/2006/main}'; R='{http://schemas.openxmlformats.org/officeDocument/2006/relationships}'
ct=E.fromstring(z.read('[Content_Types].xml')); tipos={x.get('PartName'):x.get('ContentType') for x in ct if x.tag.endswith('Override')}
if len(tipos)!=sum(1 for x in ct if x.tag.endswith('Override')): er.append('tipo repetido')
def rels(p):
  k=posixpath.join(posixpath.dirname(p),'_rels',posixpath.basename(p)+'.rels')
  if k not in nomes: return {}
  o={}
  for r in E.fromstring(z.read(k)):
    fora=r.get('TargetMode')=='External'; t=r.get('Target'); a=t if fora else (t[1:] if t.startswith('/') else posixpath.normpath(posixpath.join(posixpath.dirname(p),t)))
    if not fora and not t.startswith('#') and a not in nomes: er.append('ligacao quebrada '+p+' '+a)
    o[r.get('Id')]=(r.get('Type').split('/')[-1],a)
  return o
ALG='composite conn cycle hierChild hierRoot pyra lin sp tx snake'.split(); CON='begPad b bMarg connDist diam endPad h l lMarg r rMarg primFontSz pyraAcctRatio secFontSz sibSp secSibSp sp t tMarg w'.split(); PAR='linDir stElem connRout begSty endSty dim grDir flowDir contDir off hierAlign stAng spanAng begPts endPts'.split(); EIXO='self ch des desOrSelf par ancst ancstOrSelf followSib precedSib follow preced root none'.split(); PT='all doc node norm nonNorm asst nonAsst parTrans pres sibTrans'.split(); FOR='conn chevron rightArrow ellipse trapezoid hexagon flowChartMerge gear6 rect roundRect'.split(); out=[]
G=re.compile(r'^\{[0-9A-F]{8}-[0-9A-F]{4}-[0-9A-F]{4}-[0-9A-F]{4}-[0-9A-F]{12}\}$')
for p in nomes:
  if not p.endswith('.xml') or not re.match(r'(ppt/slides/|xl/drawings/|word/document)',p): continue
  r=E.fromstring(z.read(p)); rl=rels(p)
  for q in r.iter(D+'relIds'):
    ps={}
    for a,t,c in (('dm','diagramData','diagramData'),('lo','diagramLayout','diagramLayout'),('qs','diagramQuickStyle','diagramStyle'),('cs','diagramColors','diagramColors')):
      x=rl.get(q.get(R+a))
      if not x or x[0]!=t: er.append('relacao '+a+' '+str(x)); continue
      if not tipos.get('/'+x[1],'').endswith('drawingml.'+c+'+xml'): er.append('tipo '+x[1])
      ps[a]=E.fromstring(z.read(x[1])); ps[a+'n']=x[1]
    d=ps['dm']; pts=d.find(D+'ptLst'); ids=[x.get('modelId') for x in pts]; ids+=[x.get('modelId') for x in d.find(D+'cxnLst')]
    if [x.tag.split('}')[1] for x in d]!=['ptLst','cxnLst','bg','whole','extLst']: er.append('ordem dos dados')
    if len(set(ids))!=len(ids) or not all(G.match(i) for i in ids): er.append('ids dos dados')
    for c in d.find(D+'cxnLst'):
      for k in ('srcId','destId','parTransId','sibTransId'):
        if c.get(k) not in ids: er.append('ponta solta '+k)
    pr=pts[0].find(D+'prSet')
    for k,a in (('loTypeId','lo'),('qsTypeId','qs'),('csTypeId','cs')):
      if pr.get(k)!=ps[a].get('uniqueId'): er.append('id diferente '+k)
    ex=d.find('.//'+S+'dataModelExt'); x=rl.get(ex.get('relId')) if ex is not None else None
    if not x or x[0]!='diagramDrawing' or tipos.get('/'+x[1])!='application/vnd.ms-office.drawingml.diagramDrawing+xml': er.append('desenho pronto '+str(x)); continue
    g=E.fromstring(z.read(x[1])); rd=rels(x[1]); t=g.find(S+'spTree'); sp=t.findall(S+'sp')
    if [k.tag for k in t][:2]!=[S+'nvGrpSpPr',S+'grpSpPr'] or len(sp)!=len(t)-2 or not sp: er.append('arvore do desenho')
    ms=[k.get('modelId') for k in sp]
    if len(set(ms))!=len(ms) or not all(G.match(i or '') for i in ms): er.append('ids do desenho')
    for k in sp:
      if [c.tag.split('}')[1] for c in k] not in (['nvSpPr','spPr'],['nvSpPr','spPr','txBody']): er.append('partes da forma')
      f=[c.tag.split('}')[1] for c in k.find(S+'spPr')]
      if f[0]!='xfrm' or f[1] not in ('prstGeom','custGeom'): er.append('ordem da forma '+str(f))
      for b in k.iter(A+'blip'):
        if rd.get(b.get(R+'embed'),('',))[0]!='image': er.append('imagem do diagrama')
    l=ps['lo']
    if [c.tag.split('}')[1] for c in l]!=['title','desc','catLst','sampData','styleData','clrData','layoutNode']: er.append('ordem do leiaute')
    for n in l.iter():
      k=n.tag.split('}')[1]
      if k=='alg' and n.get('type') not in ALG: er.append('alg '+n.get('type'))
      if k=='constr' and n.get('type') not in CON: er.append('constr '+n.get('type'))
      if k=='param' and n.get('type') not in PAR: er.append('param '+n.get('type'))
      if k in('forEach','presOf') and (n.get('axis','none') not in EIXO or n.get('ptType','all') not in PT): er.append('eixo '+str(n.attrib))
      if k=='shape' and n.get('type','rect') not in FOR: er.append('forma do leiaute '+n.get('type'))
      if k=='layoutNode' and n.find(D+'alg') is None: er.append('no sem algoritmo')
    nn=[n.get('name') for n in l.iter(D+'layoutNode')]
    if len(nn)!=len(set(nn)): er.append('nome repetido no leiaute')
    if len(ps['qs'].findall(D+'styleLbl'))<15 or len(ps['cs'].findall(D+'styleLbl'))<15: er.append('rotulos')
    out.append({'parte':p,'leiaute':pr.get('loTypeId'),'textos':[''.join(t.text or '' for t in n.iter(A+'t')) for n in pts if n.get('type','node')=='node'],'formas':len(sp),'imagens':sum(1 for k in rd.values() if k[0]=='image'),'ids':ms})
print(json.dumps({'erros':sorted(set(er)),'smart':out,'grupos':sum(z.read(n).count(b':grpSp>')//2 for n in nomes if re.match(r'(ppt/slides/s|xl/drawings/d|word/document)',n)),'nomes':nomes}))`;
export const confereSmart = arq => python(PY, arq);
/** Imita um arquivo feito no Office: troca o id do leiaute, tira a nossa cópia e, com sem=true, também o desenho pronto. */
export const deFora = (a, b, id, sem = false) => python(String.raw`
import sys,zipfile,re
a=zipfile.ZipFile(sys.argv[1]);b=zipfile.ZipFile(sys.argv[2],'w')
for i in a.namelist():
  if i.startswith('customXml/'): continue
  d=a.read(i)
  if i.endswith('.rels') or i=='[Content_Types].xml': d=re.sub(rb'<(Relationship|Override) [^>]*customXml[^>]*/>',b'',d)
  if sys.argv[4]=='1':
    if re.search('diagrams/(_rels/)?drawing',i): continue
    if i.endswith('.rels') or i=='[Content_Types].xml': d=re.sub(rb'<(Relationship|Override) [^>]*diagrams/drawing[^>]*/>',b'',d)
    if 'diagrams/data' in i: d=re.sub(rb'<dgm:extLst>.*?</dgm:extLst>',b'',d)
  if sys.argv[3] and 'diagrams/' in i: d=re.sub(rb'urn:superoffice:diagrama/leiaute/\w+',sys.argv[3].encode(),d)
  b.writestr(i,d)
b.close();print(1)`, a, b, id, sem ? '1' : '0');

/** Diferenças entre dois valores, sem ligar para a ordem das chaves (null e ausente são o mesmo). */
export const difere = (a, b, c = '') => { if ((a ?? null) === (b ?? null) || typeof a === 'number' && typeof b === 'number' && Math.abs(a - b) < 1e-6) return []; if (typeof a !== 'object' || typeof b !== 'object' || !a || !b) return [`${c}: ${JSON.stringify(a)} x ${JSON.stringify(b)}`.slice(0, 160)]; return [...new Set([...Object.keys(a), ...Object.keys(b)])].flatMap(k => difere(a[k], b[k], `${c}.${k}`)); };
