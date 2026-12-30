# U06 · Utilitários de linha de comando

| Campo | Valor |
|---|---|
| Estado | rascunho, seis etapas implementadas (`find` e `sort`; `where` e `hostname`; `attrib` e `tree`; `comp` e `fc`; `replace` e `timeout`; `more` e `xcopy`); código em `sistema/utilitarios/` |
| Analista | sessão assistida por IA, 24/12/2026 |
| Revisor | pendente |
| Exceção da seção 4 usada? | não |
| Depende de | A01, A02, A04, F10 |

## Objetivo
Dar os programas pequenos que os scripts chamam pelo nome, com a mesma saída e o mesmo código de término do Windows. São arquivos `.exe` de verdade, que só usam a `kernel32`.

## Fora do escopo desta etapa
- Os demais utilitários: os de processos vêm na próxima etapa; os de rede, depois de R02.
- Os textos de ajuda e de erro do Windows. Os nossos têm redação própria (regra 1 do projeto).

## Fontes
- Páginas públicas "find", "sort", "where", "hostname", "GetComputerNameExW", "GetLongPathNameW", "IsTextUnicode", "attrib", "tree", "comp", "fc", "replace", "timeout", "more", "xcopy", "CopyFileExW", "SetFileAttributesW", "GetVolumeInformationW" e "CreateProcessW", da documentação da Microsoft.
- Experimentos no Windows 11 Pro 10.0.26300 em português, em 24, 25 e 30/12/2026, só pela linha de comando e por funções públicas. Repetíveis com `testes/diferencial/utilitarios.py`, `testes/diferencial/utilitarios_terminal.py`, `testes/diferencial/utilitarios_tela.py`, `testes/diferencial/utilitarios_xcopy_pastas.py`, `testes/programas/utilitarios.c` e `testes/programas/computador.c`.

## Comum a todos
- **R1** O nome achado na pasta do sistema roda sem caminho: `CreateProcessW` procura ali depois da pasta atual e antes do `PATH`.
- **R2** Uma linha acaba em LF ou num caractere zero. Um CR logo antes do fim é retirado, e só um.
- **R3** As mensagens vão para o canal de erro, salvo no `attrib` e no `tree` (R56). A ajuda vai para a saída, com código 0.
- **R4** Uma mensagem sobre um arquivo termina em ` - nome`.
- **R5** Aparelhos (`con`, `nul`) não servem de arquivo para o `find`: contam como não achados.
- **R6** O `find` lê e escreve com a página de **entrada** do terminal; o `sort`, com a página OEM.

## Texto de um ou dois bytes
- **R7** Os dois decidem com os testes de `IsTextUnicode`: estatística, controles, marca, ao contrário, proibidos, tamanho ímpar e byte zero. A estatística olha os primeiros 256 caracteres e vale quando 3 vezes a variação dos bytes de cima é menor que a dos de baixo.
- **R8** São proibidos `0000`, `0A0D`, `FFFE` e `FFFF`, e os pares CR LF partidos entre caracteres, quando há menos de 20 · (pares + 1) caracteres. O último caractere, se for menor que 256, não é examinado.
- **R9** `find` num arquivo: a marca decide; sem ela, basta estatística ou controles, sem nada que negue. Na entrada padrão valem a marca ou a estatística, sobre os primeiros 4.094 bytes, e sem byte zero nos primeiros 512.
- **R10** `sort`: vale a marca, a estatística, os controles ou o byte zero, sem nada que negue. Um caractere proibido vence até a marca, que então entra no texto como dois bytes comuns.

## `find`
- **R11** Uso: `find [/v] [/c] [/n] [/i] [/off[line]] "texto" [arquivo ...]`. As opções valem em qualquer lugar, uma vez cada. Repetida, colada em outra (`/i/n`) ou desconhecida é erro.
- **R12** Espaço e tabulação separam. O texto é o primeiro trecho entre aspas que acaba num espaço ou no fim; dentro dele, `""` é uma aspa. Sem texto é erro, mesmo que haja arquivos.
- **R13** Outros trechos entre aspas são nomes: as aspas somem, e o que vem colado depois entra no nome. Um nome entre aspas que começa por `/` é erro de forma.
- **R14** Vale o primeiro erro, da esquerda para a direita. Aspas sem par são erro de forma sempre. Depois vêm, nesta ordem, o curinga sem par, a ajuda (`/?`) e a falta do texto.
- **R15** Código: 0 se escolheu alguma linha, 1 se nenhuma, 2 para erro na linha ou curinga sem par.
- **R16** `*` e `?` valem na última parte do nome. As pastas que combinam entram e dão "acesso negado". Um curinga sem par encerra tudo antes de ler qualquer arquivo.
- **R17** Um curinga numa pasta que não existe some da lista, se for a última coisa da linha; sem outro nome, o `find` lê a entrada padrão. Se vier algo depois, é erro de forma. Um curinga na parte da pasta é tratado como nome comum, que não existe.
- **R18** Cada arquivo começa com uma linha vazia e `---------- NOME`, em maiúsculas: a pasta como foi escrita e o nome achado. Com `/c`, a contagem vem na mesma linha, depois de `: `. Na entrada padrão com `/c`, só sai o número.
- **R19** Arquivo ausente ou negado: mensagem e segue para o próximo. Sozinho, o código é 1.
- **R20** Texto vazio não está em linha nenhuma: `""` não acha nada, e `/v ""` acha todas.
- **R21** `/i` compara as maiúsculas, letra por letra. A procura é na linha inteira, de qualquer tamanho.
- **R22** Uma linha escrita, com o `[n]`, tem no máximo 4.095 caracteres. A que passa é cortada e perde a quebra.
- **R23** A última linha, se vazia, não conta: num arquivo, nem com quebra; na entrada padrão, só sem quebra. Na entrada padrão com marca UTF-16, ela conta. Um byte que sobra em UTF-16 vale por uma letra.
- **R24** Na entrada padrão, as linhas saem assim que chegam. Arquivos fora do ar são pulados sem `/off`.

## `sort`
- **R25** Uso: `sort [/r] [/+n] [/unique] [/c] [/l C] [/rec n] [/m n] [/t pasta] [/u] [arquivo] [/o arquivo]`. As aspas seguem as regras antigas dos programas em C: barra só vale dobrada antes de aspas e, dentro de um trecho entre aspas, `""` é uma aspa e também acaba o trecho. Vale o mesmo no `where`.
- **R26** Vale qualquer começo do nome da opção: `/r[everse]`, `/c[ase_sensitive]`, `/l[ocale]`, `/m[emory]`, `/t[emporary]`, `/o[utput]`; no mínimo `/rec[ord_maximum]` e `/uniq[ue]`. `/u`, `/un` e `/uni` pedem saída em UTF-16 sem marca. `/` sozinha vale por `/c`.
- **R27** Todo erro termina com 1: opção desconhecida ou sem valor, dois arquivos de entrada, arquivo que não abre.
- **R28** `/+n` lê os algarismos do começo; `n` menor que 1 é erro.
- **R29** `/rec` menor que 128 vale 128; maior que 65535 é erro; sem ele, 4096. Uma linha tem de caber com a quebra, e o fim do arquivo conta 1. Linha que não cabe é erro.
- **R30** `/m` de 1 a 159 ou negativo só avisa. `/m` e `/t` não mudam o resultado.
- **R31** Um Ctrl+Z termina o texto. Toda linha sai com CR LF.
- **R32** Compara na língua da pessoa, com hífen e apóstrofo valendo como as outras letras, e sem diferenciar maiúsculas; com `/c`, diferenciando.
- **R33** `/l` só aceita `C`: compara pelos números das letras na página de origem (ou em UTF-16), com as maiúsculas ASCII iguais às minúsculas, salvo com `/c`.
- **R34** `/+n` compara do caractere `n` em diante e, no empate, a linha toda.
- **R35** Linhas que acabam antes do caractere `n` formam um grupo próprio, que vem primeiro (por último com `/r`). Sem `/+n`, são as vazias.
- **R36** A ordem das linhas iguais é fixa. Cada linha curta que chega troca de lugar com a primeira das outras; depois tudo é posto de trás para a frente, e cada grupo é ordenado com as trocas de `qsort` (R31 da [A07](../A07/SPEC.md)). `/r` inverte o resultado de cada comparação.
- **R37** `/unique` compara, depois de ordenar, o texto que vai ser escrito, e deixa a primeira de cada grupo de iguais.
- **R38** `/l C /u` com entrada de um byte por letra: o Windows escreve os bytes como se já fossem UTF-16. Cada linha vai do seu começo, no texto com as linhas separadas por um zero, até um zero de dois bytes, passando por cima das seguintes. Fazemos igual.

## Nome do computador
- **R39** `GetComputerNameEx` dá, nos tipos 0 e 4, o nome antigo (até 15 letras, em maiúsculas); em 1 e 5, o da rede; em 2 e 6, o domínio; em 3 e 7, o nome com o domínio. Outro tipo é erro 87, como tamanho nulo ou destino nulo com tamanho maior que zero.
- **R40** O tamanho pedido inclui o zero; o devolvido, não. Se não couber, erro 234 (111 em `GetComputerName`) e o necessário. Sem domínio, a forma larga dos tipos 3 e 7 pede uma letra a mais, a do ponto.
- **R41** Quando não cabe, `GetComputerNameExW` deixa o destino vazio, salvo nos tipos 0 e 4 e com tamanho zero; nos tipos 3 e 7, se só faltou o lugar do ponto, deixa o nome e o ponto, sem zero. A forma ANSI não mexe nele.
- **R42** `hostname` sem argumentos escreve o nome da rede e CR LF, com código 0. `/?` escreve a ajuda na saída, e qualquer outro argumento é erro; os dois terminam com 1.

## Nomes verdadeiros
- **R43** `GetLongPathName` exige que o caminho exista, com os erros de `GetFileAttributes`; vazio é erro 3 e nulo, 87. As barras, os `.` e `..`, a unidade e o começo `\\?\` ficam como vieram.
- **R44** Só é trocado pelo nome do disco o trecho que caberia num nome curto: de 1 a 8 letras, no máximo um ponto e até 3 letras depois dele. Os outros ficam como foram escritos, mesmo com outra caixa.
- **R45** Se não couber, devolve o tamanho com o zero, sem erro. Os pedaços que couberam ficam no destino, também quando há erro no meio.

## `where`
- **R46** Uso: `where [/r pasta] [/q] [/f] [/t] nome ...`. Opções com `/` ou `-`, em qualquer lugar, uma vez cada, só com o nome exato; `/r:pasta` também vale. Espaços nas pontas de cada argumento não contam, mas com um espaço antes já não é opção. Desconhecida com `/` é erro; com `-`, é um nome.
- **R47** Código: 0 se achou algo, 1 se nada, 2 para erro na linha. `/?` sozinha escreve a ajuda, com 0; sem argumentos, também, com 2.
- **R48** Um nome simples é procurado na pasta atual e nas do `PATH`, nessa ordem. `$VAR:nome` procura nas pastas da variável, e `p1;p2:nome`, nessas; o último `:` separa. Lista que começa com `\`, fora de variável, não acha nada. Nome vazio, ou que começa com barra depois do `:`, é erro.
- **R49** Pasta vazia, ausente ou repetida é pulada. As pastas saem completas, com os nomes de R44.
- **R50** `*` vale por qualquer trecho e `?` por uma letra. A um nome sem ponto se acrescenta um no fim, que só um ponto do modelo pode usar: `*.` acha `semext`, e `semext?` não. Só de A a Z maiúscula e minúscula são iguais: `AÇÃO*` não acha `ação`.
- **R51** O arquivo que combina aparece uma vez. Se não combina, aparece uma vez para cada item do `PATHEXT` que, somado ao nome, combina; os itens também podem ter `*` e `?`.
- **R52** Nomes iguais, sem diferenciar maiúsculas (aqui, com os acentos), são procurados uma vez. Depois disso, asteriscos seguidos viram um só, também na mensagem. Nomes diferentes que acham o mesmo arquivo o repetem. Pastas nunca aparecem; ocultos, sim.
- **R53** `/r` olha os arquivos da pasta e depois cada pasta dentro dela, com todos os nomes de uma vez. Não aceita `:` no nome, nem `/`, `?` ou `*` na pasta.
- **R54** `/f` põe aspas. `/t` põe antes o tamanho em 10 lugares, 3 espaços, a data curta, 6 espaços, a hora e 2 espaços.
- **R55** Se nada foi achado, sai uma mensagem só; se algo foi, uma para cada nome que faltou, com ele entre aspas. Variável ausente, `PATH` inclusive, dá mensagem com o nome dela, e nada é procurado para esse nome. `/q` cala tudo, menos os erros de código 2.

## `attrib`
- **R56** `attrib` e `tree` terminam sempre com 0, e as mensagens saem na própria saída. Fora de um terminal, os dois escrevem na página ANSI.
- **R57** Uso: `attrib [+letra | -letra ...] [nome] [/s [/d]] [/l]`, em qualquer ordem, com maiúsculas ou minúsculas. As aspas só servem para juntar um nome com espaços; um trecho que começa por aspas é sempre nome, e aspas sem par são erro de forma. Nome vazio não faz nada.
- **R58** Cada linha tem 21 colunas e o caminho completo, com a pasta como foi escrita e o nome gravado no disco. As letras ficam em colunas fixas: A na 1, S na 4, H na 5, R na 6, O na 8, I na 9, X na 12, P na 14 e U na 15.
- **R59** Sem nome, vale `*`. Pastas só aparecem com `/d`, ou quando o nome não tem curinga e não há `/s`. `.` e `..` nunca.
- **R60** Com `/s`, primeiro vêm as pastas de dentro, cada uma por inteiro e também as ocultas e as que são atalhos; depois, o que combina na própria pasta, na ordem da busca.
- **R61** Um arquivo oculto só muda se o pedido traz `+h` ou `-h`, e um de sistema, `+s` ou `-s`; senão, sai uma mensagem e o próximo é tratado. Se faltam os dois, a mensagem é a do oculto.
- **R62** Num atalho, mostra e muda os atributos do alvo; com `/l`, os do próprio atalho.
- **R63** Sobras são as opções desconhecidas e as repetidas. É erro de forma ter mais de um nome, mais de uma sobra com `/`, ou sobras com `+` (ou com `-`) que, somadas ao nome, passam de duas. Senão, a mensagem cita a primeira sobra, procurando antes nas de `/`, depois nas de `+` e por fim nas de `-`. Sem sobras, a mesma letra com `+` e `-` é erro de forma.
- **R64** Pasta ausente: a mensagem cita a pasta. Nada que combine: cita o nome como foi escrito. Um aparelho é citado como pasta (`\\.\nul\`).

## `tree`
- **R65** Uso: `tree [pasta] [/f] [/a]`. Vale o primeiro erro, da esquerda para a direita: opção desconhecida pela primeira letra, repetida ou com algo colado (`/f/a`), segundo nome, ou nome que começa por `"/`. Aspas sem par terminam sem dizer nada.
- **R66** Duas linhas de cabeçalho, com o número de série do volume na segunda (`XXXX-XXXX`), e a raiz: a unidade e um ponto se nenhuma pasta foi pedida; senão, o caminho completo em maiúsculas, sem a barra final.
- **R67** Cada nível recua 4 letras. Com `/a`, os traços são `+---`, `\---` e `|`; sem ela, os de desenho. Pastas e arquivos ocultos ou de sistema não aparecem.
- **R68** Com `/f`, os arquivos vêm antes das pastas, sem traço próprio, e depois deles uma linha só com o recuo. A coluna desce ao lado deles se ainda houver pastas.
- **R69** Se não há pastas, sai uma mensagem e uma linha vazia. Pasta ausente: antes disso, uma mensagem com o caminho em maiúsculas, sem a unidade.
- **R70** Unidade que não existe, aparelho ou caminho sem letra de unidade: só a mensagem, sem cabeçalho.

## Pares de arquivos (`comp` e `fc`)
- **R71** Os dois nomes podem ter `*` e `?` na última parte, que vai depois da última `\` ou `:`. Só o primeiro escolhe arquivos; pastas não contam.
- **R72** O segundo é preenchido com o nome achado pelo primeiro. Nome e modelo se partem no último ponto, e cada lado se preenche em separado: `?` copia uma letra, `*` copia o resto. Modelo sem ponto e sem `*` dá um nome sem extensão. Sem coringa no primeiro, valem as letras digitadas, não as do disco.
- **R73** Um segundo nome que é pasta recebe o nome do primeiro. Um coringa que não pode ser preenchido é erro.
- **R74** Só valem arquivos do disco: `nul` e os outros aparelhos são recusados.

## `comp`
- **R75** Uso: `comp [arquivo1 [arquivo2]] [/d] [/a] [/l] [/n=número] [/c] [/m] [/off[line]]`. Lê da esquerda para a direita, e vale o primeiro problema: terceiro nome, opção desconhecida ou repetida, número que não serve. `/off` e `/offline` contam em separado.
- **R76** `/n=0` na linha de comando não limita nada e desliga o `/l`; respondido na pergunta, compara zero linhas. `/n` sozinho mostra o formato esperado e segue. `/?` mostra a ajuda, com código 2.
- **R77** Sem `/n`, tamanhos diferentes bastam para encerrar o par. Com `/n`, se um arquivo acaba antes, uma mensagem diz quantas linhas ele tem, e o código é 2.
- **R78** Cada diferença mostra o lugar, em hexadecimal, ou a linha com `/l`, e os dois valores: hexadecimal, decimal com `/d`, letra com `/a`. A letra passa pela página do terminal, e o zero não mostra nada.
- **R79** A linha avança depois de cada CR do primeiro arquivo. Na décima diferença, para. `/c` só iguala as letras sem acento.
- **R80** Código: 0 iguais, 1 com diferenças, 2 com arquivo ausente, linhas de menos ou erro na linha. Vale o maior de todos os pares; tamanhos diferentes e a parada na décima diferença sempre voltam para 1.
- **R81** O primeiro nome aparece como foi escrito, com a unidade em maiúscula e sem pontos ou espaços no fim; com coringas, a pasta escrita e o nome achado.
- **R82** Faltando um nome, o programa pergunta os dois e depois as opções, uma por linha, até uma vazia ou a quinta. Se a linha de comando trouxe opções que valem, essa pergunta não vem na primeira rodada; `/n` sozinho não conta.
- **R83** Nas respostas, uma opção começa por `/` ou `-`, várias podem vir coladas, e o que sobra depois de uma letra encerra a linha. Elas valem também nas rodadas seguintes.
- **R84** Sem `/m`, no fim de cada grupo pergunta se há mais arquivos.
- **R85** O que chega pela entrada é repetido na saída, a não ser que venha do teclado. O fim da entrada encerra o programa; se ela é um arquivo, o fim é visto antes de perguntar outra vez, e se é um pipe, só ao ler.

## `fc`
- **R86** Uso: `fc [/a] [/c] [/l] [/lbN] [/n] [/off[line]] [/t] [/u] [/w] [/N] arquivo1 arquivo2` ou `fc /b arquivo1 arquivo2`. `/` não separa pastas.
- **R87** Código: 0 iguais, 1 com diferenças, 2 com arquivo ausente, −1 com erro na linha ou pela ajuda.
- **R88** O primeiro erro nas opções é anotado e pulado; o segundo encerra a leitura, assim como um nome a mais; o erro que encerra é dito antes de qualquer outra queixa. `/b` não combina com `/l` nem `/n`. `/lb` sozinho usa o número seguinte. Uma opção repetida é erro; `/off` e `/offline` contam em separado.
- **R89** O cabeçalho traz os dois nomes, o segundo em maiúsculas. Não há cabeçalho se falta o primeiro arquivo ou se o nome acaba em `\` ou `:`.
- **R90** Compara bytes com `/b` ou se a extensão escrita no primeiro nome é `bin`, `com`, `exe`, `lib`, `obj` ou `sys`, a menos que haja `/N` ou `/lbN`. Cada diferença mostra o lugar e os dois bytes, em hexadecimal; no fim, diz se um arquivo é maior.
- **R91** No texto, uma linha acaba em LF, em zero ou ao encher 127 letras; um CR no fim sai. As tabulações viram espaços até a próxima coluna múltipla de 8, menos com `/t`. A marca `FF FE` é ignorada.
- **R92** `/u` lê UTF-16; um byte sozinho no fim só encerra a linha. Nesse caso, e sem `/t`, se uma linha enche e o resto do arquivo não tem LF nem zero (contando esse byte), um byte se perde e o resto é lido fora do lugar; não acontece se o tamanho, dividido por 4.096, deixa 4.095. `/c` iguala maiúsculas e minúsculas pela língua do sistema, mas com `/u` só as letras sem acento.
- **R93** `/w` junta cada grupo de espaços no último deles e ignora os das pontas. As linhas em branco somem.
- **R94** Só `N` linhas de cada arquivo (`/lbN`, normalmente 100) ficam à vista. Elas são completadas no começo de cada passo e outra vez antes de procurar o reencontro. As linhas que `/w` descarta ocupam lugar ao completar.
- **R95** Depois de uma diferença, procura o lugar mais próximo em que `N` linhas seguidas voltam a ser iguais (`/N`, normalmente 2). A distância que vale é a maior das duas; no empate, a menor da outra. No fim do arquivo basta o que houver. Com `/0`, nunca se reencontram.
- **R96** Se um lado tem menos linhas à vista, a procura nele dá a volta, com um começo que anda a cada distância.
- **R97** Um bloco traz as linhas diferentes de cada arquivo, com uma igual antes e uma depois. `/n` põe os números; `/a` troca o miolo de mais de três linhas por reticências.
- **R98** Sem reencontro, avisa se a vista estava cheia, mostra o que há nela e encerra o par.
- **R99** `/lb0` diz que não há diferenças. `/lb` negativo dá falta de memória, com código −1.

## replace
- **R100** As opções `/a /p /r /s /u /w /?` podem vir coladas numa só (`/pr`), começar em qualquer `/`, mesmo encostadas num nome, ou com `-` no começo de uma palavra. A primeira queixa da esquerda vence: letra desconhecida (cita a opção toda), opção repetida (cita só a letra) ou terceiro nome.
- **R101** Depois vêm, nesta ordem: ajuda (código 0), falta da origem, `/a` com `/s` ou `/u`, tudo com código 11.
- **R102** Sem destino, vale a pasta atual. A ordem das conferências é: origem que é um aparelho; destino que é um arquivo; origem vazia ou que é uma pasta (código 2); pasta da origem ausente; destino ausente. As demais dão código 3.
- **R103** Um arquivo de origem ausente, numa pasta que existe, não gera queixa: código 0, sem dizer nada.
- **R104** Sem `/a`, só troca os arquivos que já existem no destino; com `/a`, só inclui os que faltam. `/s` repete tudo nas pastas de dentro do destino, depois dos arquivos de cada uma. `/u` exige que o do destino seja mais velho. O resultado leva o conteúdo, a data e os atributos da origem.
- **R105** Um arquivo só de leitura no destino, sem `/r`, encerra tudo com código 5, antes de qualquer pergunta, e diz quantos já foram.
- **R106** `/p` pergunta por arquivo; outra resposta além de sim e não repete a pergunta. As respostas seguem R85, e, quando a entrada acaba, vale o sim.
- **R107** `/w` lê uma letra só antes de começar, depois das conferências; sem entrada, sai com código 3. Uma cópia que falha mostra o número do erro e encerra com código 3.

## timeout
- **R108** O tempo vem solto, depois de `/t` ou colado em `/t:`; `/nobreak` pode vir em qualquer lugar, e `-` vale por `/`. Cada um só uma vez, e `/?` só sozinho. O resto dá código 1.
- **R109** O tempo vai de −1 a 99999. Antes do número vale qualquer espaço; depois, só o comum e a tabulação. Valem os algarismos de outras 17 escritas.
- **R110** Se a entrada não é o teclado, recusa com código 1, mas só depois de conferir a linha de comando.
- **R111** Mostra a contagem no mesmo lugar, alinhada à direita, pelo segundo do relógio: a espera de `N` segundos leva entre `N−1` e `N`. Uma tecla apertada, inclusive as que não têm letra, encerra com código 0; soltar uma tecla não conta, nem as que vieram antes. Com `/nobreak` nenhuma encerra. −1 espera uma tecla sem prazo.

## more
- **R112** As opções `/c /e /p /s` podem vir coladas numa só; `/tN` encerra a sua, e uma `/` em qualquer lugar fora de aspas começa outra. Só espaço e tabulação separam os nomes. `-s` é nome de arquivo. Aspas sem par dão código 1.
- **R113** Uma opção desconhecida, repetida ou entre aspas é citada na saída comum, com código 0, antes de abrir qualquer arquivo e antes da ajuda. Da repetida só se cita a letra.
- **R114** A variável `MORE` é lida antes, com as mesmas regras, mas só aceita opções e um `+N`. Repetir nela e na linha de comando não é erro; a linha de comando vence.
- **R115** `+N` pula as `N` primeiras linhas do primeiro arquivo, antes de `/s`; um segundo `+N`, ou um número que não se entende, é nome de arquivo. Um `N` negativo pula tudo. No número só pode haver algarismos e sinais; vale o que há até o segundo sinal (`+2-3` é 2, `+-` é 0). O mesmo vale em `/tN`.
- **R116** Uma linha acaba em LF ou em zero; um CR logo antes, ou no fim do texto, sai. A última linha sempre ganha CRLF. Um cano que acaba num fim de linha, ou vazio, mostra ainda uma linha vazia; um arquivo, mesmo desviado para a entrada, não.
- **R117** O texto que começa por `FF FE`, ou que `IsTextUnicode` reconhece pela estatística ou pelos controles, é passado para a página do terminal; o resto vai byte a byte. Num arquivo vale o tamanho todo, e um byte sozinho no fim só abre uma linha. Num cano vale só a primeira leitura, de até 4.094 bytes: um zero entre as primeiras 256 letras impede o palpite e, com a marca, ela ganha no fim um zero (ou a metade que falta), que encerra ali a linha.
- **R118** A tabulação vai até a próxima coluna múltipla de `N` (8 se não for dita, no máximo a largura menos um; com 0, some). A coluna conta bytes desde o começo da linha, mesmo os de controle. `/s` junta as linhas seguidas só de espaços e tabulações numa vazia.
- **R119** Num terminal, a página tem uma linha a menos que a janela, e uma linha comprida vale quantas ocupar. O aviso só aparece se há mais a mostrar, com a porcentagem lida do arquivo, em bytes; da entrada padrão não há porcentagem. Fora de um terminal, a "tela" tem 65.535 colunas e 65.535 linhas.
- **R120** Teclas: espaço mostra uma página, ENTER uma linha, `p` pede um número de linhas de tela, `f` passa ao próximo arquivo, `q` e CTRL+C saem com código 0, `=` mostra o número da linha do texto e `?` ou `h` lembra as teclas. Outra letra só repete o aviso; ESC e CTRL+ENTER, nem isso. O número pode ser corrigido; zero ou grande demais volta ao aviso. As teclas vêm do terminal mesmo com a entrada desviada. Depois de uma tecla só se apaga a linha do cursor: numa janela estreita, o começo de um aviso que não coube numa linha fica na tela.
- **R121** Entre dois arquivos há sempre o aviso, com 100%, se o anterior mostrou algo; depois dele começa uma página inteira. Quem sai de um arquivo com `f` já não vê esse aviso. Só então o próximo arquivo é aberto: se falta, a queixa cita o caminho completo e o código é 1, sem ver os demais. Pastas e aparelhos são recusados.
- **R122** `/c` limpa a tela no começo de cada página inteira. `/p` completa a página com linhas vazias a cada avanço de página (`0C`), e o que vem depois dele na linha, mesmo nada, ocupa uma linha nova; sem ela, ele sai como veio. `/e` não muda nada.

## xcopy
- **R123** As opções podem vir coladas numa só (`/se`), encostadas num nome (`o/s`) ou entre os nomes; só a última `/` da linha pertence ao nome. Uma opção repetida ou desconhecida dá código 4, menos `/y`, `/-y`, `/i` e `/-i` entre si: vale a última. Três nomes dão código 4 antes da ajuda, e nenhum, depois dela. `COPYCMD` só aceita `/y`.
- **R124** `/d:m-d-a` aceita `-` e `/`, e o ano com dois algarismos: de 80 a 99 é 19xx. Vale a data de alteração na hora local. Sem data, só copia o que é mais novo que o do destino.
- **R125** `/exclude:a+b` lê um texto por linha; fica de fora o caminho completo que contém um deles, sem contar maiúsculas. Os `.` e `..` do caminho valem como foram escritos, menos com `/f` ou `/u`. Uma lista que não abre dá código 4.
- **R126** Copia os arquivos de uma pasta e depois as subpastas, pela ordem do sistema de arquivos. Ocultos e de sistema só com `/h`, inclusive as pastas. `/s` só cria as pastas em que algo entra; `/e`, todas; `/t` cria as que têm algum arquivo, seja qual for o modelo ou o filtro, e não copia nada, mas faz as mesmas perguntas. Com `/u` e um arquivo como destino, só entram os que têm, na pasta dele, outro com o nome de origem. Com `/n`, também as pastas ficam com o nome curto. Com `/u`, nenhuma pasta nasce.
- **R127** Um destino que existe como pasta, ou acaba em `\`, é uma pasta. Se não existe, pergunta se é arquivo ou pasta; com `/i` e vários arquivos é pasta, e com `/-i` e um só é arquivo. Um nome que acaba em `/` sempre causa a pergunta. Se é um arquivo, todos vão para ele, um por cima do outro. Coringas no destino mudam os nomes como em R72, também nas subpastas. Um `:` no último trecho encerra o nome. Se a origem é uma pasta, ou numa subpasta, um **arquivo** com o nome da pasta de destino é apagado para ela nascer no lugar; se a origem é um arquivo ou um modelo, isso é um erro.
- **R128** Antes de trocar um arquivo pergunta sim, não ou todos, menos com `/y`. `/p` pergunta por arquivo, no lugar dessa. `/w` espera uma tecla, antes da pergunta de R127. Origem e destino iguais não causam pergunta. Cada resposta é uma letra só, repetida na saída com um fim de linha; outra letra repete a pergunta.
- **R129** Quando um cano acaba, a última letra dada à mesma pergunta vale mais uma vez, em maiúscula; depois disso o programa sai com código 2, e em `/p` é um não. Num arquivo não há essa última vez. `/w` sem entrada sai com código 2 num cano, e segue num arquivo.
- **R130** O arquivo copiado leva o conteúdo, a data e os atributos, mais o de arquivamento e menos o de só leitura, que `/k` mantém. As pastas recebem os atributos da de origem, mais o de arquivamento (menos com `/k`); a primeira, só se foi criada agora ou se a origem é uma pasta; as que já existiam mudam assim que se vê um arquivo na pasta de origem ou abaixo dela. Com `/u`, a pasta que já existia não muda. `/m` tira o arquivamento da origem.
- **R131** Mostra o caminho de origem como foi escrito, com a unidade em maiúscula e as barras repetidas do fim juntadas; com `/f`, os dois completos, também em R127; com `/u`, o de origem completo. `/q` cala tudo isso. No fim diz quantos foram, ou, com `/l`, quantos seriam; `/t` sozinho não diz.
- **R132** Um arquivo só de leitura no destino, sem `/r`, encerra tudo com código 4 e sem a contagem; com `/c`, segue. Uma lista que não abre, uma origem ausente e um destino dentro da pasta de origem com `/s`, `/e` ou `/t` são vistos antes de `/w`; depois da pergunta vem o destino abaixo de um arquivo ou de um nome que não serve, menos com `/l`. Tudo isso, e origem e destino iguais, mesmo com `/l`, dá código 4, depois da contagem. Um modelo com que nada combina é avisado no fim, com código 0, menos com `/e` ou `/l`; o que só combina numa subpasta conta se foi copiado.
- **R133** No fim de cada pasta em que se viu um arquivo mas nada entrou, nem nas de dentro, a de destino é apagada se está vazia, mesmo que já existisse (a primeira, só se a origem é uma pasta ou se ela nasceu agora). No fim de uma subpasta em que nenhum arquivo passou dos filtros, somem também, de baixo para cima, as pastas vazias que o próprio `xcopy` criou. Nada disso com `/e`, `/t`, `/u` ou `/l`.
- **R134** `/o` e `/x` pedem o privilégio de auditoria: sem ele, acesso negado e código 4, depois da pergunta de R127 e de criar a pasta que contém o destino.

## Experimentos
- **E1** `find`: 164 linhas de comando fixas e, no último sorteio, 600 casos sorteados, metade deles só de aspas e opções embaralhadas. Zero diferenças de saída, código e nomes nas mensagens.
- **E2** `sort`: 122 linhas fixas e 800 casos sorteados, com texto comum, UTF-16, acentos, zeros e bytes ao acaso. Zero diferenças, fora as de D4.
- **E3** A sequência de comparações que o `qsort` público pede, em 3.000 listas sorteadas, foi repetida igual pelo nosso.
- **E4** `testes/programas/utilitarios.c` chama 74 linhas pelo nome e um `find` que recebe a entrada aos poucos. No Linux, com os nossos, a saída é a do Windows.
- **E5** `where`: 433 linhas fixas e, na última rodada, 250 casos sorteados, com nomes, listas, variáveis e opções embaralhados. Zero diferenças de saída, código e nomes nas mensagens. `hostname`: 9 linhas, zero diferenças.
- **E6** `testes/programas/computador.c` compara, nos dois sistemas, as funções do nome do computador com vários tamanhos de destino, a `GetLongPathName` com 97 caminhos e os atributos de 25 nomes de aparelho ou malformados.
- **E7** `attrib`: 190 linhas fixas e 490 casos sorteados, cada um numa árvore nova com arquivos ocultos, de sistema e um atalho. Zero diferenças de saída, código, nomes nas mensagens e atributos no fim. `tree`: 65 linhas fixas e 100 sorteadas, zero diferenças.
- **E8** `testes/programas/utilitarios.c` (`pastas`) chama 49 linhas de `attrib` e `tree` nos dois sistemas, com o mesmo resultado.
- **E9** `comp`: 298 linhas de comando fixas, com respostas pela entrada, e sorteios de 500 e 700 casos com várias sementes, por arquivo e por pipe. `fc`: 224 linhas fixas e sorteios de 500 e 700 casos. O modelo dos passos do `fc` (R94 a R96) saiu só de entradas e saídas: 1.200 casos sorteados sem `/w` e 900 com `/w` e vistas pequenas, sem nenhuma diferença. A leitura fora do lugar de R92 foi conferida com 600 arquivos UTF-16 de tamanho ímpar ou com um byte a menos no meio.
- **E10** `testes/programas/utilitarios.c` (`pares`) chama 51 linhas de `comp` e `fc` nos dois sistemas, com o mesmo resultado.
- **E11** `replace`: 145 linhas fixas, com respostas por arquivo e por pipe, e 1.200 casos sorteados com quatro sementes, cada um numa árvore nova: zero diferenças de saída, código, nomes nas mensagens e árvore no fim. Outros sorteios do `comp` acharam o limite de cinco opções e o código da décima diferença (R80, R82), já corrigidos.
- **E12** `timeout`: 62 linhas com a entrada desviada e 33 num terminal escondido, com teclas injetadas: zero diferenças de código, contagem e duração. No Linux, sete linhas num terminal de verdade, conferidas à mão.
- **E13** `testes/programas/utilitarios.c` (`trocas`) chama 33 linhas de `replace` e `timeout` nos dois sistemas, com o mesmo resultado.
- **E14** `more` sem terminal: 335 linhas fixas e 60 casos sorteados: zero diferenças de saída e código. Num terminal escondido de 40 por 10, 154 casos com teclas injetadas, comparando a tela inteira: zero diferenças, com avisos nossos do mesmo comprimento dos do Windows.
- **E15** `xcopy`: 752 linhas fixas e 600 casos sorteados com três sementes, cada um numa árvore nova: zero diferenças de saída, código e árvore no fim, com atributos e datas. Outras 149 árvores pequenas (`utilitarios_xcopy_pastas.txt`) mostram quais pastas nascem e somem: zero diferenças.
- **E16** `testes/programas/utilitarios.c` (`mostras` e `copias`) chama `more` e `xcopy` nos dois sistemas, com o mesmo resultado.

## Diferenças conhecidas
- **D1** Mensagens e ajuda têm texto nosso, em português ou inglês conforme a tela. O comparador confere o código, se houve mensagem e, no `find` e no `where`, o nome citado.
- **D2** As nossas mensagens saem na página de saída do terminal.
- **D3** No nosso Linux as páginas ANSI, OEM e do terminal são UTF-8. O teste que compara os dois sistemas usa texto sem acento.
- **D4** Em `/unique /u`, o Windows às vezes deixa passar linhas repetidas: ele compara o dobro do tamanho da linha e inclui memória que não preencheu, então o resultado depende do que sobrou nela. O nosso tira todas. O comparador conta esses casos à parte, cerca de 1 em 100 sorteados, e só aceita a diferença se as linhas forem as mesmas sem as repetidas.

- **D5** O nosso Linux não tem os nomes curtos do NTFS (`FUNDOG~1`), então eles não são achados.
- **D6** Nomes de arquivo com fluxo (`arquivo:fluxo`) são sempre dados como não achados nas consultas de atributos.
- **D7** `tree ""` faz o do Windows cair com erro de acesso à memória; o nosso termina sem dizer nada.
- **D8** O `fc` do Windows reserva de início a memória de todo o `/lbN` e, com um `N` enorme (perto de 77 milhões, ou menos com pouca memória livre), diz que ela falta. O nosso não reserva, e compara. Esses casos ficaram fora da lista.
- **D9** (aberta) Com `/p`, no lugar do que vem depois do avanço de página na mesma linha, o `more` do Windows mostra lixo de memória: tantos caracteres quantos eram, mas outros a cada execução. O nosso mostra as letras certas. Caso: `more /p` com `abc<0C>def` e um espaço. Sem um valor fixo para copiar, fica para decidir o que comparar.

## Dúvidas abertas
- `sort` com entrada maior que a memória pedida, em que o Windows usa arquivos temporários: a ordem dos iguais pode mudar. Medir com arquivos de centenas de megabytes.
- `find /off` com arquivos de fato fora do ar: não medido.

## Critérios de aceite
- [x] `find` e `sort` com a mesma saída e o mesmo código nos casos fixos e sorteados.
- [x] Os dois rodam no nosso carregador, chamados pelo nome, com o resultado do Windows.
- [x] O `find` mostra cada linha assim que ela chega.
- [x] `where` e `hostname` com a mesma saída e o mesmo código, no Windows e no nosso carregador.
- [x] `attrib` e `tree` com a mesma saída e o mesmo efeito, no Windows e no nosso carregador.
- [x] `comp` e `fc` com a mesma saída e o mesmo código, no Windows e no nosso carregador.
- [x] `replace` e `timeout`, com a mesma saída e o mesmo código, no Windows e no nosso carregador.
- [x] `more` e `xcopy`, com a mesma saída, o mesmo código e o mesmo efeito, no Windows e no nosso carregador, fora D9.
- [ ] Os demais utilitários da parte.

## Revisão
- [x] Sem código ou pseudocódigo de terceiros
- [x] Sem nomes internos não documentados
- [ ] Toda afirmação tem fonte ou experimento (conferir)
- [ ] Fontes conferidas e spec revisada por uma pessoa
