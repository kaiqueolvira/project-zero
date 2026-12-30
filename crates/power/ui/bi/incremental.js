// Atualização incremental de uma tabela: quanto guardar, quanto reler e as partes que já existem.
import { el, cmd, form, toast, pl, val } from './pw.js';
import { E } from './estado.js';
import { R, carregar } from './bi.js';

const UN = [['dia', 'Dias'], ['mes', 'Meses'], ['trimestre', 'Trimestres'], ['ano', 'Anos']].map(([value, label]) => ({ value, label }));
const deConsulta = () => (E.doc?.consultas ?? []).filter(q => q.carregar !== false && q.fonte?.tipo !== 'parametro').map(q => q.nome);
cmd('incremental', 'Atualização incremental', 'arrow_sync_circle', async () => {
  const ts = deConsulta(); let t = ts.includes(E.tab) ? E.tab : null;
  if (!t) { const r = await form({ titulo: 'Atualização incremental', corpo: el('p', {}, 'Guarda a tabela em partes por data e relê só as mais recentes.'), campos: [{ nome: 't', rotulo: 'Tabela', tipo: 'opcao', opcoes: ts }], ok: 'Continuar' }); if (!r) return; t = r.t; }
  const x = await R('incremental_ver', { tabela: t }), p = x.politica ?? {}; if (!x.datas.length) { toast('Esta tabela não tem coluna de data.', 'error'); return; } const ps = p.partes ?? [];
  const corpo = el('div', {}, el('p', {}, x.filtro_pronto ? 'A consulta já filtra por RangeStart e RangeEnd.' : 'Vou criar os parâmetros RangeStart e RangeEnd e filtrar a consulta por eles.'), x.consulta_mudou ? el('p', { class: 'erro' }, 'A consulta mudou depois da última carga. Ao aplicar, tudo é lido de novo.') : null,
    ps.length ? el('details', { class: 'inc-partes' }, el('summary', {}, `${pl(ps.length, 'parte')} guardadas`), el('table', { class: 'grade' }, el('thead', {}, el('tr', {}, el('th', {}, 'De'), el('th', {}, 'Até'), el('th', { class: 'num' }, 'Linhas'), el('th', {}, 'Lida em'))), el('tbody', {}, ps.map(k => el('tr', {}, el('td', {}, val(k.de)), el('td', {}, val(k.ate)), el('td', { class: 'num' }, k.linhas.toLocaleString('pt-BR')), el('td', {}, val(k.quando))))))) : null);
  const r = await form({ titulo: `Atualização incremental: ${t}`, larga: true, corpo, ok: 'Aplicar', conferir: v => R('incremental_salvar', { tabela: t, ...v }), campos: [
    ...(x.filtro_pronto ? [] : [{ nome: 'coluna', rotulo: 'Coluna de data', tipo: 'opcao', opcoes: x.datas }]),
    { nome: 'guardar', rotulo: 'Guardar dos últimos', tipo: 'numero', min: 1, valor: p.guardar ?? 5 }, { nome: 'guardar_unidade', rotulo: 'Unidade guardada', tipo: 'opcao', opcoes: UN, valor: p.guardar_unidade ?? 'ano' },
    { nome: 'atualizar', rotulo: 'Reler os últimos', tipo: 'numero', min: 1, valor: p.atualizar ?? 10 }, { nome: 'atualizar_unidade', rotulo: 'Unidade relida', tipo: 'opcao', opcoes: UN, valor: p.atualizar_unidade ?? 'dia' },
    { nome: 'tempo_real', rotulo: 'Trazer os dados mais novos ao vivo, sem esperar a atualização', tipo: 'check', valor: p.tempo_real, se: v => !v.so_completos }, { nome: 'so_completos', rotulo: 'Atualizar só períodos completos', tipo: 'check', valor: p.so_completos },
    { nome: 'detectar', rotulo: 'Detectar alterações pela coluna', tipo: 'opcao', opcoes: [{ value: '', label: 'Não detectar' }, ...x.datas], valor: p.detectar ?? '' },
    ...(x.politica ? [{ nome: 'tudo', rotulo: 'Ler tudo de novo agora', tipo: 'check' }, { nome: 'excluir', rotulo: 'Desligar a atualização incremental', tipo: 'check' }] : [])] });
  if (!r) return; await carregar(); toast(r.partes ? `${pl(r.partes, 'parte')} · ${pl(r.linhas, 'linha')} · ${r.lidas} lidas agora` : 'Atualização incremental desligada', 'success');
}, { enabled: () => !!E.nome && deConsulta().length > 0 });
