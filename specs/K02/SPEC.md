# K02 · Escalonador

| Campo | Valor |
|---|---|
| Estado | rascunho; código em `kernel/comum/src/{escala,estado,prioridade}.rs` e `kernel/nucleo/src/processos.rs` |
| Analista | sessão assistida por IA, 22/12/2026 |
| Revisor | pendente |
| Exceção da seção 4 usada? | não |
| Depende de | K01, K03 |

## Objetivo
Dividir os processadores entre as threads, com as prioridades do Windows, sem que nenhuma passe fome.

## Fora do escopo
Grupos de mais de 64 processadores e modo de economia.

## Fontes
Microsoft Learn: "Scheduling Priorities", "Priority Boosts", "Context Switches", "Processor Affinity", "Privilege Constants", `SetPriorityClass` e `SetThreadPriority`. Intel SDM, volume 3: segmento de tarefa e `FXSAVE`. "Medido" quer dizer observado no Windows 11 (compilação 26300) por `kernel/diferencial`, que só usa funções públicas e só olha o que elas devolvem. **Falta conferir as fontes na revisão.**

## Comportamento
- **R1** São 32 prioridades. A de cada thread vem da classe do processo e do nível da thread, com a tabela pública do Windows. Roda sempre a maior que estiver pronta e puder usar o processador.
- **R2** Entre iguais, cada uma roda 2 pulsos (31,25 ms) e vai para o fim da fila (medido: cerca de 32 ms). Interrompida por outra mais importante, volta à frente da fila com o tempo que restava.
- **R3** Thread pronta que não roda há muito tempo ganha uma vez. Medido: entre 2,4 e 2,5 s.
- **R4** Ao acordar de uma espera, a thread ganha 1 de prioridade, que some com o uso. Isso pode ser desligado por thread ou por processo.
- **R5** A afinidade limita os processadores da thread e do processo. Valor sem processador válido é recusado.
- **R6** Suspender conta quantas vezes, até 127, e devolve a contagem anterior. Thread suspensa sai da fila de quem espera e volta ao fim dela ao ser retomada (medido).
- **R7** Um programa pode ser interrompido em qualquer instrução. O kernel não: a troca acontece na volta para o programa ou quando a thread espera.
- **R8** A troca preserva os registradores gerais e os de SSE. Sem thread pronta, o processador dorme.
- **R9** Na classe de tempo real as prioridades vão de 16 a 31, e o nível aceita também de -7 a -3 e de 3 a 6. Threads iguais dividem o tempo; nenhuma ganha aumento, e a vez de R3 não interrompe quem está nela. Os filhos não a herdam. Tudo vem da documentação, menos a soma dos níveis extras à classe, que é dedução nossa.
- **R10** Só entra nela quem tem o privilégio de aumentar prioridades (`SeIncreaseBasePriorityPrivilege`). Sem ele, o pedido é recusado e a classe não muda. A documentação diz para que serve o privilégio, mas não o que acontece sem ele: a recusa é escolha nossa.

## Diferenças conhecidas para o Windows
Nenhuma medida nos casos comparados. **A classe de tempo real não foi comparada com o Windows**: ativá-la poderia travar o computador. Falta medir em uma máquina virtual com Windows, principalmente a resposta sem o privilégio (R10).

## Experimentos
24/12/2026, Windows 11 compilação 26300, `kernel/diferencial`, semente 11:

| Modo | O que rodou | Resultado |
|---|---|---|
| `afinidade` | 300 operações | igual |
| `processos`, roteiro de prioridades | 256 operações: 5 classes por 21 níveis | igual |

O roteiro de prioridades leva cerca de 29 s sozinho, porque cada leitura da prioridade base lista todas as threads do computador. Por isso o modo `processos` agora roda em partes (`0 11 processos 0/4`).

## Critérios de aceite
- [x] Regras testadas no computador comum e comparadas com o Windows (`diferencial`, modos `processos`, `afinidade` e `tempo`).
- [x] Carga com mais threads do que processadores: divisão justa entre iguais, avanço da baixa e resposta da alta (caso `programas`).
- [x] Todos os processadores trabalham, e a afinidade é respeitada (casos `programas` e `relogio`).
- [x] R9 e R10 testados no computador comum (`k2.rs`) e no QEMU em 24/12/2026: em 6 s, ninguém abaixo do tempo real andou (caso `real`).
- [ ] Tempo real comparado com o Windows. **Depende de uma máquina virtual com Windows.**
- [ ] Sorteios de `processos` comparados com o Windows (os 25 roteiros já são iguais). **Falta rodar.**
- [ ] Fontes conferidas e spec revisada por uma pessoa.

## Revisão
- [ ] Sem código ou pseudocódigo de terceiros
- [ ] Sem nomes internos não documentados
- [ ] Toda afirmação tem fonte ou experimento
