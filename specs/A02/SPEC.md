# A02 · Processos, threads e ambiente

| Campo | Valor |
|---|---|
| Estado | rascunho, primeira etapa (threads) implementada; código em `crates/dlls/kernel32` (`thread.rs`, `objetos.rs`, `sincronia.rs`, `por_thread.rs`) e `crates/plataforma` (`espera.rs`) |
| Analista | sessão assistida por IA, 22/12/2026 |
| Revisor | pendente |
| Exceção da seção 4 usada? | não |
| Depende de | N01, N04 |

## Objetivo
Um programa com várias threads roda no Linux com os mesmos retornos, códigos de erro e resultados que no Windows.

## Fora do escopo desta etapa
Criar processos, pipes, mudar o ambiente, fibras, grupos de threads (thread pool), temporizadores, chamadas assíncronas à thread (APC) e `TerminateThread`.

## Fontes
- Páginas das funções citadas, "Synchronization" e "Processes and Threads", Microsoft Learn.
- Escrita de conhecimento prévio; **falta conferir com as páginas na revisão**.
- Experimentos em `testes/programas`: `threads.c`, `threads_cpp.cpp` e `fatal.c`, no Windows 11 Pro 10.0.26300, em 22/12/2026.

## Comportamento
### Threads
- **R1** O código é 259 enquanto a thread executa. O handle continua válido depois do fim.
- **R2** `SuspendThread` e `ResumeThread` devolvem a contagem anterior; retomar thread terminada dá 0.
- **R3** Prioridades aceitas: -15, -2 a 2 e 15; outra dá erro 87. Abrir identificador inexistente: 87.
- **R4** No fim da thread, primeiro vêm os avisos de `Fls`, depois os do TLS com motivo 3. No começo, motivo 2.
- **R5** `FlsFree` avisa os valores de todas as threads vivas. `TlsFree` zera os valores em todas.
- **R6** `ExitThread` na principal não encerra o processo enquanto houver outra. `ExitProcess` em qualquer thread encerra tudo. Exceção não tratada em qualquer thread encerra o processo.

### Espera
- **R7** Resultados: 0 mais a posição; 0x80 mais a posição se o mutex foi abandonado; 0x102 no prazo; -1 em erro. Esperando todos, um mutex abandonado dá 0x80, sem posição.
- **R8** Esperar por todos não consome nada enquanto faltar um. Handle repetido: 87 ao esperar todos, aceito ao esperar um.
- **R9** Zero ou mais de 64 handles: 87. Handle inválido ou de outro tipo: 6.

### Eventos, mutex e semáforos
- **R10** Evento automático libera uma espera por aceso; o manual fica aceso.
- **R11** O mutex é recursivo. Soltar sem ser dono: 288.
- **R12** Semáforo: passar do máximo dá 298 e não muda nada; soma ou limites inválidos, 87.
- **R13** Criar com nome existente abre o mesmo e deixa o último erro 183; se for de outro tipo, falha com 6. Abrir nome ausente: 2. Os nomes diferenciam maiúsculas. `\` no nome: 3.

### Travas leves
- **R14** Seção crítica: trava em -1 e recursão em 0 quando livre; o dono é o identificador da thread.
- **R15** Prazo esgotado em condição ou em `WaitOnAddress`: erro 1460, com a trava retomada. Tamanho que não seja 1, 2, 4 ou 8: 87.
- **R16** Início único: função que falha deixa tudo como antes; conferir antes do fim dá 31; valor com os dois bits baixos ligados, 87.

## Escolhas nossas, provisórias
- `SuspendThread` só funciona em thread que ainda não começou ou na própria. Nas outras, falha com erro 120; no Windows, funciona.
- A prioridade é guardada, mas não muda quem executa.
- Os nomes só valem dentro do processo.
- Quem espera há mais tempo é atendido primeiro; o Windows não promete ordem.
- As funções `...Ex` ignoram o pedido de espera com alerta, porque ainda não há APC.

## Critérios de aceite
- [x] `threads.c` com saída idêntica à do Windows.
- [x] `threads_cpp.cpp` (`std::thread`, `mutex`, `condition_variable`, `future`, `thread_local`) com saída idêntica.
- [x] Encerramento do processo com threads vivas, com o mesmo código.
- [ ] Um programa inicia outro e lê sua saída.
- [ ] Suspender thread em execução.
- [ ] Fontes conferidas e spec revisada por uma pessoa.
