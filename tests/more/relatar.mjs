// Enviar comentários: a pessoa vê o que vai junto; sai como mensagem na Agenda ou arquivo, nunca pela rede.
import { assert, espera, igual } from './util.mjs';
const cria = { midia: async m => { const n = 8000, b = Buffer.alloc(44 + n * 2); b.write('RIFF', 0); b.writeUInt32LE(36 + n * 2, 4); b.write('WAVEfmt ', 8); b.writeUInt32LE(16, 16); b.writeUInt16LE(1, 20); b.writeUInt16LE(1, 22); b.writeUInt32LE(8000, 24); b.writeUInt32LE(16000, 28); b.writeUInt16LE(2, 32); b.writeUInt16LE(16, 34); b.write('data', 36); b.writeUInt32LE(n * 2, 40); await m.tool('midia_adicionar', { nome: 'aula.wav', base64: b.toString('base64') }); } };
const parte = app => async x => {
  const { page, dlg, vai, baixa, mcp } = x, d = page.locator('dialog[open]'); await cria[app]?.(mcp); await page.waitForFunction(() => window.__so?.pronto);
  await vai('relatar'); await d.getByText('Nada é enviado sozinho').waitFor(); await d.locator('summary').click(); const tec = await d.locator('pre').innerText(); assert(tec.includes('Sistema: Windows') && tec.includes('Tela:'), tec); await x.shot('relatar');
  const a = await baixa(() => dlg({ tipo: 'Problema', texto: 'O botão <b>some</b>', como: 'arquivo' })); const t = String(a.t); assert(t.includes('Problema:') && t.includes('O botão <b>some</b>') && t.includes('Sistema: Windows'), t);
  await vai('relatar'); await dlg({ tipo: 'Ideia', texto: 'Mais <i>cores</i>\nsempre', tec: false, como: 'email', para: 'ajuda@exemplo.com' }); await x.toast('Mensagem pronta na Agenda');
  const ag = x.mcpDe('agenda'); const l = await ag.tool('emails', { pasta: 'rascunhos' }), m = await ag.tool('email_ler', { id: (l.emails ?? l)[0].id }); igual([m.para.map(p => p.email ?? p).join(), m.assunto.startsWith('Ideia:')], ['ajuda@exemplo.com', true], 'rascunho'); assert(m.html.includes('&lt;i&gt;cores') && !m.html.includes('Sistema:'), m.html);
};
export default Object.fromEntries(['quadro', 'estudio', 'midia'].map(a => [a, parte(a)]));
