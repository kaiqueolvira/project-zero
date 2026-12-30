// Mensagens dos fluxos de desktop: a execução para e a pergunta aparece aqui até a pessoa responder.
import { el, icon, call, $, $$, escolher, b64, toast } from './pw.js';
const IC = { info: 'info', pergunta: 'question_circle', aviso: 'warning', erro: 'error_circle' };
const rot = (t, ...f) => el('label', { class: 'field' }, el('span', {}, t), ...f);
/** Caminho de arquivo ou pasta, com o que existe na pasta dos fluxos e o envio de um arquivo do computador. */
const caminho = (nome, o) => {
  const i = el('input', { class: 'input', name: nome, value: o.pasta ?? '', 'aria-label': o.rotulo ?? 'Caminho', placeholder: o.soPasta ? 'Pasta' : 'Arquivo' }), l = el('div', { class: 'msg-arqs', role: 'group', 'aria-label': 'Na pasta dos fluxos' }), sel = new Set();
  const casa = n => !o.filtro || o.filtro.split(/[;|]/).map(f => f.trim()).filter(f => f.includes('*') || f.includes('.')).some(f => f === '*.*' || new RegExp('^' + f.replace(/[.+^${}()|[\]\\]/g, '\\$&').replace(/\*/g, '.*').replace(/\?/g, '.') + '$', 'i').test(n)) || !/[*.]/.test(o.filtro);
  let onde = '';
  const mostra = async p => {
    const r = await call('arquivos', { pasta: p }).catch(() => null); if (!r) return; onde = p; const it = r.itens.filter(x => x.pasta || (!o.soPasta && casa(x.nome))), pai = p.split('/').slice(0, -1).join('/'), cam = n => (p ? p + '/' : '') + n;
    l.replaceChildren(...[p ? el('button', { type: 'button', class: 'btn', onclick: () => mostra(pai) }, icon('arrow_up'), 'Subir') : null, ...it.map(x => el('button', { type: 'button', class: 'btn', 'data-arq': cam(x.nome), 'aria-pressed': sel.has(cam(x.nome)), onclick: e => { const c = cam(x.nome); if (x.pasta) { if (o.soPasta) i.value = c; mostra(c); return; } if (o.varios) { sel.has(c) ? sel.delete(c) : sel.add(c); e.currentTarget.setAttribute('aria-pressed', sel.has(c)); i.value = [...sel].join('; '); } else { i.value = c; for (const b of $$('button', l)) b.setAttribute('aria-pressed', b === e.currentTarget); } } }, icon(x.pasta ? 'folder' : 'document'), x.nome))].filter(Boolean));
  };
  mostra(o.pasta && !/[:\\]/.test(o.pasta) ? o.pasta : '');
  const envia = o.soPasta ? null : el('button', { type: 'button', class: 'btn', 'data-enviar': '', onclick: async () => { for (const f of await escolher('', !!o.varios)) { const r = await call('arquivo_enviar', { pasta: onde, arquivo: f.name, conteudo_base64: await b64(f) }); const c = (onde ? onde + '/' : '') + r.nome; if (o.varios) { sel.add(c); i.value = [...sel].join('; '); } else i.value = c; } await mostra(onde); } }, icon('arrow_upload'), 'Trazer do computador');
  return { no: el('div', { class: 'msg-cam' }, i, l, envia), ler: () => o.varios ? i.value.split(';').map(x => x.trim()).filter(Boolean) : i.value.trim(), i };
};
const campoF = c => {
  const r = c.rotulo || c.id, b = { class: 'input', name: c.id, required: !!c.obrigatorio, placeholder: c.dica }, l = String(c.opcoes ?? '').split('\n').map(x => x.trim()).filter(Boolean), v = c.padrao ?? '';
  switch (c.tipo) {
    case 'rotulo': return { no: el('p', { class: 'f-' + (c.estilo || 'normal') }, r) };
    case 'separador': return { no: el('hr') };
    case 'imagem': return { no: c.dados ? el('img', { class: 'f-img', src: c.dados, alt: c.rotulo ?? '' }) : el('p', { class: 'f-pequeno' }, `Imagem: ${v}`) };
    case 'area': { const i = el('textarea', { ...b, rows: 4, maxlength: c.max }, v); return { no: rot(r, i), ler: () => i.value }; }
    case 'marca': { const i = el('input', { type: 'checkbox', name: c.id, checked: v === true || v === 'true' }); return { no: el('label', { class: 'ck' }, i, r), ler: () => i.checked, falta: () => c.obrigatorio && !i.checked }; }
    case 'alterna': { const li = c.ligado || 'Sim', de = c.desligado || 'Não', i = el('input', { type: 'checkbox', role: 'switch', class: 'alterna', name: c.id, 'aria-label': r, checked: v === true || ['true', li.toLowerCase()].includes(String(v).toLowerCase()) }), s = el('span', {}), m = () => { s.textContent = i.checked ? li : de; }; i.onchange = m; m(); return { no: el('div', { class: 'field' }, el('span', {}, r), el('label', { class: 'ck' }, i, s)), ler: () => c.ligado || c.desligado ? (i.checked ? li : de) : i.checked }; }
    case 'lista': { const i = el('select', b, ['', ...l].map(x => el('option', { value: x, selected: x === v }, x || 'Escolha'))); return { no: rot(r, i), ler: () => i.value }; }
    case 'escolha': { const i = l.map(x => el('input', { type: 'radio', name: c.id, value: x, checked: x === v })); return { no: el('fieldset', { class: 'field' }, el('legend', {}, r), ...i.map((x, k) => el('label', { class: 'ck' }, x, l[k]))), ler: () => i.find(x => x.checked)?.value ?? '', falta: q => c.obrigatorio && !q }; }
    case 'varios': { const i = l.map(x => el('input', { type: 'checkbox', name: c.id, value: x, checked: String(v).split('\n').includes(x) })); return { no: el('fieldset', { class: 'field' }, el('legend', {}, r), ...i.map((x, k) => el('label', { class: 'ck' }, x, l[k]))), ler: () => i.filter(x => x.checked).map(x => x.value), falta: q => c.obrigatorio && !q.length }; }
    case 'arquivo': { const k = caminho(c.id, { rotulo: r, filtro: c.filtro }); return { no: el('div', { class: 'field' }, el('span', {}, r), k.no), ler: k.ler, falta: q => c.obrigatorio && !q }; }
    default: { const i = el('input', { ...b, type: { numero: 'number', data: 'date', hora: 'time', senha: 'password' }[c.tipo] ?? 'text', step: c.tipo === 'numero' ? 'any' : null, maxlength: ['numero', 'data', 'hora'].includes(c.tipo) ? null : c.max, min: c.de, max: c.ate, value: v }); let re = null; if (c.molde) try { re = new RegExp(`^(?:${c.molde})$`, 'u'); } catch { /* padrão inválido não prende a pessoa */ } return { no: rot(r, i), ler: () => c.tipo === 'numero' && i.value !== '' ? +i.value : i.value, falta: () => !i.checkValidity() || i.value && re && !re.test(i.value) }; }
  }
};
/** Aparência escolhida no designer. Só cores e medidas válidas passam. */
const veste = (d, p) => { const px = (k, prop) => { if (+p[k] > 0) d.style.setProperty(prop, +p[k] + 'px'); }; px('largura', 'width'); px('altura', 'max-height'); px('espaco', '--f-gap'); px('fonte', 'font-size'); if (p.cor && CSS.supports('color', p.cor)) d.style.color = p.cor; if (p.fundo && CSS.supports('color', p.fundo)) d.style.backgroundColor = p.fundo; if (/^data:image\//.test(p.imagem ?? '')) { d.style.backgroundImage = `url("${p.imagem}")`; d.style.backgroundSize = 'cover'; } };
const corpo = p => {
  switch (p.tipo) {
    case 'msg_entrada': { const i = p.entrada === 'varias' ? el('textarea', { class: 'input', name: 'texto', rows: 5, 'aria-label': 'Resposta' }, p.padrao) : el('input', { class: 'input', name: 'texto', type: p.entrada === 'senha' ? 'password' : 'text', value: p.padrao, 'aria-label': 'Resposta' }); return { no: i, ler: () => i.value }; }
    case 'msg_data': { const t = p.hora ? 'datetime-local' : 'date', f = v => v ? (p.hora ? (v.length > 10 ? v.slice(0, 16) : v + 'T00:00') : v.slice(0, 10)) : '', d = (n, r, v) => el('input', { class: 'input', type: t, name: n, 'aria-label': r, value: f(v), required: true }), a = d('de', 'Data', p.padrao), b = d('ate', 'Data final', p.padrao2); return p.intervalo ? { no: el('div', { class: 'linha-k' }, rot('De', a), rot('Até', b)), ler: () => [a.value, b.value] } : { no: a, ler: () => a.value }; }
    case 'msg_lista': { const tp = p.varios ? 'checkbox' : 'radio', l = p.itens.map(x => el('input', { type: tp, name: 'item', value: x.texto, checked: x.sel })), o = p.livre ? el('input', { class: 'input', name: 'outro', placeholder: 'Outro valor', 'aria-label': 'Outro valor' }) : null; return { no: el('div', { class: 'msg-lista' }, ...l.map((i, k) => el('label', { class: 'ck' }, i, p.itens[k].texto)), o), ler: () => { const s = l.filter(i => i.checked).map(i => i.value); return p.varios ? s : o?.value || s[0] || null; }, falta: v => p.obriga && (Array.isArray(v) ? !v.length : v == null) ? 'Escolha um item' : '' }; }
    case 'msg_arquivo': return { ...caminho('arquivo', p), falta: v => v.length ? '' : 'Escolha um arquivo' };
    case 'msg_pasta': return { ...caminho('pasta', { ...p, soPasta: true }), falta: v => v ? '' : 'Escolha uma pasta' };
    case 'msg_formulario': { const cs = p.campos.map(c => ({ c, ...campoF(c) })); for (const x of cs) x.no.dataset.campoF = x.c.id || x.c.tipo; return { no: el('div', { class: 'f-campos' }, ...cs.map(x => x.no)), proprio: true, ler: () => Object.fromEntries(cs.filter(x => x.ler).map(x => [x.c.id, x.ler()])), falta: () => { let p = null; for (const x of cs) { x.no.querySelector?.('.f-erro')?.remove(); const v = x.ler?.(), ruim = x.falta?.(v) || x.c.obrigatorio && (v === '' || v == null); if (ruim) { x.no.append(el('small', { class: 'f-erro', role: 'alert' }, x.c.aviso || (v === '' || v == null || Array.isArray(v) || v === false ? 'Preencha este campo' : 'Valor não aceito'))); p ??= x; } } p?.no.querySelector('input,textarea,select')?.focus(); return p ? 'Confira os campos marcados' : ''; } }; }
    default: return { no: null, ler: () => null };
  }
};
let aberta = null;
const fecha = () => { aberta?.d.close(); aberta?.d.remove(); aberta = null; };
const abre = p => {
  const c = corpo(p), er = el('p', { class: 'erro', role: 'alert', hidden: true }), cancela = p.botoes.find(b => b.value === 'Cancel') ?? (p.botoes.length === 1 ? p.botoes[0] : null);
  const vai = async b => { if (b === 'OK' && p.tipo !== 'msg_mostra') { if (!c.proprio && !f.reportValidity()) return; const m = c.falta?.(c.ler()); if (m) { er.textContent = m; er.hidden = false; return; } } try { await call('desk_responder', { id: p.id, botao: b, valor: b === 'OK' ? c.ler() : null }); } catch (e) { toast(e.message, 'error'); } fecha(); };
  const bs = p.botoes.map((b, i) => el('button', { type: 'button', class: 'btn' + (i + 1 === +(p.foco ?? 1) ? ' primary' : ''), 'data-resposta': b.value, onclick: () => vai(b.value) }, b.label));
  const f = el('form', { noValidate: c.proprio, onsubmit: e => { e.preventDefault(); $('.primary', d)?.click(); } }, el('h2', { id: 'msg-t' }, p.icone && IC[p.icone] ? el('span', { class: 'msg-ic i-' + p.icone }, icon(IC[p.icone])) : null, p.titulo || 'Mensagem do fluxo'), el('p', { class: 'msg-tx' }, p.mensagem), c.no, er, el('small', { class: 'msg-de' }, `Fluxo: ${p.fluxo}`), el('div', { class: 'msg-b' }, ...bs));
  const d = el('dialog', { class: 'dialog msg-fluxo', 'aria-labelledby': 'msg-t', oncancel: e => { e.preventDefault(); if (cancela) vai(cancela.value); } }, f);
  veste(d, p); document.body.append(d); d.showModal(); aberta = { id: p.id, quando: p.quando, d }; (c.i ?? (p.tipo === 'msg_mostra' ? $('.primary', d) : $('.input,input', f)))?.focus();
};
/** Mostra o formulário como a pessoa vai ver, sem rodar o fluxo. */
export const previa = p => new Promise(ok => {
  const c = corpo({ ...p, tipo: 'msg_formulario' }), er = el('p', { class: 'erro', role: 'status', hidden: true }), sai = () => { d.close(); d.remove(); ok(); };
  const f = el('form', { noValidate: true, onsubmit: e => { e.preventDefault(); er.textContent = c.falta() || 'As respostas passariam.'; er.hidden = false; } }, el('h2', {}, p.titulo || 'Mensagem do fluxo'), el('p', { class: 'msg-tx' }, p.mensagem), c.no, er, el('div', { class: 'msg-b' }, el('button', { type: 'submit', class: 'btn primary', 'data-resposta': 'OK' }, p.ok || 'OK'), el('button', { type: 'button', class: 'btn', 'data-resposta': 'Cancel', onclick: sai }, p.cancela || 'Cancelar')));
  const d = el('dialog', { class: 'dialog msg-fluxo previa', 'aria-label': 'Prévia do formulário', oncancel: e => { e.preventDefault(); sai(); } }, f); veste(d, p); document.body.append(d); d.showModal();
});
let indo = false;
/** Mostra a pergunta mais antiga e tira a que já não espera resposta. */
export const mensagens = async () => {
  if (indo) return; indo = true;
  try { const l = await call('desk_perguntas'); if (aberta && !l.some(p => p.id === aberta.id && p.quando === aberta.quando)) fecha(); if (!aberta && l.length && !$('dialog[open]')) abre(l[0]); } catch { /* a janela pode estar fechando */ } finally { indo = false; }
};
setInterval(() => { if (!document.hidden || aberta) mensagens(); }, 1500);
