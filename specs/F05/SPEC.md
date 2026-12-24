# F05 · Arquivo binário do registro (hive)

| Campo | Valor |
|---|---|
| Estado | rascunho, primeira etapa implementada; código em `crates/formatos/src/hive.rs` e `maiusculas.rs` |
| Analista | sessão assistida por IA, 23/12/2026 |
| Revisor | pendente |
| Exceção da seção 4 usada? | não |
| Depende de | F04 |

## Objetivo
Ler os arquivos do registro com o mesmo resultado da API e gravar arquivos que o Windows abre.

## Fora do escopo desta etapa
- Recuperar com os arquivos `.LOG1` e `.LOG2` uma gravação interrompida. `Hive::completo` avisa quando ela é necessária.
- Alterar um arquivo no lugar: a gravação monta sempre um novo.

## Fontes
- O formato não tem spec oficial. Nomes e posições vieram do conhecimento público sobre ele, sem consultar código de terceiros, e foram conferidos nos experimentos. As três descrições abaixo foram achadas depois da implementação, em 23/12/2026, pela sessão de coordenação, também assistida por IA. A sessão que escreveu esta spec não as leu.
  - NIST CFTT, "Windows Registry Forensic Tool Specification", rascunho 2 da v1.0, 27/06/2018, seções 5.1, 5.4 e 5.5: <https://www.nist.gov/system/files/documents/2018/06/28/wrt-spec-v1.0-public-draft-2.pdf>. Confirma `regf`, `hbin` em múltiplos de 4096, o tamanho negativo das células em uso, os tipos `nk`, `lf`, `lh`, `ri`, `li`, `vk`, `sk` e `db`, e a recuperação por `.LOG`, `.LOG1` e `.LOG2`.
  - Mark Russinovich, "Inside the Registry", Microsoft: <https://learn.microsoft.com/en-us/previous-versions/cc750583(v=technet.10)>. Confirma a estrutura geral, os dois números de gravação, a soma, a ordem das filhas e a contagem de usos do `sk`. Não traz posições.
  - Maxim Suhanov, "Windows registry file format specification", indicada pelo NIST: <https://github.com/msuhanov/regf>. Confirma as posições e os números de R1 a R6. R7 a R9 só foram conferidas por um resumo.
- **Não verificado:** a licença do texto de Suhanov e o modo como o autor descobriu o formato. Para a revisão humana.
- "RegLoadAppKeyW" e "RtlUpcaseUnicodeChar", Microsoft Learn; escrita de conhecimento prévio.
- Experimentos no Windows 11 Pro 10.0.26300, em 23/12/2026: `testes/diferencial/hive_windows.py` e `hive_pedacos.py`. Só usam arquivos particulares, criados na hora; o registro do computador não é lido nem alterado.

## Formato
Tudo é little-endian. Posições de célula contam a partir do fim do cabeçalho, e `FFFFFFFF` é nenhuma.

- **R1** Cabeçalho de 4096 bytes:

| Posição | Conteúdo |
|---|---|
| 0x00 | `regf` |
| 0x04 e 0x08 | número da gravação, no começo e no fim dela; diferentes se foi interrompida |
| 0x0C | hora, em intervalos de 100 ns desde 1601 |
| 0x14 e 0x18 | versão: 1 e de 3 a 6 |
| 0x1C e 0x20 | tipo 0 e formato 1 |
| 0x24 | célula da chave raiz |
| 0x28 | tamanho dos blocos; o arquivo pode ser maior |
| 0x1FC | ou exclusivo das 127 palavras anteriores; 0 vira 1, e `FFFFFFFF` vira `FFFFFFFE` |

- **R2** Blocos em múltiplos de 4096 bytes: `hbin`, posição, tamanho e, no primeiro, a hora em 0x14. As células começam em 0x20 e enchem o bloco.
- **R3** Célula: tamanho de 32 bits, com ele incluído, múltiplo de 8 e negativo se em uso.
- **R4** Chave, `nk`:

| Posição | Conteúdo |
|---|---|
| 0x02 | opções: 0x20 é nome de um byte por letra; 0x0C, a raiz |
| 0x04 | hora da mudança |
| 0x10 | chave mãe |
| 0x14 e 0x1C | quantas filhas e a lista delas |
| 0x24 e 0x28 | quantos valores e a lista deles |
| 0x2C e 0x30 | segurança e classe |
| 0x34 a 0x40 | maiores tamanhos, em bytes: nome de filha, classe de filha, nome de valor e dado |
| 0x48 e 0x4A | tamanhos do nome e da classe; o nome vem em 0x4C |

- **R5** Lista de filhas: `li` (só posições), `lf` e `lh` (posição e 4 bytes de ajuda) ou `ri` (lista de listas). A ordem é a do nome em maiúsculas, por unidade de 16 bits.
- **R6** A ajuda de `lf` são as quatro primeiras letras, ou zero se alguma não couber em um byte. A de `lh`, a partir da versão 1.5, é a soma das letras maiúsculas, multiplicando por 37 a cada passo.
- **R7** Valor, `vk`: tamanho do nome em 0x02, tamanho dos dados em 0x04, dados em 0x08, tipo em 0x0C e, em 0x10, 1 se o nome tem um byte por letra. O nome vem em 0x14. Com o bit alto do tamanho, os dados (até 4 bytes) estão no próprio 0x08.
- **R8** A partir da 1.4, dados acima de 16344 bytes ficam numa célula `db`, com quantidade, lista de pedaços e 4 bytes de sobra. Cada pedaço tem 16344 bytes de dados, e o último, só o que falta.
  - **Gravação:** a célula de todos os pedaços tem espaço para 16344 bytes, até a do último. Medido no Windows 11 26300, nas versões 1.4 a 1.6: ele reserva 16352 bytes mesmo para 1 byte de dados. Ao carregar arquivos nossos com a última célula curta, ele descartou o valor. Não sabemos se outras versões do Windows fazem o mesmo.
  - **Leitura:** aceitamos a última célula de qualquer tamanho em que os dados caibam.
  - A descrição de Suhanov diz que o último pedaço não ocupa os 16344 bytes. Isso combina com o tamanho dos dados, não com o da célula que medimos.
- **R9** Segurança, `sk`: seguinte e anterior numa roda em 0x04 e 0x08, usos em 0x0C, tamanho em 0x10 e descritor em 0x14.
- **R10** Um byte por letra vale para nomes só com letras até U+00FF.
- **R11** Maiúsculas: tabela própria do Windows, letra por letra. São 973 letras; as mais novas do Unicode, como o georgiano, ficam como estão.

## Observado para a A05
Ao ler um valor de texto que não termina em zero, com pelo menos 2 bytes sobrando, a API escreve um zero de 2 bytes na última posição par. O arquivo guarda os bytes originais.

## Escolhas nossas
- Lista com quantidade de filhas diferente da anotada é erro.
- Cada lista gravada tem até 500 chaves.

## Diferenças conhecidas
- **D1** O Windows conserta alguns arquivos estragados ao abrir. Nós damos erro. Não testamos arquivos estragados no Windows, porque quem os lê é o kernel e um defeito dele poderia derrubar o computador.
- **D2** Leitura de arquivos 1.4 a 1.6 feitos pelo Windows só foi comparada depois de ele mexer nos nossos. O `NTUSER.DAT` padrão, 1.5, é lido inteiro, mas a API recusa abri-lo assim, por ter chaves com seguranças diferentes; a comparação foi feita depois de regravado.

## Critérios de aceite
- [x] Arquivos do Windows lidos igual à API: 445 sorteados e 188 mil itens, com nomes malformados, 2.300 filhas e dados de até 70.000 bytes.
- [x] Arquivos gravados por nós, nas quatro versões, abertos e alterados pelo Windows, com o mesmo conteúdo: 113 sorteados, mais o `NTUSER.DAT` padrão.
- [x] 20.000 arquivos estragados lidos sem travar nem quebrar.
- [ ] Recuperação por log.
- [ ] Fontes conferidas e spec revisada por uma pessoa.
