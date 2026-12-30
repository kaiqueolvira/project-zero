// Vários slides mestres: qual vale para cada layout, e o que fazer ao trazer, copiar ou tirar um deles.
const copia = o => structuredClone(o);
/** Folhas mestras: anotações e folhetos. */
export const FOLHAS = { notas: 'Anotações mestras', folheto: 'Folheto mestre' }, ehF = id => id in FOLHAS;
/** "m" é o mestre principal; os outros ficam em D.mestres, com o tema próprio. */
export const ehM = (D, id) => id === 'm' || !!D.mestres?.some(m => m.id === id);
export const mestreDe = (D, l) => D.mestres?.find(m => m.id === l?.mestre) ?? D.mestre;
export const temaDe = (D, l) => mestreDe(D, l).tema ?? D.tema;
export const layoutsDe = (D, m) => D.layouts.filter(l => mestreDe(D, l) === m);
export const nomeM = (D, m) => (m === D.mestre ? D.tema.nome : m.nome) || 'Slide mestre';
export const todosM = D => [['m', D.mestre], ...(D.mestres ?? []).map(m => [m.id, m])];
export const itensM = D => todosM(D).flatMap(([id, m]) => [{ id, k: m, nome: D.mestres?.length ? 'Mestre: ' + nomeM(D, m) : 'Slide mestre', eM: true }, ...layoutsDe(D, m).map(l => ({ id: l.id, k: l, nome: l.nome }))]);
const livre = (v, p) => { const q = new Set(v.map(x => x.id)); let i = p === 'm' ? 2 : 1; while (q.has(p + i)) i++; return p + i; };
/** Põe em D um mestre com seus layouts. Devolve [mestre, de → para dos layouts]. */
export const poeM = (D, { mestre, tema, layouts, nome, preserva }, conv = x => x) => {
  D.mestres ??= []; const id = livre(D.mestres, 'm'), m = conv({ ...copia(mestre), id, nome: nome ?? tema.nome, tema: { ...copia(tema), nome: nome ?? tema.nome } }); preserva ? m.preserva = true : delete m.preserva; D.mestres.push(m);
  const de = new Map(); for (const l of layouts) { const n = conv({ ...copia(l), id: livre(D.layouts, 'l'), mestre: id }); D.layouts.push(n); de.set(l.id, n.id); } return [m, de];
};
/** O PowerPoint descarta o mestre que nenhum slide usa, se não estiver preservado. */
export const limpaM = D => { if (!D.mestres) return; const usa = new Set(D.slides.map(s => mestreDe(D, D.layouts.find(l => l.id === s.layout)))); const fora = D.mestres.filter(m => !m.preserva && !usa.has(m)).map(m => m.id); D.layouts = D.layouts.filter(l => !fora.includes(l.mestre)); D.mestres = D.mestres.filter(m => !fora.includes(m.id)); if (!D.mestres.length) delete D.mestres; };
/** Tira um mestre; os slides dele passam ao layout parecido de outro. */
export const tiraM = (D, id) => {
  const alvo = todosM(D).find(x => x[0] !== id)?.[1]; if (!alvo) throw new Error('é preciso ter ao menos um slide mestre'); const sai = todosM(D).find(x => x[0] === id)[1], vao = layoutsDe(D, sai), fica = layoutsDe(D, alvo);
  for (const s of D.slides) { const l = vao.find(l => l.id === s.layout); if (l) s.layout = (fica.find(x => x.tipo === l.tipo && x.nome === l.nome) ?? fica.find(x => x.tipo === l.tipo) ?? fica[1] ?? fica[0]).id; }
  D.layouts = D.layouts.filter(l => !vao.includes(l)); D.mestres = D.mestres.filter(m => m.id !== id && m !== (id === 'm' ? alvo : null));
  if (id === 'm') { const { id: q, nome, tema, ...m } = alvo; for (const l of D.layouts) if (l.mestre === q) delete l.mestre; D.mestre = m; D.tema = tema; } if (!D.mestres.length) delete D.mestres;
};
