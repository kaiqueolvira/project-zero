# U06 · Utilitários de linha de comando

| Campo | Valor |
|---|---|
| Estado | rascunho, primeira etapa implementada (`find` e `sort`); código em `sistema/utilitarios/` |
| Analista | sessão assistida por IA, 24/12/2026 |
| Revisor | pendente |
| Exceção da seção 4 usada? | não |
| Depende de | A01, A02, A04, F10 |

## Objetivo
Dar os programas pequenos que os scripts chamam pelo nome, com a mesma saída e o mesmo código de término do Windows. São arquivos `.exe` de verdade, que só usam a `kernel32`.

## Fora do escopo desta etapa
- Os demais utilitários: `where`, `hostname`, cópia, listagem e processos vêm nas próximas etapas; os de rede, depois de R02.
- Os textos de ajuda e de erro do Windows. Os nossos têm redação própria (regra 1 do projeto).

## Fontes
- Páginas públicas "find", "sort", "IsTextUnicode" e "CreateProcessW", da documentação da Microsoft.
- Experimentos no Windows 11 Pro 10.0.26300 em português, em 24/12/2026, só pela linha de comando e por funções públicas. Repetíveis com `testes/diferencial/utilitarios.py` e `testes/programas/utilitarios.c`.

## Comum aos dois
- **R1** O nome achado na pasta do sistema roda sem caminho: `CreateProcessW` procura ali depois da pasta atual e antes do `PATH`.
- **R2** Uma linha acaba em LF ou num caractere zero. Um CR logo antes do fim é retirado, e só um.
- **R3** As mensagens vão para o canal de erro. A ajuda vai para a saída, com código 0.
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
- **R25** Uso: `sort [/r] [/+n] [/unique] [/c] [/l C] [/rec n] [/m n] [/t pasta] [/u] [arquivo] [/o arquivo]`. As aspas seguem as regras dos programas em C.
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

## Experimentos
- **E1** `find`: 164 linhas de comando fixas e, no último sorteio, 600 casos sorteados, metade deles só de aspas e opções embaralhadas. Zero diferenças de saída, código e nomes nas mensagens.
- **E2** `sort`: 122 linhas fixas e 800 casos sorteados, com texto comum, UTF-16, acentos, zeros e bytes ao acaso. Zero diferenças, fora as de D4.
- **E3** A sequência de comparações que o `qsort` público pede, em 3.000 listas sorteadas, foi repetida igual pelo nosso.
- **E4** `testes/programas/utilitarios.c` chama 44 linhas pelo nome e um `find` que recebe a entrada aos poucos. No Linux, com os nossos, a saída é a do Windows.

## Diferenças conhecidas
- **D1** Mensagens e ajuda têm texto nosso, em português ou inglês conforme a tela. O comparador confere o código, se houve mensagem e, no `find`, o nome citado.
- **D2** As nossas mensagens saem na página de saída do terminal.
- **D3** No nosso Linux as páginas ANSI, OEM e do terminal são UTF-8. O teste que compara os dois sistemas usa texto sem acento.
- **D4** Em `/unique /u`, o Windows às vezes deixa passar linhas repetidas: ele compara o dobro do tamanho da linha e inclui memória que não preencheu, então o resultado depende do que sobrou nela. O nosso tira todas. O comparador conta esses casos à parte, cerca de 1 em 100 sorteados, e só aceita a diferença se as linhas forem as mesmas sem as repetidas.

## Dúvidas abertas
- `sort` com entrada maior que a memória pedida, em que o Windows usa arquivos temporários: a ordem dos iguais pode mudar. Medir com arquivos de centenas de megabytes.
- `find /off` com arquivos de fato fora do ar: não medido.

## Critérios de aceite
- [x] `find` e `sort` com a mesma saída e o mesmo código nos casos fixos e sorteados.
- [x] Os dois rodam no nosso carregador, chamados pelo nome, com o resultado do Windows.
- [x] O `find` mostra cada linha assim que ela chega.
- [ ] Os demais utilitários da parte.

## Revisão
- [x] Sem código ou pseudocódigo de terceiros
- [x] Sem nomes internos não documentados
- [ ] Toda afirmação tem fonte ou experimento (conferir)
- [ ] Fontes conferidas e spec revisada por uma pessoa
