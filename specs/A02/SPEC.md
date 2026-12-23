# A02 · Processos, threads e ambiente

| Campo | Valor |
|---|---|
| Estado | rascunho, etapas 1 (threads) e 2 (processos, pipes e ambiente) implementadas; código em `crates/dlls/kernel32` (`thread.rs`, `objetos.rs`, `sincronia.rs`, `por_thread.rs`, `criacao.rs`, `canais.rs`, `ambiente.rs`) e `crates/plataforma` (`espera.rs`, `processos.rs`) |
| Analista | sessão assistida por IA, 22/12/2026 |
| Revisor | pendente |
| Exceção da seção 4 usada? | não |
| Depende de | N01, N04 |

## Objetivo
Um programa com várias threads, ou que abre outros programas e conversa com eles, roda no Linux com os mesmos retornos, códigos de erro e resultados que no Windows.

## Fora do escopo destas etapas
Pipes com nome, grupos de processos (jobs), abrir `.bat`, consoles (ver [A04](../A04/SPEC.md)), fibras, grupos de threads (thread pool), temporizadores, chamadas assíncronas à thread (APC) e `TerminateThread`.

## Fontes
- Páginas das funções citadas, "Synchronization" e "Processes and Threads", Microsoft Learn.
- Escrita de conhecimento prévio; **falta conferir com as páginas na revisão**.
- Experimentos em `testes/programas`: `threads.c`, `threads_cpp.cpp`, `fatal.c` e `processos.c`, no Windows 11 Pro 10.0.26300, em 22/12/2026.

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

### Criar processos
- **R17** Com o nome do programa em separado, não há procura nem extensão automática. Ausente: 2; pasta ausente ou nome vazio: 3. Nenhum nome, linha vazia, `""` ou espaço no começo: 87.
- **R18** Só com a linha: o nome acaba no espaço ou na aspa final. Sem aspas, tenta até cada espaço, do menor para o maior. Sem ponto no último trecho, acrescenta `.exe`.
- **R19** A procura segue a ordem: pasta do programa que chama, pasta atual, pastas do sistema, `PATH`. A pasta atual é pulada se existir a variável `NoDefaultCurrentDirectoryInExePath`. Nome com pasta só vale a partir da atual. Nada achado: 2.
- **R20** O primeiro achado vale, mesmo que não sirva. Pasta: 5. Arquivo vazio, ou que não é programa e não termina em `.exe`: 193. Outro `.exe` que não é programa: 216.
- **R21** O filho recebe a linha como foi dada, com uma exceção: se o nome tem espaço e veio sem aspas, elas são acrescentadas. Sem linha, ela é o nome dado, entre aspas.
- **R22** Pasta inicial ausente ou que é arquivo: 267; vazia: 123.
- **R23** O código de saída tem 32 bits. Encerrar processo já terminado: erro 5. Handle de thread onde se pede processo, ou o contrário: 6. Abrir identificador inexistente: 87.
- **R24** Criado suspenso, o programa só começa quando a contagem da thread principal chega a zero.

### Herança e canais padrão
- **R25** Um handle passa ao filho, com o mesmo número, se for herdável e a herança for pedida. Com lista, só os que estão nela; lista sem pedir herança: 87.
- **R26** Sem herança e sem canais indicados, o filho recebe cópias dos três canais padrão do pai. Com canais indicados, recebe os números como estão; eles só funcionam se tiverem sido herdados.
- **R27** Fechar handle protegido falha com 6. `DuplicateHandle` define a herança do novo sem olhar a do antigo.
- **R28** `GetStartupInfoW` devolve o que o pai passou, inclusive os bytes reservados à biblioteca C. Título padrão: o nome do programa como foi dado ou, só com a linha, o caminho completo.

### Pipes
- **R29** Ler devolve o que houver, sem esperar completar. Sem quem grave, primeiro sai o que restou, depois vem o erro 109. Gravar sem quem leia: 232. Usar a ponta errada: 5.
- **R30** `PeekNamedPipe` não consome nada. O "resto da mensagem" é zero menos o que foi lido.

### Ambiente
- **R31** Os nomes não diferenciam maiúsculas, e trocar o valor mantém a grafia do nome. Nome vazio, ou com `=` depois da primeira posição: 87. Ausente: 203. Valor vazio é aceito, e apagar o que não existe dá certo.
- **R32** Espaço insuficiente: devolve o tamanho necessário, com o zero, e deixa o destino vazio.
- **R33** O bloco sai em ordem de nome. Um bloco dado pelo pai chega ao filho na ordem em que veio; item sem `=` faz a criação falhar com 87.
- **R34** `ExpandEnvironmentStringsW` mantém o nome desconhecido, e o segundo `%` dele ainda pode abrir outro. Não expande o valor.

## Escolhas nossas, provisórias
- Cada programa aberto é outro processo do carregador no hospedeiro.
- Só arquivos, pipes e canais passam para outro processo. Eventos, mutex, semáforos e handles de processo ainda não.
- `OpenProcess` só acha o próprio processo e os que ele abriu.
- Ainda não há pastas do sistema na procura, e o `PATH` do hospedeiro não é traduzido.
- Um programa aceito na criação, mas que usa função que ainda não temos, termina com 0xc0000139.
- As outras opções da lista de atributos são aceitas e ignoradas.
- `SuspendThread` só funciona em thread que ainda não começou ou na própria. Nas outras, falha com erro 120; no Windows, funciona.
- A prioridade é guardada, mas não muda quem executa.
- Os nomes só valem dentro do processo.
- Quem espera há mais tempo é atendido primeiro; o Windows não promete ordem.
- As funções `...Ex` ignoram o pedido de espera com alerta, porque ainda não há APC.
- `CreateProcess` que dá certo não mexe no último erro. No Windows, `CreateProcessA` o zerou no único caso medido; falta medir os outros.

## Critérios de aceite
- [x] `threads.c` com saída idêntica à do Windows.
- [x] `threads_cpp.cpp` (`std::thread`, `mutex`, `condition_variable`, `future`, `thread_local`) com saída idêntica.
- [x] Encerramento do processo com threads vivas, com o mesmo código.
- [x] Um programa inicia outro e lê sua saída: `processos.c` com saída idêntica, nas nove partes.
- [ ] Eventos, mutex e handles de processo herdados por outro processo.
- [ ] Suspender thread em execução.
- [ ] Fontes conferidas e spec revisada por uma pessoa.
