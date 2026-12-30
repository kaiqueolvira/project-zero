// Diálogo grande, em seções, no lugar das abas do Word. Os campos são os mesmos de `dialog`.
import { el, dialog, dataUrl, escolher } from './_c/comum.js';
export const nu = t => parseFloat(String(t).replace(/\s/g, '').replace(',', '.'));
export const CM = 28.3465, cm = v => (v / CM).toFixed(2).replace(/\.?0+$/, '').replace('.', ',') || '0', pt = v => String(Math.round(v * 100) / 100).replace('.', ',');
export const op = v => v.map(([value, label]) => ({ value: String(value), label }));
/** secoes: [[título, campos]]. `aoMudar(valores, elementos)` roda a cada mudança (prévia). Devolve os valores, ou null se cancelar. */
export const ficha = async ({ title, secoes, ok, previa, aoMudar }) => {
  const ins = {}; const faz = f => { const i = f.options ? el('select', { class: 'input', name: f.name }, ...f.options.map(o => el('option', { value: o.value ?? o }, o.label ?? o))) : el(f.type === 'textarea' ? 'textarea' : 'input', { class: f.type === 'checkbox' ? '' : 'input', name: f.name, type: f.type === 'textarea' ? null : f.type ?? 'text', min: f.min, max: f.max, step: f.type === 'number' ? 'any' : null, placeholder: f.placeholder, list: f.list });
    if (f.type === 'checkbox') i.checked = !!f.value; else if (f.value != null) i.value = f.value; ins[f.name] = i; return el('label', { class: 'field' + (f.type === 'checkbox' ? ' marca-campo' : '') }, f.label, i); };
  const le = () => Object.fromEntries(Object.entries(ins).map(([k, i]) => [k, i.type === 'checkbox' ? i.checked : i.value]));
  const body = el('div', { class: 'ficha' }, previa ?? null, ...secoes.map(([t, c]) => el('fieldset', {}, el('legend', {}, t), el('div', { class: 'duas' }, ...c.map(faz)))));
  if (aoMudar) { const f = e => aoMudar(le(), ins, e?.target?.name); body.addEventListener('input', f); body.addEventListener('change', f); f(); }
  return await dialog({ title, body, ok }) ? le() : null;
};
/** Imagem escolhida no computador como data URI (ou null). */
export const pegaImagem = async () => { const f = await escolher('image/png,image/jpeg,image/gif'); return f ? dataUrl(f) : null; };
