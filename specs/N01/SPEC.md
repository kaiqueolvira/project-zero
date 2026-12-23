# N01 · Carregador de executáveis (etapas 1 e 2)

| Campo | Valor |
|---|---|
| Estado | rascunho, etapas 1 e 2 implementadas; código em `crates/carregador` e em `crates/dlls/kernel32` (`imagem.rs`) |
| Analista | sessão assistida por IA, 22/12/2026 |
| Revisor | pendente |
| Exceção da seção 4 usada? | não |
| Depende de | F02 |

## Objetivo
Executar no Linux, usando só as nossas implementações das APIs, um programa de console de 64 bits: na etapa 1, sem biblioteca C; na etapa 2, em C comum, com a biblioteca C embutida no `.exe`. A etapa 2 inclui o mínimo de outras partes (N03, N05, A02, A03, A06), que continuam abertas.

## Fora do escopo destas etapas
DLLs em arquivo (ver [N02](../N02/SPEC.md)), threads (ver [A02](../A02/SPEC.md)), exceções (ver [N04](../N04/SPEC.md)), arquivos (ver [A01](../A01/SPEC.md)), console, outras páginas de código, programas de 32 bits e recursos.

## Fontes
- "PE Format" e "x64 calling convention", Microsoft Learn.
- Páginas das estruturas TEB e PEB e das funções citadas nos requisitos, Microsoft Learn.
- Código que o clang gera para `__declspec(thread)`: acha o vetor de TLS em GS:0x58.
- Páginas de `GetStdHandle`, `WriteFile`, `ExitProcess`, `GetLastError` e `SetLastError`, Microsoft Learn.
- Escrita de conhecimento prévio; **falta conferir com as páginas na revisão**. O comportamento é comparado com o Windows por `testes/diferencial/executar.py`.

## Comportamento
- **R1** Como programa, aceita só executável (não DLL) para x86-64. Outro caso é recusado antes de executar qualquer instrução.
- **R2** Reserva o tamanho da imagem, copia cabeçalhos e seções para seus endereços e deixa zerado o que não está no arquivo. Seção fora da imagem é erro.
- **R3** Se a base não for a preferida, soma a diferença em cada relocação: tipo 10 corrige 8 bytes e tipo 3 corrige 4. Outro tipo é erro. Só a característica 0x0001 (relocações removidas) prende a imagem à base preferida. Sem ela, tabela ausente quer dizer que não há o que corrigir (E2).
- **R4** Para cada importação, escreve o endereço da nossa função na tabela de endereços. Nome de DLL não diferencia maiúsculas; nome de função diferencia.
- **R5** Função desconhecida impede a execução, com uma mensagem que lista **todas** as que faltam. Há uma lista fechada de funções **pendentes**: o programa que as importa carrega, mas, se chamar uma, para com código 127 e o nome dela.
- **R6** Depois de ligar, cada seção recebe só as permissões que declara. Página ao mesmo tempo gravável e executável é recusada.
- **R7** A entrada é chamada com a convenção x64: pilha alinhada a 16 bytes e 32 bytes reservados. Devolver da entrada encerra só a thread, com o valor devolvido; o processo fica com o código da última thread a terminar (E1).
- **R8** `ExitProcess` encerra com o código dado. No Linux só os 8 bits baixos chegam a quem chamou.
- **R9** `GetStdHandle` aceita -10, -11 e -12 (entrada, saída e erro). Outro valor devolve -1 e erro 6.
- **R10** `WriteFile` síncrono devolve verdadeiro e a quantidade gravada. Handle inválido devolve falso, zera a quantidade e deixa erro 6.
- **R11** O último erro é separado por thread.

### Etapa 2
- **R12** O registrador GS aponta para o bloco da thread: fim da pilha em 0x08, limite em 0x10, o próprio endereço em 0x30, vetor de TLS em 0x58 e bloco do processo em 0x60. O bloco do processo tem a base da imagem em 0x10 e, em 0x20, um bloco de parâmetros. Os outros campos ficam zerados.
- **R13** TLS: cópia dos valores iniciais seguida do trecho zerado, no alinhamento pedido; índice 0 gravado onde o diretório manda. As funções de aviso são chamadas em ordem, com motivo 1 antes da entrada e 0 no fim do processo.
- **R14** No fim normal do processo, primeiro vêm os avisos de `Fls` com valor diferente de zero, depois os do TLS. `TerminateProcess` não avisa ninguém.
- **R15** `TlsGetValue` e `FlsGetValue` **zeram** o último erro quando dão certo. Índice fora do limite dá erro 87. Liberar duas vezes dá erro 87. Ler ou gravar um índice de `Fls` já liberado funciona.
- **R16** Heap: blocos alinhados a 16 bytes; `HeapSize` devolve o tamanho pedido, inclusive zero. Sem memória, ou sem espaço para crescer no lugar: nulo e erro 8. Realocar nulo devolve nulo com erro 0.
- **R17** (ampliado pela [N02](../N02/SPEC.md)) Módulos: `kernel32` e `kernel32.dll` são o mesmo, sem diferenciar maiúsculas. Módulo ausente dá erro 126; função ausente, 127; opções em conflito ou saída nula, 87. Função pendente aparece como ausente em `GetProcAddress`.
- **R18** `GetModuleFileNameW` com espaço insuficiente corta o texto, termina em zero, devolve o espaço dado e deixa erro 122.
- **R19** Texto: só UTF-8 (65001), que também é a página padrão. Trecho inválido vira U+FFFD; a continuação que torna o caractere inválido entra no mesmo trecho (E3). Com a opção de recusar, erro 1113. Espaço insuficiente dá erro 122; parâmetro ruim, 87; opção ruim, 1004.
- **R20** `VirtualProtect` vale para as páginas da imagem. Fora delas, erro 487; saída nula, 998; tamanho zero ou proteção inválida, 87. **Diferença conhecida:** o Windows informa 8 para página de dados ainda não escrita e 4 depois; nós informamos sempre 4.
- **R21** A linha de comando protege os argumentos de modo que a separação documentada devolva os mesmos.
- **R22** Nenhum canal é console ainda: `GetConsoleMode` falha com erro 6 e a biblioteca C usa `WriteFile`.
- **R23** `VirtualQuery` devolve 48 e descreve o trecho a partir da página pedida, até onde a proteção muda. Em um módulo: dono igual à base, proteção original 0x80, estado 0x1000, tipo 0x1000000. Endereço livre: estado 0x10000, proteção 1, o resto zero. Espaço menor que 48 dá erro 24; saída nula, 998; endereço acima de 0x7ffffffeffff, 87. Fora dos módulos, por enquanto, vale o que o hospedeiro informa, então o tamanho e o dono do trecho podem diferir.
- **R24** `GetSystemInfo`: tipo 9, páginas de 4096, endereços de 0x10000 a 0x7ffffffeffff em passos de 0x10000, modelo 8664; família e modelo vêm da assinatura do processador.

**Escolhas nossas, provisórias:** a raiz do Linux aparece como `C:\` (até a A01), o ambiente do Linux é repassado inteiro e a página de código padrão é UTF-8. O Windows usado na comparação tem outra página padrão, então os testes não dependem dela.

## Experimentos
Windows 11 Pro 10.0.26300, 22/12/2026, só com programas nossos e APIs documentadas.

- **E1** `retorno.exe` devolve 7 da entrada. Em 10 execuções, a thread principal sempre terminou com 7. Nas 9 em que ela era a única viva, o processo deu 7. Na outra, restavam 3 threads que o programa não criou, e o processo deu 0. Em outras medições, o processo demorou de 4 s a mais de 60 s para terminar, com 0 sempre que terminou nessas esperas. O código do processo, portanto, varia no próprio Windows; programa que quer um código certo chama `ExitProcess`. Por isso a comparação usa o código da thread principal, menos quando outra thread encerra o processo.
- **E2** O mesmo programa, sem nenhuma relocação, ligado de três formas. Sem a característica 0x0001 e com base dinâmica, o Windows o carregou em 0x7ff6e1070000, fora da preferida (0x140000000). Sem base dinâmica, ou com a 0x0001, ficou na preferida.
- **E3** Conversão de UTF-8: um modelo da regra R19 foi comparado com o Windows em 241.370 sequências (todas as combinações de até 4 bytes de 14 classes, e 200.000 sorteadas): nenhuma diferença.
- **E4** `testes/programas/sistema.c` imprime os casos-limite de R12 a R20, R23 e R24. A saída do Windows foi idêntica em 4 execuções.

## Critérios de aceite
- [x] "Olá mundo" sem CRT com a mesma saída e código que no Windows.
- [x] O mesmo programa relocado para outra base.
- [x] Programa com função inexistente é recusado, com o nome dela.
- [x] Testes de erro iguais aos do Windows.
- [x] Variáveis por thread (TLS), com avisos no começo e no fim.
- [x] "Olá mundo" em C comum com a mesma saída e código que no Windows.
- [x] Programa em C com `printf`, `malloc`, `qsort`, argumentos, ambiente e `atexit` com a mesma saída.
- [ ] Fontes conferidas e spec revisada por uma pessoa.
