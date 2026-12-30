# Aplicativos (equivalente local do Power Apps)

Situação: **validado, paridade pendente** (não está pronto pela regra de paridade 1 pra 1).

Editor de telas com controles, propriedades e fórmulas no estilo Power Fx, com interpretador próprio, e aplicativos orientados a modelo. Os dados vêm do app Dados.
Teste: `node tests/power/apps.mjs` e `cargo test -p so-power`.

Fonte do inventário: learn.microsoft.com, páginas abertas em 22/12/2026, com o link em cada área.
Estados: `[x]` existe e tem teste do efeito; `[~]` existe em parte; `[ ]` falta; `2ª fase` só faz sentido em rede ou com várias pessoas; `inviável` com motivo.
Funções de IA que o original faz na nuvem contam como `[ ]`, porque dá para fazer com a IA local.

<!--totais-->
**1297 funções: 158 prontas e testadas · 371 parciais · 654 faltam · 101 2ª fase · 13 inviáveis**

| Área | [x] | [~] | [ ] | 2ª fase | inviável |
|---|--:|--:|--:|--:|--:|
| Power Fx: operadores e identificadores | 19 | 18 | 2 |  |  |
| Power Fx: tipos de dados, tabelas e valores dinâmicos | 2 | 18 | 11 |  |  |
| Power Fx: funções de tabela e registro | 14 | 12 | 1 |  |  |
| Power Fx: gravação em dados e coleções | 2 | 22 | 1 | 2 |  |
| Power Fx: texto | 15 | 22 | 2 |  |  |
| Power Fx: números e trigonometria | 6 | 27 | 6 |  |  |
| Power Fx: data e hora | 4 | 18 | 5 |  |  |
| Power Fx: lógica, blank e erros | 7 | 9 | 3 |  |  |
| Power Fx: telas, controles, avisos e ambiente do app | 6 | 18 | 11 | 4 | 2 |
| Power Fx: JSON, tipos, cores, IA, sinais e armazenamento local | 4 | 11 | 9 | 2 | 4 |
| Studio: barra de comandos, painéis e tela de desenho | 9 | 13 | 9 |  |  |
| Studio: árvore, variáveis, pesquisa e mídia | 6 | 1 | 12 |  |  |
| Studio: barra de fórmulas | 4 | 3 | 12 |  |  |
| Studio: atalhos de teclado | 2 | 12 | 17 |  |  |
| Propriedades comuns dos controles clássicos | 11 | 8 | 14 |  |  |
| Controles clássicos: exibição, entrada e botões | 9 | 17 | 22 |  |  |
| Controles clássicos: mídia, arquivos e gráficos | 1 | 5 | 34 | 2 |  |
| Controles clássicos: contêineres, tabela, cartão e tela | 1 | 9 | 12 |  |  |
| Controles geoespaciais e realidade mista |  |  | 4 | 15 | 7 |
| Controles modernos (Fluent 2) |  | 15 | 63 | 1 |  |
| Objeto App, fórmulas nomeadas e funções do usuário | 2 | 6 | 10 | 1 |  |
| Variáveis e coleções | 4 | 4 | 2 |  |  |
| Telas e modelos de tela | 4 | 2 | 5 | 1 |  |
| Layout responsivo |  | 4 | 11 |  |  |
| Galerias | 4 | 7 | 8 |  |  |
| Formulários e cartões | 5 | 11 | 8 |  |  |
| Componentes e bibliotecas |  |  | 21 | 1 |  |
| Temas |  | 2 | 9 |  |  |
| Dados e conexões |  | 6 | 9 | 4 |  |
| Mídia no app |  |  | 4 | 1 |  |
| Power Automate no Studio |  |  | 5 |  |  |
| Criação de apps e página inicial |  | 3 | 8 | 4 |  |
| Configurações do app | 1 | 3 | 11 | 3 |  |
| Visualizar, salvar, publicar e versões | 1 | 7 | 6 | 3 |  |
| Compartilhar e colaborar |  |  | 3 | 12 |  |
| Verificador do app e acessibilidade | 4 | 1 | 10 |  |  |
| Monitor ao vivo |  | 2 | 4 | 5 |  |
| Test Studio |  |  | 11 | 1 |  |
| Código do app |  |  | 5 | 1 |  |
| Copilot e IA na criação |  |  | 9 | 2 |  |
| Offline, celular e formulário do SharePoint |  | 1 | 3 | 8 |  |
| Model-driven: designer de app e navegação | 3 | 10 | 11 |  |  |
| Model-driven: páginas personalizadas |  |  | 10 |  |  |
| Model-driven: criar exibições |  | 3 | 11 |  |  |
| Model-driven: propriedades do controle de grade |  | 4 | 14 |  |  |
| Model-driven: ações do usuário na grade |  | 5 | 26 | 1 |  |
| Model-driven: criar formulários |  | 5 | 18 | 1 |  |
| Model-driven: componentes de formulário |  | 1 | 17 | 1 |  |
| Model-driven: regras de negócio | 2 | 7 | 3 |  |  |
| Model-driven: barra de comandos |  |  | 12 |  |  |
| Model-driven: usar formulário e registros | 4 | 7 | 15 | 5 |  |
| Model-driven: linha do tempo |  | 2 | 14 | 1 |  |
| Model-driven: painéis e gráficos |  | 5 | 16 | 2 |  |
| Model-driven: fluxo de processo de negócio |  |  | 13 | 1 |  |
| Model-driven: pesquisa |  |  | 10 |  |  |
| Model-driven: Excel, modelos e relatórios | 1 | 4 | 8 | 4 |  |
| Model-driven: e-mail |  |  | 6 | 1 |  |
| Model-driven: preferências e atalhos do usuário |  | 1 | 20 | 3 |  |
| Model-driven: tema, ajuda, idiomas e colaboração | 1 |  | 10 | 3 |  |
| Model-driven: IA, integrações e offline |  |  | 8 | 5 |  |
<!--/totais-->

## Lacunas da pesquisa
- Modelos clássicos de tela (calendário, pessoas, reunião e outros): páginas próprias dão erro 404; só o e-mail é citado, sem detalhe.
- Temas clássicos da tela: página própria dá erro 404; só a chave para mantê-los foi confirmada.
- Verificador do app: só a parte de acessibilidade está detalhada; as categorias de fórmulas, desempenho e fontes de dados não foram abertas.
- Verificador de solução: página não abriu.
- Lista completa das chaves Novo, Prévia, Experimental e Aposentado: não encontrada em página aberta.
- Lista completa de tipos de gráfico do model-driven: a página cita só alguns como exemplo.
- Conectores: há centenas; aqui estão os tipos, não a lista um a um.
- Algumas páginas longas foram lidas por trechos; um detalhe pequeno pode ter ficado de fora.

<!--inventario-->
## Power Fx: operadores e identificadores

https://learn.microsoft.com/en-us/power-platform/power-fx/reference/operators
https://learn.microsoft.com/en-us/power-platform/power-fx/global
- [~] Identificador entre aspas simples: nomes com espaço ou caractere especial (`'Account Name'`); aspas simples internas são dobradas — existe, sem teste próprio
- [x] Texto entre aspas duplas: aspas internas dobradas (`""`)
- [x] Interpolação de texto: `$"Olá {Nome}"`; chaves literais dobradas `{{ }}`; aceita aninhamento
- [~] Texto com várias linhas: quebras de linha dentro da string são mantidas, também na interpolação — existe, sem teste próprio
- [x] Operador `.`: acessa propriedade, campo, enum ou sinal (`!` aceito por compatibilidade)
- [~] Separador decimal: varia com o idioma do autor (ponto ou vírgula) — decimal sempre com ponto na fórmula
- [~] Parênteses: precedência e agrupamento — existe, sem teste próprio
- [x] Operador `+`: soma
- [x] Operador `-`: subtração e sinal
- [x] Operador `*`: multiplicação
- [~] Operador `/`: divisão — existe, sem teste próprio
- [x] Operador `^`: potência, igual a Power
- [x] Operador `%`: percentual (multiplica por 1/100)
- [x] Operador `=`: igual
- [~] Operador `<>`: diferente — existe, sem teste próprio
- [x] Operadores `>` e `>=`: maior, maior ou igual
- [~] Operadores `<` e `<=`: menor, menor ou igual — existe, sem teste próprio
- [x] Operador `&`: junta textos
- [~] Operador `&&` ou `And`: E lógico — existe, sem teste próprio
- [~] Operador `||` ou `Or`: OU lógico — existe, sem teste próprio
- [~] Operador `!` ou `Not`: negação — existe, sem teste próprio
- [x] Operador `in`: pertence a tabela/coleção, ou trecho de texto sem diferenciar maiúsculas
- [x] Operador `exactin`: igual ao `in`, mas diferencia maiúsculas
- [~] Desambiguação `Tabela[@Campo]`: pega o campo de um escopo de registro externo — só pelo As
- [~] Desambiguação `[@Nome]`: pega o valor global quando há campo homônimo — sem a forma [@Nome]
- [ ] Validação de tipo `Fonte@{...}`: confere o registro contra a fonte de dados
- [~] Separador de lista: `,` ou `;` quando o decimal é vírgula — só vírgula
- [~] Encadeamento de ações: `;` ou `;;` quando o decimal é vírgula — só ponto e vírgula
- [x] Operador `As`: dá nome ao registro atual em galerias e funções de escopo (necessário em aninhamentos)
- [x] Operador `ThisItem`: registro atual de galeria ou formulário
- [~] Operador `ThisRecord`: registro atual em ForAll, Filter, With, Sum e afins (opcional para campos) — existe, sem teste próprio
- [x] Operador `Self`: propriedades do próprio controle
- [~] Operador `Parent`: propriedades do contêiner; `Parent.Parent` não é aceito — existe, sem teste próprio
- [x] Registro literal: `{ Campo: valor }`
- [x] Tabela de uma coluna: `[a, b, c]` gera coluna `Value`
- [~] Nome de exibição e nome lógico: o editor sugere o nome de exibição; o lógico também é aceito se digitado — só o nome lógico
- [ ] Nomes repetidos: o nome lógico aparece entre parênteses para diferenciar
- [~] Fórmula independente de idioma: o app é salvo neutro e os separadores mudam conforme quem edita — separadores fixos, não mudam por idioma
- [x] Nomes de funções, propriedades e enums: sempre em inglês, em qualquer idioma do Studio

## Power Fx: tipos de dados, tabelas e valores dinâmicos

https://learn.microsoft.com/en-us/power-platform/power-fx/data-types
https://learn.microsoft.com/en-us/power-platform/power-fx/tables
https://learn.microsoft.com/en-us/power-platform/power-fx/untyped-object
https://learn.microsoft.com/en-us/power-platform/power-fx/working-with-json
- [~] Tipo Boolean: verdadeiro/falso, com terceiro estado blank — existe, sem teste próprio
- [~] Tipo Choice: rótulo traduzível apoiado em número; compara-se pelo enum, não pelo rótulo — vira texto, sem enum da tabela
- [~] Tipo Yes/No: rótulo traduzível apoiado em booleano — só o booleano
- [~] Tipo Color: cor com canal alfa — existe, sem teste próprio
- [~] Tipo Currency: número de ponto flutuante com formato de moeda — número com formato
- [~] Tipo Date: data sem hora, no fuso do usuário — existe, sem teste próprio
- [~] Tipo DateTime: data e hora, no fuso do usuário — existe, sem teste próprio
- [~] Tipo Time: hora sem data — existe, sem teste próprio
- [~] Tipo Number (Float): dupla precisão IEEE 754, ±1,79769×10^308, 15 casas; é o único número em canvas hoje — existe, sem teste próprio
- [ ] Inteiros exatos: até ±9.007.199.254.740.991 (2^53−1); inteiros de 64 bits devem ir como texto
- [ ] Tipo Decimal: base 10, até 28 dígitos; ainda não disponível em canvas
- [~] Tipo GUID: identificador único — existe, sem teste próprio
- [ ] Tipo Hyperlink: texto com link
- [~] Tipo Image: URI de .jpeg, .png, .svg, .gif etc.; aceita recurso do app, web e `data:` base64 — existe, sem teste próprio
- [~] Tipo Media: URI de áudio ou vídeo — só imagem
- [x] Tipo Record: registro composto, com aninhamento
- [ ] Tipo Record reference: referência a registro de busca polimórfica
- [x] Tipo Table: conjunto de registros com os mesmos campos; campo ausente vira blank
- [~] Tipo Text: texto Unicode sem limite pré-definido — sem teste de limite
- [ ] Tipo Void: retorno de função de comportamento sem valor
- [~] Tipo Dynamic (antes UntypedObject): valor de tipo só conhecido em execução — acesso por ponto direto, sem tipo Dynamic separado
- [~] Valor blank: qualquer tipo aceita; equivale a null do banco — existe, sem teste próprio
- [ ] URI interno de mídia: `appres://blobmanager/...` para recurso do app ou foto capturada
- [~] Data local do usuário x independente de fuso: a primeira é convertida, a segunda aparece igual para todos — só local
- [ ] Data como número: `Value(data)` dá milissegundos desde 1/1/1970 UTC
- [ ] Conversão de hora Unix: multiplicar ou dividir por 1.000
- [~] Conversão automática de tipos: texto, número e booleano são convertidos quando o contexto permite — existe, sem teste próprio
- [~] Dynamic, acesso por ponto: campo inexistente devolve blank; sem sugestões no editor — campo ausente dá erro em vez de vazio
- [ ] Dynamic, campo com nome inválido: usar aspas simples
- [ ] Dynamic, conversão explícita: Boolean, Value, Text, DateValue, TimeValue, DateTimeValue, GUID, ColorValue, Table
- [ ] Dynamic, vetor: `Index` pega um item; `Table` gera coluna `Value`; `ForAll` cria tabela tipada

## Power Fx: funções de tabela e registro

https://learn.microsoft.com/en-us/power-platform/power-fx/formula-reference-canvas-apps
https://learn.microsoft.com/en-us/power-platform/power-fx/reference/function-filter-lookup
https://learn.microsoft.com/en-us/power-platform/power-fx/reference/function-table-shaping
https://learn.microsoft.com/en-us/power-platform/power-fx/reference/function-sort
https://learn.microsoft.com/en-us/power-platform/power-fx/reference/function-groupby
https://learn.microsoft.com/en-us/power-platform/power-fx/reference/function-summarize
- [x] Filter: registros que atendem a uma ou mais condições (todas combinadas)
- [x] LookUp: primeiro registro que atende; 3º argumento opcional reduz a um valor
- [x] Search: busca um texto em qualquer parte de uma ou mais colunas de texto; texto vazio devolve tudo
- [x] AddColumns: acrescenta colunas calculadas a tabela ou registro
- [~] DropColumns: retira colunas — existe, sem teste próprio
- [x] RenameColumns: renomeia colunas (pares antigo/novo)
- [~] ShowColumns: mantém só as colunas pedidas — existe, sem teste próprio
- [x] Sort: ordena por fórmula; SortOrder.Ascending (padrão) ou Descending
- [~] SortByColumns: ordena por uma ou várias colunas, cada qual com sua ordem — existe, sem teste próprio
- [~] Distinct: valores únicos de uma fórmula, em tabela de uma coluna; não delega — existe, sem teste próprio
- [~] First: primeiro registro; não delega — existe, sem teste próprio
- [~] FirstN: primeiros N registros (padrão 1) — só pelo aplicativo gerado
- [x] Last: último registro; não delega
- [~] LastN: últimos N registros (padrão 1) — existe, sem teste próprio
- [~] Index: registro pela posição, começando em 1; erro fora do intervalo — existe, sem teste próprio
- [x] GroupBy: agrupa por colunas e guarda os demais dados em uma coluna-tabela
- [~] Ungroup: desfaz o agrupamento — existe, sem teste próprio
- [ ] Summarize: agrupa e calcula agregados em uma chamada, usando `ThisGroup` e `As nome`; pode delegar
- [x] ForAll: avalia fórmula ou ação para cada registro; não aceita UpdateContext, Clear nem ClearCollect; não delega
- [x] With: avalia fórmula com valores nomeados locais em um registro
- [x] Sequence: tabela de números (0 a 50.000 linhas), com início e passo opcionais (padrão 1); passo pode ser negativo
- [~] Shuffle: embaralha a ordem dos registros — existe, sem teste próprio
- [x] Table: cria tabela a partir de registros/tabelas, unindo colunas; também converte Dynamic
- [~] Count: conta registros com número em tabela de uma coluna — existe, sem teste próprio
- [~] CountA: conta não blank (texto vazio entra na conta) — existe, sem teste próprio
- [x] CountIf: conta registros que atendem a condições
- [x] CountRows: conta registros; com filtro no Dataverse, limite de delegação de 50 mil

## Power Fx: gravação em dados e coleções

https://learn.microsoft.com/en-us/power-platform/power-fx/reference/function-clear-collect-clearcollect
https://learn.microsoft.com/en-us/power-platform/power-fx/reference/function-patch
https://learn.microsoft.com/en-us/power-platform/power-fx/reference/function-update-updateif
https://learn.microsoft.com/en-us/power-platform/power-fx/reference/function-remove-removeif
https://learn.microsoft.com/en-us/power-platform/power-fx/reference/function-datasourceinfo
https://learn.microsoft.com/en-us/power-platform/power-fx/reference/function-validate
- [x] Collect: acrescenta valor, registro ou tabela a uma fonte; cria a coleção se não existir e novas colunas se preciso
- [~] Clear: apaga todos os registros de uma coleção — existe, sem teste próprio
- [x] ClearCollect: apaga e depois acrescenta em uma chamada
- [~] Patch para alterar: muda só os campos informados do registro base — existe, sem teste próprio
- [~] Patch para criar: usa Defaults(fonte) como base — existe, sem teste próprio
- [~] Patch em lote: recebe tabela de bases e tabela de mudanças — existe, sem teste próprio
- [~] Patch sem fonte: funde registros em memória — existe, sem teste próprio
- [~] Retorno do Patch: registro gravado, incluindo valores gerados pela fonte — existe, sem teste próprio
- [~] Update: troca o registro inteiro; campos ausentes ficam blank; RemoveFlags.All alcança todas as cópias — existe, sem teste próprio
- [~] UpdateIf: altera campos dos registros que atendem a cada condição — existe, sem teste próprio
- [~] Remove: apaga registro(s) ou tabela de registros; RemoveFlags.All apaga cópias repetidas — existe, sem teste próprio
- [~] RemoveIf: apaga registros que atendem às condições — existe, sem teste próprio
- [~] Refresh: relê a fonte de dados — existe, sem teste próprio
- [~] Revert: relê a fonte ou um registro e limpa seus erros — existe, sem teste próprio
- [~] Defaults: registro com os valores padrão da fonte (vazio se ela não informa) — existe, sem teste próprio
- [~] Choices: valores possíveis de coluna de escolha/busca; filtro opcional por início de texto; não delega — existe, sem teste próprio
- [~] Validate por coluna: confere um valor e devolve mensagem ou blank — existe, sem teste próprio
- [~] Validate por registro: confere as mudanças de um registro inteiro — existe, sem teste próprio
- [~] DataSourceInfo de coluna: DisplayName, MaxLength, MaxValue, MinValue, Required — existe, sem teste próprio
- [~] DataSourceInfo de tabela: AllowedValues, CreatePermission, DeletePermission, EditPermission, ReadPermission — só parte das informações
- 2ª fase RecordInfo: permissão de ler, editar ou apagar um registro do Dataverse (permissões por usuário no servidor)
- [~] Relate: liga dois registros em relação 1:N ou N:N — existe, sem teste próprio
- [~] Unrelate: desfaz a ligação, sem apagar registros — existe, sem teste próprio
- 2ª fase Dataverse.Unmask: pede o valor sem máscara de coluna protegida, em um registro (segurança do Dataverse)
- [~] AsType: trata referência de registro como tabela específica — pesquisa aponta sempre para uma tabela
- [ ] IsType: testa a que tabela a referência pertence
- [~] Errors: tabela com Record, Column, Message e Error das últimas gravações — existe, sem teste próprio

## Power Fx: texto

https://learn.microsoft.com/en-us/power-platform/power-fx/reference/function-text
https://learn.microsoft.com/en-us/power-platform/power-fx/reference/function-ismatch
https://learn.microsoft.com/en-us/power-platform/power-fx/regular-expressions
https://learn.microsoft.com/en-us/power-platform/power-fx/reference/function-concatenate
https://learn.microsoft.com/en-us/power-platform/power-fx/reference/function-encode-decode
https://learn.microsoft.com/en-us/power-platform/power-fx/reference/function-char
- [~] Text com formato predefinido: DateTimeFormat LongDate, LongDateTime, LongDateTime24, LongTime, LongTime24, ShortDate, ShortDateTime, ShortDateTime24, ShortTime, ShortTime24, UTC — existe, sem teste próprio
- [x] Text com formato numérico: marcadores `0`, `#`, ponto e vírgula de milhar, mais símbolos literais (moeda, parênteses etc.)
- [x] Text com formato de data: m, mm, mmm, mmmm, d, dd, ddd, dddd, yy, yyyy, h, hh, m, mm, s, ss, f, AM/PM, a/p
- [~] Text com idioma: etiqueta de idioma do formato e do resultado (`[$-pt-BR]` no formato e 3º argumento) — existe, sem teste próprio
- [x] Text de qualquer tipo: converte para texto com formato padrão
- [x] Concat: junta uma fórmula aplicada a cada registro, com separador opcional
- [x] Concatenate: junta textos soltos ou colunas
- [x] Find: posição de um texto dentro de outro (começa em 1); blank se não achar; diferencia maiúsculas
- [ ] HashTags: extrai as marcas `#...` de um texto
- [~] Left: caracteres do início — existe, sem teste próprio
- [x] Mid: caracteres do meio, a partir de uma posição; sem quantidade vai até o fim
- [~] Right: caracteres do fim — existe, sem teste próprio
- [~] Len: tamanho do texto; blank dá 0 — existe, sem teste próprio
- [~] Lower: tudo em minúsculas — existe, sem teste próprio
- [x] Upper: tudo em maiúsculas
- [x] Proper: primeira letra de cada palavra em maiúscula
- [~] Replace: troca trecho por posição e quantidade — existe, sem teste próprio
- [x] Substitute: troca trecho por conteúdo; ocorrência específica opcional
- [x] Split: quebra texto em tabela; separador vazio divide por caractere
- [~] StartsWith: testa o início; não diferencia maiúsculas em coleções, Dataverse, SharePoint e SQL Server; texto vazio dá verdadeiro — existe, sem teste próprio
- [~] EndsWith: testa o fim, com a mesma regra do StartsWith — existe, sem teste próprio
- [x] Trim: tira espaços das pontas e repetidos no meio
- [~] TrimEnds: tira espaços só das pontas — existe, sem teste próprio
- [~] Char: caractere pelo código ASCII — existe, sem teste próprio
- [~] UniChar: caractere pelo código Unicode — existe, sem teste próprio
- [~] EncodeUrl: codifica para URL — existe, sem teste próprio
- [~] EncodeHTML: escapa caracteres para HTML — existe, sem teste próprio
- [~] PlainText: retira marcas HTML/XML e converte entidades comuns — existe, sem teste próprio
- [~] GUID: gera novo GUID v4 ou converte texto (com ou sem hífens) — existe, sem teste próprio
- [ ] Language: etiqueta BCP-47 do usuário, como `pt-BR`
- [x] IsMatch: testa texto contra padrão; por padrão exige o texto inteiro (Complete)
- [~] Match: primeira ocorrência, com FullMatch, StartMatch e subgrupos nomeados — existe, sem teste próprio
- [x] MatchAll: tabela com todas as ocorrências
- [x] Padrões prontos (enum Match): Any, Comma, Digit, Email, Hyphen, LeftParen, Letter, MultipleDigits, MultipleLetters, MultipleNonSpaces, MultipleSpaces, NonSpace, OptionalDigits, OptionalLetters, OptionalNonSpaces, OptionalSpaces, Period, RightParen, Space, Tab
- [~] Opções de busca (MatchOptions): BeginsWith, Complete, Contains, EndsWith, IgnoreCase, Multiline, NumberedSubMatches (DotAll e FreeSpacing não valem em Power Apps) — existe, sem teste próprio
- [~] Regex, âncoras: `^`, `$`, `\b`, `\B`, lookahead `(?=)` `(?!)` e lookbehind `(?<=)` `(?<!)` — existe, sem teste próprio
- [~] Regex, classes: `.`, `[abc]`, `[^a]`, `\w`, `\d`, `\s`, negações e `\p{..}` — existe, sem teste próprio
- [~] Regex, quantificadores: `?`, `*`, `+`, `{n}`, `{n,}`, `{n,m}` e versões preguiçosas — existe, sem teste próprio
- [~] Regex, grupos: `(...)`, alternância, `(?<nome>...)` com `\k<nome>`, `(?:...)`, comentário `(?#...)`, opções `(?im)` — existe, sem teste próprio

## Power Fx: números e trigonometria

https://learn.microsoft.com/en-us/power-platform/power-fx/reference/function-numericals
https://learn.microsoft.com/en-us/power-platform/power-fx/reference/function-round
https://learn.microsoft.com/en-us/power-platform/power-fx/reference/function-aggregates
https://learn.microsoft.com/en-us/power-platform/power-fx/reference/function-trig
https://learn.microsoft.com/en-us/power-platform/power-fx/reference/function-value
https://learn.microsoft.com/en-us/power-platform/power-fx/reference/function-hexdec
- [~] Abs: valor absoluto — existe, sem teste próprio
- [~] Exp: e elevado ao número — existe, sem teste próprio
- [~] Ln: logaritmo natural — existe, sem teste próprio
- [~] Log: logaritmo em qualquer base (padrão 10) — existe, sem teste próprio
- [~] Power: potência — existe, sem teste próprio
- [~] Sqrt: raiz quadrada; negativo dá blank — existe, sem teste próprio
- [x] Mod: resto da divisão
- [x] Round: arredonda ao mais próximo; casas negativas arredondam à esquerda da vírgula
- [~] RoundDown: arredonda em direção a zero — existe, sem teste próprio
- [x] RoundUp: arredonda para longe de zero
- [~] Int: inteiro abaixo (−4,3 vira −5) — existe, sem teste próprio
- [~] Trunc: corta a parte decimal (−4,3 vira −4) — existe, sem teste próprio
- [~] Rand: aleatório de 0 a menor que 1; só muda quando a fórmula é reavaliada — existe, sem teste próprio
- [~] RandBetween: inteiro aleatório entre dois limites, inclusive — existe, sem teste próprio
- [x] Sum: soma de argumentos ou de fórmula sobre tabela
- [~] Average: média — existe, sem teste próprio
- [x] Max: maior valor
- [~] Min: menor valor — existe, sem teste próprio
- [~] StdevP: desvio padrão da população; não delega — existe, sem teste próprio
- [~] VarP: variância da população; não delega — existe, sem teste próprio
- [~] Pi: número π — existe, sem teste próprio
- [~] Sin: seno em radianos — existe, sem teste próprio
- [~] Cos: cosseno em radianos — existe, sem teste próprio
- [~] Tan: tangente em radianos — existe, sem teste próprio
- [ ] Cot: cotangente em radianos
- [~] Asin: arco seno — existe, sem teste próprio
- [~] Acos: arco cosseno — existe, sem teste próprio
- [~] Atan: arco tangente — existe, sem teste próprio
- [ ] Atan2: ângulo a partir de (x, y)
- [ ] Acot: arco cotangente
- [~] Degrees: radianos para graus — existe, sem teste próprio
- [~] Radians: graus para radianos — existe, sem teste próprio
- [x] Value: texto para número, com idioma opcional; aceita moeda local, `%` e notação científica
- [ ] Float: texto para Float (listada para canvas; a página da função avisa que o suporte ainda está por vir)
- [~] Boolean: texto, número ou Dynamic para booleano — existe, sem teste próprio
- [~] IsNumeric: testa se é número — existe, sem teste próprio
- [ ] Dec2Hex: número para hexadecimal de 40 bits, com largura opcional
- [ ] Hex2Dec: hexadecimal para número, com complemento de dois
- [~] Aplicação em tabela: várias funções de número e texto aceitam tabela de uma coluna e devolvem coluna `Value` — só em algumas funções

## Power Fx: data e hora

https://learn.microsoft.com/en-us/power-platform/power-fx/reference/function-date-time
https://learn.microsoft.com/en-us/power-platform/power-fx/reference/function-dateadd-datediff
https://learn.microsoft.com/en-us/power-platform/power-fx/reference/function-datevalue-timevalue
https://learn.microsoft.com/en-us/power-platform/power-fx/reference/function-datetime-parts
https://learn.microsoft.com/en-us/power-platform/power-fx/reference/function-edate-eomonth
https://learn.microsoft.com/en-us/power-platform/power-fx/reference/function-weeknum
https://learn.microsoft.com/en-us/power-platform/power-fx/reference/function-clock-calendar
- [~] Now: data e hora atuais no fuso do usuário — existe, sem teste próprio
- [~] Today: data atual — existe, sem teste próprio
- [~] IsToday: testa se é hoje — existe, sem teste próprio
- [x] Date: monta data; ano de 0 a 1899 soma 1900; mês e dia excedentes transbordam
- [~] Time: monta hora, com milissegundos opcionais — existe, sem teste próprio
- [~] DateTime: monta data e hora — existe, sem teste próprio
- [x] DateAdd: soma ou subtrai unidades (TimeUnit Milliseconds, Seconds, Minutes, Hours, Days padrão, Months, Quarters, Years)
- [x] DateDiff: diferença nas mesmas unidades
- [ ] TimeZoneOffset: minutos entre UTC e a hora local
- [~] EDate: soma meses mantendo o dia (ajusta ao fim do mês) — existe, sem teste próprio
- [x] EOMonth: último dia do mês após somar meses
- [~] DateValue: texto para data, com idioma opcional — existe, sem teste próprio
- [~] TimeValue: texto para hora — existe, sem teste próprio
- [~] DateTimeValue: texto para data e hora — existe, sem teste próprio
- [~] Day: dia, 1 a 31 — existe, sem teste próprio
- [~] Month: mês, 1 a 12 — existe, sem teste próprio
- [~] Year: ano — existe, sem teste próprio
- [~] Hour: hora, 0 a 23 — existe, sem teste próprio
- [~] Minute: minuto, 0 a 59 — existe, sem teste próprio
- [~] Second: segundo, 0 a 59 — existe, sem teste próprio
- [~] Weekday: dia da semana; início configurável com StartOfWeek (Sunday a Saturday, MondayZero) — existe, sem teste próprio
- [~] WeekNum: semana do ano, 1 a 54, com início configurável — existe, sem teste próprio
- [~] ISOWeekNum: semana ISO 8601, sempre a partir de segunda — existe, sem teste próprio
- [ ] Calendar.MonthsLong / MonthsShort: nomes dos meses no idioma local
- [ ] Calendar.WeekdaysLong / WeekdaysShort: nomes dos dias da semana
- [ ] Clock.AmPm / AmPmShort: marcas AM/PM do idioma (vazio em relógio de 24 h)
- [ ] Clock.IsClock24: diz se o local usa 24 horas

## Power Fx: lógica, blank e erros

https://learn.microsoft.com/en-us/power-platform/power-fx/reference/function-if
https://learn.microsoft.com/en-us/power-platform/power-fx/reference/function-logicals
https://learn.microsoft.com/en-us/power-platform/power-fx/reference/function-isblank-isempty
https://learn.microsoft.com/en-us/power-platform/power-fx/reference/function-iferror
https://learn.microsoft.com/en-us/power-platform/power-fx/reference/function-errors
https://learn.microsoft.com/en-us/power-platform/power-fx/error-handling
- [x] If: condição com senão; aceita vários pares condição/resultado; sem senão devolve blank
- [x] Switch: compara um valor com várias opções, com padrão
- [~] And: todas verdadeiras — existe, sem teste próprio
- [~] Or: ao menos uma verdadeira — existe, sem teste próprio
- [~] Not: inverte — existe, sem teste próprio
- [x] Blank: devolve blank
- [x] Coalesce: primeiro valor que não é blank nem texto vazio
- [~] IsBlank: testa blank ou texto vazio — existe, sem teste próprio
- [~] IsEmpty: testa tabela sem registros — existe, sem teste próprio
- [x] IfError: troca erro por valor ou ação e interrompe a cadeia; aceita vários pares e resultado padrão
- [~] IsError: testa erro — existe, sem teste próprio
- [~] IsBlankOrError: testa blank ou erro — existe, sem teste próprio
- [~] Error: cria erro próprio ou repassa FirstError/AllErrors — sem função Error
- [ ] FirstError e AllErrors: dados do erro com Kind, Message, Source, Observed e Details (HttpStatusCode, HttpResponse)
- [ ] ErrorKind de dados: Conflict, ConstraintViolation, CreatePermission, DeletePermission, EditPermission, GeneratedValue, MissingRequired, None, NotFound, ReadOnlyValue, Sync, Unknown, Validation
- [x] Propagação de erros: o erro atravessa as fórmulas dependentes, como no Excel
- [~] Faixa de erro padrão: erro não tratado aparece ao usuário no topo; o mesmo aviso não se repete em seguida — aviso flutuante, sem faixa no topo
- [x] Divisão por zero: gera erro e o controle mostra blank
- [ ] Gerenciamento de erros por fórmula: ligado por padrão em apps novos; chave em Settings > Updates > Retired

## Power Fx: telas, controles, avisos e ambiente do app

https://learn.microsoft.com/en-us/power-platform/power-fx/reference/function-navigate
https://learn.microsoft.com/en-us/power-platform/power-fx/reference/function-param
https://learn.microsoft.com/en-us/power-platform/power-fx/reference/function-showerror
https://learn.microsoft.com/en-us/power-platform/power-fx/reference/function-confirm
https://learn.microsoft.com/en-us/power-platform/power-fx/reference/function-form
https://learn.microsoft.com/en-us/power-platform/power-fx/reference/function-print
https://learn.microsoft.com/en-us/power-platform/power-fx/reference/function-pdf
https://learn.microsoft.com/en-us/power-platform/power-fx/reference/object-host
- [x] Navigate: troca de tela, com transição e variáveis de contexto opcionais
- [x] Back: volta à tela anterior, com a transição inversa por padrão
- [~] Transições de tela: None (padrão), Fade, Cover, CoverRight, UnCover, UnCoverRight — existe, sem teste próprio
- [~] Launch: abre página ou outro app, com parâmetros por pares ou registro — existe, sem teste próprio
- [~] Destino do Launch: LaunchTarget New, Replace, Self ou nome próprio de aba — sempre no destino padrão
- [~] Param: lê parâmetro passado na abertura, sempre como texto; blank se ausente — existe, sem teste próprio
- [~] Exit: fecha o app; argumento opcional também sai da conta — existe, sem teste próprio
- [x] Notify: faixa no topo; tipos Information, Success, Warning, Error; até 500 caracteres; some em 10 s (0 = fica)
- [~] Confirm: caixa de confirmação com ConfirmButton, CancelButton, Title e Subtitle; devolve verdadeiro/falso — só a do editor, não a função
- [ ] Copy: copia texto para a área de transferência
- [ ] Download: baixa arquivo de um endereço
- [ ] Print: abre a impressão do navegador com a tela atual; não funciona no celular nem imprime várias páginas
- [ ] PDF: gera PDF de tela, galeria ou contêiner com Size, DPI (padrão 96), Margin, Orientation e ExpandContainers (experimental)
- [x] Reset: volta o controle de entrada ao padrão
- [~] Select: dispara o OnSelect de outro controle; aceita linha e controle filho de galeria; só na mesma tela — existe, sem teste próprio
- [~] SetFocus: põe o foco em Button, Icon, Image, Label ou TextInput da mesma tela — existe, sem teste próprio
- [~] EditForm: formulário em modo Edit — existe, sem teste próprio
- [~] NewForm: formulário em modo New — existe, sem teste próprio
- [~] ViewForm: formulário em modo View — existe, sem teste próprio
- [~] ResetForm: descarta mudanças e dispara OnReset — existe, sem teste próprio
- [x] SubmitForm: valida, grava e dispara OnSuccess ou OnFailure
- 2ª fase RequestHide: fecha formulário do SharePoint (SharePoint)
- [x] Set: cria ou altera variável global de qualquer tipo
- [~] UpdateContext: cria ou altera variáveis da tela atual — existe, sem teste próprio
- [~] Concurrent: roda fórmulas em paralelo, sem ordem garantida (mínimo duas) — existe, sem teste próprio
- inviável Enable: liga um sinal (hoje só Location) (sem receptor GPS, a posição depende de serviço na internet)
- inviável Disable: desliga o sinal (sem receptor GPS, a posição depende de serviço na internet)
- [~] Trace: registra mensagem no Monitor e nos testes; gravidade Information, Warning, Error, Critical; registro extra opcional — monitor mostra eventos, sem Trace próprio
- [ ] Assert: confere condição em Test Studio, com mensagem
- [ ] SetProperty: simula entrada em controle, só em Test Studio
- [~] User().Email: e-mail (UPN) do usuário — existe, sem teste próprio
- [~] User().FullName: nome completo — existe, sem teste próprio
- [~] User().Image: foto do usuário — sem foto
- 2ª fase User().EntraObjectId: identificador Entra do usuário (Microsoft Entra)
- [ ] Host.BrowserUserAgent: texto do navegador
- [ ] Host.OSType: sistema operacional
- [ ] Host.SessionID: identificador da sessão
- 2ª fase Host.TenantID: identificador do locatário (locatário Microsoft)
- [ ] Host.Version: versão do player; blank no Studio
- [ ] Host.OfflineEnabled: diz se o app está com offline ligado
- 2ª fase ShowHostInfo: abre janela com detalhes do tipo de informação pedido, como tabelas disponíveis offline (app móvel com offline)

## Power Fx: JSON, tipos, cores, IA, sinais e armazenamento local

https://learn.microsoft.com/en-us/power-platform/power-fx/reference/function-json
https://learn.microsoft.com/en-us/power-platform/power-fx/reference/function-parsejson
https://learn.microsoft.com/en-us/power-platform/power-fx/reference/function-type
https://learn.microsoft.com/en-us/power-platform/power-fx/reference/function-colors
https://learn.microsoft.com/en-us/power-platform/power-fx/reference/function-ai
https://learn.microsoft.com/en-us/power-platform/power-fx/reference/signals
https://learn.microsoft.com/en-us/power-platform/power-fx/reference/function-savedata-loaddata
- [~] JSON: transforma valor, registro ou tabela em texto JSON — sem as opções
- [~] Opções do JSON: Compact (padrão), IndentFour, FlattenValueTables, IncludeBinaryData, IgnoreBinaryData, IgnoreUnsupportedTypes — só o padrão
- [x] ParseJSON: texto JSON para Dynamic
- [ ] ParseJSON com tipo: devolve valor tipado; campo extra é ignorado e o ausente vira blank
- [ ] ColumnNames: nomes dos campos de um registro Dynamic
- [ ] Column: valor de um campo Dynamic pelo nome em texto
- [ ] Type: define tipo próprio (em App.Formulas com `:=`, ou dentro de ParseJSON)
- [ ] RecordOf: tipo de um registro a partir de tipo de tabela
- [~] Color: enum com 148 nomes CSS listados, incluindo Transparent — existe, sem teste próprio
- [x] ColorValue: cor por nome CSS, `#rrggbb` ou `#rrggbbaa`
- [x] RGBA: vermelho, verde e azul de 0 a 255, alfa de 0 a 1 (ou %)
- [x] ColorFade: escurece ou clareia, de −1 a 1
- [~] AIClassify: classifica texto em categorias — existe, sem teste próprio
- [~] AIExtract: extrai entidades de um texto — existe, sem teste próprio
- [~] AIReply: redige resposta a uma mensagem — existe, sem teste próprio
- [ ] AISentiment: devolve Positive, Neutral ou Negative
- [~] AISummarize: resume texto — existe, sem teste próprio
- [ ] AISummarizeRecord: resume um registro do Dataverse
- [~] AITranslate: traduz texto para um idioma — existe, sem teste próprio
- inviável Acceleration.X/Y/Z: aceleração em g (exige acelerômetro, que um computador comum não tem)
- inviável Compass.Heading: rumo de 0 a 360 (exige bússola, que um computador comum não tem)
- inviável Location: Latitude, Longitude e Altitude (sem receptor GPS, a posição depende de serviço na internet)
- [ ] Connection.Connected: há rede ou não
- [ ] Connection.Metered: conexão tarifada ou não
- 2ª fase Connection.Sync: estado da sincronização (Connected, ConnectedPendingUpsync, ConnectedRefresh, ConnectedError, NotConnected etc.) (sincronização com servidor)
- inviável ReadNFC: lê etiqueta NFC, com Identifier e NDEFRecords (exige NFC, que um computador comum não tem)
- 2ª fase MdmConfig: lê configuração gerenciada do aparelho (gestão MDM no celular)
- [~] SaveData: grava coleção no aparelho com um nome; 1 MB no navegador e no Teams — existe, sem teste próprio
- [~] LoadData: recupera coleção gravada; opção para ignorar arquivo inexistente — existe, sem teste próprio
- [~] ClearData: apaga um nome gravado ou todos os do app — existe, sem teste próprio

## Studio: barra de comandos, painéis e tela de desenho

https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/power-apps-studio
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/add-configure-controls
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/inline-actions
- [~] Barra de comandos contextual: muda conforme o objeto (App, tela, botão, forma, ícone, formulário, galeria, rótulo, texto, data) — faixa em abas, não muda por objeto
- [ ] Barra com seleção múltipla: mostra só comandos comuns aos controles escolhidos
- [ ] Voltar: fecha a sessão e volta ao hub
- [x] Desfazer: última ação; não vale para inserir ou excluir fonte de dados
- [x] Refazer: repete a ação desfeita
- [x] Recortar, copiar e colar controles
- [~] Menu Inserir na barra e no menu lateral, com categorias e controles populares — só na lateral
- [~] Inserir por clique ou arrastando para a tela — só por clique
- [~] Adicionar dados: tabela do ambiente, conector ou busca por nome — usa direto as tabelas do app Dados, sem painel
- [~] Nova tela: lista de layouts e modelos — poucos modelos
- [~] Cor de fundo da tela: cores padrão ou aba Personalizada — pela propriedade, sem abas de cor
- [ ] Imagem de fundo da tela: envio de arquivo
- [~] Ações do app: Propriedades, Comentários, Verificador, Compartilhar, Visualizar, Salvar, Publicar — faltam comentários, compartilhar e publicar
- [x] Lista de propriedades: escolhe a propriedade que aparece na barra de fórmulas
- [~] Menu lateral de criação: Árvore, Inserir, Dados, Variáveis, Pesquisa, Temas, Mídia, Power Automate, Ferramentas avançadas, Configurações — só Árvore e Inserir
- [~] Seletor de telas: troca de tela no rodapé e mostra o caminho da seleção — pela árvore
- [x] Zoom da tela de desenho: aumentar, reduzir e ajustar à janela (Ctrl+0); não altera a proporção do app
- [~] Painel de propriedades, aba Exibição: opções gerais do objeto — painel único, sem abas
- [~] Painel de propriedades, aba Avançado: propriedades por Ação, Dados e Design, em pares nome/valor — painel único, sem abas
- [ ] Desbloquear propriedades avançadas: necessário em cartões gerados
- [x] Selecionar controle: na tela ou na árvore, com alças de tamanho
- [x] Mover controle: arrastar pelo centro ou alterar X e Y
- [x] Redimensionar: alças ou Width e Height
- [x] Excluir controle: tecla Delete ou menu da árvore
- [~] Edição ao vivo: o app funciona durante o desenho; Alt faz o clique valer como usuário — só em Executar
- [ ] Ação embutida Modelos: em tela vazia, aplica um layout pronto; some depois de haver conteúdo
- [ ] Ação embutida Layout de galeria: troca o layout direto na tela
- [ ] Ação embutida Layout de formulário: rótulo acima (vertical) ou à esquerda (horizontal)
- [~] Ação embutida Dados e Campos: escolhe fonte e campos de galeria, tabela e formulário — pelo painel de propriedades
- [ ] Reordenar campos arrastando, na ação embutida de tabela
- [ ] Ação embutida Copilot: sugere fórmulas e formatação para o controle

## Studio: árvore, variáveis, pesquisa e mídia

https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/power-apps-studio
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/search
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/add-configure-controls
- [x] Árvore: hierarquia de telas e controles
- [ ] Árvore, aba Componentes: criar e reutilizar componentes
- [x] Objeto App na árvore: propriedades do app
- [x] Executar OnStart: menu `...` do App
- [ ] Navegar para StartScreen: menu `...` do App
- [x] Renomear controle ou tela: menu `...` ou F2
- [x] Excluir pelo menu `...`
- [x] Reordenar telas: mover para cima ou para baixo; a primeira abre por padrão
- [~] Painel Variáveis: lista globais, de contexto e coleções, com valor, definição e usos — no monitor da execução, sem usos
- [ ] Painel Pesquisa: procura em telas, controles, fórmulas, variáveis, coleções, dados, mídia, fluxos e componentes
- [ ] Pesquisa por categoria: filtro com uma ou mais; padrão Todas
- [ ] Pesquisa, diferenciar maiúsculas
- [ ] Pesquisa, palavra inteira
- [ ] Pesquisa, expressão regular
- [ ] Pesquisa, substituir em todo o app
- [ ] Resultado de definição: abre o painel do objeto achado
- [ ] Resultado de ocorrência: abre a propriedade na barra de fórmulas
- [ ] Painel Mídia: envia imagem, vídeo e áudio; 64 MB por arquivo e 200 MB no total
- [ ] Remover mídia do app

## Studio: barra de fórmulas

https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/power-apps-studio
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/formula-bar-find-replace
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/pop-out-formula-bar
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/ai-formulas-formulabar
- [x] Sugestões ao digitar: funções, controles, campos e enums
- [~] Ajuda da função: assinatura e destaque do argumento atual — sugere nomes, sem assinatura
- [~] Realce de sintaxe e sublinhado de erro — só o erro
- [x] Expandir a barra: arrastar para baixo
- [ ] Formatar texto: quebra e recua a fórmula
- [ ] Remover formatação: volta a uma linha
- [ ] Números de linha: na janela separada
- [ ] Localizar na fórmula: Ctrl+F, com maiúsculas, palavra inteira e regex
- [ ] Substituir na fórmula: Ctrl+H, um ou todos
- [ ] Localizar com texto já selecionado: preenche a busca
- [ ] Comentário de código: `//` e `/* */`
- [ ] Barra em janela separada: acompanha a seleção do Studio e sincroniza
- [ ] Fixar a janela separada: mantém o controle atual ao trocar a seleção
- [ ] Indicador Synced: mostra que a janela separada está ligada ao Studio
- [x] Erro na fórmula: mostrado no controle, na barra e no verificador
- [ ] Atalhos avançados da barra: Enter aceita e quebra linha; chave nas configurações
- [x] Explicar fórmula ou trecho em linguagem comum: até 5.000 caracteres
- [ ] Gerar fórmula por comentário: Tab aceita
- [~] Criar fórmula por pedido em texto (prévia) — IA local; o teste só confere que veio resposta

## Studio: atalhos de teclado

https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/keyboard-shortcuts
- [ ] Ctrl+S: salvar
- [ ] Ctrl+Shift+S ou Alt+P: salvar como
- [ ] Ctrl+Shift+P: salvar e abrir publicação
- [ ] F12: baixar o arquivo .msapp
- [ ] Alt+I: abrir Inserir
- [~] Ctrl+A: selecionar tudo — por botão e tecla, sem teste da tecla
- [~] Ctrl+X, Ctrl+C, Ctrl+V: recortar, copiar, colar — por botão; tecla sem teste
- [~] Ctrl+Z e Ctrl+Y: desfazer e refazer — por botão; tecla sem teste
- [~] Ctrl+= ou Ctrl+roda para cima: aumentar zoom — só por botão
- [~] Ctrl+- ou Ctrl+roda para baixo: reduzir zoom — só por botão
- [~] Ctrl+0: ajustar à janela — só por botão
- [~] F5: visualizar; Esc: sair da visualização ou de painel — Esc sem teste; falta F5
- [ ] Tab: próximo controle
- [ ] Shift+F11: foco na barra de ações embutidas
- [x] Ctrl ou Shift ao clicar: seleção múltipla
- [x] Setas: mover o controle
- [ ] F2: renomear na árvore; Esc: cancelar
- [~] Ctrl+G: agrupar ou desagrupar — só agrupar, por botão
- [~] Ctrl+] e Ctrl+[: trazer para frente, enviar para trás — só por botão
- [~] Ctrl+Shift+] e Ctrl+Shift+[: frente de tudo, fundo de tudo — só por botão
- [~] Shift+setas: mudar largura ou altura — Shift+setas move 10
- [ ] Ctrl+Shift+setas: mudar tamanho aos poucos
- [ ] Ctrl+B: alternar níveis de negrito
- [ ] Ctrl+I: itálico
- [ ] Ctrl+U: sublinhado
- [ ] Alt ou Ctrl+Shift segurado: usar o controle sem sair do desenho; durante arraste, ignora encaixes
- [ ] Ctrl+F fora da barra: painel Pesquisa; Ctrl+Shift+F dentro da barra
- [ ] Ctrl+H fora da barra: substituir no app; Ctrl+Shift+H dentro da barra
- [ ] F1: ajuda
- [ ] Ctrl+F6 e Ctrl+Shift+F6: região seguinte e anterior da página
- [~] Shift+F10: menu de contexto — só com o mouse

## Propriedades comuns dos controles clássicos

https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/reference-properties
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/controls/properties-core
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/controls/properties-color-border
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/controls/properties-size-location
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/controls/properties-text
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/controls/properties-visual
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/controls/properties-accessibility
- [x] Default: valor inicial
- [x] Items: fonte dos itens de lista, galeria ou gráfico
- [~] DisplayMode: Edit, View ou Disabled — existe, sem teste próprio
- [x] Visible: mostrar ou ocultar
- [x] OnSelect: ação ao clicar
- [x] OnChange: ação ao mudar o valor
- [ ] Reset: volta ao padrão quando fica verdadeiro
- [x] Text: texto exibido
- [ ] Tooltip: dica ao passar o mouse
- [ ] DelayOutput: espera meio segundo após digitar
- [x] Value: valor atual do controle
- [x] X e Y: posição em relação ao contêiner
- [x] Width e Height: tamanho
- [ ] AutoHeight: altura acompanha o conteúdo (rótulo e texto HTML)
- [ ] WidthFit: cartão cresce para ocupar a linha
- [~] PaddingTop, PaddingRight, PaddingBottom, PaddingLeft: respiros internos — só no contêiner
- [~] RadiusTopLeft, RadiusTopRight, RadiusBottomLeft, RadiusBottomRight: cantos arredondados — um raio para os quatro
- [x] Fill e Color: fundo e texto
- [~] BorderColor, BorderStyle (Solid, Dashed, Dotted, None) e BorderThickness: borda — existe, sem teste próprio
- [ ] HoverFill, HoverColor, HoverBorderColor: estado com o mouse em cima
- [ ] PressedFill, PressedColor, PressedBorderColor: estado pressionado
- [ ] DisabledFill, DisabledColor, DisabledBorderColor: estado desativado
- [ ] FocusedBorderColor e FocusedBorderThickness: contorno de foco
- [ ] SelectionColor e SelectionFill: item selecionado em listas
- [~] Font, Size, FontWeight (Bold, Semibold, Normal, Lighter): fonte — existe, sem teste próprio
- [~] Italic, Underline, Strikethrough: estilo do texto — falta tachado
- [~] Align (Left, Center, Right, Justify) e VerticalAlign (Top, Middle, Bottom) — existe, sem teste próprio
- [ ] LineHeight: distância entre linhas
- [~] Image e ImagePosition (Fill, Fit, Stretch, Tile, Center) — existe, sem teste próprio
- [x] AccessibleLabel: nome lido pelo leitor de tela
- [ ] Live: aviso de mudança ao leitor de tela (Off, Polite, Assertive)
- [ ] AcceptsFocus / TabIndex: participação na navegação por teclado (0 participa, −1 não)
- [ ] ContentLanguage: idioma do conteúdo

## Controles clássicos: exibição, entrada e botões

https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/reference-properties
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/controls/control-text-box
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/controls/control-text-input
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/controls/control-button
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/controls/control-combo-box
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/controls/control-date-picker
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/controls/control-slider
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/controls/control-toggle
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/controls/control-timer
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/controls/control-richtexteditor
- [x] Rótulo: texto, número, data ou moeda
- [~] Rótulo, Wrap: quebra de linha — sem teste
- [ ] Rótulo, Overflow: barra de rolagem quando o texto não cabe
- [ ] Rótulo, Role: papel semântico (como Título 1)
- [x] Entrada de texto: digitação livre
- [~] Entrada de texto, Mode: SingleLine, Multiline, Password — existe, sem teste próprio
- [~] Entrada de texto, Format: Text ou Number — existe, sem teste próprio
- [~] Entrada de texto, HintText: dica em cinza — existe, sem teste próprio
- [~] Entrada de texto, MaxLength: limite de caracteres — existe, sem teste próprio
- [~] Entrada de texto, Clear: botão X, só em uma linha — existe, sem teste próprio
- [ ] Entrada de texto, EnableSpellCheck: corretor do navegador
- [ ] Entrada de texto, VirtualKeyboardMode: teclado de texto ou numérico em tela de toque
- [x] Texto HTML: mostra HtmlText com marcas HTML
- [ ] Editor de texto rico: negrito, itálico, sublinhado, cor e realce, tamanho, listas, links, limpar formato
- [ ] Editor de texto rico, HtmlText: saída em HTML
- [ ] Editor de texto rico, EnableSpellCheck
- [x] Botão: dispara OnSelect
- [ ] Botão, AutoDisableOnSelect: trava enquanto a ação roda
- [ ] Botão, Pressed: verdadeiro enquanto pressionado
- [x] Caixa de seleção: valor verdadeiro/falso com OnCheck e OnUncheck
- [ ] Caixa de seleção, visual: CheckboxSize, CheckboxBackgroundFill, CheckboxBorderColor, CheckmarkFill
- [x] Alternância: liga/desliga com OnCheck e OnUncheck
- [~] Alternância, rótulos: TrueText, FalseText, ShowLabel, TextPosition — textos sem teste
- [ ] Alternância, cores: TrueFill, FalseFill, TrueHoverFill, FalseHoverFill, HandleFill
- [x] Lista suspensa: Selected, Value e AllowEmptySelection
- [ ] Lista suspensa, seta: ChevronFill e ChevronBackground
- [~] Caixa de combinação: escolha única ou múltipla (SelectMultiple) com busca (IsSearchable, SearchFields) — existe, sem teste próprio
- [x] Caixa de combinação, DefaultSelectedItems, Selected e SelectedItems
- [ ] Caixa de combinação, DisplayFields: campos mostrados em cada item
- [ ] Caixa de combinação, InputTextPlaceholder e OnNavigate
- [ ] Caixa de combinação como seletor de pessoas: nome, foto e segundo texto
- [~] Caixa de listagem: seleção única ou múltipla; Selected, SelectedItems, SelectedItemsText, ItemPaddingLeft — existe, sem teste próprio
- [~] Botões de opção: Layout vertical ou horizontal, Selected — horizontal sem teste
- [ ] Botões de opção, visual: RadioSize, RadioBackgroundFill, RadioBorderColor, RadioSelectionFill
- [~] Controle deslizante: Min, Max, Layout, ShowValue, ReadOnly — sem modo só leitura e vertical
- [ ] Controle deslizante, visual: HandleSize, HandleFill, HandleHoverFill, HandleActiveFill, RailFill, RailHoverFill, ValueFill, ValueHoverFill
- [~] Avaliação por estrelas: Max, RatingFill, ReadOnly, ShowValue — sem modo só leitura
- [x] Seletor de data: DefaultDate, SelectedDate, Format (ShortDate, LongDate), Language
- [~] Seletor de data, faixa: StartYear e EndYear — usa datas de início e fim
- [ ] Seletor de data, IsEditable, StartOfWeek e DateTimeZone (Local ou UTC)
- [ ] Seletor de data, IconFill, IconBackground e InputTextPlaceholder
- [~] Temporizador: Duration em ms (até 24 h; padrão 60 s), Repeat, Start, AutoStart, AutoPause — repetição sem teste; falta AutoPause
- [~] Temporizador, eventos: OnTimerStart e OnTimerEnd; Value traz o tempo decorrido — só OnTimerEnd
- [ ] Temporizador no Studio: só anda na visualização
- [ ] Entrada por caneta: Mode Draw ou Erase; Image traz o desenho
- [ ] Entrada por caneta: ShowControls, SelectionThickness, Color e Size do traço
- [~] Ícone: Icon (biblioteca de ícones), Rotation, OnSelect — existe, sem teste próprio
- [~] Forma: setas e figuras geométricas com cor e clique — só retângulo e círculo

## Controles clássicos: mídia, arquivos e gráficos

https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/controls/control-image
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/controls/control-audio-video
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/controls/control-add-picture
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/controls/control-attachments
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/controls/control-camera
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/controls/control-microphone
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/controls/control-pdf-viewer
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/controls/control-barcodereader
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/controls/control-column-line-chart
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/controls/control-pie-chart
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/controls/control-power-bi-tile
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/controls/control-export-import
- [~] Imagem: arquivo do app, endereço HTTPS ou campo de dados — existe, sem teste próprio
- [ ] Imagem, FlipHorizontal e FlipVertical
- [ ] Imagem, ImageRotation: nenhuma, 90° horário, 90° anti-horário, 180°
- [ ] Imagem, ApplyEXIFOrientation: respeita a orientação da foto
- [ ] Imagem, Transparency: de 0 a 1
- [ ] Imagem, CalculateOriginalDimensions: libera OriginalHeight e OriginalWidth
- [ ] Imagem, AutoDisableOnSelect
- [ ] Áudio e vídeo: Media de arquivo, HTTPS ou YouTube (vídeo)
- [ ] Áudio e vídeo, Loop, AutoStart, AutoPause, Start, StartTime, ShowControls
- [ ] Áudio e vídeo, estado: Paused e Time
- [ ] Áudio e vídeo, eventos: OnStart, OnPause, OnEnd
- [ ] Vídeo, ClosedCaptionsUrl: legendas WebVTT por HTTPS
- [x] Adicionar imagem: escolhe foto do aparelho; Media traz o resultado
- [ ] Adicionar imagem, ChangePictureText, Error e UseMobileCamera
- [~] Anexos: anexar, baixar e excluir arquivos do registro — só uma imagem
- [ ] Anexos, limites: MaxAttachments e MaxAttachmentSize em MB
- [ ] Anexos, eventos: OnAddFile, OnRemoveFile, OnUndoRemoveFile
- [ ] Anexos, textos: AddAttachmentText, MaxAttachmentsText, NoAttachmentsText
- [ ] Câmera: Photo com até 640 x 480 px
- [ ] Câmera, Camera e AvailableDevices: escolhe a câmera
- [ ] Câmera, Stream, StreamRate (100 a 3.600.000 ms) e OnStream
- [ ] Câmera, Brightness e Contrast
- [ ] Microfone: Audio gravado (3gp no Android, AAC no iOS, OGG no navegador)
- [ ] Microfone, Mic, OnStart e OnStop
- [ ] Visualizador de PDF (experimental): Document, Page, PageCount, CurrentPage
- [ ] Visualizador de PDF, Zoom e ActualZoom
- [ ] Visualizador de PDF, busca: FindText, FindNext, FindPrevious, CurrentFindText
- [ ] Visualizador de PDF, teclas: J e N descem página, K sobe, R gira 90°
- [ ] Leitor de código de barras: modos automático, escolher na tela e vários
- [ ] Leitor, Barcodes: tabela com Value e Type
- [ ] Leitor, BarcodeType, PreferFrontCamera, BeepOnScan, VibrateOnScan
- [ ] Leitor, OnScan, OnChange e OnCancel
- [ ] Scanner de código de barras (aposentado): Value, Type, FlashlightEnabled
- [ ] Scanner web (experimental): Codabar, Code39, Code128, EAN, I2of5, UPC; ShowLiveBarcodeDetection
- [ ] Exportar: salva a coleção de Data em arquivo local
- [ ] Importar: carrega o arquivo exportado para uma coleção
- [~] Gráfico de colunas: NumberOfSeries, ItemsGap, MinimumBarWidth, MarkerSuffix, SeriesAxisMin, SeriesAxisMax — só tipo, rótulo e valor
- [~] Gráfico de linhas: NumberOfSeries, YAxisMin, YAxisMax — só tipo, rótulo e valor
- [ ] Gráficos de colunas e linhas: GridStyle, Markers, XLabelAngle, YLabelAngle, ItemColorSet
- [~] Gráfico de pizza: ShowLabels, LabelPosition, Explode, ItemBorderColor, ItemBorderThickness, ItemColorSet — sem teste do tipo
- 2ª fase Bloco do Power BI: Workspace, Dashboard, Tile, TileUrl, LoadPowerBIContent, PowerBIInteractions (Power BI)
- 2ª fase Bloco do Power BI, filtro pela URL: um filtro, só `eq`, em texto (Power BI)

## Controles clássicos: contêineres, tabela, cartão e tela

https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/controls/control-container
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/controls/control-horizontal-container
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/controls/control-vertical-container
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/controls/control-grid-container
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/controls/control-data-table
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/controls/control-column
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/controls/control-card
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/controls/control-screen
- [x] Contêiner simples: agrupa controles com posição própria; não vale dentro de formulário
- [ ] Contêiner simples, restrições: não aceita tabela de dados, PDF nem scanner web
- [~] Contêiner horizontal: posiciona filhos em linha, sem X e Y — existe, sem teste próprio
- [~] Contêiner vertical: posiciona filhos em coluna — existe, sem teste próprio
- [~] Contêiner automático, Direction, Gap e Wrap — existe, sem teste próprio
- [ ] Contêiner automático, DropShadow e raio por canto
- [ ] Contêiner em grade (prévia): Rows, Columns, Gap, Padding
- [ ] Contêiner em grade, filhos: início e fim de linha e coluna
- [ ] Contêiner em grade, sombra: None, Light, Medium, Heavy
- [~] Tabela de dados: exibe registros só para leitura, sempre com uma linha selecionada — existe, sem teste próprio
- [ ] Tabela de dados, largura das colunas: usuário ajusta, sem salvar
- [~] Tabela de dados, NoDataText e Selected — existe, sem teste próprio
- [ ] Tabela de dados, cabeçalho: HeadingColor, HeadingFill, HeadingFont, HeadingFontWeight, HeadingSize
- [ ] Tabela de dados, linhas: SelectedColor, SelectedFill, HoverColor, HoverFill
- [ ] Coluna da tabela: DisplayName, FieldDisplayName, Text, Order, Width, AutoWidth
- [ ] Coluna da tabela, IsHyperlink: valor clicável, com OnSelect para navegar
- [~] Cartão: DataField, DisplayName, Required, Default, Update, Valid, Error — o formulário monta os campos sozinho
- [ ] Cartão sem campo: DataField em blank não grava
- [~] Tela: BackgroundImage, Fill, ImagePosition, Orientation, Width, Height, Size — existe, sem teste próprio
- [~] Tela, OnVisible: ação ao entrar — existe, sem teste próprio
- [~] Tela, OnHidden: ação ao sair — existe, sem teste próprio
- [ ] Tela, LoadingSpinner e LoadingSpinnerColor: indicador de carga

## Controles geoespaciais e realidade mista

https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/geospatial-component-map
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/geospatial-map-infocards
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/geospatial-map-draw-shapes
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/geospatial-map-routing
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/geospatial-component-input-address
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/mixed-reality-component-view-3d
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/mixed-reality-component-view-shape
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/mixed-reality-component-view-mr
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/mixed-reality-component-measure-distance
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/markup-in-mixed-reality
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/mixed-reality-marker-detection
- 2ª fase Mapa: pinos por latitude/longitude, até 5.000 (mapas na nuvem)
- 2ª fase Mapa: pinos por endereço, até 50 (geocodificação)
- 2ª fase Mapa, agrupamento de pinos ao afastar (mapas na nuvem)
- 2ª fase Mapa, estilos: Road, Night, Road shaded relief, Satellite, Satellite road labels, contraste claro/escuro, cinza claro/escuro (mapas na nuvem)
- 2ª fase Mapa, local padrão: latitude, longitude e zoom de 0 a 22 (mapas na nuvem)
- inviável Mapa, local atual: pino na posição informada (sem receptor GPS, a posição depende de serviço na internet)
- 2ª fase Mapa, controles de zoom, bússola e inclinação (mapas na nuvem)
- 2ª fase Mapa, colunas de rótulo, latitude, longitude, cor e ícone dos pinos (mapas na nuvem)
- 2ª fase Mapa, cartões de informação: nenhum, ao clicar, ao passar; campos escolhidos (mapas na nuvem)
- 2ª fase Mapa, eventos: OnLoad, OnMapClick, OnChange, OnSelect; ClickedLocation (mapas na nuvem)
- 2ª fase Mapa, desenhar formas: polígono, retângulo e círculo, com rótulo e exclusão (prévia) (mapas na nuvem)
- 2ª fase Mapa, importar formas GeoJSON com rótulo e cor; até 500 (mapas na nuvem)
- 2ª fase Mapa, rota entre pontos, com ordem otimizada (prévia) (cálculo de rotas)
- 2ª fase Entrada de endereço: sugestões ao digitar 3 ou mais caracteres (busca de endereços)
- 2ª fase Entrada de endereço, raio de busca por latitude, longitude e metros (busca de endereços)
- 2ª fase Entrada de endereço, SearchResultLimit e dados estruturados do endereço (busca de endereços)
- [ ] Objeto 3D: mostra .glb, .obj ou .stl, com giro e zoom
- [ ] Objeto 3D, pinos por coordenadas: ItemsLabels, PinsX, PinsY, PinsZ, ShowPins, MaxPins
- [ ] Objeto 3D, botão de voltar ao início, AltText e cor de fundo
- [ ] Objeto 3D, eventos: OnModelLoad, OnChange, OnSelect
- inviável Ver em realidade mista: põe modelo 3D ou imagem no ambiente (exige câmera com ARCore/ARKit, que um computador comum não tem)
- inviável Ver em realidade mista, vários modelos por Items e fotos da cena (exige câmera com ARCore/ARKit, que um computador comum não tem)
- inviável Ver forma em realidade mista: cubo com largura, altura, profundidade e unidade (exige câmera com ARCore/ARKit, que um computador comum não tem)
- inviável Câmera de medição: distância, área e volume, com Units e BoxDraw (exige câmera com ARCore/ARKit, que um computador comum não tem)
- inviável Marcação em realidade mista: linhas e setas 3D (prévia) (exige câmera com ARCore/ARKit, que um computador comum não tem)
- inviável Detecção de marcador físico para alinhar o objeto (prévia) (exige câmera com ARCore/ARKit, que um computador comum não tem)

## Controles modernos (Fluent 2)

https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/controls/modern-controls/overview-modern-controls
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/controls/modern-controls/modern-controls-reference
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/controls/modern-controls/modern-control-updates
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/controls/modern-controls/upgrade-fluent-ui-controls-to-modern
- [ ] Ligar controles modernos e temas: Settings > Updates > New
- [ ] Atualizar controle para a versão nova: aviso no controle e botão Update
- [ ] Converter controles Fluent antigos em modernos: comando de atualização
- [ ] Propriedades comuns modernas: Font, Size, Color, FontWeight, Italic, Underline, Strikethrough, Fill, bordas, raio por canto, Tooltip, AccessibleLabel, ContentLanguage
- [ ] BasePaletteColor: troca a cor-base só naquele controle
- [ ] Anexos: arrastar e soltar arquivos na área do controle
- [ ] Anexos, AcceptedFileTypes: extensões aceitas
- [ ] Anexos, MaxAttachments e MaxAttachmentSize
- [ ] Anexos, DropZoneVisibility: Auto, Visible, Hidden, Hover
- [ ] Anexos, ShowFooter: contagem, não salvos e botão de anexar
- [ ] Anexos, saídas: Attachments, AttachmentsCount, IsUploading, LastAddedFile, LastRemovedFile, LastSelectedFile, LastError
- [ ] Anexos, eventos: OnAddFile, OnRemoveFile, OnUndoRemoveFile, OnSelect, OnError
- [ ] Avatar: Name (gera iniciais), Image, Badge de presença, Shape, OnSelect
- [ ] Avatar, Appearance: Brand, Neutral, Colorful e cores nomeadas
- [ ] Grupo de avatares (prévia): ItemName, ItemImage, ItemInitials, ItemPresence, ItemColor, ItemTooltip
- [ ] Grupo de avatares, Layout Stack ou Spread, Gap, MaxInlineItems (padrão 5), AvatarSize
- [ ] Grupo de avatares, excedente: contagem ou ícone que abre a lista
- [ ] Etiqueta (Badge): Content, Icon, IconPosition
- [ ] Etiqueta, Appearance: Filled, Ghost, Outline, Tint
- [ ] Etiqueta, Shape: Circular, Rounded, Square
- [ ] Etiqueta, Intent: Neutral, Highlight, Informative, Positive, Attention, Caution, Urgent, Critical
- [ ] Trilha de navegação (prévia): Items com Key, Value e Icon; SelectedItem e ActiveItem
- [ ] Trilha, estilo próprio do item ativo e menu de excedentes
- [~] Botão, Appearance: Primary, Secondary, Outline, Subtle, Transparent — por cor e borda
- [ ] Botão, Icon, IconStyle (Outline, Filled), IconRotation e Layout (IconBefore, IconAfter, IconOnly)
- [ ] Cartão: Title, Subtitle, Description, Image, HeaderImage, Direction, ImagePosition, DropShadow
- [ ] Cartão, cores e tamanhos por texto: título, subtítulo e descrição
- [ ] Galeria de cartões (prévia): Items com Title, Subtitle, Description, Image, HeaderImage
- [ ] Galeria de cartões, GroupBy: divide em grupos
- [ ] Galeria de cartões, seleção: Selectable, SelectMultiple, ShowSelector, Selected, SelectedItems
- [ ] Galeria de cartões, grade: MinCardWidth (padrão 240), MaxColumns, Gap, CardHeight
- [ ] Galeria de cartões, imagem: CardImagePlacement, CardImagePosition, CardImageRatio
- [ ] Galeria de cartões, LoadingStateText e EmptyStateText
- [~] Caixa de seleção: Label, Checked, OnCheck, OnUncheck — como o clássico
- [~] Caixa de combinação: ItemDisplayText, SelectMultiple (padrão verdadeiro), IsSearchable, SearchText — como o clássico
- [ ] Caixa de combinação, MultiValueDelimiter e AllowExternalSelectedItems
- [ ] Caixa de combinação, Required, ValidationState e DelayOutput
- [~] Seletor de data, Format: LongAbbreviated, Short, Long ou texto livre como "dd/mm/yyyy" — formato fixo do sistema
- [ ] Seletor de data, StartDate, EndDate, StartOfWeek, DateTimeZone, IsEditable, Placeholder
- [~] Lista suspensa: Items, ItemDisplayText, Default, Selected, Required, ValidationState — como o clássico
- [ ] Aparência de campos: FilledDarker (padrão), FilledLighter, Outline
- [ ] Faceta (prévia): painel de filtros por até cinco campos, com FilteredItems
- [ ] Faceta, tipos de campo: escolha, sim/não, faixa de número, faixa de data
- [ ] Faceta, Limpar tudo, Heading e campos recolhíveis
- [~] Formulário moderno: edição ou exibição com DataSource, Item, DefaultMode e largura responsiva — como o clássico
- [ ] Formulário moderno, saídas: Mode, Unsaved, Updates, Valid, Error, ErrorKind, LastSubmit
- [ ] Cabeçalho: Title, Logo, foto do usuário, Style, OnSelectLogo, LogoTooltip, LogoMaxHeight
- [~] Ícone moderno: Icon do Fluent, IconStyle, IconColor, Rotation, OnSelect — usa os ícones Fluent, sem estilo cheio
- [ ] Botão de informação: Content em balão ao clicar
- [ ] Link: Text, Url (bloqueia protocolos perigosos), Wrap, AutoHeight, Type Default ou Subtle
- [ ] Cartão de métrica (prévia): Title, DisplayText, Description, TrendValue, TrendText, TrendType
- [ ] Cartão de métrica, faixa de destaque: HighlightPosition e HighlightColor
- [ ] Entrada numérica: Min, Max, Step, Precision (Auto, 0 a 3 casas), botões de mais e menos
- [ ] Entrada numérica, ValidationState e HintText
- [ ] Persona (prévia): Name, Caption, Details, Image, Presence, OutOfOffice, TextPosition
- [ ] Barra de progresso: Value, Max, Indeterminate, ProgressColor (Brand, Success, Warning, Error), Thickness, Shape
- [~] Grupo de opções: Items, ItemDisplayText, Default, Layout, Required, cores do círculo — como o clássico
- [~] Avaliação: Max, Step (Full, Half), Icon — só estrela inteira
- [~] Deslizante: Default, Min, Max, LayoutDirection, tamanhos Small, Medium, Large — só horizontal
- [ ] Girador: Label, LabelPosition, Appearance Primary ou Inverted
- [ ] Lista de abas: Items, Default, Selected, OnChange
- [ ] Lista de abas, Alignment (Start, Center, End) e Appearance (Transparent, Subtle, Underline, Filled)
- [~] Texto: Wrap, AutoHeight, Align, VerticalAlign, OnSelect — como o clássico
- [~] Entrada de texto, Type: SingleLine, Multiline, Password, Search — falta Search
- [ ] Entrada de texto, TriggerOutput: Keypress, FocusOut, Delayed
- [~] Entrada de texto, MaxLength, Placeholder, Required, ValidationState — sem estado de validação
- [~] Alternância: Label, Checked, LabelPosition, OnCheck, OnUncheck — como o clássico
- [~] Grade de dados: Items, colunas próprias e virtualização de linhas — sem colunas próprias
- [ ] Grade de dados, Searchable, SearchText e DelegateSearch
- [ ] Grade de dados, Sortable: ordena pelo cabeçalho
- [ ] Grade de dados, Pagination None, Auto ou Number; PageSize (100 se inválido)
- [ ] Grade de dados, seleção: SelectMultiple, ShowSelector, Selected, SelectedItems
- [ ] Grade de dados, tipos de coluna: Text, Number, Phone, Email, URL, Button, Image
- [ ] Grade de dados, coluna: HeaderText, Width (padrão 150), Text, Visible, Icon
- [ ] Grade de dados, saídas: CurrentPage, ItemsCount, AllItemsLoaded
- [ ] Grade de dados, ShowAIRowSummary: resumo por IA
- [ ] Tabela moderna (obsoleta, migrar até 1/6/2027): ReflowBehavior vira lista abaixo de 480 px, EnableSorting, EnableRangeSelection, ShowFooter
- 2ª fase Stream (prévia): vídeo do Microsoft Stream por URL (Microsoft Stream)
- [ ] Resposta do Copilot (prévia): pergunta fixa com resposta gerada

## Objeto App, fórmulas nomeadas e funções do usuário

https://learn.microsoft.com/en-us/power-platform/power-fx/reference/object-app
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/working-with-formulas-in-depth
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/global-apps
- [~] App.StartScreen: tela inicial calculada uma vez; não aceita variáveis globais nem coleções — existe, sem teste próprio
- [x] App.OnStart: ação ao abrir; por padrão não segura a primeira tela; pode exigir ligar nas configurações
- [ ] App.OnError: trata erros não capturados com FirstError e AllErrors; vazio mostra a faixa padrão
- [~] App.Formulas: lugar das fórmulas nomeadas, funções e tipos — existe, sem teste próprio
- [~] App.ActiveScreen: tela atual — existe, sem teste próprio
- [ ] App.BackEnabled: liga ou desliga o gesto de voltar do aparelho
- [ ] App.ConfirmExit e ConfirmExitMessage: pergunta antes de fechar; não aparece no Studio
- [ ] App.StudioVersion: versão em texto que publicou o app
- [~] App.Width, App.Height, DesignWidth, DesignHeight, MinScreenWidth, MinScreenHeight: medidas do app — existe, sem teste próprio
- [ ] App.SizeBreakpoints: larguras de corte; padrão 600, 900, 1200 (tablet) e 1200, 1800, 2400 (telefone)
- 2ª fase Cadeia de conexão do Application Insights: envia uso e Trace (Azure)
- [x] Fórmula nomeada: `nome = expressão;`, sempre atual, calculada só quando usada
- [~] Fórmula nomeada, regras: qualquer ordem, sem referência circular, sem ações — existe, sem teste próprio
- [ ] Função do usuário: `Nome(Param: Tipo): Tipo = expressão;`, sem recursão
- [ ] Função de comportamento: `: Void = { ações };` aceita Set, Collect e outras ações
- [ ] Tipo do usuário: `Nome := Type(...)`, com registro, tabela e RecordOf
- [~] Fórmula de ação: roda só no evento (OnSelect, OnVisible etc.), com ações encadeadas por `;` — existe, sem teste próprio
- [ ] Separadores por idioma: com vírgula decimal, lista usa `;` e encadeamento usa `;;`
- [ ] Nomes de funções, propriedades e enums ficam em inglês em qualquer idioma

## Variáveis e coleções

https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/working-with-variables
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/create-update-collection
- [x] Variável global: criada por Set, vale no app inteiro
- [x] Variável de contexto: criada por UpdateContext ou Navigate, vale na tela
- [x] Coleção: criada por Collect ou ClearCollect, vale no app inteiro
- [~] Tipo da variável: deduzido do primeiro uso; tipos em conflito dão erro — existe, sem teste próprio
- [x] Valor inicial: blank; tudo se perde ao fechar o app
- [ ] Remover variável: some quando nenhuma fórmula a cria
- [~] Mesmo nome: a de contexto vence; `[@Nome]` acessa a global — existe, sem teste próprio
- [ ] Nomes reservados: ActiveScreen, Width, Height, Theme, Testing e outros do App
- [~] Ver onde a variável é definida e usada, no painel Variáveis — só valores
- [~] Visualizar o conteúdo das coleções no painel Variáveis — só na execução

## Telas e modelos de tela

https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/add-screen-context-variables
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/power-apps-studio
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/build-responsive-apps
- [x] Tela em branco
- [ ] Tela de boas-vindas: cabeçalho e blocos com imagem, título e descrição
- [~] Cabeçalho e galeria: catálogo com cartões — só o cabeçalho
- [x] Cabeçalho e formulário: formulário com Enviar e Cancelar
- [ ] Cabeçalho e tabela
- [~] Tabela e formulário: busca, tabela, formulário e botões Novo, Editar, Excluir, Enviar, Cancelar prontos — gerado a partir da tabela
- [ ] Pedido de aprovação: formulário com botão Enviar e lista de etapas (Name, Title, Status, Current)
- [ ] Layout Tela dividida: duas metades de 50%; empilha no telefone
- [ ] Layout Barra lateral: lateral fixa, cabeçalho e corpo
- 2ª fase Tela de e-mail: modelo pronto com envio (Office 365)
- [x] Mover tela para cima ou para baixo
- [x] Navegação entre telas: Navigate com transição e Back

## Layout responsivo

https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/create-responsive-layout
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/build-responsive-apps
- [~] Desligar Ajustar à tela: libera o layout responsivo — tamanho fixo que encaixa na janela
- [~] Parent.Width e Parent.Height: tamanho relativo ao pai — sem teste de mudança de tamanho
- [~] Posição por fórmula: centralizar, encostar à direita ou embaixo, preencher o que resta — por fórmula, sem teste
- [ ] Arrastar um controle com fórmula de posição troca a fórmula por número fixo
- [ ] Contêiner automático, Justify: Start, Center, End, Space between
- [ ] Contêiner automático, Align: Start, Center, End, Stretch
- [~] Contêiner automático, Gap: espaço entre filhos — sem teste
- [ ] Contêiner automático, Wrap: quebra para nova linha ou coluna e ignora o Align dos filhos
- [ ] Contêiner automático, Overflow horizontal e vertical: ocultar ou rolar
- [ ] Filho: largura ou altura flexível, com Fill portions
- [ ] Filho: largura e altura mínimas
- [ ] Ordem dos filhos: segue a árvore; arrastar na tela fica bloqueado
- [ ] Contêiner automático não aceita tabela de dados, gráficos nem adicionar imagem
- [ ] Screen.Orientation: Layout.Vertical ou Layout.Horizontal
- [ ] Screen.Size: Small 1, Medium 2, Large 3, ExtraLarge 4

## Galerias

https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/controls/control-gallery
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/add-gallery
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/gallery-dynamic-sizing
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/customize-layout-sharepoint
- [~] Galeria vertical, horizontal, de altura flexível e em branco — só a vertical testada; falta altura flexível
- [ ] Editar o modelo: lápis no canto; mudança vale para todos os itens
- [~] Layouts prontos: só título, título e subtítulo, título/subtítulo/corpo, com imagem — só o do app gerado
- [~] Painel Campos: liga cada controle a uma coluna — por fórmula
- [x] ThisItem: registro do item atual
- [ ] ThisItem.IsSelected: destaca o item selecionado
- [x] Selected: último item clicado; Default: item inicial
- [ ] AllItems e AllItemsCount: itens carregados, com valores dos controles internos
- [~] WrapCount: colunas ou linhas por faixa — sem teste
- [x] TemplateSize, TemplatePadding e TemplateFill
- [~] Altura flexível: item cresce com rótulos de altura automática — existe, sem teste próprio
- [x] Filtrar, buscar e ordenar pela propriedade Items
- [ ] Transition: Pop, Push ou None ao passar o mouse
- [~] ShowScrollbar, ShowNavigation e NavigationStep — só a barra
- [~] Selectable: permite ou não selecionar item — existe, sem teste próprio
- [ ] DelayItemLoading, LoadingSpinner e LoadingSpinnerColor
- [ ] ItemAccessibleLabel: descrição de cada item
- [ ] Galeria aninhada: galeria dentro de galeria (não coberta pelo Test Studio)
- [ ] Limites: não aceita formulário, PDF, Power BI, texto rico, scanner web nem tela rolável dentro

## Formulários e cartões

https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/controls/control-form-detail
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/working-with-forms
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/working-with-form-layout
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/working-with-cards
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/add-form
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/dependent-drop-down-lists
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/create-update-records-bulk
- [x] Formulário de edição: cria e altera um registro
- [x] Formulário de exibição: só leitura
- [x] DataSource e Item: fonte e registro mostrado
- [x] DefaultMode e Mode: Edit, New, View
- [~] Adicionar e remover campos no painel Campos — pela lista de campos
- [ ] Reordenar campos: arrastar ou mover para cima e para baixo
- [ ] Recolher e expandir todos os campos no painel
- [~] Trocar o tipo de controle do campo: texto, várias linhas, lista, deslizante, alternância e outros — o tipo segue a coluna
- [~] Colunas do formulário e encaixe dos cartões na grade — só número de colunas
- [ ] Ajuste automático de posição dos cartões (Snap to columns)
- [ ] Redimensionar cartão e controles sem desbloquear
- [ ] WidthFit: cartão ocupa o espaço livre da linha
- [~] Cartão de dados: título, valor, asterisco de obrigatório e mensagem de erro — sem edição do cartão
- [ ] Desbloquear cartão: libera DataField, Update, Default e troca de controles
- [ ] Cartão personalizado: sem ligação a campo
- [ ] Unsaved: há mudanças não salvas
- [~] Valid: todos os campos atendem às regras — na hora de salvar
- [~] Error e ErrorKind: motivo da falha — na hora de salvar
- [~] LastSubmit: último registro salvo, com o ID — existe, sem teste próprio
- [~] Updates: valores prontos para Patch — existe, sem teste próprio
- [~] OnSuccess, OnFailure e OnReset — OnReset e OnFailure sem teste
- [x] App gerado de dados: telas de lista, detalhe e edição
- [~] Listas dependentes: opções filtradas pela lista anterior — por fórmula, sem teste
- [~] Edição em massa: Patch com coleção de mudanças ou ForAll — por ForAll e Patch, sem teste

## Componentes e bibliotecas

https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/create-component
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/component-properties
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/component-behavior
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/component-library
- [ ] Criar componente na aba Componentes, com tela própria e tamanho
- [ ] Mudança na definição atualiza todas as instâncias do app
- [ ] Inserir instância pelo menu Inserir, categoria Personalizado
- [ ] Propriedade personalizada: nome de exibição, nome, descrição, tipo, definição e tipo de dado
- [ ] Propriedade de dados, entrada: app envia valor ao componente
- [ ] Propriedade de dados, saída: componente devolve valor
- [ ] Propriedade de função, entrada ou saída: calcula com parâmetros
- [ ] Propriedade de ação: função com efeitos, chamada pelo app
- [ ] Propriedade de evento: app define o que roda quando o componente avisa
- [ ] Parâmetros: tipo, obrigatório e valor padrão
- [ ] OnReset: roda com Reset(instância)
- [ ] Disparar OnReset quando a entrada muda: caixa na propriedade
- [ ] Acessar o escopo do app: libera globais, coleções, controles e tabelas ao componente
- [ ] Escopo fechado: Set e Collect ficam só na instância
- [ ] Biblioteca de componentes: arquivo próprio com telas só para teste
- [ ] Permitir personalização: chave por componente da biblioteca
- [ ] Importar da biblioteca: escolher um, vários ou todos os componentes
- [ ] Verificar atualizações da biblioteca e revisar notas de versão
- [ ] Criar cópia local de componente da biblioteca: deixa de receber atualizações
- 2ª fase Compartilhar biblioteca (outros usuários)
- [ ] Biblioteca em uso não pode ser excluída
- [ ] Exportar e importar componentes por arquivo (aposentado, ainda pode ser ligado)

## Temas

https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/controls/modern-controls/modern-theming
- [ ] Painel Temas: escolhe tema pronto para todo o app
- [~] Criar tema: cor-base por seletor, hexadecimal ou RGB — só cor primária
- [ ] Bloquear cor primária (prévia): cor-base entra exata na paleta
- [ ] Fonte padrão do tema
- [ ] Torção e Vibração: −100 a 100
- [ ] Paleta de 16 cores: troca de cor por posição e botão Reset
- [ ] Prévia dos controles antes de criar
- [ ] Copiar tema em YAML
- [ ] Colar tema em YAML: nome repetido é renomeado
- [ ] Temas clássicos (aposentados): ligar em Updates > Retired > Keep classic themes
- [~] Usar o tema em fórmulas: App.Theme e cores da paleta — só a primária

## Dados e conexões

https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/connections-list
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/add-data-connection
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/add-manage-connections
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/working-with-data-sources
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/delegation-overview
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/rename-data-source
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/create-edit-tables
- [~] Painel Dados: lista, busca, adiciona, atualiza e remove fontes — sem painel; usa o app Dados
- [~] Conector de tabela: lê e grava linhas (Dataverse, SharePoint, SQL Server, Excel em nuvem) — só tabelas do app Dados
- 2ª fase Conector de ação: chama funções do serviço (e-mail, usuários, tradução) (serviço externo)
- 2ª fase Conector personalizado (API externa)
- 2ª fase Criar, atualizar credencial e excluir conexão (serviço externo)
- [ ] Recomendação: até 10 conectores e 20 referências de conexão por app
- [ ] Renomear fonte baseada em ação: evita quebrar fórmulas
- [~] Fonte local: coleção no app — existe, sem teste próprio
- [ ] Fonte Excel: exige dados formatados como tabela
- 2ª fase Escolher outro ambiente do Dataverse ao conectar (Dataverse)
- [ ] Criar e editar tabela no designer sem sair do Studio
- [~] Delegação: consulta roda no servidor — a tabela é local, então não há limite de 500 linhas; sem teste com volume
- [~] Consulta não delegável: usa só as primeiras 500 linhas; limite ajustável até 10.000 — não se aplica o limite; sem teste com volume
- [ ] Aviso de delegação: sublinhado azul na fórmula
- [ ] Delegáveis em Filter e LookUp: comparações, And, Or, Not, In, StartsWith, EndsWith, IsBlank, TrimEnds, conforme a fonte
- [ ] Ordenação delegável: Sort por uma coluna e SortByColumns
- [ ] Limites de consulta: dois níveis de LookUp e 20 tabelas juntas
- [ ] Campo deve ficar à esquerda na comparação
- [~] Erros da fonte: função Errors — existe, sem teste próprio

## Mídia no app

https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/add-images-pictures-audio-video
- [ ] Enviar imagem, vídeo ou áudio pelo painel Mídia
- [ ] Inserir mídia na tela a partir do painel
- [ ] Usar mídia por URL HTTPS aberta
- [ ] Mostrar em galeria imagens vindas de caminhos em tabela
- 2ª fase Enviar desenho da caneta ou foto para uma fonte com Patch ou fluxo (fonte externa)

## Power Automate no Studio

https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/working-with-flows
- [ ] Painel Power Automate: fluxos do app e do ambiente
- [ ] Criar fluxo de modelo ou do zero em janela no Studio
- [ ] Adicionar fluxo existente com gatilho do Power Apps
- [ ] Chamar fluxo na fórmula: `Fluxo.Run(parâmetros)` e usar a resposta
- [ ] Editar, atualizar e remover fluxo pelo menu `...`

## Criação de apps e página inicial

https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/intro-maker-portal
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/create-blank-app
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/get-started-create-from-blank
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/data-platform-create-app-scratch
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/app-from-sharepoint
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/edit-app
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/delete-app
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/add-app-solution
- [ ] Menu lateral: Início, Criar, Aprender, Planos, Apps, Hub de IA, Mais e Power Platform
- [ ] Fixar, desafixar e reordenar páginas do menu lateral
- [ ] Descobrir tudo: lista completa de páginas
- [ ] Pesquisa de apps, modelos e ajuda
- 2ª fase Seletor de ambiente (ambientes na nuvem)
- [~] App em branco: Responsivo, Tablet ou Telefone — falta o responsivo
- [ ] App a partir de arquivo Excel ou CSV: até 5 GB; cria tabela e mostra as 20 primeiras linhas
- [ ] Ajustar nome e tipo das colunas antes de criar o app
- 2ª fase App a partir de Excel em nuvem (armazenamento externo)
- 2ª fase App a partir de lista do SharePoint (SharePoint)
- [~] App a partir de tabela do Dataverse: página única com galeria — gerado da tabela local, testado em celular e tablet
- [ ] Criar tabelas novas e gerar o app
- [~] Lista de apps: abrir, editar, detalhes, filtrar por dono — sem filtro nem detalhes
- [ ] Excluir app: apaga também para quem recebeu
- 2ª fase Criar app dentro de solução (Dataverse)

## Configurações do app

https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/power-apps-studio
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/set-aspect-ratio-portrait-landscape
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/working-with-experimental-preview
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/set-name-tile
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/studio-versions
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/get-sessionid
- [~] Nome e descrição do app — só o nome
- [ ] Ícone: lista pronta ou imagem própria, cor de fundo e cor do ícone
- [ ] Salvamento automático: a cada dois minutos
- [ ] Limite de linhas de dados: 500 por padrão
- 2ª fase Uso offline e perfil offline (Dataverse)
- [ ] Depurar app publicado: inclui fórmulas no monitor
- 2ª fase Criação automática de variáveis de ambiente (Dataverse)
- [ ] Ligar a propriedade App.OnStart
- [~] Orientação: retrato ou paisagem — pelo tamanho
- [x] Proporção e tamanho (tablet): lista ou personalizado, largura 50–3840 e altura 50–2160
- [~] Ajustar à tela — sempre ligado
- [ ] Bloquear proporção: desligado junto com Ajustar à tela
- [ ] Bloquear orientação
- [ ] Mostrar a área de notificações do celular
- [ ] Otimizar aparência incorporada: alinha acima à esquerda quando embutido
- [ ] Atualizações: chaves em abas Novo, Prévia, Experimental e Aposentado, com busca
- [ ] Suporte: versão do Studio, ID da sessão e copiar detalhes
- 2ª fase Trocar a versão do Studio da sessão (Studio na nuvem)

## Visualizar, salvar, publicar e versões

https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/preview-app
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/save-publish-app
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/restore-an-app
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/export-import-app
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/export-import-app-package
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/export-import-single-app
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/how-to/deep-linking
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/embed-apps-dev
- [~] Visualizar no Studio: F5 — por botão, sem F5
- [ ] Visualizar em aparelho: tablets, telefones e tamanho personalizado, com moldura
- [ ] Visualizar na web: preencher a janela ou tamanho da tela de desenho
- [ ] Alternar orientação na visualização: travado se a orientação estiver bloqueada
- [~] Salvar: cada vez cria uma versão — grava direto; a versão só nasce quando pedida
- [~] Salvar com notas da versão — comentário da versão
- [~] Salvar como: cópia com outro nome — por Duplicar
- [~] Baixar cópia .msapp — formato próprio .soapp
- [~] Importar .msapp como app — formato próprio .soapp
- [ ] Publicar com descrição da versão
- 2ª fase Aviso ao usuário: nova versão a caminho e botão Atualizar (publicação no servidor)
- [~] Histórico de versões: marca Live na versão em uso — sem marca da versão em uso
- [x] Restaurar versão antiga: cria nova versão
- [ ] Exportar pacote: por recurso, Atualizar ou Criar novo, com comentário
- 2ª fase Importar pacote: escolher ação por recurso e ligar conexões (ambiente)
- [ ] Link direto com parâmetros: lidos por Param
- 2ª fase Incorporar em página por iframe, com cor de carregamento (app hospedado)

## Compartilhar e colaborar

https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/share-app
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/share-app-guests
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/comments
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/copresence-power-apps-studio
- 2ª fase Compartilhar com pessoa ou grupo como Usuário (diretório de usuários)
- 2ª fase Compartilhar como Coproprietário: edita e compartilha, não exclui (diretório de usuários)
- 2ª fase Direitos de acesso aos dados ao compartilhar (Dataverse)
- 2ª fase Convite por e-mail com mensagem e imagem do app (e-mail)
- 2ª fase Gerenciar acesso: mudar ou remover (diretório de usuários)
- 2ª fase Compartilhar com convidados externos (Entra B2B)
- [ ] Comentário em tela ou controle: botão direito > Novo comentário
- [ ] Comentário: editar e excluir
- [ ] Comentário: resolver, reabrir, excluir a conversa
- 2ª fase Menção com @ e aviso por e-mail (outros usuários)
- 2ª fase Ver quem está no app (vários usuários)
- 2ª fase Somente leitura quando outro edita, com botão para assumir (vários usuários)
- 2ª fase Inatividade de duas horas: pergunta e passa para leitura (vários usuários)
- 2ª fase Edição simultânea: até 10 pessoas; ligar em Settings > Updates > New (vários usuários)
- 2ª fase Durante a edição simultânea: sem desfazer, recortar, pesquisa nem salvar como (vários usuários)

## Verificador do app e acessibilidade

https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/accessibility-checker
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/accessible-apps
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/accessibility-keyboard-navigation
- [x] Verificador do app: ícone com lista de problemas
- [x] Abrir a propriedade com problema a partir da lista
- [x] Verificar de novo
- [~] Acessibilidade: ordem por gravidade (erro, aviso, dica) e depois por tela — erro e aviso, sem dica
- [x] Erro: controle interativo sem AccessibleLabel
- [ ] Erro: borda de foco com espessura 0
- [ ] Aviso: áudio ou vídeo sem legendas
- [ ] Aviso: gráfico sem rótulos ou mídia e caneta sem controles visíveis
- [ ] Aviso: HTML em controle que não é texto HTML
- [ ] Aviso: início automático de áudio ou vídeo
- [ ] Dica: tela com nome padrão
- [ ] Dica: controle de estado sem texto de valor
- [ ] Dica: TabIndex maior que 0
- [ ] Dica: caneta sem outro meio de entrada
- [ ] Navegação por teclado melhorada (experimental): priorizar filhos e permitir foco nos filhos

## Monitor ao vivo

https://learn.microsoft.com/en-us/power-apps/maker/monitor-overview
https://learn.microsoft.com/en-us/power-apps/maker/monitor-canvasapps
https://learn.microsoft.com/en-us/power-apps/maker/monitor-advanced
https://learn.microsoft.com/en-us/power-apps/maker/monitor-collaborative-debugging
https://learn.microsoft.com/en-us/power-apps/maker/common/monitor-app-performance
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/application-insights
- [~] Abrir por Ferramentas avançadas, em aba própria ligada à sessão do Studio — dentro da execução
- [~] Tabela de eventos: Id, Time, Category, Operation, Result, Result Info, Status, Duration, Data Source, Control, Property, Response size — eventos e variáveis, sem tempos
- [ ] Detalhe do evento: abas com visão geral, fórmula, pedido e resposta
- [ ] Cor na linha para erro e aviso
- 2ª fase Monitorar app publicado (app hospedado)
- [ ] Baixar eventos em .json ou .csv
- [ ] Carregar .json salvo para análise
- 2ª fase Convidar pessoa para a sessão: link vale 60 minutos (vários usuários)
- 2ª fase Conectar usuário do app à sessão (vários usuários)
- 2ª fase Painel de desempenho: taxa de abertura, sessões, tempo até interagir, tempo de carga, pedidos de dados (telemetria na nuvem)
- 2ª fase Application Insights: uso e rastros (Azure)

## Test Studio

https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/test-studio
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/working-with-test-studio
- [ ] Abrir por Ferramentas avançadas; o app precisa estar salvo
- [ ] Suíte de testes: agrupa casos, rodados em ordem com o mesmo estado
- [ ] Caso de teste: nome, descrição e passos
- [ ] Gravar: usa o app publicado e gera passos; regravar troca os antigos
- [ ] Inserir passo acima: vazio, Assert, SetProperty, Select ou Trace
- [ ] Editar fórmula e descrição do passo
- [ ] Assert: condição e mensagem de falha
- [ ] Rodar caso ou suíte: marca verde por passo; mostra a mensagem do erro
- 2ª fase Copiar link para rodar no navegador (app hospedado)
- [ ] OnTestCaseStart, OnTestCaseComplete e OnTestSuiteComplete
- [ ] TestCaseInfo e resultados: nome, descrição e ID do caso e da suíte
- [ ] Limites: sem componentes, galerias aninhadas, mídia nem coluna de pessoa

## Código do app

https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/code-view
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/power-apps-yaml
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/git-version-control
- [ ] Ver código do controle e filhos em YAML: botão direito > View code
- [ ] Copiar código do controle
- [ ] Colar código: cria o controle depois de validar
- [ ] Localizar no código: Ctrl+F
- [ ] Arquivos .pa.yaml dentro do .msapp: um do App e um por tela, só leitura
- 2ª fase Integração com Git por solução (repositório Git)

## Copilot e IA na criação

https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/ai-overview
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/ai-conversations-create-app
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/canvas-authoring-agent
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/create-canvas-external-tools
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/ai-edit-app
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/power-apps-ideas-transform
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/ai-field-suggestions
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/controls/copilot-rename-controls
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/add-ai-copilot
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/copilot-answer-control-overview
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/microsoft-365-copilot-canvas-app
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/agent-builder
- [ ] Criar tabelas e app por conversa
- [ ] Agente de autoria: mostra um plano, pede aprovação e monta o app (prévia)
- 2ª fase Ferramenta externa de código com IA ligada à edição simultânea (IA na nuvem)
- 2ª fase Painel Copilot do Studio (retirado a partir de 6/1/2026) (IA na nuvem)
- [ ] Ideias: texto comum vira filtro e ordenação em galeria, lista e rótulo
- [ ] Sugestão de campos: até 10 colunas para formulário, galeria ou tabela
- [ ] Renomear controles com sugestão em lote (prévia); fórmulas acompanham
- [ ] Controle Copilot (sem novas inserções desde 2/2/2026)
- [ ] Controle Resposta do Copilot (retirado desde 2/2/2026)
- [ ] Microsoft Copilot para usuários do app (prévia)
- [ ] Criar agente a partir do app

## Offline, celular e formulário do SharePoint

https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/offline-apps
https://learn.microsoft.com/en-us/power-apps/mobile/canvas-mobile-offline-overview
https://learn.microsoft.com/en-us/power-apps/mobile/canvas-mobile-offline-setup
https://learn.microsoft.com/en-us/power-apps/mobile/canvas-mobile-offline-working
https://learn.microsoft.com/en-us/power-apps/mobile/optimize-for-devices-controls
https://learn.microsoft.com/en-us/power-apps/mobile/run-powerapps-on-mobile
https://learn.microsoft.com/en-us/power-apps/mobile/scan-qr-code
https://learn.microsoft.com/en-us/power-apps/mobile/set-startup-app-mobile
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/add-notifications
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/sharepoint-form-integration
- [~] Offline por código: SaveData e LoadData guardam coleções; 30 a 70 MB na maioria dos aparelhos — existe, sem teste próprio
- [ ] Detectar conexão: Connection.Connected e Connection.Metered
- 2ª fase Offline nativo: perfil automático ou personalizado, até 3 milhões de linhas (Dataverse)
- 2ª fase Primeira sincronização e atualizações só do que mudou (Dataverse)
- 2ª fase Ícone de sincronização: conectado, sem rede, sincronizando, pendente, erro (Dataverse)
- 2ª fase Modelo de tela offline inserido sozinho (Dataverse)
- [ ] Otimizar para aparelhos (prévia): filtra controles nativos no menu Inserir
- 2ª fase App no celular: lista de apps, recentes e favoritos (login)
- [ ] Abrir app por código QR
- 2ª fase Definir app inicial no celular (app móvel)
- 2ª fase Notificação push com mensagem e parâmetros (serviço de push)
- 2ª fase Formulário personalizado de lista do SharePoint (SharePoint)

## Model-driven: designer de app e navegação

https://learn.microsoft.com/en-us/power-apps/maker/model-driven-apps/app-designer-overview
https://learn.microsoft.com/en-us/power-apps/maker/model-driven-apps/create-model-driven-app
https://learn.microsoft.com/en-us/power-apps/maker/model-driven-apps/app-navigation
https://learn.microsoft.com/en-us/power-apps/maker/model-driven-apps/create-remove-pages
https://learn.microsoft.com/en-us/power-apps/maker/model-driven-apps/app-properties
https://learn.microsoft.com/en-us/power-apps/maker/model-driven-apps/create-site-map-app
https://learn.microsoft.com/en-us/power-apps/maker/model-driven-apps/validate-app
- [~] Criar app com nome e descrição — só o nome
- [~] Barra: Voltar, Adicionar página, Configurações, Editar formulário ou exibição, Comentários, Salvar, Publicar, Executar — sem formulários e exibições ali
- [~] Prévia do app em tempo real — só em Executar
- [x] Painel Páginas: navegação e todas as páginas
- [~] Painel Dados: tabelas do app e do ambiente — só na caixa de adicionar
- [ ] Painel Automação: fluxos de processo do app
- [ ] Seletor de tamanho da prévia, zoom e ajustar à tela
- [x] Página de tabela: lista e formulário juntos
- [~] Página de painel: sistema, interativo ou Power BI — painel próprio de gráfico, lista e número
- [ ] Página personalizada
- [ ] Página de recurso web
- [ ] Página por link
- [ ] Página gerada por descrição
- [~] Mostrar ou não a página na navegação — só tirando o item
- [~] Área: título, ícone, ID e textos traduzidos; precisa ligar Áreas — só o título
- [~] Grupo: título, ID e textos traduzidos — só áreas
- [x] Subárea: título, ícone e ordem
- [ ] Mostrar Início, Recentes e Fixados: ligados por padrão
- [ ] Grupos recolhíveis: desligado por padrão
- [~] Escolher formulários, exibições e gráficos de cada tabela — todas entram
- [ ] Editar tabela e exibição sem sair do designer
- [~] Nome, descrição, ícone e página de boas-vindas do app — só nome
- [ ] Recursos por app: notificações, abas fixas no celular, barra móvel, preenchimento por IA e outros
- [ ] Validar app: lista componentes ausentes (designer clássico)

## Model-driven: páginas personalizadas

https://learn.microsoft.com/en-us/power-apps/maker/model-driven-apps/model-app-page-overview
https://learn.microsoft.com/en-us/power-apps/maker/model-driven-apps/design-page-for-model-app
https://learn.microsoft.com/en-us/power-apps/maker/model-driven-apps/page-powerfx-in-model-app
https://learn.microsoft.com/en-us/power-apps/maker/model-driven-apps/embed-canvas-app-in-form
https://learn.microsoft.com/en-us/power-apps/maker/model-driven-apps/generative-pages
- [ ] Página de tela inteira, diálogo central, diálogo lateral ou painel lateral
- [ ] Controles aceitos: subconjunto com texto, data, botão, listas, contêineres, galeria, formulário, imagem, ícone e texto rico
- [ ] Navigate para outra página personalizada pelo nome
- [ ] Navigate para exibição padrão ou específica da tabela
- [ ] Navigate para formulário padrão ou específico do registro
- [ ] Navigate para formulário novo, com ou sem valores iniciais
- [ ] Param("etn") e Param("id"): tabela e registro recebidos
- [ ] Back: volta à página anterior ou fecha o diálogo
- [ ] Notify: aviso acima da página
- [ ] App de tela incorporado em formulário, com o registro atual

## Model-driven: criar exibições

https://learn.microsoft.com/en-us/power-apps/maker/model-driven-apps/create-or-edit-model-driven-app-view
https://learn.microsoft.com/en-us/power-apps/maker/model-driven-apps/choose-and-configure-columns
https://learn.microsoft.com/en-us/power-apps/maker/model-driven-apps/create-edit-view-filters
https://learn.microsoft.com/en-us/power-apps/maker/model-driven-apps/configure-sorting
https://learn.microsoft.com/en-us/power-apps/maker/model-driven-apps/specify-default-views
- [~] Tipos: pessoal, pública e do sistema — faltam as pessoais
- [ ] Nova exibição com nome e descrição
- [~] Adicionar coluna: clique ou arraste; Todas, Padrão ou Personalizadas — no app Dados
- [ ] Coluna de tabela relacionada
- [ ] Remover coluna
- [ ] Reordenar: arrastar, mover para esquerda ou direita
- [ ] Largura: arrastar a borda
- [ ] Ordenar por uma coluna ou várias com Shift
- [ ] Ordenar por, depois por: no painel de propriedades
- [ ] Filtro por coluna: operador e valor
- [ ] Construtor de filtros: linhas, grupos E/OU e tabela relacionada
- [ ] Agrupar e desagrupar condições; recolher grupo
- [~] Definir exibição padrão da tabela — no app Dados
- [ ] Sugestão de colunas por IA

## Model-driven: propriedades do controle de grade

https://learn.microsoft.com/en-us/power-apps/maker/model-driven-apps/the-power-apps-grid-control
https://learn.microsoft.com/en-us/power-apps/maker/model-driven-apps/power-apps-grid-control
https://learn.microsoft.com/en-us/power-apps/maker/model-driven-apps/make-grids-lists-editable-custom-control
- [ ] Edição na grade: desligada por padrão
- [ ] Filtro no cabeçalho: ligado por padrão
- [ ] Ordenação no cabeçalho: ligada por padrão
- [ ] Agrupamento por coluna: desligado por padrão
- [ ] Totais: soma, mínimo, máximo, média; desligado por padrão
- [ ] Reordenar colunas na grade
- [~] Seleção múltipla: ligada por padrão — sem selecionar intervalo
- [ ] Selecionar faixa de células e copiar para o Excel
- [ ] Barra de letras no rodapé: desligada por padrão
- [~] Paginação no lugar da rolagem infinita: desligada por padrão — sempre páginas de 50
- [~] Cores das opções em colunas de escolha: desligado por padrão — sempre ligado
- [ ] Ícone do estado da linha na edição: inválida, salvando
- [ ] Ícone do tipo de dado no cabeçalho: desligado por padrão
- [~] Links permitidos: todos ou só coluna principal — só a principal
- [ ] Comportamento em tela estreita: Reflow, só grade ou só lista
- [ ] Lista: avatar, número de colunas (padrão 3), faixas alternadas e rótulos
- [ ] Grade aninhada: linhas relacionadas ao expandir
- [ ] Grade editável clássica (obsoleta): agrupar por, filtro e barra alfanumérica

## Model-driven: ações do usuário na grade

https://learn.microsoft.com/en-us/power-apps/user/grid-filters
https://learn.microsoft.com/en-us/power-apps/user/grid-filters-advanced
https://learn.microsoft.com/en-us/power-apps/user/faq-for-grids-views
https://learn.microsoft.com/en-us/power-apps/user/navigation
https://learn.microsoft.com/en-us/power-apps/user/calendar-view
- [~] Seletor de exibições: pessoais antes das do sistema, com busca e rótulo Padrão — troca de exibição sem busca
- [~] Buscar na grade: filtra a exibição atual ou usa busca rápida — só busca rápida
- [ ] Curinga `*` no início ou fim da busca
- [~] Contador de linhas — sem teste
- [ ] Rolagem infinita
- [~] Paginação: página anterior, próxima e intervalo mostrado — páginas testadas; sem intervalo
- [ ] Barra de letras: filtra pela primeira coluna ordenada
- [~] Cabeçalho, ordenar: crescente ou decrescente; Shift soma colunas — uma coluna, sem teste
- [ ] Cabeçalho, filtrar por: operadores conforme o tipo
- [ ] Filtro por vários valores
- [ ] Filtro de pesquisa relacionada: lista de até 100 com sugestões
- [ ] Filtro de data: em, antes, depois, últimos e próximos períodos
- [ ] Filtro por tipo de atividade
- [ ] Agrupar por: uma coluna; data por dia, semana, mês, trimestre ou ano
- [ ] Desagrupar; o agrupamento não fica salvo na exibição
- [ ] Totais no rodapé da coluna; não ficam salvos
- [ ] Mover coluna e largura no cabeçalho
- [ ] Editar colunas: adicionar, remover, mover, restaurar padrão
- [ ] Editar colunas: um nível de tabela relacionada
- [ ] Editar filtros: linha, grupo, tabela relacionada (até 10 níveis), restaurar padrão
- [ ] Asterisco no nome: exibição alterada e não salva
- [ ] Salvar alterações na exibição atual
- [ ] Salvar como nova exibição pessoal
- [ ] Definir exibição atual como minha padrão
- [ ] Voltar à exibição padrão do sistema
- 2ª fase Compartilhar exibição pessoal (outros usuários)
- [ ] Baixar FetchXML da exibição
- [ ] Mostrar como: grade, calendário ou outro controle
- [ ] Calendário: dia, semana e mês
- [ ] Calendário: detalhe em janela, abrir registro e excluir
- [ ] Calendário: criar item na data
- [ ] Mostrar gráfico ao lado da grade

## Model-driven: criar formulários

https://learn.microsoft.com/en-us/power-apps/maker/model-driven-apps/form-designer-overview
https://learn.microsoft.com/en-us/power-apps/maker/model-driven-apps/types-forms
https://learn.microsoft.com/en-us/power-apps/maker/model-driven-apps/create-and-edit-forms
https://learn.microsoft.com/en-us/power-apps/maker/model-driven-apps/add-move-or-delete-fields-on-form
https://learn.microsoft.com/en-us/power-apps/maker/model-driven-apps/add-move-or-delete-sections-on-form
https://learn.microsoft.com/en-us/power-apps/maker/model-driven-apps/add-move-or-delete-tabs-on-form
https://learn.microsoft.com/en-us/power-apps/maker/model-driven-apps/form-designer-header-properties
https://learn.microsoft.com/en-us/power-apps/maker/model-driven-apps/using-tree-view-on-form
https://learn.microsoft.com/en-us/power-apps/maker/model-driven-apps/control-access-forms
https://learn.microsoft.com/en-us/power-apps/maker/model-driven-apps/manage-auto-save
https://learn.microsoft.com/en-us/power-apps/maker/model-driven-apps/configure-event-handlers-legacy
- [~] Formulário principal — desenhado no app Dados
- [ ] Formulário de criação rápida: painel lateral
- [ ] Formulário de exibição rápida: dados do registro relacionado, só leitura
- [ ] Formulário de cartão: dados compactos para telas pequenas
- [ ] Designer: Salvar, Publicar, Desfazer, Refazer
- [ ] Designer: painéis Colunas, Componentes, Árvore, Bibliotecas e Regras de negócio
- [ ] Designer: tamanho da prévia, zoom e ajustar à largura
- [ ] Mostrar ocultos na prévia
- [ ] Propriedades do formulário: título, descrição, largura máxima (1900 px), mostrar imagem
- [~] Adicionar coluna: arrastar ou clicar; só não usadas — no app Dados
- [ ] Criar coluna nova no designer
- [~] Coluna: rótulo, ocultar rótulo, ocultar, ocultar no telefone, bloquear, somente leitura — no app Dados, parte das opções
- [ ] Coluna: largura em colunas da seção, altura em linhas, usar o espaço livre
- [ ] Coluna: trocar o componente por web, telefone e tablet
- [~] Seção: rótulo, até quatro colunas, rótulo acima ou à esquerda, ocultar — no app Dados, parte das opções
- [~] Aba: layout de 1 ou mais colunas, rótulo, expandida por padrão, ocultar — no app Dados, parte das opções
- [ ] Mover coluna, seção e aba: arrastar ou recortar e colar
- [ ] Cabeçalho: até quatro colunas visíveis; painel com as demais, que pode ser ocultado
- [ ] Árvore: seleciona inclusive itens ocultos
- [ ] Eventos com JavaScript: ao carregar, ao salvar e ao mudar
- [ ] Ordem dos formulários e formulário de reserva
- 2ª fase Formulário por direito de acesso (diretório de usuários)
- [ ] Formulário ativo ou inativo
- [ ] Salvamento automático: ligado; grava 30 segundos após a mudança e ao sair

## Model-driven: componentes de formulário

https://learn.microsoft.com/en-us/power-apps/maker/model-driven-apps/add-move-configure-or-delete-components-on-form
https://learn.microsoft.com/en-us/power-apps/maker/model-driven-apps/additional-controls-for-dynamics-365-for-phones-and-tablets
https://learn.microsoft.com/en-us/power-apps/maker/model-driven-apps/form-designer-add-configure-subgrid
https://learn.microsoft.com/en-us/power-apps/maker/model-driven-apps/form-designer-add-configure-quickview
https://learn.microsoft.com/en-us/power-apps/maker/model-driven-apps/form-designer-add-configure-lookup
https://learn.microsoft.com/en-us/power-apps/maker/model-driven-apps/form-component-control
https://learn.microsoft.com/en-us/power-apps/maker/model-driven-apps/set-up-timeline-control
https://learn.microsoft.com/en-us/power-apps/maker/model-driven-apps/rich-text-editor-control
https://learn.microsoft.com/en-us/power-apps/maker/model-driven-apps/add-calendar-control
- [~] Subgrade: tabela, exibição padrão, só relacionados ou todos — no app Dados; sem teste aqui
- [ ] Subgrade: usuário troca exibição (todas ou escolhidas)
- [ ] Subgrade: caixa de busca, que pode ser oculta
- [ ] Subgrade: só gráfico, gráfico padrão e troca de gráfico
- [ ] Subgrade: 2 a 250 linhas
- [ ] Exibição rápida: um ou mais formulários conforme a tabela relacionada
- [ ] Pesquisa: exibição padrão, troca de exibição, sem recentes
- [ ] Pesquisa: criar e editar em diálogo
- [ ] Componente de formulário: edita registro relacionado dentro do formulário
- [ ] Linha do tempo: 10 registros por vez, até 50
- [ ] Linha do tempo: tipos atividades, notas e publicações
- [ ] Linha do tempo: painel de filtro, entrada rápida e ordem padrão
- [ ] Calendário: colunas de início, fim, descrição e duração
- [ ] Texto rico: barra configurável, limite de tamanho de imagem ajustável
- [ ] Entrada por caneta: desenhar e apagar
- [ ] Caixa de seleção e conjunto de opções
- [ ] Avaliação por estrelas: só em número inteiro
- [ ] Recurso web de HTML ou imagem
- 2ª fase Site externo em iframe (site externo)

## Model-driven: regras de negócio

https://learn.microsoft.com/en-us/power-apps/maker/model-driven-apps/create-business-rules-recommendations-apply-logic-form
- [~] Designer visual: condição com ramos sim e não — lista de condições, sem desenho
- [~] Condições com E/OU, por valor, coluna ou fórmula — só valor
- [ ] Instantâneo da regra em imagem
- [x] Ação: definir valor, por valor fixo, outra coluna ou fórmula
- [~] Ação: valor padrão só quando vazio — existe, sem teste próprio
- [~] Ação: mensagem de erro que impede salvar — existe, sem teste próprio
- [~] Ação: bloquear ou desbloquear coluna — existe, sem teste próprio
- [x] Ação: mostrar ou ocultar coluna
- [~] Ação: tornar obrigatório ou opcional — existe, sem teste próprio
- [ ] Ação: recomendação com lâmpada e botão de aplicar
- [~] Escopo: tabela inteira, todos os formulários ou um formulário — só a tabela toda
- [ ] Validar, ativar e desativar; editar exige desativar

## Model-driven: barra de comandos

https://learn.microsoft.com/en-us/power-apps/maker/model-driven-apps/command-designer-overview
https://learn.microsoft.com/en-us/power-apps/maker/model-driven-apps/use-command-designer
https://learn.microsoft.com/en-us/power-apps/maker/model-driven-apps/commanding-use-powerfx
- [ ] Locais: grade principal, formulário principal, subgrade, exibição associada e ações rápidas
- [ ] Tipos: comando, menu, grupo e botão dividido
- [ ] Comando: rótulo, ícone, dica com título e descrição, texto de acessibilidade, ordem
- [ ] Reordenar comandos arrastando
- [ ] Ação por fórmula Power Fx
- [ ] Ação por função JavaScript
- [ ] Visível sempre ou por fórmula
- [ ] Self.Selected: Item, AllItems, State, Unsaved
- [ ] AutoSave: grava o formulário antes da ação; ligado por padrão
- [ ] Patch no registro selecionado
- [ ] Confirm e Notify no comando
- [ ] Navigate para página, exibição ou formulário

## Model-driven: usar formulário e registros

https://learn.microsoft.com/en-us/power-apps/user/navigation
https://learn.microsoft.com/en-us/power-apps/user/create-a-record
https://learn.microsoft.com/en-us/power-apps/user/edit-rows
https://learn.microsoft.com/en-us/power-apps/user/lookup-field
https://learn.microsoft.com/en-us/power-apps/user/assign-or-share-records
https://learn.microsoft.com/en-us/power-apps/user/share-row
https://learn.microsoft.com/en-us/power-apps/user/access-checker
https://learn.microsoft.com/en-us/power-apps/user/deactivate-activate-account-contact
https://learn.microsoft.com/en-us/power-apps/user/merge-duplicate-records
https://learn.microsoft.com/en-us/power-apps/user/collaboration
https://learn.microsoft.com/en-us/power-apps/user/add-connection-role
- [ ] Trocar de app pelo nome no topo
- [ ] Recolher o menu lateral
- [ ] Recentes: abrir e fixar
- [ ] Fixados: abrir e desafixar
- [~] Trocar de área no rodapé do menu — todas as áreas aparecem no menu
- [x] Botão Voltar
- [ ] Criação rápida pelo `+`
- [x] Novo registro pelo comando Novo
- [~] Salvar; salvar e fechar; salvar e criar outro — falta salvar e criar outro
- [~] Marcas no campo: asterisco obrigatório, mais recomendado, cadeado só leitura — só o asterisco
- [~] Aviso de alterações não salvas ao sair — sem teste
- [~] Abas do formulário — sem teste aqui
- [~] Aba Relacionado: lista de tabelas ligadas — por aba de filhos, sem teste aqui
- [ ] Navegar pela lista de registros ao lado do formulário
- [ ] Edição em massa: dois ou mais registros no mesmo formulário
- [~] Pesquisa relacionada: digitar, recentes, ver tudo — só digitar
- [ ] Pesquisa relacionada: novo registro e trocar exibição
- [ ] Pesquisa relacionada: filtrar por tipo de tabela
- [ ] Pesquisa relacionada: começa com; `*` para conter
- [ ] Pesquisa avançada em janela
- [ ] Campo com vários registros de várias tabelas (PartyList)
- 2ª fase Atribuir registro a mim, usuário ou equipe (outros usuários)
- 2ª fase Compartilhar registro com permissões por pessoa (outros usuários)
- 2ª fase Copiar link e enviar link por e-mail (app hospedado)
- 2ª fase Verificar acesso ao registro (outros usuários)
- [x] Desativar e ativar registro
- [x] Excluir registro
- [ ] Detectar duplicados ao criar, editar ou importar
- [ ] Mesclar dois registros de conta, contato ou cliente potencial, escolhendo o principal
- [ ] Conexão entre registros com papel
- 2ª fase Ver quem está no mesmo registro (vários usuários)

## Model-driven: linha do tempo

https://learn.microsoft.com/en-us/power-apps/user/add-activities
https://learn.microsoft.com/en-us/power-apps/user/use-@mentions
- [~] Criar nota, compromisso, tarefa, telefonema ou e-mail pelo `+` — só nota
- [ ] Buscar na linha do tempo
- [ ] Filtrar por tipo de registro e de atividade
- [ ] Filtrar por situação: ativa, atrasada, fechada
- [ ] Filtrar por vencimento e data de alteração: 24 horas, 7 e 30 dias
- [ ] Limpar filtros; ícone escuro indica filtro ativo
- [ ] Lembrar meus filtros
- [ ] Expandir ou recolher tudo ou um item
- [ ] Ações ao passar o mouse conforme o tipo
- [ ] Ordenar do mais novo ou do mais antigo
- [ ] Atualizar a linha do tempo
- [ ] Densidade: espaçosa ou compacta
- [ ] E-mails em conversa
- [ ] Ler e-mail na própria linha
- [~] Anexar arquivo à nota — só no registro
- 2ª fase Mencionar colega com @ em nota (outros usuários)
- [ ] Restaurar configurações padrão

## Model-driven: painéis e gráficos

https://learn.microsoft.com/en-us/power-apps/maker/model-driven-apps/create-edit-dashboards
https://learn.microsoft.com/en-us/power-apps/maker/model-driven-apps/create-edit-system-chart
https://learn.microsoft.com/en-us/power-apps/maker/model-driven-apps/configure-interactive-experience-dashboards
https://learn.microsoft.com/en-us/power-apps/user/track-your-progress-with-dashboard-and-charts
https://learn.microsoft.com/en-us/power-apps/user/chart_on_form
https://learn.microsoft.com/en-us/power-apps/user/interactive-dashboards
- [ ] Painel do sistema e painel pessoal
- [ ] Layouts: 2, 3, 3 com larguras variadas ou 4 colunas
- [~] Painel com até seis componentes: gráfico ou lista — só pela lista de blocos, sem posição
- [~] Escolher tabela, exibição e gráfico do componente — tabela, exibição e agrupamento
- [ ] Permitir trocar a exibição: não, todas ou escolhidas
- [ ] Permitir trocar o gráfico
- [ ] Definir painel como padrão
- 2ª fase Compartilhar painel pessoal (outros usuários)
- [~] Gráfico: atualizar, ver registros, expandir, dica ao passar o mouse — só atualizar
- [~] Tipos: coluna, barra, pizza, rosca, área e outros da lista — só colunas, barras, linha e pizza
- [~] Agregação: soma, média, contagem, mínimo, máximo — só contagem testada
- [ ] Várias séries e até duas categorias
- [ ] Empilhado e 100% empilhado: barra, coluna e área
- [ ] Primeiros ou últimos N itens
- [ ] Agrupar data por período
- [ ] Exportar e importar gráfico em arquivo
- [ ] Gráfico pessoal e do sistema
- [ ] Painel interativo de vários fluxos: quatro layouts, visão padrão ou em blocos
- [ ] Painel interativo de fluxo único: lista à esquerda, filtros e blocos à direita
- [ ] Filtro visual: clicar no gráfico filtra tudo
- [ ] Filtro global e de período; limpar tudo
- 2ª fase Painel do Power BI (Power BI)
- [ ] Visualizar a exibição no Power BI

## Model-driven: fluxo de processo de negócio

https://learn.microsoft.com/en-us/power-automate/business-process-flows-overview
https://learn.microsoft.com/en-us/power-automate/create-business-process-flow
https://learn.microsoft.com/en-us/power-apps/user/work-with-business-processes
- [ ] Barra de etapas no topo do formulário
- [ ] Abrir etapa e preencher os passos
- [ ] Próxima etapa: exige os passos obrigatórios
- [ ] Prender a etapa no lado direito
- [ ] Trocar entre processos simultâneos no mesmo registro
- [ ] Designer: etapa com nome e categoria
- [ ] Designer: passo ligado a coluna, obrigatório ou não
- [ ] Designer: condição que divide o caminho
- [ ] Designer: fluxo de trabalho ao entrar, sair ou no processo todo
- [ ] Designer: validar, salvar rascunho, ativar
- [ ] Designer: instantâneo em imagem e minimapa
- [ ] Limites: 10 processos ativos por tabela, 30 etapas e cinco tabelas por processo
- 2ª fase Ordem dos processos e acesso por papel (diretório de usuários)
- [ ] Situação final: concluído ou abandonado

## Model-driven: pesquisa

https://learn.microsoft.com/en-us/power-apps/user/search
https://learn.microsoft.com/en-us/power-apps/user/relevance-search
https://learn.microsoft.com/en-us/power-apps/user/facets-and-filters
https://learn.microsoft.com/en-us/power-apps/user/quick-find
https://learn.microsoft.com/en-us/power-apps/user/advanced-find
- [ ] Caixa de busca global no topo de todas as páginas
- [ ] Até três buscas recentes e sete registros recentes
- [ ] Sugestões a partir de três letras, tolerando um erro
- [ ] Página de resultados por relevância, com aba por tabela
- [ ] Aba principal: 20 melhores resultados agrupados por tabela
- [ ] Destaque do trecho encontrado
- [ ] Facetas por tabela: até quatro colunas, configuráveis pelo usuário
- [ ] Busca rápida em várias tabelas: até 10, em grupos
- [ ] Busca avançada: escolher tabela e abrir o editor de filtros
- [ ] Busca avançada clássica (obsoleta): critérios, colunas, ordem, salvar exibição

## Model-driven: Excel, modelos e relatórios

https://learn.microsoft.com/en-us/power-apps/user/export-data-excel
https://learn.microsoft.com/en-us/power-apps/user/export-to-excel-online
https://learn.microsoft.com/en-us/power-apps/user/export-excel-static-worksheet
https://learn.microsoft.com/en-us/power-apps/user/export-excel-dynamic-worksheet
https://learn.microsoft.com/en-us/power-apps/user/export-excel-pivottable
https://learn.microsoft.com/en-us/power-apps/user/import-data
https://learn.microsoft.com/en-us/power-apps/maker/model-driven-apps/templates-overview
https://learn.microsoft.com/en-us/power-apps/user/work-with-reports
https://learn.microsoft.com/en-us/power-apps/user/create-report-with-wizard
- [x] Exportar para Excel: exibição atual
- [~] Planilha estática: todas as páginas, até 100.000 linhas — exporta a exibição toda; limite sem teste
- [ ] Planilha estática só da página atual
- 2ª fase Planilha dinâmica: atualiza a partir do app, até 100.000 linhas (conexão com o app)
- 2ª fase Tabela dinâmica ligada ao app (conexão com o app)
- 2ª fase Abrir no Excel Online, editar e devolver (Excel Online)
- [ ] Baixar modelo Excel com exibição e colunas escolhidas
- [~] Importar de Excel, CSV ou XML: até 8 MB por arquivo e 32 MB em .zip — pelo app Dados: CSV, XLSX e JSON
- [ ] Importar: permitir duplicados ou não
- [~] Importar CSV: separador de campo e delimitador de texto — existe, sem teste próprio
- [ ] Importar: chave alternativa para atualizar
- [~] Revisar mapeamento de colunas: obrigatórias, opcionais e sem par — pelo app Dados
- [ ] Acompanhar andamento da importação
- [ ] Modelos de documento Excel e Word
- [ ] Relatório: rodar com filtro
- [ ] Assistente de relatório: tabela, filtros, agrupamento, colunas e gráfico
- 2ª fase Compartilhar relatório (outros usuários)

## Model-driven: e-mail

https://learn.microsoft.com/en-us/power-apps/user/view-create-email
https://learn.microsoft.com/en-us/power-apps/user/view-compose-email
https://learn.microsoft.com/en-us/power-apps/user/email-template-create
https://learn.microsoft.com/en-us/power-apps/user/insert-email-template
https://learn.microsoft.com/en-us/power-apps/user/email-signature
https://learn.microsoft.com/en-us/power-apps/user/attach-email
- [ ] Escrever e-mail em janela ou página, com texto rico
- [ ] Até cinco e-mails abertos em janelas, que podem ser minimizadas
- 2ª fase Enviar e responder (servidor de e-mail)
- [ ] Modelos: nome, pessoal ou da organização, categoria, idioma e texto dinâmico
- [ ] Inserir modelo no e-mail
- [ ] Assinatura com texto fixo ou dinâmico
- [ ] Anexos: vários; 5 MB cada por padrão

## Model-driven: preferências e atalhos do usuário

https://learn.microsoft.com/en-us/power-apps/user/set-personal-options
https://learn.microsoft.com/en-us/power-apps/user/appearance-settings
https://learn.microsoft.com/en-us/power-apps/user/modern-fluent-design
https://learn.microsoft.com/en-us/power-apps/user/notifications
https://learn.microsoft.com/en-us/power-apps/user/keyboard-shortcuts
https://learn.microsoft.com/en-us/power-apps/user/about-dialog
- [ ] Página inicial: painel e aba padrão
- [ ] Linhas por página: 25 a 250
- [ ] Modo da busca avançada: simples ou detalhado
- [ ] Fuso horário e moeda
- [ ] Alto contraste
- [ ] Código do país no telefone
- [ ] Calendário padrão e horário de trabalho
- [ ] Formatos de número, moeda, hora e data
- [ ] Idioma da interface e da ajuda
- [ ] Modelos e assinaturas de e-mail nas preferências
- 2ª fase Filtros de sincronização com Outlook (Exchange)
- 2ª fase Rastreamento automático de e-mails (Exchange)
- 2ª fase Envio de relatório de erro: perguntar, sempre ou nunca (Microsoft)
- [ ] Densidade: confortável, intermediária ou compacta (prévia)
- [ ] Visual novo: barra flutuante, sombras e campos Fluent
- [ ] Central de notificações: sino com contagem, dispensar uma ou todas
- [ ] Aviso temporário: ligar, desligar e tempo em segundos
- [ ] Diálogo Sobre: versão e canal
- [~] Atalho Ctrl+S salvar; Esc fechar — sem teste
- [ ] Atalho Ctrl+F6 e Ctrl+Shift+F6: regiões da página
- [ ] Atalhos da pesquisa relacionada: seta para baixo recentes, Enter abrir, setas detalhar
- [ ] Atalhos da grade editável: setas, Enter, espaço, F4 ou Alt+seta, Esc, Page Up e Page Down
- [ ] Atalhos do painel interativo: Enter, Tab, setas, Delete remove filtro
- [ ] Atalhos do editor: Ctrl+B, Ctrl+I, Ctrl+U, Ctrl+Z, Shift+Ctrl+Z, Alt+0 ajuda

## Model-driven: tema, ajuda, idiomas e colaboração

https://learn.microsoft.com/en-us/power-apps/maker/model-driven-apps/modern-theme-overrides
https://learn.microsoft.com/en-us/power-apps/maker/model-driven-apps/create-themes-organization-branding
https://learn.microsoft.com/en-us/power-apps/maker/model-driven-apps/change-custom-entity-icons
https://learn.microsoft.com/en-us/power-apps/maker/model-driven-apps/translate-localizable-text
https://learn.microsoft.com/en-us/power-apps/maker/model-driven-apps/use-customizable-help
https://learn.microsoft.com/en-us/power-apps/maker/model-driven-apps/share-model-driven-app
https://learn.microsoft.com/en-us/power-apps/maker/model-driven-apps/run-model-driven-app
https://learn.microsoft.com/en-us/power-apps/maker/model-driven-apps/delete-model-driven-app
https://learn.microsoft.com/en-us/power-apps/maker/model-driven-apps/comments
https://learn.microsoft.com/en-us/power-apps/maker/model-driven-apps/copresence
https://learn.microsoft.com/en-us/power-apps/maker/model-driven-apps/coauthoring
https://learn.microsoft.com/en-us/power-apps/maker/monitor-modelapps
https://learn.microsoft.com/en-us/power-apps/maker/model-driven-apps/monitor-form-checker
- [ ] Tema moderno em XML: cor-base, fonte, vibração e torção de −100 a 100
- [ ] Trocar cores isoladas da paleta
- [ ] Logotipo e dica do logotipo
- [ ] Cores próprias do cabeçalho do app
- [ ] Tema clássico: clonar, mudar cores, pré-visualizar e publicar
- [ ] Ícone próprio por tabela
- [ ] Traduzir textos: exportar, preencher e importar
- [ ] Ajuda própria global ou por tabela
- 2ª fase Compartilhar app por papel e enviar link (diretório de usuários)
- 2ª fase Abrir app por link (app hospedado)
- [x] Excluir app
- [ ] Comentários em páginas e navegação
- 2ª fase Ver quem edita e edição simultânea (vários usuários)
- [ ] Monitor do app: eventos de formulário, visibilidade e menus relacionados

## Model-driven: IA, integrações e offline

https://learn.microsoft.com/en-us/power-apps/user/find-data-with-ai
https://learn.microsoft.com/en-us/power-apps/user/visualize-data-in-copilot
https://learn.microsoft.com/en-us/power-apps/user/record-summaries
https://learn.microsoft.com/en-us/power-apps/user/form-filling-assistance
https://learn.microsoft.com/en-us/power-apps/user/use-copilot-model-driven-apps
https://learn.microsoft.com/en-us/power-apps/user/use-timeline-highlights-powered-by-generative-ai
https://learn.microsoft.com/en-us/power-apps/user/supervise-agents-with-agent-feed
https://learn.microsoft.com/en-us/power-apps/user/use-flows
https://learn.microsoft.com/en-us/power-apps/user/collaborate-using-sharepoint
https://learn.microsoft.com/en-us/power-apps/user/onenote
https://learn.microsoft.com/en-us/power-apps/mobile/mobile-offline-overview
https://learn.microsoft.com/en-us/power-apps/mobile/setup-mobile-offline
https://learn.microsoft.com/en-us/power-apps/mobile/work-in-offline-mode
https://learn.microsoft.com/en-us/power-apps/mobile/resolve-sync-conflicts
- [ ] Filtrar a grade em linguagem comum
- [ ] Visualizar: gera gráfico da exibição, com troca de tipo e colunas e opção de salvar
- [ ] Resumo do registro no formulário ou na grade, com copiar e refazer
- [ ] Sugestão de preenchimento: aceitar uma ou todas, colar texto ou ler arquivo
- [ ] Chat do Copilot: perguntas prontas e `/` para escolher registro
- [ ] Destaques da linha do tempo
- [ ] Tarefas de agentes para revisar
- [ ] Rodar fluxo sobre linhas selecionadas
- 2ª fase Documentos no SharePoint ligados ao registro (SharePoint)
- 2ª fase Bloco do OneNote ligado ao registro (OneNote)
- 2ª fase Offline no celular: chave Pode ser usado offline e perfil de tabelas com filtros (Dataverse)
- 2ª fase Perfil offline padrão ou restrito a pessoas (Dataverse)
- 2ª fase Erros de sincronização: tabela com hora, mensagem, tipo, registro e ação (Dataverse)
<!--/inventario-->

## Autoavaliação
Último teste: 109/109 comandos, 5/5 partes, 303,9 s numa rodada só (24/12/2026).

**Nota: 4/10** pela régua da paridade. O caminho principal funciona: montar telas, escrever fórmulas, ler e gravar no app Dados e rodar. Falta mais da metade das funções.

Pior que o original:
- Sem componentes próprios, contêineres responsivos completos, tema por controle e mídia além de imagem.
- Aplicativo orientado a modelo sem fluxo de processo de negócio, painéis interativos e páginas próprias.
- Controles inseridos em sequência nascem quase um sobre o outro; é preciso arrastar.
- Pedir e explicar fórmula depende da IA local, que erra mais que a da nuvem.

Diferença proposital: número e data viram texto no formato brasileiro.

Bugs conhecidos: nenhum aberto entre os que os testes cobrem.

Corrigidos nesta validação: gráfico que não aparecia; `ThisItem` no "ao selecionar" da própria galeria; `true` virando "Verdadeiro" no texto; busca do modelo que perdia letras; rótulo cortado na coluna mais alta.
