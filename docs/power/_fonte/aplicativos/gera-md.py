# uso: gera-md.py <app> : junta cabeçalho (cab-<app>.md, com <!--totais--> e o fim em fim-<app>.md) e inventário classificado
import sys, runpy
app=sys.argv[1]; m=runpy.run_path(f'estado-{app}.py',run_name='m')
cab=open(f'cab-{app}.md',encoding='utf8').read().rstrip(); fim=open(f'fim-{app}.md',encoding='utf8').read().rstrip()
txt=cab+'\n\n<!--totais-->\n<!--/totais-->\n\n## Lacunas da pesquisa\n'+'\n'.join('- '+g for g in m['gaps'])+'\n\n<!--inventario-->\n'+'\n'.join(m['out']).strip()+'\n<!--/inventario-->\n\n'+fim+'\n'
open(f'C:/Users/Kaiqu/Desktop/Claude/pessoal/superoffice/docs/power/{app}.md','w',encoding='utf8',newline='\n').write(txt); print(len(m['out']))
