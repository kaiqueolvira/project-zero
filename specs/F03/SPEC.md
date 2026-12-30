# F03 · Recursos de executáveis (leitura)

| Campo | Valor |
|---|---|
| Estado | em revisão; implementação em `crates/formatos/src/recursos.rs` e `recursos/` |
| Analista | sessões assistidas por IA, 22 e 24/12/2026 |
| Revisor | pendente |
| Exceção da seção 4 usada? | não |
| Depende de | F02 |

## Objetivo
Listar os recursos de um executável e interpretar textos, informação de versão, ícones, cursores, menus, diálogos e teclas de atalho.

## Fora do escopo
Gravar recursos; escolher idioma, arquivo de tradução ou a melhor imagem de um grupo (escolhas da API, não do formato); cursores animados (tipos 21 e 22); fontes e tabelas de mensagens.

## Fontes
Páginas da Microsoft Learn, conferidas em 24/12/2026 contra os requisitos:
- "PE Format", seção ".rsrc" (R1 a R4);
- "Resource File Formats", `VS_VERSIONINFO`, `StringFileInfo`, `StringTable`, `String`, `VarFileInfo`, `Var` e `VS_FIXEDFILEINFO` (R6, R7);
- `NEWHEADER`, `RESDIR`, `ICONRESDIR`, `CURSORDIR` e `LOCALHEADER` (R9, R10);
- `MENUHEADER`, `MENUITEMTEMPLATE`, `NORMALMENUITEM`, `POPUPMENUITEM`, `MENUEX_TEMPLATE_HEADER` e `MENUEX_TEMPLATE_ITEM` (R12, R13);
- `ACCELTABLEENTRY` e "ACCELERATORS resource" (R15);
- `DLGTEMPLATE`, `DLGITEMTEMPLATE`, `DLGTEMPLATEEX` e `DLGITEMTEMPLATEEX` (R16, R17).

Outros formatos públicos, escritos de conhecimento prévio e provados por experimento: PNG (ISO/IEC 15948) e DEFLATE (RFC 1951), em R11. O bloco de 16 textos (R5) não tem página própria que o descreva: vem de E1. R14 e os detalhes marcados com E4 a E9 vêm só de experimento.

## Comportamento
- **R1** O diretório 2 do executável aponta uma árvore de três níveis: tipo, nome e idioma. As posições dentro dela contam a partir do início do diretório.
- **R2** Cada galho tem 12 bytes ignorados, quantidade de entradas com texto (2) e com número (2), e entradas de 8 bytes: identificador e destino.
- **R3** Bit mais alto do identificador ligado: posição de um texto, com tamanho em 2 bytes e UTF-16. Desligado: número de 16 bits. O idioma é sempre número.
- **R4** Bit mais alto do destino ligado: outro galho. Desligado: folha, com endereço na imagem (4) e tamanho (4). Árvore com mais ou menos de três níveis é erro.
- **R5** Tipo 6 guarda 16 textos por bloco, cada um com tamanho em 2 bytes e UTF-16. O texto `i` do bloco `b` tem o número `(b − 1) × 16 + i`.
- **R6** Tipo 16 guarda blocos aninhados: tamanho total (2), tamanho do valor (2), tipo (2; 1 = texto), chave UTF-16 com terminador, valor e filhos. Valor e filhos são alinhados a 4 bytes. Em valor de texto, o tamanho conta caracteres.
- **R7** O valor do bloco de fora traz, em 8 e 16, as versões do arquivo e do produto. Os rótulos ficam em `StringFileInfo` → idioma e página → nome.
- **R8** Há um teto de trabalho por arquivo, contra árvores que reaproveitam galhos.

**Ícones e cursores**
- **R9** O grupo (tipo 14 para ícones, 12 para cursores) tem 2 bytes reservados, tipo (1 ícone, 2 cursor), quantidade e entradas de 14 bytes: medidas (4), planos (2), bits (2), tamanho (4) e número do recurso com a imagem (2). No ícone as medidas são largura, altura, cores e um reservado, de 1 byte cada; no cursor, largura e altura de 2 bytes. Zero vale 256. Quantidade maior que os dados: valem só as entradas inteiras (E4).
- **R10** A imagem (tipo 3; tipo 1 para cursor) é um mapa de bits sem cabeçalho de arquivo: cabeçalho de 40 bytes ou mais, paleta, cores e máscara de 1 bit, de baixo para cima, com linhas múltiplas de 4 bytes. A altura do cabeçalho conta cores e máscara juntas. No cursor, vêm antes 4 bytes com o ponto que indica o alvo. São aceitos 1, 4, 8, 16 (5-5-5), 24 e 32 bits, sem compactação, com lado de até 2048 (limite nosso). Regras de E5: máscara ausente ou cortada é opaca; índice fora da paleta é preto; paleta com mais cores que os bits permitem é recusada; com uma cor só, a máscara inteira é opaca.
- **R11** Se a imagem começa pela assinatura PNG, é um PNG: todos os tipos de cor, com filtros e entrelaçamento. A máscara marca os pontos de opacidade zero. Somas de conferência não são verificadas.

**Menus (tipo 4)**
- **R12** Versão 0: a cabeça tem versão (2) e bytes a pular (2). Cada item tem opções (2), número (2, ausente quando abre submenu) e texto UTF-16 com terminador. Opção 0x10 abre submenu, cujos itens vêm em seguida; 0x80 marca o último da lista.
- **R13** Versão 1: a cabeça tem mais 4 bytes de ajuda, já contados no que se pula. Cada item é alinhado a 4 bytes e tem tipo (4), estado (4), número (4), opções (2; 1 = abre submenu, 0x80 = último) e texto. Submenu começa por 4 bytes de ajuda, alinhados. São recusados tipo fora de 0x36B64, estado fora de 0x108B, opções fora de 0x81 e dois itens padrão na mesma lista (E6). Profundidade máxima de 64, limite nosso.
- **R14** O leitor entrega tipo e estado como o Windows os mostra depois de criar o menu (E6): item sem texto, que não seja separador nem de desenho próprio, vira separador; separador fica desligado (estado 3); tipo 4 vira 0x4000; 0x2000 inverte também os submenus e, na versão 1, o menu inteiro.

**Teclas (tipo 9)**
- **R15** Entradas de 8 bytes: opções (2), tecla (2), comando (2) e enchimento (2). A quantidade é o tamanho do recurso dividido por 8. A opção 0x80, que marca a última, não é entregue.

**Diálogos (tipo 5)**
- **R16** Modelo comum: estilo (4), estilo estendido (4), quantidade de controles (2), posição e tamanho (4 × 2, com sinal), menu, classe e título; com o estilo 0x40, pontos (2) e nome da fonte. Menu e classe são 0 (nenhum), 0xFFFF seguido de número, ou texto. Cada controle é alinhado a 4 bytes: estilo, estilo estendido, posição e tamanho, número (2), classe, título e dados de criação.
- **R17** Modelo estendido: começa por 1 e 0xFFFF (2 bytes cada) e traz ajuda, estilo estendido e estilo, nessa ordem; a fonte ganha peso (2), itálico (1) e conjunto de caracteres (1). Nos controles, a ajuda vem antes e o número tem 4 bytes.
- Nos dois modelos, os dados de criação são um tamanho de 2 bytes, que **não conta a si mesmo**, e esses bytes. A página de `DLGITEMTEMPLATE` diz que conta; o Windows não faz isso (E7).

## Experimentos
- **E1** `recursos_windows.py`: três amostras do sistema, 3.989 arquivos, comparadas com a API de recursos. 45.097 recursos com o mesmo conteúdo, 3.983 versões, 32.076 rótulos e 19.309 textos. **0 divergentes.**
- **E2** Ao abrir um arquivo, o Windows pode devolver recursos de um par `.mui` (tradução) ou `.mun` (`SystemResources`). A prova evita isso com uma cópia temporária.
- **E3** Nome de recurso iniciado por `#` não é alcançável pela API, que o lê como número. O leitor lista esses recursos mesmo assim.
- **E4** Grupos: quantidade declarada maior que os dados, pela busca por tamanho da API: só as entradas inteiras são consideradas.
- **E5** Imagens sorteadas, comparadas ponto a ponto com o ícone que a API cria: origem das regras de R10.
- **E6** Menus sorteados com todos os bits de tipo, estado e opções, comparados com `GetMenuItemInfo`: origem de R14 e das recusas de R13.
- **E7** Controles com dados de criação de vários tamanhos, criados por `CreateDialogIndirectParam` e vistos por um gancho de criação.
- **E8** `telas_windows.py --montados`: 22.500 recursos sorteados, gravados em 75 cópias da nossa ferramenta (sementes 1 a 4), com menus, diálogos, teclas, mapas de bits e PNG válidos e inválidos. **0 divergentes**, inclusive nas recusas.
- **E9** `telas_windows.py` nos arquivos do PC: 7.610 executáveis, bibliotecas e traduções: 28.184 imagens ponto a ponto, 5.096 diálogos com 44.683 controles, 524 menus com 5.921 itens e 106 tabelas com 975 teclas. **0 divergentes.**

**Diferenças conhecidas, fora da comparação**
- PNG cinza de 16 bits: o Windows varia em até 1 na conversão para 8 bits; o leitor arredonda.
- Ponto de alvo negativo, que não faz sentido, às vezes volta do Windows somado de 1.
- Ao criar a janela, o Windows soma e tira estilos, troca fonte ausente e aplica tamanho mínimo. Cada ajuste desses está comentado no comparador; o leitor entrega o que está no arquivo.
- A API de menus não aplica a ajuda da raiz da versão 1 nem devolve o texto de item de desenho próprio: o leitor entrega os dois, sem comparação.

## Dúvidas abertas
- Regra exata de desvio para `.mui` e `.mun`: assunto das partes A03 e A06.

## Critérios de aceite
- [x] Mesmos bytes que a API de recursos nas amostras.
- [x] Teste para cada requisito R1 a R17.
- [x] Ícones, cursores, menus, diálogos e teclas iguais aos que o Windows monta (E8, E9).
- [ ] Fuzzing de 1 hora sem pânico.

## Revisão
- [x] Sem código ou pseudocódigo de terceiros
- [x] Sem nomes internos não documentados
- [x] Toda afirmação tem fonte conferida ou experimento
- [ ] Revisão feita por uma pessoa
