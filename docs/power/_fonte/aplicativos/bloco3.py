# Bloco 3: mapa e bloco do Painéis, painel Variáveis, fluxos/tabelas no estúdio, desempenho, QR, compartilhar, aba Avançado etc.
import sys
W='target/apcopia/crates/power/'; faz='--faz' in sys.argv; T={}; erros=[]
def ler(f):
    if f not in T: T[f]=open(W+f,encoding='utf8',newline='').read()
    return T[f]
def tr(f,a,b,n=1):
    t=ler(f); k=t.count(a)
    if k!=n: erros.append(f'{f}: {k}/{n}: {a[:90]}'); return
    T[f]=t.replace(a,b)
M='src/apps/mod.rs'; R='src/apps/motor.rs'; X='src/fxm.rs'; C='src/apps/catalogo.txt'; I='src/apps/mais.rs'; D='src/apps/modelos.rs'
A='ui/apps/apps.js'; E='ui/apps/estudio.js'; E2='ui/apps/estudio2.js'; S='ui/apps/mesa.js'; O='ui/apps/oficina.js'; P='ui/apps/pintor.js'; P2='ui/apps/pintor2.js'
# ---- Rust
tr(M,'mod oficina;\n','mod oficina;\nmod painel;\n')
tr(M,'        ("listar", "Lista os aplicativos"','''        ("variaveis_app", "Variáveis globais, de contexto e coleções, com valor, tipo e onde são definidas. Com sessao, os valores são os da execução", {"app":{"type":"string"},"sessao":{"type":"string"}}, ["app"], false, painel::variaveis_app),
        ("desempenho", "Sessões, aberturas com sucesso, tempo até usar e pedidos de dados deste aplicativo, medidos neste computador", {"app":{"type":"string"}}, ["app"], false, painel::desempenho),
        ("mapa_lugares", "Países, estados e cidades conhecidos pelo mapa local, com latitude e longitude", {}, [], false, painel::mapa_lugares),
        ("listar", "Lista os aplicativos"''')
tr(M,'fn executar(c: &Ctx, a: &Value) -> Result<Value> {\n','''fn executar(c: &Ctx, a: &Value) -> Result<Value> {
    let z = std::time::Instant::now(); let r = executar_(c, a); let id = r.as_ref().ok().map(|v| txt(v, "sessao").to_owned()).unwrap_or_default();
    // teste e prévia do estúdio não entram na conta de uso
    if a["publicada"] == json!(true) || txt(a, "tela").is_empty() { painel::abriu(c, s(a, "app")?, &id, z, r.is_ok()) } r
}
fn executar_(c: &Ctx, a: &Value) -> Result<Value> {
''')
tr(M,'fn encerrar(_: &Ctx, a: &Value) -> Result<Value> { let k = s(a, "sessao")?;','fn encerrar(c: &Ctx, a: &Value) -> Result<Value> { let k = s(a, "sessao")?; if let Ok(x) = sessao(a) { if let Ok(g) = x.try_lock() { painel::fechou(c, k, &g) } }')
tr(M,'"tipo": v["tipo"], "texto": v["texto"], "valor": v["valor"]})','"tipo": v["tipo"], "texto": v["texto"], "valor": v["valor"], "cortadas": cortadas(c, a)})')
tr(M,'fn conferir_formula(c: &Ctx','''/// Tabelas da fórmula com mais linhas do que o limite do aplicativo deixa ler: o resultado pode vir incompleto.
fn cortadas(c: &Ctx, a: &Value) -> Vec<String> {
    let Some(m) = Loja::new(c).ler(txt(a, "app")).ok().and_then(|d| d["ajustes"]["linhas"].as_u64()) else { return vec![] }; let mut ns = vec![]; if let Ok(f) = fx::ler(txt(a, "formula")) { fx::nomes(&f, &mut ns) } let Ok(b) = Bd::em(raiz(c).join("dados")) else { return vec![] };
    ns.into_iter().filter(|n| b.def(n).is_ok_and(|t| b.c.query_row(&format!("SELECT COUNT(*) FROM t_{}", txt(&t, "nome")), [], |r| r.get::<_, i64>(0)).is_ok_and(|q| q as u64 > m))).collect()
}
fn conferir_formula(c: &Ctx''')
tr(M,'    let tudo: String = formulas(&d).into_iter().filter(|f| f.4)','    for ((t, k, p), m) in painel::conflitos(&dj) { pe("erro", &t, &k, &p, m) }\n    let tudo: String = formulas(&d).into_iter().filter(|f| f.4)')
tr(M,'x["descricao"] = d["descricao"].clone(); x["telas"]','x["descricao"] = d["descricao"].clone(); x["dono"] = d["dono"].clone(); x["meu"] = json!(txt(&d, "dono").is_empty() || txt(&d, "dono") == eu(c)); x["telas"]')
tr(M,'fn perfil(c: &Ctx, _: &Value)','/// Nome usado como dono dos aplicativos criados aqui.\nfn eu(c: &Ctx) -> String { let p = perfil_de(&raiz(c)); let n = txt(&p, "nome"); if n.is_empty() { "Este computador".into() } else { n.to_owned() } }\nfn perfil(c: &Ctx, _: &Value)')
tr(M,'l.criar(n, &d)?; return Ok(json!({"nome": n}))','d["dono"] = json!(eu(c)); l.criar(n, &d)?; return Ok(json!({"nome": n}))')
tr(M,'d["descricao"] = a["descricao"].clone() } l.criar(n, &d)?; Ok(json!({"nome": n}))','d["descricao"] = a["descricao"].clone() } d["dono"] = json!(eu(c)); l.criar(n, &d)?; Ok(json!({"nome": n}))')
tr(I,'"notificacoes" | "modernos"','"notificacoes" | "foco_filhos" | "modernos"')
tr(R,'op["marcadores"] = json!(liga("Markers"));','op["marcadores"] = json!(liga("Markers")); if p.get("LabelPosition") == Some(&json!("Inside")) { op["rot_pos"] = json!("dentro") } for (o, ks) in [("y_min", ["YAxisMin", "SeriesAxisMin"]), ("y_max", ["YAxisMax", "SeriesAxisMax"])] { for k in ks { let x = self.prop(i, k)?; if !x.vazio() { op[o] = json!(x.num()?); break } } }')
tr(X,'let s = if tem("BeginsWith")','let s = if tem("FreeSpacing") { format!("(?x){s}\\n") } else { s }; let s = if tem("DotAll") { format!("(?s:{s})") } else { s }; let s = if tem("BeginsWith")')
# mais idiomas em Text
tr(X,'fn lingua(l: &str)','''const MES_IT: [&str; 12] = ["gennaio", "febbraio", "marzo", "aprile", "maggio", "giugno", "luglio", "agosto", "settembre", "ottobre", "novembre", "dicembre"];
const DIA_IT: [&str; 7] = ["domenica", "lunedì", "martedì", "mercoledì", "giovedì", "venerdì", "sabato"];
const MES_NL: [&str; 12] = ["januari", "februari", "maart", "april", "mei", "juni", "juli", "augustus", "september", "oktober", "november", "december"];
const DIA_NL: [&str; 7] = ["zondag", "maandag", "dinsdag", "woensdag", "donderdag", "vrijdag", "zaterdag"];
const MES_SV: [&str; 12] = ["januari", "februari", "mars", "april", "maj", "juni", "juli", "augusti", "september", "oktober", "november", "december"];
const DIA_SV: [&str; 7] = ["söndag", "måndag", "tisdag", "onsdag", "torsdag", "fredag", "lördag"];
const MES_DA: [&str; 12] = ["januar", "februar", "marts", "april", "maj", "juni", "juli", "august", "september", "oktober", "november", "december"];
const DIA_DA: [&str; 7] = ["søndag", "mandag", "tirsdag", "onsdag", "torsdag", "fredag", "lørdag"];
const MES_TR: [&str; 12] = ["Ocak", "Şubat", "Mart", "Nisan", "Mayıs", "Haziran", "Temmuz", "Ağustos", "Eylül", "Ekim", "Kasım", "Aralık"];
const DIA_TR: [&str; 7] = ["Pazar", "Pazartesi", "Salı", "Çarşamba", "Perşembe", "Cuma", "Cumartesi"];
const MES_PL: [&str; 12] = ["styczeń", "luty", "marzec", "kwiecień", "maj", "czerwiec", "lipiec", "sierpień", "wrzesień", "październik", "listopad", "grudzień"];
const DIA_PL: [&str; 7] = ["niedziela", "poniedziałek", "wtorek", "środa", "czwartek", "piątek", "sobota"];
fn lingua(l: &str)''')
tr(X,'"de" => "de", x => return Err','"de" => "de", "it" => "it", "nl" => "nl", "sv" => "sv", "da" => "da", "tr" => "tr", "pl" => "pl", x => return Err')
tr(X,"Use pt, en, es, fr ou de\"","Use pt, en, es, fr, de, it, nl, sv, da, tr ou pl\"")
tr(X,'"de" => (&MES_DE, &DIA_DE), _','"de" => (&MES_DE, &DIA_DE), "it" => (&MES_IT, &DIA_IT), "nl" => (&MES_NL, &DIA_NL), "sv" => (&MES_SV, &DIA_SV), "da" => (&MES_DA, &DIA_DA), "tr" => (&MES_TR, &DIA_TR), "pl" => (&MES_PL, &DIA_PL), _')
fimc='|AccessibleLabel:txt=""|ContentLanguage:txt=""|Live:en.Off.Polite.Assertive="Off"'
bor='|BorderStyle:en.Solid.Dashed.Dotted.None="Solid"|BorderColor:cor=ColorValue("#c7c7c7")|BorderThickness:num=1|BorderRadius:num=4'
t=ler(C); t=t if t.endswith('\n') else t+'\n'
T[C]=t+'mapa|Mapa|map|Dados|Width=520|Height=360|Items:tab=|ItemsLabels:txt=""|ItemsLatitudes:txt="Latitude"|ItemsLongitudes:txt="Longitude"|ItemsAddresses:txt=""|ItemsColors:txt=""|ItemsIcons:txt=""|PinColor:cor=ColorValue("#c4314b")|DefaultLatitude:num=-14|DefaultLongitude:num=-53|DefaultZoomLevel:num=3|Grouping:bool=false|InfoCards:en.None.OnClick.OnHover="OnClick"|InfoCardFields:tab=|MapStyle:en.Road.Night.Grayscale.GrayscaleDark.HighContrast.HighContrastDark="Road"|ShowZoom:bool=true|ShowCompass:bool=false|ShowPitch:bool=false|CurrentLocation:bool=false|CurrentLocationLatitude:num=0|CurrentLocationLongitude:num=0|ShapeDrawing:bool=false|GeoJSONObject:txt=""|Selected:out=|SelectedItems:out=[]|ClickedLocation:out=|CenterLocation:out=|ZoomLevel:out=DefaultZoomLevel|Shapes:out=[]|SelectedShape:out=|DeletedShape:out=|OnMapLoad:act=|OnMapClick:act=|OnChange:act=|OnSelect:act=|OnShapeCreated:act=|OnShapeSelected:act=|OnShapeDeleted:act='+bor+fimc+'\n'+'blocopainel|Bloco do Painéis|data_bar_vertical|Dados|Width=520|Height=320|Report:txt=""|Page:txt=""|Tile:txt=""|Filter:txt=""|LoadPowerBIContent:bool=true|PowerBIInteractions:bool=true|Selected:out=|OnSelect:act='+bor+fimc+'\n'
# modelos de tela
tr(D,'"dividida", "lateral"]','"dividida", "lateral", "email"]')
tr(D,'"Title": format!("\\"{a}\\""), "Description"','"HeaderImage": figura_bloco(i), "Title": format!("\\"{a}\\""), "Description"')
tr(D,'        "catalogo" => { cabeca','''        "email" => {
            cabeca(d, te, "\\"Nova mensagem\\"")?; let larg = "Parent.Width - 32"; let mut c = vec![];
            for (i, (nome, dica)) in [("Para", "nome@empresa.com; outro@empresa.com"), ("Assunto", "Assunto")].into_iter().enumerate() { c.push(novo(d, te, "entrada", nome, "", json!({"X": "16", "Y": format!("{}", 72 + i * 52), "Width": larg, "Height": "40", "HintText": format!("\\"{dica}\\""), "AccessibleLabel": format!("\\"{nome}\\"")}))?) }
            c.push(novo(d, te, "entrada", "Mensagem", "", json!({"X": "16", "Y": "176", "Width": larg, "Height": "Parent.Height - 248", "Mode": "TextMode.MultiLine", "HintText": "\\"Escreva a mensagem\\"", "MaxLength": "1500", "AccessibleLabel": "\\"Mensagem\\""}))?);
            let (p, a, m) = (&c[0], &c[1], &c[2]); let falta = format!("If(IsBlank({p}.Text) || !IsMatch({p}.Text, \\"[^@\\\\s;]+@[^@\\\\s;]+(\\\\s*;\\\\s*[^@\\\\s;]+@[^@\\\\s;]+)*;?\\"), DisplayMode.Disabled, DisplayMode.Edit)");
            botao(d, te, "Enviar", "16", "Parent.Height - 56", "Enviar", &format!("Launch(\\"mailto:\\" & Substitute(Substitute({p}.Text, \\" \\", \\"\\"), \\";\\", \\",\\") & \\"?subject=\\" & EncodeUrl({a}.Text) & \\"&body=\\" & EncodeUrl({m}.Text))"), &falta)?; botao(d, te, "Limpar", "132", "Parent.Height - 56", "Limpar", &format!("Reset({p}); Reset({a}); Reset({m})"), "")?;
        }
        "catalogo" => { cabeca''')
tr(D,'fn novo(d: &mut Value','''/// Figura simples do bloco, desenhada aqui: a pessoa troca pela imagem dela.
fn figura_bloco(i: usize) -> String {
    let (a, b) = [("%230f6cbd", "%23b4d6fa"), ("%23107c10", "%23c7e5c7"), ("%238764b8", "%23d9ccee")][i % 3]; let f = ["%3Ccircle cx='142' cy='60' r='30' fill='%A'/%3E", "%3Crect x='112' y='30' width='60' height='60' rx='8' fill='%A'/%3E", "%3Cpath d='M142 26l34 62h-68z' fill='%A'/%3E"][i % 3].replace("%A", a);
    format!("\\"data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 284 120'%3E%3Crect width='284' height='120' fill='{b}'/%3E{f}%3C/svg%3E\\"")
}
fn novo(d: &mut Value''')
# ---- pintor
tr(P2,"import { b64, call,","import { blocopainel, mapa } from './mapa.js';\nimport { b64, call,")
tr(P2,'export const novos = {\n','export const novos = {\n  mapa, blocopainel,\n')
tr(P,'efeitos(d.efeitos); escala(); tempos();',"if (aju?.foco_filhos) for (const n of palco.querySelectorAll('[tabindex=\"0\"]')) if (n.querySelector('button,input,select,textarea,a[href],[tabindex=\"0\"]')) n.tabIndex = -1; efeitos(d.efeitos); escala(); tempos();")
tr(P,'const sessao = d.sessao;','const sessao = d.sessao, aju = d.ajustes;')
# ---- editor
tr(E2,"Experimental: [[","Experimental: [['foco_filhos', 'Foco no que está dentro', 'A tecla Tab pula a galeria e o grupo e vai direto aos controles de dentro.', false], [")
tr(E,"import { ajustes, casoD","import { fluxosP, usa3, variaveisP } from './estudio3.js';\nimport { ajustes, casoD")
tr(E,'usa2(n); comandos(); };','usa2(n); usa3(n); comandos(); };')
t=ler(E); i=t.index('  automacao: () =>'); j=t.index('  procurar: () =>'); T[E]=t[:i]+"  automacao: () => fluxosP(),\n  variaveis: () => variaveisP({ X, usoN }),\n"+t[j:]
tr(E,"try { const l = await A('procurar', { ...p, trocar: undefined });","try { const l = await A('procurar', { ...p, trocar: undefined, categorias: [...X.cats] });")
tr(E,'passo: null, abertos','passo: null, cats: new Set(), foco: null, abertos')
tr(E,"'Trocar tudo')), saida]; },","""'Trocar tudo')), el('div', { class: 'cats-p', role: 'group', 'aria-label': 'Categorias' }, [['', 'Todas'], ...Object.entries(CAT)].map(([k, t]) => el('button', { type: 'button', class: 'btn', 'data-cat': k || 'todas', 'aria-pressed': String(k ? X.cats.has(k) : !X.cats.size), onclick: z => { if (!k) X.cats.clear(); else if (!X.cats.delete(k)) X.cats.add(k); for (const b of z.currentTarget.parentNode.children) b.setAttribute('aria-pressed', String(b.dataset.cat === 'todas' ? !X.cats.size : X.cats.has(b.dataset.cat))); vaiP(); } }, t))), saida]; },""")
tr(E,"if (u.categoria === 'midia') return N.abre('midia'); if (!u.tela && !u.controle) return;","""if (u.definicao) { const pn = { midia: 'midia', variaveis: 'variaveis', colecoes: 'variaveis', dados: 'dados', fluxos: 'automacao', componentes: 'componentes', telas: 'arvore', controles: 'arvore' }[u.categoria]; if (u.categoria === 'dados') X.qd = u.texto; if (pn === 'variaveis') { X.foco = u.texto; X.qv = ''; } if (u.tela || u.controle) await vai(u.tela, u.controle); if (pn) N.abre(pn); return; } if (!u.tela && !u.controle) return;""")
tr(E2,"bt('Editar tabela no Dados', 'open', () => { location.href = '/dados/#tabela=' + encodeURIComponent(t.nome); })","bt('Editar tabela', 'edit', () => editaTabela(t.nome))")
tr(E2,'export const dadosP = ',"import { editaTabela } from './estudio3.js';\nexport const dadosP = ")
tr(E,"dados: () => [button('dados_abrir', 'btn'),","dados: () => [el('div', { class: 'acoes-p' }, button('dados_abrir', 'btn'), button('tabela_nova', 'btn')),")
tr(E,"(k.desatualizado ? ' (versão nova)' : k.aqui ? ' (já está aqui)' : '')","(k.desatualizado ? ` (versão nova: ${k.versao})` : k.aqui ? ' (já está aqui)' : '')")
tr(E,"valor: b.componentes.map(k => k.nome), se: v => v.biblioteca === b.nome }))]","valor: b.componentes.map(k => k.nome), se: v => v.biblioteca === b.nome }))], corpo: el('div', {}, l.filter(b => b.notas || b.versoes?.length).map(b => el('details', { class: 'notas-b', open: b.componentes.some(k => k.desatualizado) || null }, el('summary', {}, `Notas de ${b.nome}`), b.notas ? el('p', {}, b.notas) : null, ...(b.versoes ?? []).map(v => el('p', {}, el('b', {}, `Versão ${v.versao}: `), v.comentario)))))")
tr(I,'"notas": d["notas"], "componentes": cs','"notas": d["notas"], "versoes": oficina::versoes(c, &json!({"app": n})).ok().map(|v| lista(&json!({"v": v}), "v").iter().filter(|x| !txt(x, "comentario").is_empty()).take(5).map(|x| json!({"versao": x["versao"], "comentario": x["comentario"]})).collect::<Vec<_>>()), "componentes": cs')
# apps.js
tr(A,"add([...new Set(E.tabs.flatMap(t => t.colunas.map(c => c.nome)))], 'coluna'); const en","o.push(...colunasS(b + '.')); const en")
tr(A,"return o.filter(x => x.texto.slice(k + 1).toLowerCase().startsWith(r)); }","return o.filter(x => (x.busca ?? [x.texto.slice(k + 1)]).some(q => q.toLowerCase().startsWith(r))); }")
tr(A,"ad([...new Set(E.tabs.flatMap(t => t.colunas.map(c => c.nome)))], 'coluna'); E.cat","o.push(...colunasS('')); E.cat")
tr(A,"return o.filter(x => x.texto.toLowerCase().startsWith(t)).sort","return o.filter(x => (x.busca ?? [x.texto]).some(q => q.toLowerCase().startsWith(t))).sort")
tr(A,"const sugerir = (p, antes) => {\n","""/** Colunas pelo nome de exibição; nomes repetidos levam o nome lógico entre parênteses. A fórmula recebe o lógico, que não muda se o rótulo mudar. */
const colunasS = pre => { const m = new Map(); for (const t of E.tabs) for (const c of t.colunas) if (!m.has(c.nome)) m.set(c.nome, c.rotulo || c.nome); const q = {}; for (const r of m.values()) q[r.toLowerCase()] = (q[r.toLowerCase()] ?? 0) + 1; return [...m].map(([n, r]) => ({ texto: pre + (r === n || q[r.toLowerCase()] < 2 ? r : `${r} (${n})`), inserir: pre + n, tipo: 'coluna', busca: [r, n] })); };
const sugerir = (p, antes) => {
""")
tr(A,"cf.pinta(r.ok ? '' : r.erro);","cf.cortadas = r.cortadas ?? []; cf.pinta(r.ok ? '' : r.erro); if (r.cortadas?.length) o.title = o.textContent + ` · ${r.cortadas.join(', ')} tem mais linhas do que o limite dos ajustes`;")
tr(S,"export const pinta = (pre, s, erro = '') => {","export const pinta = (pre, s, erro = '', cortadas = []) => {")
tr(S,"class: 'c-' + k + (r ? ' c-erro' : '') }, p.v)","class: 'c-' + k + (r ? ' c-erro' : '') + (p.t === 'id' && cortadas.includes(p.v.replace(/^'|'$/g, '')) ? ' c-corte' : '') }, p.v)")
tr(S,"pinta(pre, t.value, e ?? '');","pinta(pre, t.value, e ?? '', t.cortadas);")
# barra arrastável
tr(A,"ib('f_solta'), ib('f_expandir')); };","ib('f_solta'), ib('f_expandir'), el('div', { class: 'puxa-f', role: 'separator', 'aria-orientation': 'horizontal', 'aria-label': 'Altura da barra de fórmula', title: 'Arraste para mudar a altura', onpointerdown: e => { e.preventDefault(); const h0 = cf.offsetHeight, dono_ = barra; arrastar(e, (_x, dy) => { const h = Math.max(30, Math.min(innerHeight * .6, h0 + dy)); E.altF = h > 40 ? h : 0; dono_.classList.toggle('alta', !!E.altF); dono_.style.setProperty('--alt-f', E.altF ? E.altF + 'px' : ''); }, () => palco()); } })); };")
tr(A,"if (alta) barra.classList.add('alta');","if (alta) barra.classList.add('alta'); if (alta && E.altF) barra.style.setProperty('--alt-f', E.altF + 'px');")
tr(A,"() => { barra.classList.toggle('alta'); }","() => { E.altF = 0; barra.style.removeProperty('--alt-f'); barra.classList.toggle('alta'); }")
# painel com aba Avançado
tr(A,"return el('aside', { class: 'painel props' }, el('h3', {}, tit), el('div', { class: 'corpo' },","""const um1 = E.alvo !== 'ctl' || E.sel.length === 1, av = E.abaP === 'avancado' && um1, abasP = um1 ? el('div', { class: 'abas-p', role: 'tablist' }, [['', 'Propriedades'], ['avancado', 'Avançado']].map(([k, t]) => el('button', { type: 'button', role: 'tab', 'data-aba-p': k || 'propriedades', 'aria-selected': String((E.abaP ?? '') === k), onclick: () => { E.abaP = k; desenhar(); } }, t))) : null;
  if (av) return el('aside', { class: 'painel props' }, el('h3', {}, tit), abasP, el('div', { class: 'corpo pd' }, avancado(ps, p => mostraF(atual(p)), p => mostraF(fdef(p)?.padrao ?? ''), (p, v) => gravaP({ [p]: guardaF(v.trim()) }), foca)));
  return el('aside', { class: 'painel props' }, el('h3', {}, tit), abasP, el('div', { class: 'corpo' },""")
# mesa: fundo, lápis, rodapé
tr(A,"${E.z});background:${fill}`;","${E.z});background:${fill}`; const pf = pal; if (E.r.fundo) midia(E.r.fundo, u => { pf.style.background = `${fill} url(\"${u.replace(/[\"\\\\\\n]/g, '')}\") center/${{ Fill: 'cover', Fit: 'contain', Stretch: '100% 100%', Tile: 'auto', Center: 'auto' }[E.r.fundo_modo] ?? 'contain'} ${E.r.fundo_modo === 'Tile' ? 'repeat' : 'no-repeat'}`; });")
tr(A,"m.append(h); } pal.append(m); } };","m.append(h); } if (E.sel.length === 1 && ctl(n)?.tipo === 'galeria') m.append(el('button', { type: 'button', class: 'lapis', title: 'Editar o modelo da galeria', 'aria-label': 'Editar o modelo da galeria', onpointerdown: e => e.stopPropagation(), onclick: e => { e.stopPropagation(); const f = telaD().controles.filter(c => c.pai === n); E.gal = n; if (f.length) escolhe(f.at(-1).nome); else { E.lado = 'inserir'; E.arv = true; desenhar(); } toast('O que você mudar na primeira linha vale para todas'); } }, icon('edit'))); pal.append(m); } const g = E.sel.length && ctl(E.sel[0])?.pai; if (g && ctl(g)?.tipo === 'galeria') { const r = pos(g), t = acha(E.r.controles, g)?.props; if (r && t) { const q = el('div', { class: 'guia modelo-g', 'data-modelo-g': g }); const dt = t.Layout === 'Horizontal'; q.style.cssText = `left:${r.x}px;top:${r.y}px;width:${dt ? t.TemplateSize : r.w}px;height:${dt ? r.h : t.TemplateSize}px`; pal.append(q); } } };")
tr(A,"el('span', {}, canvas() ? `${E.tela} · ${pl(","canvas() ? rodape() : el('span', {}, 'Aplicativo orientado a modelo'));\nconst antigo = () => el('span', {}, canvas() ? `${E.tela} · ${pl(")
t=ler(A); i=t.index('const antigo = '); j=t.index('\n',i); T[A]=t[:i]+"""/** Rodapé: troca de tela e o caminho até o que está selecionado. */
const rodape = () => { const cam = []; for (let c = E.sel.length === 1 && E.alvo === 'ctl' ? sel1() : null; c; c = c.pai ? ctl(c.pai) : null) cam.unshift(c.nome); const s = el('select', { class: 'input tela-r', 'aria-label': 'Tela atual', onchange: () => vaiTela(s.value).catch(e => toast(e.message, 'error')) }, [...E.d.telas.map(t => t.nome), ...(compD() ? [E.tela] : [])].map(n => el('option', { value: n }, n.replace(/^componente:/, 'Componente ')))); s.value = E.tela; return el('span', { class: 'rodape-a' }, s, ...cam.flatMap((n, i) => [icon('chevron_right'), el('button', { type: 'button', class: 'link', 'data-caminho': n, onclick: () => escolhe(n) }, n)]), el('span', {}, ` ${pl(telaD().controles.length, 'controle')} · ${pl(E.sel.length, 'selecionado')} · ${Math.round(E.z * 100)}%`)); };"""+T[A][j:] if False else t[:i]+"""/** Rodapé: troca de tela e o caminho até o que está selecionado. */
const rodape = () => { const cam = []; for (let c = E.sel.length === 1 && E.alvo === 'ctl' ? sel1() : null; c; c = c.pai ? ctl(c.pai) : null) cam.unshift(c.nome); const s = el('select', { class: 'input tela-r', 'aria-label': 'Tela atual', onchange: () => vaiTela(s.value).catch(e => toast(e.message, 'error')) }, [...E.d.telas.map(t => t.nome), ...(compD() ? [E.tela] : [])].map(n => el('option', { value: n }, n.replace(/^componente:/, 'Componente ')))); s.value = E.tela; return el('span', { class: 'rodape-a' }, s, ...cam.flatMap(n => [icon('chevron_right'), el('button', { type: 'button', class: 'link', 'data-caminho': n, onclick: () => escolhe(n) }, n)]), el('span', {}, ` ${pl(telaD().controles.length, 'controle')} · ${pl(E.sel.length, 'selecionado')} · ${Math.round(E.z * 100)}%`)); };"""+t[j:]
# inserir: canto, cheio, aparelho
tr(A,"const props = { X: String(k), Y: String(k) };","const props = { X: String(k), Y: String(k) }; if (E.d.ajustes?.topo_esquerda) props.X = props.Y = '0'; if (E.d.ajustes?.modernos !== false && ['entrada', 'lista', 'combo', 'numero', 'data'].includes(t) && T(t).props.some(p => p.nome === 'Appearance' && p.tipo.includes('FilledDarker'))) props.Appearance = '\"FilledDarker\"';")
tr(A,"mostra = () => { const f = q.value.trim().toLowerCase();","so1 = el('button', { type: 'button', class: 'btn', 'data-aparelho': true, 'aria-pressed': String(!!E.soAp), onclick: () => { E.soAp = !E.soAp; so1.setAttribute('aria-pressed', String(E.soAp)); mostra(); } }, icon('phone'), 'Só recursos do aparelho'), mostra = () => { const f = q.value.trim().toLowerCase();")
tr(A,"cx.replaceChildren(...(f ? [] : [secao('Populares'","cx.replaceChildren(...(f || E.soAp ? [] : [secao('Populares'")
tr(A,"c.grupo === g && c.tipo !== 'componente'","c.grupo === g && (!E.soAp || APARELHO.includes(c.tipo)) && c.tipo !== 'componente'")
tr(A,"el('div', { style: 'padding:0 10px 6px' }, q), cx]; };","el('div', { style: 'padding:0 10px 6px;display:grid;gap:6px' }, q, so1), cx]; };")
tr(A,"{ value: 'lateral', label: 'Barra lateral' }]","{ value: 'lateral', label: 'Barra lateral' }, { value: 'email', label: 'E-mail' }]")
tr(A,"usaEstudio({ E,","usaEstudio({ usar, E,")
tr(A,"  await carregar(); aoMudarFora","  { const mo = new URLSearchParams(location.hash.slice(1)).get('monitor'); if (mo) { history.replaceState(null, '', location.pathname + location.search); return void monitorSolto(mo); } }\n  await carregar(); aoMudarFora")
tr(A,"if (hp.get('embutido')) document.body.classList.add('embutido'); hp.delete('embutido');","if (hp.get('embutido')) document.body.classList.add('embutido'); hp.delete('embutido'); const cg = hp.get('carga'); hp.delete('carga'); if (/^[0-9a-f]{6}$/i.test(cg ?? '')) document.documentElement.style.setProperty('--cor-carga', '#' + cg);")
tr(A,"items: ['versao_salvar', 'versoes', 'publicar'] }] },\n","items: ['versao_salvar', 'versoes', 'publicar', 'compartilhar', 'desempenho_app'] }] },\n")
tr(A,"items: ['inicio', 'novo_canvas', 'novo_tabela', 'novo_modelo'] }","items: ['inicio', 'novo_canvas', 'novo_tabela', 'novo_tabelas', 'novo_modelo', 'abrir_qr'] }")
tr(A,"ib('run_monitor'), ib('run_fechar')","ib('run_monitor'), ib('monitor_janela'), ib('run_fechar')")
tr(A,"'doc_detalhes', 'doc_renomear'","'doc_detalhes', 'compartilhar', 'desempenho_app', 'doc_renomear'")
# teclas e versão por salvamento
tr(S,"if (nabarra) return void Promise.resolve(so.run('f_aplicar')).then(() => toast('Tudo salvo neste computador', 'success')); return toast('Tudo salvo neste computador', 'success'); }","return void Promise.resolve(nabarra ? so.run('f_aplicar') : null).then(() => A('versao_salvar', { comentario: '' })).then(r => toast(`Tudo salvo neste computador, versão ${r.versao}`, 'success')).catch(falha); }")
tr(S,"if (c && s && k.toLowerCase() === 'p') return vai('versao_salvar');","if (c && s && k.toLowerCase() === 'p') { e.preventDefault(); e.stopImmediatePropagation(); return void Promise.resolve(nabarra ? so.run('f_aplicar') : null).then(() => A('versao_salvar', { comentario: '' })).then(() => so.run('publicar')).catch(falha); }")
tr(S,"o.push(cor('Fill', 'Cor de fundo', e.r?.fill), button('tela_fundo')","o.push(paleta('Cores de fundo', e.r?.fill, c => g({ Fill: `ColorValue(\"${c}\")` })), cor('Fill', 'Cor de fundo', e.r?.fill), button('tela_fundo')")
tr(S,"if (['formulario', 'tabela'].includes(um.tipo)) o.push(el('button', { type: 'button', class: 'btn', 'data-ctx': 'Campos', onclick: () => campos(um).catch(falha) }","if (['formulario', 'tabela', 'galeria'].includes(um.tipo)) o.push(el('button', { type: 'button', class: 'btn', 'data-ctx': 'Campos', onclick: () => (um.tipo === 'galeria' ? camposGaleria(um, N.tela().controles.filter(q => q.pai === um.nome)) : campos(um)).catch(falha) }")
# página inicial
tr(O,"aprender: ['Aprender', 'book_open'] };","aprender: ['Aprender', 'book_open'], suite: ['Mais do Power', 'apps_list'] };\nconst SUITE = [['dados', 'Dados', 'database', 'Tabelas, registros, regras e segurança.'], ['fluxos', 'Fluxos', 'flow', 'Automações em etapas.'], ['bi', 'Painéis', 'data_bar_vertical', 'Relatórios e indicadores.'], ['agentes', 'Agentes', 'bot', 'Conversas com a IA deste computador.']];")
tr(O,"aprender: () => [...topo('Aprender'","suite: () => [...topo('Mais do Power', 'Os outros aplicativos que trabalham com este.'), el('div', { class: 'tiles' }, SUITE.map(([a, t, ic, d]) => el('button', { type: 'button', class: 'card tile', 'data-suite': a, onclick: () => so.novaJanela({ app: a }).catch?.(aviso) }, icon(ic), el('b', {}, t), el('span', {}, d))))],\n    aprender: () => [...topo('Aprender'")
tr(O,"(!H.busca || sem(d.nome","(!H.dono || (H.dono === 'meus') === (d.meu !== false)) && (!H.busca || sem(d.nome")
tr(O,"busca: '', tipo: '', ordem","busca: '', tipo: '', dono: '', ordem")
tr(O,"sel('Ordem', [['recentes'","sel('Dono', [['', 'De qualquer pessoa'], ['meus', 'Meus'], ['outros', 'De outras pessoas']], 'dono'), sel('Ordem', [['recentes'")
tr(O,"l('Tipo', TIPO[d.tipo]),","l('Tipo', TIPO[d.tipo]), l('Dono', E().docs.find(q => q.nome === n)?.dono || 'Este computador'),")
tr(O,"['novo_modelo', 'Orientado","['novo_tabelas', 'De tabelas novas', 'Descreva as tabelas; elas e o aplicativo nascem juntos.', 'table_multiple'], ['novo_modelo', 'Orientado")
tr(O,"'novo_arquivo', 'novo_modelo', 'nova_biblioteca', 'importar'].map(a => button(a))","'novo_arquivo', 'novo_tabelas', 'novo_modelo', 'nova_biblioteca', 'importar', 'abrir_qr'].map(a => button(a))")
tr(O,"const l = { Aplicativo:","const l = { 'Versão do estúdio': 'interface ' + (document.lastModified && !Number.isNaN(Date.parse(document.lastModified)) ? new Date(document.lastModified).toISOString().slice(0, 10) : '—') + `, ${E().cat.controles.length} controles, ${E().cat.funcoes.reduce((n, g) => n + g.nomes.length, 0)} funções`, Aplicativo:")
T['ui/apps/apps.css']=ler('ui/apps/apps.css').rstrip('\n')+'''
.ct-mapa,.ct-blocopainel{background:#fff}.ct-mapa>svg{display:block;width:100%;height:100%;cursor:grab;user-select:none}.ct-mapa .pino,.ct-mapa .grupo-mapa,.ct-mapa .forma-feita{cursor:pointer}.ct-mapa text{pointer-events:none;font-family:inherit}.ct-mapa .pino:focus-visible{outline:2px solid #0f6cbd}.cartao-mapa{position:absolute;width:180px;padding:8px 10px;background:#fff;color:#242424;border-radius:6px;box-shadow:0 4px 12px #0003;font-size:12px;pointer-events:none;overflow:hidden;max-height:90px}.cartao-mapa b{display:block;font-size:13px}.nav-mapa,.formas-mapa{position:absolute;right:8px;display:flex;gap:2px;background:#fffe;border-radius:6px;box-shadow:0 1px 4px #0003}.nav-mapa{top:8px;flex-direction:column}.formas-mapa{bottom:8px}.nav-mapa:empty,.formas-mapa:empty{display:none}.nav-mapa .btn,.formas-mapa .btn{color:#242424}.formas-mapa .input{width:140px}.erro-mapa{position:absolute;left:8px;bottom:8px;background:#fde7e9;color:#8e1a26;padding:4px 8px;border-radius:4px;font-size:12px}
.bloco-bi{position:relative;width:100%;height:100%;overflow:hidden}.bloco-bi>svg,.viz-bi>svg{width:100%;height:100%;display:block}.viz-bi{position:absolute;overflow:hidden}.bloco-bi [data-i]{cursor:pointer}
.cats-p{display:flex;flex-wrap:wrap;gap:4px;padding:6px 0}.cats-p .btn{height:24px;padding:0 8px;font-size:12px}.cats-p .btn[aria-pressed=true]{background:var(--sel);font-weight:600}.var summary{display:flex;align-items:center;gap:6px}.valor-v{margin-left:auto;max-width:50%;overflow:hidden;text-overflow:ellipsis;white-space:nowrap;color:var(--muted,#616161);font-size:12px}.tipo-v{margin:2px 0;font-size:12px}.tela-v{margin:6px 0 2px;font-size:12px}
.abas-p{display:flex;border-bottom:1px solid var(--line);padding:0 10px;gap:12px}.abas-p button{border:0;background:none;color:inherit;font:inherit;padding:6px 0;border-bottom:2px solid transparent;cursor:pointer}.abas-p button[aria-selected=true]{border-color:#6a2c91;font-weight:600}.par-a{display:grid;grid-template-columns:104px 1fr;gap:6px;align-items:start;margin:4px 0}.par-a .link{text-align:left;overflow:hidden;text-overflow:ellipsis;font-size:12px}.par-a .fx-a{font-family:Consolas,monospace;font-size:12px;min-height:26px;height:auto;resize:vertical;padding:4px 6px}.par-a.mudou .link{font-weight:600}
.puxa-f{position:absolute;left:0;right:0;bottom:-3px;height:7px;cursor:ns-resize;z-index:3}.barra-f{position:relative}.barra-f.alta[style*="--alt-f"] textarea,.barra-f.alta[style*="--alt-f"] .cf-cx{height:var(--alt-f);max-height:none}.c-corte{text-decoration:underline wavy #0078d4;text-underline-offset:3px}
.lapis{position:absolute;left:-1px;top:-1px;width:24px;height:24px;display:grid;place-items:center;border:0;background:#0f6cbd;color:#fff;cursor:pointer;pointer-events:auto;transform:scale(calc(1/var(--z,1)));transform-origin:0 0}.modelo-g{position:absolute;background:none!important;border:1px dashed #0f6cbd;pointer-events:none}.paleta{display:inline-grid;grid-template-columns:repeat(16,16px);gap:2px}.paleta button{width:16px;height:16px;border:1px solid #0003;border-radius:2px;padding:0;cursor:pointer}.paleta [aria-selected=true]{outline:2px solid #0f6cbd}
.rodape-a{display:flex;align-items:center;gap:4px}.rodape-a .tela-r{height:22px;padding:0 4px;font-size:12px;max-width:220px}.rodape-a .link{border:0;background:none;color:inherit;font:inherit;cursor:pointer;padding:0 2px}.barra-d{display:block;height:10px;background:#6a2c91;border-radius:2px;min-width:2px}.monitor.solto{position:fixed;inset:0;width:auto;z-index:50}.so-monitor .rodando{display:none}.embutido .rodando{background:var(--cor-carga,revert-layer)}
'''
# correções das provas
tr(R,'"Reset" => { let i = self.ctrl_arg(a.first(), e, f)?; self.zera(i); NADA }','"Reset" => { let i = self.ctrl_arg(a.first(), e, f)?; self.zera(i); self.reinicia_comp(i)?; NADA }')
tr(I,'let n = s(a, "app")?; let d = doc_exec(c, n)?; let quer =','let n = s(a, "app")?; let mut d = doc_exec(c, n)?; { let (mut v, mut k) = (std::collections::BTreeSet::new(), std::collections::BTreeSet::new()); for x in lista(&d, "testes") { for f in ["OnTestCaseStart", "OnTestCaseComplete", "OnTestSuiteComplete"].iter().map(|q| txt(x, q)).chain(lista(x, "casos").iter().flat_map(|q| lista(q, "passos")).map(|q| txt(q, "formula"))) { if let Ok(a) = fx::ler(f) { criadas(&a, &mut v, &mut k) } } } for (q, l) in [("_vars", v), ("_cols", k)] { for x in l { if !lista(&d, q).iter().any(|y| *y == json!(x)) { arr(&mut d, q).push(json!(x)) } } } } let quer =')
T['ui/apps/apps.css']+='.palco{font-family:var(--app-fonte,inherit)}\n'
# importações
tr(A,"import { usaApp } from './pintor2.js';","import { midia, usaApp } from './pintor2.js';\nimport { APARELHO, avancado, monitorSolto } from './estudio3.js';")
tr(S,"import { rodar } from './pintor.js';","import { rodar } from './pintor.js';\nimport { camposGaleria, paleta } from './estudio3.js';")
if erros: print('\n'.join(erros)); sys.exit(1)
if faz:
    for f,t in T.items(): open(W+f,'w',encoding='utf8',newline='').write(t)
print('ok',len(T))
