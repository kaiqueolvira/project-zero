// Estado comum das áreas da Agenda.
import * as C from './comum.js';
const { el, call } = C;
export const S = { pastas: [], calendarios: [], categorias: [], regras: [], assinaturas: [], listas: [], modelos: [], etapas: [], pesquisas: [], visoes: [], formularios: [], config: {} };
/** Pontos onde outras partes acrescentam coisas à tela. */
export const gancho = Object.fromEntries(['leitura', 'topo', 'mensagem', 'selos', 'botoes', 'saida', 'filtros', 'busca', 'evento', 'convidados', 'dia', 'calendario'].map(k => [k, []])); export const dos = (k, ...a) => gancho[k].flatMap(f => f(...a) ?? []).filter(Boolean);
export const areas = {}; export let area = 'email';
export const estado = async () => { Object.assign(S, await call('estado')); S.piso = Math.min(S.piso ?? Infinity, S.pastas.find(p => p.id === 'entrada')?.novos ?? 0); document.body.classList.toggle('msg-escura', S.config.tema_msg === false); return S; };
export const recarregar = async () => { await estado(); await areas[area].carregar(); titulo(); situar(); };
let app; export const comShell = a => { app = a; };
export const NOMES = { email: 'E-mail', calendario: 'Calendário', contatos: 'Contatos', tarefas: 'Tarefas', notas: 'Anotações', organizar: 'Organizar', planos: 'Planos' };
const titulo = () => app?.setTitle(NOMES[area]);
export const situacao = {}; export const situar = () => app?.setStatus(situacao[area]?.() ?? '');
export const caixa = el('div', { class: 'areas' });
export const abas = []; export const ver = async (a, aba = true) => { area = a; for (const [k, v] of Object.entries(areas)) v.tela.hidden = k !== a; document.body.dataset.area = a; if (aba) app?.showTab(abas.indexOf(a)); await recarregar(); };
export const cat = i => S.categorias.find(c => c.id === i), pasta = i => S.pastas.find(p => p.id === i), calDe = i => S.calendarios.find(c => c.id === i);
export const pillCat = i => el('span', { class: 'pill', style: `--c:${cat(i)?.cor}` }, cat(i)?.nome ?? '');
export const R = (id, label, icon, run, o = {}) => C.register({ id, label, icon, run, ...o });
export const cfg = async a => { try { await call('config', a); } finally { await recarregar(); } };
export const nome = t => (t || '').replace(/\s*<[^>]*>/, '').replace(/^"|"$/g, '') || '(sem remetente)', ender = t => (/<([^>]+)>/.exec(t ?? '')?.[1] ?? t ?? '').trim().toLowerCase();
export const tam = n => n >= 1 << 30 ? (n / (1 << 30)).toFixed(1).replace('.', ',') + ' GB' : n >= 1 << 20 ? (n / (1 << 20)).toFixed(1).replace('.', ',') + ' MB' : Math.max(1, Math.ceil((n || 0) / 1024)) + ' KB';
const p2 = n => String(n).padStart(2, '0');
/** Datas e horas no formato escolhido nas opções. */
export const dataFmt = (d, ano = true) => { const [a, m, x] = d.slice(0, 10).split('-'), f = S.config.data; return f === 'ymd' ? (ano ? `${a}-${m}-${x}` : `${m}-${x}`) : f === 'mdy' ? `${m}/${x}${ano ? '/' + a : ''}` : `${x}/${m}${ano ? '/' + a : ''}`; };
export const horaFmt = h => { h = h.slice(-5); if (S.config.hora !== '12') return h; const n = +h.slice(0, 2); return `${n % 12 || 12}:${h.slice(3)} ${n < 12 ? 'AM' : 'PM'}`; };
/** Dia da semana inicial: 0 domingo, 1 segunda, 6 sábado. */
export const inicioSem = d => C.mais(d, -((C.dia(d).getDay() - (+S.config.semana || 0) + 7) % 7));
export const grade = s => { const d = C.dia(s); d.setDate(1); const i = inicioSem(C.iso(d)); return Array.from({ length: 42 }, (_, n) => C.mais(i, n)); };
export const uteis = () => S.config.dias_uteis?.length ? S.config.dias_uteis.map(Number) : [1, 2, 3, 4, 5];
/** Número da semana conforme a regra escolhida. */
export const numSemana = d => { const r = S.config.primeira_semana ?? 'janeiro1', ini = inicioSem(d), prim = a => { const j = `${a}-01-01`, s = inicioSem(j); const n = 7 - Math.round((C.dia(j) - C.dia(s)) / 864e5); return r === 'janeiro1' || r === 'quatro_dias' && n >= 4 || r === 'completa' && n === 7 ? s : C.mais(s, 7); }; const a = +C.mais(ini, 6).slice(0, 4); let b = prim(a); if (ini < b) b = prim(a - 1); return Math.round((C.dia(ini) - C.dia(b)) / 6048e5) + 1; };
export const opcoes = (l, vazio) => [...(vazio != null ? [{ value: '', label: vazio }] : []), ...l.map(x => ({ value: x.id, label: x.nome }))];
/** Pastas em árvore, com recuo no nome, para listas de escolha. */
export const arvore = (fora = []) => { const o = []; const d = (p, n) => S.pastas.filter(x => (x.pai ?? null) === p && !fora.includes(x.id)).forEach(x => { o.push({ ...x, n }); d(x.id, n + 1); }); d(null, 0); for (const x of S.pastas) if (x.pai && !S.pastas.some(y => y.id === x.pai) && !fora.includes(x.id)) o.push({ ...x, n: 0 }); return o; };
export const opPastas = (vazio, fora = ['rascunhos', 'adiados']) => [...(vazio != null ? [{ value: '', label: vazio }] : []), ...arvore(fora).map(p => ({ value: p.id, label: '\u2003'.repeat(p.n) + p.nome }))];
// Sons curtos feitos aqui mesmo, sem arquivo.
export const tocar = (tipo = 'novo') => { window.__sons = [...(window.__sons ?? []), tipo]; if (window.SO.headless) return; try { const a = new AudioContext(), o = a.createOscillator(), g = a.createGain(); o.frequency.value = { novo: 660, lembrete: 880, regra: 520 }[tipo] ?? 600; g.gain.setValueAtTime(.08, a.currentTime); g.gain.exponentialRampToValueAtTime(.0001, a.currentTime + .5); o.connect(g).connect(a.destination); o.start(); o.stop(a.currentTime + .5); o.onended = () => a.close(); } catch { } };
/** Conteúdo de um arquivo escolhido, ou o caminho do que veio com a janela. */
export const entra = async f => f.caminho ? { caminho: f.caminho } : { nome: f.name, base64: await C.paraB64(f) };
