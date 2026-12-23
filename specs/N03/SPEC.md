# N03 · Heap

| Campo | Valor |
|---|---|
| Estado | rascunho, primeira etapa implementada; código em `crates/dlls/kernel32` (`blocos.rs`, `heap.rs`, `globais.rs`) |
| Analista | sessão assistida por IA, 23/12/2026 |
| Revisor | pendente |
| Exceção da seção 4 usada? | não |
| Depende de | N01, N04 |

## Objetivo
Programas alocam, realocam e liberam memória com várias threads, e o uso errado de um bloco derruba o programa como no Windows.

## Fora do escopo desta etapa
- `HeapSummary`, `RtlHeap*`, heaps executáveis e as opções de depuração do sistema.
- Efeito de `GMEM_DISCARDABLE` sob falta de memória: o bloco só é descartado a pedido.

## Fontes
- "Heap Functions", "Global and Local Functions" e páginas das funções citadas, Microsoft Learn.
- Escrita de conhecimento prévio; **falta conferir com as páginas na revisão**.
- Alocador: TLSF, algoritmo publicado por Masmano, Ripoll, Crespo e Real em 2004. Escrito a partir da ideia, sem consultar outra implementação.
- Experimentos no Windows 11 Pro 10.0.26300, em 23/12/2026: `heap.c`, `moveis.c`, `transicoes.c` e `heap_threads.c`, em `testes/programas`. Só entrada e saída foram observadas.

## Comportamento
### Heaps
- **R1** O handle é múltiplo de 0x10000. `HeapCreate` ignora opções desconhecidas e aceita máximo menor que o inicial. Tamanho impossível: nulo e erro 8.
- **R2** Heap com máximo recusa blocos acima de 0xfeff8 bytes: erro 8.
- **R3** `GetProcessHeaps` devolve o total, mesmo que não caiba, com o do processo primeiro e os outros por ordem de criação.
- **R4** `HeapDestroy(0)` dá certo. No heap do processo: 0 e erro 6. Handle destruído ou inválido, em qualquer função: exceção 0xc0000005 de leitura em handle + 0x10. `HeapQueryInformation` é a exceção: 0 e erro 998.
- **R5** `HeapLock` é recursivo. `HeapUnlock` devolve 1 até para quem não é o dono. Outra thread espera, menos com a opção 1 (sem trava).

### Blocos
- **R6** Alinhados a 16. `HeapSize` devolve o tamanho pedido, inclusive zero.
- **R7** Sem memória: nulo e erro 8. Com a opção 4, na chamada ou na criação do heap, também lança 0xc0000017 com um parâmetro: o tamanho pedido mais 16, arredondado para 16.
- **R8** `HeapReAlloc` com 0x10 não muda o bloco de lugar: se não couber, nulo e erro 8. Bloco nulo: nulo e erro 0, sem exceção.
- **R9** `HeapFree(0)` dá certo. `HeapValidate` de endereço ruim: 0; de endereço que não pode ser lido: 0 e erro 998.
- **R10** Opções desconhecidas são ignoradas.

### Corrupção
- **R11** Liberar, medir ou realocar um endereço que não é bloco em uso, ou cujo cabeçalho foi estragado: exceção 0xc0000374, opções 0x81. `__except` e o filtro geral não a recebem, só os tratadores vetorados. Se um deles mandar continuar, a função devolve 0 com erro 87. Senão, o processo termina com esse código.
- **R12** Isso vale com ou sem `HeapEnableTerminationOnCorruption`.
- **R13** Gravar além do bloco até alcançar o seguinte é detectado ao liberar qualquer um dos dois. Um byte a mais, dentro da folga, não é.
- **R14** Bloco grande liberado duas vezes: 0xc0000005, porque a memória já foi devolvida.

### Percorrer e configurar
- **R15** `HeapWalk` começa com endereço nulo e devolve primeiro o trecho (marca 1), depois os blocos: em uso com marca 4, livres com 0, e os grandes por último. No fim: 0 e erro 259. O tamanho é o pedido.
- **R16** `HeapSetInformation`: classe 0 só aceita o valor 2; outro, erro 31; menos de 4 bytes, 122; em heap sem trava ou com máximo, 87. Classe 3 exige versão 1 e 8 bytes, senão 87.
- **R17** `HeapQueryInformation` classe 0: 2 no heap do processo, 0 em heap novo. Espaço menor que 4: erro 122 e o tamanho necessário. Classe desconhecida: 87.

### `Global*` e `Local*`
- **R18** Opções aceitas: 0x7f72 em `Global`, 0x0f72 em `Local`. Fora disso: 0 e erro 87. Bloco `Global` fixo de tamanho zero tem um byte.
- **R19** Sem a opção 2, o handle é o endereço, um bloco comum do heap do processo. Com ela, o handle termina em 8 e guarda o endereço dos dados. Há no máximo 65.536; depois, erro 8.
- **R20** Medir e consultar opções aceitam também o endereço dos dados. `*Handle` só aceita esse endereço: o próprio handle móvel derruba com 0xc0000374.
- **R21** O contador de travas para em 255. Destravar: 1 se ainda há travas; 0 com erro 0 na última; 0 com erro 158 se não havia. Em bloco fixo, `GlobalUnlock` devolve 1 e `LocalUnlock`, 0 com erro 158.
- **R22** As opções consultadas têm o contador, 0x4000 se descartado e 0x100 se descartável, que `LocalFlags` mostra como 0xf00. `GlobalFlags` mostra também 0x2000.
- **R23** Descartável é 0x100 para `GlobalAlloc` e qualquer bit de 0xf00 para `LocalAlloc`.
- **R24** `*ReAlloc` com 0x80 só muda as opções, sem mexer no tamanho nem em 0x2000. Sem 0x80, as opções de descartável dão erro 87. `GlobalReAlloc` com 0x82 em bloco fixo cria um handle para o mesmo bloco; `LocalReAlloc` o devolve como está.
- **R25** `*ReAlloc` de móvel para zero bytes, com a opção 2 e sem travas, descarta o bloco. Travado ou sem a opção 2: nulo, sem anotar erro. Se já estava descartado, devolve o handle.
- **R26** Móvel travado só muda de lugar com a opção 2. Fixo, idem.
- **R27** Handle nulo: `*Lock` devolve 0 sem erro; `*ReAlloc`, erro 8; `*Size`, erro 6; `*Flags` e `*Handle`, erro 6 em `Global` e 998 em `Local`. Handle já liberado: erro 6. Travar descartado: erro 157.

## Diferenças conhecidas
- **D1** Em bloco fixo que vira móvel, o Windows liga 0x2000 em cerca de metade das vezes, ao acaso, qualquer que seja a opção da criação. Aqui fica sempre desligado. Os testes ignoram só esse bit, só nesse caso.
- **D2** Crescer sem mudar de lugar depende da vizinhança. O Windows às vezes recusa até encolher bloco fixo; aqui encolher sempre dá certo.
- **D3** Liberar um bloco no heap errado é detectado nos dois. No Windows, o código alterna entre 0xc0000374 e 0xc0000005; aqui é sempre o primeiro.
- **D4** Num heap com muitos blocos iguais, `HeapSize` de um endereço ruim no Windows às vezes devolve um número qualquer. Aqui sempre derruba.
- **D5** `HeapWalk` não mostra partes reservadas sem uso (marca 2), porque aqui a memória já nasce pronta. A sobra (`cbOverhead`) e a ordem dos blocos são nossas.
- **D6** No Windows, um heap novo passa sozinho ao modo 2 depois de muitos blocos iguais. Aqui ele só muda a pedido.
- **D7** O maior bloco de um heap com máximo não é exatamente o mesmo.

## Critérios de aceite
- [x] `heap.c`: criação, blocos, percurso, `Global*`, `Local*` e 26 usos errados, com saída e código de saída idênticos.
- [x] `transicoes.c`: `*ReAlloc` em cada estado, com cada opção, sem diferença em 11 mil casos.
- [x] `moveis.c`: 20 sorteios de 6 mil operações sem diferença; quatro ficam na suíte.
- [x] `heap_threads.c`: 1, 8 e 32 threads trocando blocos entre si, com o conteúdo conferido, sem erro e sem bloco perdido.
- [ ] Fontes conferidas e spec revisada por uma pessoa.
