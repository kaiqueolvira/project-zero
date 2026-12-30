// Ação "Rodar um prompt": escolhe um prompt do app Agentes, preenche a entrada e usa a resposta no passo seguinte.
import { ia } from './ia-falsa.mjs';
import { parte, assert } from '../comum.mjs';
import { base } from './fluxos-base.mjs';
await parte('fluxos', 'prompt', async t => {
  const { page, shot, ate, calma } = t, { f, fluxo, sel, abre, poe } = base(t);
  await page.evaluate(() => fetch('/api/agentes/prompt_salvar', { method: 'POST', headers: { 'X-SO-Token': window.SO.token }, body: JSON.stringify({ nome: 'Resumo curto', texto: 'Resuma: {texto}', entradas: [{ nome: 'texto', tipo: 'texto' }] }) }).then(async r => { if (!r.ok) throw new Error(await r.text()); }));
  await f('criar', { nome: 'Usa', acoes: [{ tipo: 'ia_prompt', nome: 'Resume', params: {} }, { tipo: 'compor', nome: 'Junta', params: { valor: "Ficou: @{body('Resume')?['texto']}" } }] }); await page.reload(); await calma(); await abre('Usa'); await sel('Resume');
  const no = page.locator('[data-campo=prompt]'); const op = no.locator('select'); await ate(async () => (await op.locator('option').allInnerTexts()).includes('Resumo curto'), 'o prompt aparece na lista'); await op.selectOption({ label: 'Resumo curto' }); await calma(); await shot('rodar-prompt');
  const id = (await fluxo('Usa')).acoes[0].id; assert((await fluxo('Usa')).acoes[0].params.prompt, 'prompt salvo'); await f('acao_alterar', { fluxo: 'Usa', id, params: { entradas: { texto: 'um texto bem longo' } } });
  ia.fila.push('bem curto'); const r = await f('executar', { fluxo: 'Usa', esperar_s: 20 }); const x = await f('execucao', { fluxo: 'Usa', id: r.id ?? r.execucao }); assert(JSON.stringify(x.passos).includes('Ficou: bem curto'), JSON.stringify(x.passos)); assert(ia.pedidos.at(-1).messages.at(-1).content.includes('Resuma: um texto bem longo'), 'pedido');
});
