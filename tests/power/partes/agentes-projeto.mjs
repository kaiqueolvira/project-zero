// Agente em pasta de arquivos: criar, editar fora, juntar, conflito e abrir como outro agente.
import { mkdtempSync, readFileSync, writeFileSync, rmSync } from 'node:fs'; import { tmpdir } from 'node:os'; import { join } from 'node:path';
import { parte, assert } from '../comum.mjs';
import { base } from './agentes-base.mjs';
const raiz = mkdtempSync(join(tmpdir(), 'so-projeto-')), pasta = join(raiz, 'loja');
try { await parte('agentes', 'projeto', async t => {
  const { page, ok, preenche, ate, shot } = t, { f, agente } = base(t), N = 'Loja', M = texto => ({ tipo: 'mensagem', params: { texto } }), arq = join(pasta, 'topicos', 'horario.topic.yaml'), txt = async () => (await agente(N)).topicos.find(x => x.nome === 'Horário').nos[0].params.texto;
  await f('criar', { nome: N, topicos: [{ nome: 'Horário', gatilho: { tipo: 'frases', frases: ['que horas abre'] }, nos: [M('Às 8')] }] }); await page.reload(); await page.locator(`[data-doc="${N}"]`).click(); await t.calma();
  await t.roda('projeto'); const vai = () => page.locator('dialog[open] .btn.primary').last().click(); await preenche({ pasta: 'loja' }); await vai(); await page.getByText('caminho completo').waitFor(); await preenche({ pasta }); await ok(); await page.locator('dialog h2', { hasText: 'Criar a pasta' }).waitFor(); await ok(); await page.getByText('Pasta criada com').waitFor(); assert(readFileSync(arq, 'utf8').includes('Às 8'), 'gravou o tópico');
  // de volta sem mudança: o caminho fica guardado
  await t.roda('projeto'); assert(await page.locator('dialog [name=pasta]').inputValue() === pasta, 'lembra a pasta'); await ok(); await page.getByText('já estão iguais').waitFor();
  // mudança só de fora
  writeFileSync(arq, readFileSync(arq, 'utf8').replace('Às 8', 'Às 9')); await t.roda('projeto'); await ok(); await page.getByText('Mudou na pasta').waitFor(); await shot('mudancas'); await ok(); await ate(async () => await txt() === 'Às 9', 'veio da pasta');
  // conflito: sem escolher não grava
  writeFileSync(arq, readFileSync(arq, 'utf8').replace('Às 9', 'Às 10')); const a = await agente(N), h = a.topicos.find(x => x.nome === 'Horário'); await f('no_alterar', { agente: N, topico: h.id, id: h.nos[0].id, params: { texto: 'Às 11' } }); await t.roda('projeto'); await ok(); await page.locator('.conf-pj').waitFor(); await vai(); await page.getByText('Escolha qual versão fica').waitFor(); await page.getByLabel('Fica a do agente').check(); await shot('conflito'); await ok(); await ate(() => readFileSync(arq, 'utf8').includes('Às 11'), 'foi para a pasta'); assert(await txt() === 'Às 11', 'agente manteve');
  // a pasta vira outro agente
  await t.roda('projeto_abrir'); await preenche({ pasta }); await ok(); await ate(async () => (await f('listar')).some(d => d.nome === 'Loja 2'), 'criou outro'); await page.locator('.casa tr', { hasText: 'Horário' }).waitFor(); await shot('aberto');
}, { allowErrors: ['400'] }); } finally { rmSync(raiz, { recursive: true, force: true }); }
