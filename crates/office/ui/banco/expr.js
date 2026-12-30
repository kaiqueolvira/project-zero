// Construtor de expressões: árvore de elementos, ajuda dos argumentos e sugestões ao digitar.
import { so, el, icon, dialog, toast } from '/banco/_c/comum.js';
import { B } from './base.js';
/** [nome, argumentos, o que faz, categoria]. São as funções que o motor conhece. */
export const FUNS = `HOJE||Data de hoje|Data e hora
AGORA||Data e hora de agora|Data e hora
ANO|data|Ano da data|Data e hora
MES|data|Mês, de 1 a 12|Data e hora
DIA|data|Dia do mês|Data e hora
HORA|hora|Hora, de 0 a 23|Data e hora
MINUTO|hora|Minutos|Data e hora
SEGUNDO|hora|Segundos|Data e hora
DIASEMANA|data|Dia da semana: 1 é domingo|Data e hora
NOMEDIA|número|Nome do dia da semana|Data e hora
NOMEMES|mês|Nome do mês|Data e hora
TRIMESTRE|data|Trimestre, de 1 a 4|Data e hora
DATA|ano; mês; dia|Monta uma data|Data e hora
HORARIO|hora; minuto; segundo|Monta uma hora|Data e hora
SOMADATA|"d" "m" "a" "s" "h" "n"; quantidade; data|Soma um intervalo à data|Data e hora
DIFDATA|"d" "m" "a" "s" "h" "n"; início; fim|Diferença entre duas datas|Data e hora
PARTEDATA|parte; data|Uma parte da data|Data e hora
DATAVALOR|texto|Texto para data|Data e hora
MAIUSCULA|texto|Passa para maiúsculas|Texto
MINUSCULA|texto|Passa para minúsculas|Texto
PROPRIA|texto|Primeira letra de cada palavra em maiúscula|Texto
CONVTEXTO|texto; 1 maiúsculas, 2 minúsculas, 3 nomes|Converte as letras|Texto
ESQUERDA|texto; quantos|Primeiras letras|Texto
DIREITA|texto; quantos|Últimas letras|Texto
MEIO|texto; início; quantos|Pedaço do texto|Texto
TAMANHO|texto|Quantidade de letras|Texto
LOCALIZAR|texto; procurado|Posição do procurado; 0 quando não há|Texto
InStrRev|texto; procurado|Posição da última ocorrência|Texto
REPLACE|texto; de; para|Troca um trecho|Texto
ARRUMAR|texto|Tira os espaços que sobram|Texto
REPETIR|quantos; letra|Repete uma letra|Texto
INVERTER|texto|De trás para a frente|Texto
SEMACENTO|texto|Sem acento e em minúsculas|Texto
CODIGO|letra|Número da letra|Texto
CARACT|número|Letra do número|Texto
FORMATO|valor; "formato"|Valor como texto: "moeda", "0,00", "dd/mm/aaaa"|Texto
SEMFORMATO|texto|Texto rico sem a formatação|Texto
ABS|número|Valor sem sinal|Matemática
INTEIRO|número|Inteiro igual ou menor|Matemática
TRUNCAR|número|Corta as casas decimais|Matemática
ARRED|número; casas|Arredonda|Matemática
RAIZ|número|Raiz quadrada|Matemática
SINAL|número|-1, 0 ou 1|Matemática
ALEATORIO||Número entre 0 e 1|Matemática
Exp|número|e elevado ao número|Matemática
Log|número|Logaritmo natural|Matemática
Sin|radianos|Seno|Matemática
Cos|radianos|Cosseno|Matemática
Tan|radianos|Tangente|Matemática
Atn|número|Arco tangente|Matemática
FAIXA|número; início; fim; largura|Faixa em que o número cai|Matemática
SE|condição; se verdade; se falso|Escolhe entre dois valores|Lógica
NZ|valor; no lugar do vazio|Troca o vazio por outro valor|Lógica
ENULO|valor|1 quando está vazio|Lógica
ENUMERO|valor|1 quando é número|Lógica
EDATA|valor|1 quando é data|Lógica
ALTERNAR|condição; valor; condição; valor…|Valor da primeira condição verdadeira|Lógica
ESCOLHER|posição; valor 1; valor 2…|Valor daquela posição|Lógica
VALOR|texto|Texto para número|Conversão
CInt|valor|Para inteiro|Conversão
CDbl|valor|Para decimal|Conversão
CStr|valor|Para texto|Conversão
CDate|valor|Para data|Conversão
PGTO|taxa; períodos; valor presente; valor futuro; tipo|Prestação do financiamento|Financeiras
VP|taxa; períodos; prestação; valor futuro; tipo|Valor presente|Financeiras
VF|taxa; períodos; prestação; valor presente; tipo|Valor futuro|Financeiras
NPer|taxa; prestação; valor presente; valor futuro; tipo|Quantos períodos|Financeiras
TAXA|períodos; prestação; valor presente; valor futuro|Taxa do período|Financeiras
IPGTO|taxa; período; períodos; valor presente|Juros de uma prestação|Financeiras
PPGTO|taxa; período; períodos; valor presente|Amortização de uma prestação|Financeiras
VPL|taxa; fluxo 1; fluxo 2…|Valor presente líquido|Financeiras
TIR|fluxo 1; fluxo 2…|Taxa interna de retorno|Financeiras
SOMA|expressão|Soma do grupo|Agregadas
MEDIA|expressão|Média do grupo|Agregadas
CONTAR|expressão|Quantos preenchidos no grupo|Agregadas
MAXIMO|expressão|Maior do grupo|Agregadas
MINIMO|expressão|Menor do grupo|Agregadas
MEDIANA|expressão|Mediana do grupo|Agregadas
DESVPAD|expressão|Desvio padrão da amostra|Agregadas
VARIANCIA|expressão|Variância da amostra|Agregadas
PRIMEIRO|expressão|Primeiro do grupo|Agregadas
ULTIMO|expressão|Último do grupo|Agregadas
DLookup|"campo"; "tabela"; "condição"|Um valor de outra tabela|Domínio
DSum|"campo"; "tabela"; "condição"|Soma em outra tabela|Domínio
DCount|"*"; "tabela"; "condição"|Conta em outra tabela|Domínio
DAvg|"campo"; "tabela"; "condição"|Média em outra tabela|Domínio
DMax|"campo"; "tabela"; "condição"|Maior em outra tabela|Domínio
DMin|"campo"; "tabela"; "condição"|Menor em outra tabela|Domínio`.split('\n').map(l => l.split('|'));
const plano = s => s.normalize('NFD').replace(/[\u0300-\u036f]/g, '').toLowerCase();
/** Função em volta do cursor e o número do argumento. */
const dentro = s => { let p = 0, k = 0, asp = false; for (let i = s.length; i--;) { const c = s[i]; if (c === '"') asp = !asp; if (asp) continue; if (c === ')') p++; else if (c === '(') { if (!p) { const m = /([\wÀ-ú]+)$/.exec(s.slice(0, i)); return m && [m[1], k]; } p--; } else if (c === ';' && !p) k++; } return null; };
/** Liga sugestões e a ajuda dos argumentos a um campo de expressão. */
export const ajudaExpr = (t, campos = []) => {
  let S = null; const some = () => { S?.remove(); S = null; }; const mostra = () => {
    some(); const a = t.selectionStart, ini = t.value.slice(0, a); const m = /(\[[^\]]*|[A-Za-zÀ-ú_][\wÀ-ú]*)$/.exec(ini), cx = []; let ops = []; if (m && (m[1].length > 1 || m[1] === '[')) { const q = plano(m[1].replace('[', '')); ops = campos.filter(c => plano(c).startsWith(q)).map(c => [`[${c}]`, '']); if (m[1][0] !== '[') ops.push(...FUNS.filter(f => plano(f[0]).startsWith(q)).map(f => [f[0] + '(', f[2]])); ops = ops.slice(0, 9); }
    const d = dentro(ini), f = d && FUNS.find(f => plano(f[0]) === plano(d[0])); if (f) cx.push(el('div', { class: 'aj-a' }, f[0] + '(', ...f[1].split('; ').flatMap((x, i, v) => [i ? '; ' : '', i === Math.min(d[1], v.length - 1) ? el('b', {}, x) : x]), ')', el('small', {}, f[2])));
    if (!ops.length && !cx.length) return; let k = 0; const usa = i => { t.setRangeText(ops[i][0], a - m[1].length, a, 'end'); some(); t.dispatchEvent(new Event('input')); t.focus(); }; const R = t.getBoundingClientRect(); const ls = ops.map((o, i) => el('div', { role: 'option', 'aria-selected': String(!i), onpointerdown: e => { e.preventDefault(); usa(i); } }, o[0], o[1] ? el('small', {}, o[1]) : null)); S = el('div', { class: 'sug-l aj', role: 'listbox', style: `left:${R.left}px;top:${Math.min(innerHeight - 40, t.tagName === 'TEXTAREA' ? R.top + 6 + ini.split('\n').length * 21 : R.bottom)}px` }, ...cx, ...ls); S.anda = q => { k = (k + q + ls.length) % ls.length; ls.forEach((x, i) => x.setAttribute('aria-selected', String(i === k))); }; S.usa = ops.length ? () => usa(k) : null; (t.closest('dialog') ?? document.body).append(S);
  };
  t.addEventListener('input', mostra); t.addEventListener('click', mostra); t.addEventListener('blur', () => setTimeout(some, 150)); t.addEventListener('keydown', e => { if (!S) return; if (S.usa && (e.key === 'ArrowDown' || e.key === 'ArrowUp')) { e.preventDefault(); e.stopPropagation(); S.anda(e.key === 'ArrowDown' ? 1 : -1); } else if (S.usa && (e.key === 'Tab' || e.key === 'Enter')) { e.preventDefault(); e.stopPropagation(); S.usa(); } else if (e.key === 'Escape') { e.preventDefault(); e.stopPropagation(); some(); } }, true); return t;
};
/** Janela do construtor: elementos, categorias e valores, com a descrição do item. */
export const construtor = async (v, cols = [], extra = []) => {
  const t = el('textarea', { class: 'input', rows: 4, 'aria-label': 'Expressão', style: 'width:100%;font-family:Consolas,monospace' }); t.value = v ?? ''; const poe = s => { t.setRangeText(s, t.selectionStart, t.selectionEnd, 'end'); t.focus(); }; const ns = cols.map(c => c.nome ?? c); ajudaExpr(t, ns);
  const cat = [...new Set(FUNS.map(f => f[3]))]; const E = { Funções: Object.fromEntries(cat.map(c => [c, FUNS.filter(f => f[3] === c).map(f => [f[0], `${f[0]}(${f[1]})`, `${f[0]}(${f[1]})\n${f[2]}`])])), Campos: { 'Deste objeto': ns.map(n => [n, `[${n}]`, 'Campo ' + n]), ...(extra.length ? { Totais: extra.map(x => [x, x, x]) } : {}) }, 'Tabelas e consultas': Object.fromEntries(Object.entries(B.cols ?? {}).map(([k, cs]) => [k, cs.map(c => [c.nome, `[${k}].[${c.nome}]`, `${c.nome} de ${k}`])])), 'Formulários abertos': Object.fromEntries(B.vistas.filter(x => x.F).map(x => [x.nome, x.F.todos.filter(o => o.campo || o.nome).map(o => { const n = o.nome ?? o.campo; return [n, `[Formulários]![${x.nome}]![${n}]`, `Valor de ${n} no formulário ${x.nome}`]; })])), Constantes: { Valores: [['Nulo', 'Nulo', 'Sem valor'], ['Verdadeiro', 'Verdadeiro', 'Sim'], ['Falso', 'Falso', 'Não'], ['Texto vazio', '""', 'Texto sem letras']] }, Operadores: { Aritméticos: ['+', '-', '*', '/', '%'].map(x => [x, ` ${x} `, x]), Comparação: ['=', '<>', '<', '>', '<=', '>=', 'Entre', 'Como', 'Em'].map(x => [x, ` ${x} `, x]), Lógicos: ['E', 'OU', 'NÃO'].map(x => [x, ` ${x} `, x]), Texto: [['&', ' & ', 'Junta dois textos']] } };
  const desc = el('div', { class: 'desc', 'aria-live': 'polite' }, 'Escolha um elemento, uma categoria e um valor. Dois cliques colocam na expressão.'); const lista = (r, xs, ao, dbl) => { const n = el('div', { class: 'cx', role: 'listbox', 'aria-label': r }); n.poe = (xs, i = 0) => { n.replaceChildren(...xs.map((x, j) => el('button', { type: 'button', role: 'option', class: 'btn', 'aria-selected': String(j === i), title: x[1] ? x[1] : null, onclick: e => { n.querySelectorAll('[aria-selected=true]').forEach(y => y.setAttribute('aria-selected', 'false')); e.currentTarget.setAttribute('aria-selected', 'true'); ao(x); }, ondblclick: () => dbl?.(x) }, x[0]))); if (xs[i]) ao(xs[i], true); }; void xs; return n; };
  let el1 = null; const c3 = lista('Valores', [], (x, ini) => { if (!ini) desc.textContent = x[2]; }, x => { const f = FUNS.find(f => f[0] === x[0] && x[1].startsWith(f[0] + '(')); if (!f) return poe(x[1]); poe(f[0] + '()'); if (f[1]) { t.setSelectionRange(t.selectionStart - 1, t.selectionStart - 1); t.dispatchEvent(new Event('input')); } }); const c2 = lista('Categorias', [], x => c3.poe(E[el1][x[0]])); const c1 = lista('Elementos', [], x => { el1 = x[0]; const ks = Object.keys(E[el1]); if (ks.length) c2.poe(ks.map(k => [k])); else { c2.poe([]); c3.poe([]); } });
  const busca = el('input', { class: 'input', type: 'search', placeholder: 'Pesquisar função', 'aria-label': 'Pesquisar função', oninput: () => { const q = plano(busca.value); if (!q) return c1.poe(Object.keys(E).map(k => [k])); c3.poe(FUNS.filter(f => plano(f.join(' ')).includes(q)).map(f => [f[0], `${f[0]}(${f[1]})`, `${f[0]}(${f[1]})\n${f[2]}`])); } }); c1.poe(Object.keys(E).map(k => [k]), ns.length ? 1 : 0);
  const testa = el('button', { class: 'btn', type: 'button', onclick: async () => { const { chama } = await import('./base.js'); const r = (await chama('calcular', { valores: Object.fromEntries(ns.map(n => [n, null])), expressoes: { x: t.value || 'Nulo' } })).x; toast(r?.erro ? r.erro : 'A expressão está correta', r?.erro ? 'error' : undefined); } }, icon('checkmark_circle'), 'Verificar'); const r = await dialog({ title: 'Construtor de expressões', body: el('div', { class: 'constr' }, t, el('div', { class: 'fila' }, ...['+', '-', '*', '/', '&', '=', '<>', '>', '<', '(', ')', ' E ', ' OU '].map(x => el('button', { class: 'btn mini', type: 'button', onclick: () => poe(x) }, x.trim())), testa, busca), el('div', { class: 'tres' }, c1, c2, c3), desc) }); return r ? t.value.trim() : null;
};
void so;
