"""Põe "Editar no Estúdio" no visor de fotos do Arquivos."""
import sys
p=sys.argv[1]; s=open(p,encoding='utf8').read()
a="V.tipo === 'foto' ? button('foto_editar') : null,"; assert s.count(a)==1
s=s.replace(a,a+" V.tipo === 'foto' ? button('editar_estudio') : null,"); open(p,'w',encoding='utf8',newline='\n').write(s)
q=p.replace('visor.js','foto.js'); s=open(q,encoding='utf8').read(); a="{ enabled: () => !X && foto1() });"; assert s.count(a)==1
s=s.replace(a,a+" R('editar_estudio', 'Editar no Estúdio', 'design_ideas', () => C.novaJanela({ app: 'estudio', hash: 'foto=' + encodeURIComponent(K.um().caminho) }), { enabled: () => !X && foto1() });"); open(q,'w',encoding='utf8',newline='\n').write(s)
