// Apoio dos testes do editor de consultas em linguagem M.
import { naFaixa } from './bi-base.mjs';
import { assert } from '../comum.mjs';
export const AMOSTRA = `#table(type table [Txt = text, Js = text, Xm = text, Dt = text, Hs = text, Num = number, Int = Int64.Type, Neg = number, Um = number, Dia = date, Dia2 = date, Quando = datetime, Hora = time, Hora2 = time, Dur = duration], {{"Olá, (mundo) Azul 42", "{""a"": 1}", "<a><b>1</b></a>", "29/02/2024", "08:05", 12.5, 7, -4, 1, #date(2024, 2, 29), #date(2024, 1, 31), #datetime(2024, 2, 29, 13, 45, 30), #time(13, 45, 30), #time(8, 0, 0), #duration(1, 12, 30, 15)}})`;
/** Abre um relatório com as consultas dadas ({nome: código}) já no editor. */
export async function noEditor(t, consultas, R = 'M') {
  const { mcp, page } = t; await mcp.tool('criar_relatorio', { nome: R }); for (const [nome, codigo] of Object.entries(consultas)) await mcp.tool('consulta_nova_m', { relatorio: R, nome, codigo });
  await page.reload(); await page.click(`[data-doc="${R}"]`); await page.waitForSelector('.trilho'); await t.cmd('vista_transformar'); await page.waitForSelector('.trans .rodape'); await t.calma();
  const f = naFaixa(t); return { R, cmd: f, ver: (consulta, a = {}) => mcp.tool('ver_consulta', { relatorio: R, consulta, n: 300, ...a }), abre: async n => { await page.click(`[data-consulta="${n}"]`); await page.waitForFunction(x => document.querySelector(`[data-consulta="${x}"]`)?.getAttribute('aria-current') === 'true', n); await t.calma(); }, sel: async (...cs) => { for (const [i, c] of cs.entries()) await page.click(`.trans th[data-col="${c}"] b span`, i ? { modifiers: ['Control'] } : {}); }, etapas: async c => (await mcp.tool('ver_consulta', { relatorio: R, consulta: c, n: 1 })).etapas };
}
/** Aciona uma a uma as operações de coluna do catálogo e confere a etapa gravada e o valor mostrado na tela. */
export async function operacoes(t, prefixo, metade) {
  const { page, ok } = t, e = await noEditor(t, { Base: AMOSTRA }); const cat = (await t.mcp.tool('operacoes_coluna', {})).operacoes;
  const COL = { texto: 'Txt', numero: 'Num', data: 'Quando', hora: 'Quando', duracao: 'Dur', estatistica: 'Num' }, ESP = { json: 'Js', xml: 'Xm', analisar_data: 'Dt', analisar_hora: 'Hs', fatorial: 'Int', par: 'Int', impar: 'Int', arco_seno: 'Um', arco_cosseno: 'Um', dif_dias: ['Dia', 'Dia2'], dif_hora: ['Hora', 'Hora2'], juntar_dh: ['Dia', 'Hora'] }; let n = 0;
  for (const x of cat.filter((_, i) => i % 2 === metade)) { if (prefixo === 'ad_' ? x.grupo === 'estatistica' : x.grupo === 'duas') continue; const cs = [].concat(ESP[x.id] ?? (x.grupo === 'duas' ? ['Num', 'Int'] : COL[x.grupo]));
    await e.sel(...cs); await t.roda(prefixo + x.id); if (x.campos?.length) { const d = page.locator('dialog[open]'); await d.waitFor(); if (prefixo === 'ad_') assert(await d.locator('[name=novo]').inputValue() === (x.novo ?? x.rotulo), `${x.id}: nome sugerido`); await ok(); }
    await page.waitForFunction(() => document.querySelectorAll('.trans [data-etapa]').length === 2); await t.calma(); const v = await e.ver('Base'), et = v.etapas[0]; assert(et.op === x.id && !v.erro, `${prefixo}${x.id}: etapa gravada (${JSON.stringify(v.erro ?? et)})`);
    const k = x.grupo === 'estatistica' ? 0 : v.colunas.indexOf(et.novo ?? cs[0]); assert(k >= 0 && v.linhas[0][k] != null && !v.linhas[0][k]?.erro, `${prefixo}${x.id}: resultado ${JSON.stringify(v.linhas[0]?.[k])}`); if (prefixo === 'ad_') assert(v.colunas.length === 16, `${x.id}: coluna nova`); n++;
    await t.mcp.tool('salvar_etapas', { relatorio: e.R, consulta: 'Base', etapas: [] }); await page.waitForFunction(() => document.querySelectorAll('.trans [data-etapa]').length === 1 && document.querySelectorAll('.trans th').length === 15); }
  assert(n > 45, `${n} operações acionadas`);
}
