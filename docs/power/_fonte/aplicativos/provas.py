# Liga cada item reauditado à conferência que prova o efeito e regrava novo-N.tsv.
# uso: provas.py [--faz]   (sem --faz só mostra o que não achou)
import re, sys, glob, collections
D='docs/power/_fonte/aplicativos/'; T='tests/power/partes/apps-'
M='''
44 45 arremate|coluna com rótulos iguais
61 miudos|imagem no palco
82 contas|AddColumns({a: 2}
97 contas|ForAll recusa
101 contas|Table({a: 1}, {b: 2})
103 contas|CountA(["a", "", "c"])
106 efeitos|coluna nova nos antigos
119 contas|Refresh relê
120 contas|Defaults(peca).qtd
121 contas|Choices(peca.cor, "Az")
139 contas|Concatenate(Sequence(2)
162 miudos|idioma do navegador
166 contas|Match.OptionalNonSpaces
184 efeitos|Rand fica
214 contas|Date(99, 1, 1)
251 252 efeitos|tipos do erro
254 efeitos|o mesmo aviso não se repete
256 efeitos|erros por fórmula desligado
257 258 259 efeitos|volta inversa de
260 efeitos|monta Chaves
264 efeitos|corta em 500
269 efeitos|PDF gerado e opções valem
272 efeitos|SetFocus em
282 efeitos|Enable dá a posição
283 efeitos|Disable zera
287 289 efeitos|foto do perfil
320 960 efeitos|Connection.Connected falso
321 efeitos|rede tarifada
683 efeitos|BackEnabled
686 687 efeitos|tamanhos
678 efeitos|StartScreen recusa variável e coleção
643 efeitos|coluna única
271 efeitos|recusa outra tela
334 arremate|insere pelos populares
338 arremate|cor pronta
339 miudos|imagem no palco
369 arremate|filtro por categoria
374 arremate|abre o painel do achado
376 arremate|limite de 64 MB
381 arremate|expande arrastando
393 arremate|Enter com a lista aberta
414 arremate|desagrupou
422 arremate|arrasto com Alt
426 arremate|regiões com Ctrl+F6
434 detalhes|Reset volta ao padrão
444 556 602 detalhes|raio no moderno
474 detalhes|limpar formatação
492 detalhes|ItemPaddingLeft
495 detalhes|deslizante só leitura
496 detalhes|hover do trilho
497 detalhes|ShowValue da nota
498 detalhes|data em outro idioma
499 detalhes|StartYear e EndYear
502 504 detalhes|Start falso não anda
506 detalhes|SelectionThickness
508 detalhes|clique da figura
517 miudos|só o que tem AutoPause para
522 detalhes|Error da imagem
523 detalhes|baixou
528 532 fim|câmera e microfone escolhidos
535 miudos|FindPrevious
536 miudos|N avança
539 541 miudos|bipou e vibrou
545 546 detalhes|NumberOfSeries
548 detalhes|rótulo dentro
550 549 miudos|bloco filtrado
559 detalhes|sombras
560 detalhes|primeira linha já escolhida
564 detalhes|SelectedColor
565 detalhes|largura automática
566 detalhes|OnSelectLink
572 detalhes|indicador de carga
573 detalhes|limite de 5.000 pinos
577 detalhes|zoom de 0 a 22
579 detalhes|inclinou
580 detalhes|cor e ícone do pino
581 detalhes|InfoCards None
582 detalhes|OnChange do mapa
583 detalhes|nome da forma
584 fim|GeoJSON até 500 formas
589 detalhes|STL e GLB abrem
590 detalhes|pinos aparecem
592 detalhes|OnChange do 3D
599 arremate|grupo Moderno some
607 detalhes|Hover mostra
608 detalhes|conta os não salvos
609 610 detalhes|OnSelect e LastSelectedFile
612 detalhes|Colorful muda por nome
613 detalhes|ItemTooltip
619 detalhes|Critical
629 630 detalhes|MinCardWidth e CardImageRatio
632 665 detalhes|LabelPosition
633 detalhes|texto dos itens no combo
635 detalhes|DelayOutput
636 detalhes|LongAbbreviated
638 detalhes|texto na lista
639 arremate|FilledDarker de início
641 detalhes|faceta por data
646 detalhes|IconStyle
655 detalhes|texto nas opções
656 detalhes|ícone da nota
657 detalhes|ControlSize
661 detalhes|OnSelect do rótulo
662 detalhes|entrada de busca
664 detalhes|estado de erro
666 673 detalhes|linhas além de 200
669 detalhes|PageSize inválido vira 100
671 detalhes|coluna de imagem
672 detalhes|ícone na coluna
675 detalhes|ShowFooter
702 arremate|variável some
708 arremate|boas-vindas
710 arremate|cabeçalho e formulário
711 arremate|cabeçalho e tabela
712 arremate|tabela e formulário
714 arremate|dividida empilha
716 arremate|tela de e-mail
719 844 864 arremate|ajustar à tela
865 arremate|sem ajustar à tela
730 arremate|contêiner automático não deixa arrastar
735 arremate|lápis da galeria
737 arremate|Campos liga a coluna
749 fim|giro da galeria
770 miudos|texto de Error
794 fim|notas da biblioteca
803 miudos|a torção muda os tons
810 arremate|a tabela continua no Dados
820 arremate|editar tabela
823 arremate|sublinhado de delegação
832 miudos|fotos na galeria
833 miudos|foto guardada na tabela
835 fim|fluxo a partir de modelo
836 arremate|fórmula gravada
837 miudos|resposta do fluxo na fórmula
838 arremate|editar e atualizar fluxo
851 arremate|filtro por dono
855 arremate|ícone próprio
856 arremate|salvamento automático
867 arremate|notificações do aparelho
870 fim|suporte mostra a versão do estúdio
888 arremate|cor do iframe
918 arremate|foco nos filhos da galeria
919 arremate|monitor em janela
928 arremate|detalhes da sessão
933 arremate|passos novos no lugar
943 arremate|copiar código
965 arremate|filtro do aparelho
967 miudos|abre por QR
971 portal|descrição ao criar
972 fim|barra do editor do modelo
973 977 modelo2|prévia acompanha
974 975 modelo2|páginas e dados
976 modelo2|automação
985 986 portal|idioma da pessoa
990 portal|só as exibições escolhidas
991 modelo2|editar no Dados e voltar
992 modelo2|ícone e descrição
994 portal|validação aponta o que falta
995 portal|página ao lado
998 portal|Navigate para exibição
999 1001 modelo2|formulário pedido pela página
1002 portal|Back volta à página anterior
1004 portal|página no formulário
1006 modelo2|descrição do formulário
1012 1044 1013 portal|duas ordens da exibição
1043 modelo2|letras seguem a ordem
1049 portal|todas as atividades
1051 1052 modelo2|grupo e total somem ao reabrir
1068 portal|gráfico ao lado
1087 fim|árvore acha o campo oculto
1105 fim|calendário pelas colunas escolhidas
1107 fim|desenhar e apagar
1145 modelo2|.recom
1148 portal|Relacionado
1149 portal|lista ao lado
1152 fim|pesquisa troca a exibição
1159 portal|link e e-mail
1172 portal|limpar filtros
1180 fim|e-mail lido na linha do tempo
1200 modelo2|gráfico pessoal
1201 modelo2|vários fluxos
1202 1204 1190 modelo2|fluxo único e padrão
1184 1186 1187 modelo2|painel do sistema e pessoal
1192 modelo2|bloco do item painel
1218 modelo2|processo em até cinco tabelas
1222 fim|três buscas e sete registros
1232 modelo2|exporta além da página
1238 modelo2|importar .zip
1245 1246 portal|relatório
1255 portal|página inicial
1256 portal|linhas por página
1268 portal|densidade
1270 portal|central de avisos
1271 portal|aviso desligado e com outro tempo
1272 portal|sobre
1276 fim|F4 e Alt+seta abrem a lista
1279 1280 1283 modelo2|tema
1282 portal|cor de fundo do topo
1290 portal|comentário na navegação
1292 portal|monitor
1300 modelo2|fluxo em duas linhas
14 46 arremate|separador pelo idioma
1019 1022 1023 1027 1028 1029 1092 modelo2|grade nasce simples e salva sozinho
993 modelo2|telefone: abas fixas e comandos no pé
1269 modelo2|campos do visual novo
'''
src={}
def acha(p,n):
    if p not in src: src[p]=open(T+p+'.mjs',encoding='utf8').read().split('\n')
    for q in ("'"+n+"'","'"+n,n):
        for i,l in enumerate(src[p],1):
            if q in l: return i
alvo={}; ruim=[]
for l in M.strip().split('\n'):
    nums,nome=re.match(r'((?:\d+ )+)(.+)',l).groups(); p,n=nome.split('|',1); i=acha(p,n)
    if not i: ruim.append(l)
    for k in nums.split(): alvo[k]=f'apps-{p}.mjs:{i} ({n})'.replace('\t',' ')
print('sem achar:',ruim); fica=[]; c=collections.Counter()
for f in sorted(glob.glob(D+'novo-*.tsv')):
    out=[]
    for l in open(f,encoding='utf8').read().rstrip('\n').split('\n'):
        a=l.split('\t')
        if a[0] in alvo and a[1] in 'tpf': a=[a[0],'x',alvo[a[0]]]
        elif a[1]=='t': fica.append(a[0]+' '+a[2][:110])
        c[a[1]]+=1; out.append('\t'.join(a))
    if '--faz' in sys.argv: open(f,'w',encoding='utf8',newline='\n').write('\n'.join(out)+'\n')
print(dict(c)); print('\n'.join(fica))
