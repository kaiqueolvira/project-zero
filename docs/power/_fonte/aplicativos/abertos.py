import re,sys
D='docs/power/_fonte/aplicativos/'; nm={}
for l in open(D+'num-apps.txt',encoding='utf8'):
    m=re.match(r'(\d+) (.*)',l)
    if m: nm[int(m[1])]=m[2]
for k in sys.argv[2:]:
    for l in open(D+f'auditoria-{k}.tsv',encoding='utf8'):
        n,e,p=(l.rstrip('\n').split('\t')+[''])[:3]
        if e in sys.argv[1]: print(f'{n}|{e}|{nm[int(n)][:150]} || {p[:300]}')
