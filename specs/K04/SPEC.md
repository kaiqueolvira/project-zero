# K04 · Gerenciador de objetos

| Campo | Valor |
|---|---|
| Estado | rascunho; código em `kernel/comum/src/{estado,acessos}.rs`, `kernel/comum/src/estado/temporizador.rs` e `kernel/nucleo/src/chamadas.rs` |
| Analista | sessão assistida por IA, 22/12/2026 |
| Revisor | pendente |
| Exceção da seção 4 usada? | não |
| Depende de | K02 |

## Objetivo
Eventos, mutexes, semáforos, temporizadores, seções, jobs, processos e threads como objetos que os programas usam por handles, com as respostas do Windows.

## Fora do escopo
Decisão de acesso por usuário (K09), pastas de nomes, esperas que rodam funções (inclusive a função de um temporizador) e temporizador que acorda o computador.

## Fontes
Microsoft Learn: "Synchronization Objects", "Wait Functions", "Mutex Objects", "Semaphore Objects", `SignalObjectAndWait`, `PulseEvent`, `DuplicateHandle`, `SetHandleInformation`, "Waitable Timer Objects", `SetWaitableTimer`, `CancelWaitableTimer` e "Synchronization Object Security and Access Rights". "Medido" quer dizer observado no Windows 11 (compilação 26300) por `kernel/diferencial`, que só usa funções públicas e só olha o que elas devolvem. Nomes e números das chamadas são nossos. **Falta conferir as fontes na revisão.**

## Comportamento
- **R1** Handle é múltiplo de 4, diferente de zero e vale só no processo que o recebeu. Carrega permissões, se é herdado e se é protegido contra fechar.
- **R2** Cada operação exige as permissões medidas no Windows; sem elas, o erro é "acesso negado". Handle de outra espécie é "handle inválido".
- **R3** O objeto some quando o último handle fecha e ninguém mais o usa. O nome some com o último handle, mesmo com alguém esperando.
- **R4** Criar com nome existente e mesmo tipo abre o existente e avisa. Com outro tipo é erro. Os valores são conferidos antes.
- **R5** Evento automático libera uma espera por sinal; o manual libera todas. Pulsar só libera quem já espera e não está suspenso.
- **R6** Mutex pode ser tomado várias vezes pela mesma thread. Se o dono termina, a próxima espera recebe o aviso "abandonado"; em "todos", o aviso vem sem posição útil, como medido.
- **R7** Semáforo nunca passa do máximo: nesse caso, soltar é erro e nada muda.
- **R8** Espera por até 64 objetos. "Qualquer um" devolve a menor posição pronta. "Todos" só toma os objetos quando pode tomar todos de uma vez.
- **R9** Sinalizar e esperar é uma operação só: ninguém age entre as duas partes. Primeiro os dois handles precisam existir, depois o segundo precisa permitir a espera, e só então o primeiro é conferido (medido).
- **R10** Temporizador fica sinalizado quando chega a hora, dada a partir de agora ou como hora do relógio; hora passada sinaliza já. O manual libera todas as esperas até ser armado de novo; o automático, uma por sinal.
- **R11** Armar apaga o sinal e troca a hora e o período. Cancelar para a contagem e não mexe no sinal. Período negativo é erro e não muda nada.
- **R12** Com período, a hora seguinte conta da hora marcada, não de quando foi atendida: o atraso não se acumula. Períodos perdidos valem um sinal só. O sinal nunca vem antes da hora e atrasa até um pulso (15,625 ms).
- **R13** Fechar o último handle desarma. Temporizador não serve como primeiro objeto de "sinalizar e esperar".

- **R14** Ao armar e cancelar, a permissão do handle é conferida antes da espécie; nas outras operações é o contrário (medido).

## Critérios de aceite
- [x] Regras testadas no computador comum e comparadas com o Windows (`diferencial`, modos `objetos` e `acessos`).
- [x] As mesmas operações em quatro threads, gravadas no Windows, dão as mesmas respostas dentro do kernel (caso `objetos`: 2.114 operações; em outras três sementes, mais 36.526).
- [x] Herança de handles entre processos (caso `programas`).
- [x] Temporizadores (R10 a R14) testados no computador comum; permissões iguais às do Windows (`acessos`, só as duas operações novas).
- [ ] Temporizadores comparados com o Windows (`diferencial`, modo `temporizadores`). Em 24/12/2026, a primeira execução achou a diferença de R14, já corrigida, mas muitas sequências ficaram sem resposta por atraso do computador. **Falta repetir.**
- [ ] Temporizadores dentro do kernel (caso `horario`). **Escrito, mas nunca compilado nem rodado.**
- [ ] Testes de N05 passam no kernel próprio. A N05 ainda não existe.
- [ ] Fontes conferidas e spec revisada por uma pessoa.

Quando duas threads disputam o mesmo objeto, a ordem pode variar no próprio Windows. A comparação aceita qualquer ordem que o Windows também tenha dado.

## Revisão
- [ ] Sem código ou pseudocódigo de terceiros
- [ ] Sem nomes internos não documentados
- [ ] Toda afirmação tem fonte ou experimento
