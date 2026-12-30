p='tests/more/video/provas.mjs'; t=open(p,encoding='utf8').read()
a="['caixa.mkv', mkv(wm), null]], falhas = [];"; assert t.count(a)==1
t=t.replace(a,"""['caixa.mkv', mkv(wm), null], ['win.wmv', readFileSync('tests/more/video/amostra.wmv'), [208, 32, 32]]], falhas = [];
  const mp = Buffer.from(await x.mcp.tool('converter', { nome: 'a.avi', base64: casos[0][1].toString('base64') }).then(r => page.evaluate(async a => { const C = await import('./comum.js'), b = new Uint8Array(await (await fetch(await C.urlAnexo(a))).arrayBuffer()); let s = ''; for (const v of b) s += String.fromCharCode(v); return btoa(s); }, r.anexo)), 'base64'); for (const [nome, marca] of [['camera.mov', 'qt  '], ['celular.3gp', '3gp4']]) { const b = Buffer.from(mp); b.write(marca, 8); casos.push([nome, b, [208, 32, 32]]); }
 """)
open(p,'w',encoding='utf8',newline='\n').write(t)
