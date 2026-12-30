p='tests/more/video/provas.mjs'; t=open(p,encoding='utf8').read()
a="  await c('por_efeito'); await quer(l => l[0].efeitos.length === 1, 'um');"; assert t.count(a)==1
t=t.replace(a,"""  // passar o mouse mostra o efeito andando, sem mudar o projeto; ao sair, para
  const b = page.locator('[data-cmd=por_efeito]').nth(3), tela = () => b.locator('canvas').evaluate(c => c.toDataURL()), antes = JSON.stringify((await P()).itens); await page.mouse.move(2, 2); const parado = await tela(); await b.hover(); await b.locator('canvas[data-vivo]').waitFor(); await espera(async () => await tela() !== parado, 'a miniatura anda'); igual(JSON.stringify((await P()).itens), antes, 'só mostra'); await page.mouse.move(2, 2); await espera(async () => !await b.locator('canvas[data-vivo]').count() && await tela() === parado, 'para ao sair');
"""+a); open(p,'w',encoding='utf8',newline='\n').write(t)
