import re
def R(s):
    o=set()
    for p in s.split():
        a,_,b=p.partition('-'); o|=set(range(int(a),int(b or a)+1))
    return o
X=R("""16 20 40 42 44 50 51 52 62 63 64 65 67 70 74 75 78 81 82 84 85 87 88 89 90 93 94 96 95 110 111 118 126 128 146 172 174 175 176 177 179 183 186 187 188 189 190 191 192 196 197 198 199 201 202 203 205 207 208 209 210 211 212 216 230 247 257 258 259 260 263 266 268
293x 307 308 310 311 312 314 440 442 444 446 447 451 453 455 458 459x 543 544 545 575 600 608 624 628 635 602 616 633 641x 648 660 667 668 672 677 681 685 689 701 702 709 713 718 705 623 736x 739 740 741 743 774 781 779 1141x 1151 1153 1154 1156 1160 1161 1162 1166 1182 1183 1184 1219 1220 1221 1232 1230 1217 1215 1216 1218 1564x 1621 1640 1643 1644 1654 1712 1591x""".replace('293x','').replace('459x','').replace('641x','').replace('736x','').replace('1141x','').replace('1564x','').replace('1591x',''))
T=R("""599 601 604 607 609 610 611 612 613 614 615 617 619 620 621 622 625 626 627 629 630 631 632 634 636 637 638 639 642 645 647 649 658 659 662 653 663 665 669 670 671 674 675 676 678 679 680 686 687 688 691 692 694 695 696 697 698 699 603 605 606 710 711 717 719 726 727 733 734""")
P={17:'sem página própria',18:'poucos modelos, sem pesquisa',21:'Aprovações, Execuções e Arquivos',28:'só na lista de ações',32:'só o que a base traz',35:'só claro e escuro',39:'dois eventos: registro e arquivo',41:'o gatilho é escolhido no editor',43:'só para as ações',46:'lista única, com tipo',47:'sem teste',49:'tudo no editor, sem página de detalhes',54:'formato próprio .sofluxo, sem dependentes',57:'só cria novo',68:'grava sozinho a cada mudança',69:'grava e aponta o problema',71:'por Executar',76:'sem favoritos',77:'grupo próprio, sem teste',79:'por grupo',86:'falta Segurança e Rastreamento',97:'arrastar testado; sem destaque do destino',98:'recolhe tudo de uma vez',99:'na faixa Exibir',104:'por Executar',112:'uma só área de transferência',113:'cola o último copiado',116:'permite e aponta o erro',117:'sempre à vista ou por seção',127:'',134:'só junto do texto',130:'',133:'',147:'texto, número, sim ou não e data',148:'falta segundo; dia testado',150:'sem teste do valor',151:'hora única pelo início',152:'sem escolher dias da semana',153:'sem teste',165:'uma condição com grupos',166:'pelos grupos',167:'',168:'sem ajuste',171:'',173:'mais operadores, cinco testados',180:'existe, sem teste próprio',182:'sem teste de volume',184:'padrão e máximo menores',185:'só contagem',195:'sem teste do limite',200:'por condição, sem expressão única',204:'',206:'inteiro, texto e lista testados',213:'sem teste do limite',215:'segundo testado',218:'existe, sem teste próprio',219:'dd/MM/yyyy testado',231:'',235:'uma pessoa só',237:'opções próprias, uma pessoa',238:'opções separadas por vírgula',239:'título e detalhes',244:'resposta e comentário',245:'lista única',249:'cancelando a execução',264:'na lista de arquivos',265:'na lista de arquivos',267:'mesma ação da pasta',269:'criar com substituição, sem teste próprio',270:'testado com CSV',271:'existe, sem teste da alteração',289:'',291:'cria o arquivo já com os dados',297:'lê a aba toda',313:'',315:'existe, sem teste próprio',317:'',331:'criar e alterar testados; excluir sem teste',423:'por ação, testado',424:'',425:'é o padrão',427:'intervalo em segundos',428:'sem teste dos limites',435:'escopo e rodar após falha testados',437:'existe, sem teste próprio',439:'marca como pulado',441:'',443:'',448:'só o corpo',450:'sem prazo de 28 dias',454:'mostra o erro, sem sugerir correção',456:'',460:'inclui aguardando e pulado',462:'',470:'só totais gerais',474:'cartões na tela Execuções',475:'sem hierarquia',511:'por Duplicar',548:'sem teste de espera longa',566:'IA local; o teste aceita resultado ou erro claro',596:'só por botão',597:'só por botão',729:'',
737:'por fluxo',738:'sem teste',742:'sem teste',750:'',755:'',756:'',760:'pelo tema da base',762:'',770:'',771:'',775:'em painel, não em janela',780:'',782:'',784:'',787:'só problemas e autorização',789:'',823:'',868:'por funções, sem o sinal',884:'',886:'',887:'',888:'',889:'',900:'falta pausar',1139:'',1140:'',1149:'',1157:'',1159:'',1163:'operadores próprios',1165:'',1169:'',1173:'',1179:'só terminar com falha',1187:'no teste só é simulado',1200:'no teste só é simulado',1209:'no teste só é simulado',1255:'no teste só é simulado',1351:'IA local, uma chamada testada',1354:'IA local, sem teste próprio',1381:'só aviso dentro do app',1393:'no teste só é simulado',1394:'no teste só é simulado',1401:'no teste só é simulado',1402:'no teste só é simulado',1304:'lê a aba toda',1305:'só planilha nova',1383:'',1416:'por expressão',1417:'por expressão',1419:'por expressão',1408:'por expressão',1410:'por expressão',1423:'por expressão',1425:'por expressão',1622:'no teste só é simulado',1634:'com o SuperOffice aberto',1635:'sem teste de excluir',1637:'só aviso dentro do app',1641:'',1684:'IA local; o teste aceita resultado ou erro claro',1734:'',1736:'só por botão',1735:'só por botão',1737:'só por botão',1738:'só por botão',1739:'só por botão',1728:'',1158:'',1236:'',1599:'',1204:''}
P={k:v for k,v in P.items() if v}
X|={423,1734,1728,900,780,771,770,782,750,742} ; X-={742,900}; P.pop(423,None)
P.update({1621:'mostra o erro, sem tratar por nome',42:'o gatilho já vem posto',96:'por botão; colar em outro fluxo sem teste',95:'por botão'}); X-={1728}|set(P)|T
# ---- 29/12: motor de desktop, console, elementos, módulos (testes internos provas*.rs e partes desk, depura, pc, filas, grafo, console, elementos, modulos)
NOVO=R("""750 752 753 754 755 756 757 760 761 762 763 764 770 771 772 774-789 791-806 807 808-841 843-882 883-908 910-913 915-927 928-930 933 935-937 945-954 956 973-989 991-1120
1121-1184 1185 1186 1188 1189 1191 1202 1206-1240 1272 1274-1276 1278-1301 1304-1318 1320-1337 1339-1342 1345-1354 1356 1357 1359-1364 1366-1387 1404-1435 1437-1443 1446 1447 1449-1459 1465-1563 1566-1572 1574 1577 1589-1596 1622-1626 1630 1637-1640 1642-1644 1647 1648 1650 1655-1664 1666 1668-1687 1689 1691 1696-1705 1712 1716 1720 1721 1722-1727 1730-1743 536""")
MEIO={1355:'sem modelo treinado',768:'só avisa quando falta',842:'chega como objeto comum',858:'Handle não existe sem a janela',859:'Handle só da janela',909:'sem picture-in-picture',931:'no navegador; no computador sem teste real',932:'UI Automation, sem MSAA',934:'só o navegador que o gravador abriu',939:'por imagem só à mão',940:'pela ação de OCR',941:'no computador sem teste real',942:'na Web com teste; no computador sem teste real',943:'',944:'UI Automation, sem MSAA',960:'por semelhança; a IA local só desempata',969:'dispensa extensão: usa o protocolo do próprio navegador',970:'dispensa WebDriver',971:'abre no Edge',
1187:'no teste só é simulado',1190:'no teste só é simulado',1192:'no teste só é simulado',1277:'abre no Edge',1302:'trabalha no arquivo, sem abrir o Excel; suplementos e macros não rodam',1303:'pega um arquivo já aberto pelo fluxo',1338:'tabelas; tabela dinâmica sem teste',1343:'trabalha no arquivo, sem abrir o Word',1344:'pega um documento já aberto pelo fluxo',1358:'testado com SQLite e Access; outros pelos drivers ODBC instalados',1365:'precisa do Access instalado; sem teste real',1436:'fala 3270 e 5250 direto; sem Reflection nem HLLAPI',1448:'usa o Tesseract se já estiver instalado; sem teste real',1573:'os conectores do SuperOffice',1575:'',1632:'',1645:'na tela e no arquivo de registro',1646:'uma versão só',1649:'por fluxo',1651:'execuções, erros, atuais',1654:'por fluxo',1682:'só nesta máquina',1718:'sem tipo de instalação nem Windows Update'}
for a in ("1193-1201","1203-1205","1241-1271","1273","1388-1403","1444 1445","1460-1464"):
    for k in R(a): MEIO.setdefault(k,'feito; no teste só é simulado, para não mexer na tela')
for k in R("1578-1588"): MEIO[k]='pelo SAP instalado; sem SAP aqui para testar'
NAO={757,1212,1361}
NOVO-=set(MEIO)|NAO
X|=NOVO; T-=NOVO|set(MEIO)
for k in NOVO: P.pop(k,None)
for k,v in MEIO.items():
    if v: P[k]=v; X.discard(k)
# sem teste do efeito: não contam como prontas
SEM=R("760 761 777 833 860-863 935 936 937 951 1303 1637 1638 1639 1642 1650 1664 1728 1729")-set(MEIO)
FALTA={753,754,756,762,763,772,812,822,823,993,998,1010,1022,1041,1053,1101,1108,1319}
X|=set(R('1722-1727 1738-1743'))  # tests/power/partes/fluxos-atalhos.mjs
X-=SEM|FALTA; T|=SEM; T-=FALTA
for k in SEM|FALTA: P.pop(k,None)
# ---- 29/12: nuvem conferida contra os testes (tela, editor, blocos, execucao, dados, gestao, analise, mineracao, conectores, provas.rs, solucoes.rs, conector.rs)
NUV=R("""19 22 23 24 25 26 33 41 43 47 48 54 55 56 57 71 72 73 76 80 83 86 91 92 98 99 100 101 102 103 104 105 106 112 113 116 117 119 126 137 138 139 141 142 150 152 158 159 165 167 168 170 180
234 241 248 249 261 265 269 288-297 309 315 318 320 327 425 427 430 431 433 435 436 437 445 456 459 470 474 475 479 482-487 489 490 501 504 506 507 512 513 515 516 517 523 527-532 539 542 546 549 578 579 580 582 584 585 586 588 589""")
_pr=open('C:/Users/Kaiqu/Desktop/Claude/pessoal/superoffice/crates/power/src/fluxos/provas.rs',encoding='utf8').read()
_inv=[l[2:] for l in open('inv-fluxos.md',encoding='utf8').read().split('\n') if l.startswith('- ')]
for _i in range(599,736):  # função conta só se o nome aparece chamada nas provas
    _n=re.match(r'(\w+)\(',_inv[_i-1])
    if _n and re.search(r'(?<!\w)'+_n[1]+r'\(',_pr): NUV.add(_i)
X|=NUV; T-=NUV
for k in NUV: P.pop(k,None)
MN={18:'procura e modelos existem; o teste não procura',45:'o modelo abre no editor; falta mudar dentro da janela',46:'Fluxos e Área de trabalho',49:'sem proprietário',68:'grava sozinho e avisa quando não consegue',107:'grava sozinho; sem teste do aviso',109:'sem teste do cartão que expande',135:'na condição; falta no Filtrar matriz com teste',140:'sem teste do agrupamento por dia',169:'a fila existe; sem teste do limite',171:'com uma execução por vez',429:'só o 500 tem teste',448:'corpo com teste; faltam os outros campos',449:'sem teste do conteúdo',452:'sem teste do efeito',476:'sem teste com execução em andamento',488:'sem teste do efeito',491:'sem teste da tendência',522:'estado com teste; falta a data',583:'sem teste de cada número',587:'sem teste de barras e DNA de variantes',590:'sem teste da data'}
for k,v in MN.items(): P[k]=v; X.discard(k); T.discard(k)
SN=R("""53 59 60 87 125 127 130 149 160 204 206 214 231 232 233 236 240 243 246 250 251 254 264 298-305 313 316 317 319 321-324 424 426 432 464 465 477 509 510 535 547 567 568 569 574""")-X-set(P)
T|=SN
LOCAL=R("""53 119 231 232 233-242 243 245-251 254 288-305 307-324 327 331 325 438 456 464 465 504 506 507 509 510 512 513 517 546 549 550 567-575 577 751 773 790 899 958 960 990 1212 1351-1357 1361 1566-1572 1594 1595 1597 1629 1641 1642 1645 1646 1648 1649 1650 1654 1666 1681 1683 1684-1689 1696-1705""")-{242}
PB=R("53 59 60 136 143 149 154 160 178 181 185 193 194 204 206 213 214 218 231-233 236 240 243 250 251 254 298-305 313 316 317 319 321-324 432 448 465 567-569")  # provas_b, planilha.rs
X|=PB; T-=PB
for k in PB: P.pop(k,None)
NV={18,127,130,488,907}; X|=NV; T-=NV  # fluxos-nuvem, fluxos-depura, provas::depurador
for k in NV: P.pop(k,None)
P[906]='começa na ação escolhida; a recusa dentro de laço, condição ou bloco existe, sem teste'; X.discard(906); T.discard(906)
NW=R("""58 217 195 464 61 235 237 238 239 244 148 151 153 18 97 114 96 115 124 125 129 131-134 140 449 452 598 1212 570-573 753 754 756 762 763 769 772 773 790 812 820 822 823 955 957-959 961-968 1319 1564 1565 1597 1598-1620 1627-1636 1652 1653 1667 1690-1695 1706-1711 1713-1719 1728 1729 993 998 1010 1022 1041 1053 1101 1108 166 169 171 173 182 184 215 262 264 267 270 271 325 331 424 426 428 429 438 439 441 443 454 460 462 577 714-716 736 738 744 747-749 751 757 522 990 1361 246 471 476 491 583 587 590 1637-1639 535 547 574 860-863 906 938 1303 1338 1650 200 1621 1654 477 1664 1642""")  # rodada de 29/12
X|=NW; T-=NW
for k in NW: P.pop(k,None)
NX=R("17 21 28 35 42 45 49 68 69 77 79 95 109 467 511 596 597 737 550-560 562 563 564 107 135 145 219 450 509 510 777 833 935 936 937 943 951 245 592")  # 30/12: processos de negócio, fluxos-provas, fluxos-inicio, fluxos-editor, fluxos-restos
X|=NX; T-=NX
for k in NX: P.pop(k,None)
F2X={766:'aviso de versão nova vem do serviço',1641:'portal'}
s=open('inv-fluxos.md',encoding='utf8').read().split('\n'); n=0; out=[]; gaps=[]; a=None; c={}; NG=15
for l in s:
    if l.startswith('- '):
        n+=1; t=l[2:]
        if n<=NG: gaps.append(t); continue
        m=re.search(r' ?\{rede: ([^}]*)\}$',t); mot=m[1] if m else None; t=t[:m.start()] if m else t; assert '{rede' not in t,t
        if n in F2X: mot=F2X[n]; X.discard(n); P.pop(n,None); T.discard(n); LOCAL.discard(n)
        if n in X: e,suf='[x]',''
        elif n in P: e,suf='[~]',' — '+P[n]
        elif n in T: e,suf='[~]',' — existe, sem teste próprio'
        elif mot and n not in LOCAL: e,suf='2ª fase',f' ({mot})'
        else: e,suf='[ ]',''
        c[e]=c.get(e,0)+1; out.append(f'- {e} {t}{suf}')
        if __name__=='__main__' and e=='[x]': print(n,t[:60],end=' ; ')
    elif l.startswith('## '): a=l; out+=['',l,'']; 
    elif a and l.strip() and 'Lacunas' not in a and not l.startswith('<!--'): out.append(l)
if __name__=='__main__': print(); print(sum(c.values()),c)
