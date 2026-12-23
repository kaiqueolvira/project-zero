# K06 · Gerenciador de entrada e saída

| Campo | Valor |
|---|---|
| Estado | rascunho; código em `kernel/nucleo/src/arquivos.rs` e `kernel/comum/src/arquivos.rs` |
| Analista | sessão assistida por IA, 23/12/2026 |
| Revisor | pendente |
| Exceção da seção 4 usada? | não |
| Depende de | K04, K05 |

## Objetivo
Um programa abre, lê e grava arquivos, esperando ou não pela resposta, e pode desistir de um pedido sem que nada fique para trás.

## Fora do escopo
Portas de conclusão, funções de conclusão, trava de partes de um arquivo, aviso de mudança em pasta, dispositivos que não sejam o volume, permissões por usuário, letras de unidade e mais de um volume. Dessas, portas e funções de conclusão ficam para a A09.

## Fontes
Microsoft Learn: `CreateFileW`, `ReadFile`, `WriteFile`, `CancelIo`, `CancelIoEx`, `CancelSynchronousIo`, `OVERLAPPED`, "Synchronous and Asynchronous I/O", "Creating and Opening Files", `MoveFileExW`, `DeleteFileW`, `SetFileInformationByHandle` e "System Error Codes". "Medido" quer dizer observado no Windows 11 (compilação 26300) por `kernel/diferencial`, só com funções públicas. Interface de chamadas própria e provisória. **Falta conferir as fontes na revisão.**

## Comportamento
- **R1** Abrir recebe acesso, compartilhamento, o que fazer se existe ou não, e opções. As recusas têm o mesmo código de erro e a mesma ordem de conferência do Windows (medido).
- **R2** Uma thread do kernel é a única que usa o volume. Quem pede entra em uma fila, atendida em ordem. Enquanto o disco trabalha, os outros programas rodam.
- **R3** Em um arquivo aberto para não esperar, ler e gravar devolvem "pendente" (997) e escrevem isso na estrutura do pedido. O evento do pedido, ou o próprio arquivo se não há evento, desliga no pedido e liga no fim. O Windows pode responder na hora quando já tem os dados; aqui a resposta é sempre "pendente", o que um programa certo já precisa aceitar.
- **R4** No fim, a estrutura tem o código (0 ou o erro) e quantos bytes. Leitura que começa no fim do arquivo ou depois dá 38; sem posição própria, dá zero bytes e nenhum erro.
- **R5** Cancelar um pedido, ou todos os de um arquivo, termina cada um na hora com 995 e zero bytes. Sem nada a cancelar, o erro é 1168. A forma "só os desta thread" não toca nos das outras e não falha.
- **R6** Também cancelam: o fim da thread que pediu, o fim do processo e fechar o último handle do arquivo. Fechar uma cópia do handle não cancela.
- **R7** Uma thread parada em uma leitura ou gravação comum pode ser solta por outra; a operação dela dá 995.
- **R8** Depois que o cancelamento volta, o kernel não escreve mais na memória do pedido. O programa pode reusá-la.
- **R9** Uma gravação cancelada pode ter gravado o começo, como no Windows. Leituras e gravações andam em pedaços de 64 KiB, e o cancelamento vale entre eles.
- **R10** Memória inválida dá 998 e não derruba nada.
- **R11** Um disco sem resposta por um minuto não é mais usado, e os pedidos falham. O resto do sistema continua.

## Experimentos
- `basculante-diferencial <n> <semente> arquivos`: operações sorteadas com 12 nomes, acesso, compartilhamento e opções variados. 30.000 sequências em duas sementes serviram para achar e corrigir diferenças; depois, 6.000 de outra semente saíram iguais. Sequências alternadas em FAT32 e exFAT.
- `basculante-diferencial 1 1 cancelar`: 22 regras de pedidos pendentes e cancelamento, medidas com pipes, porque uma leitura de arquivo termina antes de dar tempo de cancelar.

Diferenças conhecidas:
- Fechar o último handle de um pipe termina o pedido com 109, específico de pipes. Em arquivos usamos 995; não há como medir isso no Windows de forma confiável.
- Usar como pasta o nome de um arquivo marcado para sair, que mudou de nome depois de aberto, dá 183 ou 267 no Windows e 5 aqui.

## Critérios de aceite
- [x] 1.200 leituras em um disco lento, canceladas de três jeitos: nenhum pedido, página ou arquivo aberto sobra, e a memória reusada não é tocada (caso `cancelar`).
- [x] Processos que terminam com pedidos em andamento não deixam nada (caso `cancelar`).
- [x] 4.200 operações com arquivos dão as respostas gravadas no Windows, em FAT32 e exFAT, dentro do kernel (caso `arquivos`).
- [ ] Fontes conferidas e spec revisada por uma pessoa.

## Revisão
- [ ] Sem código ou pseudocódigo de terceiros
- [ ] Sem nomes internos não documentados
- [ ] Toda afirmação tem fonte ou experimento
