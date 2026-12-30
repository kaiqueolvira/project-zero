# faltas.py app... : o que o .md ainda marca como parcial ou ausente, numerado como no inventário
import re,sys
for app in sys.argv[1:]:
    num={}
    for l in open(f'num-{app}.txt',encoding='utf8'):
        m=re.match(r'(\d+) (.*)',l.rstrip('\n'))
        if m: num.setdefault(re.sub(r' ?\{[^}]*\}$','',m[2]),m[1])
    o=[]
    for l in open(f'C:/Users/Kaiqu/Desktop/Claude/pessoal/superoffice/docs/power/{app}.md',encoding='utf8'):
        l=l.rstrip('\n')
        if l.startswith('#'): o.append(l); continue
        m=re.match(r'- (\[~\]|\[ \]) (.*)',l)
        if m:
            t=m[2]; k=next((num[a] for a in (t,t.split(' — ')[0]) if a in num),'?'); o.append(f"{'~' if '~' in m[1] else ' '}{k} {t}")
    o=[x for i,x in enumerate(o) if not(x.startswith('#') and (i+1==len(o) or o[i+1].startswith('#')))]
    open(f'agora-{app}.txt','w',encoding='utf8').write('\n'.join(o)); print(app,sum(not x.startswith('#') for x in o),sum(x[1:2]=='?' for x in o))
