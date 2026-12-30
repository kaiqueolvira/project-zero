"""Marca na paridade o que os testes provam. Uso (da raiz): python -X utf8 docs/more/novo/tsv.py <app> [--vale]
As provas ficam em docs/more/novo/provas_<app>.txt: linha|trecho do código|trecho do teste|detalhe. Só gravar depois de tudo passar."""
import sys, os
sys.path.insert(0,'docs/more/auditoria'); import confere
a=sys.argv[1]; f=f'docs/more/auditoria/{a}.tsv'; L=open(f,encoding='utf8').read().split('\n'); velho='\n'.join(L); n=0
for l in open(f'docs/more/novo/provas_{a}.txt',encoding='utf8').read().split('\n'):
    if not l.strip() or l[0]=='#': continue
    i,c,t,*d=l.split('¦'); x=L[int(i)-1].split('\t'); x+=['']*(7-len(x)); x[2]='existe'; x[3]=d[0] if d else ''; x[5]=c or x[5]; x[6]=t; L[int(i)-1]='\t'.join(x); n+=1
open(f,'w',encoding='utf8',newline='\n').write('\n'.join(L)); r,e=confere.confere(a); print(a,n,dict(r),len(e),'erro(s)'); print('\n'.join(e[:40]))
if e or '--vale' not in sys.argv: open(f,'w',encoding='utf8',newline='\n').write(velho); print('nada gravado')
