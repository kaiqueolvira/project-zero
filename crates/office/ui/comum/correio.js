// Envio por e-mail: monta o rascunho e abre no programa de e-mail da pessoa, que confere e envia.
import { call, toast } from './comum.js';
const rot = { para: 'Para', cc: 'Cc', assunto: 'Assunto', corpo: 'Mensagem' };
/** Campos da caixa de envio. */
export const camposEmail = (v = {}, sem = []) => Object.entries(rot).filter(([k]) => !sem.includes(k)).map(([name, label]) => ({ name, label, value: v[name] ?? '', ...(name === 'corpo' ? { type: 'textarea' } : name === 'para' ? { placeholder: 'ana@exemplo.com; rui@exemplo.com' } : {}) }));
/** Conta o que aconteceu com o rascunho. */
export const avisaEmail = r => { const n = r.mensagens ?? 1, s = r.sem_endereco ? `; ${r.sem_endereco} registro(s) sem e-mail` : ''; toast((r.aberto ? (n > 1 ? `${n} rascunhos abertos` : 'Rascunho aberto') + ' no programa de e-mail. Confira e envie' : (n > 1 ? `${n} rascunhos prontos em ` : 'Rascunho pronto em ') + r.caminho) + s); return r; };
/** Rascunho com anexos [{nome, dados}]. */
export const rascunho = async (a, anexos = []) => avisaEmail(await call('email_rascunho', { ...a, anexos, abrir: true }));
