# F06 · Arquivo composto OLE (leitura)

| Campo | Valor |
|---|---|
| Estado | em revisão; implementação em `crates/formatos/src/composto.rs` |
| Analista | sessão assistida por IA, 22/12/2026 |
| Revisor | pendente |
| Exceção da seção 4 usada? | não |
| Depende de | nada |

## Objetivo
Listar e ler as pastas e os fluxos de arquivos compostos, usados por `.msi`, `.doc` e `.xls` antigos e outros.

## Fora do escopo
Gravação, conjuntos de propriedades e o conteúdo dos fluxos (tabelas do `.msi`, texto do `.doc`).

## Fontes
- [MS-CFB], Microsoft Open Specifications. Escrita de conhecimento prévio; **falta conferir com o documento na revisão**. O layout foi validado por E1.

## Comportamento

Números em little-endian. O arquivo é dividido em setores; o setor `n` fica na posição `(n + 1) × tamanho do setor`.

| Posição | Tamanho | Campo do cabeçalho |
|---|---|---|
| 0x00 | 8 | `D0 CF 11 E0 A1 B1 1A E1` |
| 0x1A | 2 | Versão: 3 ou 4 |
| 0x1C | 2 | 0xFFFE |
| 0x1E / 0x20 | 2 / 2 | Expoentes do setor (9 na versão 3, 12 na 4) e do minissetor (6) |
| 0x2C | 4 | Quantidade de setores da tabela de alocação |
| 0x30 | 4 | Primeiro setor da lista de entradas |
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

## Experimentos
- **E1** `composto_windows.py`: 180 arquivos (instaladores e caches de miniaturas), 7.084 itens e 817 MB de conteúdo comparados com a API de armazenamento. **0 divergentes** em nomes, classes, datas e conteúdo. Outros 50 foram recusados pelos dois, e 18 maiores que 100 MB foram pulados.

## Dúvidas abertas
- Arquivos com mais de 2 GB e trava de intervalo.
- O que o Windows aceita de arquivos levemente corrompidos.
- Quantos dos arquivos comparados eram da versão 4.

## Critérios de aceite
- [x] Mesma árvore e mesmos bytes que o Windows nos arquivos do sistema de teste.
- [ ] Teste para cada requisito (faltam R2 e R7).
- [ ] Fuzzing de 1 hora sem pânico.

## Revisão
- [x] Sem código ou pseudocódigo de terceiros
- [x] Sem nomes internos não documentados
- [ ] Toda afirmação tem fonte conferida
- [ ] Revisão feita por uma pessoa