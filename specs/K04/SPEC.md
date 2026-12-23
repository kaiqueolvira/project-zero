# K04 · Gerenciador de objetos

| Campo | Valor |
|---|---|
| Estado | rascunho; código em `kernel/comum/src/{estado,acessos}.rs` e `kernel/nucleo/src/chamadas.rs` |
| Analista | sessão assistida por IA, 22/12/2026 |
| Revisor | pendente |
| Exceção da seção 4 usada? | não |
| Depende de | K02 |

## Objetivo
Eventos, mutexes, semáforos, seções, jobs, processos e threads como objetos que os programas usam por handles, com as respostas do Windows.

## Fora do escopo
Decisão de acesso por usuário (K09), pastas de nomes, temporizadores e esperas que rodam funções.

## Fontes
Microsoft Learn: "Synchronization Objects", "Wait Functions", "Mutex Objects", "Semaphore Objects", `SignalObjectAndWait`, `PulseEvent`, `DuplicateHandle`, `SetHandleInformation` e "Synchronization Object Security and Access Rights". "Medido" quer dizer observado no Windows 11 (compilação 26300) por `kernel/diferencial`, que só usa funções públicas e só olha o que elas devolvem. Nomes e números das chamadas são nossos. **Falta conferir as fontes na revisão.**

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

## Critérios de aceite
- [x] Regras testadas no computador comum e comparadas com o Windows (`diferencial`, modos `objetos` e `acessos`).
- [x] As mesmas operações em quatro threads, gravadas no Windows, dão as mesmas respostas dentro do kernel (caso `objetos`: 2.114 operações; em outras três sementes, mais 36.526).
- [x] Herança de handles entre processos (caso `programas`).
- [ ] Testes de N05 passam no kernel próprio. A N05 ainda não existe.
- [ ] Fontes conferidas e spec revisada por uma pessoa.

Quando duas threads disputam o mesmo objeto, a ordem pode variar no próprio Windows. A comparação aceita qualquer ordem que o Windows também tenha dado.

## Revisão
- [ ] Sem código ou pseudocódigo de terceiros
- [ ] Sem nomes internos não documentados
- [ ] Toda afirmação tem fonte ou experimento
