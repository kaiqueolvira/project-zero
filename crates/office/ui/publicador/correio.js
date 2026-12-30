// Enviar a publicação por e-mail, no corpo ou como anexo, para uma pessoa ou para a lista da mala direta.
import { call, dialog, cmds, drop, baixar } from '/publicador/_c/comum.js';
import { fechaEd } from '/publicador/_c/cena.js';
import { camposEmail, avisaEmail } from '/publicador/_c/correio.js';
const TIPOS = [['pagina', 'Página atual no corpo da mensagem', 'mail'], ['publicacao', 'Publicação inteira no corpo da mensagem', 'mail_multiple'], ['publi', 'Publicação como anexo', 'mail_attach'], ['pdf', 'PDF como anexo', 'document_pdf'], ['xps', 'XPS como anexo', 'document']];
const op = v => v.map(([value, label]) => ({ value, label }));
export const registraCorreio = X => {
  cmds([
    ...TIPOS.map(([k, r, i]) => ['email-' + k, r, i, async () => {
      fechaEd(); const pagina = X.pagina(), v = await dialog({ title: r, ok: 'Abrir rascunho', fields: camposEmail({ assunto: X.arq.st.titulo }) }); if (!v) return;
      return avisaEmail(await call('enviar_email', { modelo: X.modeloSai(), tipo: k, pagina, ...v, abrir: true }));
    }, { enabled: () => !!X.D(), ...(k === 'publi' ? { key: 'alt+s' } : {}) }]),
    ['mala-emails', 'Enviar por e-mail', 'mail_multiple', async () => {
      fechaEd(); const c = X.D().mala.cols, pagina = X.pagina(); const v = await dialog({ title: 'Mala direta por e-mail', ok: 'Continuar', fields: [{ name: 'coluna', label: 'Para (coluna)', options: c, value: c.find(x => /mail/i.test(x)) ?? c[0] }, ...camposEmail({ assunto: X.arq.st.titulo }, ['para', 'cc']), { name: 'tipo', label: 'Formato', options: op(TIPOS) }, { name: 'entrega', label: 'Entrega', options: op([['abrir', 'Abrir os rascunhos no programa de e-mail (até 20)'], ['zip', 'Guardar todos num .zip']]) }] }); if (!v) return;
      const { entrega, ...a } = v, r = await call('enviar_email', { modelo: X.modeloSai(), pagina, ...a, abrir: entrega === 'abrir' });
      if (entrega === 'zip') return baixar(X.arq.st.titulo + ' - e-mails', r.dados, 'zip'); return avisaEmail(r);
    }, X.comMala],
  ]);
  drop('email', 'Enviar por e-mail', 'mail', TIPOS.map(x => 'email-' + x[0]));
};
