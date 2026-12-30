# Classificação do inventário do BI. Regra: [x] só com código E teste do efeito; na dúvida, o estado mais baixo.
import re
def R(s):
    o=set()
    for p in s.split():
        a,_,b=p.partition('-'); o|=set(range(int(a),int(b or a)+1))
    return o
FT='existe; falta teste'
# --- DAX, pelo nome: const FUNCOES de crates/power/src/bi/dax.rs ---
DAX=set('''SUM AVERAGE MIN MAX COUNT COUNTA COUNTBLANK COUNTROWS DISTINCTCOUNT DISTINCTCOUNTNOBLANK MEDIAN PRODUCT STDEV.P STDEV.S VAR.P VAR.S PERCENTILE.INC PERCENTILE.EXC
SUMX AVERAGEX MINX MAXX COUNTX COUNTAX MEDIANX PRODUCTX STDEVX.P STDEVX.S CONCATENATEX RANKX
CALCULATE CALCULATETABLE FILTER ALL ALLNOBLANKROW ALLEXCEPT ALLSELECTED REMOVEFILTERS KEEPFILTERS VALUES DISTINCT RELATED RELATEDTABLE USERELATIONSHIP CROSSFILTER TREATAS SELECTEDVALUE HASONEVALUE HASONEFILTER ISFILTERED ISCROSSFILTERED ISINSCOPE LOOKUPVALUE EARLIER
SUMMARIZE SUMMARIZECOLUMNS ADDCOLUMNS SELECTCOLUMNS TOPN CROSSJOIN UNION INTERSECT EXCEPT ROW DATATABLE GENERATESERIES GENERATE CALENDAR CALENDARAUTO
TOTALYTD TOTALQTD TOTALMTD DATESYTD DATESQTD DATESMTD SAMEPERIODLASTYEAR DATEADD PARALLELPERIOD PREVIOUSDAY PREVIOUSMONTH PREVIOUSQUARTER PREVIOUSYEAR NEXTDAY NEXTMONTH NEXTQUARTER NEXTYEAR DATESBETWEEN DATESINPERIOD FIRSTDATE LASTDATE STARTOFMONTH ENDOFMONTH STARTOFQUARTER ENDOFQUARTER STARTOFYEAR ENDOFYEAR
IF SWITCH AND OR NOT TRUE FALSE IFERROR COALESCE BLANK ISBLANK ISERROR ISNUMBER ISTEXT ISEMPTY ERROR
DIVIDE ABS ROUND ROUNDUP ROUNDDOWN INT TRUNC CEILING FLOOR MOD POWER SQRT EXP LN LOG LOG10 SIGN PI QUOTIENT RAND RANDBETWEEN
CONCATENATE LEFT RIGHT MID LEN UPPER LOWER TRIM SUBSTITUTE REPLACE SEARCH FIND CONTAINSSTRING EXACT FORMAT VALUE FIXED REPT UNICHAR
DATE TIME YEAR QUARTER MONTH DAY HOUR MINUTE SECOND WEEKDAY WEEKNUM TODAY NOW EDATE EOMONTH DATEDIFF DATEVALUE'''.split())
# aparecem em teste que confere o resultado (testes.rs e bi-*.mjs)
DAXOK=set('''SUM CALCULATE SAMEPERIODLASTYEAR ADDCOLUMNS CALENDARAUTO YEAR MONTH BLANK COUNTROWS VALUES DISTINCTCOUNT SUMX AVERAGEX SUMMARIZECOLUMNS SUMMARIZE FILTER ALL DIVIDE TOTALYTD DATEADD PREVIOUSMONTH DATESINPERIOD MAX TOPN RANKX IF SWITCH TRUE IFERROR FORMAT ROUND MOD DATEDIFF DATE EOMONTH CONCATENATEX MAXX RELATED LOOKUPVALUE SELECTEDVALUE CROSSJOIN TREATAS GENERATESERIES CROSSFILTER EXCEPT PERCENTILE.INC KEEPFILTERS NOT ROW'''.split())
DAXP={'CALCULATETABLE':'existe; o teste aceita qualquer valor','SEARCH':'existe; só o erro foi testado','COUNT':'existe, mas aceita booleano; falta teste'}
# desde 23/12 a lista vem do próprio código e o [x] exige caso com resultado conferido
RB='C:/Users/Kaiqu/Desktop/Claude/pessoal/superoffice/crates/power/src/bi/'
_t=open(RB+'dax.rs',encoding='utf8').read(); _t=_t[_t.index('pub const FUNCOES'):]; _t=_t[:_t.index('\n];')]
DAX={f for l in re.findall(r'\("[^"]+", "([^"]+)"\)',_t) for f in l.split()}
_c=''.join(open(RB+f,encoding='utf8').read() for f in ('dax_casos.txt','dax_fin.txt','dax_fin.rs','testes.rs'))
DAXOK={f for f in DAX if re.search(r'(?<![\w.])'+re.escape(f)+r'\(',_c)}
SW='semana sempre de domingo a sábado, sem calendário próprio'; ST='o motor guarda todo número como decimal: deduz do tipo da coluna, da conversão ou do valor'; SR='radicais simplificados em português e inglês, sem os outros idiomas'
DAXP={**{f:SW for f in DAX if f.endswith('WEEK') or f.endswith('WTD')},**{f:ST for f in ('ISINT64','ISINTEGER','ISDOUBLE','ISDECIMAL','ISCURRENCY')},'TEXTCONTAINS':SR,'TEXTSIMILARITY':SR,'CUSTOMDATA':'sempre vazio: não há cadeia de conexão com esse dado'}
X=R("""16 18 19 21-23 26 29 30 497 502 504 514 548 549 553-556 573 582 586 587 592 594 595 597-599 606 608 610 618 619 631 638 642 645 653 714 716 728 731 732 756 758
884 886 892 893 896 897 906-908 911 937-939 947 960 961 968 969 972 975 987-990 992 993 1001 1002 1013 1014 1025 1031
1727 1796 1797 1912 2013-2016 2046 2051-2054 2092-2095 2146 2154 2201 2206 2207 2211 2212 2427""")
T=R("""17 20 24 25 27 28 609 613 639 641 648 650 898 940 941 944-946 948 949 950 954 973 974 976 977 996 999 1003 1024 1026-1030 1032 1033 1045
1737 1739 1768 1799 1851 1856 1857 1931 1933 2027 2047 2064 2068 2090 2118 2131 2155 2170 2172 2253 2283 2284""")
DES='troca de tipo testada; falta teste dos valores'
P={612:'falta teste da comparação sem diferenciar maiúsculas',717:'falta teste de d, ddd, dddd e yy',963:'chaves testadas; falta teste com várias agregações',984:'na atual testado; falta teste de coluna ausente e não cria consulta nova',2024:'primeiros testado; falta teste dos últimos',2204:'falta teste com filtro aplicado',
31:'testado só com uma coluna',505:'uma consulta por vez, sem guias',511:'sem cancelar nem rodar só o trecho',515:'mostra só no painel Dados',518:'exporta; falta copiar, ordenar e filtrar',519:'sem linha e coluna do erro',
550:'lista única, sem separar',551:'lista única, sem separar',558:'desativa o botão em vez de esconder',560:'existe no app; falta teste no BI',561:'a galeria fica no painel',562:'só o formato',563:'falta tipo, categoria e grupos',565:'poucos temas, sem galeria',569:'recalcula tudo',571:'sem hierarquias e pastas',572:'sem ícones de pasta e hierarquia',574:'sem busca nem opções da página',575:'painéis lado a lado, sem alternar',576:'painéis lado a lado, sem alternar',588:'falta teste no modo de leitura',589:'entre relatórios sem teste nem aviso de campo',590:'entre relatórios sem teste nem aviso de campo',591:'só a busca',600:'só ao criar',603:'falta teste de sumir do painel',607:'sem limite de 4 casas',
632:'exclui só pelo diagrama',633:'o teste só abre a janela',634:'sem prévia dos dados',637:'pelo menu, sem a tecla Delete',640:'vira muitos para um',643:'falta teste do cálculo',646:'falta teste do USERELATIONSHIP',652:'com vários campos no eixo, sem hierarquia salva',666:'só partes da data, sem calendário completo',699:'falta conferir o valor',700:'só a média',702:'falta trimestre e mês',703:'só acumulado e % do total',712:'só no modelo',713:'científico só digitando a máscara',715:'falta teste do zero',718:'sem n e nn',719:'só a data longa foi testada',721:'só abreviar, no cartão',724:'sempre pt-BR',725:'só na escolha do arquivo',730:'lista as planilhas; prévia só da primeira',733:'só arquivos importados por caminho',737:'detecta sozinho, sem escolha',738:'só quatro separadores',739:'sempre 2.000 linhas',755:'.xls sem teste; sem intervalos nomeados',
885:'barra única, sem guias',887:'aplica sozinho a cada etapa',888:'aplica sozinho a cada etapa',891:'sem mostrar o tempo',899:'sem arrastar',905:'sem busca',916:'só válido, erro e vazio',917:'sem gráfico',918:'sem filtro ao clicar',921:'sempre o conjunto todo',952:'uma regra por etapa',953:'só com várias etapas',955:'falta "entre"',956:'sem períodos relativos',959:'uma coluna por vez',964:'soma testada; falta "todas as linhas"',965:'sem percentil',967:'sempre agrega',970:'falta teste com coluna nova',971:'não cria consulta nova',982:'prefixo fixo',991:'só para o início',994:'só brasileiro e americano',995:'só ao importar',
1000:'sem caracteres especiais',1004:'só cada ocorrência, em colunas',1005:'só número repetido de caracteres; falta teste',1011:'só em coluna nova',1012:'usa fórmula DAX, não M',1023:'com IFERROR; falta teste',1034:'só a primeira ocorrência; falta teste',1035:'só a primeira ocorrência; falta teste',1038:'só na janela de estatísticas',1039:'multiplicar testado; sem divisão inteira',1041:'faltam exponencial, logaritmo e fatorial',1048:'só em anos',1049:'só mudando o tipo',1050:'só o ano foi testado',1051:'faltam dias no mês',1052:'só o número',1053:'só a do ano',1054:'falta dia do ano',1058:'só a hora',
1726:DES,1728:DES,1729:DES,1730:DES,1731:DES,1732:DES,1733:DES,1734:DES,1738:'sem múltiplos pequenos nem campos de dica',1741:'escolhe sozinho pela coluna',1742:'só valor fixo; falta teste',1745:'só texto próprio e nas colunas e linhas; falta teste',1746:'só liga e desliga; falta teste',1749:'só liga e desliga; falta teste',1751:'por série e por item, sem fx',1753:'só cor por série; falta teste',1758:'só liga e desliga; falta teste',1759:'só liga e desliga; o teste não confere o texto',
1771:'sem campo Detalhes; falta teste dos valores',1772:'sem ajuste do raio; falta teste dos valores',1773:'só o total; falta teste',1774:'valor e percentual, sem categoria nem posição; falta teste',1775:'um nível só; falta teste',1777:'só o percentual da primeira etapa; falta teste',1779:'sem legenda; falta teste dos valores',1780:'falta teste do tamanho das bolhas',
1804:'só nas linhas e com tamanho fixo',1821:'por nível, sem rótulo nem posição',1823:'sem rótulo nem formato próprio',1826:'só fundo e barras, na tabela toda',1829:'um clique testado; sem Shift',1830:'só pelo menu do campo',1836:'um número testado; falta teste com vários',1848:'só abreviar automático; falta teste',1852:'só duas cores; falta teste',1853:'só o percentual; falta teste',1854:'aparece sempre, sem opções; falta teste',1858:'só a cor do preenchimento; falta teste',
1899:'só da página, pela IA local; o teste só confere que aparece',1901:'texto livre, sem valores ligados aos dados',1910:'é uma janela que cria um gráfico, não um visual na página',1913:'só arquivo do computador',1915:'só proporcional e esticar; falta teste',1928:'abas Compilar e Formatar, sem Visual e Geral',1930:'restaura tudo, sem redefinir por cartão',1937:'só texto fixo',1941:'só cor, sem transparência; falta teste',1947:'só detalhar, foco, tabela e mais opções, sem escolher quais',1948:'usa o título, sem texto próprio',1951:'só a posição; falta teste',1952:'mostra os campos do visual; sem campos extras',
1963:'só do branco à cor do tema, na tabela e na matriz; falta teste',1969:'só escala de cor única; falta teste',1972:'só liga e desliga, sem negativos nem limites',1985:'só da primeira série; falta teste',1987:'valor fixo testado; sem fx e só em colunas e linhas',1990:'só da primeira série; falta teste',1993:'só o nome e o rótulo',2007:'acima de 8 séries junta em "Outros"',2010:'só corta nas primeiras categorias',2011:'só % do total geral',
2018:'sem busca nem contagem',2020:'uma condição testada; falta teste com e/ou',2021:'faltam negações de começa com e vazio; falta teste',2022:'só o maior que foi testado',2023:'falta teste',2025:'só "últimos N dias"',2030:'filtra ao detalhar, sem cartão no painel',2038:'liga e desliga só na edição',2044:'remove o filtro inteiro',2048:'"Nenhum" testado; falta teste do realçar',2049:'testado num visual; falta teste entre visuais',
2055:'dois campos, sem controle deslizante',2065:'soma com clique simples, sem opção',2075:'escolhe onde filtra, mas não onde aparece; falta teste',2107:'sem seleção, ordem nem nível de detalhe',2110:'sem reordenar',2119:'página fixa, sem fx',2127:'sem texto por estado',2128:'só cor de fundo; falta teste',
2137:'renomear testado pelo menu; falta teste do duplo clique',2138:'pelo menu, sem arrastar',2140:'tamanho real testado; falta teste dos outros dois',2141:'só medidas digitadas, sem tamanhos prontos',2144:'só cor',2147:'só ao mover; falta teste',2150:'com Shift o passo fica menor (1 px)',2151:'alça testada; falta teste das medidas',2152:'na página testado; falta teste entre páginas e arquivos',2156:'só à frente de todos',2157:'só atrás de todos',2158:'mostra e oculta; sem renomear nem reordenar',2164:'com Ctrl; sem retângulo',2165:'um formato para o texto todo; sem fonte, listas e sobrescrito',2168:'só cinco formas, sem texto nem rotação',2169:'sem efeitos',
2171:'só quatro modelos, numa lista',2174:'só cores, texto e fundo; falta teste na tela',2177:'oito cores, sem variações',2180:'só texto e fundo',2184:'sem cores recentes; falta teste',2199:'todas as opções; falta conferir o valor calculado',2200:'só as contagens; falta teste',2202:'abre numa janela, não ao lado',2205:'exporta a tabela inteira, sem os filtros do visual',
2240:'Tab chega aos visuais e botões, não aos pontos; falta teste',2241:'lê só o título do visual; falta teste',2243:'numa janela; falta teste pelo teclado',2257:'sai do foco e limpa a seleção',2261:'com Shift move menos (1 px)',2290:'tecla do próprio campo de texto; falta teste',2292:'tecla do próprio campo de texto; falta teste',2316:'busca só os comandos da faixa; falta teste no BI',
2324:'só a página, sem referência aos visuais',2326:'só vira gráfico, sem resposta em texto',2328:'resumo da página, sem escolher visuais nem notas de origem',2345:'só os primeiros N, sem filtro nem período; falta teste',2346:'só pizza, tabela e lista; falta teste',
2415:'o arquivo próprio (.sobi) faz esse papel; não abre nem grava .pbix',2426:'grava a cada mudança; falta teste de falha',2429:'as ocultas sempre ficam de fora, sem escolha',2430:'só em PNG e SVG',2439:'cola a tabela, sem página automática',2443:'só guias embaixo',2446:'a escolha do leitor fica gravada no relatório',2447:'alterna com a leitura; não há relatório publicado',2449:'só os ajustes, sem percentual',2454:'lista por data; falta teste',2455:'só a lista e as ações',2516:'só arquivos por caminho e o app Dados',2625:'vai para a lixeira, sem prazo nem botão para restaurar'}
CEL='aplicativo para celular'; SRV='só no serviço on-line'
F2={n:CEL for n in R('2627-2644')}|{n:SRV for n in R('2525 2526 2538 2539 2595')}
LOCAL=R('1922 2504 2601')  # marcados {rede}, mas dá para ligar ao app Fluxos desta máquina
INV={}                      # nenhum: ver as dúvidas no fim do arquivo fim-bi.md
DRV='precisa de driver que o dono teria de instalar'
SEM=R('1063-1083')  # sintaxe: cada item tem caso em casos.txt
N={n:DRV for n in R('764 775 776 777 783')}|{806:'precisa de Python instalado',807:'precisa de R instalado',1917:'precisa de Python instalado',1918:'precisa de R instalado'}
# --- editor de consultas, linguagem M e fontes (rodada de 23/12) ---
NX=R("725-727 730-732 734 735 738 740 742 746 750 756-760 762 802-805 808 884 886 889-933 937-1062 2307-2318")
RAIZ='C:/Users/Kaiqu/Desktop/Claude/pessoal/superoffice/crates/power/src/bi/m/'
MT=open(RAIZ+'casos.txt',encoding='utf8').read()+open(RAIZ+'testes.rs',encoding='utf8').read()
SD='monta a conexão pelo driver do fabricante; falta testar com um servidor de verdade'
NP={885:'sem a guia Ajuda',887:'aplica sozinho a cada etapa',888:'recarrega tudo, sem teste do valor',736:'anônima, usuário e senha e chave testadas; faltam Windows e conta organizacional',737:'escolhe a codificação; falta teste fora do UTF-8',739:'200 linhas testado; falta teste do arquivo inteiro',741:'páginas e junção; sem usar bordas; falta teste pela tela',743:'cabeçalhos testados; falta teste das partes e do tempo limite',744:'lista e mostra cada tabela, sem destacar na página',745:'por seletor CSS, sem digitar exemplos',747:'nome, extensão e subpastas; sem data',748:'só Importar, sem DirectQuery',749:'SQL e tempo limite; sem colunas de relação',782:SD,**{n:SD for n in R('763 765-774 778-781 784 785 788-800')}}
# --- modelo e consultas DAX (24/12) ---
NX|=R("498-501 503 505-509 512 513 516-529 531 532 571 595 596 600 601 604 620-622 632 644 646 651 652 667 675-684 692-694 696 698 712 720")-R("518 595")
NX|=R("534-536 539-546 708 709")  # cálculos visuais e TMDL
NP.update({537:"sem ROWPAGES, porque ainda não há múltiplos pequenos",538:"nível, coluna, HIGHESTPARENT, LOWESTPARENT e NONE; com dois eixos juntos o reinício não foi testado",706:"sem destaque de cores nem autocompletar",707:"arrasta e gera tudo; não envia para guia nova",710:"um painel só, com salto para a linha",711:"troca no texto do modelo, sem acompanhar quem usa o nome",511:'para de esperar o resultado, mas o cálculo termina no servidor; roda só as linhas marcadas',515:'na consulta mostra pela posição do cursor, não do mouse; falta teste',518:'copia, ordena e filtra; não redimensiona colunas',530:'todos menos CalendarRef, que depende de calendários no modelo',533:'na lista de Funções e no Explorador; não há projeto em pastas',602:'falta teste',605:'gravados, mas as perguntas em linguagem natural ainda não usam',616:'gravada; mapas e links ainda não usam',617:'a categoria é gravada; o link ainda não abre',627:'sem perspectivas e culturas, que ainda não existem'})
for q in list(P):
    if q in NX or q in NP: del P[q]
X=(X|NX)-set(NP); T=T-NX-set(NP); P.update(NP)
def feito(*l):
    for x in l:
        for n in (range(x[0],x[1]+1) if isinstance(x,tuple) else [x]):
            for z in (T,): z.discard(n)
            for z in (P,F2,N): z.pop(n,None)
            X.add(n)
# 24/12: eixos, moldura, formas e análise
feito((1798,1835),(1969,1976),1982,1984,(1726,1786),(1851,1858),(1904,1906),(1909,1909),(1928,1968),(1977,1981),(1985,2010))
# 24/12: cartoes, imagens e sobras dos multiplos
feito((1836,1846),1848,1849,1850,(1913,1916),1983)
P[1847]="linha, área, coluna e barra; falta o mapa de forma"; N.pop(1847,None)
# 24/12: gantt/árvore, mapas, texto, botões, script e perguntas
feito((1787,1795),(1887,1898),1859,1860,(1862,1873),(1875,1880),(1882,1883),1885,1886)
feito((1899,1903),1907,1908,1910,1911,1917,1922,2117,(2119,2121),(2124,2127),2130,2131,(2165,2168))
for k,t in {1861:"sem fronteiras, estradas e prédios prontos; só por camadas ou blocos de imagem que a pessoa aponta",1881:"existe; falta teste da legenda no mapa de forma",1918:"o código existe, mas o R não está instalado nesta máquina e não foi testado",2118:"existe; falta teste com indicador de verdade",2128:"preenchimento, imagem, borda e rotação testados; falta teste de sombra e brilho",2129:"texto fixo testado; falta teste por fx"}.items():
    N.pop(k,None); T.discard(k); F2.pop(k,None); P[k]=t
# 30/12: filtros, segmentações, navegação, página, tema, celular, painéis, alertas e metas (só o que tem teste do efeito)
feito((2017,2022),2025,2026,(2028,2029),(2031,2034),(2037,2039),2043,2044,2050,2055,(2058,2059),(2061,2062),2064,(2066,2068),2070,2071,(2074,2076),2079,2083,2084,2086,2089,2091,(2097,2103),2106,(2107,2114),2118,2122,2123,2135,2138,2139,2141,2142,2144,2145,(2147,2150),2153,2156,2157,(2158,2164),2171,2172,2174,(2175,2176),2177,(2181,2183),(2185,2188),(2190,2196),2198,(2223,2226),2228,(2230,2233),2235,2236,(2467,2470),(2473,2475),(2477,2485),2488,2489,2490,(2491,2492),(2495,2498),(2500,2502),(2505,2512),(2541,2559))
FT2=lambda l:[(X.discard(n),P.pop(n,None),T.add(n)) for n in R(l)]
FT2('2027 2036 2040 2042 2056 2057 2060 2063 2065 2069 2072 2073 2078 2080 2082 2087 2088 2096 2104 2105 2115 2116 2143 2178 2179 2180 2184 2197 2229 2486 2487 2493 2504')
for n,m in {2035:'muda pelo menu; falta teste do arraste',2041:'a trava é gravada; falta teste na leitura',2077:'clicáveis e com medida; falta teste da imagem',2081:'hierarquia, suspensa, busca e aparência testadas uma a uma; falta juntar tudo num estilo só',2085:'contém, não contém e começa com testados na tela; falta teste dos outros',2090:'existe; falta teste',2173:'os modelos prontos partem de uma base só',2132:'segmentação testada; falta teste com medida e texto',2133:'existe; falta teste',2134:'erro e sucesso aparecem em aviso; falta teste',2499:'sem limite; falta avisar em 250',2513:'existe; falta teste'}.items(): X.discard(n); T.discard(n); P[n]=m

FT2('2091 2099 2102 2105 2142 2147 2159 2177 2194 2197 2231 2234 2499 2510 2511 2552'); feito(2104,2115)
for n,m in {2098:'por categoria testado; falta teste por valor resumido',2101:'a lista de destinos é testada; falta teste de abrir o outro relatório',2107:'filtros, foco e visibilidade testados; falta teste de ordem e nível de detalhe',2122:'criar testado; falta teste de alterar e apagar',2138:'pelo menu; falta teste do arraste',2144:'cor e imagem testadas; falta teste de encaixe e transparência',2145:'cor testada; falta teste da imagem',2192:'pelo botão da lista; falta teste do arraste',2233:'limite próprio e nenhum testados; falta teste dos prontos',2478:'pelo teclado; falta teste do arraste',2485:'tema pronto testado; falta teste do próprio e do JSON',2490:'ordem e esconder testados; falta teste do tamanho',2491:'cartão e linha testados; falta teste de barra, coluna e medidor',2507:'horários conferidos; sem escolha de fuso',2557:'mostrar e ocultar testados; falta teste de renomear'}.items(): X.discard(n); T.discard(n); P[n]=m
X.discard(2559)
# 30/12: segmentacoes2, filtros2, paginas2, sobras, sobras2, provas11 e provas12
feito(2056,2057,2060,2063,2065,2069,2072,2073,2078,2080,2082,2085,2087,2088,2090,2091, 2023,2024,2027,2035,2036,2040,2041,2042,2047,2048,2049, 2096,2099,2101,2102,2116,2137,2138,2140,2142,2143,2144,2145,2147,2151,2152,2155,2159, 2122,2129,2132,2133,2134,2170,2192,2194,2197,2229,2231,2233,2234,2478,2485,2487,2490,2513)
feito(17,20,24,25,27,28,31,71,274,354,612,639,640,641,643,650,715,717,2128,(2177,2180),2486,2491,2493,2499,2507,2510,2511,2552,2557)
feito((425,496))
for n in [429, 436, 437, 438, 462, 467, 471, 472, 473, 474, 475, 478]: X.discard(n); P[n]='responde com o esquema certo, mas o modelo ainda não tem onde criar esse objeto'
feito(557,559,560,583,584,585,588,602,603,637,648, 565,566,567,568,569,570,2173)

for a,b in ((X,T),(X,set(P)),(T,set(P)),(X,set(F2)),(T,set(F2)),(set(P),set(F2)),(X|T|set(P),set(N))): assert not a&b,sorted(a&b)
s=open('inv-bi.md',encoding='utf8').read().split('\n'); n=0; out=[]; gaps=[]; a=None; c={}; NG=15; area={}; vistos=set(); usadas=set()
for l in s:
    if l.startswith('- '):
        n+=1; t=l[2:]
        if n<=NG: gaps.append(t); continue
        m=re.search(r' ?\{rede: ([^}]*)\}$',t); mot=m[1] if m else None; t=t[:m.start()] if m else t; assert '{rede' not in t,t
        d=re.match(r'DAX ([A-Z][A-Z0-9.]*)(?= ?[:(])',t) if 32<=n<=496 else None; d=d[1] if d else None
        if d in DAX: usadas.add(d)
        if d in DAXP: e,suf='[~]',' — '+DAXP[d]
        elif d in DAXOK: e,suf='[x]',''
        elif d in DAX: e,suf='[~]',' — '+FT
        elif 1063<=n<=1637 and (mm:=re.match(r'M ([A-Z#][\w.#]*)',t)) and re.search(r'(?<![\w.])'+re.escape(mm[1])+r'(?![\w.])',MT) and not mot: e,suf='[x]',''
        elif n in X or n in SEM: e,suf='[x]',''
        elif n in P: e,suf='[~]',' — '+P[n]
        elif n in T: e,suf='[~]',' — '+FT
        elif n in INV: e,suf='inviável',f' ({INV[n]})'
        elif n in F2: e,suf='2ª fase',f' ({F2[n]})'
        elif mot and n not in LOCAL: e,suf='2ª fase',f' ({mot})'
        else: e,suf='[ ]',f' — {N[n]}' if n in N else ''
        vistos.add(n); c[e]=c.get(e,0)+1; k=area.setdefault(a[3:],{}); k[e]=k.get(e,0)+1; out.append(f'- {e} {t}{suf}')
    elif l.startswith('## '): a=l; out+=['',l,'']
    elif a and l.strip() and 'Lacunas' not in a and not l.startswith('<!--'): out.append(l)
if __name__=='__main__':
    print(); print(sum(c.values()),c)
