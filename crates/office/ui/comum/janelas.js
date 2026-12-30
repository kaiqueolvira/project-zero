// Janelas do mesmo pacote: outra janela do arquivo, organizar, lado a lado e alternar. Vale para todos os apps de documento.
import { so, el, call, toast, dialog, cmds, drop } from './comum.js';
export const registraJanelas = o => {
  const acha = async () => (await call('janelas', {})).janelas;
  const organiza = acao => async () => { const r = await call('janelas', { acao }); toast(r.janelas.length > 1 ? 'Janelas organizadas' : 'Só há uma janela aberta'); return r; };
  cmds([
    ['nova-janela', 'Nova janela deste arquivo', 'window_new', async () => { if (o.st.sujo || !o.st.nome) await so.run('salvar'); if (!o.st.nome) return; const { pasta } = await call('listar'), n = o.st.nome; await so.abrirArquivo(/^([a-z]:|\\\\)/i.test(n) ? n : `${pasta}\\${n}.${o.ext}`); }],
    ['jan-organizar', 'Organizar todas', 'window_multiple', organiza('organizar')], ['jan-empilhar', 'Uma embaixo da outra', 'split_horizontal', organiza('empilhar')], ['jan-lado', 'Duas janelas lado a lado', 'split_vertical', organiza('lado')], ['jan-cascata', 'Em cascata', 'window_multiple', organiza('cascata')],
    ['jan-alternar', 'Alternar janelas', 'window_multiple_swap', async () => { const v = await acha(); let d; const l = el('div', { class: 'lista', id: 'janelas-lista' }, ...(v.length ? v.map(j => el('button', { type: 'button', class: 'btn', onclick: async () => { d.close(); await call('janelas', { acao: 'focar', id: j.id }).catch(e => toast(e.message, 'error')); } }, j.titulo)) : [el('p', {}, 'Nenhuma outra janela aberta.')])); const p = dialog({ title: 'Alternar janelas', body: l, ok: 'Fechar', cancel: null }); d = [...document.querySelectorAll('dialog')].pop(); await p; }],
    ['jan-ocultar', 'Ocultar esta janela', 'eye_off', async () => { if (o.st.sujo && o.st.nome) await so.run('salvar'); await call('janelas', { acao: 'ocultar' }); }],
    ['jan-reexibir', 'Reexibir janela…', 'eye', async () => { const v = (await call('janelas', {})).ocultas ?? []; if (!v.length) return toast('Nenhuma janela oculta'); const r = await dialog({ title: 'Reexibir janela', fields: [{ name: 'j', label: 'Janela', options: v.map(j => ({ value: String(j.id), label: j.titulo })) }], ok: 'Reexibir' }); if (r) await call('janelas', { acao: 'reexibir', id: +r.j }); }],
  ]);
  drop('janelas', 'Janelas', 'window_multiple', ['nova-janela', '-', 'jan-organizar', 'jan-lado', 'jan-empilhar', 'jan-cascata', '-', 'jan-ocultar', 'jan-reexibir', '-', 'jan-alternar', ...(o.extras ?? [])]);
};
