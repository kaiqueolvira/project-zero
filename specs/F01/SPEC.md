# F01 · Atalho `.lnk` (leitura)

| Campo | Valor |
|---|---|
| Estado | em revisão; já há implementação provisória em `crates/formatos/src/lnk.rs` |
| Analista | sessão assistida por IA, 22/12/2026 |
| Revisor | pendente |
| Exceção da seção 4 usada? | não |
| Depende de | nada |

## Objetivo
Ler um atalho e obter destino, argumentos, pasta de trabalho, ícone e modo de janela.

## Fora do escopo
Gravar atalhos, destino de rede, resolver destino que mudou de lugar e interpretar os itens da lista de IDs.

## Fontes
- [MS-SHLLINK], Microsoft Open Specifications. Conferidas em 22/12/2026 as seções 2.1, 2.1.1, 2.3, 2.4 e 2.5. As posições foram calculadas pela soma dos tamanhos dos campos. Não foram lidas a 2.1.3 (tecla), a 2.3.2 (rede) nem as páginas de cada bloco extra: tecla e tamanho dos blocos vêm de E1.
- Experimento E1, abaixo.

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
  Dentro dele, com posições contadas do início do bloco: 0x04 tamanho do cabeçalho interno; 0x08 opções (bit 0 = destino local); 0x10 caminho-base; 0x18 sufixo. Se o cabeçalho interno tiver 0x24 bytes ou mais, 0x1C e 0x20 apontam as versões UTF-16. Os textos terminam em zero, e o destino é base + sufixo.
  Com o bit 8 das opções principais ligado, o bloco é pulado, mas não interpretado. Que os bytes continuam presentes é inferência nossa.
- **R4** Seguem os textos dos bits 2 a 6, nessa ordem e só os presentes. Cada um tem contagem de **caracteres** em 2 bytes e não tem terminador.
- **R5** Com o bit 7 ligado, os textos são UTF-16. Desligado, usam a página de código do sistema, informada por quem chama.
- **R6** Depois vêm blocos extras: tamanho em 4 bytes (incluindo eles) e assinatura em 4 bytes. Tamanho menor que 4 encerra a lista. O fim do arquivo também encerra: tolerância nossa, não prevista no documento.
- **R7** Bloco extra desconhecido é preservado e não causa erro.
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

## Dúvidas abertas
- Destino de rede, e destino dos atalhos sem caminho local.
- Textos sem UTF-16: precisa de amostra antiga ou montada à mão.

## Critérios de aceite
- [ ] Reproduz todos os valores de E1.
- [x] Um teste para cada requisito R1 a R8.
- [x] Lê todos os atalhos do menu Iniciar de uma máquina de teste sem erro (E2).
- [ ] Fuzzing de 1 hora sem pânico.

## Revisão
- [x] Sem código ou pseudocódigo de terceiros
- [x] Sem nomes internos não documentados
- [x] Toda afirmação tem fonte ou experimento, ou está marcada como inferência
- [ ] Revisão feita por uma pessoa
