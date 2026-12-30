// Ajudas dos testes da planilha: leem e montam a sessão aberta na tela.
import { parte, respondeu } from './util.mjs';
export const plan = (nome, fn) => parte('planilha', nome, async c => {
  const { page, clicar, dlg, confere } = c; await page.waitForFunction(() => window.__planilha?.pronto);
  const q = (cmd, a = {}) => page.evaluate(async ([cmd, a]) => (await import('/shared/so.js')).call(cmd, { sessao: __planilha.G.ses, aba: __planilha.G.aba, ...a }), [cmd, a]);
  const op = o => page.evaluate(async o => (await import('/planilha/grade.js')).op(o), o);
  const ler = async (r, formato = 'valores', x = {}) => (await q('ler', { ref: r, formato, ...x })).linhas;
  const val = async (r, f) => (await ler(r, f))[0]?.[0] ?? null;
  const col = async (r, f) => (await ler(r, f)).map(l => l[0]);
  /** Seleciona pela caixa de nome, como faria uma pessoa. */
  const sel = async r => { const n = page.getByLabel('Caixa de nome'); await n.fill(r); await n.press('Enter'); await page.waitForTimeout(60); await page.evaluate(() => (new Promise(r => setTimeout(r, 60)))); await respondeu(page); };
  const est = async r => { if (r) await sel(r); return (await page.evaluate(async () => { const g = await import('/planilha/grade.js'); await g.detalhe(); return __planilha.G.det.estilo; })); };
  const M = f => page.evaluate(f => new Function('M', 'G', 'return ' + f)(__planilha.G.M, __planilha.G), f);
  /** Espera um valor chegar ao esperado (o comando pode ainda estar em curso). */
  const ate = async (f, e, msg) => { let v; for (let i = 0; i < 60; i++) { v = await f(); if (typeof e === 'function' ? e(v) : JSON.stringify(v) === JSON.stringify(e)) return confere(true, msg); await page.waitForTimeout(100); } confere(false, `${msg}: veio ${JSON.stringify(v)?.slice(0, 500)}, esperado ${typeof e === 'function' ? e : JSON.stringify(e)}`); };
  const poe = (r, v) => op({ op: 'escrever', ref: r, ...(Array.isArray(v) ? { valores: v } : { valor: v }) });
  const nova = async () => { const antes = await M('M.abas.map(a => a.nome)'); await op({ op: 'abaNova' }); await page.evaluate(async a => (await import('/planilha/grade.js')).irPara(__planilha.G.M.abas.findIndex(x => !a.includes(x.nome))), antes); };
  const tecla = async (...k) => { for (const x of k) await page.keyboard.press(x); await page.waitForTimeout(30); await respondeu(page); };
  const digita = async (t, k = 'Enter') => { await page.keyboard.type(t); await page.keyboard.press(k); await page.waitForTimeout(30); await respondeu(page); };
  /** Clica no comando e preenche o diálogo. */
  const cd = async (id, campos, ok) => { await clicar(id); await dlg(campos, ok); };
  const aviso = async t => c.espera(t => [...document.querySelectorAll('.toast')].some(x => x.textContent.includes(t)), t, 'aviso: ' + t);
  await fn({ ...c, q, op, ler, val, col, sel, est, M, ate, poe, nova, tecla, digita, cd, aviso });
});
