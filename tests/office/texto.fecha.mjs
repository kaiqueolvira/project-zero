// Guias de alinhamento ao arrastar, organizar e alternar janelas (com janelas simuladas: nada aparece na tela) e arquivo .doc binário aberto pela tela.
import { parte, python } from './util.mjs'; import { join } from 'node:path';
await parte('texto', 'fecha', async ({ page, shot, clicar, confere, espera, data, arquivo }) => {
  await espera(() => window.__texto?.pronto); const J = JSON.stringify, quieto = () => page.evaluate(() => __texto.quieto());
  const novo = v => page.evaluate(v => { const { main, S, TextSelection } = __texto, d = main(); const tr = d.state.tr.replaceWith(0, d.state.doc.content.size, v.map(t => S.nodes.paragraph.create(null, t ? S.text(t) : null))); d.dispatch(tr.setSelection(TextSelection.create(tr.doc, 1))); d.focus(); }, v);
  const cx = () => page.evaluate(() => { const o = document.querySelector('.papel'), p = o.getBoundingClientRect(), r = document.querySelector('.figv').getBoundingClientRect(), z = p.width / o.offsetWidth; return { z, x: r.left, y: r.top, cx: (r.left + r.width / 2 - p.left) / z, W: o.offsetWidth, w: r.width }; });
  // ---------- guias ----------
  await novo(['O navio saiu do porto cedo e seguiu pela costa até a ilha. '.repeat(6), 'Outro', 'Mais um']); await clicar('des-formas'); await page.locator('[data-geo="rect"]').first().click(); await espera(() => document.querySelector('.figv svg')); await quieto();
  const leva = async alvo => { await page.locator('.figv').scrollIntoViewIfNeeded(); const a = await cx(), dx = (alvo(a) - a.cx) * a.z; await page.mouse.move(a.x + 25, a.y + 25); await page.mouse.down(); await page.mouse.move(a.x + 25 + dx / 2, a.y + 60, { steps: 4 }); await page.mouse.move(a.x + 25 + dx, a.y + 60, { steps: 4 }); const g = await page.locator('.guia-obj').count(); if (g) await shot('guia-centro'); await page.mouse.up(); await quieto(); return { g, d: (await cx()).cx - a.W / 2 }; };
  let r = await leva(a => a.W / 2 + 3); confere(r.g >= 1 && Math.abs(r.d) < .7, 'a guia do centro aparece e puxa o objeto ' + J(r)); confere(await page.locator('.guia-obj').count() === 0, 'a guia some ao soltar');
  r = await leva(a => a.W / 2 + 40); await clicar('fig-guias'); r = await leva(a => a.W / 2 + 3); confere(r.g === 0 && Math.abs(r.d - 3) < 1.2, 'sem guias fica onde foi solto ' + J(r)); await clicar('fig-guias');
  // ---------- janelas ----------
  const ped = []; let j = [{ id: 11, titulo: 'Um — Texto' }, { id: 12, titulo: 'Dois — Texto' }], oc = []; await page.route('**/janelas', async q => { const b = JSON.parse(q.request().postData() || '{}'); if (b.acao) ped.push(b); if (b.acao === 'ocultar') oc = [j.shift()]; if (b.acao === 'reexibir') { j.push(...oc); oc = []; } await q.fulfill({ json: { janelas: j, ocultas: oc } }); });
  for (const [c, a] of [['jan-organizar', 'organizar'], ['jan-empilhar', 'empilhar'], ['jan-lado', 'lado'], ['jan-cascata', 'cascata']]) { await clicar(c); await page.waitForTimeout(150); confere(ped.at(-1)?.acao === a, `botão ${c} pede ${a}`); } await page.getByText('Janelas organizadas').first().waitFor();
  await clicar('jan-alternar'); const D = page.locator('dialog[open]'); confere((await D.locator('#janelas-lista button').allInnerTexts()).join() === 'Um — Texto,Dois — Texto', 'lista as janelas abertas'); await D.getByText('Dois — Texto').click(); await page.waitForTimeout(150); confere(J(ped.at(-1)) === J({ acao: 'focar', id: 12 }), 'vai para a janela escolhida ' + J(ped.at(-1))); confere(await D.count() === 0, 'a lista fecha');
  await clicar('jan-ocultar'); await page.waitForTimeout(150); confere(ped.at(-1).acao === 'ocultar', 'ocultar'); await clicar('jan-reexibir'); await D.waitFor(); confere(/Um — Texto/.test(await D.innerText()), 'lista as ocultas'); await D.locator('.actions .btn').first().click(); await page.waitForTimeout(200); confere(J(ped.at(-1)) === J({ acao: 'reexibir', id: 11 }), 'reexibe a escolhida ' + J(ped.at(-1))); await page.unroute('**/janelas');
  // ---------- .doc de 1997 a 2003 ----------
  const p = join(data, 'antigo.doc'); python(`import struct
w=bytearray(0x400); w[0:2]=b'\\xec\\xa5'; w[11]=2
a='Relatório antigo\\r'.encode('cp1252'); b='Ação de 1998\\r'.encode('utf-16le')
oa=len(w); w+=a
if len(w)%2: w+=b'\\0'
ob=len(w); w+=b
na=len(a); nb=len(b)//2
x=b'\\x02'+struct.pack('<I',28)+struct.pack('<III',0,na,na+nb)+b'\\0\\0'+struct.pack('<I',(oa*2)|0x40000000)+b'\\0\\0'+b'\\0\\0'+struct.pack('<I',ob)+b'\\0\\0'
w[0x4c:0x50]=struct.pack('<I',na+nb); w[0x1a6:0x1aa]=struct.pack('<I',len(x))
S=512; F=0xffffffff; E=0xfffffffe
def enche(d): d=bytes(d).ljust(4096,b'\\0'); return d+b'\\0'*(-len(d)%S)
fs=[('WordDocument',enche(w)),('1Table',enche(x))]
fat=[0xfffffffd,E]; dados=b''; ini=[]
for n,d in fs:
  i=len(fat); k=len(d)//S; ini.append((i,len(d))); fat+=[i+q+1 for q in range(k-1)]+[E]; dados+=d
def ent(n,t,l,r,c,s,z): u=n.encode('utf-16le'); return u.ljust(64,b'\\0')+struct.pack('<HBBIII',len(u)+2 if n else 0,t,1,l,r,c)+b'\\0'*36+struct.pack('<IQ',s,z)
d=ent('Root Entry',5,F,F,1,E,0)+ent('WordDocument',2,2,F,F,*ini[0])+ent('1Table',2,F,F,F,*ini[1])+ent('',0,F,F,F,0,0)
h=b'\\xd0\\xcf\\x11\\xe0\\xa1\\xb1\\x1a\\xe1'+b'\\0'*16+struct.pack('<HHHHH',0x3e,3,0xfffe,9,6)+b'\\0'*6+struct.pack('<IIIIIIIII',0,1,1,0,4096,E,0,E,0)+struct.pack('<I',0)+struct.pack('<I',F)*108
fb=struct.pack('<%dI'%len(fat),*fat).ljust(S,b'\\xff')
open(sys.argv[1],'wb').write(h+fb+d+dados); print(1)`, p);
  await page.evaluate(() => { __texto.arq && (__texto.arq.st.sujo = false); }); await arquivo(() => clicar('importar'), p).catch(async () => { await arquivo(() => clicar('abrir-arquivo'), p); }); const dg = page.locator('dialog[open] .actions .btn', { hasText: /Não salvar|Descartar|Continuar/ }); await page.waitForTimeout(400); if (await dg.count()) await dg.first().click();
  await espera(() => __texto.main().state.doc.textContent.includes('Relatório antigo')); confere(await page.evaluate(() => { const v = []; __texto.main().state.doc.forEach(n => v.push(n.textContent)); return v.slice(0, 2).join('|'); }) === 'Relatório antigo|Ação de 1998', '.doc binário abre pela tela com os acentos'); await shot('doc-antigo');
});
