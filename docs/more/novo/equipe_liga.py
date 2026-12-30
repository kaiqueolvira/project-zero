"""Liga a pasta da equipe em cada app. Uso (da raiz): python -X utf8 docs/more/novo/equipe_liga.py"""
U='crates/more/ui/'
def ed(p,*tr):
    s=open(U+p,encoding='utf8').read()
    for a,b in tr:
        if b in s: continue
        assert s.count(a)==1,(p,s.count(a),a[:90]); s=s.replace(a,b)
    open(U+p,'w',encoding='utf8',newline='\n').write(s)
def fim(p,linha,antes=None):
    """Põe a ligação no fim do módulo (ou antes de um trecho)."""
    s=open(U+p,encoding='utf8').read()
    if 'equipe.js' in s: return
    l="import * as EQ from './equipe.js'; "+linha+'\n'; m=antes or ('</script></body></html>' if p.endswith('.html') else None)
    if m: i=s.rindex(m); s=s[:i]+l+s[i:]
    else: s=s.rstrip('\n')+'\n'+l
    open(U+p,'w',encoding='utf8',newline='\n').write(s)
fim('quadro/index.html',"""let rato = null; tela.addEventListener('pointermove', e => { const r = tela.getBoundingClientRect(); rato = [(e.clientX - r.left - V.x) / V.z, (e.clientY - r.top - V.y) / V.z]; }); tela.addEventListener('wheel', () => EQ.largar(), { passive: true }); tela.addEventListener('pointerdown', () => EQ.largar());
const setas = C.el('div', { class: 'eq-cs', 'aria-hidden': 'true' }); tela.parentElement.append(setas); C.estilo('.eq-cs{position:absolute;inset:0;overflow:hidden;pointer-events:none}.eq-cs span{position:absolute;transition:left .4s,top .4s;display:flex;align-items:center;gap:2px;font-size:12px;color:var(--fg)}.eq-cs b{color:#fff;border-radius:8px;padding:0 6px}');
EQ.equipe({ atual: () => Q ? { tab: 'quadros', id: Q.id, titulo: Q.nome } : null, abrir: a => C.direto('abrir_quadro', a.id), ponto: () => rato, vista: () => { const r = tela.getBoundingClientRect(); return [(r.width / 2 - V.x) / V.z, (r.height / 2 - V.y) / V.z, V.z]; }, seguir: ([x, y, z]) => { const r = tela.getBoundingClientRect(); V.z = z; V.x = r.width / 2 - x * z; V.y = r.height / 2 - y * z; ver(); setas.replaceChildren(); }, mudou: E => setas.replaceChildren(...E.perto.filter(p => p.x != null).map(p => { const c = EQ.bolinha(p.nome).style.background; return C.el('span', { style: `left:${p.x * V.z + V.x}px;top:${p.y * V.z + V.y}px` }, C.el('i', { style: `border:6px solid transparent;border-top-color:${c};border-left-color:${c}` }), C.el('b', { style: `background:${c}` }, p.nome)); })) });""")
fim('historias/index.html',"EQ.equipe({ atual: () => H ? { tab: 'historias', id: H.id, titulo: H.titulo } : null, abrir: a => C.direto('abrir', a.id) });")
fim('blocos/index.html',"EQ.equipe({ atual: () => { const i = P?.espaco ?? EV, e = E.espacos.find(e => e.id === i); return e ? { tab: 'espacos', id: e.id, titulo: e.nome } : null; }, abrir: async a => { await carregar(); await C.direto('abrir_espaco', a.id); }, onde: () => P?.titulo ?? '' });")
fim('midia/index.html',"EQ.equipe({ atual: () => M ? { tab: 'midias', id: M.id, titulo: M.nome } : null, abrir: a => C.direto('abrir', a.id) });")
fim('assistente/index.html',"EQ.equipe({ atual: () => K ? { tab: 'conversas', id: K.id, titulo: K.nome } : null, abrir: a => a.tab === 'conversas' ? C.direto('abrir', a.id) : carregar() });")
for a in('estudio','video'): fim(a+'/index.html',"EQ.equipe({ atual: () => P?.id ? { tab: 'projetos', id: P.id, titulo: P.nome } : null, abrir: a => C.direto('abrir', a.id) });")
fim('tarefas/app.js',"EQ.equipe({ atual: () => { const l = S.info.listas.find(l => l.id === S.onde.lista); return l && l.id !== 'tarefas' ? { tab: 'listas', id: l.id, titulo: l.nome } : null; }, abrir: a => C.direto('abrir_lista', a.id) });")
fim('planos/app.js',"EQ.equipe({ atual: () => { const p = !S.casa && S.planos.find(p => p.id === S.pid); return p ? { tab: 'planos', id: p.id, titulo: p.nome } : null; }, abrir: async a => { await carregar(); await C.direto('abrir_plano', a.id); } });")
fim('listas/app.js',"EQ.equipe({ atual: () => { const l = S.listas.find(l => l.id === S.li); return l ? { tab: 'listas', id: l.id, titulo: l.nome } : null; }, abrir: async a => { await carregar(); await C.direto('abrir_lista', a.id); } });")
fim('notas/index.html',"EQ.equipe({ atual: () => { const b = S.arv.blocos.find(b => b.id === S.bloco); return b ? { tab: 'blocos', id: b.id, titulo: b.nome } : null; }, abrir: async a => { await lerArvore(); await C.direto('abrir_bloco', a.id); }, onde: () => S.arv.paginas.find(p => p.id === S.pag?.id)?.titulo ?? '' });")
fim('agenda/index.html',"EQ.equipe({ atual: () => { const l = S.calendarios.filter(c => !c.fixo), c = l.find(c => c.id === ca.calEscolhido()) ?? l[0]; return c ? { tab: 'calendarios', id: c.id, titulo: c.nome } : null; }, abrir: async a => { await recarregar(); ca.escolherCal(a.id); await ver('calendario'); } });")
