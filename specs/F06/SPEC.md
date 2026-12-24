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
- [MS-CFB], Microsoft Open Specifications, seções 2.1 a 2.9, 4 e 5. Lidas e conferidas em 24/12/2026: nada divergiu nos requisitos de leitura.
- A ordem dos nomes (R12) saiu de E3. O documento cita o Unicode 5.0 com exceções; o par U+1FFC→U+1FF3, que o Windows usa, não está entre elas.

## Comportamento

Números em little-endian. O arquivo é dividido em setores; o setor `n` fica na posição `(n + 1) × tamanho do setor`.

| Posição | Tamanho | Campo do cabeçalho |
|---|---|---|
| 0x00 | 8 | `D0 CF 11 E0 A1 B1 1A E1` |
| 0x18 | 2 | Versão menor, 0x3E |
| 0x1A | 2 | Versão: 3 ou 4 |
| 0x1C | 2 | 0xFFFE |
| 0x1E / 0x20 | 2 / 2 | Expoentes do setor (9 na versão 3, 12 na 4) e do minissetor (6) |
| 0x28 | 4 | Quantidade de setores de entradas; zero na versão 3 |
| 0x2C | 4 | Quantidade de setores da tabela de alocação |
| 0x30 | 4 | Primeiro setor da lista de entradas |
| 0x34 | 4 | Número de transação |
| 0x38 | 4 | Limite dos fluxos pequenos, 4096 |
| 0x3C / 0x40 | 4 / 4 | Primeiro setor e quantidade da minitabela |
| 0x44 / 0x48 | 4 / 4 | Primeiro setor e quantidade da extensão do índice |
| 0x4C | 436 | Os 109 primeiros setores da tabela de alocação |

- **R1** Assinatura, versão, ordem de bytes ou expoentes diferentes do quadro são erro.
- **R2** Cada setor de extensão do índice traz números de setores da tabela e, na última posição, o próximo da extensão.
- **R3** A tabela de alocação diz, para cada setor, o seguinte da cadeia. 0xFFFFFFFE encerra. Ciclo ou setor fora do arquivo é erro.
- **R4** Cada entrada tem 128 bytes: nome UTF-16 (64), tamanho do nome em bytes com terminador (2), tipo (1: 1 pasta, 2 fluxo, 5 raiz), cor (1), irmã à esquerda, irmã à direita e filha (4 cada), classe (16), estado (4), criação e alteração (8 cada), primeiro setor (4) e tamanho (8).
- **R5** A raiz é a entrada 0. As filhas de uma pasta formam uma árvore pelas irmãs; 0xFFFFFFFF é ausência. Entrada visitada duas vezes é erro.
- **R6** Fluxo menor que o limite fica em minissetores de 64 bytes dentro do fluxo da raiz, encadeados pela minitabela. Os demais usam setores comuns.
- **R7** Na versão 3, só os 32 bits baixos do tamanho valem.
- **R8** Fluxo cuja cadeia acaba antes do tamanho é erro ao ler, sem impedir a leitura dos outros.
- **R9** Mais de 256 pastas aninhadas é erro. É limite nosso, contra arquivo hostil.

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
- **E6** `composto_estragado.py`, sementes 1 e 2: 374 arquivos com um campo trocado ou o fim cortado. Em 235 o resultado foi o mesmo, e em 139 um dos dois aceitou mais que o outro. **Em nenhum os dois leram conteúdos diferentes.** O Windows ignora a ordem de bytes e lista parte de árvores e tabelas quebradas; nós ignoramos a contagem de setores de entradas, da minitabela e da extensão.

## Limites
- Arquivos com mais de 2 GB: não gravamos (R17), e a leitura não foi comparada com um arquivo desse tamanho.
- O Windows aceita mais arquivos estragados do que nós (E6). São diferenças conhecidas, não explicadas campo a campo. Ele lista até onde consegue; nós recusamos o arquivo inteiro quando o cabeçalho, a tabela ou a árvore não fecham.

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
