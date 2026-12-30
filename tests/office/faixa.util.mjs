// Mede a faixa guia por guia. Vale a altura pedida pelo conteúdo e a que fica na tela.
export const testaFaixa = async ({ page, confere }) => {
  const g = page.locator('.tabs .tab:visible'), n = await g.count(), mede = () => page.evaluate(() => { const f = document.querySelector('.ribbon'), a = f.style.minHeight, tela = f.offsetHeight, topo = document.querySelector('.content')?.getBoundingClientRect().top; f.style.minHeight = ''; const h = f.offsetHeight; f.style.minHeight = a; const r = f.getBoundingClientRect(); return { h, tela, topo, corta: [...f.querySelectorAll('button')].filter(b => b.offsetParent && (b.getBoundingClientRect().bottom > r.bottom + 1 || b.getBoundingClientRect().top < r.top - 1)).map(b => b.dataset.cmd) }; });
  const vai = async i => { await g.nth(i).click(); await page.waitForTimeout(450); return { guia: (await g.nth(i).textContent()).trim(), ...await mede() }; };
  for (const [w, h] of [[1280, 800], [1920, 1080], [1024, 768]]) {
    await page.setViewportSize({ width: w, height: h }); const ida = []; for (let i = 0; i < n; i++) ida.push(await vai(i)); const volta = []; for (let i = n - 1; i >= 0; i--) volta.push(await vai(i)); const J = v => v.map(x => x.guia + ' ' + x.h + '/' + x.tela).join(', ');
    confere(n > 5 && [...ida, ...volta].every(x => x.h >= 90 && x.h <= 140 && x.tela <= 140), `${w} px: altura normal em ${n} guias, indo e voltando: ` + J(ida)); confere(new Set(volta.map(x => x.topo)).size === 1, `${w} px: a página não pula ao voltar: ` + J(volta)); const c = [...ida, ...volta].filter(x => x.corta.length); confere(!c.length, `${w} px: nenhum botão cortado: ` + JSON.stringify(c.slice(0, 3)));
  }
  await page.setViewportSize({ width: 1280, height: 800 });
};
