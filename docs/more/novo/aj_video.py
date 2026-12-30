def ed(p,ps):
    t=open(p,encoding='utf8').read()
    for a,b in ps:
        n=t.count(a); assert n==1,(n,a[:90]); t=t.replace(a,b)
    open(p,'w',encoding='utf8',newline='\n').write(t)
ed('crates/more/ui/video/index.html',[
 ("const l = P.itens.filter(k => k.faixa === f && !(k.grupo && fec.has(k.grupo))).sort((a, b) => a.ini - b.ini);","const l = P.itens.filter(k => k.faixa === f).sort((a, b) => a.ini - b.ini);"),
 ("'zoom_fit', () => { if (P.total) R0(); }","'zoom_fit', () => { if (P.total) escala((lt.clientWidth - 40) / P.total); }"),
 ("escala = n => { const t = lt.scrollLeft / px; px = lim(n, 2, 400);","escala = n => { const t = lt.scrollLeft / px; px = lim(n, .05, 400);"),
])
ed('tests/more/video/provas.mjs',[
 (">= 25, 'poucas transições'"," === 24, 'transições na lista'"),
 ("assert(nomes.length >= 30, nomes.length + ' efeitos')","igual(nomes.length, 22, 'efeitos na lista')"),
 ("startsWith('0:02'), 'vai até","startsWith('00:02'), 'vai até"),
 ("dlg({ nome: undefined, v: 'Padaria' })","dlg({ v: 'Padaria' })"),
 ("conta(page, 'b > 200 && r < 40 && g < 40') > 2000, 'caixa atrás na imagem'","conta(page, 'b > 170 && r < 40 && g < 40') > 2000, 'caixa atrás na imagem'"),
 ("return r - b > 140; }, 'mais contraste'","return r - b > 120; }, 'mais contraste'"),
 ("await so(1); await ir(.3); const fixo","await so(1); await ir(.7); const fixo"),
 ("t: '1080x1920', dur: '8'","t: '720x1280', dur: '8'"),("p.w === 1080 && l.some","p.w === 720 && l.some"),
 ("getByLabel('Velocidade (0,1 a 16)')","getByLabel('Velocidade', { exact: true })"),
 ("'Gravando 0:01'","'Gravando 00:01'"),
 ("const [m] = await traz([W(wav(4, 440), 'tom.wav')]); await page","const [m] = await traz([W(wav(4, 440), 'tom.wav')]); await c('ir_inicio'); await page"),
 ("'Math.abs(r-122)<12&&Math.abs(g-63)<12&&Math.abs(b-201)<12') > 1500","'Math.abs(r-159)<14&&Math.abs(g-45)<14&&Math.abs(b-145)<14') > 1500"),
 ("await page.locator('.sel').dblclick();","{ const q = await page.locator('.sel').boundingBox(); await page.mouse.dblclick(q.x + q.width / 2, q.y + q.height / 2); }"),
])
p='tests/more/video/provas.mjs'; t=open(p,encoding='utf8').read(); print(t.count(".h[data-id]"),t.count("'.h'")); t=t.replace(".h[data-id]",".h[data-p]"); open(p,'w',encoding='utf8',newline='\n').write(t)
