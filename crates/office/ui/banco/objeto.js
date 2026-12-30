// Moldura de objeto: planilha, documento, apresentação, modelo 3D ou qualquer arquivo dentro do formulário, solto no desenho ou guardado num campo de anexo.
import { el, toast, dialog, escolher, b64 } from '/banco/_c/comum.js'; import { abre } from '/banco/_c/dentro.js';
import { chama } from './base.js'; import { abreFora } from '/banco/_c/fora.js';
const EDITA = /\.(xlsx|docx|pptx)$/i, NOVO = { xlsx: 'Planilha', docx: 'Documento', pptx: 'Apresentação' };
/** O objeto do controle; aceita também o formato antigo {nome, b64}. */
export const objDe = o => o.obj ?? (o.arq ? { nome: o.arq.nome, dados: o.arq.b64 } : null);
export const retrato = obj => chama('objeto_criar', { nome: obj.nome, dados: obj.dados, ...(obj.icone ? { icone: true } : {}) });
const doArquivo = async icone => { const f = await escolher('*'); if (!f) return null; if (f.size > 50e6) throw new Error('arquivo maior que 50 MB'); return chama('objeto_criar', { nome: f.name, dados: await b64(f), ...(icone ? { icone: true } : {}) }); };
/** Pergunta o que entra na moldura: {campo} ou {obj, src}; null se desistir. */
export const escolheObj = async (cols, campoSo) => {
  const an = campoSo ? [] : cols.filter(c => c.tipo === 'anexo'); const r = await dialog({ title: 'Inserir objeto', fields: [{ name: 'd', label: 'Objeto', options: [...Object.entries(NOVO).map(([value, n]) => ({ value, label: 'Criar ' + n.toLowerCase() })), { value: '', label: 'Criar a partir de um arquivo' }, ...an.map(c => ({ value: 'c:' + c.nome, label: 'Mostrar o objeto do campo ' + c.nome }))] }, { name: 'i', label: 'Exibir como ícone', type: 'checkbox' }] });
  if (!r) return null; if (r.d.startsWith('c:')) return { campo: r.d.slice(2), icone: r.i || undefined }; const q = r.d ? await chama('objeto_criar', { novo: r.d, ...(r.i ? { icone: true } : {}) }) : await doArquivo(r.i); return q && { obj: q.obj, src: q.src };
};
const salva = obj => { const u = URL.createObjectURL(new Blob([Uint8Array.from(atob(obj.dados), c => c.charCodeAt(0))])); el('a', { href: u, download: obj.nome }).click(); setTimeout(() => URL.revokeObjectURL(u), 5000); };
/** Edita no app do arquivo; devolve {obj, src} novo, ou null se cancelou ou se o tipo só pode ser salvo. */
export const editaObj = async obj => {
  if (!EDITA.test(obj.nome)) { const r = await dialog({ title: obj.nome, fields: [{ name: 'q', label: 'O que fazer', options: [{ value: 'abre', label: 'Abrir no programa dele' }, { value: 'salva', label: 'Salvar uma cópia' }] }] }); if (!r) return null; if (r.q === 'salva') { salva(obj); return null; } const d = await abreFora(obj.nome, obj.dados); if (d === null) return null; const n = await chama('objeto_criar', { nome: obj.nome, dados: d, ...(obj.icone ? { icone: true } : {}) }); return { obj: n.obj, src: n.src }; } const t = await chama('objeto_editar', { obj }), ok = await abre(t.caminho, t.app, obj.nome); const r = await chama('objeto_concluir', { caminho: t.caminho, obj: { nome: obj.nome, ...(obj.icone ? { icone: true } : {}) }, ...(ok ? {} : { descartar: true }) }); return ok ? { obj: r.obj, src: r.src } : null;
};
const quadro = (n, src, nome, dica) => { n.replaceChildren(src ? el('img', { src, alt: nome, draggable: 'false', style: 'width:100%;height:100%;object-fit:contain' }) : nome); n.title = dica; };
/** Moldura no formulário aberto. acop: { le: async () => {nome, dados} | null, guarda: async obj } quando está ligada a um campo. */
export const moldura = (n, o, acop) => {
  let at = null, ocup = false, vez = 0; n.tabIndex = o.semTab ? -1 : 0; n.setAttribute('role', 'button'); n.setAttribute('aria-label', o.nome ?? o.campo ?? 'Objeto'); const dica = () => at ? EDITA.test(at.nome) ? `${at.nome}: dois cliques para editar` : `${at.nome}: dois cliques para abrir no programa dele ou salvar uma cópia` : acop ? 'Dois cliques para pôr um objeto' : '';
  const abreO = async () => { if (ocup || o.ativado === false || o.bloq && !at) return; ocup = true; try { if (!at) { if (!acop) return; const r = await escolheObj([], true); if (r) await acop.guarda(r.obj); return; } const r = await editaObj(at); if (!r) return; if (o.bloq) return toast('Este controle está bloqueado: a mudança não foi guardada'); if (acop) return await acop.guarda(r.obj); at = r.obj; quadro(n, r.src, at.nome, dica()); toast('A mudança vale enquanto o formulário estiver aberto. Para guardar, edite o objeto no modo Design.'); } catch (e) { toast(e.message, 'error'); } finally { ocup = false; } };
  n.ondblclick = e => { e.stopPropagation(); abreO(); }; n.onkeydown = e => { if (e.key === 'Enter' && e.target === n) { e.preventDefault(); e.stopPropagation(); abreO(); } };
  n.poe = async () => { const v = ++vez; if (!acop) { if (at) return; at = objDe(o); quadro(n, o.src ?? (at && (await retrato(at)).src), at?.nome ?? 'Objeto vazio', dica()); return; } const x = await acop.le().catch(() => null); if (v !== vez) return; at = x && { ...x, ...(o.icone ? { icone: true } : {}) }; if (!at) return quadro(n, null, 'Sem objeto', dica()); const r = await retrato(at).catch(() => null); if (v === vez) quadro(n, r?.src, at.nome, dica()); };
  return n;
};
