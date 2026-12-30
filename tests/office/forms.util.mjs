// Lê o projeto VBA de um arquivo sem usar o nosso leitor: CFB, compressão do MS-OVBA e o desenho dos formulários (MS-OFORMS), e confere a coerência.
import { python } from './util.mjs';
const PY = String.raw`
import struct,zipfile,re,hashlib
def cfb(d):
    ss=1<<struct.unpack_from('<H',d,30)[0]; ms=64; dirs,=struct.unpack_from('<I',d,48); mini,=struct.unpack_from('<I',d,60); dif=list(struct.unpack_from('<109I',d,76)); nx,=struct.unpack_from('<I',d,68)
    sec=lambda i:d[(i+1)*ss:(i+2)*ss]
    while nx<0xFFFFFFFA: x=struct.unpack('<%dI'%(ss//4),sec(nx)); dif+=x[:-1]; nx=x[-1]
    fat=[]; [fat.extend(struct.unpack('<%dI'%(ss//4),sec(i))) for i in dif if i<0xFFFFFFFA]
    def ch(i):
        o=b''
        while i<0xFFFFFFFA: o+=sec(i); i=fat[i]
        return o
    D=ch(dirs); mf=struct.unpack('<%dI'%(len(ch(mini))//4),ch(mini)) if mini<0xFFFFFFFA else (); E=[]
    for k in range(0,len(D),128):
        e=D[k:k+128]; n,=struct.unpack_from('<H',e,64); E.append((e[:max(0,n-2)].decode('utf-16le'),e[66],*struct.unpack_from('<3I',e,68),struct.unpack_from('<I',e,116)[0],struct.unpack_from('<Q',e,120)[0]&0xffffffff))
    root=ch(E[0][5]); r={}
    def dado(e):
        if e[6]>=4096: return ch(e[5])[:e[6]]
        o=b''; i=e[5]
        while i<0xFFFFFFFA and e[6]: o+=root[i*64:i*64+64]; i=mf[i]
        return o[:e[6]]
    def anda(i,p):
        if i>=0xFFFFFFFA: return
        e=E[i]; anda(e[2],p); q=p+[e[0]]
        if e[1]==2: r['/'.join(q)]=dado(e)
        else: anda(e[4],q)
        anda(e[3],p)
    anda(E[0][4],[]); return r
def abre(d):
    o=bytearray(); i=1
    while i<len(d):
        h,=struct.unpack_from('<H',d,i); f=min(len(d),i+(h&0xfff)+3); i+=2; b=len(o)
        if not h>>15: o+=d[i:i+4096]; i=f; continue
        while i<f:
            fl=d[i]; i+=1
            for k in range(8):
                if i>=f: break
                if fl>>k&1:
                    t,=struct.unpack_from('<H',d,i); i+=2; n=4
                    while (1<<n)<len(o)-b: n+=1
                    n=max(4,n); L=(t&(0xffff>>n))+3; D=(t>>(16-n))+1
                    for _ in range(L): o.append(o[-D])
                else: o.append(d[i]); i+=1
    return bytes(o)
def vba(p):
    z=zipfile.ZipFile(p); n=[x for x in z.namelist() if x.endswith('vbaProject.bin')]; return cfb(z.read(n[0]))

er=[]; r=vba(sys.argv[1]); d=abre(r['VBA/dir']); i=0; mods=[]; refs=[]; conta=None
while i+6<=len(d):
    a,t=struct.unpack_from('<HI',d,i); i+=6
    if a==9:
        if t!=4: er.append('versao')
        t=6
    x=d[i:i+t]; i+=t
    if a==0x0F: conta,=struct.unpack('<H',x)
    if a==0x16: refs.append(x.decode('cp1252'))
    if a==0x19: mods.append({'nome':x.decode('cp1252'),'tipo':None})
    if a==0x32: mods[-1]['fluxo']=x.decode('utf-16le')
    if a==0x47 and x.decode('utf-16le')!=mods[-1]['nome']: er.append('nome unicode')
    if a==0x31: mods[-1]['pos'],=struct.unpack('<I',x)
    if a in(0x21,0x22): mods[-1]['tipo']=a
if i!=len(d): er.append('sobra no indice')
if conta!=len(mods): er.append('contagem de modulos')
if r['VBA/_VBA_PROJECT'][:2]!=b'\xcc\x61': er.append('_VBA_PROJECT')
cache=any('__SRP_' in k for k in r)
pj=r['PROJECT'].decode('cp1252').split('\r\n'); lin={}
for l in pj:
    if l.startswith('['): break
    k,_,v=l.partition('=')
    if k in('Document','Module','Class','BaseClass'): lin[v.split('/')[0]]=k
ws=[l.split('=')[0] for l in pj[pj.index('[Workspace]')+1:] if '=' in l]
if sorted(lin)!=sorted(m['nome'] for m in mods): er.append('PROJECT x indice '+str(set(lin)^{m['nome'] for m in mods}))
if set(ws)-set(lin): er.append('janela sem modulo')
if any(v=='BaseClass' for v in lin.values()) and not any(l.startswith('Package=') for l in pj): er.append('sem Package')
for m in mods:
    b=r['VBA/'+m['fluxo']]; s=abre(b[m['pos']:]).decode('cp1252'); m['codigo']=s; m['linha']=lin.get(m['nome'])
    if 'Attribute VB_Name = "%s"'%m['nome'] not in s: er.append('nome no codigo '+m['nome'])
    if (m['linha']=='Module')!=(m['tipo']==0x21): er.append('tipo '+m['nome'])
def st(b,i,c):
    n=c&0x7fffffff; x=b[i:i+n]; return (x.decode('latin1') if c>>31 else x.decode('utf-16le')),i+(n+3)//4*4
def le(b,q): return struct.unpack_from(q,b[0],b[1])
CL={7:'pagina',12:'imagem',14:'quadro',16:'girar',17:'botao',18:'faixa',21:'rotulo',23:'texto',24:'lista',25:'combo',26:'caixa',27:'opcao',28:'alternar',47:'rolagem',57:'paginas'}
def form(p):
    f=r[p+'/f']; o=r[p+'/o']; v,cb,m=struct.unpack_from('<HHI',f,0)
    if v!=0x400: er.append('versao do form '+p)
    i=8; bits=4
    for bit,k in ((1,4),(2,4),(3,4),(6,4),(7,1),(8,1),(9,1),(13,4),(15,2),(16,1),(17,1),(18,4),(19,4),(20,2),(21,2),(22,4),(23,1),(25,1),(26,4),(27,4)):
        if m>>bit&1:
            i=(i+k-1)//k*k
            if bit==6: bits,=struct.unpack_from('<I',f,i)
            i+=k
    i=(i+3)//4*4; w,h=struct.unpack_from('<ii',f,i); i=4+cb
    for bit in(15,20,21):
        if m>>bit&1:
            if bit==20: i+=26; i+=1+f[i]
            else: i+=20; i+=4+struct.unpack_from('<I',f,i)[0]
    if not bits&0x8000:
        n,=struct.unpack_from('<H',f,i); i+=2
        for _ in range(n): i+=4+struct.unpack_from('<H',f,i+2)[0]
    n,tb=struct.unpack_from('<II',f,i); i+=8; ini=i; k=0
    while k<n:
        c=f[i+1]; i+=3 if c&128 else 2; k+=(c&127) if c&128 else 1
    i=ini+(i-ini+3)//4*4; oi=0; ids=set(); S=[]
    for _ in range(n):
        v,cb,m=struct.unpack_from('<HHI',f,i); j=i+8; q={}
        for bit,k in ((0,4),(1,4),(2,4),(3,4),(4,4),(5,4),(6,2),(7,2),(9,2),(11,4),(12,4),(13,4),(14,4)):
            if m>>bit&1: j=i+(j-i+k-1)//k*k; q[bit]=int.from_bytes(f[j:j+k],'little'); j+=k
        j=i+(j-i+3)//4*4; e={'tipo':CL.get(q.get(7),q.get(7)),'id':q.get(2),'tab':q.get(6)}
        if 0 in q: e['nome'],j=st(f,j,q[0])
        if 1 in q: _,j=st(f,j,q[1])
        if m>>8&1: x,y=struct.unpack_from('<ii',f,j); j+=8; e['x'],e['y']=round(x*72/2540,1),round(y*72/2540,1)
        for bit,kk in((11,'dica'),(12,'lic'),(13,'ligada'),(14,'origem')):
            if bit in q: e[kk],j=st(f,j,q[bit])
        if j!=i+4+cb: er.append('tamanho do sitio %s %d %d'%(e,j-i,4+cb))
        if e['id'] in ids: er.append('id repetido')
        ids.add(e['id']); i+=4+cb; t=q.get(5,0); b=o[oi:oi+t]; oi+=t
        if t and struct.unpack_from('<H',b)[0]!=0x200: er.append('controle '+str(e))
        if e['tipo'] in('quadro','pagina','paginas'):
            sub='%s/i%02d'%(p,e['id'])
            if sub+'/f' not in r or sub+'/\x01CompObj' not in r: er.append('sem pasta '+sub)
            else: e['dentro']=form(sub)
            if e['tipo']=='paginas':
                x=r[sub+'/x']; pg=[z for z in e['dentro']['ctl'] if z['tipo']=='pagina']
                n=len(pg)
                if sorted(struct.unpack('<%dI'%n,x[-4*n:]))!=sorted(z['id'] for z in pg): er.append('ordem das paginas')
        S.append(e)
    if i!=ini+tb: er.append('bytes dos sitios '+p)
    if oi!=len(o): er.append('sobra em o '+p)
    return {'w':round(w*72/2540,1),'h':round(h*72/2540,1),'ctl':S}
F={}
for n,k in lin.items():
    if k!='BaseClass': continue
    if n+'/\x03VBFrame' not in r: er.append('sem VBFrame '+n); continue
    F[n]=form(n); F[n]['quadro']=r[n+'/\x03VBFrame'].decode('cp1252')
    if ' %s '%n not in F[n]['quadro'].split('\r\n')[1]+' ': er.append('nome no VBFrame '+n)
print(json.dumps({'erros':er,'mods':mods,'refs':refs,'cache':cache,'forms':F,'soma':{k.replace('\x01','').replace('\x03',''):hashlib.md5(v).hexdigest() for k,v in r.items() if not k.startswith('VBA/')}}))`;
export const leVba = arq => python(PY, arq);
