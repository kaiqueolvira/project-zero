// Modelo de atendimento conversado de ponta a ponta. Análise e avaliação ficam em agentes-uso e agentes-avaliacao.
import { parte, assert } from '../comum.mjs';
import { base } from './agentes-base.mjs';
await parte('agentes', 'conversa', async t => {
  const { page, cmd, aba, ok, preenche, menu, ate, shot } = t, { f, cv, diz } = base(t), N = 'Loja';
  await cmd('novo_modelo'); await preenche({ modelo: { value: 'atendimento' }, nome: N }); await ok(); await page.locator('.lado').waitFor();
  await cmd('testar'); await cv.getByText('Olá! Sou Loja').waitFor(); await cv.getByRole('button', { name: 'Quero trocar um produto' }).click(); await cv.getByText('Qual o motivo da troca?').waitFor(); await cv.getByRole('button', { name: 'Tamanho' }).click(); await cv.getByText('Em que dia você comprou?').waitFor(); await diz('não lembro', 'Não entendi'); await diz('que horas abre', 'Em que dia você comprou?'); assert(await cv.getByText('das 8h às 18h').count(), 'mudou de assunto e voltou'); await diz('05/01/2020', 'O prazo de 30 dias já passou para o motivo tamanho.'); await shot('teste');
  await page.locator('.rastro button', { hasText: 'Prazo' }).click(); await page.locator('.cartao.foco', { hasText: 'Prazo' }).waitFor(); await aba('Conversa'); await cmd('teste_rastro'); assert(!await page.locator('.rastro').count(), 'escondeu o rastro'); await cmd('teste_rastro');
  await cmd('teste_novo'); await ate(async () => await cv.locator('.bal').count() === 1, 'recomeçou'); await diz('blá blé bli', 'Não entendi'); await diz('quero trocar um produto com defeito que comprei hoje', 'Pode trocar!');
  // usar de verdade: nota no fim, e passar para pessoa vira aviso no Fluxos
  await cmd('conversar'); await page.locator('.uso').waitFor(); await diz('xyzw', 'Não entendi'); await diz('tchau', 'nota'); await shot('uso'); await cv.getByRole('button', { name: '4', exact: true }).click(); await cv.getByText('Conversa encerrada').waitFor(); assert(await cv.locator('[name=fala]').isDisabled(), 'campo desligado no fim'); await cmd('teste_novo'); await diz('quero falar com uma pessoa'); await cv.getByText('Conversa passada para uma pessoa').waitFor(); await cmd('sair'); await page.locator('.lado').waitFor();
  const api = (a, c, x = {}) => page.evaluate(([a, c, x]) => fetch(`/api/${a}/${c}`, { method: 'POST', headers: { 'X-SO-Token': window.SO.token }, body: JSON.stringify(x) }).then(r => r.json()), [a, c, x]); assert((await api('fluxos', 'notificacoes')).some(n => /falar com uma pessoa/.test(n.titulo + n.texto)), 'aviso criado');
  await cmd('ver_agentes').catch(() => {}); await t.roda('ver_agentes'); await menu(`[data-doc="${N}"]`, 'doc_conversar'); await cv.getByText('Olá! Sou Loja').waitFor();
});
