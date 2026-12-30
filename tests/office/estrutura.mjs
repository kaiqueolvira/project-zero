import { python } from './util.mjs';
/** Lê a estrutura de um PDF com o pypdf (biblioteca independente): árvore de marcas, texto de cada uma, texto alternativo e o que sobrou sem marca. */
export const estrutura = arq => python(`import pypdf, re
from pypdf.generic import ContentStream, IndirectObject
r=pypdf.PdfReader(sys.argv[1]); c=r.trailer['/Root']; g=lambda x: x.get_object() if x is not None else None
mc={}; solto=[]; anin=0; pts={}
import pymupdf
d=pymupdf.open(sys.argv[1])
for pi,p in enumerate(r.pages):
  x=g(p['/Resources'])['/XObject']['/S']; x=x.get_object(); ref=p['/Resources'].get_object()['/XObject'].get_object().raw_get('/S').idnum
  pts[ref]=x.get('/StructParents')
  fontes={k:v.get_object() for k,v in (g(x.get('/Resources',{})).get('/Font') or {}).items()}; fontes={k:v for k,v in fontes.items()}
  cm={}
  for k,f in fontes.items():
    m={}
    if '/ToUnicode' in f:
      s=f['/ToUnicode'].get_object().get_data().decode('latin1')
      for bl in re.findall(r'beginbfchar(.*?)endbfchar',s,re.S):
        for a,b in re.findall(r'<([0-9A-Fa-f]+)>\\s*<([0-9A-Fa-f]+)>',bl): m[int(a,16)]=bytes.fromhex(b).decode('utf-16-be','replace')
      for bl in re.findall(r'beginbfrange(.*?)endbfrange',s,re.S):
        for a,b,e in re.findall(r'<([0-9A-Fa-f]+)>\\s*<([0-9A-Fa-f]+)>\\s*<([0-9A-Fa-f]+)>',bl):
          for i in range(int(a,16),int(b,16)+1): m[i]=chr(int(e,16)+i-int(a,16))
    cm[k]=m
  pilha=[]; at={}
  def poe(s):
    global solto
    ids=[q for q in pilha if q is not None]
    if ids and ids[-1]!='A': mc[(ref,ids[-1])]=mc.get((ref,ids[-1]),'')+s
    elif not ids: solto.append(s)
  for ops,op in ContentStream(x,r).operations:
    op=op.decode('latin1')
    if op=='BDC': pilha.append(int(ops[1]['/MCID'])); mc.setdefault((ref,pilha[-1]),'')
    elif op=='BMC': pilha.append('A' if ops[0]=='/Artifact' else None)
    elif op=='EMC': pilha.pop() if pilha else None
    elif op=='Tf': at=cm.get(ops[0],{})
    elif op in('Tj','TJ'):
      v=ops[0] if op=='TJ' else [ops[0]]
      for q in v:
        if isinstance(q,(bytes,str)):
          b=q.original_bytes if hasattr(q,'original_bytes') else q
          poe(''.join(at.get(b[i]*256+b[i+1],'?') for i in range(0,len(b)-1,2)))
    anin=max(anin,len(pilha))
  assert not pilha, 'marca aberta no fim da pagina'
raiz=g(c['/StructTreeRoot']); usados=set()
def anda(e):
  e=g(e); o={'s':str(e['/S'])[1:],'t':'','f':[]}
  if '/Alt' in e: o['alt']=str(e['/Alt'])
  for k in e.get('/K',[]):
    k=g(k)
    if k.get('/Type')=='/MCR': ch=(k.raw_get('/Stm').idnum,int(k['/MCID'])); assert ch in mc,ch; usados.add(ch); o['t']+=mc[ch]
    elif k.get('/Type')=='/OBJR': o['obj']=str(g(k['/Obj']).get('/Contents',''))
    else: assert g(k['/P'])==e; o['f'].append(anda(k))
  return o
a=anda(raiz['/K'][0]); nums=g(raiz['/ParentTree'])['/Nums']; pt={int(nums[i]):g(nums[i+1]) for i in range(0,len(nums),2)}
faltou=[k for k in mc if k not in usados]; assert not faltou, faltou
for ref,i in pts.items(): assert len(pt[i])==sum(1 for k in mc if k[0]==ref)
print(json.dumps({'arv':a,'marcado':bool(g(c['/MarkInfo'])['/Marked']),'solto':''.join(solto),'anin':anin,'titulo':bool(g(c['/ViewerPreferences']).get('/DisplayDocTitle')),'n':len(d),'texto':''.join(p.get_text() for p in d),'reparado':d.is_repaired}))`, arq);
/** A árvore em linhas curtas: "H1 Barcos". */
export const plano = (e, n = 0) => [' '.repeat(n) + e.s + (e.t ? ' ' + e.t : '') + (e.alt ? ` [${e.alt}]` : ''), ...e.f.flatMap(f => plano(f, n + 1))];
