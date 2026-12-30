// Peças de interface comuns aos apps do grupo office.
import * as so from '/shared/so.js';
import { el, icon, register, button, call, toast } from '/shared/so.js';
/** Unidade escolhida nas opções: os campos em cm aparecem nela e voltam em cm. */
export const UN = { mm: ['mm', 10], pol: ['pol', 1 / 2.54], pt: ['pt', 28.3465], pica: ['pc', 28.3465 / 12] };
/** Diálogo do core, aceitando casas decimais nos campos numéricos. */
const dialog = o => { const un = UN[so.config.ler('unidade', 'cm')], conv = []; const tr = f => { if (!un || typeof f.label !== 'string' || !f.label.includes('(cm)')) return f; conv.push(f.name); const v = f.value == null || f.value === '' ? f.value : String(+(parseFloat(String(f.value).replace(',', '.')) * un[1]).toFixed(3)).replace('.', f.type === 'number' ? '.' : ','); return { ...f, label: f.label.replace('(cm)', `(${un[0]})`), value: v }; }; const volta = r => { if (r) for (const k of conv) if (r[k] !== '' && r[k] != null && !isNaN(parseFloat(r[k]))) r[k] = String(+(parseFloat(String(r[k]).replace(',', '.')) / un[1]).toFixed(4)); return r; }; if (o.fields) o = { ...o, fields: o.fields.map(tr) }; const p = so.dialog(o).then(volta); [...document.querySelectorAll('dialog')].pop()?.querySelectorAll('input[type=number]').forEach(i => { i.step = 'any'; }); return p; };
const pai = {}; window.__off = { pai };
document.head.append(el('link', { rel: 'stylesheet', href: `/${SO.app}/_c/comum.css` }));

// ---------- faixa ----------
export const mini = id => button(id, 'mini' + (seta.has(id) ? ' seta' : ''));
export const grande = id => button(id, 'grande' + (seta.has(id) ? ' seta' : ''));
export const normal = id => button(id, seta.has(id) ? 'seta' : '');
export const fila = (...x) => el('div', { class: 'fila' }, ...x.map(i => typeof i === 'string' ? mini(i) : i));
const seta = new Set();
/** O comando só abre um menu? */
export const soMenu = id => seta.has(id);
/** Abre um painel flutuante junto do botão e fecha ao clicar fora. */
// Botão sem `type` dentro de um diálogo não é o de confirmar: sem isto, ele fecharia a janela.
document.addEventListener('click', e => { const b = e.target.closest?.('button:not([type])'); if (b?.closest('dialog') && !b.closest('.actions')) b.type = 'button'; }, true);
export const pop = (id, conteudo) => {
  document.querySelector('.pop')?.remove(); const b = [...document.querySelectorAll(`[data-cmd="${id}"]`)].find(x => x.offsetParent); const r = b?.getBoundingClientRect() ?? { left: 200, bottom: 140 };
  const p = el('div', { class: 'pop', role: 'dialog' }, conteudo); ([...document.querySelectorAll('dialog[open]')].pop() ?? document.body).append(p); p.style.left = Math.max(4, Math.min(r.left, innerWidth - p.offsetWidth - 8)) + 'px'; p.style.top = Math.min(r.bottom + 2, innerHeight - p.offsetHeight - 8) + 'px';
  const f = e => { if (!p.isConnected) return p.fechar(); if (e.type === 'keydown' ? e.key === 'Escape' : !p.contains(e.target)) { if (e.type === 'keydown') { e.preventDefault(); e.stopImmediatePropagation(); } p.remove(); removeEventListener('pointerdown', f, true); removeEventListener('keydown', f, true); } }; setTimeout(() => { addEventListener('pointerdown', f, true); addEventListener('keydown', f, true); });
  p.fechar = () => { p.remove(); removeEventListener('pointerdown', f, true); removeEventListener('keydown', f, true); }; return p;
};
/** Botão que abre um menu com outros comandos. */
export const drop = (id, label, ic, itens, extra = {}) => { seta.add(id); (Array.isArray(itens) ? itens : []).forEach(i => i !== '-' && (pai[i] = id));
  return register({ id, label, icon: ic, itens, ...extra, run: () => { const b = [...document.querySelectorAll(`[data-cmd="${id}"]`)].find(x => x.offsetParent); const r = b?.getBoundingClientRect() ?? { left: 200, bottom: 140 }; so.menu(r.left, r.bottom + 2, typeof itens === 'function' ? itens() : itens); } }); };
/** Registra vários comandos de uma vez: [id, rótulo, ícone, função, extra] */
/** Enquanto o arquivo carrega, a tela ainda mostra o anterior: o que fosse digitado ali se perderia. */
let abrindo = 0; for (const t of ['keydown', 'beforeinput', 'paste', 'drop', 'pointerdown', 'mousedown', 'click', 'dblclick']) addEventListener(t, e => { if (abrindo && !document.querySelector('dialog[open]')) { e.preventDefault(); e.stopImmediatePropagation(); } }, true);
const abrindoCom = async f => { abrindo++; document.body.toggleAttribute('data-abrindo', true); try { return await f(); } finally { if (!--abrindo) document.body.removeAttribute('data-abrindo'); } };
export const cmds = v => v.forEach(([id, label, ic, run, extra]) => register({ id, label, icon: ic, run, ...extra }));
const PAL = ['#000000','#404040','#7F7F7F','#BFBFBF','#FFFFFF','#C00000','#FF0000','#ED7D31','#FFC000','#FFFF00','#92D050','#00B050','#00B0F0','#0070C0','#002060','#7030A0','#4472C4','#2F5496','#70AD47','#548235','#F2F2F2','#DEEAF6','#E2EFDA','#FFF2CC','#FBE5D6','#EDEDED','#D9E2F3','#B4C6E7','#C5E0B3','#F8CBAD'];
export const paleta = (ao, nenhum) => { const c = el('input', { type: 'color', 'aria-label': 'Mais cores', onchange: e => ao(e.target.value) });
  return el('div', {}, nenhum ? el('button', { class: 'btn', type: 'button', onclick: () => ao(null) }, nenhum) : null, ...(v => v ? [el('div', { class: 'cores' }, ...v.map(x => el('button', { type: 'button', style: 'background:' + x, title: 'Tema ' + x, 'aria-label': 'Cor do tema ' + x, onclick: () => ao(x) }))), el('hr')] : [])(paleta.tema?.()), el('div', { class: 'cores' }, ...PAL.map(x => el('button', { type: 'button', style: 'background:' + x, title: x, 'aria-label': 'Cor ' + x, onclick: () => ao(x) }))), el('label', { class: 'fila', style: 'margin-top:8px;gap:8px' }, 'Mais cores', c)); };
/** Botão de cor: abre a paleta e chama ao(cor|null). */
export const cor = (id, label, ic, ao, nenhum = 'Automático', extra = {}) => { seta.add(id); return register({ id, label, icon: ic, ...extra, run: () => { const p = pop(id, paleta(async c => { p.fechar(); try { await ao(c); } catch (e) { toast(e.message, 'error'); } so.refresh(); }, nenhum)); } }); };
export const combo = ({ rotulo, opcoes = [], ao, largura = 120, livre = false, tipo = 'text', passo, min, max }) => {
  if (!livre) return el('select', { class: 'input', 'aria-label': rotulo, title: rotulo, style: `width:${largura}px`, onchange: e => ao(e.target.value) }, ...opcoes.map(o => el('option', { value: o.value ?? o }, o.label ?? o)));
  const id = 'dl-' + rotulo.replace(/\W/g, ''); let d = document.getElementById(id); if (opcoes.length && !d) { d = el('datalist', { id }); document.body.after(d); } d?.replaceChildren(...opcoes.map(o => el('option', { value: o })));
  return el('input', { class: 'input', list: opcoes.length ? id : null, 'aria-label': rotulo, title: rotulo, type: tipo, step: passo, min, max, style: `width:${largura}px`, onfocus: e => e.target.select?.(), onchange: e => ao(e.target.value), onkeydown: e => { if (e.key === 'Enter') { e.preventDefault(); e.target.blur(); } } });
};
export const rotulado = (t, x) => el('label', { class: 'fila', style: 'gap:6px;font-size:12px' }, t, x);

// ---------- painéis ----------
export const corpo = el('div', { class: 'corpo' });
export const painel = (chave, titulo, conteudo, lado = 'dir') => {
  const a = corpo.querySelector(`.painel[data-p="${chave}"]`); if (a) { if (conteudo) a.querySelector('.miolo').replaceChildren(conteudo); return a; }
  if (lado === 'dir') corpo.querySelector('.painel:not(.esq)')?.remove(); else corpo.querySelector('.painel.esq')?.remove();
  const p = el('aside', { class: 'painel ' + (lado === 'dir' ? '' : 'esq'), 'data-p': chave, 'aria-label': titulo }, el('header', {}, titulo, el('button', { class: 'btn mini', title: 'Fechar painel', onclick: () => { p.remove(); dispatchEvent(new Event('painel')); } }, icon('dismiss'))), el('div', { class: 'miolo', style: 'display:grid;gap:8px' }, conteudo));
  lado === 'dir' ? corpo.append(p) : corpo.prepend(p); return p;
};
export const temPainel = c => !!corpo.querySelector(`.painel[data-p="${c}"]`);
export const fechaPainel = c => corpo.querySelector(`.painel[data-p="${c}"]`)?.remove();

// ---------- arquivos ----------
const TIPOS = { pdf: 'application/pdf', png: 'image/png', svg: 'image/svg+xml', html: 'text/html', csv: 'text/csv', txt: 'text/plain', md: 'text/markdown' };
export const bytes = b64 => Uint8Array.from(atob(b64), c => c.charCodeAt(0));
export const baixar = (nome, dados, ext) => { const u = URL.createObjectURL(new Blob([typeof dados === 'string' ? bytes(dados) : dados], { type: TIPOS[ext] ?? 'application/octet-stream' })); const a = el('a', { href: u, download: `${nome}.${ext}` }); document.body.append(a); a.click(); a.remove(); setTimeout(() => URL.revokeObjectURL(u), 30000); };
/** Caminho completo de um arquivo pelo nome na biblioteca (ou o próprio caminho). */
export const caminhoDoc = async (nome, ext) => /^([a-z]:)?[\\/]/i.test(nome) ? nome : `${(await call('listar')).pasta}\\${nome}.${ext}`.replace(/\//g, '\\');
export const escolher = (aceita, varios) => new Promise(r => { const i = el('input', { type: 'file', accept: aceita, multiple: varios, style: 'display:none', onchange: () => { r(varios ? [...i.files] : i.files[0]); i.remove(); }, oncancel: () => { r(varios ? [] : null); i.remove(); } }); document.body.append(i); i.click(); });
export const b64 = async f => { const b = new Uint8Array(await f.arrayBuffer()); let s = ''; for (let i = 0; i < b.length; i += 32768) s += String.fromCharCode(...b.subarray(i, i + 32768)); return btoa(s); };
export const dataUrl = f => new Promise((ok, no) => { const r = new FileReader(); r.onload = () => ok(r.result); r.onerror = () => no(r.error); r.readAsDataURL(f); });
/** Corta a imagem para preencher o quadro sem esticar. i = tamanho de verdade {w, h}. */
export const preencheImg = (o, i) => { delete o.corte; if (!i || !(o.w > 0) || !(o.h > 0)) return; const a = i.w / i.h, q = o.w / o.h; if (Math.abs(a / q - 1) < .01) return; const f = a > q ? (1 - q / a) / 2 : (1 - a / q) / 2; o.corte = (a > q ? [f, 0, f, 0] : [0, f, 0, f]).map(x => Math.round(x * 1e4) / 1e4); };
export const medir = src => new Promise((ok, no) => { const i = new Image(); i.onload = () => ok({ w: i.naturalWidth || 300, h: i.naturalHeight || 200 }); i.onerror = () => no(new Error('imagem inválida')); i.src = src; });
/** Visualização de impressão: folhas prontas na própria janela, com navegação e zoom. Devolve true quando a pessoa manda imprimir. */
export const verPrevia = async (args, imps) => {
  const r = await call('exportar', { ...args, formato: 'pdf', previa: true }), us = JSON.parse(new TextDecoder().decode(bytes(r.dados))).map(s => URL.createObjectURL(new Blob([s], { type: 'image/svg+xml' }))); let i = 0, z = 0;
  const img = el('img', { alt: '' }), cx = el('div', { class: 'prev-folha', tabindex: 0, 'aria-label': 'Folha' }, img), onde = el('span', { 'aria-live': 'polite' }), zt = el('span'), nf = el('input', { class: 'input', type: 'number', min: 1, max: us.length, 'aria-label': 'Ir para a folha', style: 'width:72px', onchange: e => vai(+e.target.value - 1) });
  const poe = () => { if (!img.naturalWidth) return; const k = z || Math.min((cx.clientWidth - 24) / img.naturalWidth, (cx.clientHeight - 24) / img.naturalHeight); img.style.width = img.naturalWidth * k + 'px'; img.dataset.zoom = k.toFixed(3); zt.textContent = Math.round(k * 100) + '%'; }, vai = n => { i = Math.min(us.length - 1, Math.max(0, n || 0)); img.src = us[i]; img.alt = `Folha ${i + 1}`; nf.value = i + 1; onde.textContent = `de ${us.length}`; ant.disabled = i === 0; prox.disabled = i === us.length - 1; }, amplia = f => { z = Math.min(5, Math.max(.1, +img.dataset.zoom * f)); poe(); };
  const bt = (id, t, ic, f) => el('button', { class: 'btn', type: 'button', 'data-prev': id, title: t, 'aria-label': t, onclick: f }, icon(ic)), ant = bt('ant', 'Folha anterior', 'arrow_left', () => vai(i - 1)), prox = bt('prox', 'Próxima folha', 'arrow_right', () => vai(i + 1)); img.addEventListener('load', poe);
  const corpo_ = el('div', { class: 'prev-imp', onkeydown: e => { if (e.target.tagName === 'INPUT') return; const f = { PageDown: () => vai(i + 1), PageUp: () => vai(i - 1), Home: () => vai(0), End: () => vai(us.length - 1), '+': () => amplia(1.25), '=': () => amplia(1.25), '-': () => amplia(.8), 0: () => { z = 0; poe(); } }[e.key]; if (f) { e.preventDefault(); e.stopPropagation(); f(); } } }, el('div', { class: 'fila' }, ant, nf, onde, prox, el('span', { style: 'flex:1' }), bt('menos', 'Reduzir', 'zoom_out', () => amplia(.8)), zt, bt('mais', 'Ampliar', 'zoom_in', () => amplia(1.25)), bt('caber', 'Folha inteira', 'page_fit', () => { z = 0; poe(); })), cx);
  let esc = ''; if (imps?.impressoras.length) corpo_.append(el('label', { class: 'fila' }, 'Impressora', el('select', { class: 'input', 'data-prev': 'impressora', onchange: e => { esc = e.target.value; } }, el('option', { value: '' }, 'Gerar PDF'), ...imps.impressoras.map(x => el('option', { value: x }, x + (x === imps.padrao ? ' (padrão)' : ''))))));
  const p = dialog({ title: 'Visualizar impressão', body: corpo_, ok: 'Imprimir', cancel: 'Fechar' }); vai(0); cx.focus(); const ok = await p; us.forEach(u => URL.revokeObjectURL(u)); return ok ? { impressora: esc } : null;
};
export const verPdf = async (titulo, dados, nome) => { const u = URL.createObjectURL(new Blob([bytes(dados)], { type: 'application/pdf' })); const p = dialog({ title: titulo, body: el('iframe', { class: 'ver-pdf', src: SO.headless ? 'about:blank' : u, title: 'Visualização do PDF' }), ok: 'Baixar PDF', cancel: 'Fechar' }); /* o foco no PDF engoliria o Esc */ [...document.querySelectorAll('dialog[open] .actions .primary')].pop()?.focus(); const d = await p; if (d) baixar(nome, dados, 'pdf'); URL.revokeObjectURL(u); };

/** Ciclo de vida do documento: novo, abrir, salvar, salvamento automático, conflito com o que o Claude gravou.
 * o: {ext, base, modelo(), carregar(modelo, externo), novo(): modelo|null, importa, exporta: [[fmt, rótulo, ícone]], extraExportar(fmt)} */
export const arquivo = o => {
  const st = { nome: null, titulo: o.base, versao: null, sujo: false, auto: true, n: 0 }; let timer = null, salvando = null, aviso = null;
  const mostra = () => { st.shell?.setTitle(st.titulo + (st.leitura ? ' [Somente leitura]' : '') + (o.sufixo?.() ?? '') + (st.sujo ? ' •' : '')); document.title = st.titulo; };
  const define = r => { st.nome = r.nome; st.titulo = r.titulo ?? r.nome; st.versao = r.versao ?? st.versao; mostra(); dispatchEvent(new Event('arquivo-nome')); };
  /** Roda f(senha) e, se o arquivo for cifrado, pergunta a senha até dar certo. A que abriu fica em st.senha. */
  const comSenha = async f => { let s = null; for (;;) { try { const r = await f(s); st.senha = s; return r; } catch (e) { if (!/SENHA:|senha incorreta/i.test(e.message)) throw e; const r = await dialog({ title: 'Arquivo com senha', body: s ? el('p', { role: 'alert' }, 'Senha incorreta. Tente de novo.') : null, fields: [{ name: 'senha', label: 'Senha para abrir', type: 'password' }], ok: 'Abrir' }); if (!r) throw new Error('O arquivo não foi aberto: falta a senha'); s = r.senha || ' '; } } };
  /* formatos do Office que guardam a senha de abertura */
  const CIFRAM = new Set(['docx', 'docm', 'dotx', 'dotm', 'strict', 'pptx', 'potx', 'ppsx']);
  const comS = () => st.senha ? { senha: st.senha } : {};
  /** Junta o que veio de fora com o que está na tela, se os trechos mexidos forem diferentes. */
  const poeBase = m => { if (o.fundir) st.base = o.copiaBase ? o.copiaBase(m) : m; };
  const junta = async auto => { if (!o.fundir || !st.base) return false; /* no meio de uma digitação ou de um arraste: espera */ if (auto && o.ocupado?.()) { marcar(); return true; } const nome = st.nome, r = await call('abrir', { nome, ...comS() }); if (nome !== st.nome || !await o.fundir(st.base, r.modelo)) return false; poeBase(r.modelo); define(r); marcar(); toast('Edições de fora juntadas às suas'); return true; };
  const marcar = () => { st.sujo = true; st.n++; mostra(); if (st.auto) { clearTimeout(timer); timer = setTimeout(() => st.auto && salvar(true).catch(() => {}), Math.max(1.2, so.config.ler('seg_auto', 1.2)) * 1000); } };
  const limpar = () => { st.sujo = false; mostra(); aviso?.remove(); aviso = null; };
  const nomeLivre = async () => { const { arquivos } = await call('listar'); const s = new Set(arquivos.map(a => a.nome.toLowerCase())); for (let i = 1; ; i++) if (!s.has(`${o.base} ${i}`.toLowerCase())) return `${o.base} ${i}`; };
  const conflito = () => { if (aviso) return; aviso = el('div', { class: 'aviso', role: 'alert' }, 'O arquivo foi alterado fora desta janela (pelo Claude ou outro programa) e você tem edições não salvas.',
    el('button', { class: 'btn', onclick: () => abrir(st.nome) }, 'Carregar a versão nova'), el('button', { class: 'btn', onclick: async () => { aviso?.remove(); aviso = null; await salvar(false, true); } }, 'Manter a minha')); document.querySelector('.content').before(aviso); };
  /** O arquivo tem algo que o app não mantém: avisa e só salva sozinho depois da resposta. */
  const perdas = r => { if (!r.perdas?.length) return; aviso = el('div', { class: 'aviso perdas', role: 'alert' }, `Este arquivo tem ${r.perdas.join(', ')}. O app não mantém isso ao salvar. O original fica guardado na pasta .originais.`, el('button', { class: 'btn', onclick: async () => { aviso?.remove(); aviso = null; const { arquivos } = await call('listar'); let n = st.titulo + ' - cópia'; for (let i = 2; arquivos.some(a => a.nome.toLowerCase() === n.toLowerCase()); i++) n = `${st.titulo} - cópia ${i}`; define(await call('salvar', { nome: n, modelo: o.modelo(), novo: true })); limpar(); toast('Trabalhando em ' + n); } }, 'Trabalhar numa cópia'), el('button', { class: 'btn', onclick: () => { aviso?.remove(); aviso = null; if (st.sujo) marcar(); } }, 'Editar mesmo assim')); document.querySelector('.content').before(aviso); };
  const salvar = async (auto, forcar) => {
    clearTimeout(timer); if (salvando) await salvando.catch(() => {}); if (auto && (!st.sujo || aviso || st.leitura)) return; if (await api.antesSalvar?.(auto)) return; /* duas gravações ao mesmo tempo fariam a cópia de segurança já com a mudança */ while (salvando) await salvando.catch(() => {}); if (st.leitura) { toast('Este arquivo está aberto só para leitura: salve com outro nome'); return so.run('salvar-como'); }
    const n = st.n; salvando = (async () => { const nome = st.nome ?? await nomeLivre(); const modelo = o.modelo(), r = await call('salvar', { nome, modelo, ...comS(), versao: st.nome ? st.versao : undefined, novo: !st.nome, forcar, ...(!st.bk && st.nome && so.config.ler('backup') ? { backup: true } : {}) }); st.bk = true; poeBase(modelo); define(r); })();
    try { await salvando; if (n === st.n) limpar(); else marcar(); if (!auto) toast('Salvo em ' + st.titulo); } catch (e) { if (e.message.includes('CONFLITO')) { if (!await junta(auto)) conflito(); } else throw e; } finally { salvando = null; }
  };
  const seguro = async () => { if (st.sujo) await salvar(true); if (st.sujo && !aviso) return await so.confirm('Há edições não salvas. Descartar?'); return true; };
  const abrir = nome => abrindoCom(async () => { const r = await comSenha(s => call('abrir', { nome, ...(s ? { senha: s } : {}) })); aviso?.remove(); aviso = null; st.bk = false; st.leitura = false; st.editaModelo = null; poeBase(r.modelo); o.carregar(r.modelo, false); define(r); limpar(); perdas(r); }).then(() => o.aoAbrir?.());
  const leitura = v => { st.leitura = v; mostra(); };
  const novo = async m => { clearTimeout(timer); st.nome = null; st.versao = null; st.base = null; st.leitura = false; st.editaModelo = null; st.senha = m?.__senha ?? null; delete m?.__senha; st.titulo = o.base + ' sem nome'; o.carregar(m, false); limpar(); };
  const dlgAbrir = async () => {
    if (!await seguro()) return; const { arquivos, pasta } = await call('listar'); let d; const l = el('div', { class: 'lista' }), busca = el('input', { class: 'input', placeholder: 'Procurar na biblioteca', 'aria-label': 'Procurar na biblioteca', oninput: () => pinta() });
    const pinta = () => l.replaceChildren(...arquivos.filter(a => a.nome.toLowerCase().includes(busca.value.toLowerCase())).map(a => { const it = el('div', { class: 'item' }, el('button', { type: 'button', onclick: async () => { d.close(); await abrir(a.nome).catch(e => toast(e.message, 'error')); } }, el('b', {}, a.nome), el('small', {}, new Date(a.modificado * 1000).toLocaleString('pt-BR') + ' · ' + (a.bytes / 1024).toFixed(0) + ' KB')),
      el('button', { class: 'btn', type: 'button', title: 'Excluir ' + a.nome, onclick: async () => { if (!await so.confirm(`Mover "${a.nome}" para a lixeira da biblioteca?`)) return; await call('excluir', { nome: a.nome }); arquivos.splice(arquivos.indexOf(a), 1); it.remove(); if (st.nome === a.nome) { st.nome = null; st.versao = null; } } }, icon('delete'))); return it; }), arquivos.length ? '' : el('p', {}, 'Nenhum arquivo ainda.'));
    pinta(); const p = dialog({ title: 'Abrir', body: el('div', { style: 'display:grid;gap:8px' }, busca, l, el('small', {}, pasta)), ok: 'Do computador…', cancel: 'Fechar' }); d = [...document.querySelectorAll('dialog')].pop(); if (await p) await importar();
  };
  const importar = async () => { const f = await escolher(o.importa); if (!f) return; if (!await seguro()) return; await traz(f.name, { nome: f.name, dados: await b64(f) }); };
  /** Arquivo do computador vira um documento novo na biblioteca. */
  const traz = async (nome, args) => { const m = await comSenha(s => call('importar', { ...args, ...(s ? { senha: s } : {}) })); if (st.senha) m.__senha = st.senha; const av = m.avisos; delete m.avisos; await novo(m); if (av?.length) toast(av.join(' ')); st.titulo = nome.replace(/\.[^.]+$/, ''); const { arquivos } = await call('listar'); let n = st.titulo.replace(/[\\/:*?"<>|]/g, ' ').trim() || o.base; for (let i = 2; arquivos.some(a => a.nome.toLowerCase() === n.toLowerCase()); i++) n = `${st.titulo} ${i}`; define(await call('salvar', { nome: n, modelo: o.modelo(), novo: true, ...comS() })); limpar(); await o.aoAbrir?.(); };
  cmds([
    ['novo', 'Novo', 'document_add', async () => { if (!await seguro()) return; const m = await o.novo(); if (m) await novo(m); }, { key: 'ctrl+alt+n' }],
    ['abrir', 'Abrir', 'folder_open', dlgAbrir, { key: 'ctrl+o' }], ['importar', 'Do computador', 'arrow_import', importar], ['salvar', 'Salvar', 'save', () => salvar(false), { key: 'ctrl+s' }],
    ['salvar-como', 'Salvar como', 'save_edit', async () => { const r = await dialog({ title: 'Salvar como', fields: [{ name: 'nome', label: 'Nome do arquivo', value: st.nome ? st.titulo : '' }], ok: 'Salvar' }); if (!r?.nome.trim()) return; const n = r.nome.trim(); const { arquivos } = await call('listar'); if (arquivos.some(a => a.nome.toLowerCase() === n.toLowerCase()) && !await so.confirm(`Substituir "${n}"?`)) return; /* um salvamento automático no meio devolveria o nome antigo */ clearTimeout(timer); while (salvando) await salvando.catch(() => {}); define(await call('salvar', { nome: n, modelo: o.modelo(), forcar: true, ...comS() })); st.editaModelo = null; leitura(false); limpar(); toast('Salvo em ' + n); }, { key: 'f12' }],
    ['renomear', 'Renomear', 'rename', async () => { if (!st.nome) await salvar(true).then(() => st.nome || salvar(false)); const r = await dialog({ title: 'Renomear', fields: [{ name: 'novo', label: 'Novo nome', value: st.titulo }] }); if (!r?.novo.trim() || r.novo === st.titulo) return; if (st.sujo) await salvar(true); const x = await call('renomear', { nome: st.nome, novo: r.novo }); st.nome = x.nome; st.titulo = r.novo; st.versao = (await call('versao', { nome: x.nome })).versao; mostra(); }],
    ['salvamento-auto', 'Salvar sozinho', 'save_sync', () => { st.auto = !st.auto; if (st.auto && st.sujo) marcar(); toast(st.auto ? 'Salvamento automático ligado' : 'Salvamento automático desligado'); }, { checked: () => st.auto }],
    ...o.exporta.map(([f, rot, ic]) => ['exportar-' + f, rot, ic, async () => { const op = await o.opcoesExportar?.(f); if (op === false) return; const cif = st.senha && CIFRAM.has(f); const r = await call('exportar', { modelo: o.modelo(), formato: f, ...(cif ? comS() : {}), ...op }); baixar(st.titulo, r.dados, r.ext); toast(`${st.titulo}.${r.ext} exportado${st.senha && !cif && !op?.senha ? ': esta cópia sai sem a senha' : ''}`); }]),
    ['imprimir', 'Imprimir', 'print', async () => { const op = await o.opcoesExportar?.('pdf', true); if (op === false) return; const v = o.previa ? await verPrevia({ modelo: o.modelo(), ...op }, o.impressora ? await call('imprimir', {}).catch(() => null) : null) : {}; if (!v) return; if (v.impressora) { const r = await call('imprimir', { modelo: o.modelo(), ...op, impressora: v.impressora }); toast(`${r.paginas} ${r.paginas === 1 ? 'folha enviada' : 'folhas enviadas'} para ${v.impressora}`); return; } const r = await call('exportar', { modelo: o.modelo(), formato: 'pdf', ...op }); await verPdf('Imprimir', r.dados, st.titulo); }, { key: 'ctrl+p' }],
  ]);
// Confere a versão no disco a cada aviso do núcleo e, por garantia, a cada 3 s: um aviso que chega no meio
  // de outra chamada é engolido pelo núcleo, e a mudança feita pelo Claude passaria despercebida.
  let conferindo = false;
  const fora = async () => {
    if (conferindo || salvando || !st.nome || aviso) return; conferindo = true;
    try {
      const nome = st.nome, { versao } = await call('versao', { nome }); if (!versao || versao === st.versao || salvando || nome !== st.nome || o.ocupado?.()) return;
      if (st.sujo) return void (await junta(true) || conflito()); const r = await call('abrir', { nome, ...comS() }); if (nome !== st.nome || salvando) return; if (st.sujo || o.ocupado?.()) return void (st.sujo && (await junta(true) || conflito())); poeBase(r.modelo);
      o.carregar(r.modelo, true); define(r); toast('Documento atualizado por fora');
    } catch { /* tenta de novo no próximo ciclo */ } finally { conferindo = false; }
  };
  /** Arquivo aberto pelo Explorador ou por outro app: o formato do app abre no lugar; os outros viram documento novo. */
  const inicial = async (cam = so.arquivoInicial()) => { if (!cam) return; try { if (cam.toLowerCase().endsWith('.' + o.ext)) await abrir(cam); else await traz(cam.split(/[\\/]/).pop(), { caminho: cam }); } catch (e) { toast(e.message, 'error'); } }; window.__off.inicial = inicial;
  so.onExternalChange(fora); setInterval(fora, 3000);
  const grupos = [{ label: 'Arquivo', items: ['novo', 'abrir', 'importar', 'renomear'] }, { label: 'Salvar', items: ['salvar', 'salvar-como', 'salvamento-auto'] }, { label: 'Exportar', items: [...o.exporta.map(e => 'exportar-' + e[0]), 'imprimir'] }];
  const api = { st, modelo: () => o.modelo(), define, limpar, mostra, leitura, comSenha, traz, grupos, marcar, salvar, abrir, seguro, novo, abreNovo: async m => { await novo(m); marcar(); }, inicio: async sh => { st.shell = sh; const q = new URLSearchParams(location.search).get('arquivo'); if (q) await abrir(q).catch(e => toast(e.message, 'error')); else await inicial(); mostra(); } }; return api;
};
export const galeria = async (titulo, itens) => { let r = null, d; const sem = t => t.normalize('NFD').replace(/[\u0300-\u036f]/g, '').toLowerCase(), cats = [...new Set(itens.map(m => m.cat).filter(Boolean))], bs = itens.map(m => el('button', { type: 'button', 'data-modelo-id': m.id, onclick: () => { r = m.id; d.close(); } }, icon(m.icon ?? 'document'), m.nome)); const vazio = el('p', { hidden: '' }, 'Nenhum modelo com esse nome.'), busca = el('input', { class: 'input', type: 'search', placeholder: 'Procurar modelos', 'aria-label': 'Procurar modelos', oninput: () => filtra() }), cat = el('select', { class: 'input', 'aria-label': 'Categoria', onchange: () => filtra() }, el('option', { value: '' }, 'Todas as categorias'), ...cats.map(c => el('option', { value: c }, c))), filtra = () => { let n = 0; const q = sem(busca.value.trim()); itens.forEach((m, i) => { const ok = (!cat.value || m.cat === cat.value) && q.split(/\s+/).every(x => sem(m.nome + ' ' + (m.cat ?? '')).includes(x)); bs[i].hidden = !ok; n += ok; }); vazio.hidden = n > 0; };
  const p = dialog({ title: titulo, body: el('div', {}, cats.length ? el('div', { class: 'fila', style: 'margin-bottom:10px' }, busca, cat) : null, el('div', { class: 'modelos' }, ...bs), vazio), ok: 'Cancelar', cancel: null }); d = [...document.querySelectorAll('dialog')].pop(); await p; return r; };

// ---------- IA local ----------
/** o: {selecao(): texto, tudo(): texto, inserir(texto), substituir(texto), extras: [[rótulo, instrução]]} */
export const ia = o => {
  const ped = el('textarea', { class: 'input', rows: 3, placeholder: 'Peça algo à IA local…', 'aria-label': 'Pedido à IA' }), res = el('div', { class: 'ia-res', 'aria-live': 'polite', 'aria-label': 'Resposta da IA' }); let ult = '';
  const pede = async instr => { if (!instr.trim()) return; const tx = (await o.selecao()) || await o.tudo(); res.textContent = 'Pensando…'; try { const r = await call('ia', { instrucao: instr, texto: tx }); ult = r.texto; res.textContent = r.texto + (r.cortado ? '\n\n(texto longo: só o começo foi lido)' : ''); } catch (e) { ult = ''; res.textContent = e.message; throw e; } };
  const bt = (t, f) => el('button', { class: 'btn', type: 'button', onclick: () => Promise.resolve(f()).catch(e => toast(e.message, 'error')) }, t);
  register({ id: 'ia', label: 'Assistente', icon: 'sparkle', run: () => { if (temPainel('ia')) return fechaPainel('ia'); painel('ia', 'Assistente (IA local)', el('div', { style: 'display:grid;gap:8px' }, el('small', {}, 'Usa a seleção; sem seleção, o documento inteiro. Nada sai deste computador.'),
    el('div', { style: 'display:flex;flex-wrap:wrap;gap:4px' }, ...[['Resumir', 'Resuma o texto em poucos tópicos.'], ['Reescrever', 'Reescreva o texto de forma mais clara, mantendo o sentido.'], ['Corrigir', 'Corrija a ortografia e a gramática do texto e devolva só o texto corrigido.'], ...(o.extras ?? [])].map(([t, i]) => bt(t, () => pede(i)))),
    ped, bt('Enviar', () => pede(ped.value)), res, el('div', { class: 'fila' }, bt('Inserir', () => ult && o.inserir(ult)), o.substituir ? bt('Substituir seleção', () => ult && o.substituir(ult)) : null))); }, checked: () => temPainel('ia') });
  return { label: 'IA local', items: [grande('ia')] };
};
export const formata = (n, d = 2) => Number(n).toLocaleString('pt-BR', { maximumFractionDigits: d });
export { so, el, icon, register, button, call, toast, dialog };

// O atalho global do núcleo ouve a janela inteira. Dentro de diálogo nada vai para o documento; em campo de texto, as teclas de edição são do campo.
document.addEventListener('keydown', e => {
  const t = e.target; if (!t?.closest || t.closest('[data-atalhos]')) return; if (t.closest('dialog')) return e.stopPropagation();
  if (t.matches('input:not([type=checkbox]):not([type=radio]):not([type=range]), textarea, select') && ((e.ctrlKey || e.metaKey) && !e.altKey && /^[zyxcvabiu]$/i.test(e.key) || ['Delete', 'Backspace', 'Home', 'End', 'Enter', 'Escape'].includes(e.key) && !e.ctrlKey)) e.stopPropagation();
});
// O menu do núcleo só passa a ouvir cliques um instante depois de abrir; com a máquina cheia, um clique rápido escolhia o item e deixava o menu na tela.
addEventListener('click', e => { const m = e.target.closest?.('.menu'); if (m && e.target.closest('button')) setTimeout(() => m.remove()); });
/** Fontes que vieram dentro do arquivo aberto passam a valer na tela; nada é instalado. Devolve quantas chegaram. */
let nFontes = 0;
export const fontesDoArquivo = async () => { const v = await call('fontes_arquivo', { tem: nFontes }); nFontes += v.length; for (const f of v) { try { const x = new FontFace(f.nome, bytes(f.dados), { weight: f.neg ? '700' : '400', style: f.ita ? 'italic' : 'normal' }); await x.load(); document.fonts.add(x); } catch { /* fonte que o navegador recusa: fica a parecida */ } } return v.length; };
// A altura da faixa não muda de guia para guia (a página não pula) e o que não cabe rola por setas nas pontas ou pela roda do mouse.
const firmaFaixa = () => {
  const f = document.querySelector('.ribbon'); if (!f || f.dataset.firme) return; f.dataset.firme = 1; const alts = new Map(); const anda = s => f.scrollBy({ left: s * f.clientWidth * .7, behavior: 'smooth' });
  const seta = s => el('button', { type: 'button', class: 'faixa-seta', tabindex: -1, hidden: true, title: s < 0 ? 'Rolar a faixa para a esquerda' : 'Rolar a faixa para a direita', 'aria-label': s < 0 ? 'Rolar a faixa para a esquerda' : 'Rolar a faixa para a direita', onclick: () => anda(s) }, icon(s < 0 ? 'chevron_left' : 'chevron_right'));
  const e = seta(-1), d = seta(1); document.body.append(e, d);
  const ve = () => { 
    // A altura é a da guia mais alta. Cada guia é medida de novo sempre que aparece: uma medida tirada no meio da montagem não fica.
    const mn = f.style.minHeight; f.style.minHeight = ''; const h = f.getBoundingClientRect().height, g = document.querySelector('.tabs .tab[aria-selected=true]')?.textContent ?? ''; if (h) { alts.set(g, h); for (const k of alts.keys()) if (alts.get(k) > h * 1.6) alts.delete(k); } f.style.minHeight = h ? Math.max(...alts.values()) + 'px' : mn; const b = f.getBoundingClientRect(); const pos = (n, on, x) => { n.hidden = !on || !b.height; if (!n.hidden) Object.assign(n.style, { left: x + 'px', top: b.top + 'px', height: b.height + 'px' }); }; pos(e, f.scrollLeft > 2, b.left); pos(d, f.scrollLeft + f.clientWidth < f.scrollWidth - 2, b.right - 20); };
  f.addEventListener('scroll', ve, { passive: true }); f.addEventListener('wheel', ev => { if (ev.deltaX || ev.ctrlKey || f.scrollWidth <= f.clientWidth) return; ev.preventDefault(); f.scrollLeft += ev.deltaY; }, { passive: false });
  let vez = 0, dep = 0; const jaVe = () => { cancelAnimationFrame(vez); vez = requestAnimationFrame(ve); clearTimeout(dep); dep = setTimeout(ve, 300); }; addEventListener('load', () => setTimeout(ve, 100)); new MutationObserver(jaVe).observe(f, { childList: true, subtree: true, characterData: true, attributes: true, attributeFilter: ['hidden', 'class'] }); document.fonts?.ready.then(jaVe); new ResizeObserver(ve).observe(f); addEventListener('resize', ve); ve();
};
if (typeof document !== 'undefined') { const o = new MutationObserver(() => { if (document.querySelector('.ribbon')) { o.disconnect(); firmaFaixa(); } }); o.observe(document.documentElement, { childList: true, subtree: true }); if (document.querySelector('.ribbon')) { o.disconnect(); firmaFaixa(); } }
