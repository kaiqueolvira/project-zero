# designer: favoritos, ordem dos subfluxos e filtro de variáveis. Aplicar depois de j1/j2, dentro de crates/power/ui/fluxos
import sys, pathlib
p = pathlib.Path('desk.js'); s = p.read_text(encoding='utf-8')
def t(a, b):
    global s
    assert s.count(a) == 1, (s.count(a), a[:90]); s = s.replace(a, b)
# favoritar ação: vale para todos os fluxos desta máquina
t("const paleta = () => {\n", "const favA = () => new Set(so.config.ler('dk-favoritas', [])), favoritaA = async k => { const f = favA(); f.has(k) ? f.delete(k) : f.add(k); await so.config.gravar('dk-favoritas', [...f]); };\nconst paleta = () => {\n")
t("el('span', {}, a.nome), a.pc || a.rede ? marcaI('shield', 'Pede a sua autorização') : null);", "el('span', {}, a.nome), a.pc || a.rede ? marcaI('shield', 'Pede a sua autorização') : null);\n  const comE = (a, f) => el('div', { class: 'acao-l' }, item(a), el('button', { type: 'button', class: 'btn ib estrela' + (f.has(a.tipo) ? ' sim' : ''), title: (f.has(a.tipo) ? 'Tirar dos favoritos: ' : 'Favoritar: ') + a.nome, 'data-fav': a.tipo, 'aria-pressed': String(f.has(a.tipo)), onclick: async () => { await favoritaA(a.tipo); enche(); } }, icon('star')));")
t("const q = sem(K.busca), gs = new Map(); for (const a of K.cat.acoes)", "const q = sem(K.busca), gs = new Map(), f = favA(); if (!q && f.size) gs.set('Favoritos', K.cat.acoes.filter(a => f.has(a.tipo) && (!a.modulo || E.d.desk.modulos?.[a.modulo]))); for (const a of K.cat.acoes)")
t("icon(l[0].icone), g), l.map(item))));", "icon(g === 'Favoritos' ? 'star' : l[0].icone), g), l.map(a => comE(a, f)))));")
# ordem dos subfluxos: manual, por nome ou por criação (a lista guardada não muda)
t("const abaS = s =>", "const ORDS = [['manual', 'Ordem manual'], ['nome', 'Por nome'], ['criacao', 'Por criação']], ordS = () => so.config.ler('dk-ordem-sub', 'manual'), emOrdem = () => { const [m, ...r] = subs(), o = ordS(); return o === 'nome' ? [m, ...r.sort((a, b) => a.nome.localeCompare(b.nome, 'pt-BR', { numeric: true }))] : o === 'criacao' ? [m, ...r.sort((a, b) => (a.criado ?? '').localeCompare(b.criado ?? ''))] : [m, ...r]; };\nfor (const [k, r] of ORDS) cmd('dk_ord_' + k, r, 'arrow_sort', async () => { await so.config.gravar('dk-ordem-sub', k); des(); }, { enabled: () => D() && subs().length > 2, checked: () => ordS() === k });\nconst abaS = s =>")
t("subs().map(abaS), ib('dk_sub_novo'))", "emOrdem().map(abaS), ib('dk_sub_novo'), subs().length > 2 ? el('button', { class: 'btn ib', title: 'Ordenar subfluxos', 'data-ordena': '', onclick: e => { const r = e.currentTarget.getBoundingClientRect(); so.menu(r.x, r.bottom, ORDS.map(o => 'dk_ord_' + o[0])); } }, icon('arrow_sort')) : null)")
t("enabled: () => livre() && noS() > 1 }", "enabled: () => livre() && ordS() === 'manual' && noS() > 1 }")
t("enabled: () => livre() && noS() > 0 &&", "enabled: () => livre() && ordS() === 'manual' && noS() > 0 &&")
# variáveis: filtro por tipo e limpar os valores mostrados
t("vs = varsK().filter(v => sem(v.nome).includes(q))", "TV = ['texto', 'numero', 'logico', 'data', 'lista', 'tabela', 'objeto'], tipoV = v => { const x = K.est?.variaveis?.[v.nome]; return x == null ? v.tipo ?? '' : typeof x === 'number' ? 'numero' : typeof x === 'boolean' ? 'logico' : typeof x === 'string' ? 'texto' : Array.isArray(x) ? 'lista' : x.$data ? 'data' : x.$tabela ? 'tabela' : 'objeto'; }, vs = varsK().filter(v => sem(v.nome).includes(q) && (!K.tv || tipoV(v) === K.tv))")
t("oninput: e => { K.qv = e.target.value; N.desenhar(true); } }), g('Entrada e saída'", "oninput: e => { K.qv = e.target.value; N.desenhar(true); } }), el('select', { class: 'input', 'aria-label': 'Filtrar por tipo', onchange: e => { K.tv = e.target.value; des(); } }, [['', 'Todos os tipos'], ['texto', 'Texto'], ['numero', 'Número'], ['logico', 'Lógico'], ['data', 'Data e hora'], ['lista', 'Lista'], ['tabela', 'Tabela de dados'], ['objeto', 'Objeto']].map(([v, r]) => el('option', { value: v, selected: (K.tv ?? '') === v }, r))), g('Entrada e saída'")
t("vs.length ? null : dica('As variáveis aparecem", "vs.length ? null : dica(K.tv || q ? 'Nenhuma variável com esse filtro.' : 'As variáveis aparecem")
t("'dk_var_fixar', 'dk_var_excluir'].map(x => ib(x))", "'dk_var_fixar', 'dk_var_limpar', 'dk_var_excluir'].map(x => ib(x))")
t("const vai = x => () => {", "cmd('dk_var_limpar', 'Limpar valores', 'eraser', () => { K.est = { ...K.est, variaveis: {} }; des(); }, { enabled: () => livre() && Object.keys(K.est?.variaveis ?? {}).length > 0 });\nconst vai = x => () => {")
e = pathlib.Path('../../src/fluxos/desk/edita.rs'); r = e.read_text(encoding='utf-8'); a = '"saidas": if local { io("saidas")?.unwrap_or(json!([])) } else { json!([]) }, "acoes": []}'; assert r.count(a) == 1; r = r.replace(a, a[:-1] + ', "criado": super::super::gatilhos::id_novo()}')
if '--faz' in sys.argv:
    e.write_text(r, encoding='utf-8', newline='\n')
    p.write_text(s, encoding='utf-8', newline='\n'); c = pathlib.Path('fluxos.css'); c.write_text(c.read_text(encoding='utf-8') + "\n.acao-l{display:flex;align-items:center}.acao-l .acao-c{flex:1;min-width:0}.acao-l .estrela{opacity:0;padding:3px}.acao-l:hover .estrela,.acao-l .estrela:focus-visible,.acao-l .estrela.sim{opacity:1}.acao-l .estrela.sim{color:#d28e05}\n", encoding='utf-8', newline='\n')
print('j3 ok', len(s))
