# F06 · Arquivo composto OLE

| Campo | Valor |
|---|---|
| Estado | em revisão; implementação em `crates/formatos/src/composto.rs` e `composto/gravar.rs` |
| Analista | sessões assistidas por IA, 22 e 24/12/2026 |
| Revisor | pendente |
| Exceção da seção 4 usada? | não |
| Depende de | nada |

## Objetivo
Listar, ler e gravar as pastas e os fluxos de arquivos compostos, usados por `.msi`, `.doc` e `.xls` antigos e outros.

## Fora do escopo
Alterar um arquivo no lugar (gravamos sempre o arquivo inteiro), transações, conjuntos de propriedades e o conteúdo dos fluxos (tabelas do `.msi`, texto do `.doc`).

## Fontes
- [MS-CFB], Microsoft Open Specifications, seções 2.1 a 2.9, 4 e 5. Lidas e conferidas em 24/12/2026: nada divergiu na leitura de arquivos íntegros. O que o Windows aceita ou recusa em arquivos estragados (R1, R3, R5, R8 e R18 a R25) não está no documento e saiu de E6 a E10.
- A ordem dos nomes (R12) saiu de E3. O documento cita o Unicode 5.0 com exceções; o par U+1FFC→U+1FF3, que o Windows usa, não está entre elas.

## Comportamento

Números em little-endian. O arquivo é dividido em setores; o setor `n` fica na posição `(n + 1) × tamanho do setor`.

| Posição | Tamanho | Campo do cabeçalho |
|---|---|---|
| 0x00 | 8 | `D0 CF 11 E0 A1 B1 1A E1` |
| 0x18 | 2 | Versão menor, 0x3E |
| 0x1A | 2 | Versão: 3 ou 4 |
| 0x1C | 2 | Ordem de bytes, 0xFFFE |
| 0x1E / 0x20 | 2 / 2 | Expoentes do setor (9 na versão 3, 12 na 4) e do minissetor (6) |
| 0x28 | 4 | Quantidade de setores de entradas; zero na versão 3 |
| 0x2C | 4 | Quantidade de setores da tabela de alocação |
| 0x30 | 4 | Primeiro setor da lista de entradas |
| 0x34 | 4 | Número de transação |
| 0x38 | 4 | Limite dos fluxos pequenos, 4096 |
| 0x3C / 0x40 | 4 / 4 | Primeiro setor e quantidade da minitabela |
| 0x44 / 0x48 | 4 / 4 | Primeiro setor e quantidade da extensão do índice |
| 0x4C | 436 | Os 109 primeiros setores da tabela de alocação |

- **R1** Ao abrir, é erro: assinatura diferente, menos de 512 bytes, versão maior que 4, expoente do setor que não seja 9 ou 12, ou do minissetor que não seja 6. Quem define o formato é o expoente do setor, não a versão. Classe, versão menor, ordem de bytes e transação são ignoradas. O limite de 0x38 só é conferido com setor de 4096, e vale sempre 4096.
- **R2** Cada setor de extensão do índice traz números de setores da tabela e, na última posição, o próximo da extensão.
- **R3** A tabela de alocação diz, para cada setor, o seguinte da cadeia. 0xFFFFFFFE encerra. Tabelas, minitabela e entradas só são lidas quando se passa por elas: um trecho estragado não impede ler o resto (R20 a R25).
- **R4** Cada entrada tem 128 bytes: nome UTF-16 (64), tamanho do nome em bytes com terminador (2), tipo (1: 1 pasta, 2 fluxo, 5 raiz), cor (1), irmã à esquerda, irmã à direita e filha (4 cada), classe (16), estado (4), criação e alteração (8 cada), primeiro setor (4) e tamanho (8).
- **R5** A raiz é a entrada 0. As filhas de uma pasta formam uma árvore pelas irmãs; 0xFFFFFFFF é ausência, e outro número sem entrada é erro. Da raiz, só o tipo é conferido.
- **R6** Fluxo menor que o limite fica em minissetores de 64 bytes dentro do fluxo da raiz, encadeados pela minitabela. Os demais usam setores comuns.
- **R7** Com setor de 512 bytes, só os 32 bits baixos do tamanho valem.
- **R8** Fluxo é lido de uma vez: ou a leitura inteira falha, ou vem o conteúdo. O pedaço que cairia além do fim do arquivo ou do fluxo da raiz é pulado, e o seguinte vem emendado. Erro num fluxo não afeta os outros.
- **R9** Limites nossos, contra arquivo hostil: 256 pastas aninhadas; itens listados até o número de entradas do arquivo mais 256; e, em árvore estragada, 4 milhões de visitas mais quatro por entrada. Passar deles interrompe a lista, sem perder o que já veio. Fluxo em ciclo que se declara maior que o arquivo é erro; o Windows repete os dados.

### Arquivos estragados
Aqui `n` é o tamanho do arquivo dividido pelo do setor, arredondado para baixo, menos 1.

- **R18** Ao abrir, a quantidade de setores da tabela vai de 1 a `n`. No cabeçalho, os números usados do índice são menores que `n` e os outros são 0xFFFFFFFF. O primeiro setor de entradas é menor que `n`. Minitabela e extensão com quantidade 0 começam em 0xFFFFFFFE ou 0xFFFFFFFF; com quantidade de 1 a `n`, começam antes de `n`.
- **R19** Com setor de 4096 bytes, o campo 0x28 vai de 1 a `n` e limita as entradas que existem. Com 512, ele é zero e a cadeia de entradas tem de chegar a 0xFFFFFFFE já na abertura.
- **R20** Seguir a cadeia por um setor fora da tabela é erro. A marca 0xFFFFFFFE antes da hora não é: a leitura continua no setor de número seguinte.
- **R21** Numa leitura, contam-se os trechos de setores seguidos. Depois de um trecho com a marca 0xFFFFFFFE antes da hora, é erro abrir mais 32 trechos sem encontrar outra. A regra vale também para minissetores.
- **R22** O trecho em que a leitura termina é conferido até deixar de ser seguido, mesmo além do pedido e do tamanho do fluxo. Sair da tabela ali é erro. Vale também para a cadeia das entradas e da minitabela. Fora isso, o valor do último setor lido não importa.
- **R23** Setor de tabela ou de entradas cortado ou fora do arquivo é erro ao passar por ele. O número 0xFFFFFFFF no índice cai na posição zero, e o cabeçalho é lido como tabela.
- **R24** As filhas são listadas em ordem de nome (R12), procurando a cada passo, desde o topo, o menor nome maior que o anterior. Interrompem a lista: irmã fora de ordem em relação à mãe na árvore, candidata que não é menor que as anteriores da mesma descida, ciclo e entrada com tamanho de nome zero. Só na entrada que vai ser devolvida são conferidos o tipo (1 ou 2) e o nome (tamanho par, de 1 a 31 letras, com o primeiro nulo no fim). O que já veio continua valendo.
- **R25** Para abrir, o item é procurado de novo pelo nome. É erro se a busca acha outro tipo ou nada, se o nome tem `/`, `\`, `:` ou `!`, ou se a filha da pasta é ela mesma. Uma pasta pode aparecer dentro dela mesma por outro caminho. Cor, irmãs da raiz, filha de fluxo, e início e tamanho de pasta são ignorados.

### Gravação
- **R10** Quem grava escolhe a versão: 3 (setores de 512 bytes) ou 4 (4096). Os campos sem uso do cabeçalho são zero, e na versão 4 o resto do primeiro setor também.
- **R11** Nome tem de 1 a 31 letras de 16 bits, sem `/`, `\`, `:`, `!` nem nulo. A pasta que contém o item precisa estar na lista, em qualquer posição. O erro diz qual item foi recusado.
- **R12** Entre irmãs, o nome mais curto vem antes. Com o mesmo tamanho, compara-se letra a letra em maiúsculas, sem idioma. Nomes iguais nessa comparação são erro. A tabela de maiúsculas é a dos nomes de arquivo, menos as letras que o Windows só passou a tratar depois, e com ς→Σ, U+023A→U+2C65, U+023E→U+2C66, U+1FCC→U+1FC3 e U+1FFC→U+1FF3.
- **R13** As irmãs formam uma árvore rubro-negra válida: em ordem, sem duas vermelhas seguidas e com o mesmo número de pretas em todo caminho.
- **R14** Fluxo com menos de 4096 bytes vai para os minissetores, e o vazio não ocupa setor.
- **R15** Setores da tabela são marcados com 0xFFFFFFFD e os da extensão do índice com 0xFFFFFFFC. Todo setor do arquivo pertence a uma só cadeia, e as posições além do fim ficam livres (0xFFFFFFFF).
- **R16** Sobra de setor é zero. Fluxo é gravado sem classe, estado e datas, e a raiz, sem datas. Entrada sem uso é zero, com 0xFFFFFFFF nas três ligações.
- **R17** Arquivo que chegaria a 0x7FFFFF00 bytes é erro: ali começa a trava de intervalo, que não gravamos.

## Experimentos
- **E1** `composto_windows.py`: 180 arquivos (instaladores e caches de miniaturas), 7.084 itens e 817 MB de conteúdo comparados com a API de armazenamento. **0 divergentes** em nomes, classes, datas e conteúdo. Outros 50 foram recusados pelos dois, e 18 maiores que 100 MB foram pulados.
- **E2** `composto_gravar.py`: 172 arquivos reais (159 da versão 4 e 13 da 3) lidos e regravados por nós nas duas versões. O Windows leu nos 344 os mesmos nomes, classes, estados, datas e conteúdos dos originais: 12.488 itens e 929 MB, **0 divergentes**. O comparador também confere R10, R13, R15 e R16 direto nos bytes.
- **E3** `composto_gravar.py --letras`: um fluxo para cada nome de uma letra. O Windows recusa 4 letras e trata outras 874 como repetidas, as mesmas que nós. Ele achou pelo nome cada um dos 64.657 fluxos que gravamos.
- **E4** `composto_gravar.py --sorteados`, sementes 1 a 3: 68 arquivos criados pelo Windows, com pastas aninhadas e tamanhos de borda, regravados nas duas versões (13.982 itens). Depois o Windows apagou e criou itens nos 136 que gravamos, e a leitura dele e a nossa continuaram iguais. **0 divergentes**.
- **E5** `composto_gravar.py --indice`: 9 arquivos de 6,7 a 24 MB, 8 deles com extensão do índice na versão 3. **0 divergentes**.
- **E6** `composto_estragado.py`, sementes 1 e 2: 374 arquivos com um campo trocado ou o fim cortado. A primeira versão do leitor diferia em 139, agrupados abaixo. A atual dá o mesmo que o Windows nos **374**.

| Arquivos | Quem aceitava | O que foi estragado | Resposta do Windows | Regra |
|---|---|---|---|---|
| 14 | só nós | Quantidade de entradas, da minitabela ou da extensão, e início da extensão | 80030109 ao abrir | R18, R19 |
| 3 | só nós | Fim cortado | 80030109 ao abrir | R18, R19 |
| 9 | só o Windows | Ordem de bytes, versão, limite | Lê tudo | R1 |
| 27 | só o Windows | Fim cortado | Abre; 80030109 no meio da lista | R3, R23 |
| 22 | só o Windows | Irmãs e tipo da entrada | Abre; 80030109 no meio da lista (21) ou nenhum erro (1) | R24, R25 |
| 11 | só o Windows | Tabela de alocação, início da minitabela | Abre; nenhum erro (9), ou 80030109 ao listar (1) ou ao ler (1) | R3, R20 a R22 |
| 11 | os dois, com itens diferentes | Nome e tamanho do nome | 80030109 no meio da lista (10) ou nenhum erro (1) | R24 |
| 42 | os dois, mas só o Windows lia o fluxo | Minitabela (25), corte (9), tabela (5), início e tamanho do fluxo (3) | Nenhum erro | R8, R20 a R22 |

- **E7** `composto_estragado.py`, um campo por vez, outras sementes: sementes 91 e 93, 5.125 arquivos, **0 diferenças**.
- **E8** `composto_estragado.py --sorteados`, sementes 78 e 90: 6.450 arquivos com até 20 mudanças juntas, **0 diferenças**. `--cadeias`, sementes 83 e 94: 3.600 arquivos com fluxos em muitos trechos, **0 diferenças**.
- **E9** `composto_estragado.py --indice`: sementes 92 e 95, 222 arquivos de 7,5 MB com a extensão do índice estragada, **0 diferenças**.
- **E10** `composto_estragado.py --estavel`, semente 85, só o Windows: 1.240 arquivos lidos duas vezes. Reabrindo o arquivo, nenhuma resposta mudou. Sem reabrir, mudou 1. Lendo em pedaços de 512 bytes, mudaram 184.
- Códigos vistos no Windows: 80030050, 800300FA, 80030105 e 80030109 ao abrir o arquivo; 80030109 ao listar; 80030109 e 800300FC ao abrir fluxo ou pasta; 80030109 e 8000FFFF ao ler.

## Limites
- Arquivos com mais de 2 GB: não gravamos (R17), e a leitura não foi comparada com um arquivo desse tamanho.
- Diferença explicada: em fluxo com a cadeia quebrada, a resposta do Windows depende de como o programa lê (E10). A nossa é a da leitura do fluxo inteiro numa chamada só, com o arquivo recém-aberto, que não mudou ao repetir. Se um programa ler em pedaços, a camada que imitar a API terá de medir e seguir essas respostas.
- Diferença explicada: os tetos de R9, inclusive o fluxo em ciclo que se declara maior que o arquivo. Sem eles, um arquivo pequeno poderia pedir gigabytes.
- O código de erro do Windows não é devolvido: o comparador confere em qual item e operação o erro acontece, não o número.

## Critérios de aceite
- [x] Mesma árvore e mesmos bytes que o Windows nos arquivos do sistema de teste.
- [x] O Windows lê, lista e modifica o que gravamos, sem diferença.
- [x] Teste para cada requisito. O de R17 reserva 2 GB de memória virtual e só roda com `--ignored`.
- [ ] Fuzzing de 1 hora sem pânico.

## Revisão
- [x] Sem código ou pseudocódigo de terceiros
- [x] Sem nomes internos não documentados
- [x] Toda afirmação tem fonte conferida
- [ ] Revisão feita por uma pessoa
