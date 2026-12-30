// Cartão de um endereço da internet (página, vídeo online, formulário, mapa): título, resumo e imagem guardados aqui. O endereço só é lido quando a pessoa pede; quem abre o cartão usa o navegador.
import * as so from '/shared/so.js'; import * as C from './comum.js';
const { dialog, toast, el } = so, { call } = C;
const VIDEO = /(^|\.)(youtube\.com|youtu\.be|vimeo\.com|dailymotion\.com|tiktok\.com|twitch\.tv|loom\.com|ted\.com)$/i;
export const casa = u => { try { return new URL(u).hostname.replace(/^www\./, ''); } catch { return ''; } };
export const ehVideo = u => VIDEO.test(casa(u));
/** Lê o endereço e devolve { url, titulo, descricao, site, imagem: anexo ou '', video }. Sem resposta do site, o cartão sai só com o endereço. */
export const ficha = async (url, titulo = '') => {
  const f = { url, titulo: titulo || casa(url), descricao: '', site: casa(url), imagem: '', video: ehVideo(url) };
  try { const r = await call('web_ficha', { url }); Object.assign(f, { titulo: titulo || r.titulo || f.titulo, descricao: (r.descricao ?? '').slice(0, 300), site: r.site || f.site }); if (r.imagem) f.imagem = (await call('web_imagem', { url: r.imagem }).catch(() => ({}))).id ?? ''; } catch (e) { toast('O site não respondeu; o cartão ficou só com o endereço. ' + e.message, 'error'); }
  return f;
};
export const abrirFora = u => { if (!/^https?:\/\//i.test(u)) throw new Error('endereço inválido'); el('a', { href: u, target: '_blank', rel: 'noopener noreferrer' }).click(); };
/** `por(ficha)` põe o cartão no documento aberto. */
export const ligar = (por, regra = {}) => C.register({ id: 'web_cartao', label: 'Cartão da internet', icon: 'link_square', ...regra, run: async () => {
  const r = await dialog({ title: 'Cartão da internet', ok: 'Pôr', body: el('p', { class: 'fg2' }, 'Serve para página, vídeo online, formulário, mapa ou documento. O app lê esse endereço uma vez para pegar o título e a imagem; um clique no cartão abre no navegador.'), fields: [{ name: 'url', label: 'Endereço', value: '', required: true, placeholder: 'https://' }, { name: 'titulo', label: 'Título (vazio usa o da página)', value: '' }] }); if (!r) return;
  let u = r.url.trim(); if (!/^\w+:/.test(u)) u = 'https://' + u; if (!/^https?:\/\/[^\s]+$/i.test(u)) throw new Error('o endereço precisa começar com https://'); toast('Lendo o endereço…'); await por(await ficha(u, r.titulo.trim()));
} });
