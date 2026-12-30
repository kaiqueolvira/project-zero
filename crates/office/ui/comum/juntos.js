// Junta em três vias as edições de duas janelas no mesmo arquivo de páginas (Slides e Publicador). Sem tela: só dados.
const J = JSON.stringify, igual = (a, b) => a === b || J(a) === J(b), obj = v => v && typeof v === 'object' && !Array.isArray(v), comId = v => Array.isArray(v) && v.length > 0 && v.every(x => obj(x) && typeof x.id === 'string'), DIVIDE = Symbol('choque');
/** Cópia que reaproveita os textos: a mídia em base64 não é duplicada. */
export const copiaM = v => Array.isArray(v) ? v.map(copiaM) : obj(v) ? Object.fromEntries(Object.entries(v).map(([k, x]) => [k, copiaM(x)])) : v;
/** Troca um identificador por outro onde ele é referência; o texto da pessoa (`t`, `nome`, `alt`) não é tocado. */
const troca = (v, de, pa) => Array.isArray(v) ? v.map(x => x === de ? pa : troca(x, de, pa)) : obj(v) ? Object.fromEntries(Object.entries(v).map(([k, x]) => [k, x === de && !['t', 'nome', 'alt', 'texto', 'autor'].includes(k) ? pa : troca(x, de, pa)])) : v;
const livre = (id, usados) => { const p = id.replace(/\d+$/, '') || 'n'; for (let i = 2; ; i++) if (!usados.has(p + i)) { usados.add(p + i); return p + i; } };
/** Números e seções que mudam sozinhos: na dúvida fica o desta janela. */
const MEU = new Set(['props', 'info', 'prefs', 'visao', 'zoom', 'exibir', 'secoes']);
const lista = (b, m, d, dentro) => {
  const mb = new Map(b.map(x => [x.id, x])), mm = new Map(m.map(x => [x.id, x])), usados = new Set([...b, ...m, ...d].map(x => x.id)); let dd = d;
  for (const x of d) if (!mb.has(x.id) && mm.has(x.id) && !igual(x, mm.get(x.id))) { const n = livre(x.id, usados); dd = troca(dd, x.id, n); dentro.trocas.push([x.id, n]); }
  const md = new Map(dd.map(x => [x.id, x])), sai = new Map();
  for (const id of new Set([...mm.keys(), ...md.keys(), ...mb.keys()])) { const B = mb.get(id), M = mm.get(id), D = md.get(id); if (M && D) { const r = tres(B, M, D, dentro); if (r === DIVIDE) return DIVIDE; sai.set(id, r); } else if (M || D) { const x = M ?? D; if (!B || !igual(x, B)) sai.set(id, x); /* apagado de um lado e intacto do outro: fica apagado */ } }
  const ord = v => v.map(x => x.id).filter(i => mb.has(i) && mm.has(i) && md.has(i)), meuMudou = !igual(ord(m), ord(b)), [pri, seg] = meuMudou ? [m, dd] : [dd, m], fila = pri.map(x => x.id).filter(i => sai.has(i));
  let ant = null; for (const x of seg) { if (!sai.has(x.id)) continue; if (!fila.includes(x.id)) fila.splice(ant === null ? 0 : fila.indexOf(ant) + 1, 0, x.id); ant = x.id; }
  return fila.map(i => sai.get(i));
};
const tres = (b, m, d, dentro, k) => {
  if (igual(m, d) || igual(d, b)) return m; if (igual(m, b)) return d; if (MEU.has(k)) return m;
  if (Array.isArray(m) && Array.isArray(d) && (comId(m) || !m.length) && (comId(d) || !d.length) && (!b?.length || comId(b))) return lista(b ?? [], m, d, dentro);
  if (Array.isArray(m) && Array.isArray(d) && Array.isArray(b) && m.length === b.length && d.length === b.length) { const r = m.map((x, i) => tres(b[i], x, d[i], dentro)); return r.includes(DIVIDE) ? DIVIDE : r; }
  if (obj(m) && obj(d)) { const r = {}; for (const q of new Set([...Object.keys(m), ...Object.keys(d)])) { const v = tres(b?.[q], m[q], d[q], dentro, q); if (v === DIVIDE) return DIVIDE; if (v !== undefined) r[q] = v; } return r; }
  return DIVIDE;
};
/** Une `meu` e `deles` a partir de `base`. `pags` é o nome da lista de páginas. Devolve null quando os dois mexeram na mesma coisa. */
export const junta3 = (base, meu, deles, pags) => {
  // As seções apontam para a página pelo número: aqui passam a apontar pelo id e voltam no fim.
  const poe = x => x.secoes?.length ? { ...x, secoes: x.secoes.map(s => ({ ...s, de: x[pags][s.de]?.id })) } : x; [base, meu, deles] = [base, meu, deles].map(poe);
  // A mesma chave de mídia nova com conteúdo diferente nos dois lados: a de fora ganha outra chave.
  const mb = base.midia ?? {}, mm = meu.midia ?? {}, md = deles.midia ?? {}, us = new Set([...Object.keys(mb), ...Object.keys(mm), ...Object.keys(md)]); for (const k of Object.keys(md)) if (k in mm && mm[k] !== md[k] && mb[k] !== md[k]) { const n = livre(k, us), { [k]: v, ...r } = md; deles = { ...troca({ ...deles, midia: {} }, 'm:' + k, 'm:' + n), midia: { ...r, [n]: v } }; }
  const midia = { ...(deles.midia ?? {}), ...(meu.midia ?? {}) }, sm = x => ({ ...x, midia: undefined }), r = tres(sm(base), sm(meu), sm(deles), { trocas: [] }); if (r === DIVIDE || !r[pags]?.length) return null;
  if (r.secoes?.length) { const v = r.secoes.map(s => ({ ...s, de: r[pags].findIndex(p => p.id === s.de) })).filter(s => s.de >= 0).sort((a, b) => a.de - b.de).filter((s, i, a) => !i || a[i - 1].de !== s.de); if (v.length) v[0].de = 0; r.secoes = v; }
  return { ...r, midia };
};
let apertado = false; if (typeof addEventListener === 'function' && typeof document !== 'undefined') { addEventListener('pointerdown', () => { apertado = true; }, true); for (const e of ['pointerup', 'pointercancel', 'blur']) addEventListener(e, () => { apertado = false; }, true); }
/** Opções do ciclo de vida para juntar edições de fora. `pega()`/`poe(m)`: modelo da tela; `C`: a mesa. */
export const comJuntos = ({ C, pags, modelo, carregar, seleciona }) => ({
  ocupado: () => !!C.ed || apertado || !!document.querySelector('.show'), copiaBase: copiaM,
  fundir: (b, d) => { const m = junta3(b, modelo(), d, pags); if (!m) return false; const s = [...C.sel]; carregar(copiaM(m), true); if (s.length) setTimeout(() => { try { seleciona(s); } catch { /* o objeto saiu */ } }); return true; },
});
