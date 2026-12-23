# K05 · Processos e threads

| Campo | Valor |
|---|---|
| Estado | rascunho, etapa K2 implementada; código em `kernel/nucleo/src/processos.rs`, `kernel/nucleo/src/chamadas.rs` e `kernel/comum/src/estado.rs` |
| Analista | sessão assistida por IA, 22/12/2026 |
| Revisor | pendente |
| Exceção da seção 4 usada? | não |
| Depende de | K02, K03, K04 |

## Objetivo
Rodar programas em modo usuário, cada um com a própria memória, sem poder afetar o kernel nem os outros.

## Fora do escopo da K2
Jobs, leitura de programas em disco (vêm do boot, como módulos), variáveis por thread, sinais, depuração e a interface Win32 (K3).

## Fontes
Intel SDM, volume 3: privilégios, portas de interrupção, SMEP e SMAP. Formato de programa: ELF64, como na B01. Interface de chamadas própria e provisória. **Falta conferir as fontes na revisão.**

## Comportamento
- **R1** Cada processo tem a metade baixa da memória só para si. A metade alta é do kernel e não é acessível.
- **R2** Cada trecho do programa recebe só as permissões que declara; pilha e memória pedida não são executáveis.
- **R3** Falha do processador causada por um programa encerra só o processo dele, com código -1000 e uma mensagem do kernel.
- **R4** As chamadas usam `int 0x80`: número em RAX, argumentos em RDI, RSI, RDX e R10, resultado em RAX. Negativo é erro. Os outros registradores são preservados. A lista está em `chamadas.rs`.
- **R5** Todo endereço recebido é conferido página por página, com a permissão certa, antes de qualquer cópia. O kernel nunca usa o endereço do programa diretamente.
- **R6** Quando a última thread termina, o processo termina com o código dela. Quem encerra o processo primeiro define o código.
- **R7** O fim de um processo devolve toda a memória dele.
- **R8** Programas não podem gastar os últimos 4 MiB, reservados ao kernel. Limites: 64 processos e 64 threads por processo.
- **R9** Cada thread tem uma pilha de kernel com espaço vazio abaixo, que apanha estouros.

## Critérios de aceite
- [x] Dois processos no mesmo endereço, com valores diferentes, se alternam sem ceder a vez (caso `duplas`).
- [x] 15 ações proibidas matam só quem as fez (caso `programas`).
- [x] Argumentos ruins devolvem erro (caso `programas`).
- [x] Criar e destruir processos não perde memória, e esgotar a memória não derruba o sistema (caso `programas`).
- [ ] Jobs.
- [ ] Fontes conferidas e spec revisada por uma pessoa.

## Revisão
- [ ] Sem código ou pseudocódigo de terceiros
- [ ] Sem nomes internos não documentados
- [ ] Toda afirmação tem fonte ou experimento
