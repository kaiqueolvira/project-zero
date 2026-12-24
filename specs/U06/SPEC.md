# U06 · Utilitários de linha de comando

| Campo | Valor |
|---|---|
| Estado | rascunho, três etapas implementadas (`find` e `sort`; `where` e `hostname`; `attrib` e `tree`); código em `sistema/utilitarios/` |
| Analista | sessão assistida por IA, 24/12/2026 |
| Revisor | pendente |
| Exceção da seção 4 usada? | não |
| Depende de | A01, A02, A04, F10 |

## Objetivo
Dar os programas pequenos que os scripts chamam pelo nome, com a mesma saída e o mesmo código de término do Windows. São arquivos `.exe` de verdade, que só usam a `kernel32`.

## Fora do escopo desta etapa
- Os demais utilitários: cópia, comparação e processos vêm nas próximas etapas; os de rede, depois de R02.
- Os textos de ajuda e de erro do Windows. Os nossos têm redação própria (regra 1 do projeto).

## Fontes
- Páginas públicas "find", "sort", "where", "hostname", "GetComputerNameExW", "GetLongPathNameW", "IsTextUnicode", "attrib", "tree", "SetFileAttributesW", "GetVolumeInformationW" e "CreateProcessW", da documentação da Microsoft.
- Experimentos no Windows 11 Pro 10.0.26300 em português, em 24/12/2026, só pela linha de comando e por funções públicas. Repetíveis com `testes/diferencial/utilitarios.py`, `testes/programas/utilitarios.c` e `testes/programas/computador.c`.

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

## Experimentos
- **E1** `find`: 164 linhas de comando fixas e, no último sorteio, 600 casos sorteados, metade deles só de aspas e opções embaralhadas. Zero diferenças de saída, código e nomes nas mensagens.
- **E2** `sort`: 122 linhas fixas e 800 casos sorteados, com texto comum, UTF-16, acentos, zeros e bytes ao acaso. Zero diferenças, fora as de D4.
- **E3** A sequência de comparações que o `qsort` público pede, em 3.000 listas sorteadas, foi repetida igual pelo nosso.
- **E4** `testes/programas/utilitarios.c` chama 74 linhas pelo nome e um `find` que recebe a entrada aos poucos. No Linux, com os nossos, a saída é a do Windows.
- **E5** `where`: 433 linhas fixas e, na última rodada, 250 casos sorteados, com nomes, listas, variáveis e opções embaralhados. Zero diferenças de saída, código e nomes nas mensagens. `hostname`: 9 linhas, zero diferenças.
- **E6** `testes/programas/computador.c` compara, nos dois sistemas, as funções do nome do computador com vários tamanhos de destino, a `GetLongPathName` com 97 caminhos e os atributos de 25 nomes de aparelho ou malformados.
- **E7** `attrib`: 190 linhas fixas e 490 casos sorteados, cada um numa árvore nova com arquivos ocultos, de sistema e um atalho. Zero diferenças de saída, código, nomes nas mensagens e atributos no fim. `tree`: 65 linhas fixas e 100 sorteadas, zero diferenças.
- **E8** `testes/programas/utilitarios.c` (`pastas`) chama 49 linhas de `attrib` e `tree` nos dois sistemas, com o mesmo resultado.

## Diferenças conhecidas
- **D1** Mensagens e ajuda têm texto nosso, em português ou inglês conforme a tela. O comparador confere o código, se houve mensagem e, no `find` e no `where`, o nome citado.
- **D2** As nossas mensagens saem na página de saída do terminal.
- **D3** No nosso Linux as páginas ANSI, OEM e do terminal são UTF-8. O teste que compara os dois sistemas usa texto sem acento.
- **D4** Em `/unique /u`, o Windows às vezes deixa passar linhas repetidas: ele compara o dobro do tamanho da linha e inclui memória que não preencheu, então o resultado depende do que sobrou nela. O nosso tira todas. O comparador conta esses casos à parte, cerca de 1 em 100 sorteados, e só aceita a diferença se as linhas forem as mesmas sem as repetidas.

- **D5** O nosso Linux não tem os nomes curtos do NTFS (`FUNDOG~1`), então eles não são achados.
- **D6** Nomes de arquivo com fluxo (`arquivo:fluxo`) são sempre dados como não achados nas consultas de atributos.
- **D7** `tree ""` faz o do Windows cair com erro de acesso à memória; o nosso termina sem dizer nada.

## Dúvidas abertas
- `sort` com entrada maior que a memória pedida, em que o Windows usa arquivos temporários: a ordem dos iguais pode mudar. Medir com arquivos de centenas de megabytes.
- `find /off` com arquivos de fato fora do ar: não medido.

## Critérios de aceite
- [x] `find` e `sort` com a mesma saída e o mesmo código nos casos fixos e sorteados.
- [x] Os dois rodam no nosso carregador, chamados pelo nome, com o resultado do Windows.
- [x] O `find` mostra cada linha assim que ela chega.
- [x] `where` e `hostname` com a mesma saída e o mesmo código, no Windows e no nosso carregador.
- [x] `attrib` e `tree` com a mesma saída e o mesmo efeito, no Windows e no nosso carregador.
- [ ] Os demais utilitários da parte.

## Revisão
- [x] Sem código ou pseudocódigo de terceiros
- [x] Sem nomes internos não documentados
- [ ] Toda afirmação tem fonte ou experimento (conferir)
- [ ] Fontes conferidas e spec revisada por uma pessoa
