# A04 · Console

| Campo | Valor |
|---|---|
| Estado | rascunho, primeira etapa implementada; código em `crates/dlls/kernel32` (`console.rs`, `tela.rs`, `vidro.rs`, `teclado.rs`) e `crates/plataforma` (`terminal.rs`) |
| Analista | sessão assistida por IA, 23/12/2026 |
| Revisor | pendente |
| Exceção da seção 4 usada? | não |
| Depende de | A02 |

## Objetivo
Programas interativos de console funcionam num terminal do Linux: escrevem, desenham, leem linhas e teclas e tratam Ctrl+C com os mesmos resultados do Windows.

## Fora do escopo desta etapa
- `CreatePseudoConsole` e a família dele: é a segunda etapa.
- Um console partilhado de verdade entre processos (ver D1).
- Mouse, menus, fontes, atalhos (`SetConsoleHistoryInfo`, aliases) e seleção de texto.
- Funções de console da biblioteca C (`_getch`, `_cputs`), que são da A07.

## Fontes
- "Console Reference", "Console Virtual Terminal Sequences" e páginas das funções citadas, Microsoft Learn; ECMA-48 para as sequências.
- Escrita de conhecimento prévio; **falta conferir com as páginas na revisão**.
- Páginas de código 437, 850 e 1252: tabelas públicas de mapeamento para Unicode, geradas com a biblioteca do Python.
- Experimentos no Windows 11 Pro 10.0.26300, em 23/12/2026, com `testes/programas/console.c` dentro de um pseudoconsole de 120x30 (`testes/diferencial/terminal.py`). Só entrada e saída foram observadas.

## Comportamento
### Handles
- **R1** `CONOUT$` e `CONIN$` abrem com qualquer acesso, inclusive zero, sem diferenciar maiúsculas, e aceitam espaço ou `:` no fim. `CON` só para leitura é a entrada, e só para gravação, a saída; com os dois ou nenhum, erro 87. Com pasta ou extensão, são nomes comuns.
- **R2** Falta de acesso dá erro 5, e só depois vem o tipo errado, com erro 6. `GetFileType` devolve 2.
- **R3** Escrever ou ler texto num handle que não é de console: erro 1.

### Modos e páginas de código
- **R4** Saída: só os bits 0x1f; outro dá erro 87 e nada muda. Começa em 7.
- **R5** Entrada: começa em 0x1f7. Pedir qualquer bit de 0x160 liga também o 0x80. Eco sem leitura por linha, ou bit acima de 0x3ff, dá erro 87, **mas o modo muda assim mesmo**.
- **R6** As páginas de entrada e de saída são separadas. Página desconhecida: erro 87.

### Tela
- **R7** Cor aceita os bits 0xdcff; os bits de caractere largo são ignorados e o 0x2000 dá erro 87. Cursor de tamanho fora de 1 a 100, ou posição fora da tela: erro 87.
- **R8** Sem sequências (modo 3), encher a linha já passa para a de baixo. Com sequências (modo 7), a passagem espera o próximo caractere.
- **R9** Sem passar de linha (modo sem o bit 2), o texto volta à coluna em que o trecho começou.
- **R10** Preencher, escrever ou ler caracteres e cores atravessa as linhas e para no fim da tela, com a contagem real. Começar fora da tela: `Write*` dá erro 87; `Fill*` e `Read*` dão certo com zero itens, e `Read*` zera o espaço de quem chamou.
- **R11** Caractere largo ocupa duas células. Lê-lo como texto devolve um caractere; como célula, dois, com as marcas 0x100 e 0x200. Sobrepor metade dele transforma a outra em espaço.
- **R12** `ReadConsoleOutput`: canto negativo ou começo além da tela, erro 87; retângulo invertido ou sem espaço, erro 1. `WriteConsoleOutput`: os três primeiros dão erro 87, mas começar além da tela dá certo sem escrever. O retângulo volta com o que foi feito.
- **R13** `ScrollConsoleScreenBuffer` copia a origem, corta no destino e preenche só o que ficou descoberto.
- **R14** `SetConsoleScreenBufferSize` menor que a janela: erro 87. Maior, só acrescenta espaço. Já mudar a janela muda a tela junto e refaz as linhas.
- **R15** Uma linha que continuava na de baixo deixa de continuar quando recebe um fim de linha, ou quando `FillConsoleOutputCharacter` ou a rolagem preenche a última coluna. Apagar por sequência não muda isso.
- **R16** Ao estreitar, o que não cabe some por cima, um texto por vez, até chegar ao do cursor.

### Sequências
- **R17** Movimento, apagar, inserir, rolar, região, cores de 16, 256 e 24 bits, tela alternativa, título, tabulação, desenho de linhas, repetição e perguntas (`CSI 6n`, `5n`, `c`, `18t`) dão o resultado medido em `console.c sequencias`.
- **R18** Lidas como cor antiga, as 256 cores e as de 24 bits viram a mais próxima das 16 por uma tabela medida; nas de 24 bits só contam 3 bits de vermelho, 3 de verde e 2 de azul.
- **R19** Uma sequência pode chegar em pedaços, em várias gravações. Um caractere UTF-8 também.

### Entrada
- **R20** Leitura por linha: setas, Home, End, Ctrl com elas, Insert, Delete, Esc, Ctrl+Backspace, F1, F3, F8, Page Up e Page Down editam a linha ou buscam as anteriores, guardando até 50 sem repetir a última.
- **R21** O que não coube no pedido fica para a próxima leitura. Pedir zero caracteres: erro 35.
- **R22** `ReadFile` devolve zero bytes quando a linha começa com Ctrl+Z; `ReadConsoleA` não.
- **R23** Sem leitura por linha, devolve o que houver assim que houver um caractere.
- **R24** Uma tecla que repete a última da fila, posta sozinha, aumenta a contagem dela. Nas formas `A`, cada byte do caractere vira um evento.
- **R25** Esperar pelo handle de entrada termina quando há qualquer evento na fila.
- **R26** Mudar a janela ou a tela gera um evento de tamanho; o pedido `CSI 8 t` gera dois.

### Ctrl+C e Ctrl+Break
- **R27** Os tratadores são chamados do último para o primeiro, em outra thread, até um devolver verdadeiro. Se nenhum tratar, o processo termina com 0xc000013a.
- **R28** Quem estava lendo recebe sucesso, zero caracteres e erro 995. Da tecla, só o evento de soltar chega à fila.
- **R29** `SetConsoleCtrlHandler(0, 1)` ignora só o Ctrl+C. Tirar um tratador que não existe: erro 87. O aviso chega a todos os processos do terminal.
- **R30** Depois de `FreeConsole`, tudo dá erro 6. Chamá-la de novo dá certo.

## Escolhas nossas
- O console é um modelo em memória, e só as células que mudaram vão ao terminal. O que rola para fora entra no histórico dele.
- Mostrar outra tela usa a tela alternativa do terminal. O texto que já estava lá volta depois.
- O terminal só entra em modo cru quando o programa usa a entrada, e volta ao normal no fim.
- Sem terminal (saída em arquivo ou pipe), nada disso é usado.

## Diferenças conhecidas
- **D1** Cada processo tem o próprio modelo do console. Pai e filho escrevem e leem no mesmo terminal, um de cada vez, mas um não vê os modos, o título, a fila nem as células que o outro mudou. Para o Windows, tudo isso é um só. `GetConsoleProcessList` só conta o próprio.
- **D2** O que já estava no terminal antes do programa aparece como vazio para `ReadConsoleOutput`.
- **D3** Das páginas de código, só convertemos 437, 850, 1252, 28591 e UTF-8. As outras são aceitas, mas os caracteres acima de 0x7f viram `?`. A lista das aceitas não foi conferida uma por uma: medimos 437, 850, 932, 1252, 65000 e 65001.
- **D4** Eventos de mouse e de foco não chegam.
- **D5** Um caractere largo na última coluna, com a passagem de linha desligada, trava o console do Windows. Não imitamos isso.
- **D6** As teclas chegam pelo terminal, então o número físico é o do teclado americano, e combinações que o terminal não envia não existem. O Windows usa o teclado ativo na sessão: com um teclado em português ligado, `console:teclas` difere no `ç` e na tecla ao lado (visto em 24/12/2026). Para comparar, o teclado ativo precisa ser o americano.
- **D7** `GetConsoleWindow` devolve zero: não há janela própria.
- **D8** `GetLargestConsoleWindowSize` devolve o tamanho atual da janela. No Windows, depende do monitor.
- **D9** O pedido para mudar o tamanho da janela depende de o terminal aceitá-lo; para o programa, ele sempre dá certo.

## Critérios de aceite
- [x] `console.c`: saída idêntica nos 13 modos, com cerca de 3.900 linhas comparadas.
- [x] Programa interativo num terminal de verdade (tmux 3.4): leitura de linha com correção, segunda tela, setas, cores, histórico e Ctrl+C.
- [x] Pai e filho no mesmo terminal, com o Ctrl+C terminando só o filho.
- [x] O desenho mandado ao terminal refaz a mesma tela em 3 mil passos sorteados.
- [ ] `CreatePseudoConsole`.
- [ ] Fontes conferidas e spec revisada por uma pessoa.
