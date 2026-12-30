import { cenaP } from './cena.util.mjs';
/** Parte do Diagramas. Com w e h, começa em uma página desse tamanho. */
export const diagP = (nome, fn, { w, h, auto, ...op } = {}) => cenaP('diagramas', nome, async c => {
  const { page, ate } = c, D = f => page.evaluate(f => new Function('D', 'P', 'return JSON.parse(JSON.stringify(' + f + ' ?? null))')(__diagramas.D, __diagramas), f), d = (f, e, m) => ate(() => D(f), e, m), ir = i => page.evaluate(i => __diagramas.ir(i), i);
  const api = (cmd, a) => page.evaluate(async ([k, a]) => (await import('/shared/so.js')).call(k, a), [cmd, a]), novo = async a => { await page.evaluate(async a => { const so = await import('/shared/so.js'); await __diagramas.arq.abreNovo(await so.call('novo', a)); }, a); await page.waitForTimeout(150); await c.quieto(); };
  if (w) await novo({ w, h }); if (auto === false) await c.clicar('autoconectar'); await fn({ ...c, D, d, ir, novo, api });
}, op);
