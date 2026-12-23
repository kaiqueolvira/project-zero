# K02 · Escalonador

| Campo | Valor |
|---|---|
| Estado | rascunho, etapa K2 implementada; código em `kernel/comum/src/escala.rs`, `kernel/comum/src/estado.rs` e `kernel/nucleo/src/processos.rs` |
| Analista | sessão assistida por IA, 22/12/2026 |
| Revisor | pendente |
| Exceção da seção 4 usada? | não |
| Depende de | K01, K03 |

## Objetivo
Dividir um processador entre várias threads, com prioridades, sem que nenhuma passe fome.

## Fora do escopo da K2
Vários processadores, prioridade que sobe sozinha após E/S, herança de prioridade em mutex e suspensão.

## Fontes
Política própria. Intel SDM, volume 3: segmento de tarefa e guarda dos registradores SSE (`FXSAVE`). As 32 prioridades têm a mesma faixa que o Microsoft Learn descreve em "Scheduling Priorities", para facilitar a K3; o resto não tenta imitar o Windows. **Falta conferir as fontes na revisão.**

## Comportamento
- **R1** São 32 prioridades, de 0 a 31. Roda sempre a maior que estiver pronta.
- **R2** Entre iguais, cada uma roda 20 ms (2 pulsos) e vai para o fim da fila.
- **R3** Thread pronta que espera há 300 ms ganha uma vez, mesmo com outras de prioridade maior. Nunca há duas vezes dessas seguidas enquanto existir prioridade maior à espera.
- **R4** Um programa pode ser interrompido em qualquer instrução. O kernel não: a troca acontece na volta para o programa ou quando a thread espera.
- **R5** A troca preserva todos os registradores gerais e os de SSE.
- **R6** Sem thread pronta, o processador dorme até a próxima interrupção.

## Critérios de aceite
- [x] R1 a R3 testados no computador comum.
- [x] Carga com três threads ocupadas: divisão justa entre iguais, avanço da baixa e resposta da alta (caso `programas`).
- [ ] Teste longo de carga, com vários processadores.
- [ ] Fontes conferidas e spec revisada por uma pessoa.

## Revisão
- [ ] Sem código ou pseudocódigo de terceiros
- [ ] Sem nomes internos não documentados
- [ ] Toda afirmação tem fonte ou experimento
