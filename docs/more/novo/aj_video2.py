p='tests/more/video/provas.mjs'; t=open(p,encoding='utf8').read()
def r(a,b):
    global t
    assert t.count(a)==1,(t.count(a),a); t=t.replace(a,b)
r("await ir(4.8); let antes = await k.soma();","await mcp.tool('itens_gravar', { projeto: p.id, itens: p.itens.map((q, i) => ({ id: q.id, degrade: { cores: i ? ['#0000ff', '#00ffff', '#ffffff'] : ['#ff0000', '#ffff00', '#003300'], angulo: 30 } })) }); await quer(l => l[1].degrade, 'fundos em degradê'); await ir(4.8); await dorme(400); let antes = await k.soma();")
r("const f = page.waitForEvent('filechooser'); await T.press('Alt+i'); await f;","const f = page.waitForEvent('filechooser'); await T.press('Alt+i'); await (await f).setFiles([I(await foto(page), 'alt.png')]); await espera(async () => (await P()).midias.length === 1, 'Alt+I importa');")
i=t.index("linha: async"); j=t.index("const r = await page.locator('.regua').boundingBox(); await page.mouse.move(r.x + 90",i); t=t[:j]+"await dorme(300); "+t[j:]
r("for (const f of ['seta', 'seta curva'])","for (const f of ['seta bloco', 'seta curva'])")
open(p,'w',encoding='utf8',newline='\n').write(t)
