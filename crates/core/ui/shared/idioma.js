// Interface em outro idioma. O texto nasce em português e é trocado ao entrar na tela; o que a pessoa escreveu nunca muda.
// Dicionário: /shared/idiomas/<app>.<idioma>.json = { "texto": "tradução", "Apagar § itens?": "Delete § items?" } (§ = pedaço variável).
export const IDIOMAS = { pt: 'Português', en: 'English' };
/** Apps que já têm dicionário. Só neles a escolha aparece. */
export const TEM = { agenda: ['en'] };
let D = null; const P = new Map(), dados = new Set(), feitos = new WeakMap();
const FORA = 'textarea,script,style,iframe,[contenteditable]:not([contenteditable=false]),[data-dado],.corpo,.ProseMirror';
// Aqui só há texto do programa, mesmo que alguém tenha um evento com o mesmo nome.
const PROGRAMA = '.tab,.group>small,.titlebar,dialog h2,.actions';
// Botão de comando também desenha linha com texto da pessoa: só o rótulo do próprio comando é do programa.
const rotulo = (e, s) => { const b = e.closest('[data-cmd]'); return !!b && window.__so?.cmds.get(b.dataset.cmd)?.label === s.trim(); };
const esc = s => s.replace(/[.*+?^${}()|[\]\\]/g, '\\$&');
const TROCA = /§/g, inicio = s => s.trimStart().slice(0, 3).toLowerCase();
const monta = d => {
  D = d; P.clear();
  for (const [k, v] of Object.entries(d)) {
    // "Evento criado: " e " de 3" são pedaços emendados pelo programa: valem como frase com um resto variável.
    const solto = !k.includes('§') && /(: | “|\s\()$/.test(k), a = solto ? k + '§' : k, b = solto ? v + '§' : v; if (!a.includes('§')) continue;
    const p = { r: new RegExp('^' + a.split('§').map(esc).join('([\\s\\S]*?)') + '$'), v: b, n: a.replace(TROCA, '').length, fraco: a.replace(/[^\p{L}]/gu, '').length < 5 && !a.includes(': ') }, c = a.startsWith('§') || a.indexOf('§') < 3 + (a.length - a.trimStart().length) ? '' : inicio(a); (P.get(c) ?? P.set(c, []).get(c)).push(p);
  }
  for (const l of P.values()) l.sort((x, y) => y.n - x.n);
};
/** Tradução de um texto do programa, ou o próprio texto. */
export const t = (s, programa = false, fundo = 0) => {
  if (!D || typeof s !== 'string') return s; const c = s.trim(); if (c.length < 2 || !/\p{L}{2}/u.test(c) || !programa && dados.has(c)) return s;
  const v = D[s] ?? (D[c] != null ? s.replace(c, () => D[c]) : null); if (v != null) return v;
  const [, a, m, z] = /^(\s*)([\s\S]*?)(\s*)$/.exec(s); if (fundo > 3 || m.length > 600) return s;
  for (const p of [...(P.get(inicio(m)) ?? []), ...(P.get('') ?? [])]) { if (p.n < 3) continue; const x = p.r.exec(m); if (!x) continue; const q = x.slice(1).map(y => t(y, false, fundo + 1));
    // "§ de §" casa com quase tudo: só vale entre números, datas e textos que também são do programa.
    if (p.fraco && x.slice(1).some((y, i) => q[i] === y && /\p{L}{3}/u.test(y) && !/\d/.test(y))) continue; let i = 0; return a + p.v.replace(TROCA, () => q[i++]) + z; }
  // Frases e listas juntadas com ". ", " · " ou ", ": cada pedaço por si, se algum tiver tradução.
  for (const sep of [' · ', '\n', '. ', ', ']) if (m.includes(sep)) { const q = m.split(sep), w = q.map((y, i) => { const f = sep === '. ' && i < q.length - 1 ? t(y + '.', false, fundo + 1) : t(y, false, fundo + 1); return sep === '. ' && i < q.length - 1 ? (f === y + '.' ? t(y, false, fundo + 1) : f.replace(/\.$/, '')) : f; }); if (w.some((y, i) => y !== q[i])) return a + w.join(sep) + z; }
  return s;
};
const ATR = ['title', 'aria-label', 'placeholder', 'alt', 'data-dica', 'label'];
const doTexto = n => { const e = n.parentElement; if (!e || feitos.get(n) === n.data || e.closest(FORA)) return; if (e.tagName === 'OPTION' && !e.hasAttribute('value')) e.setAttribute('value', e.text); const v = t(n.data, !!e.closest(PROGRAMA) || rotulo(e, n.data)); if (v !== n.data) { feitos.set(n, v); n.data = v; } };
const doElem = e => { if (e.closest('script,style,iframe')) return; for (const k of ATR) { const s = e.getAttribute(k); if (s == null) continue; const g = feitos.get(e) ?? feitos.set(e, {}).get(e); if (g[k] === s) continue; const v = t(s, e.matches(PROGRAMA) || rotulo(e, s)); if (v !== s) { g[k] = v; e.setAttribute(k, v); } } };
const varre = r => { if (r.nodeType === 3) return doTexto(r); if (r.nodeType !== 1) return; doElem(r); const w = document.createTreeWalker(r, 5); for (let n; (n = w.nextNode());) n.nodeType === 3 ? doTexto(n) : doElem(n); };
/** O que veio do disco é da pessoa: fica como ela escreveu. Pastas e calendários de fábrica são do programa. */
export const dela = v => { if (!D) return v; const anda = (x, k) => { if (typeof x === 'string') { if (x.length > 1 && x.length < 400 && !DELE.has(k)) dados.add(x.trim()); } else if (Array.isArray(x)) x.forEach(y => anda(y, k)); else if (x && typeof x === 'object') for (const [q, y] of Object.entries(x)) { if (q === 'nome' && y && FABRICA[x.id] === y) continue; anda(y, q); } }; anda(v, ''); return v; };
// Nomes com que o app nasce. Se a pessoa renomear, passa a ser dela.
const FABRICA = { entrada: 'Caixa de Entrada', rascunhos: 'Rascunhos', enviados: 'Itens Enviados', arquivo: 'Arquivo Morto', lixo: 'Lixo Eletrônico', excluidos: 'Itens Excluídos', adiados: 'Adiados', 'p-novas': 'Não lidas', 'p-sinal': 'Para acompanhar', e1: 'Arquivar lida', e2: 'Feito', e3: 'Responder e excluir', e4: 'Criar tarefa', e5: 'Criar evento', compacta: 'Compacta', simples: 'Uma linha', previa: 'Com prévia', publico: 'Público', geral: 'Geral', confidencial: 'Confidencial', restrito: 'Altamente confidencial', cal1: 'Calendário', aniversarios: 'Aniversários', c1: 'Importante', c2: 'Pessoal', c3: 'Trabalho' }, DELE = new Set(['error', 'aviso', 'avisos', 'label', 'rotulo']);
export const liga = async (app, idioma) => {
  if (!TEM[app]?.includes(idioma)) return false; const r = await fetch(`/shared/idiomas/${app}.${idioma}.json`); if (!r.ok) return false; monta(await r.json());
  // Toda resposta do Rust passa por aqui, venha de so.call ou da chamada própria do app.
  const busca = window.fetch.bind(window); window.fetch = async (u, ...a) => { const r = await busca(u, ...a); if (String(u).startsWith('/api/')) { const j = r.json.bind(r); r.json = async () => dela(await j()); } return r; };
  document.documentElement.lang = { en: 'en-US' }[idioma]; const L = document.documentElement.lang;
  // Datas escritas por extenso acompanham o idioma. Números não: campos numéricos são lidos com vírgula.
  for (const k of ['toLocaleDateString', 'toLocaleTimeString', 'toLocaleString']) { const o = Date.prototype[k]; Date.prototype[k] = function (l, ...a) { return o.call(this, l === 'pt-BR' ? L : l, ...a); }; }
  const F = Intl.DateTimeFormat; Intl.DateTimeFormat = new Proxy(F, { apply: (f, s, [l, ...a]) => f(l === 'pt-BR' ? L : l, ...a), construct: (f, [l, ...a]) => new f(l === 'pt-BR' ? L : l, ...a) });
  varre(document.documentElement); new MutationObserver(ms => { for (const m of ms) if (m.type === 'childList') m.addedNodes.forEach(varre); else if (m.type === 'characterData') doTexto(m.target); else doElem(m.target); }).observe(document.documentElement, { childList: true, subtree: true, characterData: true, attributes: true, attributeFilter: ATR }); return true;
};
