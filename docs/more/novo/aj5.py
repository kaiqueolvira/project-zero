f='tests/more/notas/provas.mjs'; s=open(f,encoding='utf-8').read()
a="  p_opcoes: async x =>"; assert s.count(a)==1
s=s.replace(a,"""  p_fora: async x => { const { page, mcp } = x, k = await prep(x, '<p>base</p>'); await dorme(1500); let segura, livre; const chegou = new Promise(f => { segura = f; }), solta = new Promise(f => { livre = f; }); let n = 0;
    await page.route('**/api/notas/caixa_gravar', async r => { if (!n++) { segura(); await solta; } await r.continue(); }); await k.fim(); await k.dig(' mais'); await chegou; // a gravação da tela está no caminho; outra pessoa muda a página agora
    await mcp.tool('caixa_gravar', { pagina: await k.atual(), html: '<p>veio de fora</p>', x: 60, y: 400 }); livre(); await page.evaluate(() => document.activeElement?.blur()); await page.locator('.cx', { hasText: 'veio de fora' }).waitFor(); await page.locator('.cx', { hasText: 'base mais' }).waitFor(); },
  p_opcoes: async x =>""")
open(f,'w',encoding='utf-8',newline='\n').write(s)
f='docs/more/ANDAMENTO.md'; s=open(f,encoding='utf-8').read()
i=s.index("- `C.leituras(principal, ...outras)`"); j=s.index("\n",i); s=s[:i]+"- `C.leituras(principal)` antes de `C.sincronizar`: diz qual comando traz o que a tela mostra. A versão vem na resposta (`X-SO-Antes`, `X-SO-Rev`), então mudança de fora no meio de uma gravação não se perde."+s[j:]
i=s.index("- Consulta que não muda dados vai em"); j=s.index("\n",i); s=s[:i]+s[j+1:]
open(f,'w',encoding='utf-8',newline='\n').write(s)
