# K06 · Gerenciador de entrada e saída

| Campo | Valor |
|---|---|
| Estado | rascunho; código em `kernel/nucleo/src/arquivos.rs` e `kernel/comum/src/{arquivos,partes,avisos}.rs` |
| Analista | sessão assistida por IA, 23/12/2026 |
| Revisor | pendente |
| Exceção da seção 4 usada? | não |
| Depende de | K04, K05 |

## Objetivo
Um programa abre, lê e grava arquivos, esperando ou não pela resposta, e pode desistir de um pedido sem que nada fique para trás.

## Fora do escopo
Portas de conclusão, funções de conclusão, dispositivos que não sejam o volume, permissões por usuário, letras de unidade e mais de um volume. Dessas, portas e funções de conclusão ficam para a A09.

## Fontes
Microsoft Learn: `CreateFileW`, `ReadFile`, `WriteFile`, `CancelIo`, `CancelIoEx`, `CancelSynchronousIo`, `LockFileEx`, `UnlockFileEx`, `ReadDirectoryChangesW`, `FILE_NOTIFY_INFORMATION`, `OVERLAPPED`, "Synchronous and Asynchronous I/O", "Creating and Opening Files", `MoveFileExW`, `DeleteFileW`, `SetFileInformationByHandle` e "System Error Codes". "Medido" quer dizer observado no Windows 11 (compilação 26300) por `kernel/diferencial`, só com funções públicas. Interface de chamadas própria e provisória. **Falta conferir as fontes na revisão.**

## Comportamento
- **R1** Abrir recebe acesso, compartilhamento, o que fazer se existe ou não, e opções. As recusas têm o mesmo código de erro e a mesma ordem de conferência do Windows (medido).
- **R1a** Um arquivo que mudou de nome e foi marcado para sair, sem que ninguém o abrisse pelo nome novo antes, responde a quem usa esse nome como pasta: criar, 183; listar ou remover, 267. Se alguém já usou o nome, até como caminho para algo dentro, tudo é 5. Uma abertura barrada por outra (32), criar um novo (80) ou criar, listar e remover pasta com esse nome não contam como uso.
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

### Trava de partes do arquivo (medido)
- **R12** O dono de uma trava é a abertura junto com o processo. Uma cópia do handle no mesmo processo é o mesmo dono; o handle herdado por outro processo é outro.
- **R13** Uma trava exclusiva não se cruza com nenhuma outra, nem do mesmo dono. Uma dividida só é recusada por exclusiva de outro dono. Recusada, dá 33, ou espera se quem pede aceitou esperar. Tamanho zero é aceito.
- **R14** Ler é recusado (33) por exclusiva de outro dono. Gravar é recusado também por qualquer dividida, até a própria.
- **R15** Soltar exige o mesmo começo e tamanho; senão é 158. Se há uma exclusiva e uma dividida iguais, sai a exclusiva.
- **R16** Um trecho que passa de 2^64 bytes dá 307 ao travar. Ao soltar também, mas só se alguém já tentou travar algo naquele arquivo; antes disso é 158 O Windows lembra disso depois que todos fecham o arquivo (20 segundos ou mais, medido) e depois de ele mudar de nome; aqui, até ele ser excluído ou o volume sair. Zero bytes nunca esbarram em uma trava.
- **R17** Quem espera é atendido por ordem de chegada, e quem já pode passa à frente de quem ainda não pode.
- **R18** As travas saem ao fechar a abertura e no fim do processo dono. Fechar o arquivo com a própria espera no ar termina a espera com 158; cancelar, com 995.

### Avisos de mudança em pasta (medido)
- **R19** O pedido vale em uma pasta aberta com direito de listar (senão 5). Filtro vazio ou desconhecido, ou um arquivo no lugar da pasta, é 87.
- **R20** O primeiro pedido fixa, para aquela abertura, o filtro, se as pastas de dentro contam e quanto se junta entre dois pedidos. O que muda entre pedidos chega no seguinte. Se não coube, o pedido dá certo com zero bytes: o programa deve listar a pasta de novo.
- **R21** Criar avisa 1; excluir, 2, na hora em que o nome some; mudar de nome na mesma pasta, 4 e 5 juntos; mudar de pasta, 2 na origem e 1 no destino. Se havia um alvo substituído, ele avisa 2 antes.
- **R22** O que uma abertura gravou só é avisado quando ela é fechada ou descarregada. Um tamanho novo é avisado também quando qualquer outra abertura do arquivo é fechada, mesmo a que dura um instante para ver ou mudar atributos, e quando é barrada uma abertura que ia gravar, refazer ou excluir ao fechar (32, ou 5 pelos atributos; não se ele é só leitura e ela pedia para gravar). Abrir com sucesso não avisa.
- **R22a** Mudar o tamanho avisa na hora, tamanho e gravação, até quando ele fica igual. Criar por cima avisa sempre. Esvaziar um arquivo já vazio avisa só atributos, e só se o bit de arquivo mudado volta.
- **R22b** Dizer uma data avisa mesmo que seja a que já estava, junto com o que faltava avisar daquela abertura. Depois de dizer ou congelar a data de gravação, a abertura avisa só o tamanho. Mudar atributos avisa só se algo mudou.
- **R22c** Se o arquivo some quando a última abertura fecha, só se avisa que ele saiu.
- **R23** A pasta acompanhada não avisa de si mesma. Se troca de nome, continua acompanhada; se é removida ou marcada para sair, o pedido no ar e os seguintes dão 5, mesmo que depois seja desmarcada.
- **R24** Fechar com um pedido no ar o termina sem erro e com zero bytes. Cancelar dá 995, e o que mudar depois continua sendo juntado.

## Experimentos
- `basculante-diferencial <n> <semente> arquivos`: operações sorteadas com 12 nomes, acesso, compartilhamento e opções variados. Mais de 30.000 sequências serviram para achar e corrigir diferenças; depois, 4.500 de três sementes saíram iguais, sem nenhuma exceção no comparador. Sequências alternadas em FAT32 e exFAT.
- `basculante-diferencial 0 1 arquivos`: nomes de arquivos marcados para sair, em situações dirigidas, cada uma com até 19 perguntas, e datas ditas por uma abertura enquanto outra esvazia ou recria o arquivo. Esvaziar um arquivo já vazio não muda as datas. Com mais um argumento, mede por quanto tempo o Windows lembra de uma trava.
- `basculante-diferencial 1 1 cancelar`: 22 regras de pedidos pendentes e cancelamento, medidas com pipes, porque uma leitura de arquivo termina antes de dar tempo de cancelar.
- `basculante-diferencial 1 1 partes`: 51 respostas de trava, com cópias de handle, outro processo, esperas e fechamentos.
- `basculante-diferencial <n> <semente> avisos`: mudanças sorteadas em uma árvore de pastas, comparando a lista de avisos. Entre os passos o comparador só lista pastas: até perguntar os atributos de um arquivo solta um aviso. O filtro de data de acesso fica de fora: o Windows ora avisa, ora não. Com `0`, compara 348 casos curtos. Resultado: casos iguais, e 500 sequências (24.866 operações) em duas sementes sem diferença.

Diferenças conhecidas:
- Fechar o último handle de um pipe termina o pedido com 109, específico de pipes. Em arquivos usamos 995; não há como medir isso no Windows de forma confiável.
- O NTFS avisa que uma pasta mudou (ação 3) quando algo dentro dela muda as datas dela. FAT e exFAT não guardam isso, e aqui não há esse aviso.

## Critérios de aceite
- [x] 1.200 leituras em um disco lento, canceladas de três jeitos: nenhum pedido, página ou arquivo aberto sobra, e a memória reusada não é tocada (caso `cancelar`).
- [x] Processos que terminam com pedidos em andamento não deixam nada (caso `cancelar`).
- [x] 9.600 operações com arquivos dão as respostas gravadas no Windows, em FAT32 e exFAT, dentro do kernel (caso `arquivos`).
- [x] Travas de partes: 51 respostas iguais às do Windows (`partes`), sorteios conferidos byte a byte com um modelo (`cargo test`, `partes`) e, dentro do kernel, espera, cancelamento e fim de processo (caso `cancelar`).
- [x] Avisos de pasta iguais aos do Windows em 348 casos curtos e 500 sequências sorteadas (`avisos`; `cargo test`, `avisos`); dentro do kernel, os principais (caso `cancelar`).
- [x] Arquivos iguais aos do Windows em 4.500 sequências sorteadas, 1.540 perguntas sobre nomes de arquivos marcados e 324 casos de datas (`arquivos`; `cargo test`, `avisos`).
- [ ] Fontes conferidas e spec revisada por uma pessoa.

## Revisão
- [ ] Sem código ou pseudocódigo de terceiros
- [ ] Sem nomes internos não documentados
- [ ] Toda afirmação tem fonte ou experimento
