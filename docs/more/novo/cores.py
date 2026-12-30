f='crates/more/ui/quadro/index.html'; L=open(f,encoding='utf-8').read().split('\n'); n=0
for i,l in enumerate(L):
    if i+1==13: continue
    m=l.replace("'#0f6cbd22'","'color-mix(in srgb,var(--brand) 13%,transparent)'").replace("'#0f6cbd'","'var(--brand)'"); n+=m!=l; L[i]=m
open(f,'w',encoding='utf-8',newline='\n').write('\n'.join(L)); print(n,'linhas')
