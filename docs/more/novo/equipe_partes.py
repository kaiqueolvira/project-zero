"""Segunda camada da equipe: compartilhar partes, autor, leitura e atalhos."""
U='crates/more/ui/'
def ed(p,*tr,raiz=U):
    s=open(raiz+p,encoding='utf8').read()
    for a,b in tr:
        if b in s: continue
        assert s.count(a)==1,(p,s.count(a),a[:100]); s=s.replace(a,b)
    open(raiz+p,'w',encoding='utf8',newline='\n').write(s)
ed('comum/equipe.js',
 ("export const itemAtual = () => { const a = o?.atual?.();","let outro = null; // o que se compartilha sem estar aberto: um kit, um prompt, um componente\nconst alvo = () => outro ?? o?.atual?.();\nexport const itemAtual = () => { const a = alvo();"),
 ("R('equipe_compartilhar', 'Compartilhar', 'share', async () => {\n    const a = o.atual();","R('equipe_compartilhar', 'Compartilhar', 'share', async x => { outro = x?.tab ? x : null; try {\n    const a = alvo();"),
 ("if (n.raiz !== a.id) await o.abrir({ tab: a.tab, id: n.raiz }); await ler(); }","if (outro) { outro = { ...a, id: n.raiz }; if (n.raiz !== a.id) await o.abrir(outro); } else if (n.raiz !== a.id) await o.abrir({ tab: a.tab, id: n.raiz }); await ler(); }"),
 ("{ rotulo: it.meu ? 'Parar de compartilhar' : 'Sair deste item' }))]; });\n  });","{ rotulo: it.meu ? 'Parar de compartilhar' : 'Sair deste item' }))]; });\n  } finally { outro = null; mostra(); } });"),
 ("/** Marca de \"não lida\"","/** O nome desta pessoa na equipe, ou vazio. */\nexport const meuNome = () => E.ligada ? E.nome ?? '' : '';\n/** Marca de \"não lida\""),
 ("  let falas = [], resp","  C.atalho('alt+shift+s', 'equipe_compartilhar'); for (const k of o.sinc ?? []) C.atalho(k, 'equipe_sinc');\n  let falas = [], resp"))
ed('video/index.html',("soIcone('marca_renomear')","soIcone('equipe_compartilhar', { tab: 'marcas', id: m.id, titulo: m.nome }, { title: 'Compartilhar o kit' }), soIcone('marca_renomear')"),
 ("abrir: a => C.direto('abrir', a.id) });","abrir: async a => { if (a.tab !== 'marcas') return C.direto('abrir', a.id); kit = a.id; await carregar(); } });"))
ed('midia/index.html',("C.menu(e.clientX, e.clientY, ['lista_renomear', 'lista_favorita', 'lista_excluir']); });","C.menu(e.clientX, e.clientY, ['lista_renomear', 'lista_favorita', { id: 'equipe_compartilhar', arg: { tab: 'listas', id: l.id, titulo: l.nome } }, 'lista_excluir']); });"),
 ("abrir: a => C.direto('abrir', a.id) });","abrir: a => a.tab === 'midias' ? C.direto('abrir', a.id) : carregar() });"))
ed('assistente/index.html',("p.id ? soIcone('prompt_mudar', p,","p.id ? soIcone('equipe_compartilhar', { tab: 'prompts', id: p.id, titulo: p.nome }, { title: 'Compartilhar ' + p.nome }) : null, p.id ? soIcone('prompt_mudar', p,"))
ed('planos/casa.js',("soIcone('port_editar', f.id,","soIcone('equipe_compartilhar', { tab: 'portfolios', id: f.id, titulo: f.nome }, { title: 'Compartilhar ' + f.nome }), soIcone('port_editar', f.id,"))
ed('planos/app.js',("abrir: async a => { await carregar(); await C.direto('abrir_plano', a.id); } });","abrir: async a => { await carregar(); if (a.tab === 'planos') await C.direto('abrir_plano', a.id); } });"))
ed('blocos/index.html',("{ id: 'comp_excluir', arg: b.comp }]","{ id: 'equipe_compartilhar', arg: { tab: 'componentes', id: b.comp, titulo: K[b.comp]?.titulo } }, { id: 'comp_excluir', arg: b.comp }]"),
 ("abrir: async a => { await carregar(); await C.direto('abrir_espaco', a.id); },","abrir: async a => { await carregar(); if (a.tab === 'espacos') await C.direto('abrir_espaco', a.id); },"))
s=open(U+'quadro/index.html',encoding='utf8').read(); s=s.replace("C.prefs.autor","(EQ.meuNome() || C.prefs.autor)"); open(U+'quadro/index.html','w',encoding='utf8',newline='\n').write(s)
ed('tarefas/app.js',("abrir: a => C.direto('abrir_lista', a.id) });","abrir: a => C.direto('abrir_lista', a.id), sinc: ['ctrl+r'] });"))
ed('notas/index.html',("onde: () => S.arv.paginas.find","sinc: ['f9', 'shift+f9'], onde: () => S.arv.paginas.find"))
ed('equipe.rs',('r("componentes", "nome")','r("componentes", "titulo")'),('filhas: &[("cartoes", "plano", "planos")] }]),','filhas: &[("cartoes", "plano", "planos")] }, Raiz { tab: "portfolios", titulo: "nome", filhas: &[("planos", "*", "portfolios"), ("cartoes", "plano", "planos")] }]),'),raiz='crates/more/src/')
