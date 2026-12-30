# F02 · Executável PE (leitura)

| Campo | Valor |
|---|---|
| Estado | em revisão; implementação em `crates/formatos/src/pe.rs` |
| Analista | sessões assistidas por IA, 22 e 24/12/2026 |
| Revisor | pendente |
| Exceção da seção 4 usada? | não. Só foram lidos cabeçalhos e tabelas, nunca instruções |
| Depende de | nada |

## Objetivo
Ler de um `.exe`, `.dll` ou `.sys` tudo o que um carregador (N01) precisa: cabeçalhos, seções, exportações, importações, relocações e quais pedaços do arquivo vão para a memória.

## Fora do escopo
Carregar na memória, recursos (F03), assinatura digital, metadados .NET, TLS e tabelas de exceção. Executáveis de 16 bits são recusados.

## Fontes
- ["PE Format"](https://learn.microsoft.com/windows/win32/debug/pe-format), Microsoft Learn. Cabeçalhos, seções, exportações, importações, importações tardias e relocações lidos e conferidos em 24/12/2026. Nada divergiu.
- O que a página não diz veio de experimento com o Windows: o fim da tabela de importações (R8, por E6) e R13 a R15 (por E5).

## Comportamento

Números em little-endian. "Endereço" é sempre relativo à base da imagem.

- **R1** O arquivo começa com `MZ`. Em 0x3C está a posição da assinatura `PE\0\0`. Sem uma delas, é erro.
- **R2** Seguem 20 bytes: máquina (2), quantidade de seções (2), 12 bytes ignorados, tamanho do cabeçalho opcional (2) e características (2).
- **R3** O cabeçalho opcional começa com 0x10B (32 bits) ou 0x20B (64 bits). Outro valor é erro. Os campos ficam nas posições do quadro mesmo que o tamanho declarado seja menor; esse tamanho só diz onde começam as seções.

| Campo | 32 bits | 64 bits |
|---|---|---|
| Entrada | 16 | 16 |
| Base | 28, 4 bytes | 24, 8 bytes |
| Alinhamento na memória / no arquivo | 32 / 36 | 32 / 36 |
| Tamanho da imagem / dos cabeçalhos | 56 / 60 | 56 / 60 |
| Subsistema / opções de DLL | 68 / 70 | 68 / 70 |
| Quantidade de diretórios, no máximo 16 | 92 | 108 |
| Diretórios: endereço e tamanho | 96 | 112 |

- **R4** Depois do cabeçalho opcional vêm as seções, de 40 bytes: nome (8), tamanho na memória, endereço, tamanho no arquivo, posição no arquivo, 12 bytes ignorados e opções.
- **R5** Um endereço é achado no arquivo pelos trechos de R13. Endereço sem dados no arquivo é erro.
- **R6** Exportações (diretório 0): em 16 estão primeiro ordinal, quantidade de funções, quantidade de nomes e os endereços das tabelas de funções, nomes e índices. Função com endereço zero não existe. Um ordinal pode ter vários nomes.
- **R7** Exportação cujo endereço cai dentro do próprio diretório é encaminhada: ali está o texto `DLL.Nome`.
- **R8** Importações (diretório 1): descritores de 20 bytes, com lista de nomes em 0, nome da DLL em 12 e lista de endereços em 16, usada se a primeira for zero ou passar do tamanho da imagem. Termina no descritor sem DLL ou sem lista de endereços.
- **R9** Cada item da lista tem 4 ou 8 bytes. Com o bit mais alto ligado, é ordinal nos 16 bits baixos. Senão, aponta para uma dica de 2 bytes seguida do nome. Zero encerra.
- **R10** Importações tardias (diretório 13): descritores de 32 bytes, com opções em 0, nome da DLL em 4 e lista de nomes em 16. Com o bit 0 das opções desligado, os endereços são absolutos.
- **R11** Relocações (diretório 5): blocos com página (4), tamanho total (4) e itens de 2 bytes, com tipo nos 4 bits altos e deslocamento nos 12 baixos. Tipo 0 é preenchimento.
- **R12** Há limite de 65.536 funções, 1.048.576 nomes, 1.048.576 importações e 4.096 bytes por texto, para um arquivo hostil não consumir memória sem fim.

### Como o Windows põe o arquivo na memória
- **R13** Os cabeçalhos vão para o endereço zero. Cada seção vai do arquivo para o seu endereço, com o começo arredondado para baixo a 512 bytes e o fim para cima pelo alinhamento do arquivo, só até a última página da seção. Tamanho zero na memória quer dizer o tamanho no arquivo. Seção sem posição ou sem tamanho no arquivo é toda zero, e o que passa do fim do arquivo também.
- **R14** Com alinhamento na memória menor que 4096, a memória é cópia direta do arquivo, até o tamanho da imagem e no mínimo uma página. Cada seção tem de estar no arquivo na posição igual ao endereço e com tamanho na memória que não passe do tamanho no arquivo. ARM não aceita esse modo.
- **R15** O Windows recusa quando:
  - a máquina não combina com o tipo (32 bits: 0x14C e 0x1C4; 64 bits: 0x8664 e 0xAA64) ou falta a característica 0x0002;
  - a base não é múltipla de 64 KB, ou o cabeçalho opcional não está em posição múltipla de 4, não tem tamanho múltiplo de 8 ou tem menos de 64 bytes;
  - os alinhamentos não são potências de 2, o do arquivo é maior que o da memória ou é menor que 512 (só pode com os dois iguais, em R14);
  - os cabeçalhos têm tamanho zero (fora de R14) ou não são menores que a imagem, ou há mais de 96 seções;
  - fora de R14: não há seção, uma é vazia, não começa logo depois da anterior (arredondada pelo alinhamento) ou passa do fim da imagem;
  - uma seção passa de 4 GB no arquivo ou a **última** passa do fim do arquivo. Nas outras ele não confere.

`ler` continua aceitando arquivos que o Windows recusaria, para poder examiná-los. `mapa` aplica R13 a R15.

## Experimentos
- **E1** `pe_windows.py estrutura`: os 7.329 arquivos de `System32`, `drivers` e `SysWOW64` comparados com o `llvm-readobj`, somando 1.179.046 importações. Sem divergência; quatro DLLs de 16 bits são recusadas pelos dois.
- **E2** `pe_windows.py carregador`: 3.726 DLLs de 64 bits, 432.957 buscas por nome e ordinal. O endereço bate com o `GetProcAddress` em todas.
- **E3** `pe_windows.py encaminhadas`: as 4.916 exportações encaminhadas de 85 DLLs. Seguimos o texto `DLL.Nome` e comparamos com o endereço que o Windows dá. 94 não têm destino para nenhum dos dois. Diferença explicada: `ExplorerFrame.dll` #110 aponta para `SHUNIMPL.dll`, que se recusa a iniciar (erro 1114) e nós só mapeamos. `mscat32.dll` divergiu uma vez e não se repetiu em três novas rodadas.
- **E4** `pe_windows.py relocacoes`: as 30.766.796 relocações de 7.329 arquivos são as mesmas que o `llvm-readobj` lista. Em três rodadas que somam 5.321 imagens de 64 bits, aplicamos as nossas ao arquivo e comparamos com a imagem que o Windows montou, quase sempre fora da base. **0 diferenças não explicadas.** O que o próprio carregador escreve em outros pontos é contado à parte, e 43 módulos já em uso pelo processo foram pulados. A exceção é a `srmlib.dll`, só com código .NET: o Windows não a reloca (ver Limites).
- **E5** `pe_mapa.py`: cabeçalhos sorteados, com um ou mais campos trocados, dados a `CreateFileMapping` com `SEC_IMAGE`, sem executar nada. 2.300 arquivos (sementes 21 a 23), 1.052 recusados pelos dois, conteúdo igual byte a byte nos demais, **0 divergentes**. `--sistema`: 7.329 arquivos do Windows, 6 recusados pelos dois, **0 divergentes**. O arquivo sorteado sempre contém a tabela de seções inteira e não estraga os diretórios de relocações e .NET.
- **E6** `pe_mapa.py --importacoes`: 24 tabelas de importação montadas, com lista, nome e endereços ausentes ou fora da imagem. O Windows liga as mesmas que listamos, **0 divergentes**.

## Limites
- Tabela que continua na parte zerada de uma seção (que não está no arquivo) é erro para nós; o Windows a leria como zeros.
- Imagens de 32 bits têm as relocações conferidas com o `llvm-readobj`, não com a memória do Windows.
- Em E5, o Windows também recusa arquivos cuja tabela de relocações é inválida. `mapa` não olha relocações.
- Arquivo que termina antes do fim da tabela de seções é erro para nós; o Windows pode aceitar.
- Imagem só com código .NET (sinal 1 na posição 16 do cabeçalho .NET, diretório 14) não é relocada pelo Windows. O leitor lista as relocações mesmo assim; ignorá-las cabe ao carregador (N01).
- Assinatura obrigatória (opção 0x0080) não é conferida.

## Critérios de aceite
- [x] Lê todos os executáveis do sistema de teste.
- [x] Exportações iguais às do carregador.
- [x] Encaminhadas e relocações conferidas de forma independente.
- [x] Tolerâncias do mapeamento iguais às do Windows.
- [x] Teste para cada requisito.
- [ ] Fuzzing de 1 hora sem pânico.

## Revisão
- [x] Sem código ou pseudocódigo de terceiros
- [x] Sem nomes internos não documentados
- [x] Toda afirmação tem fonte conferida
- [ ] Revisão feita por uma pessoa
