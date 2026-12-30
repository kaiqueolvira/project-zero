"""Antes de instalar: as provas de provas_<app>.txt existem no código e nos testes novos?"""
import glob,sys
for x in sys.argv[1:]:
    le=lambda *g:'\n'.join(open(p,encoding='utf8',errors='ignore').read() for q in g for p in glob.glob(q) if p[-4:] not in('.min',)and 'mermaid' not in p)
    c=le(f'docs/more/novo/{x}/*',f'docs/more/novo/{x}*.rs','docs/more/novo/midia/gravar.js','crates/more/ui/comum/*','crates/core/ui/shared/so.js','crates/more/src/base.rs'); t=le(f'docs/more/novo/{x}_teste/*.mjs',f'docs/more/novo/{x}_teste.mjs','tests/more/util.mjs',*([f'tests/more/{x}.mjs'] if x in('video','estudio') else [])); n=0
    for l in open(f'docs/more/novo/provas_{x}.txt',encoding='utf8'):
        if not l.strip(): continue
        n+=1; i,a,b=l.rstrip('\n').split('¦')[:3]
        if a not in c or len(a)<2: print(x,i,'COD',a)
        if b not in t or len(b)<6: print(x,i,'TST',b)
    print(x,n)
