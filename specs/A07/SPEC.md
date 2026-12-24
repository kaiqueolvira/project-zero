# A07 · Biblioteca C como DLL

| Campo | Valor |
|---|---|
| Estado | rascunho, primeira etapa implementada; código em `sistema/` |
| Analista | sessão assistida por IA, 22 e 23/12/2026 |
| Revisor | pendente |
| Exceção da seção 4 usada? | não |
| Depende de | N02, N04, A01, A02 |

## Objetivo
Um programa em C ligado à biblioteca C do sistema (`ucrtbase.dll` e `vcruntime140.dll`) roda no Linux sem mudança, com as nossas DLLs no lugar das do Windows.

## Fora do escopo desta etapa
- Exceções e tipos de C++ entre DLLs (`_CxxThrowException`, `__CxxFrameHandler3/4`, RTTI). Um quadro de C++ encerra o programa em vez de seguir calado.
- As famílias `_o_*`, `*_l` (idioma por chamada) e `_mbs*`; console (`_getch`, `_cputs`), números complexos, `_popen` e `system`.
- Páginas de código além de ANSI e UTF-8 em `setlocale`; por isso letras de dois bytes (`.932`) não funcionam. Nomes de dias, meses e moeda de outros idiomas.
- 921 das 2.484 funções que a `ucrtbase` do Windows exporta existem aqui.

## Fontes
- "C runtime library reference", "UCRT alphabetical function reference" e "x64 exception handling", Microsoft Learn; norma C17; IEEE 754.
- Escrita de conhecimento prévio; **falta conferir com as páginas na revisão**.
- Fórmulas matemáticas: séries, produtos e recorrências de domínio público, com tabelas geradas por `ferramentas/tabelas_mat.py`.
- Nenhum código da biblioteca C da Microsoft, do SDK ou de outra biblioteca C foi consultado.
- Experimentos no Windows 11 Pro 10.0.26300, em 22 e 23/12/2026: `testes/diferencial/biblioteca_c.py` e os programas citados nos critérios.

## Comportamento
### Forma
- **R1** Há uma `ucrtbase.dll` com tudo. `api-ms-win-crt-*` leva a ela. `vcruntime140.dll` e `vcruntime140_1.dll` repassam o que a `ucrtbase` já tem e somam o tratamento de `__try`. Todas usam só a `kernel32`.
- **R2** Parâmetro proibido: anota `errno`, chama o tratador da thread ou, sem ele, o do processo. Sem nenhum, encerra com 0xc0000409.
- **R3** Erro do sistema vira `errno`; código desconhecido, inclusive 0, vira 22.

### Início e fim
- **R4** Voltar de `main` ou chamar `exit`: `atexit` do último ao primeiro, depois grava os fluxos. `_exit` e `ExitProcess` gravam a saída padrão, sem `atexit`. `quick_exit` só roda `at_quick_exit`. `_cexit` roda tudo e continua.
- **R5** `abort` termina com 0xc0000409, ou 3 depois de `_set_abort_behavior(0, 3)`. `raise` sem tratador: 3. Acesso inválido sem tratador: 0xc0000005.
- **R6** `_spawn*` e `_exec*`: argumentos unidos por um espaço, sem aspas. Nome com ponto é usado como está; sem ponto, tenta `.com`, `.exe`, `.bat`, `.cmd`. As versões `p` só olham o `PATH` se o nome não tiver `/`, `\` ou `:`. Nome ou primeiro argumento nulo ou vazio, ou modo acima de 4: 22 com aviso. Ausente: 2. Arquivo que não é programa: 22. Ambiente próprio ganha as variáveis ocultas `=X:` e `SystemRoot`. `_exec*` termina o pai com 0.
- **R7** `_cwait` com handle errado: -1, `errno` 10 e estado -1. O filho herda os descritores abertos, menos os `_O_NOINHERIT`.

### Fluxos e descritores
- **R8** Texto: `\r\n` vira `\n` na leitura, e o contrário na gravação. Ctrl+Z encerra a leitura e, se for o último byte ao abrir para leitura e gravação, é removido.
- **R9** `ccs=`, `_O_U8TEXT`, `_O_U16TEXT` e `_O_WTEXT`: a marca do início do arquivo decide. `_O_WTEXT` sem marca só é UTF-16 quando cria ou corta para só gravar. Quantidade ímpar de bytes: 22 com aviso, mesmo depois de `_setmode` para binário.
- **R10** Leitura UTF-8 pede ao arquivo `max(n/2, 4)` bytes e devolve a letra partida do fim. O começo dela é procurado nos cinco últimos bytes; sem achar, 42. Se vierem mais de `n` bytes crus, vale o último erro do sistema, que pode ser de uma chamada anterior: 5 vira 9, 109 vira fim do arquivo.
- **R11** `ungetc` só vale com o fluxo em leitura, ou logo depois de gravar em um fluxo que também lê. Com a espera cheia desde o início, é recusado.
- **R12** Leitura logo depois de gravar, sem `fflush` nem `fseek`, não é recusada: devolve o que houver na espera, que nasce zerada. Sem espera, falha se a última gravação foi byte a byte. Letras largas sempre são gravadas byte a byte. Gravar logo depois de ler só dá certo se a leitura chegou ao último byte do arquivo.
- **R13** `fflush` durante a leitura não mexe na espera. Em fluxo binário só de leitura, `fseek` para dentro da espera só anda nela, sem reler o arquivo; `rewind` e `SEEK_END` releem. Em fluxo só de leitura com espera automática, a primeira leitura depois de um `fseek` é de 512 bytes, e as seguintes, de 4096.
- **R14** `ftell` em texto é uma estimativa a partir da espera, com os mesmos enganos do Windows em UTF-8.

### `printf`
- **R15** Conversão desconhecida mostra a própria letra; `%` incompleto no fim some. As versões `_s` recusam os dois com 22.
- **R16** `%lc` sem equivalente é omitido, com `errno` 42, e o texto segue; `%ls`, nesse caso, encerra com -1. `%#p` não põe `0X`. `%#.0f` de infinito e NaN põe um ponto depois da primeira letra.
- **R17** Quando não cabe: `_snprintf` não põe o zero final e devolve -1; `snprintf` põe e devolve o tamanho; as `_s` esvaziam o texto e avisam, salvo `_TRUNCATE`.

### `scanf`
- **R18** Inteiros são lidos em 64 bits, com teto e `errno` 34; tipos menores guardam a parte baixa.
- **R19** `%Nc` com texto curto falha. Tamanho zero nas `_s`: 12. `%%` e conversão desconhecida não pulam brancos.
- **R20** Devolve -1 quando para no fim do texto sem ter guardado nada.

### Datas
- **R21** `gmtime` calcula o dia da semana de datas negativas arredondando para zero; `localtime`, para baixo.
- **R22** `mktime` que falha ainda corrige o mês, se o ano pedido estiver entre 1969 e 3002.
- **R23** `strftime`: letras entram enquanto cabem, números com zeros só inteiros, e os sem zeros perdem os algarismos da frente. A versão larga que não cabe deixa o texto parcial, com a primeira letra zerada.

### Idioma
- **R24** `setlocale("")` dá `Portuguese_Brazil.1252` na máquina medida, e `.UTF8`, `Portuguese_Brazil.utf8`. `POSIX` e `C.UTF-8` são recusados.
- **R25** Em UTF-8, `mbtowc` guarda a letra partida para a próxima chamada e devolve -1 sem `errno`; `mblen` não guarda. Letra fora do plano básico vira U+FFFD. Sequência inválida: 42.

### Matemática
- **R26** Domínio: 33, com a exceção "inválido". Estouro: 34. Zero por falta de alcance: sem erro em `exp`; 34 em `erfc`, `scalbn`, `ldexp`, `tgamma`; em `pow`, 34 só enquanto `|y·ln x| < 1024`; em `powf`, nunca.
- **R27** NaN: um grupo (`sin`, `log`, `sqrt`, `pow`...) devolve NaN negativo no erro de domínio e tira a sinalização; o outro devolve positivo e a mantém. `fmod` e `remainder` de 64 bits devolvem o NaN do segundo argumento. Em `pow`, NaN na base com expoente ímpar volta sem o sinal, com o mesmo conteúdo; em `powf`, o sinal fica.
  - Quem ganha: `atan2`, `fmod` e `remainder` de 64 bits, o segundo argumento; `fma`, o segundo fator, depois o primeiro, depois a parcela; os demais, o primeiro.
  - Aviso "inválido" com NaN sinalizador: a maioria não levanta. Levantam: `exp2`, `ceil`, `floor`, `trunc`, `rint`, `nearbyint`, `remainder`, `fma`, `modf`, `hypot`, `fmodf` e Bessel, e, só em 64 bits, `pow`; só em 32, `atanf`, `sinhf`, `coshf`, `log2f`, `atan2f` e `nextafterf` (nesta, só pelo segundo argumento). `_jn`, `_yn`, `_j0` e `_j1` levantam com qualquer NaN; `_y0` e `_y1`, só com o sinalizador. `ldexp` e `frexp` ainda dão 33 com o sinalizador; `_logbf` dá 33 com qualquer NaN, sem aviso.
  - `powf` com sinalizador: elevado a zero, volta sem sinal; 1 elevado a ele dá 1,5. `ffc00000` na base perde para um NaN no expoente.
  - `hypot` com NaN: o outro argumento a partir de 2^512 (2^64 em 32 bits) levanta excesso; em 64 bits, um infinito cala o sinalizador.
- **R28** `remquo` com argumento inválido: quociente 0, sem `errno` se já havia NaN.

- **R30** `_y1(x)` dá `-inf`, com aviso de excesso e sem `errno`, quando `1/x` estoura (x até 5,56e-309), embora o valor exato ainda caiba. `_yn` dá infinito na primeira ordem que estoura e na seguinte, e NaN negativo, com aviso de inválido e de excesso, da segunda em diante. `_jn` com ordem acima de x tem a mesma fronteira: 0 com aviso de excesso, depois NaN; o sinal do 0 é o de `_j0` dividido pelo infinito da conta. Nada disso anota `errno`.

### Ordenação
- **R31** `qsort` e `qsort_s` pedem as mesmas comparações, na mesma sequência, e deixam os itens iguais na mesma ordem que o Windows. Medido em 3.000 listas (E3 da [U06](../U06/SPEC.md)); o teste `biblio` confere a sequência e a ordem.

### `__try` e saltos
- **R29** `longjmp` roda os `__finally` do caminho. Medido com programas compilados pelo `clang`.

## Tolerâncias da comparação matemática
O valor de `errno`, o sinal e os avisos de inválido, divisão por zero e excesso são sempre exigidos iguais. Os avisos de falta de alcance e de resultado inexato **não são comparados**; já se sabe que o de falta difere em Bessel com números minúsculos. O número pode diferir até:

| Função | Diferença aceita |
|---|---|
| `sqrt`, `fma`, `fmod`, `remainder`, arredondamentos, `ldexp`, `frexp` e afins | nenhuma |
| `sin`, `exp`, `log`, `pow` e as demais não citadas | 1 número vizinho |
| `acosh`, `asinh`, `atanh`, `cbrt`, `expm1` | 2 vizinhos |
| `erf`, `erfc` | 3 vizinhos |
| `tgamma` | 1e-13 relativo; 1e-6 em 32 bits |
| `lgamma` | 1e-13 · max(1, \|x\|); 1e-6 em 32 bits |
| `_j0`, `_j1`, `_jn`, `_y0`, `_y1`, `_yn` | 1e-13 + 1e-15 · √\|x\|; para \|x\| ≥ 1e15, só se exige que o nosso valor fique entre -1 e 1 (ver E6) |

Aqui, portanto, "1 para 1" não é bit a bit. Igualar o último bit exigiria conhecer as contas internas da Microsoft, o que a regra 4 não permite.

## Diferenças conhecidas
- **E1** A página ANSI no Linux é UTF-8; na máquina medida é 1252. Os testes evitam acentos nesses argumentos.
- **E2** `ftell` do Windows leva estado de um arquivo UTF-8 para outro. O nosso não; o comparador zera esse estado.
- **E3** `lgamma` perto dos inteiros negativos: o Windows perde precisão, o nosso não. O comparador conta esses casos à parte, como "perto de polo".
- **E4** `_spawnve` com ambiente próprio derruba o Windows se o processo não tiver nenhuma variável `=X:`. O nosso funciona. O teste cria a variável.
- **E5** Exportamos `getpid`, `unlink`, `hypotf`, `hypotl` e mais seis nomes que a DLL do Windows não tem.
- **E6** Bessel: a tolerância acima é larga porque o Windows perde precisão perto dos zeros dessas funções, e isso não aparece como "1 vizinho". Comparado com a conta exata (cerca de 30 mil valores), o maior erro foi:

  | Faixa de x | Windows, erro absoluto | Windows, em vizinhos | Nosso, em vizinhos |
  |---|---|---|---|
  | até 0,001 | 2,4e-16 | 1,6 | 1 |
  | 0,001 a 25 | 9,7e-15 | 12 mil | 0,5 |
  | 25 a 1e6 | 4,3e-14 | 31 milhões | 0,5 |
  | 1e6 a 1e9 | 1,3e-12 | 7,5e10 | 0,5 |
  | 1e9 a 1e12 | 2,0e-11 | 7,0e12 | 0,5 |
  | 1e12 a 1e15 | 1,2e-9 | 7,7e16 | 0,5 |
  | 1e15 a 1e30 | 8,3e-9 | 7,2e18 | 0,5 |

  Em `_jn` com a ordem maior que x e perto dele, o Windows erra já na 5ª casa ou antes: `_jn(100000, 99999.0)` dá 0,0026 lá e 0,0094 aqui. `bessel.py` aceita até 1e-3 de distância nesses casos e os conta à parte. São os maiores erros vistos em sorteio, não um limite provado.

## Experimentos
`biblioteca_c.py` sorteia argumentos, chama as duas bibliotecas no mesmo Windows e compara retorno, `errno`, avisos, memória e arquivo gravado. Os números da última rodada estão em `Resultado`.

`nan.py` passa NaN comuns e sinalizadores, dos dois sinais, por todas as funções matemáticas, em C, e compara os bits, o `errno` e os avisos: 8.110 casos, 0 diferenças. Até 24/12/2026 `biblioteca_c.py` não comparava os avisos quando havia NaN; agora compara.

`bessel.py` confere as funções de Bessel: compara com o Windows os números minúsculos as ordens até 900 e a fronteira em que a conta do Windows estoura, com os casos que já falharam fixos no começo, e mede o nosso valor contra a conta exata do pacote `mpmath`, usado só no teste.

## Resultado
Rodada de 24/12/2026, semente 20261224, **0 diferenças** fora das listadas acima:

| Grupo | Casos |
|---|---|
| matemática | 273.762 |
| arquivos (sequências de operações) | 1.573 |
| texto | 219.815 |
| letras | 361.574 |
| inteiros | 213.554 |
| reais | 236.636 |
| datas | 303.321 |
| `printf` | 142.945 |
| `scanf` | 185.686 |

`bessel.py`, sementes 5 a 8: 1,2 milhão de comparações e 4 mil conferências com conta exata, 0 falhas. A primeira versão desta etapa tinha um erro em `_y1` com números minúsculos, achado por uma semente nova, e não sorteava `_jn` e `_yn`, onde havia outros.

No Linux, `executar.py` fez 212 execuções sem falha, contando os programas das outras partes. O sorteio não prova que não haja outros cantos: as últimas diferenças só apareceram depois de milhares de sequências de arquivo.

## Dúvidas abertas
- Outros idiomas do Windows e outras versões da `ucrtbase` não foram medidos.
- Comportamento com várias threads no mesmo fluxo só foi testado em `threads.c`.

## Critérios de aceite
- [x] Sorteio sem diferenças nos nove grupos, com as tolerâncias acima.
- [x] No Linux, com as nossas DLLs e em duas bases, saída igual à do Windows: `ola_c`, `linguagem`, `arquivos_c`, `excecoes`, `desenrolar`, `threads`, `processos`, `fatal`, `fim`, `gerados`, `biblio` e `fluxos`.
- [ ] Programa em C++ ligado às DLLs.
- [ ] Um programa open source real, sem mudança.
- [ ] Fontes conferidas e spec revisada por uma pessoa.

## Revisão
- [ ] Sem código ou pseudocódigo de terceiros
- [ ] Sem nomes internos não documentados
- [ ] Toda afirmação tem fonte ou experimento
