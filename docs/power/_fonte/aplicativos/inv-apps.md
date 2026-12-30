# Inventário de funções — Microsoft Power Apps (canvas + model-driven)

Áreas que não abriram ou não foram confirmadas:

- Modelos clássicos de tela (calendário, pessoas, reunião e outros): páginas próprias dão erro 404; só o e-mail é citado, sem detalhe.
- Temas clássicos da tela: página própria dá erro 404; só a chave para mantê-los foi confirmada.
- Verificador do app: só a parte de acessibilidade está detalhada; as categorias de fórmulas, desempenho e fontes de dados não foram abertas.
- Verificador de solução: página não abriu.
- Lista completa das chaves Novo, Prévia, Experimental e Aposentado: não encontrada em página aberta.
- Lista completa de tipos de gráfico do model-driven: a página cita só alguns como exemplo.
- Conectores: há centenas; aqui estão os tipos, não a lista um a um.
- Algumas páginas longas foram lidas por trechos; um detalhe pequeno pode ter ficado de fora.

## Power Fx: operadores e identificadores
https://learn.microsoft.com/en-us/power-platform/power-fx/reference/operators
https://learn.microsoft.com/en-us/power-platform/power-fx/global

- Identificador entre aspas simples: nomes com espaço ou caractere especial (`'Account Name'`); aspas simples internas são dobradas
- Texto entre aspas duplas: aspas internas dobradas (`""`)
- Interpolação de texto: `$"Olá {Nome}"`; chaves literais dobradas `{{ }}`; aceita aninhamento
- Texto com várias linhas: quebras de linha dentro da string são mantidas, também na interpolação
- Operador `.`: acessa propriedade, campo, enum ou sinal (`!` aceito por compatibilidade)
- Separador decimal: varia com o idioma do autor (ponto ou vírgula)
- Parênteses: precedência e agrupamento
- Operador `+`: soma
- Operador `-`: subtração e sinal
- Operador `*`: multiplicação
- Operador `/`: divisão
- Operador `^`: potência, igual a Power
- Operador `%`: percentual (multiplica por 1/100)
- Operador `=`: igual
- Operador `<>`: diferente
- Operadores `>` e `>=`: maior, maior ou igual
- Operadores `<` e `<=`: menor, menor ou igual
- Operador `&`: junta textos
- Operador `&&` ou `And`: E lógico
- Operador `||` ou `Or`: OU lógico
- Operador `!` ou `Not`: negação
- Operador `in`: pertence a tabela/coleção, ou trecho de texto sem diferenciar maiúsculas
- Operador `exactin`: igual ao `in`, mas diferencia maiúsculas
- Desambiguação `Tabela[@Campo]`: pega o campo de um escopo de registro externo
- Desambiguação `[@Nome]`: pega o valor global quando há campo homônimo
- Validação de tipo `Fonte@{...}`: confere o registro contra a fonte de dados
- Separador de lista: `,` ou `;` quando o decimal é vírgula
- Encadeamento de ações: `;` ou `;;` quando o decimal é vírgula
- Operador `As`: dá nome ao registro atual em galerias e funções de escopo (necessário em aninhamentos)
- Operador `ThisItem`: registro atual de galeria ou formulário
- Operador `ThisRecord`: registro atual em ForAll, Filter, With, Sum e afins (opcional para campos)
- Operador `Self`: propriedades do próprio controle
- Operador `Parent`: propriedades do contêiner; `Parent.Parent` não é aceito
- Registro literal: `{ Campo: valor }`
- Tabela de uma coluna: `[a, b, c]` gera coluna `Value`
- Nome de exibição e nome lógico: o editor sugere o nome de exibição; o lógico também é aceito se digitado
- Nomes repetidos: o nome lógico aparece entre parênteses para diferenciar
- Fórmula independente de idioma: o app é salvo neutro e os separadores mudam conforme quem edita
- Nomes de funções, propriedades e enums: sempre em inglês, em qualquer idioma do Studio

## Power Fx: tipos de dados, tabelas e valores dinâmicos
https://learn.microsoft.com/en-us/power-platform/power-fx/data-types
https://learn.microsoft.com/en-us/power-platform/power-fx/tables
https://learn.microsoft.com/en-us/power-platform/power-fx/untyped-object
https://learn.microsoft.com/en-us/power-platform/power-fx/working-with-json

- Tipo Boolean: verdadeiro/falso, com terceiro estado blank
- Tipo Choice: rótulo traduzível apoiado em número; compara-se pelo enum, não pelo rótulo
- Tipo Yes/No: rótulo traduzível apoiado em booleano
- Tipo Color: cor com canal alfa
- Tipo Currency: número de ponto flutuante com formato de moeda
- Tipo Date: data sem hora, no fuso do usuário
- Tipo DateTime: data e hora, no fuso do usuário
- Tipo Time: hora sem data
- Tipo Number (Float): dupla precisão IEEE 754, ±1,79769×10^308, 15 casas; é o único número em canvas hoje
- Inteiros exatos: até ±9.007.199.254.740.991 (2^53−1); inteiros de 64 bits devem ir como texto
- Tipo Decimal: base 10, até 28 dígitos; ainda não disponível em canvas
- Tipo GUID: identificador único
- Tipo Hyperlink: texto com link
- Tipo Image: URI de .jpeg, .png, .svg, .gif etc.; aceita recurso do app, web e `data:` base64
- Tipo Media: URI de áudio ou vídeo
- Tipo Record: registro composto, com aninhamento
- Tipo Record reference: referência a registro de busca polimórfica
- Tipo Table: conjunto de registros com os mesmos campos; campo ausente vira blank
- Tipo Text: texto Unicode sem limite pré-definido
- Tipo Void: retorno de função de comportamento sem valor
- Tipo Dynamic (antes UntypedObject): valor de tipo só conhecido em execução
- Valor blank: qualquer tipo aceita; equivale a null do banco
- URI interno de mídia: `appres://blobmanager/...` para recurso do app ou foto capturada
- Data local do usuário x independente de fuso: a primeira é convertida, a segunda aparece igual para todos
- Data como número: `Value(data)` dá milissegundos desde 1/1/1970 UTC
- Conversão de hora Unix: multiplicar ou dividir por 1.000
- Conversão automática de tipos: texto, número e booleano são convertidos quando o contexto permite
- Dynamic, acesso por ponto: campo inexistente devolve blank; sem sugestões no editor
- Dynamic, campo com nome inválido: usar aspas simples
- Dynamic, conversão explícita: Boolean, Value, Text, DateValue, TimeValue, DateTimeValue, GUID, ColorValue, Table
- Dynamic, vetor: `Index` pega um item; `Table` gera coluna `Value`; `ForAll` cria tabela tipada

## Power Fx: funções de tabela e registro
https://learn.microsoft.com/en-us/power-platform/power-fx/formula-reference-canvas-apps
https://learn.microsoft.com/en-us/power-platform/power-fx/reference/function-filter-lookup
https://learn.microsoft.com/en-us/power-platform/power-fx/reference/function-table-shaping
https://learn.microsoft.com/en-us/power-platform/power-fx/reference/function-sort
https://learn.microsoft.com/en-us/power-platform/power-fx/reference/function-groupby
https://learn.microsoft.com/en-us/power-platform/power-fx/reference/function-summarize

- Filter: registros que atendem a uma ou mais condições (todas combinadas)
- LookUp: primeiro registro que atende; 3º argumento opcional reduz a um valor
- Search: busca um texto em qualquer parte de uma ou mais colunas de texto; texto vazio devolve tudo
- AddColumns: acrescenta colunas calculadas a tabela ou registro
- DropColumns: retira colunas
- RenameColumns: renomeia colunas (pares antigo/novo)
- ShowColumns: mantém só as colunas pedidas
- Sort: ordena por fórmula; SortOrder.Ascending (padrão) ou Descending
- SortByColumns: ordena por uma ou várias colunas, cada qual com sua ordem
- Distinct: valores únicos de uma fórmula, em tabela de uma coluna; não delega
- First: primeiro registro; não delega
- FirstN: primeiros N registros (padrão 1)
- Last: último registro; não delega
- LastN: últimos N registros (padrão 1)
- Index: registro pela posição, começando em 1; erro fora do intervalo
- GroupBy: agrupa por colunas e guarda os demais dados em uma coluna-tabela
- Ungroup: desfaz o agrupamento
- Summarize: agrupa e calcula agregados em uma chamada, usando `ThisGroup` e `As nome`; pode delegar
- ForAll: avalia fórmula ou ação para cada registro; não aceita UpdateContext, Clear nem ClearCollect; não delega
- With: avalia fórmula com valores nomeados locais em um registro
- Sequence: tabela de números (0 a 50.000 linhas), com início e passo opcionais (padrão 1); passo pode ser negativo
- Shuffle: embaralha a ordem dos registros
- Table: cria tabela a partir de registros/tabelas, unindo colunas; também converte Dynamic
- Count: conta registros com número em tabela de uma coluna
- CountA: conta não blank (texto vazio entra na conta)
- CountIf: conta registros que atendem a condições
- CountRows: conta registros; com filtro no Dataverse, limite de delegação de 50 mil

## Power Fx: gravação em dados e coleções
https://learn.microsoft.com/en-us/power-platform/power-fx/reference/function-clear-collect-clearcollect
https://learn.microsoft.com/en-us/power-platform/power-fx/reference/function-patch
https://learn.microsoft.com/en-us/power-platform/power-fx/reference/function-update-updateif
https://learn.microsoft.com/en-us/power-platform/power-fx/reference/function-remove-removeif
https://learn.microsoft.com/en-us/power-platform/power-fx/reference/function-datasourceinfo
https://learn.microsoft.com/en-us/power-platform/power-fx/reference/function-validate

- Collect: acrescenta valor, registro ou tabela a uma fonte; cria a coleção se não existir e novas colunas se preciso
- Clear: apaga todos os registros de uma coleção
- ClearCollect: apaga e depois acrescenta em uma chamada
- Patch para alterar: muda só os campos informados do registro base
- Patch para criar: usa Defaults(fonte) como base
- Patch em lote: recebe tabela de bases e tabela de mudanças
- Patch sem fonte: funde registros em memória
- Retorno do Patch: registro gravado, incluindo valores gerados pela fonte
- Update: troca o registro inteiro; campos ausentes ficam blank; RemoveFlags.All alcança todas as cópias
- UpdateIf: altera campos dos registros que atendem a cada condição
- Remove: apaga registro(s) ou tabela de registros; RemoveFlags.All apaga cópias repetidas
- RemoveIf: apaga registros que atendem às condições
- Refresh: relê a fonte de dados
- Revert: relê a fonte ou um registro e limpa seus erros
- Defaults: registro com os valores padrão da fonte (vazio se ela não informa)
- Choices: valores possíveis de coluna de escolha/busca; filtro opcional por início de texto; não delega
- Validate por coluna: confere um valor e devolve mensagem ou blank
- Validate por registro: confere as mudanças de um registro inteiro
- DataSourceInfo de coluna: DisplayName, MaxLength, MaxValue, MinValue, Required
- DataSourceInfo de tabela: AllowedValues, CreatePermission, DeletePermission, EditPermission, ReadPermission
- RecordInfo: permissão de ler, editar ou apagar um registro do Dataverse {rede: permissões por usuário no servidor}
- Relate: liga dois registros em relação 1:N ou N:N
- Unrelate: desfaz a ligação, sem apagar registros
- Dataverse.Unmask: pede o valor sem máscara de coluna protegida, em um registro {rede: segurança do Dataverse}
- AsType: trata referência de registro como tabela específica
- IsType: testa a que tabela a referência pertence
- Errors: tabela com Record, Column, Message e Error das últimas gravações

## Power Fx: texto
https://learn.microsoft.com/en-us/power-platform/power-fx/reference/function-text
https://learn.microsoft.com/en-us/power-platform/power-fx/reference/function-ismatch
https://learn.microsoft.com/en-us/power-platform/power-fx/regular-expressions
https://learn.microsoft.com/en-us/power-platform/power-fx/reference/function-concatenate
https://learn.microsoft.com/en-us/power-platform/power-fx/reference/function-encode-decode
https://learn.microsoft.com/en-us/power-platform/power-fx/reference/function-char

- Text com formato predefinido: DateTimeFormat LongDate, LongDateTime, LongDateTime24, LongTime, LongTime24, ShortDate, ShortDateTime, ShortDateTime24, ShortTime, ShortTime24, UTC
- Text com formato numérico: marcadores `0`, `#`, ponto e vírgula de milhar, mais símbolos literais (moeda, parênteses etc.)
- Text com formato de data: m, mm, mmm, mmmm, d, dd, ddd, dddd, yy, yyyy, h, hh, m, mm, s, ss, f, AM/PM, a/p
- Text com idioma: etiqueta de idioma do formato e do resultado (`[$-pt-BR]` no formato e 3º argumento)
- Text de qualquer tipo: converte para texto com formato padrão
- Concat: junta uma fórmula aplicada a cada registro, com separador opcional
- Concatenate: junta textos soltos ou colunas
- Find: posição de um texto dentro de outro (começa em 1); blank se não achar; diferencia maiúsculas
- HashTags: extrai as marcas `#...` de um texto
- Left: caracteres do início
- Mid: caracteres do meio, a partir de uma posição; sem quantidade vai até o fim
- Right: caracteres do fim
- Len: tamanho do texto; blank dá 0
- Lower: tudo em minúsculas
- Upper: tudo em maiúsculas
- Proper: primeira letra de cada palavra em maiúscula
- Replace: troca trecho por posição e quantidade
- Substitute: troca trecho por conteúdo; ocorrência específica opcional
- Split: quebra texto em tabela; separador vazio divide por caractere
- StartsWith: testa o início; não diferencia maiúsculas em coleções, Dataverse, SharePoint e SQL Server; texto vazio dá verdadeiro
- EndsWith: testa o fim, com a mesma regra do StartsWith
- Trim: tira espaços das pontas e repetidos no meio
- TrimEnds: tira espaços só das pontas
- Char: caractere pelo código ASCII
- UniChar: caractere pelo código Unicode
- EncodeUrl: codifica para URL
- EncodeHTML: escapa caracteres para HTML
- PlainText: retira marcas HTML/XML e converte entidades comuns
- GUID: gera novo GUID v4 ou converte texto (com ou sem hífens)
- Language: etiqueta BCP-47 do usuário, como `pt-BR`
- IsMatch: testa texto contra padrão; por padrão exige o texto inteiro (Complete)
- Match: primeira ocorrência, com FullMatch, StartMatch e subgrupos nomeados
- MatchAll: tabela com todas as ocorrências
- Padrões prontos (enum Match): Any, Comma, Digit, Email, Hyphen, LeftParen, Letter, MultipleDigits, MultipleLetters, MultipleNonSpaces, MultipleSpaces, NonSpace, OptionalDigits, OptionalLetters, OptionalNonSpaces, OptionalSpaces, Period, RightParen, Space, Tab
- Opções de busca (MatchOptions): BeginsWith, Complete, Contains, EndsWith, IgnoreCase, Multiline, NumberedSubMatches (DotAll e FreeSpacing não valem em Power Apps)
- Regex, âncoras: `^`, `$`, `\b`, `\B`, lookahead `(?=)` `(?!)` e lookbehind `(?<=)` `(?<!)`
- Regex, classes: `.`, `[abc]`, `[^a]`, `\w`, `\d`, `\s`, negações e `\p{..}`
- Regex, quantificadores: `?`, `*`, `+`, `{n}`, `{n,}`, `{n,m}` e versões preguiçosas
- Regex, grupos: `(...)`, alternância, `(?<nome>...)` com `\k<nome>`, `(?:...)`, comentário `(?#...)`, opções `(?im)`

## Power Fx: números e trigonometria
https://learn.microsoft.com/en-us/power-platform/power-fx/reference/function-numericals
https://learn.microsoft.com/en-us/power-platform/power-fx/reference/function-round
https://learn.microsoft.com/en-us/power-platform/power-fx/reference/function-aggregates
https://learn.microsoft.com/en-us/power-platform/power-fx/reference/function-trig
https://learn.microsoft.com/en-us/power-platform/power-fx/reference/function-value
https://learn.microsoft.com/en-us/power-platform/power-fx/reference/function-hexdec

- Abs: valor absoluto
- Exp: e elevado ao número
- Ln: logaritmo natural
- Log: logaritmo em qualquer base (padrão 10)
- Power: potência
- Sqrt: raiz quadrada; negativo dá blank
- Mod: resto da divisão
- Round: arredonda ao mais próximo; casas negativas arredondam à esquerda da vírgula
- RoundDown: arredonda em direção a zero
- RoundUp: arredonda para longe de zero
- Int: inteiro abaixo (−4,3 vira −5)
- Trunc: corta a parte decimal (−4,3 vira −4)
- Rand: aleatório de 0 a menor que 1; só muda quando a fórmula é reavaliada
- RandBetween: inteiro aleatório entre dois limites, inclusive
- Sum: soma de argumentos ou de fórmula sobre tabela
- Average: média
- Max: maior valor
- Min: menor valor
- StdevP: desvio padrão da população; não delega
- VarP: variância da população; não delega
- Pi: número π
- Sin: seno em radianos
- Cos: cosseno em radianos
- Tan: tangente em radianos
- Cot: cotangente em radianos
- Asin: arco seno
- Acos: arco cosseno
- Atan: arco tangente
- Atan2: ângulo a partir de (x, y)
- Acot: arco cotangente
- Degrees: radianos para graus
- Radians: graus para radianos
- Value: texto para número, com idioma opcional; aceita moeda local, `%` e notação científica
- Float: texto para Float (listada para canvas; a página da função avisa que o suporte ainda está por vir)
- Boolean: texto, número ou Dynamic para booleano
- IsNumeric: testa se é número
- Dec2Hex: número para hexadecimal de 40 bits, com largura opcional
- Hex2Dec: hexadecimal para número, com complemento de dois
- Aplicação em tabela: várias funções de número e texto aceitam tabela de uma coluna e devolvem coluna `Value`

## Power Fx: data e hora
https://learn.microsoft.com/en-us/power-platform/power-fx/reference/function-date-time
https://learn.microsoft.com/en-us/power-platform/power-fx/reference/function-dateadd-datediff
https://learn.microsoft.com/en-us/power-platform/power-fx/reference/function-datevalue-timevalue
https://learn.microsoft.com/en-us/power-platform/power-fx/reference/function-datetime-parts
https://learn.microsoft.com/en-us/power-platform/power-fx/reference/function-edate-eomonth
https://learn.microsoft.com/en-us/power-platform/power-fx/reference/function-weeknum
https://learn.microsoft.com/en-us/power-platform/power-fx/reference/function-clock-calendar

- Now: data e hora atuais no fuso do usuário
- Today: data atual
- IsToday: testa se é hoje
- Date: monta data; ano de 0 a 1899 soma 1900; mês e dia excedentes transbordam
- Time: monta hora, com milissegundos opcionais
- DateTime: monta data e hora
- DateAdd: soma ou subtrai unidades (TimeUnit Milliseconds, Seconds, Minutes, Hours, Days padrão, Months, Quarters, Years)
- DateDiff: diferença nas mesmas unidades
- TimeZoneOffset: minutos entre UTC e a hora local
- EDate: soma meses mantendo o dia (ajusta ao fim do mês)
- EOMonth: último dia do mês após somar meses
- DateValue: texto para data, com idioma opcional
- TimeValue: texto para hora
- DateTimeValue: texto para data e hora
- Day: dia, 1 a 31
- Month: mês, 1 a 12
- Year: ano
- Hour: hora, 0 a 23
- Minute: minuto, 0 a 59
- Second: segundo, 0 a 59
- Weekday: dia da semana; início configurável com StartOfWeek (Sunday a Saturday, MondayZero)
- WeekNum: semana do ano, 1 a 54, com início configurável
- ISOWeekNum: semana ISO 8601, sempre a partir de segunda
- Calendar.MonthsLong / MonthsShort: nomes dos meses no idioma local
- Calendar.WeekdaysLong / WeekdaysShort: nomes dos dias da semana
- Clock.AmPm / AmPmShort: marcas AM/PM do idioma (vazio em relógio de 24 h)
- Clock.IsClock24: diz se o local usa 24 horas

## Power Fx: lógica, blank e erros
https://learn.microsoft.com/en-us/power-platform/power-fx/reference/function-if
https://learn.microsoft.com/en-us/power-platform/power-fx/reference/function-logicals
https://learn.microsoft.com/en-us/power-platform/power-fx/reference/function-isblank-isempty
https://learn.microsoft.com/en-us/power-platform/power-fx/reference/function-iferror
https://learn.microsoft.com/en-us/power-platform/power-fx/reference/function-errors
https://learn.microsoft.com/en-us/power-platform/power-fx/error-handling

- If: condição com senão; aceita vários pares condição/resultado; sem senão devolve blank
- Switch: compara um valor com várias opções, com padrão
- And: todas verdadeiras
- Or: ao menos uma verdadeira
- Not: inverte
- Blank: devolve blank
- Coalesce: primeiro valor que não é blank nem texto vazio
- IsBlank: testa blank ou texto vazio
- IsEmpty: testa tabela sem registros
- IfError: troca erro por valor ou ação e interrompe a cadeia; aceita vários pares e resultado padrão
- IsError: testa erro
- IsBlankOrError: testa blank ou erro
- Error: cria erro próprio ou repassa FirstError/AllErrors
- FirstError e AllErrors: dados do erro com Kind, Message, Source, Observed e Details (HttpStatusCode, HttpResponse)
- ErrorKind de dados: Conflict, ConstraintViolation, CreatePermission, DeletePermission, EditPermission, GeneratedValue, MissingRequired, None, NotFound, ReadOnlyValue, Sync, Unknown, Validation
- Propagação de erros: o erro atravessa as fórmulas dependentes, como no Excel
- Faixa de erro padrão: erro não tratado aparece ao usuário no topo; o mesmo aviso não se repete em seguida
- Divisão por zero: gera erro e o controle mostra blank
- Gerenciamento de erros por fórmula: ligado por padrão em apps novos; chave em Settings > Updates > Retired

## Power Fx: telas, controles, avisos e ambiente do app
https://learn.microsoft.com/en-us/power-platform/power-fx/reference/function-navigate
https://learn.microsoft.com/en-us/power-platform/power-fx/reference/function-param
https://learn.microsoft.com/en-us/power-platform/power-fx/reference/function-showerror
https://learn.microsoft.com/en-us/power-platform/power-fx/reference/function-confirm
https://learn.microsoft.com/en-us/power-platform/power-fx/reference/function-form
https://learn.microsoft.com/en-us/power-platform/power-fx/reference/function-print
https://learn.microsoft.com/en-us/power-platform/power-fx/reference/function-pdf
https://learn.microsoft.com/en-us/power-platform/power-fx/reference/object-host

- Navigate: troca de tela, com transição e variáveis de contexto opcionais
- Back: volta à tela anterior, com a transição inversa por padrão
- Transições de tela: None (padrão), Fade, Cover, CoverRight, UnCover, UnCoverRight
- Launch: abre página ou outro app, com parâmetros por pares ou registro
- Destino do Launch: LaunchTarget New, Replace, Self ou nome próprio de aba
- Param: lê parâmetro passado na abertura, sempre como texto; blank se ausente
- Exit: fecha o app; argumento opcional também sai da conta
- Notify: faixa no topo; tipos Information, Success, Warning, Error; até 500 caracteres; some em 10 s (0 = fica)
- Confirm: caixa de confirmação com ConfirmButton, CancelButton, Title e Subtitle; devolve verdadeiro/falso
- Copy: copia texto para a área de transferência
- Download: baixa arquivo de um endereço
- Print: abre a impressão do navegador com a tela atual; não funciona no celular nem imprime várias páginas
- PDF: gera PDF de tela, galeria ou contêiner com Size, DPI (padrão 96), Margin, Orientation e ExpandContainers (experimental)
- Reset: volta o controle de entrada ao padrão
- Select: dispara o OnSelect de outro controle; aceita linha e controle filho de galeria; só na mesma tela
- SetFocus: põe o foco em Button, Icon, Image, Label ou TextInput da mesma tela
- EditForm: formulário em modo Edit
- NewForm: formulário em modo New
- ViewForm: formulário em modo View
- ResetForm: descarta mudanças e dispara OnReset
- SubmitForm: valida, grava e dispara OnSuccess ou OnFailure
- RequestHide: fecha formulário do SharePoint {rede: SharePoint}
- Set: cria ou altera variável global de qualquer tipo
- UpdateContext: cria ou altera variáveis da tela atual
- Concurrent: roda fórmulas em paralelo, sem ordem garantida (mínimo duas)
- Enable: liga um sinal (hoje só Location) {sensor: GPS}
- Disable: desliga o sinal {sensor: GPS}
- Trace: registra mensagem no Monitor e nos testes; gravidade Information, Warning, Error, Critical; registro extra opcional
- Assert: confere condição em Test Studio, com mensagem
- SetProperty: simula entrada em controle, só em Test Studio
- User().Email: e-mail (UPN) do usuário
- User().FullName: nome completo
- User().Image: foto do usuário
- User().EntraObjectId: identificador Entra do usuário {rede: Microsoft Entra}
- Host.BrowserUserAgent: texto do navegador
- Host.OSType: sistema operacional
- Host.SessionID: identificador da sessão
- Host.TenantID: identificador do locatário {rede: locatário Microsoft}
- Host.Version: versão do player; blank no Studio
- Host.OfflineEnabled: diz se o app está com offline ligado
- ShowHostInfo: abre janela com detalhes do tipo de informação pedido, como tabelas disponíveis offline {rede: app móvel com offline}

## Power Fx: JSON, tipos, cores, IA, sinais e armazenamento local
https://learn.microsoft.com/en-us/power-platform/power-fx/reference/function-json
https://learn.microsoft.com/en-us/power-platform/power-fx/reference/function-parsejson
https://learn.microsoft.com/en-us/power-platform/power-fx/reference/function-type
https://learn.microsoft.com/en-us/power-platform/power-fx/reference/function-colors
https://learn.microsoft.com/en-us/power-platform/power-fx/reference/function-ai
https://learn.microsoft.com/en-us/power-platform/power-fx/reference/signals
https://learn.microsoft.com/en-us/power-platform/power-fx/reference/function-savedata-loaddata

- JSON: transforma valor, registro ou tabela em texto JSON
- Opções do JSON: Compact (padrão), IndentFour, FlattenValueTables, IncludeBinaryData, IgnoreBinaryData, IgnoreUnsupportedTypes
- ParseJSON: texto JSON para Dynamic
- ParseJSON com tipo: devolve valor tipado; campo extra é ignorado e o ausente vira blank
- ColumnNames: nomes dos campos de um registro Dynamic
- Column: valor de um campo Dynamic pelo nome em texto
- Type: define tipo próprio (em App.Formulas com `:=`, ou dentro de ParseJSON)
- RecordOf: tipo de um registro a partir de tipo de tabela
- Color: enum com 148 nomes CSS listados, incluindo Transparent
- ColorValue: cor por nome CSS, `#rrggbb` ou `#rrggbbaa`
- RGBA: vermelho, verde e azul de 0 a 255, alfa de 0 a 1 (ou %)
- ColorFade: escurece ou clareia, de −1 a 1
- AIClassify: classifica texto em categorias {rede: modelo de IA na nuvem}
- AIExtract: extrai entidades de um texto {rede: modelo de IA na nuvem}
- AIReply: redige resposta a uma mensagem {rede: modelo de IA na nuvem}
- AISentiment: devolve Positive, Neutral ou Negative {rede: modelo de IA na nuvem}
- AISummarize: resume texto {rede: modelo de IA na nuvem}
- AISummarizeRecord: resume um registro do Dataverse {rede: modelo de IA na nuvem}
- AITranslate: traduz texto para um idioma {rede: modelo de IA na nuvem}
- Acceleration.X/Y/Z: aceleração em g {sensor: acelerômetro}
- Compass.Heading: rumo de 0 a 360 {sensor: bússola}
- Location: Latitude, Longitude e Altitude {sensor: GPS}
- Connection.Connected: há rede ou não
- Connection.Metered: conexão tarifada ou não
- Connection.Sync: estado da sincronização (Connected, ConnectedPendingUpsync, ConnectedRefresh, ConnectedError, NotConnected etc.) {rede: sincronização com servidor}
- ReadNFC: lê etiqueta NFC, com Identifier e NDEFRecords {sensor: NFC}
- MdmConfig: lê configuração gerenciada do aparelho {rede: gestão MDM no celular}
- SaveData: grava coleção no aparelho com um nome; 1 MB no navegador e no Teams
- LoadData: recupera coleção gravada; opção para ignorar arquivo inexistente
- ClearData: apaga um nome gravado ou todos os do app

## Studio: barra de comandos, painéis e tela de desenho
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/power-apps-studio
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/add-configure-controls
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/inline-actions

- Barra de comandos contextual: muda conforme o objeto (App, tela, botão, forma, ícone, formulário, galeria, rótulo, texto, data)
- Barra com seleção múltipla: mostra só comandos comuns aos controles escolhidos
- Voltar: fecha a sessão e volta ao hub
- Desfazer: última ação; não vale para inserir ou excluir fonte de dados
- Refazer: repete a ação desfeita
- Recortar, copiar e colar controles
- Menu Inserir na barra e no menu lateral, com categorias e controles populares
- Inserir por clique ou arrastando para a tela
- Adicionar dados: tabela do ambiente, conector ou busca por nome
- Nova tela: lista de layouts e modelos
- Cor de fundo da tela: cores padrão ou aba Personalizada
- Imagem de fundo da tela: envio de arquivo
- Ações do app: Propriedades, Comentários, Verificador, Compartilhar, Visualizar, Salvar, Publicar
- Lista de propriedades: escolhe a propriedade que aparece na barra de fórmulas
- Menu lateral de criação: Árvore, Inserir, Dados, Variáveis, Pesquisa, Temas, Mídia, Power Automate, Ferramentas avançadas, Configurações
- Seletor de telas: troca de tela no rodapé e mostra o caminho da seleção
- Zoom da tela de desenho: aumentar, reduzir e ajustar à janela (Ctrl+0); não altera a proporção do app
- Painel de propriedades, aba Exibição: opções gerais do objeto
- Painel de propriedades, aba Avançado: propriedades por Ação, Dados e Design, em pares nome/valor
- Desbloquear propriedades avançadas: necessário em cartões gerados
- Selecionar controle: na tela ou na árvore, com alças de tamanho
- Mover controle: arrastar pelo centro ou alterar X e Y
- Redimensionar: alças ou Width e Height
- Excluir controle: tecla Delete ou menu da árvore
- Edição ao vivo: o app funciona durante o desenho; Alt faz o clique valer como usuário
- Ação embutida Modelos: em tela vazia, aplica um layout pronto; some depois de haver conteúdo
- Ação embutida Layout de galeria: troca o layout direto na tela
- Ação embutida Layout de formulário: rótulo acima (vertical) ou à esquerda (horizontal)
- Ação embutida Dados e Campos: escolhe fonte e campos de galeria, tabela e formulário
- Reordenar campos arrastando, na ação embutida de tabela
- Ação embutida Copilot: sugere fórmulas e formatação para o controle {rede: IA na nuvem}

## Studio: árvore, variáveis, pesquisa e mídia
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/power-apps-studio
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/search
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/add-configure-controls

- Árvore: hierarquia de telas e controles
- Árvore, aba Componentes: criar e reutilizar componentes
- Objeto App na árvore: propriedades do app
- Executar OnStart: menu `...` do App
- Navegar para StartScreen: menu `...` do App
- Renomear controle ou tela: menu `...` ou F2
- Excluir pelo menu `...`
- Reordenar telas: mover para cima ou para baixo; a primeira abre por padrão
- Painel Variáveis: lista globais, de contexto e coleções, com valor, definição e usos
- Painel Pesquisa: procura em telas, controles, fórmulas, variáveis, coleções, dados, mídia, fluxos e componentes
- Pesquisa por categoria: filtro com uma ou mais; padrão Todas
- Pesquisa, diferenciar maiúsculas
- Pesquisa, palavra inteira
- Pesquisa, expressão regular
- Pesquisa, substituir em todo o app
- Resultado de definição: abre o painel do objeto achado
- Resultado de ocorrência: abre a propriedade na barra de fórmulas
- Painel Mídia: envia imagem, vídeo e áudio; 64 MB por arquivo e 200 MB no total
- Remover mídia do app

## Studio: barra de fórmulas
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/power-apps-studio
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/formula-bar-find-replace
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/pop-out-formula-bar
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/ai-formulas-formulabar

- Sugestões ao digitar: funções, controles, campos e enums
- Ajuda da função: assinatura e destaque do argumento atual
- Realce de sintaxe e sublinhado de erro
- Expandir a barra: arrastar para baixo
- Formatar texto: quebra e recua a fórmula
- Remover formatação: volta a uma linha
- Números de linha: na janela separada
- Localizar na fórmula: Ctrl+F, com maiúsculas, palavra inteira e regex
- Substituir na fórmula: Ctrl+H, um ou todos
- Localizar com texto já selecionado: preenche a busca
- Comentário de código: `//` e `/* */`
- Barra em janela separada: acompanha a seleção do Studio e sincroniza
- Fixar a janela separada: mantém o controle atual ao trocar a seleção
- Indicador Synced: mostra que a janela separada está ligada ao Studio
- Erro na fórmula: mostrado no controle, na barra e no verificador
- Atalhos avançados da barra: Enter aceita e quebra linha; chave nas configurações
- Explicar fórmula ou trecho em linguagem comum: até 5.000 caracteres {rede: IA na nuvem}
- Gerar fórmula por comentário: Tab aceita {rede: IA na nuvem}
- Criar fórmula por pedido em texto (prévia) {rede: IA na nuvem}

## Studio: atalhos de teclado
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/keyboard-shortcuts

- Ctrl+S: salvar
- Ctrl+Shift+S ou Alt+P: salvar como
- Ctrl+Shift+P: salvar e abrir publicação
- F12: baixar o arquivo .msapp
- Alt+I: abrir Inserir
- Ctrl+A: selecionar tudo
- Ctrl+X, Ctrl+C, Ctrl+V: recortar, copiar, colar
- Ctrl+Z e Ctrl+Y: desfazer e refazer
- Ctrl+= ou Ctrl+roda para cima: aumentar zoom
- Ctrl+- ou Ctrl+roda para baixo: reduzir zoom
- Ctrl+0: ajustar à janela
- F5: visualizar; Esc: sair da visualização ou de painel
- Tab: próximo controle
- Shift+F11: foco na barra de ações embutidas
- Ctrl ou Shift ao clicar: seleção múltipla
- Setas: mover o controle
- F2: renomear na árvore; Esc: cancelar
- Ctrl+G: agrupar ou desagrupar
- Ctrl+] e Ctrl+[: trazer para frente, enviar para trás
- Ctrl+Shift+] e Ctrl+Shift+[: frente de tudo, fundo de tudo
- Shift+setas: mudar largura ou altura
- Ctrl+Shift+setas: mudar tamanho aos poucos
- Ctrl+B: alternar níveis de negrito
- Ctrl+I: itálico
- Ctrl+U: sublinhado
- Alt ou Ctrl+Shift segurado: usar o controle sem sair do desenho; durante arraste, ignora encaixes
- Ctrl+F fora da barra: painel Pesquisa; Ctrl+Shift+F dentro da barra
- Ctrl+H fora da barra: substituir no app; Ctrl+Shift+H dentro da barra
- F1: ajuda
- Ctrl+F6 e Ctrl+Shift+F6: região seguinte e anterior da página
- Shift+F10: menu de contexto

## Propriedades comuns dos controles clássicos
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/reference-properties
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/controls/properties-core
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/controls/properties-color-border
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/controls/properties-size-location
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/controls/properties-text
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/controls/properties-visual
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/controls/properties-accessibility

- Default: valor inicial
- Items: fonte dos itens de lista, galeria ou gráfico
- DisplayMode: Edit, View ou Disabled
- Visible: mostrar ou ocultar
- OnSelect: ação ao clicar
- OnChange: ação ao mudar o valor
- Reset: volta ao padrão quando fica verdadeiro
- Text: texto exibido
- Tooltip: dica ao passar o mouse
- DelayOutput: espera meio segundo após digitar
- Value: valor atual do controle
- X e Y: posição em relação ao contêiner
- Width e Height: tamanho
- AutoHeight: altura acompanha o conteúdo (rótulo e texto HTML)
- WidthFit: cartão cresce para ocupar a linha
- PaddingTop, PaddingRight, PaddingBottom, PaddingLeft: respiros internos
- RadiusTopLeft, RadiusTopRight, RadiusBottomLeft, RadiusBottomRight: cantos arredondados
- Fill e Color: fundo e texto
- BorderColor, BorderStyle (Solid, Dashed, Dotted, None) e BorderThickness: borda
- HoverFill, HoverColor, HoverBorderColor: estado com o mouse em cima
- PressedFill, PressedColor, PressedBorderColor: estado pressionado
- DisabledFill, DisabledColor, DisabledBorderColor: estado desativado
- FocusedBorderColor e FocusedBorderThickness: contorno de foco
- SelectionColor e SelectionFill: item selecionado em listas
- Font, Size, FontWeight (Bold, Semibold, Normal, Lighter): fonte
- Italic, Underline, Strikethrough: estilo do texto
- Align (Left, Center, Right, Justify) e VerticalAlign (Top, Middle, Bottom)
- LineHeight: distância entre linhas
- Image e ImagePosition (Fill, Fit, Stretch, Tile, Center)
- AccessibleLabel: nome lido pelo leitor de tela
- Live: aviso de mudança ao leitor de tela (Off, Polite, Assertive)
- AcceptsFocus / TabIndex: participação na navegação por teclado (0 participa, −1 não)
- ContentLanguage: idioma do conteúdo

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

- Rótulo: texto, número, data ou moeda
- Rótulo, Wrap: quebra de linha
- Rótulo, Overflow: barra de rolagem quando o texto não cabe
- Rótulo, Role: papel semântico (como Título 1)
- Entrada de texto: digitação livre
- Entrada de texto, Mode: SingleLine, Multiline, Password
- Entrada de texto, Format: Text ou Number
- Entrada de texto, HintText: dica em cinza
- Entrada de texto, MaxLength: limite de caracteres
- Entrada de texto, Clear: botão X, só em uma linha
- Entrada de texto, EnableSpellCheck: corretor do navegador
- Entrada de texto, VirtualKeyboardMode: teclado de texto ou numérico em tela de toque
- Texto HTML: mostra HtmlText com marcas HTML
- Editor de texto rico: negrito, itálico, sublinhado, cor e realce, tamanho, listas, links, limpar formato
- Editor de texto rico, HtmlText: saída em HTML
- Editor de texto rico, EnableSpellCheck
- Botão: dispara OnSelect
- Botão, AutoDisableOnSelect: trava enquanto a ação roda
- Botão, Pressed: verdadeiro enquanto pressionado
- Caixa de seleção: valor verdadeiro/falso com OnCheck e OnUncheck
- Caixa de seleção, visual: CheckboxSize, CheckboxBackgroundFill, CheckboxBorderColor, CheckmarkFill
- Alternância: liga/desliga com OnCheck e OnUncheck
- Alternância, rótulos: TrueText, FalseText, ShowLabel, TextPosition
- Alternância, cores: TrueFill, FalseFill, TrueHoverFill, FalseHoverFill, HandleFill
- Lista suspensa: Selected, Value e AllowEmptySelection
- Lista suspensa, seta: ChevronFill e ChevronBackground
- Caixa de combinação: escolha única ou múltipla (SelectMultiple) com busca (IsSearchable, SearchFields)
- Caixa de combinação, DefaultSelectedItems, Selected e SelectedItems
- Caixa de combinação, DisplayFields: campos mostrados em cada item
- Caixa de combinação, InputTextPlaceholder e OnNavigate
- Caixa de combinação como seletor de pessoas: nome, foto e segundo texto
- Caixa de listagem: seleção única ou múltipla; Selected, SelectedItems, SelectedItemsText, ItemPaddingLeft
- Botões de opção: Layout vertical ou horizontal, Selected
- Botões de opção, visual: RadioSize, RadioBackgroundFill, RadioBorderColor, RadioSelectionFill
- Controle deslizante: Min, Max, Layout, ShowValue, ReadOnly
- Controle deslizante, visual: HandleSize, HandleFill, HandleHoverFill, HandleActiveFill, RailFill, RailHoverFill, ValueFill, ValueHoverFill
- Avaliação por estrelas: Max, RatingFill, ReadOnly, ShowValue
- Seletor de data: DefaultDate, SelectedDate, Format (ShortDate, LongDate), Language
- Seletor de data, faixa: StartYear e EndYear
- Seletor de data, IsEditable, StartOfWeek e DateTimeZone (Local ou UTC)
- Seletor de data, IconFill, IconBackground e InputTextPlaceholder
- Temporizador: Duration em ms (até 24 h; padrão 60 s), Repeat, Start, AutoStart, AutoPause
- Temporizador, eventos: OnTimerStart e OnTimerEnd; Value traz o tempo decorrido
- Temporizador no Studio: só anda na visualização
- Entrada por caneta: Mode Draw ou Erase; Image traz o desenho
- Entrada por caneta: ShowControls, SelectionThickness, Color e Size do traço
- Ícone: Icon (biblioteca de ícones), Rotation, OnSelect
- Forma: setas e figuras geométricas com cor e clique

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

- Imagem: arquivo do app, endereço HTTPS ou campo de dados
- Imagem, FlipHorizontal e FlipVertical
- Imagem, ImageRotation: nenhuma, 90° horário, 90° anti-horário, 180°
- Imagem, ApplyEXIFOrientation: respeita a orientação da foto
- Imagem, Transparency: de 0 a 1
- Imagem, CalculateOriginalDimensions: libera OriginalHeight e OriginalWidth
- Imagem, AutoDisableOnSelect
- Áudio e vídeo: Media de arquivo, HTTPS ou YouTube (vídeo)
- Áudio e vídeo, Loop, AutoStart, AutoPause, Start, StartTime, ShowControls
- Áudio e vídeo, estado: Paused e Time
- Áudio e vídeo, eventos: OnStart, OnPause, OnEnd
- Vídeo, ClosedCaptionsUrl: legendas WebVTT por HTTPS
- Adicionar imagem: escolhe foto do aparelho; Media traz o resultado
- Adicionar imagem, ChangePictureText, Error e UseMobileCamera
- Anexos: anexar, baixar e excluir arquivos do registro
- Anexos, limites: MaxAttachments e MaxAttachmentSize em MB
- Anexos, eventos: OnAddFile, OnRemoveFile, OnUndoRemoveFile
- Anexos, textos: AddAttachmentText, MaxAttachmentsText, NoAttachmentsText
- Câmera: Photo com até 640 x 480 px {sensor: câmera}
- Câmera, Camera e AvailableDevices: escolhe a câmera {sensor: câmera}
- Câmera, Stream, StreamRate (100 a 3.600.000 ms) e OnStream {sensor: câmera}
- Câmera, Brightness e Contrast {sensor: câmera}
- Microfone: Audio gravado (3gp no Android, AAC no iOS, OGG no navegador) {sensor: microfone}
- Microfone, Mic, OnStart e OnStop {sensor: microfone}
- Visualizador de PDF (experimental): Document, Page, PageCount, CurrentPage
- Visualizador de PDF, Zoom e ActualZoom
- Visualizador de PDF, busca: FindText, FindNext, FindPrevious, CurrentFindText
- Visualizador de PDF, teclas: J e N descem página, K sobe, R gira 90°
- Leitor de código de barras: modos automático, escolher na tela e vários {sensor: câmera}
- Leitor, Barcodes: tabela com Value e Type {sensor: câmera}
- Leitor, BarcodeType, PreferFrontCamera, BeepOnScan, VibrateOnScan {sensor: câmera}
- Leitor, OnScan, OnChange e OnCancel {sensor: câmera}
- Scanner de código de barras (aposentado): Value, Type, FlashlightEnabled {sensor: câmera}
- Scanner web (experimental): Codabar, Code39, Code128, EAN, I2of5, UPC; ShowLiveBarcodeDetection {sensor: câmera}
- Exportar: salva a coleção de Data em arquivo local
- Importar: carrega o arquivo exportado para uma coleção
- Gráfico de colunas: NumberOfSeries, ItemsGap, MinimumBarWidth, MarkerSuffix, SeriesAxisMin, SeriesAxisMax
- Gráfico de linhas: NumberOfSeries, YAxisMin, YAxisMax
- Gráficos de colunas e linhas: GridStyle, Markers, XLabelAngle, YLabelAngle, ItemColorSet
- Gráfico de pizza: ShowLabels, LabelPosition, Explode, ItemBorderColor, ItemBorderThickness, ItemColorSet
- Bloco do Power BI: Workspace, Dashboard, Tile, TileUrl, LoadPowerBIContent, PowerBIInteractions {rede: Power BI}
- Bloco do Power BI, filtro pela URL: um filtro, só `eq`, em texto {rede: Power BI}

## Controles clássicos: contêineres, tabela, cartão e tela
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/controls/control-container
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/controls/control-horizontal-container
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/controls/control-vertical-container
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/controls/control-grid-container
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/controls/control-data-table
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/controls/control-column
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/controls/control-card
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/controls/control-screen

- Contêiner simples: agrupa controles com posição própria; não vale dentro de formulário
- Contêiner simples, restrições: não aceita tabela de dados, PDF nem scanner web
- Contêiner horizontal: posiciona filhos em linha, sem X e Y
- Contêiner vertical: posiciona filhos em coluna
- Contêiner automático, Direction, Gap e Wrap
- Contêiner automático, DropShadow e raio por canto
- Contêiner em grade (prévia): Rows, Columns, Gap, Padding
- Contêiner em grade, filhos: início e fim de linha e coluna
- Contêiner em grade, sombra: None, Light, Medium, Heavy
- Tabela de dados: exibe registros só para leitura, sempre com uma linha selecionada
- Tabela de dados, largura das colunas: usuário ajusta, sem salvar
- Tabela de dados, NoDataText e Selected
- Tabela de dados, cabeçalho: HeadingColor, HeadingFill, HeadingFont, HeadingFontWeight, HeadingSize
- Tabela de dados, linhas: SelectedColor, SelectedFill, HoverColor, HoverFill
- Coluna da tabela: DisplayName, FieldDisplayName, Text, Order, Width, AutoWidth
- Coluna da tabela, IsHyperlink: valor clicável, com OnSelect para navegar
- Cartão: DataField, DisplayName, Required, Default, Update, Valid, Error
- Cartão sem campo: DataField em blank não grava
- Tela: BackgroundImage, Fill, ImagePosition, Orientation, Width, Height, Size
- Tela, OnVisible: ação ao entrar
- Tela, OnHidden: ação ao sair
- Tela, LoadingSpinner e LoadingSpinnerColor: indicador de carga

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

- Mapa: pinos por latitude/longitude, até 5.000 {rede: mapas na nuvem}
- Mapa: pinos por endereço, até 50 {rede: geocodificação}
- Mapa, agrupamento de pinos ao afastar {rede: mapas na nuvem}
- Mapa, estilos: Road, Night, Road shaded relief, Satellite, Satellite road labels, contraste claro/escuro, cinza claro/escuro {rede: mapas na nuvem}
- Mapa, local padrão: latitude, longitude e zoom de 0 a 22 {rede: mapas na nuvem}
- Mapa, local atual: pino na posição informada {sensor: GPS}
- Mapa, controles de zoom, bússola e inclinação {rede: mapas na nuvem}
- Mapa, colunas de rótulo, latitude, longitude, cor e ícone dos pinos {rede: mapas na nuvem}
- Mapa, cartões de informação: nenhum, ao clicar, ao passar; campos escolhidos {rede: mapas na nuvem}
- Mapa, eventos: OnLoad, OnMapClick, OnChange, OnSelect; ClickedLocation {rede: mapas na nuvem}
- Mapa, desenhar formas: polígono, retângulo e círculo, com rótulo e exclusão (prévia) {rede: mapas na nuvem}
- Mapa, importar formas GeoJSON com rótulo e cor; até 500 {rede: mapas na nuvem}
- Mapa, rota entre pontos, com ordem otimizada (prévia) {rede: cálculo de rotas}
- Entrada de endereço: sugestões ao digitar 3 ou mais caracteres {rede: busca de endereços}
- Entrada de endereço, raio de busca por latitude, longitude e metros {rede: busca de endereços}
- Entrada de endereço, SearchResultLimit e dados estruturados do endereço {rede: busca de endereços}
- Objeto 3D: mostra .glb, .obj ou .stl, com giro e zoom
- Objeto 3D, pinos por coordenadas: ItemsLabels, PinsX, PinsY, PinsZ, ShowPins, MaxPins
- Objeto 3D, botão de voltar ao início, AltText e cor de fundo
- Objeto 3D, eventos: OnModelLoad, OnChange, OnSelect
- Ver em realidade mista: põe modelo 3D ou imagem no ambiente {sensor: câmera com ARCore/ARKit}
- Ver em realidade mista, vários modelos por Items e fotos da cena {sensor: câmera com ARCore/ARKit}
- Ver forma em realidade mista: cubo com largura, altura, profundidade e unidade {sensor: câmera com ARCore/ARKit}
- Câmera de medição: distância, área e volume, com Units e BoxDraw {sensor: câmera com ARCore/ARKit}
- Marcação em realidade mista: linhas e setas 3D (prévia) {sensor: câmera com ARCore/ARKit}
- Detecção de marcador físico para alinhar o objeto (prévia) {sensor: câmera com ARCore/ARKit}

## Controles modernos (Fluent 2)
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/controls/modern-controls/overview-modern-controls
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/controls/modern-controls/modern-controls-reference
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/controls/modern-controls/modern-control-updates
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/controls/modern-controls/upgrade-fluent-ui-controls-to-modern

- Ligar controles modernos e temas: Settings > Updates > New
- Atualizar controle para a versão nova: aviso no controle e botão Update
- Converter controles Fluent antigos em modernos: comando de atualização
- Propriedades comuns modernas: Font, Size, Color, FontWeight, Italic, Underline, Strikethrough, Fill, bordas, raio por canto, Tooltip, AccessibleLabel, ContentLanguage
- BasePaletteColor: troca a cor-base só naquele controle
- Anexos: arrastar e soltar arquivos na área do controle
- Anexos, AcceptedFileTypes: extensões aceitas
- Anexos, MaxAttachments e MaxAttachmentSize
- Anexos, DropZoneVisibility: Auto, Visible, Hidden, Hover
- Anexos, ShowFooter: contagem, não salvos e botão de anexar
- Anexos, saídas: Attachments, AttachmentsCount, IsUploading, LastAddedFile, LastRemovedFile, LastSelectedFile, LastError
- Anexos, eventos: OnAddFile, OnRemoveFile, OnUndoRemoveFile, OnSelect, OnError
- Avatar: Name (gera iniciais), Image, Badge de presença, Shape, OnSelect
- Avatar, Appearance: Brand, Neutral, Colorful e cores nomeadas
- Grupo de avatares (prévia): ItemName, ItemImage, ItemInitials, ItemPresence, ItemColor, ItemTooltip
- Grupo de avatares, Layout Stack ou Spread, Gap, MaxInlineItems (padrão 5), AvatarSize
- Grupo de avatares, excedente: contagem ou ícone que abre a lista
- Etiqueta (Badge): Content, Icon, IconPosition
- Etiqueta, Appearance: Filled, Ghost, Outline, Tint
- Etiqueta, Shape: Circular, Rounded, Square
- Etiqueta, Intent: Neutral, Highlight, Informative, Positive, Attention, Caution, Urgent, Critical
- Trilha de navegação (prévia): Items com Key, Value e Icon; SelectedItem e ActiveItem
- Trilha, estilo próprio do item ativo e menu de excedentes
- Botão, Appearance: Primary, Secondary, Outline, Subtle, Transparent
- Botão, Icon, IconStyle (Outline, Filled), IconRotation e Layout (IconBefore, IconAfter, IconOnly)
- Cartão: Title, Subtitle, Description, Image, HeaderImage, Direction, ImagePosition, DropShadow
- Cartão, cores e tamanhos por texto: título, subtítulo e descrição
- Galeria de cartões (prévia): Items com Title, Subtitle, Description, Image, HeaderImage
- Galeria de cartões, GroupBy: divide em grupos
- Galeria de cartões, seleção: Selectable, SelectMultiple, ShowSelector, Selected, SelectedItems
- Galeria de cartões, grade: MinCardWidth (padrão 240), MaxColumns, Gap, CardHeight
- Galeria de cartões, imagem: CardImagePlacement, CardImagePosition, CardImageRatio
- Galeria de cartões, LoadingStateText e EmptyStateText
- Caixa de seleção: Label, Checked, OnCheck, OnUncheck
- Caixa de combinação: ItemDisplayText, SelectMultiple (padrão verdadeiro), IsSearchable, SearchText
- Caixa de combinação, MultiValueDelimiter e AllowExternalSelectedItems
- Caixa de combinação, Required, ValidationState e DelayOutput
- Seletor de data, Format: LongAbbreviated, Short, Long ou texto livre como "dd/mm/yyyy"
- Seletor de data, StartDate, EndDate, StartOfWeek, DateTimeZone, IsEditable, Placeholder
- Lista suspensa: Items, ItemDisplayText, Default, Selected, Required, ValidationState
- Aparência de campos: FilledDarker (padrão), FilledLighter, Outline
- Faceta (prévia): painel de filtros por até cinco campos, com FilteredItems
- Faceta, tipos de campo: escolha, sim/não, faixa de número, faixa de data
- Faceta, Limpar tudo, Heading e campos recolhíveis
- Formulário moderno: edição ou exibição com DataSource, Item, DefaultMode e largura responsiva
- Formulário moderno, saídas: Mode, Unsaved, Updates, Valid, Error, ErrorKind, LastSubmit
- Cabeçalho: Title, Logo, foto do usuário, Style, OnSelectLogo, LogoTooltip, LogoMaxHeight
- Ícone moderno: Icon do Fluent, IconStyle, IconColor, Rotation, OnSelect
- Botão de informação: Content em balão ao clicar
- Link: Text, Url (bloqueia protocolos perigosos), Wrap, AutoHeight, Type Default ou Subtle
- Cartão de métrica (prévia): Title, DisplayText, Description, TrendValue, TrendText, TrendType
- Cartão de métrica, faixa de destaque: HighlightPosition e HighlightColor
- Entrada numérica: Min, Max, Step, Precision (Auto, 0 a 3 casas), botões de mais e menos
- Entrada numérica, ValidationState e HintText
- Persona (prévia): Name, Caption, Details, Image, Presence, OutOfOffice, TextPosition
- Barra de progresso: Value, Max, Indeterminate, ProgressColor (Brand, Success, Warning, Error), Thickness, Shape
- Grupo de opções: Items, ItemDisplayText, Default, Layout, Required, cores do círculo
- Avaliação: Max, Step (Full, Half), Icon
- Deslizante: Default, Min, Max, LayoutDirection, tamanhos Small, Medium, Large
- Girador: Label, LabelPosition, Appearance Primary ou Inverted
- Lista de abas: Items, Default, Selected, OnChange
- Lista de abas, Alignment (Start, Center, End) e Appearance (Transparent, Subtle, Underline, Filled)
- Texto: Wrap, AutoHeight, Align, VerticalAlign, OnSelect
- Entrada de texto, Type: SingleLine, Multiline, Password, Search
- Entrada de texto, TriggerOutput: Keypress, FocusOut, Delayed
- Entrada de texto, MaxLength, Placeholder, Required, ValidationState
- Alternância: Label, Checked, LabelPosition, OnCheck, OnUncheck
- Grade de dados: Items, colunas próprias e virtualização de linhas
- Grade de dados, Searchable, SearchText e DelegateSearch
- Grade de dados, Sortable: ordena pelo cabeçalho
- Grade de dados, Pagination None, Auto ou Number; PageSize (100 se inválido)
- Grade de dados, seleção: SelectMultiple, ShowSelector, Selected, SelectedItems
- Grade de dados, tipos de coluna: Text, Number, Phone, Email, URL, Button, Image
- Grade de dados, coluna: HeaderText, Width (padrão 150), Text, Visible, Icon
- Grade de dados, saídas: CurrentPage, ItemsCount, AllItemsLoaded
- Grade de dados, ShowAIRowSummary: resumo por IA {rede: IA na nuvem}
- Tabela moderna (obsoleta, migrar até 1/6/2027): ReflowBehavior vira lista abaixo de 480 px, EnableSorting, EnableRangeSelection, ShowFooter
- Stream (prévia): vídeo do Microsoft Stream por URL {rede: Microsoft Stream}
- Resposta do Copilot (prévia): pergunta fixa com resposta gerada {rede: IA na nuvem}

## Objeto App, fórmulas nomeadas e funções do usuário
https://learn.microsoft.com/en-us/power-platform/power-fx/reference/object-app
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/working-with-formulas-in-depth
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/global-apps

- App.StartScreen: tela inicial calculada uma vez; não aceita variáveis globais nem coleções
- App.OnStart: ação ao abrir; por padrão não segura a primeira tela; pode exigir ligar nas configurações
- App.OnError: trata erros não capturados com FirstError e AllErrors; vazio mostra a faixa padrão
- App.Formulas: lugar das fórmulas nomeadas, funções e tipos
- App.ActiveScreen: tela atual
- App.BackEnabled: liga ou desliga o gesto de voltar do aparelho
- App.ConfirmExit e ConfirmExitMessage: pergunta antes de fechar; não aparece no Studio
- App.StudioVersion: versão em texto que publicou o app
- App.Width, App.Height, DesignWidth, DesignHeight, MinScreenWidth, MinScreenHeight: medidas do app
- App.SizeBreakpoints: larguras de corte; padrão 600, 900, 1200 (tablet) e 1200, 1800, 2400 (telefone)
- Cadeia de conexão do Application Insights: envia uso e Trace {rede: Azure}
- Fórmula nomeada: `nome = expressão;`, sempre atual, calculada só quando usada
- Fórmula nomeada, regras: qualquer ordem, sem referência circular, sem ações
- Função do usuário: `Nome(Param: Tipo): Tipo = expressão;`, sem recursão
- Função de comportamento: `: Void = { ações };` aceita Set, Collect e outras ações
- Tipo do usuário: `Nome := Type(...)`, com registro, tabela e RecordOf
- Fórmula de ação: roda só no evento (OnSelect, OnVisible etc.), com ações encadeadas por `;`
- Separadores por idioma: com vírgula decimal, lista usa `;` e encadeamento usa `;;`
- Nomes de funções, propriedades e enums ficam em inglês em qualquer idioma

## Variáveis e coleções
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/working-with-variables
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/create-update-collection

- Variável global: criada por Set, vale no app inteiro
- Variável de contexto: criada por UpdateContext ou Navigate, vale na tela
- Coleção: criada por Collect ou ClearCollect, vale no app inteiro
- Tipo da variável: deduzido do primeiro uso; tipos em conflito dão erro
- Valor inicial: blank; tudo se perde ao fechar o app
- Remover variável: some quando nenhuma fórmula a cria
- Mesmo nome: a de contexto vence; `[@Nome]` acessa a global
- Nomes reservados: ActiveScreen, Width, Height, Theme, Testing e outros do App
- Ver onde a variável é definida e usada, no painel Variáveis
- Visualizar o conteúdo das coleções no painel Variáveis

## Telas e modelos de tela
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/add-screen-context-variables
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/power-apps-studio
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/build-responsive-apps

- Tela em branco
- Tela de boas-vindas: cabeçalho e blocos com imagem, título e descrição
- Cabeçalho e galeria: catálogo com cartões
- Cabeçalho e formulário: formulário com Enviar e Cancelar
- Cabeçalho e tabela
- Tabela e formulário: busca, tabela, formulário e botões Novo, Editar, Excluir, Enviar, Cancelar prontos
- Pedido de aprovação: formulário com botão Enviar e lista de etapas (Name, Title, Status, Current)
- Layout Tela dividida: duas metades de 50%; empilha no telefone
- Layout Barra lateral: lateral fixa, cabeçalho e corpo
- Tela de e-mail: modelo pronto com envio {rede: Office 365}
- Mover tela para cima ou para baixo
- Navegação entre telas: Navigate com transição e Back

## Layout responsivo
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/create-responsive-layout
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/build-responsive-apps

- Desligar Ajustar à tela: libera o layout responsivo
- Parent.Width e Parent.Height: tamanho relativo ao pai
- Posição por fórmula: centralizar, encostar à direita ou embaixo, preencher o que resta
- Arrastar um controle com fórmula de posição troca a fórmula por número fixo
- Contêiner automático, Justify: Start, Center, End, Space between
- Contêiner automático, Align: Start, Center, End, Stretch
- Contêiner automático, Gap: espaço entre filhos
- Contêiner automático, Wrap: quebra para nova linha ou coluna e ignora o Align dos filhos
- Contêiner automático, Overflow horizontal e vertical: ocultar ou rolar
- Filho: largura ou altura flexível, com Fill portions
- Filho: largura e altura mínimas
- Ordem dos filhos: segue a árvore; arrastar na tela fica bloqueado
- Contêiner automático não aceita tabela de dados, gráficos nem adicionar imagem
- Screen.Orientation: Layout.Vertical ou Layout.Horizontal
- Screen.Size: Small 1, Medium 2, Large 3, ExtraLarge 4

## Galerias
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/controls/control-gallery
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/add-gallery
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/gallery-dynamic-sizing
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/customize-layout-sharepoint

- Galeria vertical, horizontal, de altura flexível e em branco
- Editar o modelo: lápis no canto; mudança vale para todos os itens
- Layouts prontos: só título, título e subtítulo, título/subtítulo/corpo, com imagem
- Painel Campos: liga cada controle a uma coluna
- ThisItem: registro do item atual
- ThisItem.IsSelected: destaca o item selecionado
- Selected: último item clicado; Default: item inicial
- AllItems e AllItemsCount: itens carregados, com valores dos controles internos
- WrapCount: colunas ou linhas por faixa
- TemplateSize, TemplatePadding e TemplateFill
- Altura flexível: item cresce com rótulos de altura automática
- Filtrar, buscar e ordenar pela propriedade Items
- Transition: Pop, Push ou None ao passar o mouse
- ShowScrollbar, ShowNavigation e NavigationStep
- Selectable: permite ou não selecionar item
- DelayItemLoading, LoadingSpinner e LoadingSpinnerColor
- ItemAccessibleLabel: descrição de cada item
- Galeria aninhada: galeria dentro de galeria (não coberta pelo Test Studio)
- Limites: não aceita formulário, PDF, Power BI, texto rico, scanner web nem tela rolável dentro

## Formulários e cartões
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/controls/control-form-detail
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/working-with-forms
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/working-with-form-layout
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/working-with-cards
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/add-form
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/dependent-drop-down-lists
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/create-update-records-bulk

- Formulário de edição: cria e altera um registro
- Formulário de exibição: só leitura
- DataSource e Item: fonte e registro mostrado
- DefaultMode e Mode: Edit, New, View
- Adicionar e remover campos no painel Campos
- Reordenar campos: arrastar ou mover para cima e para baixo
- Recolher e expandir todos os campos no painel
- Trocar o tipo de controle do campo: texto, várias linhas, lista, deslizante, alternância e outros
- Colunas do formulário e encaixe dos cartões na grade
- Ajuste automático de posição dos cartões (Snap to columns)
- Redimensionar cartão e controles sem desbloquear
- WidthFit: cartão ocupa o espaço livre da linha
- Cartão de dados: título, valor, asterisco de obrigatório e mensagem de erro
- Desbloquear cartão: libera DataField, Update, Default e troca de controles
- Cartão personalizado: sem ligação a campo
- Unsaved: há mudanças não salvas
- Valid: todos os campos atendem às regras
- Error e ErrorKind: motivo da falha
- LastSubmit: último registro salvo, com o ID
- Updates: valores prontos para Patch
- OnSuccess, OnFailure e OnReset
- App gerado de dados: telas de lista, detalhe e edição
- Listas dependentes: opções filtradas pela lista anterior
- Edição em massa: Patch com coleção de mudanças ou ForAll

## Componentes e bibliotecas
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/create-component
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/component-properties
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/component-behavior
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/component-library

- Criar componente na aba Componentes, com tela própria e tamanho
- Mudança na definição atualiza todas as instâncias do app
- Inserir instância pelo menu Inserir, categoria Personalizado
- Propriedade personalizada: nome de exibição, nome, descrição, tipo, definição e tipo de dado
- Propriedade de dados, entrada: app envia valor ao componente
- Propriedade de dados, saída: componente devolve valor
- Propriedade de função, entrada ou saída: calcula com parâmetros
- Propriedade de ação: função com efeitos, chamada pelo app
- Propriedade de evento: app define o que roda quando o componente avisa
- Parâmetros: tipo, obrigatório e valor padrão
- OnReset: roda com Reset(instância)
- Disparar OnReset quando a entrada muda: caixa na propriedade
- Acessar o escopo do app: libera globais, coleções, controles e tabelas ao componente
- Escopo fechado: Set e Collect ficam só na instância
- Biblioteca de componentes: arquivo próprio com telas só para teste
- Permitir personalização: chave por componente da biblioteca
- Importar da biblioteca: escolher um, vários ou todos os componentes
- Verificar atualizações da biblioteca e revisar notas de versão
- Criar cópia local de componente da biblioteca: deixa de receber atualizações
- Compartilhar biblioteca {rede: outros usuários}
- Biblioteca em uso não pode ser excluída
- Exportar e importar componentes por arquivo (aposentado, ainda pode ser ligado)

## Temas
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/controls/modern-controls/modern-theming

- Painel Temas: escolhe tema pronto para todo o app
- Criar tema: cor-base por seletor, hexadecimal ou RGB
- Bloquear cor primária (prévia): cor-base entra exata na paleta
- Fonte padrão do tema
- Torção e Vibração: −100 a 100
- Paleta de 16 cores: troca de cor por posição e botão Reset
- Prévia dos controles antes de criar
- Copiar tema em YAML
- Colar tema em YAML: nome repetido é renomeado
- Temas clássicos (aposentados): ligar em Updates > Retired > Keep classic themes
- Usar o tema em fórmulas: App.Theme e cores da paleta

## Dados e conexões
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/connections-list
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/add-data-connection
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/add-manage-connections
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/working-with-data-sources
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/delegation-overview
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/rename-data-source
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/create-edit-tables

- Painel Dados: lista, busca, adiciona, atualiza e remove fontes
- Conector de tabela: lê e grava linhas (Dataverse, SharePoint, SQL Server, Excel em nuvem) {rede: serviço externo}
- Conector de ação: chama funções do serviço (e-mail, usuários, tradução) {rede: serviço externo}
- Conector personalizado {rede: API externa}
- Criar, atualizar credencial e excluir conexão {rede: serviço externo}
- Recomendação: até 10 conectores e 20 referências de conexão por app
- Renomear fonte baseada em ação: evita quebrar fórmulas
- Fonte local: coleção no app
- Fonte Excel: exige dados formatados como tabela
- Escolher outro ambiente do Dataverse ao conectar {rede: Dataverse}
- Criar e editar tabela no designer sem sair do Studio {rede: Dataverse}
- Delegação: consulta roda no servidor {rede: fonte externa}
- Consulta não delegável: usa só as primeiras 500 linhas; limite ajustável até 10.000
- Aviso de delegação: sublinhado azul na fórmula
- Delegáveis em Filter e LookUp: comparações, And, Or, Not, In, StartsWith, EndsWith, IsBlank, TrimEnds, conforme a fonte
- Ordenação delegável: Sort por uma coluna e SortByColumns
- Limites de consulta: dois níveis de LookUp e 20 tabelas juntas
- Campo deve ficar à esquerda na comparação
- Erros da fonte: função Errors

## Mídia no app
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/add-images-pictures-audio-video

- Enviar imagem, vídeo ou áudio pelo painel Mídia
- Inserir mídia na tela a partir do painel
- Usar mídia por URL HTTPS aberta
- Mostrar em galeria imagens vindas de caminhos em tabela
- Enviar desenho da caneta ou foto para uma fonte com Patch ou fluxo {rede: fonte externa}

## Power Automate no Studio
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/working-with-flows

- Painel Power Automate: fluxos do app e do ambiente {rede: Power Automate}
- Criar fluxo de modelo ou do zero em janela no Studio {rede: Power Automate}
- Adicionar fluxo existente com gatilho do Power Apps {rede: Power Automate}
- Chamar fluxo na fórmula: `Fluxo.Run(parâmetros)` e usar a resposta {rede: Power Automate}
- Editar, atualizar e remover fluxo pelo menu `...` {rede: Power Automate}

## Criação de apps e página inicial
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/intro-maker-portal
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/create-blank-app
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/get-started-create-from-blank
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/data-platform-create-app-scratch
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/app-from-sharepoint
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/edit-app
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/delete-app
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/add-app-solution

- Menu lateral: Início, Criar, Aprender, Planos, Apps, Hub de IA, Mais e Power Platform
- Fixar, desafixar e reordenar páginas do menu lateral
- Descobrir tudo: lista completa de páginas
- Pesquisa de apps, modelos e ajuda
- Seletor de ambiente {rede: ambientes na nuvem}
- App em branco: Responsivo, Tablet ou Telefone
- App a partir de arquivo Excel ou CSV: até 5 GB; cria tabela e mostra as 20 primeiras linhas
- Ajustar nome e tipo das colunas antes de criar o app
- App a partir de Excel em nuvem {rede: armazenamento externo}
- App a partir de lista do SharePoint {rede: SharePoint}
- App a partir de tabela do Dataverse: página única com galeria {rede: Dataverse}
- Criar tabelas novas e gerar o app {rede: Dataverse}
- Lista de apps: abrir, editar, detalhes, filtrar por dono
- Excluir app: apaga também para quem recebeu
- Criar app dentro de solução {rede: Dataverse}

## Configurações do app
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/power-apps-studio
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/set-aspect-ratio-portrait-landscape
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/working-with-experimental-preview
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/set-name-tile
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/studio-versions
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/get-sessionid

- Nome e descrição do app
- Ícone: lista pronta ou imagem própria, cor de fundo e cor do ícone
- Salvamento automático: a cada dois minutos
- Limite de linhas de dados: 500 por padrão
- Uso offline e perfil offline {rede: Dataverse}
- Depurar app publicado: inclui fórmulas no monitor
- Criação automática de variáveis de ambiente {rede: Dataverse}
- Ligar a propriedade App.OnStart
- Orientação: retrato ou paisagem
- Proporção e tamanho (tablet): lista ou personalizado, largura 50–3840 e altura 50–2160
- Ajustar à tela
- Bloquear proporção: desligado junto com Ajustar à tela
- Bloquear orientação
- Mostrar a área de notificações do celular
- Otimizar aparência incorporada: alinha acima à esquerda quando embutido
- Atualizações: chaves em abas Novo, Prévia, Experimental e Aposentado, com busca
- Suporte: versão do Studio, ID da sessão e copiar detalhes
- Trocar a versão do Studio da sessão {rede: Studio na nuvem}

## Visualizar, salvar, publicar e versões
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/preview-app
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/save-publish-app
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/restore-an-app
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/export-import-app
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/export-import-app-package
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/export-import-single-app
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/how-to/deep-linking
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/embed-apps-dev

- Visualizar no Studio: F5
- Visualizar em aparelho: tablets, telefones e tamanho personalizado, com moldura
- Visualizar na web: preencher a janela ou tamanho da tela de desenho
- Alternar orientação na visualização: travado se a orientação estiver bloqueada
- Salvar: cada vez cria uma versão
- Salvar com notas da versão
- Salvar como: cópia com outro nome
- Baixar cópia .msapp
- Importar .msapp como app
- Publicar com descrição da versão
- Aviso ao usuário: nova versão a caminho e botão Atualizar {rede: publicação no servidor}
- Histórico de versões: marca Live na versão em uso
- Restaurar versão antiga: cria nova versão
- Exportar pacote: por recurso, Atualizar ou Criar novo, com comentário
- Importar pacote: escolher ação por recurso e ligar conexões {rede: ambiente}
- Link direto com parâmetros: lidos por Param
- Incorporar em página por iframe, com cor de carregamento {rede: app hospedado}

## Compartilhar e colaborar
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/share-app
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/share-app-guests
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/comments
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/copresence-power-apps-studio

- Compartilhar com pessoa ou grupo como Usuário {rede: diretório de usuários}
- Compartilhar como Coproprietário: edita e compartilha, não exclui {rede: diretório de usuários}
- Direitos de acesso aos dados ao compartilhar {rede: Dataverse}
- Convite por e-mail com mensagem e imagem do app {rede: e-mail}
- Gerenciar acesso: mudar ou remover {rede: diretório de usuários}
- Compartilhar com convidados externos {rede: Entra B2B}
- Comentário em tela ou controle: botão direito > Novo comentário
- Comentário: editar e excluir
- Comentário: resolver, reabrir, excluir a conversa
- Menção com @ e aviso por e-mail {rede: outros usuários}
- Ver quem está no app {rede: vários usuários}
- Somente leitura quando outro edita, com botão para assumir {rede: vários usuários}
- Inatividade de duas horas: pergunta e passa para leitura {rede: vários usuários}
- Edição simultânea: até 10 pessoas; ligar em Settings > Updates > New {rede: vários usuários}
- Durante a edição simultânea: sem desfazer, recortar, pesquisa nem salvar como {rede: vários usuários}

## Verificador do app e acessibilidade
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/accessibility-checker
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/accessible-apps
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/accessibility-keyboard-navigation

- Verificador do app: ícone com lista de problemas
- Abrir a propriedade com problema a partir da lista
- Verificar de novo
- Acessibilidade: ordem por gravidade (erro, aviso, dica) e depois por tela
- Erro: controle interativo sem AccessibleLabel
- Erro: borda de foco com espessura 0
- Aviso: áudio ou vídeo sem legendas
- Aviso: gráfico sem rótulos ou mídia e caneta sem controles visíveis
- Aviso: HTML em controle que não é texto HTML
- Aviso: início automático de áudio ou vídeo
- Dica: tela com nome padrão
- Dica: controle de estado sem texto de valor
- Dica: TabIndex maior que 0
- Dica: caneta sem outro meio de entrada
- Navegação por teclado melhorada (experimental): priorizar filhos e permitir foco nos filhos

## Monitor ao vivo
https://learn.microsoft.com/en-us/power-apps/maker/monitor-overview
https://learn.microsoft.com/en-us/power-apps/maker/monitor-canvasapps
https://learn.microsoft.com/en-us/power-apps/maker/monitor-advanced
https://learn.microsoft.com/en-us/power-apps/maker/monitor-collaborative-debugging
https://learn.microsoft.com/en-us/power-apps/maker/common/monitor-app-performance
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/application-insights

- Abrir por Ferramentas avançadas, em aba própria ligada à sessão do Studio
- Tabela de eventos: Id, Time, Category, Operation, Result, Result Info, Status, Duration, Data Source, Control, Property, Response size
- Detalhe do evento: abas com visão geral, fórmula, pedido e resposta
- Cor na linha para erro e aviso
- Monitorar app publicado {rede: app hospedado}
- Baixar eventos em .json ou .csv
- Carregar .json salvo para análise
- Convidar pessoa para a sessão: link vale 60 minutos {rede: vários usuários}
- Conectar usuário do app à sessão {rede: vários usuários}
- Painel de desempenho: taxa de abertura, sessões, tempo até interagir, tempo de carga, pedidos de dados {rede: telemetria na nuvem}
- Application Insights: uso e rastros {rede: Azure}

## Test Studio
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/test-studio
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/working-with-test-studio

- Abrir por Ferramentas avançadas; o app precisa estar salvo
- Suíte de testes: agrupa casos, rodados em ordem com o mesmo estado
- Caso de teste: nome, descrição e passos
- Gravar: usa o app publicado e gera passos; regravar troca os antigos
- Inserir passo acima: vazio, Assert, SetProperty, Select ou Trace
- Editar fórmula e descrição do passo
- Assert: condição e mensagem de falha
- Rodar caso ou suíte: marca verde por passo; mostra a mensagem do erro
- Copiar link para rodar no navegador {rede: app hospedado}
- OnTestCaseStart, OnTestCaseComplete e OnTestSuiteComplete
- TestCaseInfo e resultados: nome, descrição e ID do caso e da suíte
- Limites: sem componentes, galerias aninhadas, mídia nem coluna de pessoa

## Código do app
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/code-view
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/power-apps-yaml
https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/git-version-control

- Ver código do controle e filhos em YAML: botão direito > View code
- Copiar código do controle
- Colar código: cria o controle depois de validar
- Localizar no código: Ctrl+F
- Arquivos .pa.yaml dentro do .msapp: um do App e um por tela, só leitura
- Integração com Git por solução {rede: repositório Git}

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

- Criar tabelas e app por conversa {rede: IA na nuvem}
- Agente de autoria: mostra um plano, pede aprovação e monta o app (prévia) {rede: IA na nuvem}
- Ferramenta externa de código com IA ligada à edição simultânea {rede: IA na nuvem}
- Painel Copilot do Studio (retirado a partir de 6/1/2026) {rede: IA na nuvem}
- Ideias: texto comum vira filtro e ordenação em galeria, lista e rótulo {rede: IA na nuvem}
- Sugestão de campos: até 10 colunas para formulário, galeria ou tabela {rede: IA na nuvem}
- Renomear controles com sugestão em lote (prévia); fórmulas acompanham {rede: IA na nuvem}
- Controle Copilot (sem novas inserções desde 2/2/2026) {rede: IA na nuvem}
- Controle Resposta do Copilot (retirado desde 2/2/2026) {rede: IA na nuvem}
- Microsoft Copilot para usuários do app (prévia) {rede: IA na nuvem}
- Criar agente a partir do app {rede: IA na nuvem}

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

- Offline por código: SaveData e LoadData guardam coleções; 30 a 70 MB na maioria dos aparelhos
- Detectar conexão: Connection.Connected e Connection.Metered
- Offline nativo: perfil automático ou personalizado, até 3 milhões de linhas {rede: Dataverse}
- Primeira sincronização e atualizações só do que mudou {rede: Dataverse}
- Ícone de sincronização: conectado, sem rede, sincronizando, pendente, erro {rede: Dataverse}
- Modelo de tela offline inserido sozinho {rede: Dataverse}
- Otimizar para aparelhos (prévia): filtra controles nativos no menu Inserir
- App no celular: lista de apps, recentes e favoritos {rede: login}
- Abrir app por código QR {sensor: câmera}
- Definir app inicial no celular {rede: app móvel}
- Notificação push com mensagem e parâmetros {rede: serviço de push}
- Formulário personalizado de lista do SharePoint {rede: SharePoint}

## Model-driven: designer de app e navegação
https://learn.microsoft.com/en-us/power-apps/maker/model-driven-apps/app-designer-overview
https://learn.microsoft.com/en-us/power-apps/maker/model-driven-apps/create-model-driven-app
https://learn.microsoft.com/en-us/power-apps/maker/model-driven-apps/app-navigation
https://learn.microsoft.com/en-us/power-apps/maker/model-driven-apps/create-remove-pages
https://learn.microsoft.com/en-us/power-apps/maker/model-driven-apps/app-properties
https://learn.microsoft.com/en-us/power-apps/maker/model-driven-apps/create-site-map-app
https://learn.microsoft.com/en-us/power-apps/maker/model-driven-apps/validate-app

- Criar app com nome e descrição
- Barra: Voltar, Adicionar página, Configurações, Editar formulário ou exibição, Comentários, Salvar, Publicar, Executar
- Prévia do app em tempo real
- Painel Páginas: navegação e todas as páginas
- Painel Dados: tabelas do app e do ambiente
- Painel Automação: fluxos de processo do app
- Seletor de tamanho da prévia, zoom e ajustar à tela
- Página de tabela: lista e formulário juntos
- Página de painel: sistema, interativo ou Power BI
- Página personalizada
- Página de recurso web
- Página por link
- Página gerada por descrição {rede: IA na nuvem}
- Mostrar ou não a página na navegação
- Área: título, ícone, ID e textos traduzidos; precisa ligar Áreas
- Grupo: título, ID e textos traduzidos
- Subárea: título, ícone e ordem
- Mostrar Início, Recentes e Fixados: ligados por padrão
- Grupos recolhíveis: desligado por padrão
- Escolher formulários, exibições e gráficos de cada tabela
- Editar tabela e exibição sem sair do designer
- Nome, descrição, ícone e página de boas-vindas do app
- Recursos por app: notificações, abas fixas no celular, barra móvel, preenchimento por IA e outros
- Validar app: lista componentes ausentes (designer clássico)

## Model-driven: páginas personalizadas
https://learn.microsoft.com/en-us/power-apps/maker/model-driven-apps/model-app-page-overview
https://learn.microsoft.com/en-us/power-apps/maker/model-driven-apps/design-page-for-model-app
https://learn.microsoft.com/en-us/power-apps/maker/model-driven-apps/page-powerfx-in-model-app
https://learn.microsoft.com/en-us/power-apps/maker/model-driven-apps/embed-canvas-app-in-form
https://learn.microsoft.com/en-us/power-apps/maker/model-driven-apps/generative-pages

- Página de tela inteira, diálogo central, diálogo lateral ou painel lateral
- Controles aceitos: subconjunto com texto, data, botão, listas, contêineres, galeria, formulário, imagem, ícone e texto rico
- Navigate para outra página personalizada pelo nome
- Navigate para exibição padrão ou específica da tabela
- Navigate para formulário padrão ou específico do registro
- Navigate para formulário novo, com ou sem valores iniciais
- Param("etn") e Param("id"): tabela e registro recebidos
- Back: volta à página anterior ou fecha o diálogo
- Notify: aviso acima da página
- App de tela incorporado em formulário, com o registro atual

## Model-driven: criar exibições
https://learn.microsoft.com/en-us/power-apps/maker/model-driven-apps/create-or-edit-model-driven-app-view
https://learn.microsoft.com/en-us/power-apps/maker/model-driven-apps/choose-and-configure-columns
https://learn.microsoft.com/en-us/power-apps/maker/model-driven-apps/create-edit-view-filters
https://learn.microsoft.com/en-us/power-apps/maker/model-driven-apps/configure-sorting
https://learn.microsoft.com/en-us/power-apps/maker/model-driven-apps/specify-default-views

- Tipos: pessoal, pública e do sistema
- Nova exibição com nome e descrição
- Adicionar coluna: clique ou arraste; Todas, Padrão ou Personalizadas
- Coluna de tabela relacionada
- Remover coluna
- Reordenar: arrastar, mover para esquerda ou direita
- Largura: arrastar a borda
- Ordenar por uma coluna ou várias com Shift
- Ordenar por, depois por: no painel de propriedades
- Filtro por coluna: operador e valor
- Construtor de filtros: linhas, grupos E/OU e tabela relacionada
- Agrupar e desagrupar condições; recolher grupo
- Definir exibição padrão da tabela
- Sugestão de colunas por IA {rede: IA na nuvem}

## Model-driven: propriedades do controle de grade
https://learn.microsoft.com/en-us/power-apps/maker/model-driven-apps/the-power-apps-grid-control
https://learn.microsoft.com/en-us/power-apps/maker/model-driven-apps/power-apps-grid-control
https://learn.microsoft.com/en-us/power-apps/maker/model-driven-apps/make-grids-lists-editable-custom-control

- Edição na grade: desligada por padrão
- Filtro no cabeçalho: ligado por padrão
- Ordenação no cabeçalho: ligada por padrão
- Agrupamento por coluna: desligado por padrão
- Totais: soma, mínimo, máximo, média; desligado por padrão
- Reordenar colunas na grade
- Seleção múltipla: ligada por padrão
- Selecionar faixa de células e copiar para o Excel
- Barra de letras no rodapé: desligada por padrão
- Paginação no lugar da rolagem infinita: desligada por padrão
- Cores das opções em colunas de escolha: desligado por padrão
- Ícone do estado da linha na edição: inválida, salvando
- Ícone do tipo de dado no cabeçalho: desligado por padrão
- Links permitidos: todos ou só coluna principal
- Comportamento em tela estreita: Reflow, só grade ou só lista
- Lista: avatar, número de colunas (padrão 3), faixas alternadas e rótulos
- Grade aninhada: linhas relacionadas ao expandir
- Grade editável clássica (obsoleta): agrupar por, filtro e barra alfanumérica

## Model-driven: ações do usuário na grade
https://learn.microsoft.com/en-us/power-apps/user/grid-filters
https://learn.microsoft.com/en-us/power-apps/user/grid-filters-advanced
https://learn.microsoft.com/en-us/power-apps/user/faq-for-grids-views
https://learn.microsoft.com/en-us/power-apps/user/navigation
https://learn.microsoft.com/en-us/power-apps/user/calendar-view

- Seletor de exibições: pessoais antes das do sistema, com busca e rótulo Padrão
- Buscar na grade: filtra a exibição atual ou usa busca rápida
- Curinga `*` no início ou fim da busca
- Contador de linhas
- Rolagem infinita
- Paginação: página anterior, próxima e intervalo mostrado
- Barra de letras: filtra pela primeira coluna ordenada
- Cabeçalho, ordenar: crescente ou decrescente; Shift soma colunas
- Cabeçalho, filtrar por: operadores conforme o tipo
- Filtro por vários valores
- Filtro de pesquisa relacionada: lista de até 100 com sugestões
- Filtro de data: em, antes, depois, últimos e próximos períodos
- Filtro por tipo de atividade
- Agrupar por: uma coluna; data por dia, semana, mês, trimestre ou ano
- Desagrupar; o agrupamento não fica salvo na exibição
- Totais no rodapé da coluna; não ficam salvos
- Mover coluna e largura no cabeçalho
- Editar colunas: adicionar, remover, mover, restaurar padrão
- Editar colunas: um nível de tabela relacionada
- Editar filtros: linha, grupo, tabela relacionada (até 10 níveis), restaurar padrão
- Asterisco no nome: exibição alterada e não salva
- Salvar alterações na exibição atual
- Salvar como nova exibição pessoal
- Definir exibição atual como minha padrão
- Voltar à exibição padrão do sistema
- Compartilhar exibição pessoal {rede: outros usuários}
- Baixar FetchXML da exibição
- Mostrar como: grade, calendário ou outro controle
- Calendário: dia, semana e mês
- Calendário: detalhe em janela, abrir registro e excluir
- Calendário: criar item na data
- Mostrar gráfico ao lado da grade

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

- Formulário principal
- Formulário de criação rápida: painel lateral
- Formulário de exibição rápida: dados do registro relacionado, só leitura
- Formulário de cartão: dados compactos para telas pequenas
- Designer: Salvar, Publicar, Desfazer, Refazer
- Designer: painéis Colunas, Componentes, Árvore, Bibliotecas e Regras de negócio
- Designer: tamanho da prévia, zoom e ajustar à largura
- Mostrar ocultos na prévia
- Propriedades do formulário: título, descrição, largura máxima (1900 px), mostrar imagem
- Adicionar coluna: arrastar ou clicar; só não usadas
- Criar coluna nova no designer
- Coluna: rótulo, ocultar rótulo, ocultar, ocultar no telefone, bloquear, somente leitura
- Coluna: largura em colunas da seção, altura em linhas, usar o espaço livre
- Coluna: trocar o componente por web, telefone e tablet
- Seção: rótulo, até quatro colunas, rótulo acima ou à esquerda, ocultar
- Aba: layout de 1 ou mais colunas, rótulo, expandida por padrão, ocultar
- Mover coluna, seção e aba: arrastar ou recortar e colar
- Cabeçalho: até quatro colunas visíveis; painel com as demais, que pode ser ocultado
- Árvore: seleciona inclusive itens ocultos
- Eventos com JavaScript: ao carregar, ao salvar e ao mudar
- Ordem dos formulários e formulário de reserva
- Formulário por direito de acesso {rede: diretório de usuários}
- Formulário ativo ou inativo
- Salvamento automático: ligado; grava 30 segundos após a mudança e ao sair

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

- Subgrade: tabela, exibição padrão, só relacionados ou todos
- Subgrade: usuário troca exibição (todas ou escolhidas)
- Subgrade: caixa de busca, que pode ser oculta
- Subgrade: só gráfico, gráfico padrão e troca de gráfico
- Subgrade: 2 a 250 linhas
- Exibição rápida: um ou mais formulários conforme a tabela relacionada
- Pesquisa: exibição padrão, troca de exibição, sem recentes
- Pesquisa: criar e editar em diálogo
- Componente de formulário: edita registro relacionado dentro do formulário
- Linha do tempo: 10 registros por vez, até 50
- Linha do tempo: tipos atividades, notas e publicações
- Linha do tempo: painel de filtro, entrada rápida e ordem padrão
- Calendário: colunas de início, fim, descrição e duração
- Texto rico: barra configurável, limite de tamanho de imagem ajustável
- Entrada por caneta: desenhar e apagar
- Caixa de seleção e conjunto de opções
- Avaliação por estrelas: só em número inteiro
- Recurso web de HTML ou imagem
- Site externo em iframe {rede: site externo}

## Model-driven: regras de negócio
https://learn.microsoft.com/en-us/power-apps/maker/model-driven-apps/create-business-rules-recommendations-apply-logic-form

- Designer visual: condição com ramos sim e não
- Condições com E/OU, por valor, coluna ou fórmula
- Instantâneo da regra em imagem
- Ação: definir valor, por valor fixo, outra coluna ou fórmula
- Ação: valor padrão só quando vazio
- Ação: mensagem de erro que impede salvar
- Ação: bloquear ou desbloquear coluna
- Ação: mostrar ou ocultar coluna
- Ação: tornar obrigatório ou opcional
- Ação: recomendação com lâmpada e botão de aplicar
- Escopo: tabela inteira, todos os formulários ou um formulário
- Validar, ativar e desativar; editar exige desativar

## Model-driven: barra de comandos
https://learn.microsoft.com/en-us/power-apps/maker/model-driven-apps/command-designer-overview
https://learn.microsoft.com/en-us/power-apps/maker/model-driven-apps/use-command-designer
https://learn.microsoft.com/en-us/power-apps/maker/model-driven-apps/commanding-use-powerfx

- Locais: grade principal, formulário principal, subgrade, exibição associada e ações rápidas
- Tipos: comando, menu, grupo e botão dividido
- Comando: rótulo, ícone, dica com título e descrição, texto de acessibilidade, ordem
- Reordenar comandos arrastando
- Ação por fórmula Power Fx
- Ação por função JavaScript
- Visível sempre ou por fórmula
- Self.Selected: Item, AllItems, State, Unsaved
- AutoSave: grava o formulário antes da ação; ligado por padrão
- Patch no registro selecionado
- Confirm e Notify no comando
- Navigate para página, exibição ou formulário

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

- Trocar de app pelo nome no topo
- Recolher o menu lateral
- Recentes: abrir e fixar
- Fixados: abrir e desafixar
- Trocar de área no rodapé do menu
- Botão Voltar
- Criação rápida pelo `+`
- Novo registro pelo comando Novo
- Salvar; salvar e fechar; salvar e criar outro
- Marcas no campo: asterisco obrigatório, mais recomendado, cadeado só leitura
- Aviso de alterações não salvas ao sair
- Abas do formulário
- Aba Relacionado: lista de tabelas ligadas
- Navegar pela lista de registros ao lado do formulário
- Edição em massa: dois ou mais registros no mesmo formulário
- Pesquisa relacionada: digitar, recentes, ver tudo
- Pesquisa relacionada: novo registro e trocar exibição
- Pesquisa relacionada: filtrar por tipo de tabela
- Pesquisa relacionada: começa com; `*` para conter
- Pesquisa avançada em janela
- Campo com vários registros de várias tabelas (PartyList)
- Atribuir registro a mim, usuário ou equipe {rede: outros usuários}
- Compartilhar registro com permissões por pessoa {rede: outros usuários}
- Copiar link e enviar link por e-mail {rede: app hospedado}
- Verificar acesso ao registro {rede: outros usuários}
- Desativar e ativar registro
- Excluir registro
- Detectar duplicados ao criar, editar ou importar
- Mesclar dois registros de conta, contato ou cliente potencial, escolhendo o principal
- Conexão entre registros com papel
- Ver quem está no mesmo registro {rede: vários usuários}

## Model-driven: linha do tempo
https://learn.microsoft.com/en-us/power-apps/user/add-activities
https://learn.microsoft.com/en-us/power-apps/user/use-@mentions

- Criar nota, compromisso, tarefa, telefonema ou e-mail pelo `+`
- Buscar na linha do tempo
- Filtrar por tipo de registro e de atividade
- Filtrar por situação: ativa, atrasada, fechada
- Filtrar por vencimento e data de alteração: 24 horas, 7 e 30 dias
- Limpar filtros; ícone escuro indica filtro ativo
- Lembrar meus filtros
- Expandir ou recolher tudo ou um item
- Ações ao passar o mouse conforme o tipo
- Ordenar do mais novo ou do mais antigo
- Atualizar a linha do tempo
- Densidade: espaçosa ou compacta
- E-mails em conversa
- Ler e-mail na própria linha
- Anexar arquivo à nota
- Mencionar colega com @ em nota {rede: outros usuários}
- Restaurar configurações padrão

## Model-driven: painéis e gráficos
https://learn.microsoft.com/en-us/power-apps/maker/model-driven-apps/create-edit-dashboards
https://learn.microsoft.com/en-us/power-apps/maker/model-driven-apps/create-edit-system-chart
https://learn.microsoft.com/en-us/power-apps/maker/model-driven-apps/configure-interactive-experience-dashboards
https://learn.microsoft.com/en-us/power-apps/user/track-your-progress-with-dashboard-and-charts
https://learn.microsoft.com/en-us/power-apps/user/chart_on_form
https://learn.microsoft.com/en-us/power-apps/user/interactive-dashboards

- Painel do sistema e painel pessoal
- Layouts: 2, 3, 3 com larguras variadas ou 4 colunas
- Painel com até seis componentes: gráfico ou lista
- Escolher tabela, exibição e gráfico do componente
- Permitir trocar a exibição: não, todas ou escolhidas
- Permitir trocar o gráfico
- Definir painel como padrão
- Compartilhar painel pessoal {rede: outros usuários}
- Gráfico: atualizar, ver registros, expandir, dica ao passar o mouse
- Tipos: coluna, barra, pizza, rosca, área e outros da lista
- Agregação: soma, média, contagem, mínimo, máximo
- Várias séries e até duas categorias
- Empilhado e 100% empilhado: barra, coluna e área
- Primeiros ou últimos N itens
- Agrupar data por período
- Exportar e importar gráfico em arquivo
- Gráfico pessoal e do sistema
- Painel interativo de vários fluxos: quatro layouts, visão padrão ou em blocos
- Painel interativo de fluxo único: lista à esquerda, filtros e blocos à direita
- Filtro visual: clicar no gráfico filtra tudo
- Filtro global e de período; limpar tudo
- Painel do Power BI {rede: Power BI}
- Visualizar a exibição no Power BI {rede: Power BI}

## Model-driven: fluxo de processo de negócio
https://learn.microsoft.com/en-us/power-automate/business-process-flows-overview
https://learn.microsoft.com/en-us/power-automate/create-business-process-flow
https://learn.microsoft.com/en-us/power-apps/user/work-with-business-processes

- Barra de etapas no topo do formulário
- Abrir etapa e preencher os passos
- Próxima etapa: exige os passos obrigatórios
- Prender a etapa no lado direito
- Trocar entre processos simultâneos no mesmo registro
- Designer: etapa com nome e categoria
- Designer: passo ligado a coluna, obrigatório ou não
- Designer: condição que divide o caminho
- Designer: fluxo de trabalho ao entrar, sair ou no processo todo
- Designer: validar, salvar rascunho, ativar
- Designer: instantâneo em imagem e minimapa
- Limites: 10 processos ativos por tabela, 30 etapas e cinco tabelas por processo
- Ordem dos processos e acesso por papel {rede: diretório de usuários}
- Situação final: concluído ou abandonado

## Model-driven: pesquisa
https://learn.microsoft.com/en-us/power-apps/user/search
https://learn.microsoft.com/en-us/power-apps/user/relevance-search
https://learn.microsoft.com/en-us/power-apps/user/facets-and-filters
https://learn.microsoft.com/en-us/power-apps/user/quick-find
https://learn.microsoft.com/en-us/power-apps/user/advanced-find

- Caixa de busca global no topo de todas as páginas
- Até três buscas recentes e sete registros recentes
- Sugestões a partir de três letras, tolerando um erro
- Página de resultados por relevância, com aba por tabela
- Aba principal: 20 melhores resultados agrupados por tabela
- Destaque do trecho encontrado
- Facetas por tabela: até quatro colunas, configuráveis pelo usuário
- Busca rápida em várias tabelas: até 10, em grupos
- Busca avançada: escolher tabela e abrir o editor de filtros
- Busca avançada clássica (obsoleta): critérios, colunas, ordem, salvar exibição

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

- Exportar para Excel: exibição atual
- Planilha estática: todas as páginas, até 100.000 linhas
- Planilha estática só da página atual
- Planilha dinâmica: atualiza a partir do app, até 100.000 linhas {rede: conexão com o app}
- Tabela dinâmica ligada ao app {rede: conexão com o app}
- Abrir no Excel Online, editar e devolver {rede: Excel Online}
- Baixar modelo Excel com exibição e colunas escolhidas
- Importar de Excel, CSV ou XML: até 8 MB por arquivo e 32 MB em .zip
- Importar: permitir duplicados ou não
- Importar CSV: separador de campo e delimitador de texto
- Importar: chave alternativa para atualizar
- Revisar mapeamento de colunas: obrigatórias, opcionais e sem par
- Acompanhar andamento da importação
- Modelos de documento Excel e Word
- Relatório: rodar com filtro
- Assistente de relatório: tabela, filtros, agrupamento, colunas e gráfico
- Compartilhar relatório {rede: outros usuários}

## Model-driven: e-mail
https://learn.microsoft.com/en-us/power-apps/user/view-create-email
https://learn.microsoft.com/en-us/power-apps/user/view-compose-email
https://learn.microsoft.com/en-us/power-apps/user/email-template-create
https://learn.microsoft.com/en-us/power-apps/user/insert-email-template
https://learn.microsoft.com/en-us/power-apps/user/email-signature
https://learn.microsoft.com/en-us/power-apps/user/attach-email

- Escrever e-mail em janela ou página, com texto rico
- Até cinco e-mails abertos em janelas, que podem ser minimizadas
- Enviar e responder {rede: servidor de e-mail}
- Modelos: nome, pessoal ou da organização, categoria, idioma e texto dinâmico
- Inserir modelo no e-mail
- Assinatura com texto fixo ou dinâmico
- Anexos: vários; 5 MB cada por padrão

## Model-driven: preferências e atalhos do usuário
https://learn.microsoft.com/en-us/power-apps/user/set-personal-options
https://learn.microsoft.com/en-us/power-apps/user/appearance-settings
https://learn.microsoft.com/en-us/power-apps/user/modern-fluent-design
https://learn.microsoft.com/en-us/power-apps/user/notifications
https://learn.microsoft.com/en-us/power-apps/user/keyboard-shortcuts
https://learn.microsoft.com/en-us/power-apps/user/about-dialog

- Página inicial: painel e aba padrão
- Linhas por página: 25 a 250
- Modo da busca avançada: simples ou detalhado
- Fuso horário e moeda
- Alto contraste
- Código do país no telefone
- Calendário padrão e horário de trabalho
- Formatos de número, moeda, hora e data
- Idioma da interface e da ajuda
- Modelos e assinaturas de e-mail nas preferências
- Filtros de sincronização com Outlook {rede: Exchange}
- Rastreamento automático de e-mails {rede: Exchange}
- Envio de relatório de erro: perguntar, sempre ou nunca {rede: Microsoft}
- Densidade: confortável, intermediária ou compacta (prévia)
- Visual novo: barra flutuante, sombras e campos Fluent
- Central de notificações: sino com contagem, dispensar uma ou todas
- Aviso temporário: ligar, desligar e tempo em segundos
- Diálogo Sobre: versão e canal
- Atalho Ctrl+S salvar; Esc fechar
- Atalho Ctrl+F6 e Ctrl+Shift+F6: regiões da página
- Atalhos da pesquisa relacionada: seta para baixo recentes, Enter abrir, setas detalhar
- Atalhos da grade editável: setas, Enter, espaço, F4 ou Alt+seta, Esc, Page Up e Page Down
- Atalhos do painel interativo: Enter, Tab, setas, Delete remove filtro
- Atalhos do editor: Ctrl+B, Ctrl+I, Ctrl+U, Ctrl+Z, Shift+Ctrl+Z, Alt+0 ajuda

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

- Tema moderno em XML: cor-base, fonte, vibração e torção de −100 a 100
- Trocar cores isoladas da paleta
- Logotipo e dica do logotipo
- Cores próprias do cabeçalho do app
- Tema clássico: clonar, mudar cores, pré-visualizar e publicar
- Ícone próprio por tabela
- Traduzir textos: exportar, preencher e importar
- Ajuda própria global ou por tabela
- Compartilhar app por papel e enviar link {rede: diretório de usuários}
- Abrir app por link {rede: app hospedado}
- Excluir app
- Comentários em páginas e navegação
- Ver quem edita e edição simultânea {rede: vários usuários}
- Monitor do app: eventos de formulário, visibilidade e menus relacionados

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

- Filtrar a grade em linguagem comum {rede: IA na nuvem}
- Visualizar: gera gráfico da exibição, com troca de tipo e colunas e opção de salvar {rede: IA na nuvem}
- Resumo do registro no formulário ou na grade, com copiar e refazer {rede: IA na nuvem}
- Sugestão de preenchimento: aceitar uma ou todas, colar texto ou ler arquivo {rede: IA na nuvem}
- Chat do Copilot: perguntas prontas e `/` para escolher registro {rede: IA na nuvem}
- Destaques da linha do tempo {rede: IA na nuvem}
- Tarefas de agentes para revisar {rede: IA na nuvem}
- Rodar fluxo sobre linhas selecionadas {rede: Power Automate}
- Documentos no SharePoint ligados ao registro {rede: SharePoint}
- Bloco do OneNote ligado ao registro {rede: OneNote}
- Offline no celular: chave Pode ser usado offline e perfil de tabelas com filtros {rede: Dataverse}
- Perfil offline padrão ou restrito a pessoas {rede: Dataverse}
- Erros de sincronização: tabela com hora, mensagem, tipo, registro e ação {rede: Dataverse}
