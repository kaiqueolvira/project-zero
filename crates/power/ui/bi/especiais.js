// Visuais com interação própria: Gantt, árvore de decomposição e principais influenciadores.
import * as so from '/shared/so.js';
import { cmd, form, toast, $, $$ } from './pw.js';
import { E } from './estado.js';
import { umVisual, repinta, salvaV, clica, chaveJ } from './bi.js';

export const ESPECIAIS = { gantt: ligaGantt, arvore: ligaArvore, influenciadores: ligaInflu };
const falha = p => p.catch(e => toast(e.message, 'error')), estado = (k, v, ini) => (E[k] ??= {})[v.id] ??= ini;
/** O que cada visual manda a mais no pedido de cálculo. */
export const pedido = v => v.tipo === 'gantt' ? { abertas: [...estado('exp', v, new Set())], expandir: E.tudoG?.[v.id] !== false } : v.tipo === 'arvore' ? { arvore: caminho(v) } : v.tipo === 'influenciadores' ? estado('infl', v, {}) : {};
/** Grupos clicáveis respondem também a Enter e espaço. */
const botoes = (s, q, f) => { for (const g of $$(q, s)) { g.setAttribute('tabindex', '0'); const vai = e => { e.stopPropagation(); f(g, e); }; g.addEventListener('click', vai); g.addEventListener('keydown', e => { if (e.key === 'Enter' || e.key === ' ') { e.preventDefault(); vai(e); } }); } };

// ---------- Gantt ----------
function ligaGantt(v, d, s, no, corpo) {
  // o cabeçalho e os nomes ficam parados enquanto o resto rola
  const fixa = () => { const x = corpo.scrollLeft, y = corpo.scrollTop; for (const [q, t] of [['.gt-esq', `translate(${x} 0)`], ['.gt-cab', `translate(0 ${y})`], ['.gt-canto', `translate(${x} ${y})`]]) $(q, s)?.setAttribute('transform', t); }; corpo.onscroll = fixa; fixa();
  const campo = i => d.campos.slice(0, d.linhas[i].nivel + 1), se = E.selecao[v.id]; no.classList.toggle('tem-sel', !!se);
  for (const g of $$('.gt-l', s)) { const l = d.linhas[+g.dataset.i]; g.classList.toggle('on', !!se && se.filtro.valores.some(x => chaveJ(x) === chaveJ(l.chave.slice(0, x.length)))); g.addEventListener('click', e => { e.stopPropagation(); clica(v, campo(+g.dataset.i), l.chave, e.ctrlKey); }); }
  botoes(s, '.gt-ab', g => { const ex = estado('exp', v, new Set()), k = g.dataset.k; if (!ex.delete(k)) ex.add(k); repinta(v); });
  s.addEventListener('click', () => { if (E.selecao[v.id]) clica(v, E.selecao[v.id].filtro.campos, E.selecao[v.id].filtro.valores[0]); });
}

// ---------- árvore de decomposição ----------
const caminho = v => E.arv?.[v.id] ?? v.arvore ?? [];
/** Na leitura o caminho vale só para quem está vendo; na edição ele fica gravado no visual. */
const segue = (v, l) => { (E.arv ??= {})[v.id] = l; return falha(E.leitura ? repinta(v) : salvaV({ id: v.id, arvore: l })); };
const filtraArv = (v, d, l) => { const cs = [], ks = []; l.forEach((n, i) => { const x = d.niveis[i]; if (x && 'valor' in n) { cs.push(x.campo); ks.push(n.valor); } }); if (E.selecao[v.id]) delete E.selecao[v.id]; if (cs.length) clica(v, cs, ks); else repinta(v); };
const itemDe = (d, n, i) => n < 0 ? null : d.niveis[n].itens[i];
/** Abre o item: marca o caminho até ele e corta o que vinha depois. */
async function abre(v, d, n, i) {
  const base = structuredClone(caminho(v)).slice(0, n + 1), it = itemDe(d, n, i); if (it) { base[n].valor = it.chave; if (it.chave === null) base[n].vazio = true; }
  if (d.niveis.slice(n + 1).some(x => x.preso)) throw new Error('Há um nível bloqueado depois deste. Desbloqueie antes de trocar.');
  const usados = d.niveis.slice(0, n + 1).map(x => chaveJ(x.campo)), livres = [...d.livres, ...d.niveis.slice(n + 1).map(x => ({ campo: x.campo, nome: x.nome }))].filter(x => !usados.includes(chaveJ(x.campo)));
  const ia = v.formato?.arv_ia !== false, r = await form({ titulo: `Abrir ${it?.nome ?? d.nome}`, campos: [{ nome: 'por', rotulo: 'Dividir por', tipo: 'opcao', opcoes: [...(ia ? [{ value: 'maior', label: 'Maior valor' }, { value: 'menor', label: 'Menor valor' }] : []), ...livres.map(x => ({ value: chaveJ(x.campo), label: x.nome }))], ajuda: ia ? 'Maior e menor valor escolhem o campo que mais se destaca' : null }], ok: 'Abrir' });
  if (!r) return; await segue(v, [...base, ['maior', 'menor'].includes(r.por) ? { modo: r.por } : { campo: JSON.parse(r.por) }]);
}
function ligaArvore(v, d, s) {
  const no = g => [+g.dataset.n, +g.dataset.i];
  botoes(s, '.arv-mais', g => falha(abre(v, d, ...no(g))));
  botoes(s, '.arv-n', g => { const [n, i] = no(g); if (n < 0) { if (E.selecao[v.id]) { delete E.selecao[v.id]; so.refresh(); } return falha(segue(v, caminho(v).map(({ valor, vazio, ...x }) => x).slice(0, 1))); } const it = itemDe(d, n, i), l = structuredClone(caminho(v)), igual = d.niveis[n].sel === i; if (igual) { delete l[n].valor; delete l[n].vazio; } else { l[n].valor = it.chave; if (it.chave === null) l[n].vazio = true; else delete l[n].vazio; } for (const x of l.slice(n + 1)) { delete x.valor; delete x.vazio; } return falha(segue(v, l).then(() => filtraArv(v, d, l.slice(0, n + 1)))); });
  botoes(s, '.arv-x', g => { const n = +g.dataset.n; if (d.niveis.slice(n).some(x => x.preso)) return toast('Há um nível bloqueado depois deste', 'error'); const l = structuredClone(caminho(v)).slice(0, n); return falha(segue(v, l)); });
  botoes(s, '.arv-r', g => { const l = structuredClone(caminho(v)); l[+g.dataset.n].de = +g.dataset.de; falha(segue(v, l)); });
}
const arv = () => umVisual()?.tipo === 'arvore', niveisA = () => caminho(umVisual());
cmd('arv_abrir', 'Dividir o último nível', 'branch', () => { const v = umVisual(), d = E.dados[v.id], n = d.niveis.length - 1, i = n < 0 ? 0 : d.niveis[n].sel ?? 0; if (!d.livres.length) throw new Error('Todos os campos já foram usados'); return abre(v, d, n, i); }, { enabled: () => arv() && !!E.dados[umVisual().id]?.niveis });
cmd('arv_preso', 'Bloquear níveis', 'lock_closed', async () => { const v = umVisual(), l = structuredClone(niveisA()), d = E.dados[v.id], r = await form({ titulo: 'Bloquear níveis', campos: d.niveis.map((n, i) => ({ nome: 'n' + i, rotulo: n.nome, tipo: 'check', valor: n.preso })) }); if (!r) return; d.niveis.forEach((_, i) => { if (r['n' + i]) l[i].preso = true; else delete l[i].preso; }); await segue(v, l); }, { enabled: () => arv() && !E.leitura && !!E.dados[umVisual().id]?.niveis?.length });
cmd('arv_limpar', 'Recolher a árvore', 'arrow_collapse_all', () => { const l = niveisA(), n = l.findLastIndex(x => x.preso); return segue(umVisual(), l.slice(0, n + 1)); }, { enabled: () => arv() && niveisA().length > 0 });

// ---------- principais influenciadores ----------
function ligaInflu(v, d, s) {
  const st = estado('infl', v, {}), vai = x => { Object.assign(st, x); repinta(v); };
  botoes(s, '.inf-aba', g => vai({ aba: g.dataset.aba, item: 0, de: 0 })); botoes(s, '.inf-i', g => vai({ item: +g.dataset.i })); botoes(s, '.inf-s', g => vai({ item: +g.dataset.i })); botoes(s, '.inf-r', g => vai({ de: +g.dataset.de, item: +g.dataset.de })); botoes(s, '.inf-so', () => vai({ so_influentes: !st.so_influentes })); botoes(s, '.inf-alvo', () => falha(alvo(v, d)));
}
async function alvo(v, d) {
  const r = await form({ titulo: `O que analisar em ${d.nome}`, campos: [d.numerico ? { nome: 'dir', rotulo: 'Resultado', tipo: 'opcao', valor: d.direcao, opcoes: [{ value: 'aumentar', label: 'Aumentar' }, { value: 'diminuir', label: 'Diminuir' }] } : { nome: 'alvo', rotulo: 'Resultado', tipo: 'opcao', valor: chaveJ(d.alvo), opcoes: d.opcoes.map(([x, l]) => ({ value: chaveJ(x), label: l })) }] }); if (!r) return;
  Object.assign(estado('infl', v, {}), { item: 0, de: 0 }); await salvaV({ id: v.id, formato: { ...v.formato, ...(r.dir ? { inf_direcao: r.dir } : { inf_alvo: JSON.parse(r.alvo) }) } });
}
cmd('inf_alvo', 'Escolher resultado', 'target', () => { const v = umVisual(); return alvo(v, E.dados[v.id]); }, { enabled: () => umVisual()?.tipo === 'influenciadores' && !!E.dados[umVisual().id]?.fatores });
