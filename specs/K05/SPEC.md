# K05 · Processos e threads

| Campo | Valor |
|---|---|
| Estado | rascunho; código em `kernel/nucleo/src/{processos,chamadas,excecoes}.rs` e `kernel/comum/src/{estado,falhas}.rs` |
| Analista | sessão assistida por IA, 22/12/2026 |
| Revisor | pendente |
| Exceção da seção 4 usada? | não |
| Depende de | K02, K03, K04 |

## Objetivo
Rodar programas em modo usuário, cada um com a própria memória, sem poder afetar o kernel nem os outros.

## Fora do escopo
Leitura de programas em disco (vêm do boot, como módulos), variáveis por thread, depuração, limites de job por memória ou tempo, avisos de job e a interface Win32.

## Fontes
Microsoft Learn: "Processes and Threads", "Job Objects", "Nested Jobs", "Terminating a Process", "Exception codes" e `CreateProcessW`. Intel SDM, volume 3: privilégios e portas de interrupção. "Medido" quer dizer observado no Windows 11 (compilação 26300) por `kernel/diferencial`, que só usa funções públicas e só olha o que elas devolvem. Interface de chamadas própria e provisória. **Falta conferir as fontes na revisão.**

## Comportamento
- **R1** Cada processo tem a metade baixa da memória só para si. A metade alta é do kernel e não é acessível.
- **R2** Falha do processador causada por um programa vira o mesmo código de exceção do Windows em 36 casos medidos: acesso, divisão, instrução inválida ou privilegiada, passo a passo, parada, pilha, SSE e x87.
- **R3** O programa pode ter um tratador, que recebe código, endereço e registradores e pode mandar continuar. Sem tratador, o processo termina com o código da falha. Parada pedida (`int 0x29`) sempre encerra.
- **R4** As chamadas usam `int 0x80`: número em RAX, argumentos em RDI, RSI, RDX, R10 e R8, resultado em RAX. Negativo é erro. A lista está em `chamadas.rs`.
- **R5** Todo endereço recebido é conferido inteiro antes de qualquer cópia. O kernel nunca usa o endereço do programa diretamente.
- **R6** Quando a última thread termina, o processo termina com o código dela. Quem encerra o processo primeiro define o código; encerrar de novo é erro.
- **R7** O processo criado herda a classe como no Windows e, se pedido, os handles marcados. Pode nascer suspenso.
- **R8** Jobs limitam processos ativos, contam, terminam todos de uma vez, encerram ao fechar e podem ficar um dentro do outro. Quem é criado dentro do job fica nele, salvo quando os limites deixam sair.
- **R9** O fim de um processo devolve toda a memória dele, mesmo com threads rodando em outros processadores.

## Experimentos
24/12/2026, Windows 11 compilação 26300, comparador `processos` em partes (`0 11 processos n/4`): as partes 0 e 1, com 13 dos 25 roteiros e 427 operações, foram iguais. As outras partes e os sorteios da semente 11 não chegaram a rodar.

## Critérios de aceite
- [x] Dois processos no mesmo endereço, com valores diferentes, se alternam sem ceder a vez (caso `duplas`).
- [x] As 36 ações proibidas matam só quem as fez, com o código do Windows (caso `programas` com `BASCULANTE_HARDWARE=1`). O processador imitado pelo QEMU não gera os 5 erros de SSE; nele são 31.
- [x] Processos que criam processos, jobs e prioridades respondem como no Windows (caso `familia`: 1.779 operações; em outras duas sementes, mais 6.686).
- [x] Argumentos ruins devolvem erro, e nada perde memória (caso `programas`).
- [ ] Fontes conferidas e spec revisada por uma pessoa.

## Revisão
- [ ] Sem código ou pseudocódigo de terceiros
- [ ] Sem nomes internos não documentados
- [ ] Toda afirmação tem fonte ou experimento
