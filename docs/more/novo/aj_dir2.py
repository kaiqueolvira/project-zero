p='tests/more/quadro/provas.mjs'; t=open(p,encoding='utf8').read()
a=t.index("const h = await page.locator('#pad').innerHTML()"); b=t.index("} },",a)
t=t[:a]+"await espera(async () => { const h = await page.locator('#pad').innerHTML(); return f === 'liso' ? !h : f === 'pontos' ? /<circle/.test(h) : /<(path|line)/.test(h); }, f + ' na tela'); "+t[b:]
open(p,'w',encoding='utf8',newline='\n').write(t)
