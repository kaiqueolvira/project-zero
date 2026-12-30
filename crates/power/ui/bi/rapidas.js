// Medida rápida: escolhe o cálculo e os campos, mostra a fórmula pronta e cria a medida.
import { el, cmd, form, call, toast, espera } from './pw.js';
import { E } from './estado.js';
import { R, carregar, contexto } from './bi.js';

const op = l => l.map(([value, label]) => ({ value, label })), ch = JSON.stringify;
let cat;
cmd('medida_rapida', 'Medida rápida', 'math_formula_sparkle', async () => {
  cat ??= await call('rapidas_tipos', {}); const c = contexto?.() ?? {}, tem = (v, k) => cat.tipos.find(t => t.tipo === v.tipo)?.campos.includes(k);
  const cols = E.mod.tabelas.flatMap(t => t.colunas.filter(x => !x.parte_de).map(x => ({ value: ch({ tabela: t.nome, coluna: x.nome }), label: `${t.nome} · ${x.nome}`, tipo: x.tipo })));
  const vals = [...E.mod.medidas.map(m => ({ value: ch({ medida: m.nome }), label: `[${m.nome}]` })), ...cols], datas = cols.filter(x => x.tipo.startsWith('data')), texto = cols.filter(x => x.tipo === 'texto');
  const num = cols.find(x => /inteiro|decimal|numero|moeda/.test(x.tipo)), ini = c.medida ? ch({ medida: c.medida }) : c.coluna ? ch({ tabela: c.tabela, coluna: c.coluna }) : (E.mod.medidas[0] ? vals[0] : num)?.value;
  const filtroVals = el('div', { class: 'multi', role: 'group', 'aria-label': 'Valores do filtro' }), marc = new Set(), prev = el('pre', { class: 'rapida-dax', 'aria-label': 'Fórmula', tabindex: 0 });
  const campoCol = v => vals.find(x => x.value === v) && !JSON.parse(v).medida;
  const monta = v => { const j = k => v[k] ? JSON.parse(v[k]) : undefined, x = { tipo: v.tipo, nome: v.nome, tabela: E.tab ?? E.mod.tabelas[0].nome, periodos: v.periodos, antes: v.antes, depois: v.depois, unidade: v.unidade, ordem: v.ordem, estrelas: v.estrelas, baixo: v.baixo, alto: v.alto, mostrar: v.mostrar }; for (const k of ['valor', 'valor2']) if (tem(v, k) && v[k]) x[k] = { ...j(k), ...(campoCol(v[k]) && v['r' + k] ? { agregacao: v['r' + k] } : {}) }; if (tem(v, 'categoria')) x.categoria = j('categoria'); if (tem(v, 'data')) x.data = j('data'); if (tem(v, 'filtro')) x.filtro = { ...j('filtro'), valores: [...marc] }; return x; };
  const resumo = (n, r, k) => ({ nome: n, rotulo: r, tipo: 'opcao', opcoes: [{ value: '', label: 'Automático' }, ...cat.resumos], se: v => tem(v, k) && campoCol(v[k]) }), nn = (nome, rotulo, valor, k = nome, extra = {}) => ({ nome, rotulo, tipo: 'numero', valor, se: v => tem(v, k), ...extra });
  const pronto = form({ titulo: 'Medida rápida', larga: true, ok: 'Adicionar', conferir: v => R('rapida_criar', monta(v)), campos: [
    { nome: 'tipo', rotulo: 'Cálculo', cria: () => { const s = el('select', { class: 'input', name: 'tipo', 'aria-label': 'Cálculo' }); for (const g of new Set(cat.tipos.map(t => t.grupo))) s.append(el('optgroup', { label: g }, cat.tipos.filter(t => t.grupo === g).map(t => el('option', { value: t.tipo }, t.nome)))); return { no: s, ler: () => s.value, i: s }; } },
    { nome: 'valor', rotulo: 'Valor base', tipo: 'opcao', opcoes: vals, valor: ini, se: v => tem(v, 'valor') }, resumo('rvalor', 'Resumir valor base por', 'valor'),
    { nome: 'valor2', rotulo: 'Segundo valor', tipo: 'opcao', opcoes: vals, valor: num?.value, se: v => tem(v, 'valor2') }, resumo('rvalor2', 'Resumir segundo valor por', 'valor2'),
    { nome: 'categoria', rotulo: 'Categoria', tipo: 'opcao', opcoes: cols, valor: texto[0]?.value, se: v => tem(v, 'categoria') }, { nome: 'data', rotulo: 'Data', tipo: 'opcao', opcoes: datas, se: v => tem(v, 'data') },
    { nome: 'filtro', rotulo: 'Coluna do filtro', tipo: 'opcao', opcoes: cols, valor: texto[0]?.value, se: v => tem(v, 'filtro') }, { nome: 'valores', rotulo: 'Valores do filtro', cria: () => ({ no: filtroVals, ler: () => [...marc] }), se: v => tem(v, 'filtro') },
    nn('periodos', 'Quantos períodos atrás', 1, 'periodos', { min: 1 }), { nome: 'unidade', rotulo: 'Período', tipo: 'opcao', opcoes: op([['mes', 'Meses'], ['dia', 'Dias'], ['trimestre', 'Trimestres'], ['ano', 'Anos']]), se: v => tem(v, 'unidade') }, nn('antes', 'Períodos antes', 1, 'antes', { min: 0 }), nn('depois', 'Períodos depois', 1, 'depois', { min: 0 }),
    { nome: 'ordem', rotulo: 'Direção', tipo: 'opcao', opcoes: op([['asc', 'Crescente'], ['desc', 'Decrescente']]), se: v => tem(v, 'ordem') }, nn('estrelas', 'Número de estrelas', 5, 'estrelas', { min: 1, max: 20 }), nn('baixo', 'Valor de nenhuma estrela', 0), nn('alto', 'Valor de todas as estrelas', 100), nn('mostrar', 'Quantos valores mostrar', 3, 'mostrar', { min: 1 }),
    { nome: 'nome', rotulo: 'Nome', dica: 'Automático' }, { nome: 'previa', rotulo: 'Fórmula', cria: () => ({ no: prev, ler: () => null }) }] });
  const d = [...document.querySelectorAll('dialog[open]')].at(-1), ler = () => Object.fromEntries([...d.querySelectorAll('[name]')].map(i => [i.name, i.type === 'number' ? (i.value === '' ? null : +i.value) : i.value])); let coluna, vez = 0;
  const valores = async v => { if (!tem(v, 'filtro') || coluna === v.filtro) return; coluna = v.filtro; marc.clear(); const r = await R('valores_campo', JSON.parse(v.filtro)).catch(() => ({ itens: [] })); filtroVals.replaceChildren(...r.itens.map(([x, rot]) => { const i = el('input', { type: 'checkbox', onchange: () => i.checked ? marc.add(x) : marc.delete(x) }); return el('label', {}, i, rot || '(Em branco)'); })); };
  const atualiza = async () => { const v = ler(), eu = ++vez; await valores(v); try { const r = await R('rapida_criar', { ...monta(v), so_formula: true }); if (eu !== vez) return; prev.textContent = r.formula; prev.classList.remove('erro'); d.querySelector('[name=nome]').placeholder = r.nome; } catch (e) { if (eu === vez) { prev.textContent = e.message; prev.classList.add('erro'); } } };
  const logo = espera(atualiza, 150); d.addEventListener('change', logo); d.addEventListener('input', logo); atualiza();
  const r = await pronto; if (r) { await carregar(); toast('Medida criada: ' + r.nome, 'success'); }
}, { enabled: () => !!E.nome && E.mod.tabelas.length > 0 });
