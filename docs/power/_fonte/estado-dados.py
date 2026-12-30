# estados por número do inventário (num-dados.txt). O resto: {rede} -> 2ª fase; senão [ ]
X="""20 41 42 45 74 75 84 97 100 105 107 120 124 130 131 134 135 150 151 152 153 155 162 164 173 177 179 186 189 193 198 222 226 227 240 241 258 259 260 262 264 273 274 275 276 277 292 305 314 315 317 321
322 336 340 341 347 349 353 354 355 357 358 359 380 381 389 400 402 404 417 418 429 430 431 435 438 439 459 475 481 485 494 513 531 555 558 561 563 564 565 566 567 570 571 574 589 625 626 629 630 637 642 653 660 714 951 978"""
P={21:"sem arrastar e soltar nem prévia das linhas",25:"IA local; sem opções de quantidade, tamanho e relações",43:"campo existe, sem teste próprio",48:"gerado do rótulo, sem prefixo de publicador",54:"sempre ligada; falta a opção por tabela",55:"criação rápida fica em comando próprio",76:"falta Painéis",77:"falta Comandos",78:"falta escolher colunas ali mesmo",85:"o erro aparece; falta a tela de dependências",
101:"nome lógico automático, não editável",102:"tipo fixo; falta converter texto em numeração",103:"só máscara de número",113:"aparece no formulário, não como dica",121:"existe, sem teste do arredondamento",125:"só na mensagem de erro ao excluir",126:"funciona; falta teste próprio",127:"sem o teto de 4.000",129:"sem o teto de 1.048.576",132:"não vira link de chamada testado",140:"sem faixa nem casas até 10 testadas",142:"sem faixa",145:"casas fixas por coluna, sem teste",154:"rótulos fixos Sim e Não",165:"há data de modificação, não versão",166:"sem tamanho máximo configurável",168:"não converte nem reduz",172:"falta abrir em tamanho real",176:"é o único comportamento",
182:"sem teste",187:"falta teste dos formatos de data",188:"falta texto aleatório testado",196:"dá para editar; sem teste",199:"tipo deduzido só na leitura",201:"sem teste de cada operador aqui",202:"sem declarar o tipo de retorno",203:"só pela máscara",204:"faltam testes de cada função",205:"faltam testes de cada função",206:"faltam testes de cada função",207:"faltam testes de cada função",216:"referência a outra fórmula sem teste",223:"pela coluna de fórmula",224:"pela função If",225:"pela função If com And/Or",242:"só números testados",243:"filtro só na tabela relacionada, sem teste",
261:"edita na tela inicial, não dentro da coluna",263:"pelo valor padrão, sem teste",266:"cor usada na lista; falta nos gráficos",272:"sem teste do valor que ficou inválido",278:"sem 'recomendado'",281:"sem teste",282:"sem teste",291:"existe; falta teste",297:"só o impedir foi testado",300:"só pela exclusão",304:"sem teste",307:"só o vínculo vem preenchido",312:"a tabela aponta para si, sem marcar hierarquia",316:"sem teste por tipo",
325:"lista ligada com colunas fixas",326:"busca na pesquisa sem lista de colunas",328:"cria Ativos e Inativos",330:"em janela, sem arrastar",332:"só N:1, sem teste",337:"só na janela da exibição",338:"só limpar o filtro inteiro",339:"uma condição por vez",342:"grupos só pelo Claude; a tela preserva",344:"só N:1",346:"grava direto, sem rascunho",356:"sem teste",360:"falta o 'não termina'",367:"falta amanhã",369:"faltam os fiscais",372:"só dias",373:"só dias",377:"nas regras; falta na consulta",387:"sem contagem de colunas",390:"falta semana e trimestre",393:"só N:1",
394:"sem busca nem separação pessoal/sistema",396:"sem grupos na tela",406:"uma coluna por vez",407:"um valor por vez",409:"sem lista de períodos no cabeçalho",425:"só excluir",440:"sem ícones de estado",460:"abre por comando próprio",464:"nome só para quem cria",468:"grava direto",486:"por setas, sem arrastar",490:"falta esconder o rótulo",499:"até 3 colunas",500:"só nome",505:"só nome",506:"não trava por coluna obrigatória",512:"só escolher a relação",522:"sem escolher exibição",530:"em lista, não caixa",
553:"só pela tabela",554:"sem descrição",559:"OU sem teste",560:"há 'senão', sem condições encadeadas",562:"só o definir",582:"não fica salvo",583:"falta área",585:"sem contagem de não vazios",624:"edita na grade; linha nova abre formulário",627:"só o asterisco",628:"existe; falta teste",635:"uma tabela por vez",636:"sem estado do mapeamento",638:"usa a primeira planilha",640:"sem teste do 'nenhuma'",641:"sem arquivo de erros",643:"sem teste de ida e volta",649:"sem XML",651:"só CSV e XLSX por coluna",656:"lista os erros, sem 'parcial'",659:"sem lista suspensa das opções",
706:"sempre ligada em tudo",707:"sempre ligada",710:"sem associar e desassociar",711:"sem teste",712:"linha do tempo mostra as colunas, não os valores",753:"o pacote só tem nome",769:"arquivo próprio, sem versão",772:"formato próprio",804:"não há variáveis",881:"fixa no formulário",884:"só notas e auditoria",910:"só nota",926:"sem título, texto rico nem imagem",932:"só excluir",952:"sem teste",989:"restaura registro a registro",1015:"existe; falta teste"}
del P[804]
# FATIAS 1 a 4 (dados-filtros, dados-colunas, dados-grade, dados-exibicoes)
X+=" 106 109 113 115 118 127 129 132 140 142 145 154 169 188 190 191 192 194 332 333 334 335 337 339 342 343 345 348 356 360 361 366 367 368 369 374 375 377 387 388 390 394 396 398 403 405 406 407 411 412 413 415 416 417 419 420 421 422 425 426 436 437 440 441 442 443 444 445 446 447 448 1021 1027 1035 1037"
P.update({121:"decimal testado; falta a coluna de ponto flutuante",128:"é o texto longo, sem tipo próprio",166:"teto conferido; falta travar o tamanho depois de salvar",172:"anexar e abrir grande testados; falta teste do excluir",313:"testado nos filtros; falta nos fluxos",330:"pelo Editar colunas, sem painel de arrastar",331:"sem os filtros Padrão e Personalizadas",344:"N:1 e 1:N testados; falta teste de N:N",
370:"falta teste do período e ano fiscais",371:"falta teste do período e ano fiscais",372:"falta teste dos períodos fiscais",373:"falta teste dos períodos fiscais",382:"pelos grupos distintos da agregação",383:"agrega sem o limite configurável",393:"N:1 e 1:N testados; falta teste de N:N",395:"adiciona, tira e move; falta a busca de colunas",428:"rola e carrega; falta o limite de seleção",432:"existe; falta teste do desligar",433:"existe; falta teste do desligar",434:"existe; falta teste do desligar",449:"existe; falta teste",627:"asterisco e recomendado; falta o cadeado",1022:"digitar e F2 testados; falta o espaço",1024:"existe; falta teste",1025:"espaço testado; falta F4"})
# FATIA 5 (dados-pesquisa)
X+=" 673 674 675 676 678 679 680 683 684 685 686 689"
P.update({677:"um caractere errado; faltam sinônimos e abreviações",681:"até 4 automáticas; falta escolher quais",682:"criado e alterado em; dono só existe em rede",687:"texto testado; falta testar PDF, Office, ZIP e EML",693:"colunas marcadas como pesquisáveis, não por exibição"})
# FATIA 6 (dados-status)
X+=" 163 254 255 256 257 278 280 283 284 285 286 307 309 310 312"
P.update({279:"nome da 1:N testado; falta o da N:N",311:"tamanho, tipo e destino repetido barrados; a origem fora do formulário não é conferida"})
# FATIA 7 (dados-formulas)
X+=" 201 204 205 206 207 216 223 224 225 228 229 230 231 232"
# FATIA 8 (dados-duplicados)
X+=" 51 298 634 636 652 654x 657 694 695 696 697 698 702 703 706 707 708 711 712 713 716 718 719 720"
X=X.replace(" 654x","").replace(" 706","").replace(" 707","")
P.update({706:"tabela e coluna; falta a chave geral",707:"existe; falta teste do desligar",656:"criados, atualizados e com erro; não separa falha parcial",658:"desfaz os registros criados; as linhas atualizadas ficam",699:"até 10 critérios e 450 caracteres cada; falta o limite somado",700:"liga e desliga, com no máximo 5 ligadas; publicar não se aplica",704:"busca na exibição na hora; falta agendar com repetição",710:"criar, alterar, excluir, restaurar, associar, desassociar e mesclar; compartilhar e acesso são de rede",715:"ação, coluna e período juntos; falta por pessoa"})
# FATIA 9 (dados-aparencia)
X+=" 44 49 50 53 55 73 128 136 137 138 139 141 171 265 268 269 271"
P.update({267:"grava; não some da vista de quem usa"})
# FATIA 10 (dados-formularios, dados-formularios2)
X+=" 459 460 461 462 464 466 469 471 473 474 475 476 478 480 483 485 486 488 489 490 491 492 493 494 495 496 497 498 499 500 501 502 503 504 505 506 507 508 513 514 515 516 517 519 520 528 530 531 532 533 534 535"
P.update({463:"tipo, nome e descrição; falta a sugestão de colunas",465:"grava; falta teste",467:"mostra por padrão e dá para esconder; falta teste do esconder",468:"salvar já vale na hora; não há etapa de publicar",477:"tudo menos publicar, que não existe aqui",479:"existe; falta teste",481:"busca e só as que faltam; falta teste da busca com resultado",482:"lista sem busca nem prévia",487:"existe; falta teste",512:"faltam esconder no celular e largura com teste",522:"exibição padrão testada; falta teste da troca"})
# FATIA 11 (dados-graficos, dados-paineis)
X+=" 582 583 584 585 586 588 589 590 591 592 594 595 596 597 598 601 602 604 607 608 609 610 611 612 613 616 617 618 619 620 621"
P.update({587:"colunas com linhas; falta misturar área e barras por série",605:"existem as quatro; o teste confere a de três colunas",614:"escolhe a tabela; falta criar já a partir dela",615:"exibição sim; falta fila",622:"existe; o teste só edita e tira blocos"})
# FATIA 12 (dados-regras)
X+=" 554 555 556 557 558 559 560 561 562 563 564 565 566 567 568 569 570 571 572 573 574 575 578"
P.update({553:"pela tabela e pelo desenho do formulário; falta pela solução",577:"o app aceita mais tipos que o original; não barra os de várias escolhas",579:"o aviso existe, sem teste com 150 regras"})
# FATIA 13 (dados-tabelas)
X+=" 27 28 29 30 31 32 33 34 36 37 38"
P.update({35:"tirar nunca apaga; excluir a tabela é outro comando, com confirmação",39:"não repete o limite: aceita todos os tipos de coluna",40:"não repete o limite: aceita N:N e ligar tabelas existentes"})
# FATIA 14 (dados-moedas)
X+=" 143 144 145 147 148"
P.update({146:"cria moeda, taxa e valor na base; a moeda é uma escolha do cadastro, não uma pesquisa"})
# FATIAS 15 e 16 (dados-fusos, dados-cumulativas)
X+=" 175 176 177 178 179 180 181 182 183 185 244 248 251 252 253"
P.update({246:"a hora do cálculo vem do comando recalcular, não de uma coluna própria",247:"estados 1, 3, 5 e 6 pelo comando recalcular, não em coluna",249:"não há tarefa: o valor é calculado a cada leitura, sempre em dia",250:"não há tarefa: o valor é calculado a cada leitura, sempre em dia"})
# PROMOÇÃO de 29/12: blocos 1 a 7, cada faixa com a parte de teste que confere o efeito
def _f(t):
    o=[]
    for k in t.split():
        a,_,b=k.partition('-'); o+=range(int(a),int(b or a)+1)
    return o
PROVA={
 'dados-avancado, provas_e':'10 46 48 52 80-82 86-88 90 92-94 96 101 165 168 170 199 202 214 215 217 270 279 318 323 325 326 693',
 'dados-processos':'847-862 864-865 867-870',
 'dados-solucoes, provas_s':'753-764 766-785 789 791 796-801 803 805-810 122 123 306 352',
 'dados-trabalhos, provas_t':'811-816 818-820 823-846',
 'dados-scripts':'484 509 510 545-552 454-458 540',
 'dados-atividades, provas_a':'9 11 14 15 57 61 64 245 159 156 158 881-906 908 910-928 930-932 934-950 952',
 'dados-tarefas, provas_k':'704 981-992',
 'dados-funcoes, provas_f':'871-879',
 'dados-importar, provas_i':'21 22 635 638-641 643 648-651 654-656 658 659',
 'provas_d':'43 126 187 196 243 263 272 281 282 291 304 316 344 370-373 393',
 'provas_x':'362 376 378 379 382-384 386 391 392',
 'dados-ajustes, provas_j':'1036 1038-1046 1050-1061',
 'dados-componentes, dados-lista':'397 399 401 408-410 414 427 432-434 449-453 463 479 482 521-525 541',
 'dados-assistente, dados-textos, dados-documentos, provas_l':'965-976 979 994-997 999-1003 1005-1011',
 'dados-teclas':'1013-1020 1022-1026 1028-1034',
 'dados-fluxodados, provas_fd':'664-672',
 'dados-lacunas, provas_fd':'587 677 681 688 699-701 706 707 709 717',
 'dados-miudos':'605 614 622 624 627 628 631 632',
 'dados-publicar, provas_h':'346 468 477 765 85 125 58 69 70 71 111 119 909 576 208-213 218-221 233-237 239 600 149 160 195 297 300 302 313 319 320 543 687 690 691 324 511 197',
 'dados-colunas, provas_ia':'25 99 200 261 308 329 330 331 338 395 544',
 'dados-formularios3':'172 242 246 247 266 267 465 467 487 512',
 'dados-tabelas, dados-aparencia, dados-textos':'8 19 98 327 328 350 599 633 998 121 78',
 'dados-comandos, provas_m':'76 77 79 91 103 108 166 167 184 203 428 579 47 110 112 104',
 'dados-lacunas':'54 65',
 'dados-regras, provas':'577 581 580',
}
NOTA={35:'aqui tirar do desenho nunca apaga: excluir é outro comando, com confirmação',39:'sem esse limite aqui',40:'sem esse limite aqui',66:'aqui os dados já ficam no computador',249:'aqui o valor é calculado a cada leitura, sem tarefa',250:'aqui o valor é calculado a cada leitura, sem tarefa',301:'aqui vale também para as tabelas prontas',577:'aqui também aceita esses tipos',644:'aqui a importação e a exportação aceitam também esses tipos',645:'aqui saem na exportação quando pedidas',95:'sem esse limite aqui',116:None}
NOTA.pop(116); X+=' '+' '.join(map(str,NOTA))
for _v in PROVA.values(): X+=' '+' '.join(map(str,_f(_v)))
X+=' 102 553 866 311 804'
for _k in X.split(): P.pop(int(_k),None)
LOCAL="200 329 463 639 664 665 669 670 671 672 965 966 967 968 969 970 971 972 973 974 975 976 979 981 982 983 984 985 986 86 402"
SEG="16 17 18 117 157 361x"
import re
x={int(n) for n in X.split()}; loc={int(n) for n in LOCAL.split()}
s=open('inv-dados.md',encoding='utf8').read().split('\n')
n=0; out=[]; c={'[x]':0,'[~]':0,'[ ]':0,'2ª fase':0}; area={}; a=None; gaps=[]
sf={16:'dono por usuário ou equipe',17:'acesso por organização',18:'acesso por usuário',117:'proteção por usuário',157:'dono por usuário ou equipe',161:'permissão por linha e usuário',238:'proteção por usuário',287:'dono e compartilhamento por usuário',288:'dono e compartilhamento por usuário',289:'dono e compartilhamento por usuário',290:'dono e compartilhamento por usuário',294:'dono por usuário',299:'dono por usuário',817:'conta de quem executa',1065:'ambiente com vários usuários e modo offline'}
for l in s:
    if l.startswith('- '):
        n+=1; t=l[2:]
        if n<=7: gaps.append(t); continue
        m=re.search(r' ?\{rede: ([^}]*)\}$',t); rede=m[1] if m else sf.get(n); t=t[:m.start()] if m else t
        if n in x: e='[x]'; suf=f' — {NOTA[n]}' if n in NOTA else ''
        elif n in P: e='[~]'; suf=' — falta: '+P[n] if not P[n].startswith(('falta','só','sem','sempre','grava','existe')) else ' — '+P[n]
        elif rede and n not in loc: e='2ª fase'; suf=f' ({rede})'
        else: e='[ ]'; suf=''
        assert not(n in x and n in P),n
        c[e]+=1; area[a][e]+=1; out.append(f"- {e} {t}{suf}")
    elif l.startswith('## '): a=l[3:]; area[a]=dict.fromkeys(c,0); out+=['',l,'']
    elif a and l.strip() and not l.startswith('<!--'): out.append(l)
if __name__=='__main__':
    print(sum(c.values()),c)
    for k,v in area.items(): print(k,'|',*v.values())
