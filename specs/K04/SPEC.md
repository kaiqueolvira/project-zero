# K04 · Gerenciador de objetos

| Campo | Valor |
|---|---|
| Estado | rascunho, etapa K2 implementada; código em `kernel/comum/src/estado.rs` |
| Analista | sessão assistida por IA, 22/12/2026 |
| Revisor | pendente |
| Exceção da seção 4 usada? | não |
| Depende de | K02 |

## Objetivo
Eventos, mutexes, semáforos, processos e threads como objetos que os programas usam por handles e pelos quais esperam.

## Fora do escopo da K2
Direitos de acesso (K09), herança e duplicação de handles, pastas de nomes, temporizadores e o teste de N05, que ainda não existe.

## Fontes
Microsoft Learn: "Synchronization Objects", "Wait Functions", `WaitForMultipleObjects`, "Mutex Objects", "Semaphore Objects" e "Handles and Objects". Só a semântica documentada; nomes e números das chamadas são nossos. **Escrita de conhecimento prévio; falta conferir com as páginas e comparar com o Windows por teste diferencial.**

## Comportamento
- **R1** Handle é múltiplo de 4, diferente de zero e vale só no processo que o recebeu. O limite é de 1024 por processo.
- **R2** O objeto some quando o último handle fecha e ninguém o espera. O nome fica livre junto.
- **R3** Criar com nome existente e mesmo tipo abre o existente, ignora os valores iniciais e avisa. Com outro tipo é erro.
- **R4** Evento automático libera uma espera por sinal; o manual libera todas até ser limpo.
- **R5** Mutex pode ser tomado várias vezes pela mesma thread e precisa ser solto o mesmo número de vezes. Soltar sem ser dono é erro.
- **R6** Se o dono de um mutex termina, a próxima espera o recebe com o aviso "abandonado", uma única vez.
- **R7** Semáforo nunca passa do máximo: nesse caso, soltar é erro e nada muda.
- **R8** Processo e thread ficam sinalizados para sempre depois de terminar.
- **R9** Espera por até 64 objetos, sem repetição. "Qualquer um" devolve o menor índice pronto. "Todos" só toma os objetos quando pode tomar todos de uma vez.
- **R10** Quem espera é atendido por ordem de chegada. Limite zero só consulta; o limite nunca é encurtado.

## Dúvidas abertas
- "Todos" com um mutex abandonado: aqui o aviso vem sem índice. Comparar com o Windows.

## Critérios de aceite
- [x] R1 a R10 testados no computador comum, com 200 sequências sorteadas de 300 operações.
- [x] Mutex entre 4 threads, semáforo, eventos, nome e abandono dentro do kernel (caso `programas`).
- [ ] Testes de N05 passam no kernel próprio.
- [ ] Fontes conferidas e spec revisada por uma pessoa.

## Revisão
- [ ] Sem código ou pseudocódigo de terceiros
- [ ] Sem nomes internos não documentados
- [ ] Toda afirmação tem fonte ou experimento
