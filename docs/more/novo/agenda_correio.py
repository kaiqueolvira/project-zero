"""Encaixa o correio pela rede na Agenda. Uso (da raiz): python -X utf8 docs/more/novo/agenda_correio.py <pasta do grupo, ex.: crates/more> [--testes]"""
import sys, shutil
D=sys.argv[1]+'/'; N='docs/more/novo/'
def ed(p,*tr):
    s=open(D+p,encoding='utf8').read()
    for a,b in tr:
        if b in s: continue
        assert s.count(a)==1,(p,s.count(a),a[:90]); s=s.replace(a,b)
    open(D+p,'w',encoding='utf8',newline='\n').write(s)
for f in('correio.rs','agenda_rede.rs'): shutil.copy(N+f,D+'src/'+f)
shutil.copy(N+'agenda/correio.js',D+'ui/agenda/correio.js')
ed('Cargo.toml',('cfb = "0.14"','cfb = "0.14"\nnative-tls = "0.2"'),('"Win32_Globalization"','"Win32_Security_Credentials", "Win32_Globalization"'))
ed('src/lib.rs',('mod base;','mod base; mod correio; mod agenda_rede;'))
ed('src/agenda.rs',('cmds.extend(agenda_extra::cmds());','cmds.extend(agenda_extra::cmds()); cmds.extend(crate::agenda_rede::cmds());'),
 ('("tarefas_dia", T::Bool,','("desfazer_envio", T::Num, "segundos para desfazer o envio, de 0 a 30"), ("conta_padrao", T::Txt, "conta que envia"), ("tarefas_dia", T::Bool,'))
ed('src/agenda_mais.rs',('"formularios"] { tab(v, t); }','"formularios", "contas"] { tab(v, t); }\n    if !linhas(v, "contas").is_empty() && !linhas(v, "pastas").iter().any(|p| p["id"] == "saida") { let i = linhas(v, "pastas").iter().position(|p| p["id"] == "enviados").unwrap_or(0); tab(v, "pastas").insert(i, json!({"id":"saida","nome":"Caixa de Saída","fixa":true})) }'))
ed('ui/agenda/email.js',("enviados: 'send', arquivo:","enviados: 'send', saida: 'send_clock', arquivo:"))
ed('ui/agenda/compor.js',
 ("button('exportar_eml', 'primary'), button('anexar_menu')","...(S.contas?.length ? [button('enviar', 'primary'), soIcone('enviar_opcoes'), button('exportar_eml')] : [button('exportar_eml', 'primary')]), button('anexar_menu')"),
 ("el('p', { class: 'aviso2' }, icon('info'), 'O envio pela internet ainda não existe aqui. Exporte em .eml e abra no seu programa de e-mail para enviar.')","m.envio?.erro || m.pasta === 'saida' ? el('p', { class: 'aviso2' }, icon('info'), m.envio?.erro ? 'Não saiu: ' + m.envio.erro + '. Use Enviar e receber para tentar de novo.' : 'Vai sair em ' + dataFmt(m.envio?.quando ?? '') + '. Para mudar, desfaça o envio.') : S.contas?.length ? null : el('p', { class: 'aviso2' }, icon('info'), 'Para enviar daqui, cadastre uma conta em Arquivo, Contas de e-mail. Sem conta, exporte em .eml e abra no seu programa de e-mail.')"),
 ("g.mostrar_de ? tr('De'","S.contas?.length > 1 ? tr('Conta', rasc_conta(m)) : null, g.mostrar_de ? tr('De'"),
 ("// ---------- tela do rascunho ----------","// ---------- tela do rascunho ----------\nconst rasc_conta = m => { const s = el('select', { class: 'input', 'aria-label': 'Conta' }, ...S.contas.map(k => el('option', { value: k.id }, k.nome ? `${k.nome} <${k.email}>` : k.email))); s.value = m.conta || S.config.conta_padrao || S.contas[0].id; return s; };\nexport const conta = () => $('select[aria-label=Conta]', rasc?.caixa ?? document)?.value ?? '';"))
ed('ui/agenda/index.html',
 ("import * as im from './imprimir.js';","import * as im from './imprimir.js'; import * as cr from './correio.js'; cr.comandos();"),
 ("g('Novo', 'novo_email', 'modelos_menu')","g('Novo', 'novo_email', 'modelos_menu'), g('Correio', 'enviar_receber', 'enviar')"),
 ("g('App', 'imprimir', 'opcoes'","g('App', 'contas', 'imprimir', 'opcoes'"),
 ("'O app não envia. Escreva, use Exportar .eml e abra o arquivo no seu programa de e-mail.'","'Cadastre a sua conta em Arquivo, Contas de e-mail. Depois escreva e use Enviar (Ctrl+Enter). Sem conta, a Agenda não acessa a internet: use Exportar .eml.'"),
 ("T('f12', 'salvar_como', mail","T(['ctrl+enter', 'alt+s'], 'enviar', () => mail() && !!em.E.msg?.rascunho, { ...E, ...X }); T('f9', 'enviar_receber', undefined, { ...E, ...X }); T('f12', 'salvar_como', mail"),
 ("await tq(); setInterval(tq, 30000);","await tq(); setInterval(tq, 30000); cr.ligar(async () => { if (!editando()) await muda(); else await estado(); });"),
 ("'tique', 'sugestoes'","'tique', 'correio_tique', 'contas', 'conta_sugerir', 'conta_testar', 'sugestoes'"),
 ("</style></head>",".aviso-envio{position:fixed;left:50%;bottom:36px;transform:translateX(-50%);z-index:60;display:flex;gap:12px;align-items:center;padding:8px 16px;border-radius:8px;background:var(--card);border:1px solid var(--line);box-shadow:0 8px 24px #0004}.aviso-envio[hidden]{display:none}.contas .linha{align-items:center;gap:8px}.contas .t{flex:1;min-width:0;display:flex;flex-direction:column}.contas i.cor{width:10px;height:10px;border-radius:50%;flex:none}\n</style></head>"))
if '--testes' in sys.argv:
    for f in('servidor.mjs','rede.mjs'): shutil.copy(N+'agenda_teste/'+f,'tests/more/agenda/'+f)
print('correio encaixado em',D)
