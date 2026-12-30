f='tests/more/notas/provas.mjs'; s=open(f,encoding='utf-8').read()
a="await page.locator('.menu, .balao, .det').first().waitFor(); await k.p('Escape'); },"
assert s.count(a)==1
s=s.replace(a,"const o = page.locator('dialog[open]', { hasText: 'Não está no dicionário' }); await o.waitFor(); await o.getByRole('button', { name: 'casa', exact: true }).click(); await espera(async () => { if (await o.count()) await o.locator('button.primary').click({ timeout: 500 }).catch(() => {}); return /casa(?!a)/.test(await k.html()) && !/casaa/.test(await k.html()); }, 'F7 corrige a palavra'); },")
open(f,'w',encoding='utf-8',newline='\n').write(s)
