"""Instala os testes de um app novo em tests/more. Uso (da raiz): python -X utf8 docs/more/novo/testes.py midia"""
import sys, shutil, os
N='docs/more/novo/'; T='tests/more/'
def ler(p): return open(p,encoding='utf8').read()
def gravar(p,s): open(p,'w',encoding='utf8',newline='\n').write(s)
def troca(s,a,b,n=1):
    assert s.count(a)>=1 if n==0 else s.count(a)==n,(s.count(a),a[:80]); return s.replace(a,b)
def pasta(app,de='provas.mjs'): os.makedirs(T+app,exist_ok=True); shutil.copy(f'{N}{app}_teste/{de}',f'{T}{app}/{de}')
a=sys.argv[1]
if a in('midia','blocos'): shutil.copy(f'{N}{a}_teste.mjs',f'{T}{a}.mjs')
elif a in('quadro','historias'): shutil.copy(f'{N}{a}_teste/{a}.mjs',f'{T}{a}.mjs'); pasta(a); shutil.copy(N+'zip.mjs',T+'zip.mjs')
elif a=='video':
    pasta(a); p=T+'video.mjs'; s=ler(p)
    if 'gravar_camera' in s:
        i=s.index("let n = 0; for (const [i, tp] of [['gravar_camera'"); j=s.index("await page.getByLabel('Volume', { exact: true }).waitFor();",i)
        s=s[:i]+"let n = 0; const G = page.locator('.gravador'); for (const [o, tp] of [['camera', 'video'], ['tela', 'video'], ['audio', 'audio']]) { await c('gravar'); await G.getByLabel('O que gravar', { exact: true }).selectOption(o); await c('rec_comecar'); await dorme(2000); if (!n) await shot('4-gravando'); await c('rec_parar'); await G.locator('.rever').waitFor(); await c('rec_guardar'); n++; await quer((l, p) => l.length === n && p.midias.at(-1).tipo === tp && p.midias.at(-1).dur > .4, 'gravar ' + o); } "+s[j:]
        s=troca(s,"transicao: 'giro' });","transicao: 'nada' });"); gravar(p,s)
elif a=='estudio':
    pasta(a); p=T+'estudio.mjs'; s=ler(p)
    if ".h[data-p]" not in s:
        i=s.index('modelos: async'); s=s[:i]+s[i:].replace("page.locator('.h')","page.locator('.h[data-p]')").replace("locator('.h svg.des')","locator('.h[data-p] svg.des')").replace("locator('.h [data-cmd=projeto_menu]')","locator('.h[data-p] [data-cmd=projeto_menu]')").replace("page.locator('.h',","page.locator('.h[data-p]',"); gravar(p,s)
print('testes de',a,'instalados')
