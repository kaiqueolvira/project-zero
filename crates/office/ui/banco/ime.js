// Modo IME e modo de frase: o teclado de japonês, chinês ou coreano muda sozinho ao entrar no campo.
import { call } from '/banco/_c/comum.js';
export const MODOS = [['', 'Sem controle'], ['1', 'Ligado'], ['2', 'Desligado'], ['3', 'Desabilitado'], ['4', 'Hiragana'], ['5', 'Katakana'], ['6', 'Katakana de meia largura'], ['7', 'Alfanumérico de largura inteira'], ['8', 'Alfanumérico de meia largura'], ['9', 'Hangul de largura inteira'], ['10', 'Hangul']];
export const FRASES = [['', 'Nenhuma conversão'], ['0', 'Normal'], ['1', 'Plural'], ['2', 'Fala']];
/** Ao receber o foco: `c` é o campo ou controle com { ime, imeFrase }. */
export const aoFoco = (i, ...cs) => { const c = cs.find(x => x?.ime); if (!c) return; i.addEventListener('focus', () => { call('fora', { acao: 'ime', args: { modo: +c.ime, frase: c.imeFrase ? +c.imeFrase : 3 } }).catch(() => {}); }); };
