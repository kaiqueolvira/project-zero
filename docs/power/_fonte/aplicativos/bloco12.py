# Bloco 12: página embutida ocupa o espaço todo com fundo opaco; prévia do estúdio se identifica (Host.Version vazio). Aplicado uma vez.
W='target/apcopia/crates/power/'
def ed(p, trocas):
    s=open(W+p,encoding='utf8',newline='').read()
    for a,b in trocas:
        assert s.count(a)==1,(p,s.count(a),a[:90]); s=s.replace(a,b)
    open(W+p,'w',encoding='utf8',newline='').write(s)
ed('ui/apps/apps.css',[(".embutido .rodando{background:var(--cor-carga,revert-layer)}",".embutido .rodando{background:var(--cor-carga,var(--bg))}.embutido .rodando .caixa{margin:0}.embutido .rodando .moldura{box-shadow:none}")])
ed('ui/apps/apps.js',[("() => executar(E.tela),","() => executar(E.tela, { estudio: true }),"),("publicada: x.publicada, caixa,","publicada: x.publicada, estudio: x.estudio, caixa,")])
ed('ui/apps/pintor.js',[("gravar, publicada }) => {","gravar, publicada, estudio }) => {"),("...(publicada ? { publicada } : {}),","...(publicada ? { publicada } : {}), ...(estudio ? { estudio } : {}),")])
# segunda metade, aplicada depois: o comando Executar e o Reiniciar também são do estúdio
def parte2():
    ed('ui/apps/apps.js',[("'play', () => executar(), {","'play', () => executar(null, { estudio: true }), {"),
    ("const f = E.run; f.x.fechar(); await executar(); }","const f = E.run; f.x.fechar(); await executar(null, { estudio: f.estudio }); }"),("E.run = { n, mon, caixa };","E.run = { n, mon, caixa, estudio: x.estudio };")])
