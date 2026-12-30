p='tests/more/quadro/provas.mjs'; L=open(p,encoding='utf8').read().split('\n')
i=next(k for k,l in enumerate(L) if l.startswith('direito: async'))
cab,menu,texto,cg,guia,csh,shift,fundo=L[i:i+8]
assert guia.lstrip().startswith("await cria([N('a'") and shift.lstrip().startswith('await page.keyboard.down')
guia=guia.replace("await cria([N('a', -200, -100), N('b', 100, 60)]); ","",1)
L[i:i+8]=[cab,cg,guia,csh,shift,menu,texto,fundo]
open(p,'w',encoding='utf8',newline='\n').write('\n'.join(L))
