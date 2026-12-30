import sys,re
S='C:/Users/Kaiqu/Desktop/Claude/pessoal/superoffice/docs/power/_fonte/aplicativos/'; P='C:/Users/Kaiqu/AppData/Local/Temp/claude/s/557789732813/scratchpad/ensaio2/src/apps/catalogo.txt'
base=[l.split('|') for l in open(P,encoding='utf8').read().splitlines() if l.strip()]
G={};E={}
for l in open(S+'catalogo2.txt',encoding='utf8').read().splitlines():
    if l.startswith('+'): k,v=l.split('=',1); G[k]=v.split('|')
    elif ' +=' in l: k,v=l.split(' +=',1); E[k]=v.split('|')
def exp(ps):
    o=[];vis=set()
    for p in ps:
        for q in (G[p] if p in G else [p]):
            assert '=' in q,(q,p); n=re.split('[:=]',q)[0]
            if n not in vis: vis.add(n); o.append(q)
    return o
out=[]
for b in base:
    if b[0] in E: b=b[:4]+exp(b[4:]+E.pop(b[0]))
    out.append('|'.join(b))
assert not E,E
for l in open(S+'catalogo3.txt',encoding='utf8').read().splitlines():
    b=l.split('|'); out.append('|'.join(b[:4]+exp(b[4:])))
t='\n'.join(out)+'\n'; print(len(out),len(t),sum(len(x.split('|'))-4 for x in out))
if '--faz' in sys.argv: open(P,'w',encoding='utf8',newline='\n').write(t)
