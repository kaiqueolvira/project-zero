# N05 · Sincronização em modo usuário

| Campo | Valor |
|---|---|
| Estado | rascunho, primeira etapa implementada; código em `crates/dlls/kernel32` (`sincronia.rs`, `objetos.rs`, `thread.rs`) |
| Analista | sessão assistida por IA, 23/12/2026 |
| Revisor | pendente |
| Exceção da seção 4 usada? | não |
| Depende de | N01 |

## Objetivo
Threads do programa se coordenam como no Windows: mesmas respostas, mesmos erros e nenhum travamento.

## Fora do escopo desta etapa
- Nomes que valem entre processos e a passagem destes objetos a outro processo.
- Fila de tarefas e temporizadores dela, que são da N06.
- Permissões dos handles de thread.

O básico de eventos, mutex, semáforos, travas e condições está na [A02](../A02/SPEC.md).

## Fontes
- "Synchronization Functions", "Asynchronous Procedure Calls", "Waitable Timer Objects" e "Synchronization Object Security and Access Rights", Microsoft Learn; escrita de conhecimento prévio. **Falta conferir com as páginas na revisão**.
- Experimentos no Windows 11 Pro 10.0.26300, em 23/12/2026: `sincronia.c`, em `testes/programas`. Só entrada e saída foram observadas.

## Comportamento
### Seção crítica
- **R1** Campos: trava em 8 (-1 livre, -2 tomada), recursão em 12, dono em 16, voltas em 32. Apagar zera os 40 bytes.
- **R2** As voltas têm 24 bits. Zero, ou a opção 0x02000000, vira 2000 com essa opção anotada. As opções 0x01000000 e 0x08000000 também ficam anotadas no campo.
- **R3** `InitializeCriticalSectionEx`: 0x04000000 não mexe na memória e dá certo. Erro 87 com voltas acima de 24 bits, opção a partir de 0x20000000, ou 0x01000000 junto de 0x10000000.
- **R4** `SetCriticalSectionSpinCount` devolve as voltas de antes e mantém as opções anotadas.

### Barreira, início único, lista e espera por endereço
- **R5** Uma só thread por rodada recebe verdadeiro. Total menor que 1 ou voltas abaixo de -1: erro 87.
- **R6** `InitOnceComplete`: opções além de 0, 2 e 4, valor com os dois bits baixos ligados, falha com valor, ou jeito diferente do que começou: 87. Sem nada em andamento: 31.
- **R7** `InterlockedPushListSListEx` põe o grupo na frente e devolve o primeiro de antes.
- **R8** `WaitOnAddress` aceita endereço desalinhado.

### Evento
- **R9** `PulseEvent` solta quem já espera (todos no manual, um no automático) e deixa apagado.

### Temporizador
- **R10** Tempo negativo é a partir de agora; positivo, uma data. Zero ou data passada dispara já. Período negativo: 87.
- **R11** Marcar apaga o aceso e zera o último erro. Cancelar não apaga o que já disparou, mas tira da fila a chamada ainda não atendida.
- **R12** A chamada recebe o dado e a hora do disparo, em duas metades. Há no máximo uma na fila por temporizador.
- **R13** `CreateWaitableTimerExW` aceita as opções 1 e 2; a versão `A`, só a 1.

### Chamadas assíncronas
- **R14** Só rodam em espera com alerta, que devolve 0xc0, e passam na frente de objeto já pronto. Todas as da fila rodam, em ordem, inclusive as que chegam no meio.
- **R15** `SignalObjectAndWait` sinaliza antes de atendê-las. Handle inválido falha sem atendê-las.
- **R16** Pedidas antes de a thread começar, rodam antes da entrada; `ExitThread` numa delas encerra a thread. Thread terminada: erro 31.

### Permissões dos handles
- **R17** Evento, semáforo e temporizador têm as permissões 0x1f0003; mutex, 0x1f0001. Esperar pede 0x100000, e mudar pede 2. Soltar mutex não pede nada. Sem permissão: erro 5.
- **R18** Abrir, ou criar com nome que já existe: pedido vazio ou com permissão que o tipo não tem, erro 5; com 0x01000000, erro 1314. Ao criar de verdade, o que sobra é ignorado.
- **R19** Ao copiar handle, "o máximo" não dá nada, e os bits 0x0ce00000 são recusados com erro 5.
- **R20** Abrir com nome nulo: 87. Com nome vazio: 6.
- **R21** Os handles "esta thread" e "este processo" valem na espera de um objeto e dão erro 6 na de vários.

## Escolhas nossas
- Uma thread nossa dispara os temporizadores. Ela só nasce se o programa usar um.
- Na barreira e na seção crítica, quem espera dorme em vez de dar voltas.

## Diferenças conhecidas
- **D1** Com threads na fila, o campo da trava só diz que há fila, não quantas esperam.
- **D2** Acertar o relógio do Linux não muda temporizador já marcado com data.
- **D3** Pedir para acordar o computador é aceito e não tem efeito.
- **D4** `QueueUserAPC` em thread de outro processo dá erro 120.
- **D5** Um temporizador atrasado não dispara as vezes perdidas. A regra do Windows nesse caso não foi medida.
- **D6** O temporizador some com a thread que pediu a chamada. Isso vem da documentação e não foi medido.

## Critérios de aceite
- [x] `sincronia.c` com saída idêntica à do Windows, nos nove modos.
- [x] Concorrência sem travar: disputas, barreiras, filas e listas com até oito threads, oito vezes seguidas.
- [ ] Nomes e handles entre processos.
- [ ] Fontes conferidas e spec revisada por uma pessoa.
