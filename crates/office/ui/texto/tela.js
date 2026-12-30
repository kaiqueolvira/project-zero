// Editor de desenho do Texto: a mesma mesa do Slides, aberta sobre o documento. Devolve os objetos ao fechar.
import { so, el, icon, call, cmds, grande, corpo, register } from '/texto/_c/comum.js';
import { C, inicia, quadro, mesa, pinta, encaixa, copia, historico, zeraHist, fechaEd, seleciona, edita } from '/texto/_c/cena.js';
import { G, reflete, barraZoom } from '/texto/_c/cena-cmds.js';
import { teclasApp } from '/texto/_c/cena-mais.js';
import '/texto/_c/cena-graf.js';

const pedido = window.parent !== window ? window.parent.__telaTexto : null; const P = pedido ?? { o: { objs: [], midia: {}, w: 400, h: 240 }, fim() {} };
const M = 40, larg = Math.max(480, (P.larg ?? 480) + 2 * M, P.o.w + 2 * M), alt = Math.max(360, P.o.h + 2 * M);
const anda = (o, dx, dy) => { for (const k of ['x', 'x1', 'x2']) if (typeof o[k] === 'number') o[k] += dx; for (const k of ['y', 'y1', 'y2']) if (typeof o[k] === 'number') o[k] += dy; o.meio?.forEach(p => { p[0] += dx; p[1] += dy; }); o.objs?.forEach(x => anda(x, dx, dy)); return o; };
let D = { objs: copia(P.o.objs).map(o => anda(o, M, M)), midia: copia(P.o.midia ?? {}), tema: P.tema, w: larg, h: alt, guias: [] }, n = 0;
C.artes = await call('artes');
inicia({
  doc: () => D, pag: () => ({ chave: 'd', objs: D.objs, w: D.w, h: D.h, guias: D.guias }), poeGuias: g => { D.guias = g; },
  pede: ids => call('desenhar', { objs: D.objs, tema: D.tema, pref: 'e' + (++n), marcas: !!C.marcas, ...(ids ? { ids } : {}) }),
  captura: () => JSON.stringify(D.objs), restaura: s => { D.objs = JSON.parse(s); }, mudou() {}, aoSel: reflete, vDe: () => undefined, aoApagar: () => false, aoColarPh: o => { delete o.ph; }, destinos: () => [], paginas: () => [{ chave: 'd', objs: D.objs, ir() {} }], vagoImagem: () => null, vagoDe: () => null, guardaVazio: true, bloqueado: () => false,
  menu: e => so.menu(e.clientX, e.clientY, C.sel.length ? ['recortar', 'copiar', 'colar', 'duplicar', '-', 'editar-texto', '-', 'agrupar', 'desagrupar', 'frente', 'tras', '-', 'link', 'alt', 'painel-formatar', 'excluir'] : ['colar', '-', 'grade', 'guias']),
});
cmds([
  ['tela-concluir', 'Concluir', 'checkmark', async () => { fechaEd(true); if (D.objs.some(o => o.tipo === 'tabela')) throw new Error('tabela não entra no desenho: use uma tabela do documento'); P.fim(D.objs.length ? await call('compor', { objs: D.objs, midia: D.midia }) : null); }, { key: 'ctrl+enter' }],
  ['tela-cancelar', 'Cancelar', 'dismiss', () => P.fim(undefined)],
]);
corpo.append(quadro);
const fim = { label: 'Desenho', items: [grande('tela-concluir'), grande('tela-cancelar')] };
const sh = so.shell({ title: 'Desenho', tabs: [
  { label: 'Página Inicial', groups: [fim, G.area(), G.fonte(), G.paragrafo(), G.desenho(), G.editar(), G.desf()] },
  { label: 'Inserir', groups: [fim, G.imagens(), G.ilustra(), G.texto()] },
  { label: 'Forma', groups: G.forma() }, { label: 'Imagem', groups: G.imagem() }, { label: 'Gráfico', groups: G.grafico() }, { label: 'Exibir', groups: [G.mostrar(), G.zoom()] },
], content: corpo, status: el('span', { class: 'status', style: 'flex:1;border:0;padding:0' }, el('span', {}, 'O desenho volta para o documento ao concluir.'), el('span', { class: 'fim' }, barraZoom())) });
teclasApp({}); zeraHist?.(); so.refresh(); sh.showTab(P.aba ?? 0); await pinta(); encaixa(); mesa.focus();
if (P.acao) await so.run(P.acao); else if (D.objs.length === 1) { seleciona([D.objs[0].id]); if (P.texto) edita(D.objs[0]); }
window.__tela = { C, get D() { return D; }, pinta, historico, pronto: true };
