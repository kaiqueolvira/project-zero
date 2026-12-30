// Ajudas dos testes do Banco.
import { parte } from './util.mjs'; import { writeFileSync, rmSync } from 'node:fs';
export const bd = (nome, fn, modelo = 'Vendas', banco = 'Loja', opts = {}) => parte('banco', nome, async c => {
  const { page, clicar, dlg, confere } = c; await page.waitForFunction(() => window.__banco?.pronto).catch(async e => { /* recarrega para o erro de carga aparecer na saída */ await page.reload(); await page.waitForTimeout(2500); throw e; });
  // Guarda todos os avisos: eles somem da tela em segundos.
  await page.evaluate(() => { window.__avisos = []; new MutationObserver(m => m.forEach(x => x.addedNodes.forEach(n => n.classList?.contains('toast') && __avisos.push(n.innerText)))).observe(document.body, { childList: true, subtree: true }); });
  const aviso = async (r, ms) => { let tudo = ''; await ate(async () => (tudo += await page.evaluate(() => __avisos.splice(0).join(' | ') + '|')), v => r.test(v), 'aviso ' + r, ms); await page.evaluate(([f, g]) => { const x = new RegExp(f, g), v = __so.failed; for (let i = v.length; i--;) if (x.test(v[i])) v.splice(i, 1); }, [r.source, r.flags]); };
  const q = (cmd, a = {}) => page.evaluate(async ([cmd, a]) => (await import('/shared/so.js')).call(cmd, { nome: __banco.nome, ...a }), [cmd, a]);
  const B = (f, a) => page.evaluate(([f, a]) => new Function('B', 'v', 'a', 'return (' + f + ')')(__banco, __banco.at, a), [f, a]);
  /** Lê do arquivo: linhas de uma tabela, consulta ou SELECT. */
  const ler = async (fonte, x = {}) => (await q('sql', { sql: /^\s*select/i.test(fonte) ? fonte : `SELECT * FROM "${fonte}"`, ...x })).linhas;
  const um = async s => (await ler(s))[0]?.[0] ?? null;
  const calma = (t = 120) => page.waitForTimeout(t);
  const ate = async (f, e, msg, ms = 6000) => { let v; const fim = Date.now() + ms; for (let i = 0; i < 60 || Date.now() < fim; i++) { try { v = await f(); } catch (e) { v = "erro: " + e.message.slice(0, 200); } if (typeof e === 'function' ? e(v) : JSON.stringify(v) === JSON.stringify(e)) return confere(true, msg); await page.waitForTimeout(100); } confere(false, `${msg}: veio ${JSON.stringify(v)?.slice(0, 500)}, esperado ${typeof e === 'function' ? e : JSON.stringify(e)}`); };
  const nav = (tipo, n) => page.locator(`.ob[data-o="${tipo}:${n}"]`);
  const abre = async (tipo, n) => { await nav(tipo, n).dblclick(); await page.waitForFunction(([t, n]) => __banco.at?.tp === t && __banco.at.nome === n, [tipo, n]); await calma(); };
  const marca = async (tipo, n) => { await nav(tipo, n).click(); await calma(40); };
  /** Vai para uma célula da folha ativa (linha a partir de 0, campo pelo nome). */
  const cel = async (r, campo) => { await page.waitForFunction(k => { const v = __banco.at, f = v?.folha ?? v?.F?.folha; return f?.cs?.some(c => c.nome === k); }, campo).catch(() => {}); await page.evaluate(async ([r, k]) => { const v = __banco.at, f = v.folha ?? v.F.folha; await f.foca(r, f.cs.findIndex(c => c.nome === k)); f.no.focus(); (await import('/shared/so.js')).refresh(); }, [r, campo]); await calma(30); };
  /** Comando do menu de contexto do objeto marcado no painel. */
  const omenu = async (id, campos, ok = true) => { await page.locator('.ob[aria-selected=true]').click({ button: 'right' }); await page.locator(`.menu [data-cmd="${id}"]`).click(); await calma(); if (campos) { await dlg(campos, ok); await calma(); } };
  const tecla = async (...k) => { for (const x of k) await page.keyboard.press(x); await calma(60); };
  const digita = async (t, k = 'Enter') => { await page.keyboard.type(t); await tecla(k); };
  /** Clica no comando e preenche o diálogo. */
  const cd = async (id, campos = {}, ok = true) => { await clicar(id); const r = await dlg(campos, ok); await calma(); return r; };
  /** Muda opções pela janela e espera gravar e aplicar tudo. */
  const ops = async o => { const c = () => page.evaluate(() => __avisos.filter(x => /Opções salvas/.test(x)).length), n = await c(); await cd('opcoes', o); for (let i = 0; i < 100 && await c() <= n; i++) await page.waitForTimeout(100); await calma(); };
  const cmd = async (id, campos) => { await page.evaluate(id => { window.__p = import('/shared/so.js').then(m => m.run(id)); }, id); if (campos) await dlg(campos); await calma(); };
  const expr = async t => { const d = page.locator('dialog[open]').last(); await d.getByLabel('Expressão').fill(t); await d.locator('.actions .primary').click(); await calma(); };
  const lido = async () => page.locator('dialog[open]').last().innerText(); const fecha = async () => { await page.locator('dialog[open]').last().locator('.actions .btn').first().click(); await calma(60); };
  const semFalha = async m => { const f = await page.evaluate(() => __so.failed.slice()); confere(!f.length, `${m}: ${f}`); };
  await clicar('novo'); await page.locator('.modelos button', { hasText: modelo }).first().click(); await dlg({ n: banco }); await page.waitForFunction(() => __banco.nome && __banco.at === null && document.querySelector('.nav-l h4')); await calma();
  // Cada bloco confere um assunto; um erro não esconde os seguintes, mas a parte falha no fim.
  const ruins = []; const bloco = async (n, f) => { try { await f(); } catch (e) { const m = [...String(e.stack).matchAll(/banco\.\w+\.mjs:(\d+):(\d+)/g)].find(x => !/util/.test(x[0])); ruins.push(`[${n}] ${(t => t.includes('Call log') ? t.split(' / ')[0] + ' ' + (t.match(/waiting for.*?(?= \/ )/)?.[0] ?? '') + ' ' + (t.match(/[^/]{0,200}intercepts.*?(?= \/ )/)?.[0] ?? '') : t.slice(0, 420))(e.message.replace(/\x1b\[\d+m/g, '').replace(/\n\s*/g, ' / '))} @${m?.[1]}:${m?.[2]} avisos: ${await page.evaluate(() => __avisos.slice(-4).join(' | '))}`); await c.shot('erro-' + n.replace(/\W+/g, '-')); await page.evaluate(() => { document.querySelectorAll('dialog[open]').forEach(d => d.close()); document.querySelectorAll('.pop,.menu').forEach(d => d.remove()); }); } };
  await fn({ ...c, bloco, q, B, ler, um, calma, ate, nav, abre, marca, cel, tecla, digita, cd, cmd, expr, lido, fecha, semFalha, omenu, aviso, ops }); const arqE = new URL('./saida/banco/erros-' + nome + '.txt', import.meta.url); if (ruins.length) writeFileSync(arqE, ruins.join('\n')); else rmSync(arqE, { force: true }); if (ruins.length) throw new Error(ruins.length + ' blocos com erro:\n' + ruins.join('\n'));
}, opts);
