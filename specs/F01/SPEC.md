# F01 · Atalho `.lnk` (leitura)

| Campo | Valor |
|---|---|
| Estado | em revisão; implementação em `crates/formatos/src/lnk.rs` e `lnk/ids.rs` |
| Analista | sessões assistidas por IA, 22 e 24/12/2026 |
| Revisor | pendente |
| Exceção da seção 4 usada? | não |
| Depende de | nada |

## Objetivo
Ler um atalho e obter destino, argumentos, pasta de trabalho, ícone e modo de janela.

## Fora do escopo
Gravar atalhos, procurar destino que mudou de lugar, expandir variáveis e itens virtuais da lista de IDs (painel de controle, aplicativos da loja), que não são arquivos.

## Fontes
- [MS-SHLLINK], Microsoft Open Specifications. Conferidas em 22/12/2026 as seções 2.1, 2.1.1, 2.3, 2.4 e 2.5; em 24/12/2026 as que faltavam: 2.1.3 (tecla), 2.2 (lista de IDs), 2.3.1 e 2.3.2 (volume e rede), 2.5.1 a 2.5.11 (blocos extras), o exemplo 3.1 e as notas do apêndice. Nada divergiu do que já estava escrito.
- O documento trata o conteúdo de cada item da lista de IDs como opaco. O exemplo 3.1 mostra alguns itens; as regras de R11 a R14 vêm de E5.
- Experimentos abaixo.

## Comportamento

Todos os números são little-endian.

**Cabeçalho, 0x4C bytes**

| Posição | Tamanho | Campo |
|---|---|---|
| 0x00 | 4 | Tamanho do cabeçalho, sempre 0x4C |
| 0x04 | 16 | GUID `00021401-0000-0000-C000-000000000046` |
| 0x14 | 4 | Opções (bits) |
| 0x18 | 4 | Atributos do destino |
| 0x1C, 0x24, 0x2C | 8 cada | Criação, acesso e escrita do destino (FILETIME, UTC) |
| 0x34 | 4 | Tamanho do destino, 32 bits baixos |
| 0x38 | 4 | Índice do ícone, com sinal |
| 0x3C | 4 | Modo de janela: 1 normal, 3 maximizada, 7 minimizada, qualquer outro valor = normal |
| 0x40 | 2 | Tecla de atalho: byte baixo = tecla; alto = 1 Shift, 2 Ctrl, 4 Alt |
| 0x42 | 10 | Reservado |

**Opções usadas aqui:** bit 0 lista de IDs; 1 informação de local; 2 nome; 3 caminho relativo; 4 pasta de trabalho; 5 argumentos; 6 local do ícone; 7 textos em UTF-16; 8 ignorar a informação de local.

**Requisitos**
- **R1** Rejeitar arquivo menor que 0x4C, com tamanho de cabeçalho diferente ou GUID diferente.
- **R2** Se o bit 0 estiver ligado, segue um tamanho de 2 bytes e a lista, que é preservada como bytes.
- **R3** Se o bit 1 estiver ligado, segue um bloco cujos 4 primeiros bytes dão o tamanho total, incluindo eles mesmos.
  Dentro dele, com posições contadas do início do bloco: 0x04 tamanho do cabeçalho interno; 0x08 opções (bit 0 = destino local); 0x10 caminho-base; 0x18 sufixo. Se o cabeçalho interno tiver 0x24 bytes ou mais, 0x1C e 0x20 apontam as versões UTF-16. Os textos terminam em zero, e o destino é base + sufixo, com exatamente uma barra entre os dois (E4). A versão UTF-16 vale quando sua posição não é zero.
  Com o bit 8 das opções principais ligado, o bloco é pulado, mas não interpretado. Que os bytes continuam presentes é inferência nossa.
- **R4** Seguem os textos dos bits 2 a 6, nessa ordem e só os presentes. Cada um tem contagem de **caracteres** em 2 bytes e não tem terminador.
- **R5** Com o bit 7 ligado, os textos são UTF-16. Desligado, usam a página de código do sistema, informada por quem chama.
- **R6** Depois vêm blocos extras: tamanho em 4 bytes (incluindo eles) e assinatura em 4 bytes. Tamanho menor que 4 encerra a lista. O fim do arquivo também encerra: tolerância nossa, não prevista no documento.
- **R7** Bloco extra desconhecido é preservado e não causa erro.
- **R9** Opção bit 1 do bloco de local = destino de rede. A posição em 0x14 aponta outro bloco: 0x00 tamanho; 0x04 opções (bit 0 = há letra de unidade, bit 1 = há tipo de provedor); 0x08 posição do nome da pasta compartilhada; 0x0C posição da letra; 0x10 tipo de provedor. Se a posição do nome passar de 0x14, há em 0x14 e 0x18 as posições em UTF-16. O destino é nome + sufixo, com uma barra. Letra e provedor não mudam o destino (E4).
- **R10** Com o bit 9 das opções, o bloco extra 0xA0000001 (exatos 0x314 bytes) traz o destino com variáveis: 260 bytes em texto antigo e 520 em UTF-16. Só o UTF-16 é usado e só o primeiro bloco conta. É esse o destino que o Windows informa; sem ele, vale a lista de IDs (E4).
- **R11** A lista de IDs é uma sequência de itens: tamanho em 2 bytes (incluindo eles), tipo em 1 byte, conteúdo. Tamanho zero encerra. O destino parte de:

  | Começo da lista | Raiz do caminho |
  |---|---|
  | Tipo 0x1F com `20D04FE0-3AEA-1069-A2D8-08002B30309D` em 4 | o próximo item é uma unidade |
  | Tipo 0x1F com `F02C1A0D-BE21-4350-88B0-7367FC96EF3C` em 4 | os próximos são servidor e pasta compartilhada |
  | Tipo 0x1F com outro identificador | a pasta que ele identifica, resolvida por quem chama |
  | Item de arquivo ou pasta, ou lista vazia | área de trabalho do usuário; com o bit 8 do tipo, a de todos |

- **R12** Itens que começam caminho:
  unidade: tipo & 0x70 = 0x20, menos 0x21 e 0x2E, 25 bytes ou mais, texto de 1 a 3 letras em 3;
  servidor: assinatura `BB AF 93 3B` em 6;
  pasta compartilhada: tipo & 0x70 = 0x40, menos 0x47 e 0x4E, opções em 4 (0x80 há descrição, 0x40 há comentário, 0x10 há cópias de tudo em UTF-16) e textos a partir de 5. A cópia UTF-16 tem preferência. Todo texto anunciado precisa terminar antes dos 2 últimos bytes. Servidor sozinho não é caminho.
- **R13** Arquivo ou pasta: tipo & 0x70 = 0x30; bit 0 pasta, bit 1 arquivo, bit 2 nome em UTF-16. O nome curto está em 14. Os 2 últimos bytes dão a posição dos blocos do fim: tamanho (2), versão (2), assinatura 0xBEEFxxxx (4). O 0xBEEF0004, da versão 3 em diante, tem em 16 a posição do nome longo, em UTF-16. Ela não pode ser menor que 0x14 (0x26 a partir da versão 7); o mesmo vale para as posições opcionais em 18 e, a partir da versão 7, em 36. Se algo no bloco não serve, vale o nome curto.
  O tipo 0x74 guarda um item desses dentro: `CFSF` em 6, item interno em 10, zero de 2 bytes, e os identificadores `5E591A74-DF96-48D3-8D67-1733BCEE28BA` e `DFFACDC5-679F-4156-8947-C5C76BC0B67F`. A pasta do usuário (`59031A47-3F72-44A7-89C5-5595FE6B30EE`) só aceita esse tipo logo abaixo.
- **R14** O penúltimo item não pode ser arquivo. Quando a lista parte da área de trabalho, nenhum item acima do último pode ser arquivo, nem se chamar `.` ou `..`, nem ter `" * / < > ? |` ou caractere de controle; a conferência para no primeiro item com o bit 0x80 do tipo.
  Lista que não segue R11 a R14 não tem caminho; isso não é erro do atalho.
- **R8** Tamanho que passe do fim do arquivo gera erro com a posição. Nunca ler fora do limite nem entrar em pânico.

## Experimentos

**E1 · Atalho criado pela API pública `WScript.Shell`** (Windows 11 Pro 10.0.26300)

Entrada: destino `cmd.exe`, argumentos `/k echo oi`, pasta `C:\`, descrição `teste`, janela maximizada, ícone índice 2, tecla Ctrl+Alt+K.

| Observado | Valor | Confirma |
|---|---|---|
| Opções | 0x000040FF | bits 0 a 7 ligados, mais o bit 14, fora do escopo |
| Tamanho e data de escrita | iguais aos do destino | cabeçalho |
| Ícone / janela / tecla | 2 / 3 / 0x064B | cabeçalho |
| Lista de IDs | 309 bytes, próximo bloco em 0x183 | R2 |
| Informação de local | 74 bytes | R3 |
| Textos | nome, relativo, pasta, argumentos, ícone, todos corretos | R4, R5 |
| Blocos extras | 5, assinaturas 0xA0000007, 05, 0B, 03 e 09 | R6 |
| Fim da leitura | byte 1805 de 1805 | sequência completa |

**E2 · Comparação com o Windows** (mesma versão, 169 atalhos do menu Iniciar e da área de trabalho pública)

O leitor abriu todos. Argumentos e pasta de trabalho iguais aos do `WScript.Shell` em 169 de 169. Destino igual nos 115 que trazem caminho local; os outros 54 não trazem.

**E3 · Mutações:** 30 milhões de atalhos corrompidos ao acaso (127 s), sem pânico.

**E4 · Destinos de local, de rede e com variáveis** (24/12/2026, mesma versão)

Atalhos criados pela API pública (`IShellLinkW`, `IPersistFile`) e lidos dos dois lados. A rede é a própria máquina (`\\localhost\C$`), sem criar compartilhamento. `atalhos_windows.py --criados`: 24 atalhos, 0 divergências em destino, argumentos, pasta, nome, ícone, janela e tecla; 13 têm destino de rede e 15 têm variáveis.

O bloco de local sozinho não dá caminho em `GetPath`: ele só é usado por `Resolve`, quando a lista aponta para algo que não existe. Por isso os blocos montados à mão são conferidos por `Resolve`, contra arquivos que existem.

**E5 · Lista de IDs** (24/12/2026, mesma versão)

Listas reais, montadas à mão e com um byte trocado, dadas a `SHGetPathFromIDListW`.

| Comparação | Quantidade | Divergências |
|---|---|---|
| `atalhos_windows.py`: atalhos do menu Iniciar, da mesa e do perfil | 211 atalhos | 0 |
| `atalhos_windows.py --montados`, sementes 1 a 10 | 4.400 atalhos: 3.995 listas e 400 blocos de local e de rede | 0 |

O Windows ainda normaliza o caminho que devolve (tira espaço e ponto do fim, resolve `..`). Isso é da API de caminhos, não do formato, e o leitor devolve o que está escrito.

## Limites conhecidos
- Pasta compartilhada sem `\\servidor` no texto: o Windows usa o nome que está nas propriedades do item do servidor. O leitor diz que não há caminho. Só apareceu em listas estragadas; o comparador conta à parte.
- As propriedades do item do servidor não são conferidas; o Windows recusa a lista se estiverem estragadas.
- Item de nome vazio no meio de uma lista que parte da área de trabalho: o Windows aceita uns e recusa outros, sem regra que tenhamos achado. O leitor aceita. Pasta sem nome não existe, então só aparece em lista estragada.
- Bloco com destino local e de rede juntos: os montados à mão não foram resolvidos pelo Windows, então o comportamento não foi verificado.
- Nos atalhos com o bloco 0xA000000B, o Windows refaz o começo do caminho e pode mudar maiúsculas; o comparador ignora a caixa nesse campo.

## Dúvidas abertas
- Textos sem UTF-16: precisa de amostra antiga ou montada à mão.

## Critérios de aceite
- [x] Reproduz todos os valores de E1 (refeito em 24/12/2026: só mudou o tamanho total, 1813 bytes, por causa dos caminhos).
- [x] Um teste para cada requisito R1 a R14.
- [x] Lê todos os atalhos do menu Iniciar de uma máquina de teste sem erro (E2).
- [ ] Fuzzing de 1 hora sem pânico.

## Revisão
- [x] Sem código ou pseudocódigo de terceiros
- [x] Sem nomes internos não documentados
- [x] Toda afirmação tem fonte ou experimento, ou está marcada como inferência
- [ ] Revisão feita por uma pessoa
