import { cenaP } from './cena.util.mjs';
/** Parte do Publicador. Com w e h, começa em uma página desse tamanho e sem margens (para os testes de arrastar não grudarem nelas). */
export const pubP = (nome, fn, { w, h, ...op } = {}) => cenaP('publicador', nome, async c => {
  const { page, ate } = c, D = f => page.evaluate(f => new Function('D', 'P', 'return JSON.parse(JSON.stringify((' + f + ') ?? null))')(__publicador.D, __publicador), f), d = (f, e, m) => ate(() => D(f), e, m), ir = i => page.evaluate(i => __publicador.ir(i), i);
  const novo = async a => { await page.evaluate(async a => { const so = await import('/shared/so.js'); const m = await so.call('novo', a); if (a.w) m.margens = [0, 0, 0, 0]; await __publicador.arq.abreNovo(m); }, a); await page.waitForTimeout(150); await c.quieto(); };
  if (w) await novo({ w, h }); await fn({ ...c, D, d, ir, novo });
}, op);
