# N01 · Carregador de executáveis (etapa 1)

| Campo | Valor |
|---|---|
| Estado | rascunho, primeira etapa implementada; código em `crates/carregador` |
| Analista | sessão assistida por IA, 22/12/2026 |
| Revisor | pendente |
| Exceção da seção 4 usada? | não |
| Depende de | F02 |

## Objetivo
Executar no Linux um programa de console de 64 bits, sem biblioteca C, usando só as nossas implementações das APIs.

## Fora do escopo desta etapa
DLLs em arquivo, variáveis por thread (TLS), exceções, programas de 32 bits, recursos e importações tardias.

## Fontes
- "PE Format" e "x64 calling convention", Microsoft Learn.
- Páginas de `GetStdHandle`, `WriteFile`, `ExitProcess`, `GetLastError` e `SetLastError`, Microsoft Learn.
- Escrita de conhecimento prévio; **falta conferir com as páginas na revisão**. O comportamento é comparado com o Windows por `testes/diferencial/executar.py`.

## Comportamento
- **R1** Aceita só executável (não DLL) para x86-64. Outro caso é recusado antes de executar qualquer instrução.
- **R2** Reserva o tamanho da imagem, copia cabeçalhos e seções para seus endereços e deixa zerado o que não está no arquivo. Seção fora da imagem é erro.
- **R3** Se a base não for a preferida, soma a diferença em cada relocação: tipo 10 corrige 8 bytes e tipo 3 corrige 4. Outro tipo é erro. Só a característica 0x0001 (relocações removidas) prende a imagem à base preferida. Sem ela, tabela ausente quer dizer que não há o que corrigir (E2).
- **R4** Para cada importação, escreve o endereço da nossa função na tabela de endereços. Nome de DLL não diferencia maiúsculas; nome de função diferencia.
- **R5** Função inexistente impede a execução, com uma mensagem que lista **todas** as que faltam.
- **R6** Depois de ligar, cada seção recebe só as permissões que declara. Página ao mesmo tempo gravável e executável é recusada.
- **R7** A entrada é chamada com a convenção x64: pilha alinhada a 16 bytes e 32 bytes reservados. Devolver da entrada encerra só a thread, com o valor devolvido; o processo fica com o código da última thread a terminar (E1). O nosso carregador só tem uma, então os dois são iguais.
- **R8** `ExitProcess` encerra com o código dado. No Linux só os 8 bits baixos chegam a quem chamou.
- **R9** `GetStdHandle` aceita -10, -11 e -12 (entrada, saída e erro). Outro valor devolve -1 e erro 6.
- **R10** `WriteFile` síncrono devolve verdadeiro e a quantidade gravada. Handle inválido devolve falso, zera a quantidade e deixa erro 6.
- **R11** O último erro é separado por thread.

## Experimentos
Windows 11 Pro 10.0.26300, 22/12/2026, só com programas nossos e APIs documentadas.

- **E1** `retorno.exe` devolve 7 da entrada. Em 10 execuções, a thread principal sempre terminou com 7. Nas 9 em que ela era a única viva, o processo deu 7. Na outra, restavam 3 threads que o programa não criou, e o processo deu 0. Em outras medições, o processo demorou de 4 s a mais de 60 s para terminar, com 0 sempre que terminou nessas esperas. O código do processo, portanto, varia no próprio Windows; programa que quer um código certo chama `ExitProcess`. Por isso a comparação usa o código da thread principal.
- **E2** O mesmo programa, sem nenhuma relocação, ligado de três formas. Sem a característica 0x0001 e com base dinâmica, o Windows o carregou em 0x7ff6e1070000, fora da preferida (0x140000000). Sem base dinâmica, ou com a 0x0001, ficou na preferida.

## Critérios de aceite
- [x] "Olá mundo" sem CRT com a mesma saída e código que no Windows.
- [x] O mesmo programa relocado para outra base.
- [x] Programa com função inexistente é recusado, com o nome dela.
- [x] Testes de erro iguais aos do Windows.
- [ ] Variáveis por thread (TLS).
- [ ] Fontes conferidas e spec revisada por uma pessoa.
