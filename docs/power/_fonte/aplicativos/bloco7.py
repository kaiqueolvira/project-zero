# Bloco 7: defeitos achados pelas provas de 30/12. Aplicado uma vez à cópia de trabalho.
W='target/apcopia/crates/power/'
def ed(p, trocas):
    s=open(W+p,encoding='utf8',newline='').read()
    for a,b in trocas:
        assert s.count(a)==1,(p,s.count(a),a[:90]); s=s.replace(a,b)
    open(W+p,'w',encoding='utf8',newline='').write(s)
ed('ui/apps/pintor.js',[("caixa.closest('.com-aparelho')","caixa.closest('.aparelho')")])
ed('ui/apps/mesa.js',[("i = l.findIndex(n => n.contains(document.activeElement)), n = l[(i + (s ? l.length - (i < 0 ? 0 : 1) : 1)) % l.length], f = n.matches('.mesa') ? n : $('textarea,input,select,button,[tabindex]', n);",
 "alvoR = q => q.matches('.mesa') ? q : [...q.querySelectorAll('textarea,input,select,button,[tabindex]')].find(y => !y.disabled && y.offsetParent), i = l.findIndex(n => n.contains(document.activeElement)); let j = i < 0 ? (s ? 0 : -1) : i, n, f; for (let v = 0; v < l.length && !f; v++) { j = (j + (s ? l.length - 1 : 1)) % l.length; n = l[j]; f = alvoR(n); } if (!f) return;")])
ed('ui/apps/apps.js',[("  const t = p.toLowerCase(), k = p.lastIndexOf('.'), o = [];\n","""  const t = p.toLowerCase(), k = p.lastIndexOf('.'), o = [];
  // First(tabela).col: a palavra sozinha não diz de quem é a coluna; o texto antes dela diz.
  const an = antes.slice(0, antes.length - p.length); if (p && an.endsWith(').')) { let n = 0, i = an.length - 2; for (; i >= 0; i--) { if (an[i] === ')') n++; else if (an[i] === '(' && --n === 0) break; } const dentro = an.slice(i + 1, -2), f = /(\\w+)$/.exec(an.slice(0, Math.max(i, 0)))?.[1]; if (['First', 'Last', 'LookUp', 'Index', 'Patch', 'Defaults'].includes(f)) { const tb = E.tabs.filter(x => [x.nome, x.rotulo, x.plural].some(q => q && new RegExp(`(^|[^\\\\p{L}\\\\d_])${q.replace(/[.*+?^${}()|[\\]\\\\]/g, '\\\\$&')}($|[^\\\\p{L}\\\\d_])`, 'u').test(dentro))); return colunasS('', tb.length ? tb : E.tabs).filter(x => x.busca.some(q => q.toLowerCase().startsWith(t))); } }
"""),
 ("colunasS = pre => { const m = new Map(); for (const t of E.tabs)","colunasS = (pre, ts = E.tabs) => { const m = new Map(); for (const t of ts)"),
 ("; void antes; return o.filter","; return o.filter")])
ed('ui/apps/estudio3.js',[("...ms.map(m => ({ value: m.id ?? m.nome, label: m.nome ?? m.titulo ?? m.id }))] }], ok: 'Criar', conferir: v => callEm('fluxos', 'criar', { nome: v.nome, ...(v.modelo ? { modelo: v.modelo } : {}) }) });",
 "...ms.map(m => ({ value: m.id ?? m.nome, label: m.nome ?? m.titulo ?? m.id }))] }, { nome: 'tabela', rotulo: 'Tabela do modelo', tipo: 'opcao', opcoes: [{ value: '', label: '(só alguns modelos usam)' }, ...E().tabs.map(x => ({ value: x.nome, label: x.rotulo }))] }], ok: 'Criar', conferir: v => { const m = ms.find(x => (x.id ?? x.nome) === v.modelo); if (m?.tabela && !v.tabela) throw new Error(`O modelo “${m.nome}” precisa de uma tabela`); return callEm('fluxos', 'criar', { nome: v.nome, ...(m ? { modelo: v.modelo } : {}), ...(m?.tabela ? { tabela: v.tabela } : {}) }); } });")])
ed('ui/dados/aplicativo.css',[(".media .grade td{padding-block:5px}",".media .grade td{padding-block:2px}")])
ed('ui/dados/aplicativo.js',[("call('resumo', { tabela: x.tabela, exibicao: f.exibicao,","call('resumo', { tabela: x.tabela, exibicao: f.exibicao, ...(f.busca ? { busca: f.busca } : {}),"),
 ("const comF = !!(S.busca || S.filtro); const bf = barraA.querySelector('[data-cmd=filtrar]'); if (bf) { bf.classList.toggle('com-filtro', comF); bf.setAttribute('aria-pressed', String(comF)); }","marcaF();"),
 ("  const topo = () => {","  const marcaF = () => { const comF = !!(S.busca || S.filtro), bf = barraA.querySelector('[data-cmd=filtrar]'); if (bf) { bf.classList.toggle('com-filtro', comF); bf.setAttribute('aria-pressed', String(comF)); } }; area.addEventListener('input', e => { if (e.target.matches?.('.busca')) setTimeout(marcaF, 350); });\n  const topo = () => {"),
 ("st.ver = null; if (S.t !== t) limpa(); S.reg = null; anota(","st.ver = null; if (S.t !== t) limpa(); S.reg = null; st.rg = id ?? null; anota("),
 ("const obs = new MutationObserver(() => nav());","const obs = new MutationObserver(() => { const r = S.reg?.id ?? null; if (r && r !== st.rg) anota('Abrir formulário', S.t, r); st.rg = r; nav(); });")])
