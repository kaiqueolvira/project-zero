# N04 · Exceções estruturadas (x64)

| Campo | Valor |
|---|---|
| Estado | rascunho, primeira etapa implementada; código em `crates/dlls/kernel32` (`excecoes.rs`, `desenrolar.rs`) e `crates/plataforma` (`faltas.rs`) |
| Analista | sessão assistida por IA, 22/12/2026 |
| Revisor | pendente |
| Exceção da seção 4 usada? | não |
| Depende de | N01 |

## Objetivo
Um programa em C ou C++ captura erros do processador e exceções próprias no Linux com o mesmo resultado que no Windows.

## Fora do escopo desta etapa
Tabelas de desenrolar criadas em tempo de execução, depuradores, relatório de erros do sistema e programas de 32 bits.

## Fontes
- "x64 exception handling", "Structured Exception Handling" e páginas das funções citadas, Microsoft Learn.
- Escrita de conhecimento prévio; **falta conferir com as páginas na revisão**.
- Experimentos em `testes/programas`: `excecoes.c`, `excecoes_cpp.cpp`, `fatal.c` e `desenrolar.c`, no Windows 11 Pro 10.0.26300, em 22/12/2026. Só entrada e saída foram observadas; nenhum binário foi desmontado.

## Comportamento
### Registro da exceção
- **R1** `RaiseException`: das opções só fica o bit 0, somado a 0x80; no máximo 15 parâmetros. Exceção lançada dentro de um filtro soma 0x10.
- **R2** Continuar uma exceção que não permite: nova exceção 0xc0000025, opções 0x81, sem registro anterior.
- **R3** Erros do processador:

| Causa | Código | Parâmetros |
|---|---|---|
| Endereço inválido | 0xc0000005 | 0 leitura, 1 gravação ou 8 execução; endereço |
| Endereço fora do formato permitido | 0xc0000005 | 0; -1 |
| Divisão por zero e estouro de divisão | 0xc0000094 e 0xc0000095 | nenhum |
| Instrução ilegal e privilegiada | 0xc000001d e 0xc0000096 | nenhum |
| `int3` (o endereço é o da instrução) | 0x80000003 | 0 |
| Passo a passo | 0x80000004 | nenhum |
| Ponto flutuante SSE | 0xc000008e, 90, 91 ou 93 | 0; MXCSR |
| Pilha esgotada | 0xc00000fd | 1; endereço |

- **R4** Zero ou estouro é decidido lendo o divisor. Quando ele está em `ah`, `ch`, `dh` ou `bh`, o Windows olha o registrador inteiro de mesmo número (`rsp`, `rbp`, `rsi`, `rdi`), e nós também.

### Procura e desenrolar
- **R5** Ordem: tratadores vetoriais, tratadores das funções da mais interna para fora, filtro geral. Depois de um "continuar", rodam os vetoriais de continuação.
- **R6** Sem ninguém para tratar, o processo termina com o código da exceção, sem `atexit`. `abort` e `int 0x29` terminam com 0xc0000409, sem passar por tratadores.
- **R7** No epílogo de função com registrador de quadro, o quadro informado é o topo final menos 8; sem ele, é o topo inicial. Só há epílogo se a função, ou alguma mãe na cadeia, tem códigos de desenrolar.
- **R8** O limite do prólogo é avaliado em cada função da cadeia. Vale a última para decidir se o tratador é chamado.
- **R9** A gravação longa de registrador (código 5) não informa o lugar em que ele foi salvo.
- **R10** `RtlCaptureContext` marca as opções 0x10000f.

## Escolhas nossas, provisórias
- Falha dentro das nossas próprias funções encerra o processo em vez de virar exceção. No Windows, passar um ponteiro ruim a algumas funções é capturável.
- Ao continuar depois de erro do processador, a metade alta dos registradores YMM não é restaurada.
- Não há janela nem relatório de erro.

## Critérios de aceite
- [x] `excecoes.c` (códigos, parâmetros, filtros, finais, `longjmp`, vetoriais) com saída idêntica.
- [x] `excecoes_cpp.cpp` (`throw`, `catch`, destrutores, relançar) com saída idêntica.
- [x] `fatal.c`: mesmo código de saída nos encerramentos por erro.
- [x] `desenrolar.c`: 1 milhão de funções sorteadas, comparadas no próprio Windows com o nosso desenrolador, sem diferença; 6 mil também no Linux.
- [ ] Tabelas criadas em tempo de execução.
- [ ] Ponteiro ruim passado às nossas funções.
- [ ] Fontes conferidas e spec revisada por uma pessoa.
