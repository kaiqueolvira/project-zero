// Mandar por e-mail pela Agenda: monta a mensagem e abre a janela dela para revisar e enviar.
import * as C from './comum.js';
/** `m`: { assunto, html, anexos: [{ nome, base64 }], para }. Devolve o id do rascunho. */
export const preparar = async m => { const r = await C.call('email_preparar', m); await C.novaJanela({ app: 'agenda', hash: 'email=' + r.id, largura: 900, altura: 700 }); C.toast('Mensagem pronta na Agenda. Confira e envie por lá.'); return r.id; };
/** Anexo do app em base64, juntando as partes. */
export const anexoB64 = async id => { let s = '', n = 0, r; do { r = await C.call('anexo_ler', { id, inicio: n }); s += r.base64; n += C.deB64(r.base64).length; } while (r.total != null && n < r.total); return s; };
