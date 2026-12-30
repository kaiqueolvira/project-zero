// Notas: estado da tela, gravação do texto e navegação entre páginas.
import * as C from './comum.js'; import * as rico from './rico.js';
const { el, call, tentar, toast, register } = C;
export const PADRAO = { fonte: '', tam: 15, cor_texto: '', moldura: true, ortografia: true, autocorrigir: true, autoformatar: true, maiuscula: true, opcoes_colar: true, origem_colar: true, contas: true, conta: '', tecla_abrir: false, colchetes: true, sugestoes: true, ler_imagens: true, ler_mao: true, tinta_junto: true, rabiscar: true, segurar: true, toques: true, pressao: true, trocar_auto: true, aproximar: false, suavizar: true, bateria: false, resumo_tom: false, trancar_min: 10, trancar_sair: false, liberar_mcp: false, lig_criar: true, lig_trecho: true, folhas_separadas: false, impressao_fundo: false, unidade: 'cm', lado: 'esquerda', barra_tarefas: false, letra_antiga: false, grade: true, copia: true, copia_horas: 24, copia_quantas: 7, copia_pasta: '', email_copia: '', email_anexos: true, email_assina: false, email_texto: '', entrada_pasta: '', abas: 'vertical', arvore_toda: false, so_blocos: false, so_paginas: false, larg_paginas: 240, idioma: 'pt-BR' };
export const S = { arv: { blocos: [], grupos: [], secoes: [], paginas: [], lixeira: [], lixeira_secoes: [], marcas: [], modelos: [], adesivas: [], prontos: [] }, bloco: null, secao: null, pag: null, modo: 'sel', zoom: 1, cxs: new Set(), marcadas: new Set(), cfg: { ...PADRAO }, tela: null, svg: null, visitas: [], onde: -1, painel: null };
export const de = (t, i) => S.arv[t]?.find(x => x.id === i);
export const lerCfg = async () => { await C.lerPrefs(); S.cfg = { ...PADRAO, ...(C.prefs.cfg ?? {}) }; };
export const cfg = async m => { S.cfg = { ...S.cfg, ...m }; const g = Object.fromEntries(Object.entries(S.cfg).filter(([k, v]) => JSON.stringify(v) !== JSON.stringify(PADRAO[k]))); await C.gravarPrefs({ cfg: g }); aplicarCfg(); if ('tecla_abrir' in m) await call('tecla_acertar'); if (m.entrada_pasta) await call('entrada_tique'); /* o que já está na pasta não conta como novo */ };
export const aplicarCfg = () => { const b = document.body; for (const k of ['moldura', 'bateria', 'letra_antiga', 'barra_tarefas', 'arvore_toda', 'so_blocos', 'so_paginas']) b.classList.toggle('c-' + k, !!S.cfg[k]); b.classList.toggle('c-direita', S.cfg.lado === 'direita'); b.classList.toggle('c-horizontal', S.cfg.abas === 'horizontal'); const r = document.documentElement.style; r.setProperty('--larg-pag', S.cfg.larg_paginas + 'px'); const set = (k, v) => v ? r.setProperty(k, v) : r.removeProperty(k); set('--nfonte', S.cfg.fonte ? JSON.stringify(S.cfg.fonte) : ''); set('--ntam', S.cfg.tam + 'px'); set('--ncor', S.cfg.cor_texto); };
export const R = (id, label, icon, run, o = {}) => register({ id, label, icon, run, ...o });
export const temPag = () => !!S.pag, temSec = () => !!S.secao && !de('secoes', S.secao)?.trancada;
export const P = (id, l, i, r, o = {}) => R(id, l, i, r, { enabled: temPag, ...o });
export const nomeP = p => p?.titulo?.trim() || p?.previa || 'Página sem título';
/** Blocos abertos da conta escolhida; sem escolha, os de todas. */
export const abertos = () => { const l = S.arv.blocos.filter(b => !b.fechado), k = S.cfg.conta, m = k && de('contas', k) ? l.filter(b => b.conta === k) : l; return m.length ? m : l; };
export const pgs = (s = S.secao) => S.arv.paginas.filter(p => p.secao === s);
/** Uma unidade de medida só: centímetros ou polegadas. */
export const un = { mm: v => S.cfg.unidade === 'pol' ? v * 25.4 : v * 10, de: mm => Math.round((S.cfg.unidade === 'pol' ? mm / 25.4 : mm / 10) * 100) / 100, nome: () => S.cfg.unidade === 'pol' ? 'pol' : 'cm' };
export const inerte = h => { const t = el('template'); t.innerHTML = h; return t; };

// ---- gravação do texto
const salvos = new Map(); export const pendentes = salvos;
/** O que está na tela sem os enfeites que não fazem parte da nota. */
export const htmlDe = e => { const c = e.cloneNode(true); c.querySelectorAll('.fantasma').forEach(x => x.remove()); for (const x of c.querySelectorAll('[data-oc]')) x.removeAttribute('data-oc'); return c.innerHTML; };
const gravarCx = async i => { const b = salvos.get(i); if (!b) return; salvos.delete(i); const html = htmlDe(b.e); const r = await call('caixa_gravar', { pagina: b.p, id: i, html }); const c = S.pag?.id === b.p && S.pag.caixas.find(x => x.id === i); if (c) c.html = r.html; };
export const gravarTudo = async () => { for (const i of [...salvos.keys()]) await gravarCx(i); if (!salvos.size) S.app?.setStatus('Salvo'); };
const agendar = C.depois(() => tentar(gravarTudo), 250), agendarLento = C.depois(() => tentar(gravarTudo), 1500);
/** Marca a caixa para gravar. Aceita qualquer pedaço do texto: grava-se sempre o editor inteiro. */
export const sujo = e => { e = e?.closest?.('.rico') ?? e; const c = e?.closest?.('.cx'); if (!c?.dataset.id || !S.pag) return; salvos.set(c.dataset.id, { e, p: S.pag.id }); S.app?.setStatus('Salvando…'); (S.cfg.bateria ? agendarLento : agendar)(); e.dispatchEvent(new CustomEvent('mexeu', { bubbles: true })); };
export const firmar = async () => { salvarTit.ja(); await titIndo; await gravarTudo(); };
let titIndo = null; export const salvarTit = C.depois((id, titulo) => { titIndo = tentar(() => call('pagina_editar', { id, titulo })); return titIndo; }, 300);
addEventListener('beforeunload', () => { for (const [i, b] of salvos) fetch('/api/notas/caixa_gravar', { method: 'POST', keepalive: true, headers: { 'X-SO-Token': SO.token }, body: JSON.stringify({ pagina: b.p, id: i, html: htmlDe(b.e) }) }); if (S.cfg.trancar_sair) fetch('/api/notas/secao_trancar', { method: 'POST', keepalive: true, headers: { 'X-SO-Token': SO.token }, body: '{}' }); });

// ---- carregar e abrir
const desenhistas = []; export const aoDesenhar = f => desenhistas.push(f);
export const desenhar = () => { desenhistas.forEach(f => f()); C.refresh(); };
export const lerArvore = async () => { S.arv = await call('arvore'); const ab = abertos(); if (!ab.some(b => b.id === S.bloco)) S.bloco = ab[0].id; if (de('secoes', S.secao)?.bloco !== S.bloco) S.secao = S.arv.secoes.find(s => s.bloco === S.bloco)?.id ?? null; for (const i of S.marcadas) if (!de('paginas', i)) S.marcadas.delete(i); };
export const carregar = async () => { await lerArvore(); const v = pgs(), alvo = S.pag && v.some(p => p.id === S.pag.id) ? S.pag.id : (v.find(p => p.id === S.ultimaDe?.[S.secao]) ?? v[0])?.id; S.pag = alvo ? await call('pagina_ler', { id: alvo }) : null; for (const i of S.cxs) if (!S.pag?.caixas.some(c => c.id === i)) S.cxs.delete(i); desenhar(); };
const lembrar = id => { (S.ultimaDe ??= {})[S.secao] = id; if (S.visitas[S.onde] === id) return; S.visitas = [...S.visitas.slice(0, S.onde + 1), id].slice(-60); S.onde = S.visitas.length - 1; };
export const abrir = async (id, { visita = true, caixa, bloco: par, busca } = {}) => {
  await firmar(); const de0 = S.secao, p = de('paginas', id) ?? (await lerArvore(), de('paginas', id)); if (!p) throw new Error('a página não existe mais, ou está numa seção trancada');
  S.secao = p.secao; S.bloco = de('secoes', S.secao).bloco; await trancarSaida(de0); S.pag = await call('pagina_ler', { id }); S.cxs.clear(); if (visita) lembrar(id); else (S.ultimaDe ??= {})[S.secao] = id; rico.esquecer(); S.leu?.(id); desenhar(); S.vivos?.();
  if (caixa || par) { const a = par ? S.tela?.querySelector(`[data-id="${CSS.escape(par)}"]`) : S.tela?.querySelector(`.cx[data-id="${CSS.escape(caixa)}"]`); a?.scrollIntoView({ block: 'center' }); if (a) { a.classList.add('piscar'); setTimeout(() => a.classList.remove('piscar'), 1600); } }
  if (busca) { const { marcarBusca } = await import('./arquivo.js'); marcarBusca(busca); }
};
/** Ao sair de uma seção com senha, tranca se a pessoa pediu. */
export const trancarSaida = async de0 => { if (de0 && de0 !== S.secao && S.cfg.trancar_sair && de('secoes', de0)?.protegida && !de('secoes', de0).trancada) { await call('secao_trancar', { id: de0 }); await lerArvore(); } };
export const irLink = h => { const q = new URLSearchParams(h.replace(/^#/, '')); if (q.get('p')) return C.run('abrir_pagina', { id: q.get('p'), par: q.get('b') }); if (q.get('s')) return C.run('abrir_secao', q.get('s')); if (q.get('l')) return C.run('abrir_bloco', q.get('l')); };
export const pedirSenha = async (titulo, campos, ok = 'OK') => { const f = Object.entries(campos).map(([k, l]) => [k, el('input', { class: 'input', type: 'password', 'aria-label': l, autocomplete: 'off' }), l]); const r = await C.dialog({ title: titulo, ok, body: el('div', {}, ...f.map(([, i, l]) => el('label', { class: 'field' }, l, i))) }); return r && Object.fromEntries(f.map(([k, i]) => [k, i.value])); };
export const aviso = (t, tipo) => toast(t, tipo);
// ---- painel do lado direito
export const det = el('aside', { class: 'det', hidden: true, 'aria-label': 'Painel' }); let fazPainel = null;
export const fecharPainel = () => { det.hidden = true; fazPainel = null; S.painel = null; S.app && C.refresh(); };
/** Abre um painel; `faz()` devolve os nós e roda de novo quando os dados mudam. */
export const abrirPainel = async (id, titulo, faz) => { S.painel = id; fazPainel = async () => { const k = [await faz()].flat(Infinity).filter(Boolean); if (S.painel === id) C.repor(det, el('div', { class: 'linha tit' }, el('h2', { style: 'flex:1' }, titulo), C.soIcone('fechar_painel', undefined, { icone: 'dismiss' })), ...k); }; det.hidden = false; await fazPainel(); C.refresh(); };
export const refazerPainel = () => fazPainel?.();
R('fechar_painel', 'Fechar painel', 'dismiss', fecharPainel, { enabled: () => !det.hidden });
