# BI (equivalente local do Power BI Desktop)

Situação: **validado, paridade pendente** (não está pronto pela regra de paridade 1 pra 1).

Relatórios interativos com importação de arquivos, editor de consultas por etapas com linguagem M, fontes de arquivo, web e banco, modelo com relações, medidas DAX, 40 tipos de visual, filtros nos três níveis, exportação e IA local. Os dados ficam nesta máquina.
Teste: `node tests/power/bi.mjs` e `cargo test -p so-power`.

Fonte do inventário: learn.microsoft.com, páginas lidas em 23/12/2026, com o link em cada área.
Estados: `[x]` existe e tem teste do efeito; `[~]` existe em parte ou falta teste; `[ ]` falta; `2ª fase` só faz sentido em rede, com várias pessoas ou no celular; `inviável` com motivo.
Funções DAX: `[x]` só quando a função aparece num teste que confere o resultado. A lista vem do comando `funcoes_dax`.
As etapas do editor de consultas geram código M, rodado por um interpretador próprio (`crates/power/src/bi/m`). Uma função M é `[x]` só quando aparece num caso com resultado conferido (`casos.txt` e `testes.rs`).
Bancos usam os drivers ODBC do Windows. Access e texto foram testados de verdade; os outros servidores não, e por isso contam como `[~]`.
Funções de IA que o original faz na nuvem contam como `[ ]`, porque dá para fazer com a IA local.
Bancos locais, relatórios paginados, painéis, alertas e métricas contam como construção, e não 2ª fase, porque funcionam numa máquina só.
Os 40 tipos de visual são desenhados no teste, mas nem todos têm o valor mostrado conferido. Uma opção de formatação só conta como `[x]` quando o teste confere o efeito no desenho; as outras contam como `[~]`.

<!--totais-->
**2629 funções: 1885 prontas e testadas · 167 parciais · 370 faltam · 207 2ª fase · 0 inviáveis**

| Área | [x] | [~] | [ ] | 2ª fase | inviável |
|---|--:|--:|--:|--:|--:|
| Lacunas |  |  |  |  |  |
| DAX: operadores, sintaxe e constantes | 16 |  |  |  |  |
| DAX: agregação | 22 |  |  |  |  |
| DAX: data e hora | 23 | 1 |  |  |  |
| DAX: filtro, contexto e janela | 35 |  |  |  |  |
| DAX: financeiras | 51 |  |  |  |  |
| DAX: informação | 36 | 8 | 1 |  |  |
| DAX: lógicas | 15 |  |  |  |  |
| DAX: matemáticas e trigonométricas | 49 |  |  |  |  |
| DAX: outras, pai-filho e relações | 13 | 1 |  | 1 |  |
| DAX: estatísticas | 44 |  |  |  |  |
| DAX: manipulação de tabelas | 30 | 1 |  |  |  |
| DAX: texto | 21 |  |  |  |  |
| DAX: inteligência de tempo | 33 | 8 |  |  |  |
| DAX: metadados do modelo (INFO) | 60 | 12 |  |  |  |
| DAX: consultas, funções do usuário e cálculos visuais | 42 | 7 | 2 |  |  |
| Tela inicial, faixas de opções e painéis | 24 | 12 | 6 | 1 |  |
| Modelo: tabelas, colunas, medidas e tipos | 21 | 8 | 11 |  |  |
| Modelo: relações, hierarquias e armazenamento | 17 | 2 | 13 | 3 |  |
| Modelo: tempo, parâmetros, grupos de cálculo e segurança | 18 | 9 | 17 | 2 |  |
| Formato de valores | 6 | 5 | 2 |  |  |
| Obter dados: experiência, modos e opções | 14 | 11 | 5 |  |  |
| Obter dados: arquivos, pastas, bancos e genéricos | 11 | 32 | 12 | 1 |  |
| Obter dados: serviços on-line e nuvem |  |  |  | 73 |  |
| Editor de consultas: tela, etapas e gestão | 47 | 3 | 2 | 1 |  |
| Editor de consultas: transformações de tabela e linhas | 50 |  |  |  |  |
| Editor de consultas: colunas | 37 |  |  |  |  |
| Editor de consultas: texto, número, data e hora | 39 |  |  |  |  |
| Linguagem M: base | 21 |  |  |  |  |
| Funções M: tabela | 114 |  |  |  |  |
| Funções M: lista | 70 |  |  |  |  |
| Funções M: texto | 44 |  |  |  |  |
| Funções M: número e lógico | 55 |  |  |  |  |
| Funções M: data | 58 |  |  |  |  |
| Funções M: data/hora, fuso, hora e duração | 65 |  |  |  |  |
| Funções M: registro, valor e tipo | 72 |  |  |  |  |
| Funções M: binário, divisão, combinação e apoio | 76 |  |  |  |  |
| Funções M: acesso a dados |  |  | 67 | 21 |  |
| Visuais: gráficos de colunas, barras, linhas e área | 37 |  |  |  |  |
| Visuais: partes do todo, fluxo, dispersão e Gantt | 33 |  |  |  |  |
| Visuais: tabela e matriz | 40 |  |  |  |  |
| Visuais: cartão, KPI e medidor | 22 | 1 |  |  |  |
| Visuais: mapas | 24 | 2 |  | 2 |  |
| Visuais de IA e narrativa | 26 |  |  |  |  |
| Visuais: script, imagem, incorporados e galeria | 6 | 1 | 5 | 3 |  |
| Formatação comum dos visuais | 34 |  |  |  |  |
| Formatação condicional | 23 |  |  |  |  |
| Análises no gráfico | 26 | 1 | 1 |  |  |
| Filtros | 36 | 1 | 1 |  |  |
| Segmentações de dados | 39 | 2 |  |  |  |
| Navegação: drill, detalhamento, dicas de página, indicadores e botões | 41 | 3 | 1 |  |  |
| Página, tela, camadas e elementos | 33 | 1 |  |  |  |
| Temas | 17 | 1 |  | 1 |  |
| Layout de celular | 9 |  |  |  |  |
| Dados do visual e agregação | 5 | 5 | 13 | 1 |  |
| Desempenho e otimização | 13 |  | 4 |  |  |
| Acessibilidade |  | 3 | 6 |  |  |
| Atalhos de teclado do relatório e do modelo |  | 3 | 31 |  |  |
| Atalhos do editor de fórmulas DAX |  | 4 | 20 |  |  |
| Atalhos do editor de consultas | 12 |  |  |  |  |
| Copilot e preparo dos dados para IA |  | 3 | 23 |  |  |
| Perguntas e Respostas: configuração |  | 2 | 12 |  |  |
| Relatórios paginados |  |  | 56 |  |  |
| Arquivos, exportar e imprimir | 1 | 6 | 19 | 5 |  |
| Consumo do relatório |  | 5 | 14 | 2 |  |
| Painéis e blocos | 24 |  | 2 | 2 |  |
| Alertas e assinaturas | 17 | 1 |  | 3 |  |
| Atualização, gateway e fluxos de dados |  | 1 | 14 | 10 |  |
| Métricas e scorecards | 18 |  | 1 | 4 |  |
| Espaços de trabalho, aplicativos e governança |  |  | 6 | 17 |  |
| Compartilhar e incorporar |  |  | 3 | 19 |  |
| Segurança e administração |  | 1 |  | 17 |  |
| Aplicativo para celular |  |  |  | 18 |  |
<!--/totais-->

## Lacunas da pesquisa
- O recurso Perguntas e Respostas tem retirada anunciada para fevereiro de 2027, com o Copilot no lugar; o inventário o mantém porque ainda está documentado.
- O Copilot independente, o Copilot de aplicativos e os modelos de dados em tempo real também têm retirada anunciada; tratar como baixa prioridade.
- Faltou detalhe oficial de opções de formato: rotação das fatias da pizza, escala das bolhas por magnitude ou intervalo, sazonalidade e "ignorar últimos" na previsão, e agrupamento "Outros" no mapa de árvore.
- Linha de proporção da dispersão, eixo de reprodução, pincel de formatação e rótulo de conversão do funil existem na documentação, mas sem página que liste suas opções.
- Recuperação automática do arquivo: só citada no histórico de novidades, sem intervalo nem pasta.
- Fluxo de blocos do painel: citado nas configurações, sem explicação do funcionamento.
- Filtros no nível do painel: a documentação atual diz que painel não aceita filtro; não entrou na lista.
- Editor de consultas: classificar por posição, agrupar por semelhança, exibições de diagrama e de esquema, sinais de dobra e agregações de percentil estão documentados sobretudo para a versão on-line ou para o editor novo em prévia; confirmar no aplicativo.
- Editor de consultas: parte dos comandos de número e de data dos menus foi confirmada só pela lista de colunas por exemplos e pelas funções M.
- Modelo: criação de hierarquia, resumo padrão, sinônimos e quantidade de compartimentos têm pouca descrição oficial.
- A página do conector Python no Power Query não existe mais (404); o item veio da página do Power BI sobre scripts Python.
- Funções M marcadas como de uso interno ou indisponíveis foram agrupadas ou omitidas, ex.: Cdm.Contents.
- Conectores de terceiros aparecem agrupados por nome, sem as opções de cada um.
- Relatórios paginados, administração, segurança de rede e capacidades estão em resumo; as configurações do locatário não foram listadas uma a uma.
- Recursos em prévia mudam todo mês; a leitura foi feita em dezembro de 2026.

<!--inventario-->
## Lacunas


## DAX: operadores, sintaxe e constantes

Fonte: https://learn.microsoft.com/en-us/dax/dax-operator-reference https://learn.microsoft.com/en-us/dax/table-constructor
- [x] Operador DAX `+`: soma; também serve de sinal unário
- [x] Operador DAX `-`: subtração ou troca de sinal
- [x] Operador DAX `*`: multiplicação
- [x] Operador DAX `/`: divisão
- [x] Operador DAX `^`: potência
- [x] Operador DAX `=`: igualdade que trata BLANK como 0, texto vazio, falso e 30/12/1899
- [x] Operador DAX `==`: igualdade estrita; BLANK só é igual a BLANK
- [x] Operadores DAX `>` e `<`: maior e menor
- [x] Operadores DAX `>=` e `<=`: maior ou igual e menor ou igual
- [x] Operador DAX `<>`: diferente
- [x] Operador DAX `&`: concatena textos
- [x] Operador DAX `&&`: E lógico entre duas condições
- [x] Operador DAX `||`: OU lógico entre duas condições
- [x] Operador DAX `IN`: testa se o valor (ou a linha) está numa tabela, ex.: `'Produto'[Cor] IN {"Azul","Preto"}`
- [x] Precedência DAX: `^`, sinal, `*` `/`, `+` `-`, `&`, comparações e IN, NOT; empate resolve da esquerda para a direita; parênteses mudam a ordem
- [x] Construtor de tabela DAX `{ }`: cria tabela em linha; uma coluna chama-se Value, várias chamam-se Value1, Value2...; tipos diferentes na mesma coluna são convertidos a um tipo comum

## DAX: agregação

Fonte: https://learn.microsoft.com/en-us/dax/aggregation-functions-dax
- [x] DAX APPROXIMATEDISTINCTCOUNT: contagem distinta estimada, mais rápida que a exata
- [x] DAX AVERAGE: média dos números de uma coluna
- [x] DAX AVERAGEA: média da coluna tratando também valores não numéricos
- [x] DAX AVERAGEX: média de uma expressão avaliada linha a linha numa tabela
- [x] DAX COUNT: conta linhas não vazias da coluna; não aceita booleano
- [x] DAX COUNTA: conta linhas não vazias, inclusive booleanas
- [x] DAX COUNTAX: conta resultados não vazios de uma expressão por linha
- [x] DAX COUNTBLANK: conta células vazias da coluna
- [x] DAX COUNTROWS: conta linhas de uma tabela ou expressão de tabela
- [x] DAX COUNTX: conta linhas em que a expressão resulta em número
- [x] DAX DISTINCTCOUNT: quantidade de valores distintos da coluna, contando o vazio
- [x] DAX DISTINCTCOUNTNOBLANK: quantidade de valores distintos sem contar o vazio
- [x] DAX MAX: maior valor da coluna, ou o maior entre duas expressões
- [x] DAX MAXA: maior valor da coluna aceitando lógicos e números em texto
- [x] DAX MAXX: maior resultado de uma expressão por linha
- [x] DAX MIN: menor valor da coluna, ou o menor entre duas expressões
- [x] DAX MINA: menor valor da coluna aceitando lógicos e números em texto
- [x] DAX MINX: menor resultado de uma expressão por linha
- [x] DAX PRODUCT: multiplica os números da coluna
- [x] DAX PRODUCTX: multiplica o resultado da expressão de cada linha
- [x] DAX SUM: soma os números da coluna
- [x] DAX SUMX: soma o resultado da expressão de cada linha

## DAX: data e hora

Fonte: https://learn.microsoft.com/en-us/dax/date-and-time-functions-dax
- [x] DAX CALENDAR: gera tabela com coluna Date contínua entre data inicial e final
- [x] DAX CALENDARAUTO: gera coluna Date contínua com intervalo deduzido dos dados do modelo; aceita o mês final do ano fiscal
- [x] DAX DATE: monta data a partir de ano, mês e dia
- [x] DAX DATEDIFF: quantidade de fronteiras de intervalo entre duas datas (segundo a ano)
- [x] DAX DATEVALUE: converte texto em data
- [x] DAX DAY: dia do mês, 1 a 31
- [x] DAX EDATE: data deslocada N meses antes ou depois
- [x] DAX EOMONTH: último dia do mês, N meses antes ou depois
- [x] DAX HOUR: hora de 0 a 23
- [x] DAX MINUTE: minuto de 0 a 59
- [x] DAX MONTH: mês de 1 a 12
- [x] DAX NETWORKDAYS: dias úteis inteiros entre duas datas, com fim de semana e feriados configuráveis
- [x] DAX NOW: data e hora atuais
- [x] DAX QUARTER: trimestre de 1 a 4
- [x] DAX SECOND: segundo de 0 a 59
- [x] DAX TIME: monta hora a partir de hora, minuto e segundo
- [x] DAX TIMEVALUE: converte texto em hora
- [~] DAX TODAY: data atual — existe; falta teste
- [x] DAX UTCNOW: data e hora atuais em UTC
- [x] DAX UTCTODAY: data atual em UTC
- [x] DAX WEEKDAY: dia da semana de 1 a 7, com escolha do primeiro dia
- [x] DAX WEEKNUM: número da semana no ano conforme return_type
- [x] DAX YEAR: ano com quatro dígitos, de 1900 a 9999
- [x] DAX YEARFRAC: fração do ano entre duas datas, com base de contagem de dias

## DAX: filtro, contexto e janela

Fonte: https://learn.microsoft.com/en-us/dax/filter-functions-dax
- [x] DAX ALL: todas as linhas da tabela ou valores da coluna, ignorando filtros
- [x] DAX ALLCROSSFILTERED: remove todos os filtros aplicados à tabela, inclusive os cruzados
- [x] DAX ALLEXCEPT: remove filtros da tabela, menos os das colunas indicadas
- [x] DAX ALLNOBLANKROW: como ALL, sem a linha vazia criada por relação incompleta
- [x] DAX ALLSELECTED: remove filtros de linha e coluna do visual, mantendo filtros externos
- [x] DAX CALCULATE: avalia expressão num contexto de filtro modificado
- [x] DAX CALCULATETABLE: avalia expressão de tabela num contexto de filtro modificado
- [x] DAX EARLIER: valor da coluna num nível externo de avaliação
- [x] DAX EARLIEST: valor da coluna no nível mais externo de avaliação
- [x] DAX FILTER: subconjunto da tabela que atende à condição
- [x] DAX FIRST: em cálculo visual, valor da primeira linha do eixo; atalho de INDEX(1)
- [x] DAX FIRSTNONBLANK: primeiro valor da coluna cuja expressão não é vazia
- [x] DAX FIRSTNONBLANKVALUE: primeiro resultado não vazio da expressão, na ordem da coluna
- [x] DAX INDEX: linha em posição absoluta dentro da partição ordenada
- [x] DAX KEEPFILTERS: soma o filtro ao contexto atual em vez de substituí-lo
- [x] DAX LAST: em cálculo visual, valor da última linha do eixo; atalho de INDEX(-1)
- [x] DAX LASTNONBLANK: último valor da coluna cuja expressão não é vazia
- [x] DAX LASTNONBLANKVALUE: último resultado não vazio da expressão, na ordem da coluna
- [x] DAX LOOKUP: em cálculo visual, busca valor na matriz visual com filtros, herdando o contexto atual
- [x] DAX LOOKUPVALUE: valor da linha que atende a um ou mais critérios de busca, com resultado alternativo
- [x] DAX LOOKUPWITHTOTALS: em cálculo visual, busca valor com filtros e trata o que não foi informado como total
- [x] DAX MATCHBY: nas funções de janela, define as colunas que identificam a linha atual
- [x] DAX MOVINGAVERAGE: em cálculo visual, média móvel ao longo do eixo
- [x] DAX NEXT: em cálculo visual, valor da linha seguinte; atalho de OFFSET(1)
- [x] DAX OFFSET: linha deslocada N posições antes ou depois da atual
- [x] DAX ORDERBY: define a ordem dentro da partição nas funções de janela
- [x] DAX PARTITIONBY: define as colunas que particionam a janela
- [x] DAX PREVIOUS: em cálculo visual, valor da linha anterior; atalho de OFFSET(-1)
- [x] DAX RANGE: em cálculo visual, intervalo de linhas relativo à atual; atalho de WINDOW
- [x] DAX RANK: posição da linha na partição, com empates
- [x] DAX REMOVEFILTERS: limpa filtros das tabelas ou colunas indicadas
- [x] DAX ROWNUMBER: posição única da linha na partição, sem empates
- [x] DAX RUNNINGSUM: em cálculo visual, soma acumulada ao longo do eixo
- [x] DAX SELECTEDVALUE: valor único filtrado da coluna, ou resultado alternativo
- [x] DAX WINDOW: várias linhas dentro de um intervalo absoluto ou relativo da partição

## DAX: financeiras

Fonte: https://learn.microsoft.com/en-us/dax/financial-functions-dax
- [x] DAX ACCRINT: juros acumulados de título com pagamento periódico
- [x] DAX ACCRINTM: juros acumulados de título que paga no vencimento
- [x] DAX AMORDEGRC: depreciação por período contábil com coeficiente conforme a vida útil
- [x] DAX AMORLINC: depreciação linear por período contábil
- [x] DAX COUPDAYBS: dias do início do período de cupom até a liquidação
- [x] DAX COUPDAYS: dias do período de cupom que contém a liquidação
- [x] DAX COUPDAYSNC: dias da liquidação até o próximo cupom
- [x] DAX COUPNCD: data do próximo cupom após a liquidação
- [x] DAX COUPNUM: número de cupons entre liquidação e vencimento, arredondado para cima
- [x] DAX COUPPCD: data do cupom anterior à liquidação
- [x] DAX CUMIPMT: juros acumulados de empréstimo entre dois períodos
- [x] DAX CUMPRINC: principal acumulado pago entre dois períodos
- [x] DAX DB: depreciação por saldo decrescente fixo
- [x] DAX DDB: depreciação por saldo decrescente duplo ou outro fator
- [x] DAX DISC: taxa de desconto de um título
- [x] DAX DOLLARDE: converte preço em fração para decimal
- [x] DAX DOLLARFR: converte preço decimal para fração
- [x] DAX DURATION: duração de Macaulay para valor de face 100
- [x] DAX EFFECT: taxa efetiva anual a partir da nominal
- [x] DAX FV: valor futuro com taxa constante
- [x] DAX INTRATE: taxa de juros de título totalmente investido
- [x] DAX IPMT: parcela de juros de um pagamento
- [x] DAX ISPMT: juros de um período com amortização constante
- [x] DAX MDURATION: duração modificada de Macaulay para valor de face 100
- [x] DAX NOMINAL: taxa nominal anual a partir da efetiva
- [x] DAX NPER: número de períodos de um investimento
- [x] DAX ODDFPRICE: preço por 100 de título com primeiro período irregular
- [x] DAX ODDFYIELD: rendimento de título com primeiro período irregular
- [x] DAX ODDLPRICE: preço por 100 de título com último período irregular
- [x] DAX ODDLYIELD: rendimento de título com último período irregular
- [x] DAX PDURATION: períodos necessários para atingir um valor
- [x] DAX PMT: pagamento constante de um empréstimo
- [x] DAX PPMT: parcela de principal de um pagamento
- [x] DAX PRICE: preço por 100 de título com juros periódicos
- [x] DAX PRICEDISC: preço por 100 de título com desconto
- [x] DAX PRICEMAT: preço por 100 de título que paga no vencimento
- [x] DAX PV: valor presente com taxa constante
- [x] DAX RATE: taxa por período de uma anuidade
- [x] DAX RECEIVED: valor recebido no vencimento de título totalmente investido
- [x] DAX RRI: taxa equivalente ao crescimento de um investimento
- [x] DAX SLN: depreciação linear de um período
- [x] DAX SYD: depreciação pela soma dos dígitos dos anos
- [x] DAX TBILLEQ: rendimento equivalente a título de letra do Tesouro
- [x] DAX TBILLPRICE: preço por 100 de letra do Tesouro
- [x] DAX TBILLYIELD: rendimento de letra do Tesouro
- [x] DAX VDB: depreciação de qualquer período, inclusive parcial, por saldo decrescente variável
- [x] DAX XIRR: taxa interna de retorno com datas irregulares
- [x] DAX XNPV: valor presente líquido com datas irregulares
- [x] DAX YIELD: rendimento de título com juros periódicos
- [x] DAX YIELDDISC: rendimento anual de título com desconto
- [x] DAX YIELDMAT: rendimento anual de título que paga no vencimento

## DAX: informação

Fonte: https://learn.microsoft.com/en-us/dax/information-functions-dax
- [x] DAX COLUMNSTATISTICS: tabela com estatísticas de cada coluna de cada tabela do modelo
- [x] DAX CONTAINS: verdadeiro se existir linha com os valores pedidos nas colunas
- [x] DAX CONTAINSROW: verdadeiro se a linha de valores existir na tabela
- [x] DAX CONTAINSSTRING: verdadeiro se um texto contém outro, sem diferenciar maiúsculas
- [x] DAX CONTAINSSTRINGEXACT: verdadeiro se um texto contém outro, diferenciando maiúsculas
- [~] DAX CUSTOMDATA: conteúdo da propriedade CustomData da conexão — sempre vazio: não há cadeia de conexão com esse dado
- [x] DAX HASONEFILTER: verdadeiro se há exatamente um valor filtrado diretamente
- [x] DAX HASONEVALUE: verdadeiro se o contexto deixou um só valor distinto
- [x] DAX ISAFTER: verdadeiro se a linha vem depois do ponto dado, como num Start At
- [x] DAX ISBLANK: testa vazio
- [x] DAX ISBOOLEAN: testa valor lógico; igual a ISLOGICAL
- [x] DAX ISCROSSFILTERED: testa se a coluna está filtrada direta ou indiretamente
- [~] DAX ISCURRENCY: testa decimal fixo; igual a ISDECIMAL — o motor guarda todo número como decimal: deduz do tipo da coluna, da conversão ou do valor
- [x] DAX ISDATETIME: testa data/hora
- [~] DAX ISDECIMAL: testa decimal fixo; igual a ISCURRENCY — o motor guarda todo número como decimal: deduz do tipo da coluna, da conversão ou do valor
- [~] DAX ISDOUBLE: testa ponto flutuante — o motor guarda todo número como decimal: deduz do tipo da coluna, da conversão ou do valor
- [x] DAX ISEMPTY: testa tabela vazia
- [x] DAX ISERROR: testa erro
- [x] DAX ISEVEN: testa número par
- [x] DAX ISFILTERED: testa se a coluna tem filtro direto
- [x] DAX ISINSCOPE: testa se a coluna é o nível atual da hierarquia
- [~] DAX ISINT64: testa inteiro; igual a ISINTEGER — o motor guarda todo número como decimal: deduz do tipo da coluna, da conversão ou do valor
- [~] DAX ISINTEGER: testa inteiro; igual a ISINT64 — o motor guarda todo número como decimal: deduz do tipo da coluna, da conversão ou do valor
- [x] DAX ISLOGICAL: testa valor lógico; igual a ISBOOLEAN
- [x] DAX ISNONTEXT: testa se não é texto; vazio conta como verdadeiro
- [x] DAX ISNUMBER: testa número; igual a ISNUMERIC
- [x] DAX ISNUMERIC: testa número; igual a ISNUMBER
- [x] DAX ISODD: testa número ímpar
- [x] DAX ISONORAFTER: testa se a linha está no ponto dado ou depois dele
- [x] DAX ISSELECTEDMEASURE: em item de cálculo, testa se a medida atual está na lista
- [x] DAX ISSTRING: testa texto; igual a ISTEXT
- [x] DAX ISSUBTOTAL: em SUMMARIZE, cria coluna que marca linhas de subtotal
- [x] DAX ISTEXT: testa texto; igual a ISSTRING
- [x] DAX NAMEOF: nome de tabela, coluna, medida ou calendário como texto
- [x] DAX NONVISUAL: em SUMMARIZECOLUMNS, marca filtro de valor como não visual
- [x] DAX SELECTEDMEASURE: em item de cálculo, referencia a medida atual
- [x] DAX SELECTEDMEASUREFORMATSTRING: em item de cálculo, devolve o formato da medida atual
- [x] DAX SELECTEDMEASURENAME: em item de cálculo, devolve o nome da medida atual
- [x] DAX TABLEOF: referência à tabela de uma coluna, medida ou calendário
- [~] DAX TEXTCONTAINS: testa busca de texto completo numa coluna — radicais simplificados em português e inglês, sem os outros idiomas
- [~] DAX TEXTSIMILARITY: nota de relevância entre texto da coluna e busca — radicais simplificados em português e inglês, sem os outros idiomas
- [x] DAX USERCULTURE: idioma/região do usuário atual
- [x] DAX USERNAME: domínio e nome do usuário da conexão
- [ ] DAX USEROBJECTID: ID de objeto ou SID do usuário atual
- [x] DAX USERPRINCIPALNAME: nome principal (UPN) do usuário, usado em segurança por linha

## DAX: lógicas

Fonte: https://learn.microsoft.com/en-us/dax/logical-functions-dax
- [x] DAX AND: verdadeiro se os dois argumentos forem verdadeiros
- [x] DAX BITAND: E bit a bit
- [x] DAX BITLSHIFT: desloca bits à esquerda
- [x] DAX BITOR: OU bit a bit
- [x] DAX BITRSHIFT: desloca bits à direita
- [x] DAX BITXOR: OU exclusivo bit a bit
- [x] DAX COALESCE: primeira expressão que não é vazia
- [x] DAX FALSE: valor falso
- [x] DAX IF: devolve um valor se a condição for verdadeira, outro se não
- [x] DAX IF.EAGER: como IF, mas avalia sempre os dois ramos
- [x] DAX IFERROR: devolve valor alternativo se a expressão der erro
- [x] DAX NOT: inverte valor lógico
- [x] DAX OR: verdadeiro se um dos dois argumentos for verdadeiro
- [x] DAX SWITCH: compara expressão com lista de valores e devolve o resultado correspondente, com padrão
- [x] DAX TRUE: valor verdadeiro

## DAX: matemáticas e trigonométricas

Fonte: https://learn.microsoft.com/en-us/dax/math-and-trig-functions-dax
- [x] DAX ABS: valor absoluto
- [x] DAX ACOS: arco cosseno
- [x] DAX ACOSH: arco cosseno hiperbólico
- [x] DAX ACOT: arco cotangente
- [x] DAX ACOTH: arco cotangente hiperbólico
- [x] DAX ASIN: arco seno
- [x] DAX ASINH: arco seno hiperbólico
- [x] DAX ATAN: arco tangente
- [x] DAX ATANH: arco tangente hiperbólico
- [x] DAX CEILING: arredonda para cima ao múltiplo de significância
- [x] DAX CONVERT: converte expressão para outro tipo de dado
- [x] DAX COS: cosseno
- [x] DAX COSH: cosseno hiperbólico
- [x] DAX COT: cotangente em radianos
- [x] DAX COTH: cotangente hiperbólica
- [x] DAX CURRENCY: converte para tipo moeda (decimal fixo)
- [x] DAX DEGREES: radianos para graus
- [x] DAX DIVIDE: divisão com resultado alternativo ou BLANK quando o divisor é zero
- [x] DAX EVEN: arredonda para cima ao par mais próximo
- [x] DAX EXP: e elevado ao número
- [x] DAX FACT: fatorial
- [x] DAX FLOOR: arredonda em direção a zero ao múltiplo de significância
- [x] DAX GCD: máximo divisor comum
- [x] DAX INT: arredonda para baixo ao inteiro
- [x] DAX ISO.CEILING: arredonda para cima ao múltiplo, seguindo a regra ISO
- [x] DAX LCM: mínimo múltiplo comum
- [x] DAX LN: logaritmo natural
- [x] DAX LOG: logaritmo na base indicada
- [x] DAX LOG10: logaritmo de base 10
- [x] DAX MOD: resto da divisão, com o sinal do divisor
- [x] DAX MROUND: arredonda ao múltiplo desejado
- [x] DAX ODD: arredonda para cima ao ímpar mais próximo
- [x] DAX PI: valor de pi com 15 dígitos
- [x] DAX POWER: potência
- [x] DAX QUOTIENT: parte inteira da divisão
- [x] DAX RADIANS: graus para radianos
- [x] DAX RAND: aleatório de 0 (incluído) a 1 (excluído)
- [x] DAX RANDBETWEEN: aleatório entre dois números
- [x] DAX ROUND: arredonda ao número de casas
- [x] DAX ROUNDDOWN: arredonda em direção a zero
- [x] DAX ROUNDUP: arredonda para longe de zero
- [x] DAX SIGN: sinal do número
- [x] DAX SIN: seno
- [x] DAX SINH: seno hiperbólico
- [x] DAX SQRT: raiz quadrada
- [x] DAX SQRTPI: raiz quadrada de número vezes pi
- [x] DAX TAN: tangente
- [x] DAX TANH: tangente hiperbólica
- [x] DAX TRUNC: remove a parte decimal

## DAX: outras, pai-filho e relações

Fonte: https://learn.microsoft.com/en-us/dax/other-functions-dax https://learn.microsoft.com/en-us/dax/parent-and-child-functions-dax https://learn.microsoft.com/en-us/dax/relationship-functions-dax
- [x] DAX BLANK: devolve vazio
- [~] DAX ERROR: gera erro com mensagem própria — existe; falta teste
- [x] DAX EVALUATEANDLOG: devolve o valor e o registra em log de avaliação, para depurar
- 2ª fase DAX EXTERNALMEASURE: chama medida definida em modelo remoto (depende de modelo publicado por outra pessoa)
- [x] DAX TOCSV: tabela como texto CSV
- [x] DAX TOJSON: tabela como texto JSON
- [x] DAX PATH: texto com os identificadores de todos os ancestrais do item
- [x] DAX PATHCONTAINS: testa se o item está no caminho
- [x] DAX PATHITEM: item na posição do caminho, da esquerda
- [x] DAX PATHITEMREVERSE: item na posição do caminho, contando do fim
- [x] DAX PATHLENGTH: número de níveis do caminho, incluindo o próprio item
- [x] DAX CROSSFILTER: muda a direção do filtro cruzado de uma relação dentro do cálculo
- [x] DAX RELATED: valor relacionado de outra tabela
- [x] DAX RELATEDTABLE: linhas relacionadas de outra tabela no contexto atual
- [x] DAX USERELATIONSHIP: ativa uma relação inativa só naquele cálculo

## DAX: estatísticas

Fonte: https://learn.microsoft.com/en-us/dax/statistical-functions-dax https://learn.microsoft.com/en-us/dax/samplecartesianpointsbycover-function-dax
- [x] DAX BETA.DIST: distribuição beta
- [x] DAX BETA.INV: inversa da beta acumulada
- [x] DAX CHISQ.DIST: distribuição qui-quadrado
- [x] DAX CHISQ.DIST.RT: cauda direita da qui-quadrado
- [x] DAX CHISQ.INV: inversa da cauda esquerda da qui-quadrado
- [x] DAX CHISQ.INV.RT: inversa da cauda direita da qui-quadrado
- [x] DAX COMBIN: número de combinações
- [x] DAX COMBINA: número de combinações com repetição
- [x] DAX CONFIDENCE.NORM: intervalo de confiança pela normal
- [x] DAX CONFIDENCE.T: intervalo de confiança pela t de Student
- [x] DAX EXPON.DIST: distribuição exponencial
- [x] DAX GEOMEAN: média geométrica da coluna
- [x] DAX GEOMEANX: média geométrica de expressão por linha
- [x] DAX LINEST: regressão linear por mínimos quadrados sobre colunas
- [x] DAX LINESTX: regressão linear por mínimos quadrados sobre expressões por linha
- [x] DAX MEDIAN: mediana da coluna
- [x] DAX MEDIANX: mediana de expressão por linha
- [x] DAX NORM.DIST: distribuição normal com média e desvio dados
- [x] DAX NORM.INV: inversa da normal acumulada
- [x] DAX NORM.S.DIST: normal padrão
- [x] DAX NORM.S.INV: inversa da normal padrão acumulada
- [x] DAX PERCENTILE.EXC: percentil k da coluna, extremos excluídos
- [x] DAX PERCENTILE.INC: percentil k da coluna, extremos incluídos
- [x] DAX PERCENTILEX.EXC: percentil exclusivo de expressão por linha
- [x] DAX PERCENTILEX.INC: percentil inclusivo de expressão por linha
- [x] DAX PERMUT: número de permutações
- [x] DAX POISSON.DIST: distribuição de Poisson
- [x] DAX RANK.EQ: posição de um número numa coluna
- [x] DAX RANKX: posição de uma expressão entre as linhas da tabela, com ordem e regra de empate
- [x] DAX SAMPLE: amostra de N linhas da tabela
- [x] DAX SAMPLECARTESIANPOINTSBYCOVER: amostra de pontos XY sem os sobrepostos, usada em dispersão densa
- [x] DAX STDEV.P: desvio padrão da população
- [x] DAX STDEV.S: desvio padrão da amostra
- [x] DAX STDEVX.P: desvio padrão populacional de expressão por linha
- [x] DAX STDEVX.S: desvio padrão amostral de expressão por linha
- [x] DAX T.DIST: t de Student, cauda esquerda
- [x] DAX T.DIST.2T: t de Student bicaudal
- [x] DAX T.DIST.RT: t de Student, cauda direita
- [x] DAX T.INV: inversa da t, cauda esquerda
- [x] DAX T.INV.2T: inversa bicaudal da t
- [x] DAX VAR.P: variância da população
- [x] DAX VAR.S: variância da amostra
- [x] DAX VARX.P: variância populacional de expressão por linha
- [x] DAX VARX.S: variância amostral de expressão por linha

## DAX: manipulação de tabelas

Fonte: https://learn.microsoft.com/en-us/dax/table-manipulation-functions-dax
- [x] DAX ADDCOLUMNS: acrescenta colunas calculadas a uma tabela
- [x] DAX ADDMISSINGITEMS: acrescenta combinações de itens que não existem na tabela
- [x] DAX CROSSJOIN: produto cartesiano das tabelas
- [x] DAX CURRENTGROUP: linhas do grupo atual dentro de GROUPBY
- [x] DAX DATATABLE: declara tabela com tipos e valores em linha
- [x] DAX DETAILROWS: avalia a expressão de linhas de detalhe de uma medida
- [x] DAX DISTINCT (coluna): valores distintos de uma coluna
- [x] DAX DISTINCT (tabela): tabela sem linhas repetidas
- [x] DAX EXCEPT: linhas de uma tabela que não estão na outra
- [x] DAX FILTERS: valores aplicados diretamente como filtro na coluna
- [x] DAX GENERATE: combina cada linha da tabela 1 com a tabela 2 avaliada naquele contexto, sem linhas vazias
- [x] DAX GENERATEALL: como GENERATE, mantendo linhas sem correspondência
- [x] DAX GENERATESERIES: tabela de uma coluna com sequência aritmética (início, fim, passo)
- [x] DAX GROUPBY: agrupa sem CALCULATE implícito, para agregações sobre resultados
- [x] DAX IGNORE: em SUMMARIZECOLUMNS, tira expressões do teste de vazio
- [x] DAX INTERSECT: linhas comuns às duas tabelas, mantendo repetidas
- [x] DAX NATURALINNERJOIN: junção interna por colunas de mesmo nome/linhagem
- [x] DAX NATURALLEFTOUTERJOIN: junção externa à esquerda por colunas comuns
- [x] DAX ROLLUP: acrescenta linhas de subtotal em SUMMARIZE
- [x] DAX ROLLUPADDISSUBTOTAL: acrescenta subtotais e coluna indicadora em SUMMARIZECOLUMNS
- [x] DAX ROLLUPGROUP: trata várias colunas como um só grupo de subtotal
- [x] DAX ROLLUPISSUBTOTAL: liga grupos de subtotal à coluna indicadora em ADDMISSINGITEMS
- [~] DAX ROW: tabela de uma linha com as expressões dadas — existe; falta teste
- [x] DAX SELECTCOLUMNS: tabela só com as colunas/expressões escolhidas
- [x] DAX SUBSTITUTEWITHINDEX: semijunção à esquerda trocando colunas comuns por índice
- [x] DAX SUMMARIZE: resumo por grupos com totais
- [x] DAX SUMMARIZECOLUMNS: resumo por grupos com filtros e subtotais; base das consultas dos visuais
- [x] DAX TOPN: N primeiras linhas conforme a ordenação
- [x] DAX TREATAS: aplica uma tabela como filtro em colunas de tabela não relacionada
- [x] DAX UNION: empilha tabelas
- [x] DAX VALUES: valores distintos da coluna ou linhas da tabela, incluindo a linha vazia de relação

## DAX: texto

Fonte: https://learn.microsoft.com/en-us/dax/text-functions-dax
- [x] DAX COMBINEVALUES: junta valores com delimitador, útil em chaves compostas de DirectQuery
- [x] DAX CONCATENATE: junta dois textos
- [x] DAX CONCATENATEX: junta o resultado de expressão por linha, com delimitador e ordem
- [x] DAX EXACT: compara textos diferenciando maiúsculas
- [x] DAX FIND: posição de um texto em outro, diferenciando maiúsculas
- [x] DAX FIXED: arredonda número e devolve texto, com ou sem separador de milhar
- [x] DAX FORMAT: converte valor em texto conforme máscara e, opcionalmente, idioma
- [x] DAX LEFT: primeiros N caracteres
- [x] DAX LEN: quantidade de caracteres
- [x] DAX LOWER: minúsculas
- [x] DAX MID: trecho a partir da posição com tamanho dado
- [x] DAX REPLACE: troca trecho por posição e quantidade de caracteres
- [x] DAX REPT: repete texto N vezes
- [x] DAX RIGHT: últimos N caracteres
- [x] DAX SEARCH: posição de um texto em outro, sem diferenciar maiúsculas
- [x] DAX SUBSTITUTE: troca um texto por outro
- [x] DAX TRIM: tira espaços sobrando, deixando um entre palavras
- [x] DAX UNICHAR: caractere Unicode do código dado
- [x] DAX UNICODE: código do primeiro caractere
- [x] DAX UPPER: maiúsculas
- [x] DAX VALUE: converte texto em número

## DAX: inteligência de tempo

Fonte: https://learn.microsoft.com/en-us/dax/time-intelligence-functions-dax
- [~] DAX CLOSINGBALANCEWEEK: expressão no último dia da semana do contexto — semana sempre de domingo a sábado, sem calendário próprio
- [x] DAX CLOSINGBALANCEMONTH: expressão no último dia do mês
- [x] DAX CLOSINGBALANCEQUARTER: expressão no último dia do trimestre
- [x] DAX CLOSINGBALANCEYEAR: expressão no último dia do ano
- [x] DAX DATEADD: datas do contexto deslocadas N intervalos para frente ou para trás
- [x] DAX DATESBETWEEN: datas entre início e fim
- [x] DAX DATESINPERIOD: datas a partir de um início, por N intervalos de dia, mês, trimestre ou ano
- [~] DAX DATESWTD: datas da semana até a data — semana sempre de domingo a sábado, sem calendário próprio
- [x] DAX DATESMTD: datas do mês até a data
- [x] DAX DATESQTD: datas do trimestre até a data
- [x] DAX DATESYTD: datas do ano até a data, com fim de ano fiscal opcional
- [~] DAX ENDOFWEEK: último dia da semana do contexto — semana sempre de domingo a sábado, sem calendário próprio
- [x] DAX ENDOFMONTH: último dia do mês do contexto
- [x] DAX ENDOFQUARTER: último dia do trimestre do contexto
- [x] DAX ENDOFYEAR: último dia do ano do contexto
- [x] DAX FIRSTDATE: primeira data do contexto
- [x] DAX LASTDATE: última data do contexto
- [x] DAX NEXTDAY: datas do dia seguinte
- [~] DAX NEXTWEEK: datas da semana seguinte — semana sempre de domingo a sábado, sem calendário próprio
- [x] DAX NEXTMONTH: datas do mês seguinte
- [x] DAX NEXTQUARTER: datas do trimestre seguinte
- [x] DAX NEXTYEAR: datas do ano seguinte
- [~] DAX OPENINGBALANCEWEEK: expressão na primeira data da semana — semana sempre de domingo a sábado, sem calendário próprio
- [x] DAX OPENINGBALANCEMONTH: expressão na primeira data do mês
- [x] DAX OPENINGBALANCEQUARTER: expressão na primeira data do trimestre
- [x] DAX OPENINGBALANCEYEAR: expressão na primeira data do ano
- [x] DAX PARALLELPERIOD: período inteiro paralelo, deslocado N intervalos
- [x] DAX PREVIOUSDAY: datas do dia anterior
- [~] DAX PREVIOUSWEEK: datas da semana anterior — semana sempre de domingo a sábado, sem calendário próprio
- [x] DAX PREVIOUSMONTH: datas do mês anterior
- [x] DAX PREVIOUSQUARTER: datas do trimestre anterior
- [x] DAX PREVIOUSYEAR: datas do ano anterior
- [x] DAX SAMEPERIODLASTYEAR: mesmas datas um ano antes
- [~] DAX STARTOFWEEK: primeiro dia da semana do contexto — semana sempre de domingo a sábado, sem calendário próprio
- [x] DAX STARTOFMONTH: primeiro dia do mês do contexto
- [x] DAX STARTOFQUARTER: primeiro dia do trimestre do contexto
- [x] DAX STARTOFYEAR: primeiro dia do ano do contexto
- [~] DAX TOTALWTD: total acumulado da semana até a data — semana sempre de domingo a sábado, sem calendário próprio
- [x] DAX TOTALMTD: total acumulado do mês até a data
- [x] DAX TOTALQTD: total acumulado do trimestre até a data
- [x] DAX TOTALYTD: total acumulado do ano até a data

## DAX: metadados do modelo (INFO)

Fonte: https://learn.microsoft.com/en-us/dax/info-functions-dax
- [x] DAX INFO.VIEW.COLUMNS: tabela com colunas do modelo com nomes legíveis; pode alimentar tabela calculada
- [x] DAX INFO.VIEW.MEASURES: tabela com medidas com nome, fórmula e formato; pode alimentar tabela calculada
- [x] DAX INFO.VIEW.RELATIONSHIPS: tabela com relações com tabelas, colunas, cardinalidade e direção; pode alimentar tabela calculada
- [x] DAX INFO.VIEW.TABLES: tabela com tabelas com descrição, modo de armazenamento e se está oculta; pode alimentar tabela calculada
- [~] DAX INFO.ALTERNATEOFDEFINITIONS: tabela com definições de coluna alternativa usadas em agregações — responde com o esquema certo, mas o modelo ainda não tem onde criar esse objeto
- [x] DAX INFO.ANNOTATIONS: tabela com anotações do modelo
- [x] DAX INFO.ATTRIBUTEHIERARCHIES: tabela com hierarquias de atributo
- [x] DAX INFO.ATTRIBUTEHIERARCHYSTORAGES: tabela com armazenamento das hierarquias de atributo
- [x] DAX INFO.CALCDEPENDENCY: tabela com dependências de cálculo de uma consulta ou objeto
- [x] DAX INFO.CALCULATIONGROUPS: tabela com grupos de cálculo
- [x] DAX INFO.CALCULATIONITEMS: tabela com itens de cálculo
- [~] DAX INFO.CALENDARCOLUMNGROUPS: tabela com grupos de colunas dos calendários — responde com o esquema certo, mas o modelo ainda não tem onde criar esse objeto
- [~] DAX INFO.CALENDARCOLUMNREFERENCES: tabela com referências de colunas dos calendários — responde com o esquema certo, mas o modelo ainda não tem onde criar esse objeto
- [~] DAX INFO.CALENDARS: tabela com calendários do modelo — responde com o esquema certo, mas o modelo ainda não tem onde criar esse objeto
- [x] DAX INFO.CATALOGS: tabela com catálogos (bancos) disponíveis
- [x] DAX INFO.CHANGEDPROPERTIES: tabela com propriedades alteradas de objetos vindos de fora
- [x] DAX INFO.COLUMNPARTITIONSTORAGES: tabela com armazenamento de coluna por partição
- [x] DAX INFO.COLUMNPERMISSIONS: tabela com permissões por coluna (segurança de objeto)
- [x] DAX INFO.COLUMNS: tabela com colunas, no esquema interno
- [x] DAX INFO.COLUMNSTORAGES: tabela com armazenamento das colunas
- [x] DAX INFO.CSDLMETADATA: tabela com metadados do banco em XML
- [x] DAX INFO.CULTURES: tabela com idiomas/culturas do modelo
- [x] DAX INFO.DATACOVERAGEDEFINITIONS: tabela com definições de cobertura de dados das partições
- [x] DAX INFO.DATASOURCES: tabela com fontes de dados
- [x] DAX INFO.DELTATABLEMETADATASTORAGES: tabela com metadados de tabelas Delta
- [x] DAX INFO.DEPENDENCIES: tabela com dependências de cálculo
- [x] DAX INFO.DETAILROWSDEFINITIONS: tabela com expressões de linhas de detalhe
- [x] DAX INFO.DICTIONARYSTORAGES: tabela com dicionários e compressão
- [x] DAX INFO.EXCLUDEDARTIFACTS: tabela com artefatos excluídos
- [x] DAX INFO.EXPRESSIONS: tabela com expressões compartilhadas (M e parâmetros)
- [x] DAX INFO.EXTENDEDPROPERTIES: tabela com propriedades estendidas
- [x] DAX INFO.FORMATSTRINGDEFINITIONS: tabela com definições de formato dinâmico
- [x] DAX INFO.FUNCTIONS: tabela com funções DAX disponíveis no motor
- [x] DAX INFO.GENERALSEGMENTMAPSEGMENTMETADATASTORAGES: tabela com metadados do mapa geral de segmentos
- [x] DAX INFO.GROUPBYCOLUMNS: tabela com colunas de agrupamento
- [x] DAX INFO.HIERARCHIES: tabela com hierarquias
- [x] DAX INFO.HIERARCHYSTORAGES: tabela com armazenamento das hierarquias
- [~] DAX INFO.KPIS: tabela com indicadores KPI — responde com o esquema certo, mas o modelo ainda não tem onde criar esse objeto
- [x] DAX INFO.LEVELS: tabela com níveis das hierarquias
- [x] DAX INFO.LINGUISTICMETADATA: tabela com esquema linguístico das perguntas em linguagem natural
- [x] DAX INFO.MEASURES: tabela com medidas, no esquema interno
- [x] DAX INFO.MODEL: tabela com propriedades do modelo
- [~] DAX INFO.OBJECTTRANSLATIONS: tabela com traduções dos objetos — responde com o esquema certo, mas o modelo ainda não tem onde criar esse objeto
- [x] DAX INFO.PARQUETFILESTORAGES: tabela com arquivos Parquet usados
- [x] DAX INFO.PARTITIONS: tabela com partições das tabelas
- [x] DAX INFO.PARTITIONSTORAGES: tabela com armazenamento das partições
- [~] DAX INFO.PERSPECTIVECOLUMNS: tabela com colunas das perspectivas — responde com o esquema certo, mas o modelo ainda não tem onde criar esse objeto
- [~] DAX INFO.PERSPECTIVEHIERARCHIES: tabela com hierarquias das perspectivas — responde com o esquema certo, mas o modelo ainda não tem onde criar esse objeto
- [~] DAX INFO.PERSPECTIVEMEASURES: tabela com medidas das perspectivas — responde com o esquema certo, mas o modelo ainda não tem onde criar esse objeto
- [~] DAX INFO.PERSPECTIVES: tabela com perspectivas — responde com o esquema certo, mas o modelo ainda não tem onde criar esse objeto
- [~] DAX INFO.PERSPECTIVETABLES: tabela com tabelas das perspectivas — responde com o esquema certo, mas o modelo ainda não tem onde criar esse objeto
- [x] DAX INFO.PROPERTIES: tabela com propriedades do motor
- [x] DAX INFO.QUERYGROUPS: tabela com grupos de consultas
- [~] DAX INFO.REFRESHPOLICIES: tabela com políticas de atualização incremental — responde com o esquema certo, mas o modelo ainda não tem onde criar esse objeto
- [x] DAX INFO.RELATEDCOLUMNDETAILS: tabela com detalhes de coluna relacionada
- [x] DAX INFO.RELATIONSHIPINDEXSTORAGES: tabela com índices das relações
- [x] DAX INFO.RELATIONSHIPS: tabela com relações, no esquema interno
- [x] DAX INFO.RELATIONSHIPSTORAGES: tabela com armazenamento das relações
- [x] DAX INFO.ROLEMEMBERSHIPS: tabela com membros das funções de segurança
- [x] DAX INFO.ROLES: tabela com funções de segurança
- [x] DAX INFO.SEGMENTMAPSTORAGES: tabela com mapas de segmentos
- [x] DAX INFO.SEGMENTSTORAGES: tabela com segmentos de dados
- [x] DAX INFO.STORAGEFILES: tabela com arquivos de armazenamento
- [x] DAX INFO.STORAGEFOLDERS: tabela com pastas de armazenamento
- [x] DAX INFO.STORAGETABLECOLUMNS: tabela com estatísticas das colunas em memória
- [x] DAX INFO.STORAGETABLECOLUMNSEGMENTS: tabela com segmentos das colunas em memória
- [x] DAX INFO.STORAGETABLES: tabela com estatísticas das tabelas em memória
- [x] DAX INFO.TABLEPERMISSIONS: tabela com filtros de linha por função
- [x] DAX INFO.TABLES: tabela com tabelas, no esquema interno
- [x] DAX INFO.TABLESTORAGES: tabela com armazenamento das tabelas
- [x] DAX INFO.USERDEFINEDFUNCTIONS: tabela com funções DAX criadas pelo usuário
- [x] DAX INFO.VARIATIONS: tabela com variações de coluna (hierarquia de data automática)

## DAX: consultas, funções do usuário e cálculos visuais

Fonte: https://learn.microsoft.com/en-us/dax/statements-dax https://learn.microsoft.com/en-us/dax/dax-queries https://learn.microsoft.com/en-us/power-bi/transform-model/dax-query-view https://learn.microsoft.com/en-us/power-bi/transform-model/desktop-user-defined-functions-overview https://learn.microsoft.com/en-us/power-bi/transform-model/desktop-visual-calculations-overview https://learn.microsoft.com/en-us/power-bi/transform-model/desktop-visual-calculations-create
- [x] Instrução EVALUATE: devolve uma expressão de tabela; é a única parte obrigatória de uma consulta DAX; aceita medida entre chaves
- [x] Vários EVALUATE: uma consulta pode devolver vários resultados, escolhidos numa lista
- [x] Instrução DEFINE: declara entidades (medida, variável, tabela, coluna, função) válidas só na consulta
- [x] Instrução MEASURE: cria medida com escopo de consulta dentro de DEFINE
- [x] Instrução FUNCTION: declara função do usuário dentro de DEFINE
- [x] Instrução ORDER BY: ordena o resultado, crescente ou decrescente
- [x] Instrução START AT: começa o resultado ordenado num valor
- [x] Variáveis VAR / RETURN: guardam resultado com nome, calculado uma vez, para usar na expressão
- [x] Modo de consulta DAX: tela com editor, guia de consultas, grade de resultado e painel de dados
- [x] Formatar consulta DAX: indenta e põe funções em maiúsculas; Shift+Alt+F
- [x] Comentar/descomentar consulta DAX: põe ou tira `//` nas linhas; Ctrl+/
- [x] Localizar na consulta DAX: Ctrl+F com maiúsculas, palavra inteira, expressão regular e todas as ocorrências
- [x] Substituir na consulta DAX: Ctrl+H, uma a uma ou todas, com opção de preservar maiúsculas
- [ ] Paleta de comandos da consulta DAX: busca ações do editor; Ctrl+Alt+P
- [~] Executar e cancelar consulta DAX: roda tudo ou só as linhas marcadas e permite parar no meio — para de esperar o resultado, mas o cálculo termina no servidor; roda só as linhas marcadas
- [x] Atualizar modelo com alterações: grava no modelo as medidas de DEFINE MEASURE, criando ou sobrescrevendo
- [x] CodeLens de medida: link acima da medida para adicionar ou sobrescrever só aquela no modelo
- [x] Autocompletar DAX: sugestões enquanto digita; Enter ou Tab aceita, Esc fecha
- [~] Passar o mouse na medida: mostra fórmula, nome e descrição — na consulta mostra pela posição do cursor, não do mouse; falta teste
- [x] Lâmpada de ações rápidas DAX: cria DEFINE da medida, com ou sem as medidas que ela referencia
- [x] Descrição de medida por `///`: comentário triplo acima da medida vira a descrição salva no modelo
- [~] Grade de resultados DAX: copia como tabela com cabeçalho, redimensiona, ordena e filtra linhas já devolvidas — copia, ordena e filtra; não redimensiona colunas
- [x] Erro de consulta DAX: mostra linha e coluna do erro e permite copiar a mensagem
- [x] Guias de consulta DAX: várias consultas em guias com nome, salvas no arquivo; em projeto viram arquivos .dax na pasta DAXQueries
- [x] Consulta rápida "definir todas as medidas do modelo": gera consulta com todas as fórmulas
- [x] Consulta rápida "definir nova medida": gera bloco pronto para criar medida
- [x] Consulta rápida "100 primeiras linhas": lista a tabela com colunas uma por linha e ORDER BY
- [x] Consulta rápida "estatísticas de coluna": mínimo, máximo, média, contagem e outras, conforme o tipo
- [x] Consulta rápida "definir medidas da tabela": gera as medidas de uma tabela
- [x] Consulta rápida "prévia de dados": valores distintos da coluna
- [x] Consulta rápida "avaliar medida": mostra o resultado, com espaço para agrupar
- [x] Consulta rápida "definir com referências e avaliar": traz a medida e todas as que ela usa
- [x] Função DAX do usuário (UDF): lógica com parâmetros salva no modelo e usada em medidas, colunas, visuais e outras funções
- [~] Tipos de parâmetro de UDF: AnyVal, Scalar, Table, AnyRef, CalendarRef, ColumnRef, MeasureRef, TableRef — todos menos CalendarRef, que depende de calendários no modelo
- [x] Subtipos de parâmetro de UDF: Variant, Int64, Decimal, Double, String, DateTime, Boolean, Numeric
- [x] Modo de parâmetro de UDF: `val` calcula antes, `expr` calcula dentro da função
- [~] Gerenciar UDFs: nó Funções no explorador de modelo; em projeto ficam em functions.tmdl — na lista de Funções e no Explorador; não há projeto em pastas
- [x] Novo cálculo visual: fórmula DAX guardada no próprio visual, sobre os dados já agregados dele
- [x] Janela de cálculo visual: prévia do visual, barra de fórmulas e matriz com os resultados ao digitar
- [x] Ocultar campo no cálculo visual: campo segue disponível na fórmula e some do visual
- [~] Eixo do cálculo visual (Axis): ROWS, COLUMNS e ROWPAGES (múltiplos pequenos), sozinhos ou combinados em qualquer ordem — sem ROWPAGES, porque ainda não há múltiplos pequenos
- [~] Reinício do cálculo visual (Reset): número positivo é nível absoluto, negativo é relativo, coluna, ou HIGHESTPARENT, LOWESTPARENT, NONE — nível, coluna, HIGHESTPARENT, LOWESTPARENT e NONE; com dois eixos juntos o reinício não foi testado
- [x] DAX COLLAPSE: em cálculo visual, avalia num nível acima do eixo, ex.: percentual do pai
- [x] DAX COLLAPSEALL: em cálculo visual, avalia no total do eixo, ex.: percentual do total
- [x] DAX EXPAND: em cálculo visual, avalia num nível abaixo do eixo
- [x] DAX EXPANDALL: em cálculo visual, avalia no nível das folhas do eixo
- [x] DAX ISATLEVEL: em cálculo visual, informa se a coluna está presente no nível atual
- [x] Modelos de cálculo visual: soma acumulada, média móvel, percentual do pai, do total, média dos filhos, contra anterior, próximo, primeiro e último, busca com e sem totais
- [x] Seletor de parâmetros do cálculo visual: lista valores válidos com Ctrl+Espaço
- [x] Formato do cálculo visual: tipo de dado e formato próprios, só no visual
- [ ] Cor por cálculo visual: devolve código hexadecimal e alimenta formatação condicional

## Tela inicial, faixas de opções e painéis

Fonte: https://learn.microsoft.com/en-us/power-bi/create-reports/desktop-home https://learn.microsoft.com/en-us/power-bi/create-reports/desktop-ribbon https://learn.microsoft.com/en-us/power-bi/create-reports/desktop-report-view https://learn.microsoft.com/en-us/power-bi/create-reports/power-bi-dark-mode https://learn.microsoft.com/en-us/power-bi/create-reports/power-bi-on-object-interaction https://learn.microsoft.com/en-us/power-bi/create-reports/desktop-optimize-ribbon
- [x] Tela inicial: ponto único para criar, abrir e achar relatórios
- [x] Novo relatório na tela inicial: abre tela em branco para começar
- [~] Recomendados na tela inicial: arquivos vistos ou editados há pouco; seção recolhível — lista única, sem separar
- [~] Lista Recentes: nome, local e data da última abertura de cada arquivo — lista única, sem separar
- 2ª fase Compartilhados comigo na tela inicial: lista arquivos de colegas (arquivos de outras pessoas)
- [x] Modo de exibição de relatório: tela de desenho com páginas, visuais e painéis
- [x] Modo de exibição de tabela: grade com os dados já carregados, linha a linha
- [x] Modo de exibição de modelo: diagrama de tabelas e relações
- [x] Trocar de modo: ícones na barra lateral esquerda
- [x] Pesquisa na faixa de opções: acha comandos conforme digita e mostra ajuda
- [~] Faixa dinâmica: mostra só os comandos válidos para o que está selecionado — desativa o botão em vez de esconder
- [x] Recolher faixa de opções: vira uma linha única que continua contextual
- [x] Dicas de tecla: Alt mostra letras para acionar botões pelo teclado
- [~] Galeria de visuais na faixa: insere visual direto da faixa Inserir — a galeria fica no painel
- [~] Guia Ferramentas de medida: tabela inicial, formato e categoria da medida selecionada — só o formato
- [~] Guia Ferramentas de coluna: tipo, formato, categoria, resumo, classificar por coluna e grupos — falta tipo, categoria e grupos
- [ ] Guia Ferramentas de tabela: relações, data, calendário e ações da tabela
- [x] Guia Design: galeria de temas e atalhos de página
- [x] Guia Otimizar: pausa consultas, atualiza visuais e abre analisador de desempenho
- [x] Pausar visuais: nenhuma consulta é enviada enquanto se edita; visual fica com aviso de alteração pendente
- [x] Atualizar um só visual pausado: botão no aviso do visual, mantendo os demais parados
- [x] Atualizar visuais: reconsulta todos os visuais do relatório
- [x] Retomar consultas: sai da pausa e atualiza tudo
- [x] Painel Dados: lista tabelas, campos, medidas, hierarquias e pastas, com pesquisa
- [~] Ícones do painel Dados: diferenciam pasta, número, coluna calculada, medida, grupo de medidas, KPI e hierarquia — sem ícones de pasta e hierarquia
- [x] Painel Criar visual: escolhe o tipo e os campos do visual
- [~] Painel Formatar: opções do visual ou da página, com busca — sem busca nem opções da página
- [~] Alternador de painéis: troca ou empilha os painéis à direita — painéis lado a lado, sem alternar
- [~] Abrir sempre novo painel: opção que põe painéis lado a lado em vez de trocar — painéis lado a lado, sem alternar
- [ ] Interação no objeto: formata clicando no próprio elemento do visual
- [ ] Modo de formatação no visual: duplo clique muda a borda para azul e ativa seleção de partes
- [ ] Minibarra de ferramentas: ao clicar direito numa parte do visual, traz formatação rápida
- [ ] Editar título no visual: duplo clique no título ou rótulo e digitar
- [ ] Sugerir um tipo: escolhe o tipo de visual conforme os campos adicionados; desliga ao escolher à mão
- [x] Adicionar vários campos de uma vez: lista de dados com caixas de seleção
- [x] Tema claro do aplicativo: texto escuro em fundo claro
- [x] Tema escuro do aplicativo: texto claro em fundo escuro, sem mudar o relatório
- [x] Tema padrão do sistema: segue o Windows
- [x] Nova página: botão + ou Inserir; em branco ou cópia da atual
- [x] Excluir página: x na guia; remove os visuais junto
- [x] Ocultar página: some na leitura, continua acessível por detalhamento; não é medida de segurança
- [~] Copiar visual entre relatórios: Ctrl+C e Ctrl+V levando a formatação própria; avisa campos que faltam — entre relatórios sem teste nem aviso de campo
- [~] Copiar todos os visuais da página: seleciona tudo e cola em outro arquivo — entre relatórios sem teste nem aviso de campo

## Modelo: tabelas, colunas, medidas e tipos

Fonte: https://learn.microsoft.com/en-us/power-bi/transform-model/desktop-data-view https://learn.microsoft.com/en-us/power-bi/transform-model/desktop-data-types https://learn.microsoft.com/en-us/power-bi/transform-model/desktop-measures https://learn.microsoft.com/en-us/power-bi/transform-model/desktop-data-categorization https://learn.microsoft.com/en-us/power-bi/create-reports/desktop-sort-by-column https://learn.microsoft.com/en-us/power-bi/create-reports/desktop-grouping-and-binning https://learn.microsoft.com/en-us/power-bi/transform-model/model-explorer https://learn.microsoft.com/en-us/power-bi/transform-model/desktop-modeling-view
- [~] Filtrar no modo de tabela: escolhe valores ou filtro avançado por coluna, sem mudar o modelo — só a busca
- [x] Ordenar no modo de tabela: crescente ou decrescente por coluna, só para inspecionar
- [ ] Copiar no modo de tabela: célula, coluna inteira ou tabela inteira
- [x] Nova medida: fórmula DAX calculada na hora conforme o contexto
- [x] Medida implícita: soma, média, mínimo, máximo ou contagem automática ao arrastar uma coluna
- [x] Desencorajar medidas implícitas: propriedade do modelo que tira o somatório e obriga a usar medidas
- [x] Nova coluna calculada: DAX por linha, gravada no modelo e recalculada na atualização
- [x] Nova tabela calculada: tabela gerada por expressão DAX
- [x] Barra de fórmulas: edição de DAX com autocompletar e erros apontados
- [x] Tabela inicial da medida: muda a tabela em que ela aparece
- [x] Pasta de exibição: agrupa campos; `\` cria subpasta e `;` põe o campo em mais de uma pasta
- [x] Tabela só de medidas: tabela com todas as colunas ocultas sobe para o topo do painel Dados
- [x] Ocultar tabela, coluna ou medida: some do painel de relatório e continua usável em fórmulas
- [x] Descrição de campo: texto mostrado ao passar o mouse
- [~] Sinônimos de campo: nomes alternativos para perguntas em linguagem natural — gravados, mas as perguntas em linguagem natural ainda não usam
- [x] Tipo número decimal: ponto flutuante de 64 bits, 15 dígitos de precisão
- [~] Tipo decimal fixo: 4 casas e 19 dígitos, até 922.337.203.685.477,5807 — sem limite de 4 casas
- [x] Tipo número inteiro: 64 bits; visuais mostram com exatidão até 9.007.199.254.740.991
- [~] Tipo data/hora: data com hora — existe; falta teste
- [x] Tipo data: só a data
- [ ] Tipo hora: só a hora
- [x] Tipo texto: cadeia Unicode; comparação do modelo não diferencia maiúsculas
- [~] Tipo verdadeiro/falso: lógico — existe; falta teste
- [ ] Tipo binário: só no editor de consultas; precisa ser convertido antes de carregar
- [ ] Tipos só do editor de consultas: data/hora/fuso vira data/hora e duração vira decimal ao carregar
- [~] Categoria de dados: marca a coluna como lugar (endereço, cidade, CEP, estado, país, latitude, longitude), URL da Web, URL de imagem ou código de barras — gravada; mapas e links ainda não usam
- [~] Medida como link: medida com categoria URL da Web vira link que muda com o contexto — a categoria é gravada; o link ainda não abre
- [x] Classificar por coluna: ordena texto por outra coluna de mesma granularidade, ex.: mês pelo número
- [x] Resumo padrão da coluna: soma, média, mínimo, máximo, contagem, contagem distinta ou não resumir
- [x] Agrupar valores: junta itens em grupos com nome e grupo Outros; vira novo campo
- [x] Editar grupos: caixa com valores não agrupados, renomear, agrupar e desagrupar
- [x] Compartimentalização (bins): cria faixas de tamanho fixo ou por número de faixas para número e data; não vale para medidas
- [ ] Importar KPIs do Excel: traz valor, meta e status de modelo Power Pivot
- [ ] Vários diagramas: guias com só parte das tabelas do modelo
- [ ] Adicionar tabelas relacionadas ao diagrama: traz as ligadas à tabela ou ao layout
- [ ] Propriedades em lote: Ctrl seleciona várias tabelas ou campos e muda tudo junto
- [~] Explorador de modelo: árvore com contagem e busca de tabelas, medidas, relações, funções, perspectivas, culturas e grupos de cálculo — sem perspectivas e culturas, que ainda não existem
- [ ] Traduções do modelo (culturas): nomes e descrições por idioma
- [ ] Perspectivas: subconjuntos de tabelas, colunas e medidas para personalização
- [ ] Comportamento de filtro de valor: automático, independente ou combinado para colunas da mesma tabela

## Modelo: relações, hierarquias e armazenamento

Fonte: https://learn.microsoft.com/en-us/power-bi/transform-model/desktop-create-and-manage-relationships https://learn.microsoft.com/en-us/power-bi/transform-model/desktop-relationships-understand https://learn.microsoft.com/en-us/power-bi/transform-model/desktop-storage-mode https://learn.microsoft.com/en-us/power-bi/transform-model/desktop-composite-models https://learn.microsoft.com/en-us/power-bi/transform-model/aggregations-advanced
- [x] Detecção automática de relações: ao carregar tabelas, liga colunas pelo nome quando há confiança alta
- [x] Gerenciar relações: lista com novo, editar, excluir e detectar automaticamente
- [~] Criar relação por arraste: solta uma coluna sobre a outra no diagrama — o teste só abre a janela
- [~] Editor de relação: escolhe tabelas e colunas com prévia e valida cardinalidade — sem prévia dos dados
- [ ] Editar relação no painel de propriedades: sem prévia nem consulta, só valida ao aplicar
- [ ] Editar várias relações juntas: Ctrl nas linhas e aplicar em uma só operação
- [x] Excluir relação: tecla Delete com confirmação
- [x] Cardinalidade muitos para um: tipo mais comum, chave única em um lado
- [x] Cardinalidade um para um: valores únicos nos dois lados
- [x] Cardinalidade um para muitos: inverso do muitos para um
- [x] Cardinalidade muitos para muitos: não exige valores únicos
- [x] Filtro cruzado único: filtra do lado "um" para o "muitos"
- [x] Filtro cruzado em ambas as direções: filtra nos dois sentidos
- [x] Aplicar filtro de segurança em ambas as direções: estende a segurança por linha ao filtro bidirecional
- [x] Relação ativa: só uma por caminho; linha contínua no diagrama
- [x] Relação inativa: linha tracejada, usada por fórmula com USERELATIONSHIP
- [ ] Pressupor integridade referencial: em DirectQuery usa junção interna para ganhar desempenho
- [x] Indicadores da relação no diagrama: 1, * e setas mostram cardinalidade e direção
- [ ] Relações limitadas e regulares: entre fontes diferentes a relação é limitada e não cria linha vazia
- [x] Erro de chave repetida: atualização falha se o lado "um" receber valores duplicados
- [x] Criar hierarquia: arrasta campos em níveis dentro da tabela, na ordem desejada
- [x] Usar hierarquia no visual: habilita detalhar por níveis
- [x] Modo Importar: dados copiados e comprimidos em memória
- [ ] Modo DirectQuery: consulta a fonte a cada interação, sem copiar dados
- [ ] Modo Dual: tabela serve como importada ou DirectQuery conforme a consulta
- [ ] Tabela híbrida: histórico importado e última partição em DirectQuery
- 2ª fase Conexão dinâmica (live): relatório sem modelo local, usando modelo publicado (modelo num servidor ou serviço)
- 2ª fase Direct Lake: lê tabelas Delta do OneLake direto para a memória (exige Fabric)
- [ ] Modelo composto: tabelas importadas e DirectQuery de fontes diferentes no mesmo modelo
- 2ª fase DirectQuery sobre modelo semântico publicado: acrescenta tabelas e medidas a modelo de outra equipe (modelo publicado)
- [ ] Mudar modo de armazenamento: de DirectQuery para Importar ou Dual, sem volta depois
- [ ] Agregações do usuário: tabela resumida responde às consultas no lugar da detalhada
- [ ] Gerenciar agregações: por coluna define GroupBy, soma, mínimo, máximo, contagem ou contagem de linhas, com tabela e coluna de detalhe
- [ ] Validações de agregação: tipos iguais, sem cadeia de três tabelas, sem repetidas e detalhe em DirectQuery
- [ ] Agregações automáticas: tabelas de resumo criadas pelo sistema a partir do uso

## Modelo: tempo, parâmetros, grupos de cálculo e segurança

Fonte: https://learn.microsoft.com/en-us/power-bi/transform-model/desktop-time-intelligence https://learn.microsoft.com/en-us/power-bi/transform-model/desktop-auto-date-time https://learn.microsoft.com/en-us/power-bi/transform-model/desktop-date-tables https://learn.microsoft.com/en-us/power-bi/transform-model/calculation-groups https://learn.microsoft.com/en-us/power-bi/transform-model/desktop-what-if https://learn.microsoft.com/en-us/power-bi/create-reports/power-bi-field-parameters https://learn.microsoft.com/en-us/power-bi/connect-data/incremental-refresh-configure https://learn.microsoft.com/en-us/fabric/security/service-admin-row-level-security https://learn.microsoft.com/en-us/fabric/security/service-admin-object-level-security https://learn.microsoft.com/en-us/power-bi/transform-model/desktop-quick-measures https://learn.microsoft.com/en-us/power-bi/transform-model/desktop-tmdl-view
- [~] Data/hora automática: cria tabela oculta por coluna de data com ano, trimestre, mês e dia, em anos completos — só partes da data, sem calendário completo
- [x] Marcar como tabela de data: escolhe a coluna de data única e sem falhas usada nas funções de tempo
- [ ] Calendário no modelo: define nome e liga colunas a categorias de tempo; aceita vários por tabela
- [ ] Categorias completas de calendário: ano, trimestre, mês, semana e data com o ano incluído
- [ ] Categorias parciais de calendário: trimestre do ano; mês do ano e do trimestre; semana do ano, trimestre e mês; dia do ano, trimestre, mês e semana
- [ ] Coluna principal e associadas do calendário: a principal ordena e calcula; as associadas seguem a mesma categoria
- [ ] Calendários não gregorianos: fiscal, varejo 4-4-5, 4-5-4, 5-4-4, 13 meses e lunar
- [ ] Datas com falhas: calendário permite pular dias sem dado, como fins de semana
- [ ] Validar calendário: confere se as colunas combinam com as categorias
- [x] Grupo de cálculo: itens DAX aplicados a qualquer medida, ex.: ano até a data, ano anterior
- [x] Item de cálculo: expressão com SELECTEDMEASURE, com nome e ordem próprios
- [x] Formato dinâmico do item de cálculo: expressão DAX que define a máscara do resultado
- [x] Precedência entre grupos de cálculo: número que define qual se aplica primeiro
- [x] Expressões de seleção do grupo de cálculo: resultado para nenhuma ou várias seleções
- [x] Parâmetro de intervalo numérico (hipotético): nome, tipo, mínimo, máximo, incremento e padrão; cria tabela e medida
- [x] Adicionar segmentação do parâmetro à página: opção ao criar o parâmetro
- [x] Parâmetro de campo: leitor troca medida ou dimensão do visual por uma segmentação
- [x] Editar parâmetro de campo: fórmula DAX com nome, referência e ordem
- [x] Mostrar valores do campo selecionado: segmentação de parâmetro vira hierarquia de valores
- [ ] Manter nível de hierarquia: matriz continua expandida ao trocar o campo do parâmetro
- [ ] Atualização incremental: parâmetros RangeStart e RangeEnd dividem a tabela em partições por data
- [ ] Período de arquivo da atualização incremental: quanto histórico guardar
- [ ] Período de atualização incremental: quanto recarregar a cada execução
- [ ] Detectar alterações de dados: recarrega só dias cuja coluna de alteração mudou
- [ ] Atualizar só dias completos: ignora o dia ainda incompleto
- [ ] Dados mais recentes em tempo real: acrescenta partição DirectQuery ao fim da tabela
- [x] Gerenciar funções de segurança: cria papéis com filtro por tabela
- [x] Editor padrão de segurança por linha: condições montadas por menus
- [x] Editor DAX de segurança por linha: expressão verdadeira/falsa por linha, com validação
- 2ª fase Segurança por linha dinâmica: filtra pelo usuário conectado com USERPRINCIPALNAME e tabela de permissões (depende de vários usuários)
- [x] Exibir como função: testa o relatório como se fosse um papel ou outro usuário
- 2ª fase Atribuir membros a funções: pessoas ou grupos no serviço (contas de outras pessoas)
- [x] Segurança em nível de objeto: tabela ou coluna some para o papel (permissão None ou Read)
- [~] Medida rápida: assistente que gera DAX por formulário — falta conferir o valor
- [~] Medidas rápidas por categoria: média, variância, máximo, mínimo e média ponderada por categoria — só a média
- [ ] Medidas rápidas de filtro: valor filtrado, diferença, diferença percentual e vendas de novos clientes
- [~] Medidas rápidas de tempo: acumulados de ano, trimestre e mês, variação anual, trimestral e mensal, média móvel — falta trimestre e mês
- [~] Medidas rápidas de total: acumulado e total da categoria com ou sem filtros — só acumulado e % do total
- [ ] Medidas rápidas matemáticas: quatro operações, diferença percentual e coeficiente de correlação
- [ ] Medidas rápidas de texto: avaliação em estrelas e lista de valores concatenada
- [~] Modo TMDL: edita o modelo inteiro como código, com destaque, autocompletar e formatação Shift+Alt+F — sem destaque de cores nem autocompletar
- [~] Gerar script TMDL: arrasta objetos para o editor ou envia para guia nova ou área de transferência — arrasta e gera tudo; não envia para guia nova
- [x] Aplicar TMDL: executa o script no modelo e mostra resultado ou erro detalhado
- [x] Visualizar diferenças TMDL: compara antes e depois, lado a lado ou em linha
- [~] Painéis Problemas e Saída do TMDL: erros por guia com salto para a linha — um painel só, com salto para a linha
- [~] Renomear em massa no TMDL: localizar e substituir com expressão regular — troca no texto do modelo, sem acompanhar quem usa o nome

## Formato de valores

Fonte: https://learn.microsoft.com/en-us/power-bi/create-reports/desktop-custom-format-strings https://learn.microsoft.com/en-us/power-bi/create-reports/desktop-dynamic-format-strings https://learn.microsoft.com/en-us/power-bi/create-reports/power-bi-display-units https://learn.microsoft.com/en-us/power-bi/create-reports/power-bi-default-format-string-locale
- [x] Formato em três níveis: modelo, visual e elemento; o mais específico vence
- [~] Máscara numérica: `0`, `#`, separador de milhar, decimal, `%` e notação científica — científico só digitando a máscara
- [x] Máscara com escala: vírgula antes do decimal divide por mil a cada repetição
- [x] Seções da máscara: positivo; negativo; zero, com texto próprio
- [x] Texto fixo na máscara: entre aspas, antes ou depois do número
- [x] Máscara de data: d, dd, ddd, dddd, m, mm, mmm, mmmm, yy, yyyy
- [~] Máscara de hora: h, hh, n, nn, s, ss, AM/PM — sem n e nn
- [~] Formatos nomeados de data: data geral, data longa, data abreviada, hora longa e hora abreviada — só a data longa foi testada
- [x] Formato dinâmico de medida: expressão DAX escolhe a máscara e o valor segue numérico
- [~] Unidades de exibição: automático, nenhum, milhares, milhões, bilhões, trilhões ou personalizado — só abreviar, no cartão
- [ ] Unidade de exibição personalizada: código de formato próprio no elemento
- [ ] Desligar escala automática do relatório: mostra valores inteiros por padrão
- [~] Localidade padrão do formato: datas e números iguais para todo leitor, sem seguir o navegador — sempre pt-BR

## Obter dados: experiência, modos e opções

Fonte: https://learn.microsoft.com/en-us/power-bi/connect-data/desktop-data-sources https://learn.microsoft.com/en-us/power-bi/connect-data/desktop-enter-data-directly-into-desktop https://learn.microsoft.com/en-us/power-query/connectors/text-csv https://learn.microsoft.com/en-us/power-query/connectors/web/web https://learn.microsoft.com/en-us/power-query/connectors/web/web-by-example https://learn.microsoft.com/en-us/power-query/connectors/pdf https://learn.microsoft.com/en-us/power-query/connectors/sql-server https://learn.microsoft.com/en-us/power-query/combine-files-overview https://learn.microsoft.com/en-us/power-bi/create-reports/desktop-automatic-page-refresh https://learn.microsoft.com/en-us/power-bi/connect-data/desktop-dynamic-m-query-parameters
- [x] Janela Obter Dados: busca e categorias Tudo, Arquivo, Banco de Dados, Microsoft Fabric, Power Platform, Azure, Serviços Online e Outros
- [x] Fontes comuns: menu rápido com as fontes mais usadas
- [x] Fontes recentes: reabre conexões já usadas
- [x] Inserir dados: tabela digitada ou colada direto, com nome e colunas
- [ ] Consulta em branco: começa com código M próprio
- [x] Navegador: lista tabelas da fonte com prévia; marcar várias; carregar ou transformar
- [x] Carregar: importa do jeito que está para o modelo
- [x] Transformar dados: abre no editor de consultas antes de carregar
- [~] Atualizar dados: recarrega todas as consultas ou só uma tabela — só arquivos importados por caminho
- [x] Configurações da fonte de dados: muda caminho, credencial e nível de privacidade; limpa permissões
- [x] Arquivo PBIDS: atalho com uma fonte de dados e modo, sem senha; exportável das configurações
- [~] Autenticação da fonte: anônima, Windows, básica, chave de API ou conta organizacional, por nível de endereço — anônima, usuário e senha e chave testadas; faltam Windows e conta organizacional
- [~] Origem do arquivo CSV: escolhe a codificação; UTF-8 só é reconhecido com BOM — escolhe a codificação; falta teste fora do UTF-8
- [x] Delimitador do CSV: dois-pontos, vírgula, igual, ponto e vírgula, espaço, tabulação, personalizado ou largura fixa
- [~] Detecção de tipo do CSV: pelas 200 primeiras linhas, pelo arquivo todo ou nenhuma — 200 linhas testado; falta teste do arquivo inteiro
- [x] Texto sem estrutura: vira uma coluna com uma linha por linha do arquivo
- [~] Opções do PDF: página inicial e final, juntar tabelas de várias páginas, usar bordas como limite de célula — páginas e junção; sem usar bordas; falta teste pela tela
- [x] Web básica: endereço único com prévia das tabelas da página
- [~] Web avançada: monta o endereço por partes e parâmetros, tempo limite e cabeçalhos HTTP — cabeçalhos testados; falta teste das partes e do tempo limite
- [~] Exibição da página no Navegador: destaca cada tabela encontrada na página — lista e mostra cada tabela, sem destacar na página
- [~] Adicionar tabela usando exemplos: digita amostras e extrai o resto da página — por seletor CSS, sem digitar exemplos
- [x] Combinar arquivos da pasta: junta arquivos de mesma estrutura a partir de um exemplo e cria função
- [~] Filtrar arquivos da pasta: por nome, extensão, data ou caminho, incluindo subpastas — nome, extensão e subpastas; sem data
- [~] Servidor de banco: informa servidor, banco opcional e modo Importar ou DirectQuery — só Importar, sem DirectQuery
- [~] Opções avançadas de banco: tempo limite (padrão 10 minutos), instrução SQL, colunas de relação e hierarquia completa — SQL e tempo limite; sem colunas de relação
- [x] Consulta nativa: envia SQL próprio à fonte, com pedido de aprovação antes de rodar
- [ ] Parâmetro dinâmico de consulta: segmentação muda o parâmetro M enviado à fonte em DirectQuery
- [ ] Atualização automática de página: intervalo fixo, padrão 30 minutos e mínimo 1 segundo, em DirectQuery
- [ ] Detecção de alteração da página: só atualiza quando uma medida de controle muda
- [ ] Limite do DirectQuery: resultado intermediário de até 1.000.000 de linhas

## Obter dados: arquivos, pastas, bancos e genéricos

Fonte: https://learn.microsoft.com/en-us/power-query/connectors/ https://learn.microsoft.com/en-us/power-query/connectors/excel https://learn.microsoft.com/en-us/power-query/connectors/folder https://learn.microsoft.com/en-us/power-query/connectors/odbc https://learn.microsoft.com/en-us/power-query/connectors/odata-feed https://learn.microsoft.com/en-us/power-bi/connect-data/desktop-python-scripts
- [~] Fonte Excel: planilhas, tabelas e intervalos nomeados de .xlsx, .xlsm, .xls e .xlsb — .xls sem teste; sem intervalos nomeados
- [x] Fonte Texto/CSV: arquivos .txt e .csv com prévia
- [x] Fonte XML: estrutura hierárquica em tabelas
- [x] Fonte JSON: registros e listas convertidos em tabela
- [x] Fonte Pasta: lista arquivos com conteúdo, datas e caminho
- [x] Fonte PDF: tabelas e páginas encontradas no documento
- [ ] Fonte Parquet: arquivo colunar local ou por endereço
- [x] Fonte Access: banco .accdb e .mdb
- [~] Fonte SQL Server: tabelas, visões e funções, com DirectQuery — monta a conexão pelo driver do fabricante; falta testar com um servidor de verdade
- [ ] Fonte SQL Server Analysis Services: modelo tabular ou multidimensional, importado ou ao vivo — precisa de driver que o dono teria de instalar
- [~] Fonte Oracle: tabelas e visões, com DirectQuery — monta a conexão pelo driver do fabricante; falta testar com um servidor de verdade
- [~] Fonte IBM Db2: tabelas e visões — monta a conexão pelo driver do fabricante; falta testar com um servidor de verdade
- [~] Fonte IBM Informix: tabelas e visões (prévia) — monta a conexão pelo driver do fabricante; falta testar com um servidor de verdade
- [~] Fonte IBM Netezza: armazém de dados — monta a conexão pelo driver do fabricante; falta testar com um servidor de verdade
- [~] Fonte MySQL: tabelas, visões e funções — monta a conexão pelo driver do fabricante; falta testar com um servidor de verdade
- [~] Fonte MariaDB: tabelas e visões, com DirectQuery — monta a conexão pelo driver do fabricante; falta testar com um servidor de verdade
- [~] Fonte PostgreSQL: tabelas e visões, com DirectQuery — monta a conexão pelo driver do fabricante; falta testar com um servidor de verdade
- [~] Fonte Sybase: tabelas e visões — monta a conexão pelo driver do fabricante; falta testar com um servidor de verdade
- [~] Fonte Teradata: tabelas e visões — monta a conexão pelo driver do fabricante; falta testar com um servidor de verdade
- [~] Fonte SAP HANA: visões e pacotes — monta a conexão pelo driver do fabricante; falta testar com um servidor de verdade
- [ ] Fonte SAP BW servidor de aplicativos: cubos e consultas — precisa de driver que o dono teria de instalar
- [ ] Fonte SAP BW servidor de mensagens: cubos e consultas com balanceamento — precisa de driver que o dono teria de instalar
- [ ] Fonte SAP ERP: tabelas e funções (prévia) — precisa de driver que o dono teria de instalar
- [~] Fonte Impala: tabelas Hadoop — monta a conexão pelo driver do fabricante; falta testar com um servidor de verdade
- [~] Fonte Vertica: armazém colunar — monta a conexão pelo driver do fabricante; falta testar com um servidor de verdade
- [~] Fonte Exasol: banco em memória — monta a conexão pelo driver do fabricante; falta testar com um servidor de verdade
- [~] Fonte ClickHouse: banco colunar — monta a conexão pelo driver do fabricante; falta testar com um servidor de verdade
- [~] Fonte SingleStore: banco distribuído, com DirectQuery — monta a conexão pelo driver do fabricante; falta testar com um servidor de verdade
- [ ] Fonte Essbase: cubos — precisa de driver que o dono teria de instalar
- [~] Fonte Spark: tabelas Spark — monta a conexão pelo driver do fabricante; falta testar com um servidor de verdade
- [~] Fonte Hive LLAP: tabelas Hive — monta a conexão pelo driver do fabricante; falta testar com um servidor de verdade
- [ ] Fonte Hadoop HDFS: arquivos do cluster
- [ ] Fonte MarkLogic: documentos
- [~] Fonte Denodo: camada de virtualização — monta a conexão pelo driver do fabricante; falta testar com um servidor de verdade
- [~] Fonte Dremio Software: servidor próprio — monta a conexão pelo driver do fabricante; falta testar com um servidor de verdade
- [~] Fonte TIBCO Data Virtualization: visões virtuais — monta a conexão pelo driver do fabricante; falta testar com um servidor de verdade
- [~] Fonte Actian: banco analítico (prévia) — monta a conexão pelo driver do fabricante; falta testar com um servidor de verdade
- [~] Fonte Kyligence: cubos OLAP — monta a conexão pelo driver do fabricante; falta testar com um servidor de verdade
- [~] Fonte Kyvos ODBC: cubos OLAP — monta a conexão pelo driver do fabricante; falta testar com um servidor de verdade
- [~] Fonte AtScale: cubos semânticos — monta a conexão pelo driver do fabricante; falta testar com um servidor de verdade
- [~] Fonte Jethro: aceleração de consultas (prévia) — monta a conexão pelo driver do fabricante; falta testar com um servidor de verdade
- [~] Fonte Indexima: índice analítico — monta a conexão pelo driver do fabricante; falta testar com um servidor de verdade
- [~] Fonte Starburst: consultas federadas — monta a conexão pelo driver do fabricante; falta testar com um servidor de verdade
- [~] Fonte Linkar: bancos Pick/multivalor (prévia) — monta a conexão pelo driver do fabricante; falta testar com um servidor de verdade
- [~] Fonte ElasticSearch: índices de busca (prévia) — monta a conexão pelo driver do fabricante; falta testar com um servidor de verdade
- [~] Fonte OpenSearch Project: índices de busca (prévia) — monta a conexão pelo driver do fabricante; falta testar com um servidor de verdade
- 2ª fase Fonte Active Directory: usuários, grupos e computadores do domínio (domínio com várias contas)
- [x] Fonte Web: páginas, arquivos e APIs por endereço
- [x] Fonte OData: serviços por endereço raiz, com escolha de tabelas relacionadas
- [x] Fonte ODBC: DSN ou cadeia de conexão com instrução SQL opcional
- [x] Fonte OLE DB: cadeia de conexão com instrução SQL opcional
- [ ] Fonte script Python: importa quadros pandas de script local — precisa de Python instalado
- [ ] Fonte script R: importa quadros de dados de script local — precisa de R instalado
- [x] Fonte FHIR: dados de saúde por servidor FHIR
- [ ] Fonte SDMX (SIS-CC): dados estatísticos por serviço (prévia)
- [ ] Conectores personalizados: arquivos .mez/.pqx criados com o kit do Power Query

## Obter dados: serviços on-line e nuvem

Fonte: https://learn.microsoft.com/en-us/power-query/connectors/
- 2ª fase Fonte Pasta do SharePoint: arquivos de um site (serviço externo ou servidor compartilhado)
- 2ª fase Fonte Lista do SharePoint: listas de servidor próprio (serviço externo ou servidor compartilhado)
- 2ª fase Fonte Lista do SharePoint Online: listas na nuvem (serviço externo ou servidor compartilhado)
- 2ª fase Fonte Microsoft Exchange: caixa de correio, calendário e contatos (serviço externo ou servidor compartilhado)
- 2ª fase Fonte Microsoft Exchange Online: correio na nuvem (serviço externo ou servidor compartilhado)
- 2ª fase Fonte Calendário do Outlook: eventos (prévia) (serviço externo ou servidor compartilhado)
- 2ª fase Fonte Email do Outlook: mensagens (prévia) (serviço externo ou servidor compartilhado)
- 2ª fase Fonte Google Sheets: planilhas on-line (serviço externo ou servidor compartilhado)
- 2ª fase Fonte Google Analytics: dados de audiência (serviço externo ou servidor compartilhado)
- 2ª fase Fonte Google BigQuery: tabelas do armazém (serviço externo ou servidor compartilhado)
- 2ª fase Fonte Google BigQuery (Microsoft Entra ID): BigQuery com conta corporativa (serviço externo ou servidor compartilhado)
- 2ª fase Fonte Looker: modelos semânticos (serviço externo ou servidor compartilhado)
- 2ª fase Fonte Dataverse: tabelas da Power Platform (serviço externo ou servidor compartilhado)
- 2ª fase Fonte Dynamics 365 (Dataverse): tabelas do CRM (serviço externo ou servidor compartilhado)
- 2ª fase Fonte Dynamics 365 Business Central: ERP na nuvem (serviço externo ou servidor compartilhado)
- 2ª fase Fonte Dynamics 365 Business Central local: ERP em servidor próprio (serviço externo ou servidor compartilhado)
- 2ª fase Fonte Dynamics 365 Customer Insights: perfis de clientes (prévia) (serviço externo ou servidor compartilhado)
- 2ª fase Fonte Dynamics NAV: ERP em servidor próprio (serviço externo ou servidor compartilhado)
- 2ª fase Fonte Common Data Service (herdado): antigo Dataverse (serviço externo ou servidor compartilhado)
- 2ª fase Fonte Fluxos de dados: tabelas preparadas por outros (serviço externo ou servidor compartilhado)
- 2ª fase Fonte Modelos semânticos do Power BI: modelos publicados (serviço externo ou servidor compartilhado)
- 2ª fase Fonte Datamarts: banco gerenciado (prévia) (serviço externo ou servidor compartilhado)
- 2ª fase Fonte Lakehouse: tabelas do Fabric (prévia) (serviço externo ou servidor compartilhado)
- 2ª fase Fonte Warehouse: armazém do Fabric (prévia) (serviço externo ou servidor compartilhado)
- 2ª fase Fonte Ponto de extremidade SQL do Fabric: consultas SQL (prévia) (serviço externo ou servidor compartilhado)
- 2ª fase Fonte Banco de dados SQL no Fabric: banco gerenciado (prévia) (serviço externo ou servidor compartilhado)
- 2ª fase Fonte Banco KQL: eventos do Fabric (prévia) (serviço externo ou servidor compartilhado)
- 2ª fase Fonte Arquivos do OneLake: arquivos do Fabric (prévia) (serviço externo ou servidor compartilhado)
- 2ª fase Fonte Banco de Dados SQL do Azure: banco gerenciado (serviço externo ou servidor compartilhado)
- 2ª fase Fonte Azure Synapse Analytics: armazém de dados (serviço externo ou servidor compartilhado)
- 2ª fase Fonte Azure Analysis Services: modelos tabulares (serviço externo ou servidor compartilhado)
- 2ª fase Fonte Azure Cosmos DB: documentos, versão 1 e 2 (serviço externo ou servidor compartilhado)
- 2ª fase Fonte Azure Cosmos DB para MongoDB vCore: documentos (prévia) (serviço externo ou servidor compartilhado)
- 2ª fase Fonte Azure Blob Storage: arquivos em contêiner (serviço externo ou servidor compartilhado)
- 2ª fase Fonte Azure Table Storage: tabelas chave-valor (serviço externo ou servidor compartilhado)
- 2ª fase Fonte Azure Data Lake Storage Gen1 e Gen2: arquivos em data lake (serviço externo ou servidor compartilhado)
- 2ª fase Fonte Azure Databricks: tabelas lakehouse (serviço externo ou servidor compartilhado)
- 2ª fase Fonte Databricks: tabelas lakehouse fora do Azure (serviço externo ou servidor compartilhado)
- 2ª fase Fonte Azure Data Explorer (Kusto): registros e telemetria (serviço externo ou servidor compartilhado)
- 2ª fase Fonte Azure HDInsight: arquivos HDFS e Spark (serviço externo ou servidor compartilhado)
- 2ª fase Fonte Banco do Azure para MySQL e PostgreSQL: bancos gerenciados (serviço externo ou servidor compartilhado)
- 2ª fase Fonte Azure HorizonDB: banco gerenciado (serviço externo ou servidor compartilhado)
- 2ª fase Fonte Azure Resource Graph: inventário de recursos (serviço externo ou servidor compartilhado)
- 2ª fase Fonte Azure Cost Management: custos (serviço externo ou servidor compartilhado)
- 2ª fase Fonte Azure DevOps: quadros e trabalhos, nuvem ou servidor (serviço externo ou servidor compartilhado)
- 2ª fase Fonte Microsoft Sentinel: segurança (prévia) (serviço externo ou servidor compartilhado)
- 2ª fase Fonte Intune Data Warehouse: dispositivos (prévia) (serviço externo ou servidor compartilhado)
- 2ª fase Fonte Viva Insights: hábitos de trabalho (serviço externo ou servidor compartilhado)
- 2ª fase Fonte Amazon Athena: consultas em arquivos S3 (serviço externo ou servidor compartilhado)
- 2ª fase Fonte Amazon Redshift: armazém de dados (serviço externo ou servidor compartilhado)
- 2ª fase Fonte Amazon S3: arquivos (prévia) (serviço externo ou servidor compartilhado)
- 2ª fase Fonte Amazon OpenSearch: busca (prévia) (serviço externo ou servidor compartilhado)
- 2ª fase Fonte Snowflake: armazém de dados (serviço externo ou servidor compartilhado)
- 2ª fase Fonte Objetos do Salesforce: tabelas do CRM (serviço externo ou servidor compartilhado)
- 2ª fase Fonte Relatórios do Salesforce: relatórios prontos (serviço externo ou servidor compartilhado)
- 2ª fase Fonte MongoDB Atlas SQL: coleções por SQL (serviço externo ou servidor compartilhado)
- 2ª fase Fonte Delta Sharing: tabelas compartilhadas (serviço externo ou servidor compartilhado)
- 2ª fase Fonte GitHub: repositórios (prévia) (serviço externo ou servidor compartilhado)
- 2ª fase Fonte Bitbucket: repositórios (prévia) (serviço externo ou servidor compartilhado)
- 2ª fase Fonte Asana: tarefas (serviço externo ou servidor compartilhado)
- 2ª fase Fonte Wrike: tarefas (prévia) (serviço externo ou servidor compartilhado)
- 2ª fase Fonte Smartsheet: planilhas (serviço externo ou servidor compartilhado)
- 2ª fase Fonte Zendesk: chamados (prévia) (serviço externo ou servidor compartilhado)
- 2ª fase Fonte Zoho Creator: aplicativos (serviço externo ou servidor compartilhado)
- 2ª fase Fonte Quickbase: tabelas (serviço externo ou servidor compartilhado)
- 2ª fase Fonte SurveyMonkey: pesquisas (serviço externo ou servidor compartilhado)
- 2ª fase Fonte LinkedIn Sales Navigator: vendas (prévia) (serviço externo ou servidor compartilhado)
- 2ª fase Fonte LinkedIn Learning: cursos (serviço externo ou servidor compartilhado)
- 2ª fase Fonte Adobe Analytics: audiência (serviço externo ou servidor compartilhado)
- 2ª fase Fonte Bloomberg: dados financeiros (serviço externo ou servidor compartilhado)
- 2ª fase Fonte FactSet: dados financeiros (serviço externo ou servidor compartilhado)
- 2ª fase Demais conectores de terceiros: Acterys, ADP, Anaplan, appFigures, Assemble Views, Attio, Autodesk Construction Cloud, Automation Anywhere, Automy, Azure Device Registry, BI Connector, Bitly, Bitsight, BQE Core, BuildingConnected, CData Connect Cloud, Celonis, Cherwell, CloudBluePSA, Cognite, Data Virtuality, Data.World, Digital Construction Works, Dremio Cloud, Dynatrace Grail, Eduframe, Emigo, Entersoft, EQuIS, eWay-CRM, Exact Online, 15Five e Funnel (serviços de terceiros)
- 2ª fase Outros conectores de terceiros: Hexagon PPM, Industrial App Store, InformationGrid, Intersystems Health Insight, inwink, Jamf Pro, Kognitwin, KX kdb Insights, LEAP, Marketo, Data Manager for Energy, MicroStrategy, Mixpanel, OneStream, Oracle ERP, Palantir Foundry, Paxata, Planview, Product Insights, Profisee, QubolePresto, Roamler, Samsara, Shortcuts, Siteimprove, SoftOne, SolarWinds, Solver, SparkPost, SumTotal, Supermetrics, SweetIQ, TeamDesk, Tenforce, Topcon, Usercube, Vena, Vessel Insight, Webtrends, Windsor, Witivio, CCH Tagetik e Zucchetti (serviços de terceiros)

## Editor de consultas: tela, etapas e gestão

Fonte: https://learn.microsoft.com/en-us/power-bi/transform-model/desktop-query-overview https://learn.microsoft.com/en-us/power-query/power-query-ui https://learn.microsoft.com/en-us/power-query/applied-steps https://learn.microsoft.com/en-us/power-query/queries-pane https://learn.microsoft.com/en-us/power-query/data-profiling-tools https://learn.microsoft.com/en-us/power-query/diagram-view https://learn.microsoft.com/en-us/power-query/step-folding-indicators https://learn.microsoft.com/en-us/power-query/query-diagnostics https://learn.microsoft.com/en-us/power-query/privacy-levels https://learn.microsoft.com/en-us/power-query/power-query-query-parameters https://learn.microsoft.com/en-us/power-query/custom-function
- [x] Editor de consultas: janela com faixa, painel de consultas, prévia, configurações e barra de status
- [~] Guias do editor de consultas: Página Inicial, Transformar, Adicionar Coluna, Exibição, Ferramentas e Ajuda — sem a guia Ajuda
- [x] Fechar e aplicar: grava as consultas no modelo e volta ao relatório
- [~] Aplicar sem fechar: carrega e mantém o editor aberto — aplica sozinho a cada etapa
- [~] Atualizar visualização: recarrega a prévia de uma ou de todas as consultas — recarrega tudo, sem teste do valor
- [x] Barra de fórmulas M: mostra e edita a expressão da etapa
- [x] Editor avançado: código M completo da consulta, com verificação de sintaxe
- [x] Barra de status do editor: tempo, número de colunas e linhas e situação
- [x] Etapas aplicadas: lista ordenada; clicar mostra o dado naquele ponto
- [x] Editar configurações da etapa: engrenagem reabre a caixa que criou a etapa
- [x] Renomear etapa: nome próprio na lista
- [x] Descrição da etapa: texto em Propriedades, com ícone e dica
- [x] Excluir etapa: x ao lado da etapa
- [x] Excluir até o fim: apaga a etapa e todas as seguintes
- [x] Inserir etapa depois: cria etapa no meio da lista
- [x] Mover etapa: antes, depois ou por arraste
- [x] Extrair anteriores: leva as etapas de cima para uma nova consulta
- [x] Exibir consulta nativa: mostra o SQL gerado para a fonte
- [x] Dobramento de consulta: etapas possíveis são executadas na própria fonte
- [x] Indicadores de dobramento: mostram por etapa se vai para a fonte
- [x] Plano de consulta: detalha o que roda na fonte e o que roda local
- [x] Painel Consultas: navega, renomeia e pesquisa consultas
- [x] Duplicar consulta: cópia independente das etapas
- [x] Referenciar consulta: nova consulta que parte do resultado da outra
- [x] Excluir consulta: com confirmação
- [x] Grupos de consultas: pastas com arrastar e soltar
- [x] Copiar e colar consulta: entre arquivos, levando dependências
- [x] Habilitar carga: desliga o envio da consulta ao modelo
- [x] Incluir na atualização do relatório: exclui a consulta do atualizar tudo
- [x] Dependências da consulta: diagrama de fontes, consultas e carga
- [x] Exibição de diagrama: etapas como blocos ligados, com botão + para adicionar transformação
- [x] Exibição de esquema: só nomes e tipos de coluna, para remover, renomear e reordenar rápido
- [x] Qualidade da coluna: percentual de válido, erro, vazio, desconhecido e erro inesperado
- [x] Distribuição da coluna: gráfico de frequência com contagem distinta e única
- [x] Perfil da coluna: estatísticas e distribuição de valores com filtro ao clicar
- [x] Agrupar no perfil da coluna: junta valores do gráfico, por exemplo por tamanho do texto
- [x] Copiar perfil da coluna: envia estatísticas para a área de transferência
- [x] Base do perfil: 1.000 primeiras linhas ou todo o conjunto
- [x] Ir para coluna: localiza coluna pelo nome; Ctrl+G
- [x] Diagnóstico de consultas: grava o que cada etapa executou e por quanto tempo
- [x] Níveis de privacidade: nenhum, particular, organizacional e público, para impedir vazamento ao combinar fontes
- [x] Ignorar níveis de privacidade: combinação rápida, sem isolamento
- [x] Gerenciar parâmetros: nome, descrição, obrigatório, tipo, valores sugeridos e valor atual
- [x] Valores sugeridos do parâmetro: qualquer valor, lista fixa ou resultado de outra consulta
- [x] Converter consulta em parâmetro: e o inverso, para valor simples
- [x] Usar parâmetro na etapa: em filtros, substituições, caminhos e servidores
- [x] Editar parâmetros fora do editor: caixa com os valores no relatório
- [x] Criar função a partir de consulta: parâmetros viram argumentos e a função acompanha a consulta
- [x] Invocar função: executa com argumentos digitados
- [x] Invocar função personalizada por linha: nova coluna com o resultado da função
- [ ] Script Python no editor: transforma a tabela com pandas local
- [ ] Script R no editor: transforma a tabela com R local
- 2ª fase Exportar resultados de consulta: envia a tabela a destino do Fabric (exige Fabric)

## Editor de consultas: transformações de tabela e linhas

Fonte: https://learn.microsoft.com/en-us/power-query/filter-row-position https://learn.microsoft.com/en-us/power-query/filter-values https://learn.microsoft.com/en-us/power-query/choose-remove-columns https://learn.microsoft.com/en-us/power-query/group-by https://learn.microsoft.com/en-us/power-query/working-with-duplicates https://learn.microsoft.com/en-us/power-query/dealing-with-errors https://learn.microsoft.com/en-us/power-query/merge-queries-overview https://learn.microsoft.com/en-us/power-query/merge-queries-fuzzy-match https://learn.microsoft.com/en-us/power-query/append-queries https://learn.microsoft.com/en-us/power-query/pivot-columns https://learn.microsoft.com/en-us/power-query/unpivot-column
- [x] Usar primeira linha como cabeçalho: promove valores a nomes de coluna
- [x] Usar cabeçalhos como primeira linha: rebaixa nomes para dados
- [x] Manter primeiras linhas: N do topo
- [x] Manter últimas linhas: N do fim
- [x] Manter intervalo de linhas: primeira linha e quantidade
- [x] Manter duplicatas: só linhas repetidas nas colunas escolhidas
- [x] Manter erros: só linhas com erro
- [x] Remover primeiras linhas: N do topo
- [x] Remover últimas linhas: N do fim
- [x] Remover linhas alternadas: padrão de remover e manter
- [x] Remover duplicatas: por colunas marcadas; diferencia maiúsculas
- [x] Remover linhas em branco: linhas totalmente vazias
- [x] Remover erros: linhas com erro nas colunas marcadas
- [x] Remover vazios: tira nulos e textos em branco pelo menu do filtro
- [x] Filtro por lista: marca valores; carrega 1.000 distintos por vez
- [x] Filtro básico de linhas: até duas regras com e/ou na mesma coluna
- [x] Filtro avançado de linhas: várias regras em várias colunas
- [x] Filtros de texto: igual, diferente, começa com, termina com, contém, não contém
- [x] Filtros de número: igual, maior, menor, entre e afins
- [x] Filtros de data: antes, depois, entre, períodos relativos (dia, semana, mês, trimestre, ano)
- [x] Filtrar pela célula: menu do valor aplica filtro do tipo
- [x] Limpar filtro da coluna: volta a mostrar tudo
- [x] Classificar linhas: crescente ou decrescente por várias colunas, com ordem numerada
- [x] Inverter linhas: última vira primeira
- [x] Transpor: linhas viram colunas
- [x] Contar linhas: devolve o total
- [x] Agrupar por: uma ou várias colunas com uma ou várias agregações
- [x] Operações do agrupamento: soma, média, mediana, mínimo, máximo, contar linhas, contar linhas distintas e todas as linhas
- [x] Percentil e contagem distinta no agrupamento: por coluna, com percentil de 0 a 100
- [x] Agrupamento difuso: junta chaves parecidas usando limite de semelhança
- [x] Coluna dinâmica: valores de uma coluna viram colunas, com função de agregação ou sem agregar
- [x] Transformar colunas em linhas: gera pares Atributo e Valor das colunas marcadas
- [x] Transformar outras colunas em linhas: mantém as marcadas e converte as demais, inclusive futuras
- [x] Transformar só as selecionadas em linhas: colunas novas ficam de fora
- [x] Mesclar consultas: junta duas tabelas por uma ou mais colunas, na atual ou em nova consulta
- [x] Junção externa esquerda: tudo da primeira e correspondentes da segunda
- [x] Junção externa direita: tudo da segunda e correspondentes da primeira
- [x] Junção externa completa: tudo das duas
- [x] Junção interna: só correspondentes
- [x] Junção anti esquerda: só da primeira sem par
- [x] Junção anti direita: só da segunda sem par
- [x] Junção cruzada: todas as combinações, por coluna personalizada com a outra consulta
- [x] Estimativa de correspondências: a caixa mostra quantas linhas casam
- [x] Mesclagem difusa: compara texto por semelhança; limite de 0,00 a 1,00, padrão 0,80
- [x] Opções da mesclagem difusa: ignorar maiúsculas, combinar partes do texto, mostrar pontuação, máximo de correspondências e tabela de transformação
- [x] Expandir coluna mesclada: escolhe campos e usa ou não o nome como prefixo
- [x] Agregar coluna mesclada: soma, contagem e outras em vez de expandir
- [x] Acrescentar consultas: empilha duas ou mais tabelas, na atual ou em nova; coluna ausente vira nulo
- [x] Converter em lista: transforma a coluna numa lista
- [x] Converter em tabela: lista ou registro vira tabela

## Editor de consultas: colunas

Fonte: https://learn.microsoft.com/en-us/power-query/data-types https://learn.microsoft.com/en-us/power-query/column-from-example https://learn.microsoft.com/en-us/power-query/add-conditional-column https://learn.microsoft.com/en-us/power-query/add-index-column https://learn.microsoft.com/en-us/power-query/add-custom-column https://learn.microsoft.com/en-us/power-query/rank-column https://learn.microsoft.com/en-us/power-query/cluster-values https://learn.microsoft.com/en-us/power-query/fill-values-column https://learn.microsoft.com/en-us/power-query/replace-values https://learn.microsoft.com/en-us/power-query/move-columns https://learn.microsoft.com/en-us/power-query/split-columns-delimiter https://learn.microsoft.com/en-us/power-query/parse-json-xml https://learn.microsoft.com/en-us/power-query/offset-date-time-values https://learn.microsoft.com/en-us/power-query/error-handling
- [x] Escolher colunas: caixa com marcação das que ficam
- [x] Remover colunas: apaga as marcadas
- [x] Remover outras colunas: mantém só as marcadas
- [x] Renomear coluna: duplo clique no cabeçalho
- [x] Mover coluna: antes, depois, início, fim ou arraste
- [x] Duplicar coluna: cópia com sufixo
- [x] Alterar tipo da coluna: ícone do cabeçalho com lista de tipos
- [x] Alterar tipo usando localidade: interpreta número e data de outro idioma
- [x] Detectar tipo de dados: analisa valores das colunas marcadas
- [x] Tipo porcentagem: decimal com máscara de percentual
- [x] Tipo data/hora/fuso horário: guarda o deslocamento de UTC
- [x] Tipo duração: intervalo de tempo
- [x] Tipo qualquer: sem tipo definido
- [x] Substituir valores: troca texto ou célula inteira; opção de caracteres especiais
- [x] Substituir erros: troca erro por valor fixo
- [x] Preencher para baixo: repete o último valor nos nulos abaixo
- [x] Preencher para cima: repete o próximo valor nos nulos acima
- [x] Dividir coluna por delimitador: primeiro, último ou cada ocorrência, em colunas ou linhas, com número de colunas e aspas
- [x] Dividir coluna por número de caracteres: uma vez à esquerda, à direita ou repetidamente
- [x] Dividir coluna por posições: lista de posições iniciais
- [x] Dividir coluna de minúscula para maiúscula: quebra na mudança
- [x] Dividir coluna de maiúscula para minúscula: quebra na mudança
- [x] Dividir coluna de dígito para não dígito: quebra na mudança
- [x] Dividir coluna de não dígito para dígito: quebra na mudança
- [x] Mesclar colunas: junta com separador, na própria tabela ou em coluna nova
- [x] Coluna personalizada: fórmula M com lista de colunas e verificação de erro
- [x] Coluna condicional: regras se/então/senão com coluna, operador, valor e saída
- [x] Coluna de índice: a partir de 0, de 1 ou início e incremento próprios
- [x] Coluna de exemplos: digita o resultado e o editor deduz a fórmula, de todas ou das colunas marcadas
- [x] Amostra da coluna de exemplos: usa até 100 linhas da prévia
- [x] Coluna de classificação: posição por uma ou mais colunas, com regra de empate
- [x] Agrupar valores parecidos: coluna com o valor mais frequente de cada grupo, limite padrão 0,8
- [x] Analisar coluna como JSON: texto vira registro ou lista expansível
- [x] Analisar coluna como XML: texto vira tabela expansível
- [x] Expandir registro ou lista: em colunas ou em novas linhas
- [x] Extrair valores da lista: junta itens com separador
- [x] Tratar erro com try/otherwise: usa valor alternativo na coluna personalizada

## Editor de consultas: texto, número, data e hora

Fonte: https://learn.microsoft.com/en-us/power-query/column-from-example https://learn.microsoft.com/en-us/power-query/offset-date-time-values https://learn.microsoft.com/en-us/powerquery-m/text-functions https://learn.microsoft.com/en-us/powerquery-m/number-functions
- [x] Texto em minúsculas: converte a coluna
- [x] Texto em maiúsculas: converte a coluna
- [x] Colocar cada palavra em maiúscula: primeira letra de cada palavra
- [x] Cortar texto: tira espaços no início e no fim
- [x] Limpar texto: remove caracteres não imprimíveis
- [x] Adicionar prefixo ou sufixo: texto fixo antes ou depois
- [x] Extrair comprimento: quantidade de caracteres
- [x] Extrair primeiros caracteres: N do início
- [x] Extrair últimos caracteres: N do fim
- [x] Extrair intervalo: posição inicial e quantidade
- [x] Extrair texto antes do delimitador: com escolha da ocorrência
- [x] Extrair texto após o delimitador: com escolha da ocorrência
- [x] Extrair texto entre delimitadores: início e fim
- [x] Manter ou remover caracteres: só os da lista informada
- [x] Estatísticas da coluna numérica: soma, mínimo, máximo, mediana, média, desvio padrão, contagem e contagem distinta
- [x] Operações padrão: somar, multiplicar, subtrair, dividir, divisão inteira e resto
- [x] Operações de percentual: percentual do valor e percentual de
- [x] Operações científicas: valor absoluto, potência, raiz, exponencial, logaritmo e fatorial
- [x] Trigonometria na coluna: seno, cosseno, tangente e inversas
- [x] Arredondar para cima: inteiro acima
- [x] Arredondar para baixo: inteiro abaixo
- [x] Arredondar com casas: número de casas decimais
- [x] Informações do número: par, ímpar e sinal
- [x] Faixas de número: cria intervalos por exemplo, como 15.000 a 20.000
- [x] Idade: diferença entre a data e agora, como duração
- [x] Somente data: tira a hora
- [x] Ano da data: ano, início do ano e fim do ano
- [x] Mês da data: número, nome, dias no mês, início e fim
- [x] Trimestre da data: número, início e fim
- [x] Semana da data: do ano, do mês, início e fim
- [x] Dia da data: do mês, da semana, do ano, nome, início e fim do dia
- [x] Subtrair datas: dias entre duas colunas
- [x] Combinar data e hora: junta duas colunas
- [x] Data mais antiga e mais recente: mínimo e máximo da coluna
- [x] Partes da hora: hora, minuto, segundo, início e fim da hora
- [x] Hora local: converte data/hora com fuso
- [x] Duração em partes: dias, horas, minutos, segundos e totais
- [x] Deslocar data e hora: soma ou subtrai dias, horas, minutos e segundos
- [x] Adicionar data ou hora UTC atual: coluna com o momento da consulta

## Linguagem M: base

Fonte: https://learn.microsoft.com/en-us/powerquery-m/expressions-values-and-let-expression https://learn.microsoft.com/en-us/powerquery-m/errors https://learn.microsoft.com/en-us/powerquery-m/power-query-m-language-specification https://learn.microsoft.com/en-us/powerquery-m/enumerations
- [x] M let/in: nomeia etapas e devolve o resultado final; diferencia maiúsculas
- [x] M if/then/else: escolha entre dois valores
- [x] M each: função curta de um parâmetro `_`
- [x] M função `(a, b) =>`: função própria com tipos opcionais e parâmetros opcionais
- [x] M lista `{ }`: sequência; item por posição `{0}`; intervalos como `{1..10}`
- [x] M registro `[ ]`: campos com nome; acesso por `[Campo]`
- [x] M tabela: linhas e colunas; acesso por linha `{n}` e coluna `[Nome]`
- [x] M nome com espaço: escrito como `#"Nome da etapa"`
- [x] M try/otherwise: captura erro e troca por outro valor
- [x] M error: gera erro com motivo, mensagem e detalhe
- [x] M operadores: aritméticos, comparação, `and`, `or`, `not`, `&` para juntar, `??` para nulo e `meta`
- [x] M is e as: testa e exige tipo
- [x] M metadados: informações presas a um valor
- [x] M comentários: `//` em linha e `/* */` em bloco
- [x] M avaliação preguiçosa: só calcula o que o resultado precisa
- [x] M seções e shared: agrupam membros de um documento
- [x] M cultura: conversões e formatos aceitam código de idioma
- [x] M formatos de número e data: códigos padrão e personalizados em ToText
- [x] M enumerações: constantes como JoinKind, Order, GroupKind, RoundingMode, TextEncoding e QuoteStyle
- [x] M constantes: Number.PI, Number.E, Number.Epsilon, Number.NaN, infinitos positivo e negativo
- [x] M valores dinâmicos: Culture.Current e TimeZone.Current

## Funções M: tabela

Fonte: https://learn.microsoft.com/en-us/powerquery-m/table-functions
- [x] M #table: cria tabela a partir de colunas e linhas
- [x] M ItemExpression.From: árvore de sintaxe do corpo de uma função de item
- [x] M RowExpression.Column: árvore de sintaxe do acesso a uma coluna
- [x] M RowExpression.From: árvore de sintaxe do corpo de uma função de linha
- [x] M Table.FromColumns: tabela a partir de listas de colunas
- [x] M Table.FromList: tabela a partir de lista, com função que divide cada item
- [x] M Table.FromRecords: tabela a partir de lista de registros
- [x] M Table.FromRows: tabela a partir de lista de linhas
- [x] M Table.FromValue: tabela com uma coluna a partir de um valor
- [x] M Table.View: tabela com tratadores próprios de consulta, usada em conectores
- [x] M Table.ViewError: erro que não aciona o plano alternativo da visão
- [x] M Table.ViewFunction: função interceptável por uma visão
- [x] M Table.ToColumns: lista de listas por coluna
- [x] M Table.ToList: lista juntando os valores de cada linha
- [x] M Table.ToRecords: lista de registros
- [x] M Table.ToRows: lista de listas por linha
- [x] M Table.ApproximateRowCount: número aproximado de linhas
- [x] M Table.ColumnCount: número de colunas
- [x] M Table.IsEmpty: testa tabela sem linhas
- [x] M Table.PartitionValues: como a tabela está particionada
- [x] M Table.Profile: perfil das colunas: mínimo, máximo, média, desvio, contagens
- [x] M Table.RowCount: número de linhas
- [x] M Table.Schema: descrição das colunas e tipos
- [x] M Tables.GetRelationships: relações entre um conjunto de tabelas
- [x] M Table.AlternateRows: mantém e pula linhas em padrão
- [x] M Table.Combine: empilha lista de tabelas
- [x] M Table.FindText: linhas que contêm o texto
- [x] M Table.First: primeira linha ou padrão
- [x] M Table.FirstN: N primeiras linhas ou enquanto a condição valer
- [x] M Table.FirstValue: primeiro valor da primeira linha
- [x] M Table.FromPartitions: junta tabelas particionadas
- [x] M Table.InsertRows: insere linhas numa posição
- [x] M Table.Last: última linha ou padrão
- [x] M Table.LastN: N últimas linhas
- [x] M Table.MatchesAllRows: testa se todas as linhas atendem
- [x] M Table.MatchesAnyRows: testa se alguma linha atende
- [x] M Table.Partition: divide a tabela em grupos por coluna
- [x] M Table.Range: linhas a partir de um deslocamento
- [x] M Table.RemoveFirstN: tira N linhas do início
- [x] M Table.RemoveLastN: tira N linhas do fim
- [x] M Table.RemoveRows: remove quantidade de linhas numa posição
- [x] M Table.RemoveRowsWithErrors: remove linhas com erro
- [x] M Table.Repeat: repete as linhas N vezes
- [x] M Table.ReplaceRows: troca um intervalo de linhas
- [x] M Table.ReverseRows: inverte a ordem
- [x] M Table.SelectRows: filtra por condição
- [x] M Table.SelectRowsWithErrors: só linhas com erro
- [x] M Table.SingleRow: a única linha da tabela, ou erro
- [x] M Table.Skip: pula as primeiras linhas
- [x] M Table.SplitAt: devolve as N primeiras e o restante
- [x] M Table.Column: valores de uma coluna como lista
- [x] M Table.ColumnNames: nomes das colunas
- [x] M Table.ColumnsOfType: nomes das colunas de certos tipos
- [x] M Table.DemoteHeaders: cabeçalhos viram primeira linha
- [x] M Table.DuplicateColumn: copia uma coluna
- [x] M Table.HasColumns: testa se as colunas existem
- [x] M Table.Pivot: valores viram colunas
- [x] M Table.PrefixColumns: põe prefixo nos nomes
- [x] M Table.PromoteHeaders: primeira linha vira cabeçalho
- [x] M Table.RemoveColumns: remove colunas
- [x] M Table.ReorderColumns: reordena colunas
- [x] M Table.RenameColumns: renomeia colunas
- [x] M Table.SelectColumns: mantém só as colunas indicadas
- [x] M Table.TransformColumnNames: aplica função a todos os nomes
- [x] M Table.Unpivot: colunas indicadas viram atributo e valor
- [x] M Table.UnpivotOtherColumns: as demais colunas viram atributo e valor
- [x] M Table.AddColumn: coluna calculada por função da linha
- [x] M Table.AddFuzzyClusterColumn: coluna com representante de valores parecidos
- [x] M Table.AddIndexColumn: coluna numerada com início e passo
- [x] M Table.AddJoinColumn: junção colocada numa coluna nova
- [x] M Table.AddKey: declara chave da tabela
- [x] M Table.AggregateTableColumn: agrega coluna de tabelas em várias colunas
- [x] M Table.CombineColumns: junta colunas com função combinadora
- [x] M Table.CombineColumnsToRecord: junta colunas num registro
- [x] M Table.ExpandListColumn: uma linha por item da lista
- [x] M Table.ExpandRecordColumn: campos do registro viram colunas
- [x] M Table.ExpandTableColumn: campos da tabela aninhada viram colunas
- [x] M Table.FillDown: preenche nulos com o valor de cima
- [x] M Table.FillUp: preenche nulos com o valor de baixo
- [x] M Table.FuzzyGroup: agrupa chaves parecidas
- [x] M Table.FuzzyJoin: junção por semelhança
- [x] M Table.FuzzyNestedJoin: junção por semelhança em coluna aninhada
- [x] M Table.Group: agrupa por chave com agregações; global ou local
- [x] M Table.Join: junta linhas de duas tabelas por chave
- [x] M Table.Keys: chaves da tabela
- [x] M Table.NestedJoin: junção com resultado aninhado numa coluna
- [x] M Table.PartitionKey: chave de partição
- [x] M Table.ReplaceErrorValues: troca erros por valor em colunas
- [x] M Table.ReplaceKeys: troca as chaves
- [x] M Table.ReplacePartitionKey: troca a chave de partição
- [x] M Table.ReplaceValue: troca um valor por outro em colunas
- [x] M Table.Split: divide em tabelas de tamanho fixo
- [x] M Table.SplitColumn: divide coluna com função separadora
- [x] M Table.TransformColumns: aplica função a colunas
- [x] M Table.TransformColumnTypes: muda tipos com cultura opcional
- [x] M Table.TransformRows: aplica função a cada linha e devolve lista
- [x] M Table.Transpose: troca linhas por colunas
- [x] M Table.Contains: testa se o registro existe como linha
- [x] M Table.ContainsAll: testa se todos os registros existem
- [x] M Table.ContainsAny: testa se algum registro existe
- [x] M Table.Distinct: remove linhas repetidas
- [x] M Table.IsDistinct: testa se não há repetidas
- [x] M Table.PositionOf: posição de uma linha
- [x] M Table.PositionOfAny: posição de qualquer das linhas
- [x] M Table.RemoveMatchingRows: remove as linhas indicadas
- [x] M Table.ReplaceMatchingRows: troca as linhas indicadas
- [x] M Table.AddRankColumn: coluna de classificação por critérios
- [x] M Table.Max: maior linha por critério
- [x] M Table.MaxN: maiores linhas por critério
- [x] M Table.Min: menor linha por critério
- [x] M Table.MinN: menores linhas por critério
- [x] M Table.Sort: ordena por colunas e direção
- [x] M Table.Buffer: guarda a tabela em memória, isolada de mudanças
- [x] M Table.StopFolding: impede que etapas seguintes vão para a fonte

## Funções M: lista

Fonte: https://learn.microsoft.com/en-us/powerquery-m/list-functions
- [x] M List.Count: número de itens
- [x] M List.IsEmpty: testa lista vazia
- [x] M List.NonNullCount: itens não nulos
- [x] M List.Alternate: pega e pula itens em padrão
- [x] M List.Buffer: guarda a lista em memória
- [x] M List.Distinct: remove repetidos
- [x] M List.FindText: itens que contêm o texto
- [x] M List.First: primeiro item ou padrão
- [x] M List.FirstN: N primeiros ou enquanto a condição valer
- [x] M List.InsertRange: insere valores numa posição
- [x] M List.IsDistinct: testa se não há repetidos
- [x] M List.Last: último item ou padrão
- [x] M List.LastN: N últimos
- [x] M List.MatchesAll: testa se todos atendem
- [x] M List.MatchesAny: testa se algum atende
- [x] M List.Positions: lista das posições
- [x] M List.Range: trecho a partir de posição
- [x] M List.Select: filtra por condição
- [x] M List.Single: único item, ou erro
- [x] M List.SingleOrDefault: único item, ou padrão se vazia
- [x] M List.Skip: pula itens do início
- [x] M List.Accumulate: acumula um resultado percorrendo a lista
- [x] M List.Combine: junta várias listas numa só
- [x] M List.RemoveFirstN: tira itens do início
- [x] M List.RemoveItems: tira itens presentes na segunda lista
- [x] M List.RemoveLastN: tira itens do fim
- [x] M List.RemoveMatchingItems: tira todas as ocorrências dos valores
- [x] M List.RemoveNulls: tira nulos
- [x] M List.RemoveRange: tira quantidade a partir de posição
- [x] M List.Repeat: repete a lista N vezes
- [x] M List.ReplaceMatchingItems: troca valores por pares antigo/novo
- [x] M List.ReplaceRange: troca um intervalo
- [x] M List.ReplaceValue: troca um valor com função substituidora
- [x] M List.Reverse: inverte a ordem
- [x] M List.Split: divide em listas de tamanho fixo
- [x] M List.Transform: aplica função a cada item
- [x] M List.TransformMany: aplica função que gera vários itens por item
- [x] M List.Zip: junta itens de mesma posição de várias listas
- [x] M List.AllTrue: testa se todas as expressões são verdadeiras
- [x] M List.AnyTrue: testa se alguma é verdadeira
- [x] M List.Contains: testa se contém o valor
- [x] M List.ContainsAll: testa se contém todos os valores
- [x] M List.ContainsAny: testa se contém algum valor
- [x] M List.PositionOf: posição de um valor
- [x] M List.PositionOfAny: primeira posição de qualquer valor
- [x] M List.Difference: itens da primeira que não estão na segunda
- [x] M List.Intersect: itens comuns
- [x] M List.Union: união das listas
- [x] M List.Max: maior valor ou padrão
- [x] M List.MaxN: maiores valores
- [x] M List.Median: mediana
- [x] M List.Min: menor valor ou padrão
- [x] M List.MinN: menores valores
- [x] M List.Sort: ordena com critério
- [x] M List.Percentile: percentis pelas probabilidades dadas
- [x] M List.Average: média de números, datas ou durações
- [x] M List.Mode: valor mais frequente
- [x] M List.Modes: todos os valores mais frequentes
- [x] M List.StandardDeviation: desvio padrão amostral
- [x] M List.Sum: soma
- [x] M List.Covariance: covariância entre duas listas
- [x] M List.Product: produto
- [x] M List.Dates: gera datas com início, quantidade e passo
- [x] M List.DateTimes: gera data/hora com início, quantidade e passo
- [x] M List.DateTimeZones: gera data/hora com fuso
- [x] M List.Durations: gera durações
- [x] M List.Generate: gera itens com início, condição e próximo
- [x] M List.Numbers: gera números com início, quantidade e passo
- [x] M List.Random: gera números aleatórios
- [x] M List.Times: gera horas com início, quantidade e passo

## Funções M: texto

Fonte: https://learn.microsoft.com/en-us/powerquery-m/text-functions
- [x] M Text.InferNumberType: deduz o tipo numérico do texto
- [x] M Text.Length: quantidade de caracteres
- [x] M Character.FromNumber: caractere do código
- [x] M Character.ToNumber: código do caractere
- [x] M Guid.From: converte valor em GUID
- [x] M Text.From: converte valor em texto
- [x] M Text.FromBinary: decodifica binário em texto com codificação
- [x] M Text.NewGuid: gera GUID novo
- [x] M Text.ToBinary: codifica texto em binário
- [x] M Text.ToList: lista de caracteres
- [x] M Text.At: caractere numa posição, contando de zero
- [x] M Text.Middle: trecho até um tamanho
- [x] M Text.Range: trecho com posição e quantidade
- [x] M Text.Start: N primeiros caracteres
- [x] M Text.End: N últimos caracteres
- [x] M Text.Insert: insere texto numa posição
- [x] M Text.Remove: remove caracteres indicados
- [x] M Text.RemoveRange: remove quantidade numa posição
- [x] M Text.Replace: troca todas as ocorrências
- [x] M Text.ReplaceRange: troca trecho por posição
- [x] M Text.Select: mantém só os caracteres indicados
- [x] M Text.Contains: testa se contém
- [x] M Text.EndsWith: testa o final
- [x] M Text.PositionOf: posição da ocorrência, -1 se não houver
- [x] M Text.PositionOfAny: posição do primeiro de vários caracteres
- [x] M Text.StartsWith: testa o início
- [x] M Text.AfterDelimiter: texto depois do delimitador
- [x] M Text.BeforeDelimiter: texto antes do delimitador
- [x] M Text.BetweenDelimiters: texto entre dois delimitadores
- [x] M Text.Clean: remove não imprimíveis
- [x] M Text.Combine: junta textos com separador
- [x] M Text.Format: preenche modelo com valores de lista ou registro
- [x] M Text.Lower: minúsculas
- [x] M Text.PadEnd: completa à direita até o tamanho
- [x] M Text.PadStart: completa à esquerda até o tamanho
- [x] M Text.Proper: primeira letra de cada palavra maiúscula
- [x] M Text.Repeat: repete o texto
- [x] M Text.Reverse: inverte os caracteres
- [x] M Text.Split: divide por separador
- [x] M Text.SplitAny: divide por qualquer dos caracteres
- [x] M Text.Trim: tira caracteres das pontas
- [x] M Text.TrimEnd: tira do fim
- [x] M Text.TrimStart: tira do início
- [x] M Text.Upper: maiúsculas

## Funções M: número e lógico

Fonte: https://learn.microsoft.com/en-us/powerquery-m/number-functions https://learn.microsoft.com/en-us/powerquery-m/logical-functions
- [x] M Byte.From: converte em inteiro de 8 bits sem sinal
- [x] M Currency.From: converte em moeda (4 casas)
- [x] M Decimal.From: converte em decimal
- [x] M Double.From: converte em ponto flutuante duplo
- [x] M Int8.From: converte em inteiro de 8 bits
- [x] M Int16.From: converte em inteiro de 16 bits
- [x] M Int32.From: converte em inteiro de 32 bits
- [x] M Int64.From: converte em inteiro de 64 bits
- [x] M Percentage.From: converte em porcentagem
- [x] M Single.From: converte em ponto flutuante simples
- [x] M Number.IsEven: testa par
- [x] M Number.IsNaN: testa não número
- [x] M Number.IsOdd: testa ímpar
- [x] M Number.From: converte valor em número
- [x] M Number.FromText: converte texto em número com cultura
- [x] M Number.ToText: converte número em texto com formato
- [x] M Number.Round: arredonda com casas e regra de meio
- [x] M Number.RoundAwayFromZero: arredonda para longe de zero
- [x] M Number.RoundDown: arredonda para baixo
- [x] M Number.RoundTowardZero: arredonda em direção a zero
- [x] M Number.RoundUp: arredonda para cima
- [x] M Number.Abs: valor absoluto
- [x] M Number.Combinations: número de combinações
- [x] M Number.Exp: exponencial
- [x] M Number.Factorial: fatorial
- [x] M Number.IntegerDivide: parte inteira da divisão
- [x] M Number.Ln: logaritmo natural
- [x] M Number.Log: logaritmo na base dada
- [x] M Number.Log10: logaritmo de base 10
- [x] M Number.Mod: resto
- [x] M Number.Permutations: número de permutações
- [x] M Number.Power: potência
- [x] M Number.Sign: sinal: 1, -1 ou 0
- [x] M Number.Sqrt: raiz quadrada
- [x] M Number.Random: aleatório entre 0 e 1
- [x] M Number.RandomBetween: aleatório entre dois números
- [x] M Number.Acos: arco cosseno
- [x] M Number.Asin: arco seno
- [x] M Number.Atan: arco tangente
- [x] M Number.Atan2: arco tangente da divisão de dois números
- [x] M Number.Cos: cosseno
- [x] M Number.Cosh: cosseno hiperbólico
- [x] M Number.Sin: seno
- [x] M Number.Sinh: seno hiperbólico
- [x] M Number.Tan: tangente
- [x] M Number.Tanh: tangente hiperbólica
- [x] M Number.BitwiseAnd: E bit a bit
- [x] M Number.BitwiseNot: negação bit a bit
- [x] M Number.BitwiseOr: OU bit a bit
- [x] M Number.BitwiseShiftLeft: desloca bits à esquerda
- [x] M Number.BitwiseShiftRight: desloca bits à direita
- [x] M Number.BitwiseXor: OU exclusivo bit a bit
- [x] M Logical.From: converte valor em lógico
- [x] M Logical.FromText: converte "true" e "false" em lógico
- [x] M Logical.ToText: converte lógico em texto

## Funções M: data

Fonte: https://learn.microsoft.com/en-us/powerquery-m/date-functions
- [x] M Date.AddDays: soma dias
- [x] M Date.AddWeeks: soma semanas
- [x] M Date.AddMonths: soma meses
- [x] M Date.AddQuarters: soma trimestres
- [x] M Date.AddYears: soma anos
- [x] M Date.Day: dia do mês
- [x] M Date.DayOfWeek: dia da semana de 0 a 6, com primeiro dia escolhido
- [x] M Date.DayOfWeekName: nome do dia da semana
- [x] M Date.DayOfYear: dia do ano
- [x] M Date.DaysInMonth: dias do mês
- [x] M Date.StartOfDay: início do dia
- [x] M Date.EndOfDay: fim do dia
- [x] M Date.StartOfWeek: início da semana
- [x] M Date.EndOfWeek: fim da semana
- [x] M Date.StartOfMonth: início do mês
- [x] M Date.EndOfMonth: fim do mês
- [x] M Date.StartOfQuarter: início do trimestre
- [x] M Date.EndOfQuarter: fim do trimestre
- [x] M Date.StartOfYear: início do ano
- [x] M Date.EndOfYear: fim do ano
- [x] M Date.IsInCurrentDay: testa se está no dia atual
- [x] M Date.IsInNextDay: testa se está no dia seguinte
- [x] M Date.IsInPreviousDay: testa se está no dia anterior
- [x] M Date.IsInNextNDays: testa se está nos próximos N dias
- [x] M Date.IsInPreviousNDays: testa se está nos últimos N dias
- [x] M Date.IsInCurrentWeek: testa se está na semana atual
- [x] M Date.IsInNextWeek: testa se está na semana seguinte
- [x] M Date.IsInPreviousWeek: testa se está na semana anterior
- [x] M Date.IsInNextNWeeks: testa se está nas próximas N semanas
- [x] M Date.IsInPreviousNWeeks: testa se está nas últimas N semanas
- [x] M Date.IsInCurrentMonth: testa se está no mês atual
- [x] M Date.IsInNextMonth: testa se está no mês seguinte
- [x] M Date.IsInPreviousMonth: testa se está no mês anterior
- [x] M Date.IsInNextNMonths: testa se está nos próximos N meses
- [x] M Date.IsInPreviousNMonths: testa se está nos últimos N meses
- [x] M Date.IsInCurrentQuarter: testa se está no trimestre atual
- [x] M Date.IsInNextQuarter: testa se está no trimestre seguinte
- [x] M Date.IsInPreviousQuarter: testa se está no trimestre anterior
- [x] M Date.IsInNextNQuarters: testa se está nos próximos N trimestres
- [x] M Date.IsInPreviousNQuarters: testa se está nos últimos N trimestres
- [x] M Date.IsInCurrentYear: testa se está no ano atual
- [x] M Date.IsInNextYear: testa se está no ano seguinte
- [x] M Date.IsInPreviousYear: testa se está no ano anterior
- [x] M Date.IsInNextNYears: testa se está nos próximos N anos
- [x] M Date.IsInPreviousNYears: testa se está nos últimos N anos
- [x] M Date.IsInYearToDate: testa se está no ano até hoje
- [x] M Date.IsLeapYear: testa ano bissexto
- [x] M Date.Month: número do mês
- [x] M Date.MonthName: nome do mês com cultura
- [x] M Date.QuarterOfYear: trimestre de 1 a 4
- [x] M Date.WeekOfMonth: semana no mês
- [x] M Date.WeekOfYear: semana no ano
- [x] M Date.Year: ano
- [x] M Date.From: converte valor em data
- [x] M Date.FromText: converte texto em data com formato e cultura
- [x] M Date.ToRecord: registro com ano, mês e dia
- [x] M Date.ToText: data em texto com formato
- [x] M #date: cria data de ano, mês e dia

## Funções M: data/hora, fuso, hora e duração

Fonte: https://learn.microsoft.com/en-us/powerquery-m/datetime-functions https://learn.microsoft.com/en-us/powerquery-m/datetimezone-functions https://learn.microsoft.com/en-us/powerquery-m/time-functions https://learn.microsoft.com/en-us/powerquery-m/duration-functions
- [x] M DateTime.AddZone: acrescenta fuso a data/hora
- [x] M DateTime.Date: parte da data
- [x] M DateTime.Time: parte da hora
- [x] M DateTime.LocalNow: agora no fuso local
- [x] M DateTime.FixedLocalNow: agora local, fixo durante a avaliação
- [x] M DateTime.From: converte valor em data/hora
- [x] M DateTime.FromFileTime: converte número de 64 bits de arquivo
- [x] M DateTime.FromText: converte texto em data/hora
- [x] M DateTime.ToRecord: registro com as partes
- [x] M DateTime.ToText: data/hora em texto
- [x] M #datetime: cria data/hora das partes
- [x] M DateTime.IsInCurrentHour: testa se está na hora atual
- [x] M DateTime.IsInNextHour: testa se está na hora seguinte
- [x] M DateTime.IsInPreviousHour: testa se está na hora anterior
- [x] M DateTime.IsInNextNHours: testa se está nas próximas N horas
- [x] M DateTime.IsInPreviousNHours: testa se está nas últimas N horas
- [x] M DateTime.IsInCurrentMinute: testa se está no minuto atual
- [x] M DateTime.IsInNextMinute: testa se está no minuto seguinte
- [x] M DateTime.IsInPreviousMinute: testa se está no minuto anterior
- [x] M DateTime.IsInNextNMinutes: testa se está nos próximos N minutos
- [x] M DateTime.IsInPreviousNMinutes: testa se está nos últimos N minutos
- [x] M DateTime.IsInCurrentSecond: testa se está no segundo atual
- [x] M DateTime.IsInNextSecond: testa se está no segundo seguinte
- [x] M DateTime.IsInPreviousSecond: testa se está no segundo anterior
- [x] M DateTime.IsInNextNSeconds: testa se está nos próximos N segundos
- [x] M DateTime.IsInPreviousNSeconds: testa se está nos últimos N segundos
- [x] M DateTimeZone.UtcNow: agora em UTC
- [x] M DateTimeZone.FixedUtcNow: agora em UTC, fixo durante a avaliação
- [x] M DateTimeZone.LocalNow: agora com fuso local
- [x] M DateTimeZone.FixedLocalNow: agora com fuso local, fixo
- [x] M DateTimeZone.From: converte valor em data/hora com fuso
- [x] M DateTimeZone.FromFileTime: converte número de arquivo
- [x] M DateTimeZone.FromText: converte texto com fuso
- [x] M DateTimeZone.RemoveZone: tira o fuso
- [x] M DateTimeZone.SwitchZone: muda para outro fuso
- [x] M DateTimeZone.ToLocal: converte para o fuso local
- [x] M DateTimeZone.ToUtc: converte para UTC
- [x] M DateTimeZone.ToRecord: registro com as partes
- [x] M DateTimeZone.ToText: texto com formato
- [x] M DateTimeZone.ZoneHours: horas do fuso
- [x] M DateTimeZone.ZoneMinutes: minutos do fuso
- [x] M #datetimezone: cria data/hora com deslocamento
- [x] M Time.EndOfHour: fim da hora
- [x] M Time.StartOfHour: início da hora
- [x] M Time.From: converte valor em hora
- [x] M Time.FromText: converte texto em hora
- [x] M Time.Hour: hora
- [x] M Time.Minute: minuto
- [x] M Time.Second: segundo
- [x] M Time.ToRecord: registro com as partes
- [x] M Time.ToText: hora em texto
- [x] M #time: cria hora das partes
- [x] M Duration.Days: parte de dias
- [x] M Duration.Hours: parte de horas
- [x] M Duration.Minutes: parte de minutos
- [x] M Duration.Seconds: parte de segundos
- [x] M Duration.TotalDays: duração toda em dias
- [x] M Duration.TotalHours: duração toda em horas
- [x] M Duration.TotalMinutes: duração toda em minutos
- [x] M Duration.TotalSeconds: duração toda em segundos
- [x] M Duration.From: converte valor em duração
- [x] M Duration.FromText: converte texto em duração
- [x] M Duration.ToRecord: registro com as partes
- [x] M Duration.ToText: texto no formato d.h:m:s
- [x] M #duration: cria duração de dias, horas, minutos e segundos

## Funções M: registro, valor e tipo

Fonte: https://learn.microsoft.com/en-us/powerquery-m/record-functions https://learn.microsoft.com/en-us/powerquery-m/value-functions https://learn.microsoft.com/en-us/powerquery-m/type-functions
- [x] M Record.FieldCount: número de campos
- [x] M Record.HasFields: testa se os campos existem
- [x] M Record.AddField: acrescenta campo
- [x] M Record.Combine: junta registros
- [x] M Record.RemoveFields: remove campos
- [x] M Record.RenameFields: renomeia campos
- [x] M Record.ReorderFields: reordena campos
- [x] M Record.TransformFields: aplica função a campos
- [x] M Record.Field: valor de um campo por nome dinâmico
- [x] M Record.FieldNames: nomes dos campos
- [x] M Record.FieldOrDefault: valor do campo ou padrão
- [x] M Record.FieldValues: valores dos campos
- [x] M Record.SelectFields: mantém só os campos indicados
- [x] M Record.FromList: registro a partir de lista e nomes
- [x] M Record.FromTable: registro a partir de tabela nome/valor
- [x] M Record.ToList: valores em lista
- [x] M Record.ToTable: tabela nome/valor
- [x] M Geography.FromWellKnownText: texto WKT geográfico em registro
- [x] M Geography.ToWellKnownText: ponto geográfico em WKT
- [x] M GeographyPoint.From: ponto geográfico por partes
- [x] M Geometry.FromWellKnownText: texto WKT geométrico em registro
- [x] M Geometry.ToWellKnownText: ponto geométrico em WKT
- [x] M GeometryPoint.From: ponto geométrico por partes
- [x] M Value.Alternates: planos de consulta alternativos
- [x] M Value.Compare: -1, 0 ou 1 conforme a comparação
- [x] M Value.Equals: testa igualdade
- [x] M Value.Expression: árvore de sintaxe do valor
- [x] M Value.VersionIdentity: identidade da versão do valor
- [x] M Value.Versions: versões disponíveis do valor
- [x] M Value.NativeQuery: roda consulta nativa numa fonte
- [x] M Value.NullableEquals: igualdade que pode ser nula
- [x] M Value.Optimize: versão otimizada da consulta
- [x] M Value.Type: tipo do valor
- [x] M Value.Add: soma com precisão escolhida
- [x] M Value.Divide: divide com precisão escolhida
- [x] M Value.Multiply: multiplica com precisão escolhida
- [x] M Value.Subtract: subtrai com precisão escolhida
- [x] M Value.As: devolve o valor se o tipo servir
- [x] M Value.Is: testa o tipo
- [x] M Value.ReplaceType: troca o tipo atribuído
- [x] M Value.FromText: deduz valor tipado de texto
- [x] M Value.Metadata: lê metadados
- [x] M Value.RemoveMetadata: remove metadados
- [x] M Value.ReplaceMetadata: troca metadados
- [x] M Embedded.Value: acessa valor por nome em mashup embutido
- [x] M Module.Versions: versões do módulo e dependências
- [x] M Variable.Value: valor de uma variável
- [x] M Variable.ValueOrDefault: valor de variável ou padrão
- [x] M Type.AddTableKey: acrescenta chave ao tipo tabela
- [x] M Type.ClosedRecord: versão fechada do tipo registro
- [x] M Type.Facets: facetas do tipo
- [x] M Type.ForFunction: tipo de função com parâmetros e retorno
- [x] M Type.ForRecord: tipo de registro a partir de campos
- [x] M Type.FunctionParameters: parâmetros do tipo função
- [x] M Type.FunctionRequiredParameters: número mínimo de parâmetros
- [x] M Type.FunctionReturn: tipo de retorno
- [x] M Type.Is: testa compatibilidade entre tipos
- [x] M Type.IsNullable: testa se aceita nulo
- [x] M Type.IsOpenRecord: testa registro aberto
- [x] M Type.ListItem: tipo do item da lista
- [x] M Type.NonNullable: tipo sem nulo
- [x] M Type.OpenRecord: versão aberta do registro
- [x] M Type.RecordFields: campos do tipo registro
- [x] M Type.ReplaceFacets: troca facetas
- [x] M Type.ReplaceTableKeys: troca chaves do tipo tabela
- [x] M Type.ReplaceTablePartitionKey: troca chave de partição do tipo
- [x] M Type.TableColumn: tipo de uma coluna
- [x] M Type.TableKeys: chaves do tipo tabela
- [x] M Type.TablePartitionKey: chave de partição do tipo
- [x] M Type.TableRow: tipo da linha
- [x] M Type.TableSchema: descrição das colunas do tipo
- [x] M Type.Union: união de tipos

## Funções M: binário, divisão, combinação e apoio

Fonte: https://learn.microsoft.com/en-us/powerquery-m/binary-functions https://learn.microsoft.com/en-us/powerquery-m/combiner-functions https://learn.microsoft.com/en-us/powerquery-m/comparer-functions https://learn.microsoft.com/en-us/powerquery-m/splitter-functions https://learn.microsoft.com/en-us/powerquery-m/replacer-functions https://learn.microsoft.com/en-us/powerquery-m/lines-functions https://learn.microsoft.com/en-us/powerquery-m/uri-functions https://learn.microsoft.com/en-us/powerquery-m/expression-functions
- [x] M Binary.ApproximateLength: tamanho aproximado
- [x] M Binary.Buffer: guarda binário em memória
- [x] M Binary.Combine: junta binários
- [x] M Binary.Compress: compacta (GZip, Deflate e outros)
- [x] M Binary.Decompress: descompacta
- [x] M Binary.From: converte valor em binário
- [x] M Binary.FromList: lista de números em binário
- [x] M Binary.FromText: decodifica Base64 ou hexadecimal
- [x] M Binary.InferContentType: deduz tipo MIME
- [x] M Binary.Length: tamanho em bytes
- [x] M Binary.Range: trecho por posição
- [x] M Binary.Split: divide em blocos
- [x] M Binary.ToList: lista de números
- [x] M Binary.ToText: codifica em Base64 ou hexadecimal
- [x] M Binary.View: binário com tratadores próprios
- [x] M Binary.ViewError: erro que não aciona plano alternativo no binário
- [x] M Binary.ViewFunction: função interceptável por visão de binário
- [x] M #binary: cria binário de números ou texto
- [x] M BinaryFormat.7BitEncodedSignedInteger: lê inteiro de 64 bits com sinal em blocos de 7 bits
- [x] M BinaryFormat.7BitEncodedUnsignedInteger: lê inteiro de 64 bits sem sinal em blocos de 7 bits
- [x] M BinaryFormat.Binary: lê sequência de bytes
- [x] M BinaryFormat.Byte: lê um byte
- [x] M BinaryFormat.ByteOrder: define ordem dos bytes
- [x] M BinaryFormat.Choice: escolhe o próximo formato conforme valor lido
- [x] M BinaryFormat.Decimal: lê decimal de 16 bytes
- [x] M BinaryFormat.Double: lê ponto flutuante de 8 bytes
- [x] M BinaryFormat.Group: lê grupo de itens com chave
- [x] M BinaryFormat.Length: limita quantos bytes ler
- [x] M BinaryFormat.List: lê sequência como lista
- [x] M BinaryFormat.Null: lê zero bytes e devolve nulo
- [x] M BinaryFormat.Record: lê registro com formatos por campo
- [x] M BinaryFormat.SignedInteger16: lê inteiro de 16 bits com sinal
- [x] M BinaryFormat.SignedInteger32: lê inteiro de 32 bits com sinal
- [x] M BinaryFormat.SignedInteger64: lê inteiro de 64 bits com sinal
- [x] M BinaryFormat.Single: lê ponto flutuante de 4 bytes
- [x] M BinaryFormat.Text: lê texto com codificação
- [x] M BinaryFormat.Transform: transforma o valor lido
- [x] M BinaryFormat.UnsignedInteger16: lê inteiro de 16 bits sem sinal
- [x] M BinaryFormat.UnsignedInteger32: lê inteiro de 32 bits sem sinal
- [x] M BinaryFormat.UnsignedInteger64: lê inteiro de 64 bits sem sinal
- [x] M Combiner.CombineTextByDelimiter: função que junta com um delimitador
- [x] M Combiner.CombineTextByEachDelimiter: função que junta com delimitadores em sequência
- [x] M Combiner.CombineTextByLengths: função que junta por tamanhos
- [x] M Combiner.CombineTextByPositions: função que junta por posições
- [x] M Combiner.CombineTextByRanges: função que junta por posição e tamanho
- [x] M Comparer.Equals: testa igualdade com comparador
- [x] M Comparer.FromCulture: comparador por cultura, com ou sem maiúsculas
- [x] M Comparer.Ordinal: comparador binário
- [x] M Comparer.OrdinalIgnoreCase: comparador binário sem diferenciar maiúsculas
- [x] M Splitter.SplitByNothing: função que não divide
- [x] M Splitter.SplitTextByCharacterTransition: função que divide na mudança de tipo de caractere
- [x] M Splitter.SplitTextByAnyDelimiter: função que divide por qualquer delimitador
- [x] M Splitter.SplitTextByDelimiter: função que divide por delimitador
- [x] M Splitter.SplitTextByEachDelimiter: função que divide por delimitadores em ordem
- [x] M Splitter.SplitTextByLengths: função que divide por tamanhos
- [x] M Splitter.SplitTextByPositions: função que divide por posições
- [x] M Splitter.SplitTextByRanges: função que divide por intervalos
- [x] M Splitter.SplitTextByRepeatedLengths: função que divide em tamanhos repetidos
- [x] M Splitter.SplitTextByWhitespace: função que divide por espaço em branco
- [x] M Replacer.ReplaceText: troca trecho de texto, usada em substituir valores
- [x] M Replacer.ReplaceValue: troca valor inteiro, usada em substituir valores
- [x] M Lines.FromBinary: linhas de um binário em lista
- [x] M Lines.FromText: linhas de um texto em lista
- [x] M Lines.ToBinary: lista de linhas em binário
- [x] M Lines.ToText: lista de linhas em texto
- [x] M Uri.BuildQueryString: registro em parâmetros de endereço
- [x] M Uri.Combine: junta base e caminho relativo
- [x] M Uri.EscapeDataString: codifica caracteres especiais (RFC 3986)
- [x] M Uri.Parts: divide o endereço em partes
- [x] M Expression.Constant: código M de um valor constante
- [x] M Expression.Evaluate: executa texto como código M
- [x] M Expression.Identifier: código M de um nome
- [x] M Diagnostics.ActivityId: identificador da execução
- [x] M Diagnostics.CorrelationId: identificador para correlacionar chamadas
- [x] M Diagnostics.Trace: registra mensagem de diagnóstico e devolve o valor
- [x] M Error.Record: registro de erro com motivo, mensagem e detalhe

## Funções M: acesso a dados

Fonte: https://learn.microsoft.com/en-us/powerquery-m/accessing-data-functions
- [ ] M Access.Database: estrutura de um banco Access
- [ ] M AdoDotNet.DataSource: esquema de fonte ADO.NET
- [ ] M AdoDotNet.Query: consulta nativa por ADO.NET
- [ ] M AnalysisServices.Database: cubos ou modelos de um banco Analysis Services
- [ ] M AnalysisServices.Databases: bancos Analysis Services de um servidor
- [ ] M Arrow.Document: lê documento Arrow
- [ ] M Arrow.FromBinary: converte binário Arrow
- [ ] M Arrow.ToBinary: gera binário Arrow
- [ ] M Csv.Document: CSV em tabela com delimitador, colunas, codificação e aspas
- [ ] M Cube.AddAndExpandDimensionColumn: acrescenta dimensão ao cubo
- [ ] M Cube.AddMeasureColumn: acrescenta medida do cubo
- [ ] M Cube.ApplyParameter: aplica parâmetro ao cubo
- [ ] M Cube.AttributeMemberId: identificador do membro
- [ ] M Cube.AttributeMemberProperty: propriedade do atributo
- [ ] M Cube.CollapseAndRemoveColumns: reduz a granularidade do cubo
- [ ] M Cube.Dimensions: dimensões disponíveis
- [ ] M Cube.DisplayFolders: árvore de pastas do cubo
- [ ] M Cube.MeasureProperties: propriedades de medidas
- [ ] M Cube.MeasureProperty: uma propriedade da medida
- [ ] M Cube.Measures: medidas disponíveis
- [ ] M Cube.Parameters: parâmetros aplicáveis
- [ ] M Cube.Properties: propriedades das dimensões
- [ ] M Cube.PropertyKey: chave de uma propriedade
- [ ] M Cube.ReplaceDimensions: troca o conjunto de dimensões
- [ ] M Cube.Transform: aplica lista de funções de cubo
- [ ] M DB2.Database: tabelas e visões do Db2
- [ ] M DeltaLake.Metadata: registro de transações de tabela Delta
- [ ] M DeltaLake.Table: conteúdo de tabela Delta
- [ ] M Essbase.Cubes: cubos Essbase
- [ ] M Excel.CurrentWorkbook: conteúdo da pasta de trabalho atual, só no Excel
- [ ] M Excel.Workbook: planilhas, tabelas e nomes de um arquivo Excel
- [ ] M File.Contents: bytes de um arquivo
- [ ] M Folder.Contents: arquivos e pastas de um diretório
- [ ] M Folder.Files: arquivos do diretório e subpastas
- [ ] M Hdfs.Contents: arquivos e pastas do Hadoop
- [ ] M Hdfs.Files: arquivos do Hadoop com subpastas
- [ ] M Html.Table: tabela por seletores CSS sobre HTML
- [ ] M Informix.Database: tabelas do Informix
- [ ] M Json.Document: lê JSON
- [ ] M Json.FromValue: gera JSON de um valor
- [ ] M Json.SchemaFromType: gera esquema JSON de um tipo
- [ ] M MySQL.Database: tabelas do MySQL
- [ ] M OData.Feed: tabelas de serviço OData
- [ ] M Odbc.DataSource: tabelas por ODBC
- [ ] M Odbc.InferOptions: deduz recursos SQL do driver
- [ ] M Odbc.Query: consulta nativa por ODBC
- [ ] M OleDb.DataSource: tabelas por OLE DB
- [ ] M OleDb.Query: consulta nativa por OLE DB
- [ ] M Oracle.Database: tabelas do Oracle
- [ ] M Pdf.Tables: tabelas de um PDF
- [ ] M PostgreSQL.Database: tabelas do PostgreSQL
- [ ] M RData.FromBinary: quadros de arquivo RData
- [ ] M SapBusinessWarehouse.Cubes: cubos do SAP BW
- [ ] M SapHana.Database: pacotes do SAP HANA
- [ ] M Soda.Feed: tabela de serviço SODA 2.0
- [ ] M Sql.Database: tabelas de um banco SQL Server
- [ ] M Sql.Databases: bancos de um SQL Server
- [ ] M Sybase.Database: tabelas do Sybase
- [ ] M Teradata.Database: tabelas do Teradata
- [ ] M Web.BrowserContents: HTML da página já processada pelo navegador
- [ ] M Web.Contents: conteúdo de endereço com cabeçalhos, consulta e tempo limite
- [ ] M Web.Headers: cabeçalhos HTTP da resposta
- [ ] M Web.Page: partes e tabelas de um HTML
- [ ] M WebAction.Request: requisição HTTP como ação
- [ ] M Xml.Document: XML em tabela hierárquica
- [ ] M Xml.Tables: XML em tabelas aninhadas achatadas
- 2ª fase M ActiveDirectory.Domains: domínios da floresta (domínio corporativo)
- 2ª fase M AdobeAnalytics.Cubes: conjuntos do Adobe Analytics (serviço externo)
- 2ª fase M AzureStorage.BlobContents: conteúdo de um blob (serviço de nuvem)
- 2ª fase M AzureStorage.Blobs: contêineres de uma conta (serviço de nuvem)
- 2ª fase M AzureStorage.DataLake: arquivos do data lake (serviço de nuvem)
- 2ª fase M AzureStorage.DataLakeContents: conteúdo de arquivo do data lake (serviço de nuvem)
- 2ª fase M AzureStorage.Tables: tabelas da conta (serviço de nuvem)
- 2ª fase M Exchange.Contents: itens da caixa Exchange (serviço de correio)
- [ ] M FabricAI.Prompt: envia texto a modelo de IA e devolve resposta por linha
- 2ª fase M GoogleAnalytics.Accounts: contas do Google Analytics (serviço externo)
- 2ª fase M HdInsight.Containers: contêineres do HDInsight (serviço de nuvem)
- 2ª fase M HdInsight.Contents: conteúdo do HDInsight (serviço de nuvem)
- 2ª fase M HdInsight.Files: arquivos do HDInsight (serviço de nuvem)
- 2ª fase M AccessControlEntry.ConditionToIdentities: identidades aceitas por uma condição (controle entre usuários)
- 2ª fase M Identity.From: cria identidade (controle entre usuários)
- 2ª fase M Identity.IsMemberOf: testa participação em grupo (controle entre usuários)
- 2ª fase M IdentityProvider.Default: provedor de identidade padrão (controle entre usuários)
- 2ª fase M Salesforce.Data: objetos do Salesforce (serviço externo)
- 2ª fase M Salesforce.Reports: relatórios do Salesforce (serviço externo)
- 2ª fase M SharePoint.Contents: pastas e arquivos do site (servidor compartilhado)
- 2ª fase M SharePoint.Files: arquivos do site (servidor compartilhado)
- 2ª fase M SharePoint.Tables: listas do site (servidor compartilhado)

## Visuais: gráficos de colunas, barras, linhas e área

Fonte: https://learn.microsoft.com/en-us/power-bi/visuals/power-bi-visualizations-overview https://learn.microsoft.com/en-us/power-bi/visuals/power-bi-visualization-column-charts https://learn.microsoft.com/en-us/power-bi/visuals/power-bi-line-chart https://learn.microsoft.com/en-us/power-bi/visuals/power-bi-visualization-basic-area-chart https://learn.microsoft.com/en-us/power-bi/visuals/power-bi-visualization-combo-chart https://learn.microsoft.com/en-us/power-bi/visuals/power-bi-visualization-customize-x-axis-and-y-axis
- [x] Gráfico de colunas empilhadas: séries somadas em cada categoria
- [x] Gráfico de colunas agrupadas: séries lado a lado
- [x] Gráfico de colunas 100% empilhadas: participação de cada série
- [x] Gráfico de barras empilhadas: séries somadas na horizontal
- [x] Gráfico de barras agrupadas: séries lado a lado na horizontal
- [x] Gráfico de barras 100% empilhadas: participação na horizontal
- [x] Gráfico de linhas: pontos ligados, uma linha por medida ou por valor da legenda
- [x] Gráfico de área: linha com preenchimento até o eixo, camadas transparentes
- [x] Gráfico de área empilhada: total acumulado das séries
- [x] Gráfico de área 100% empilhada: participação ao longo do eixo
- [x] Gráfico de linhas e colunas empilhadas: combina os dois com um ou dois eixos
- [x] Gráfico de linhas e colunas agrupadas: combina os dois com um ou dois eixos
- [x] Campos dos gráficos de eixo: eixo X, eixo Y, legenda, múltiplos pequenos e dicas de ferramenta
- [x] Eixo Y secundário: segunda escala para outra medida
- [x] Sincronizar eixos: mesma escala nos dois eixos quando mínimo e máximo ficam automáticos e o secundário oculto
- [x] Tipo do eixo: contínuo ou categórico
- [x] Intervalo do eixo: mínimo e máximo próprios ou por fx
- [x] Escala logarítmica: no lugar da linear
- [x] Inverter intervalo do eixo: valores crescem no sentido contrário
- [x] Título do eixo: texto, só título, só unidade ou ambos
- [x] Rótulos do eixo: fonte, cor, tamanho, unidade e casas
- [x] Concatenar rótulos do eixo: níveis da hierarquia numa linha ou em linhas separadas
- [x] Posição inicial da rolagem: começa no início ou no fim do eixo
- [x] Linhas de grade: horizontais e verticais, com cor, estilo e espessura
- [x] Controle deslizante de zoom: alças no eixo X ou Y, com rótulos e dicas
- [x] Cor da coluna ou barra: por série, por categoria ou por fx
- [x] Espaçamento entre colunas: distância entre categorias e séries
- [x] Cor da linha: por série, com degradê por condição e trecho da linha
- [x] Largura da linha: espessura por série
- [x] Estilo da linha: sólida, tracejada, pontilhada ou padrão próprio de traços
- [x] Pontas do tracejado: reta, redonda ou quadrada, com opção de escalar pela largura
- [x] Interpolação da linha: reta, suave (monótona ou cardinal) ou degrau
- [x] Marcadores: forma, tamanho e cor por série ou categoria
- [x] Rótulos de dados: posição, unidade, casas, cor, fundo e valor por série
- [x] Rótulos de total: soma no topo das pilhas
- [x] Rótulos da série: nome da linha ao lado dela, com cor da série e fundo
- [x] Fundo da área de plotagem: imagem e transparência

## Visuais: partes do todo, fluxo, dispersão e Gantt

Fonte: https://learn.microsoft.com/en-us/power-bi/visuals/desktop-ribbon-charts https://learn.microsoft.com/en-us/power-bi/visuals/power-bi-visualization-waterfall-charts https://learn.microsoft.com/en-us/power-bi/visuals/power-bi-visualization-pie-donut-chart https://learn.microsoft.com/en-us/power-bi/visuals/power-bi-visualization-treemaps https://learn.microsoft.com/en-us/power-bi/visuals/power-bi-visualization-funnel-charts https://learn.microsoft.com/en-us/power-bi/visuals/power-bi-visualization-scatter https://learn.microsoft.com/en-us/power-bi/visuals/power-bi-visualization-gantt https://learn.microsoft.com/en-us/power-bi/visuals/power-bi-visualization-gantt-create
- [x] Gráfico de faixas: maior valor sempre no topo de cada período, com fitas ligando as posições
- [x] Espaçamento das faixas: percentual da altura máxima da coluna
- [x] Cor da série nas faixas: igual à série ou cinza
- [x] Transparência das faixas: padrão 30
- [x] Borda das faixas: linha escura em cima e embaixo, desligada por padrão
- [x] Gráfico de cascata: saldo corrente com aumentos, reduções e total em cores próprias
- [x] Detalhamento da cascata: campo que explica a variação entre períodos
- [x] Máximo de detalhamentos da cascata: quantas categorias aparecem por ponto, ex.: 2
- [x] Gráfico de pizza: fatias por legenda, detalhes e valores
- [x] Gráfico de rosca: pizza com furo e raio interno ajustável
- [x] Valor central da rosca: total ou outra medida, com rótulo, imagem e fundo
- [x] Rótulos das fatias: categoria, valor, percentual e posição
- [x] Mapa de árvore: retângulos aninhados por categoria e detalhes, maior no canto superior esquerdo
- [x] Saturação do mapa de árvore: cor por valor; não combina com o campo Detalhes
- [x] Gráfico de funil: etapas em sequência com percentual da primeira e da anterior
- [x] Rótulo de taxa de conversão: percentual no topo e na base do funil
- [x] Gráfico de dispersão: dois eixos numéricos com legenda e valores
- [x] Gráfico de bolhas: dispersão com tamanho por medida
- [x] Gráfico de pontos: eixo X com categoria
- [x] Eixo de reprodução: anima os pontos ao longo do tempo
- [x] Tamanho das bolhas: ajuste relativo, ex.: -10, com opção de evitar corte na borda
- [x] Ajuste automático dos marcadores: tamanho conforme o espaço
- [x] Forma do marcador na dispersão: por série ou categoria
- [x] Quantidade de pontos na dispersão: volume de dados ajustável
- [x] Gráfico de Gantt: linhas por tarefa com início, fim, progresso e até 3 níveis de categoria (prévia)
- [x] Marco no Gantt: tarefa com fim vazio vira marcador
- [x] Progresso no Gantt: percentual dentro da barra, com altura, sobreposição ou contorno
- [x] Colunas extras no Gantt: responsável, situação e outras, com totais e largura própria
- [x] Cor do Gantt: cor única que desce às categorias com transparência de 0%, 70%, 80%, 90% e 100%
- [x] Eixo do Gantt: escala automática de ano a dia ou fixa por nível
- [x] Sombrear dias no Gantt: destaca fins de semana e outros dias
- [x] Zoom do eixo do Gantt: controle deslizante de período
- [x] Limite do Gantt: até 1.000 linhas

## Visuais: tabela e matriz

Fonte: https://learn.microsoft.com/en-us/power-bi/visuals/power-bi-visualization-tables https://learn.microsoft.com/en-us/power-bi/visuals/power-bi-visualization-matrix-visual https://learn.microsoft.com/en-us/power-bi/visuals/power-bi-visualization-matrix-visual-format-settings https://learn.microsoft.com/en-us/power-bi/visuals/power-bi-visualization-matrix-visual-considerations https://learn.microsoft.com/en-us/power-bi/create-reports/power-bi-sparklines-tables
- [x] Tabela: colunas com cabeçalho e linha de total
- [x] Matriz: linhas, colunas e valores com subtotais, como tabela dinâmica
- [x] Predefinições de estilo da grade: padrão, nenhum, mínimo, cabeçalho em negrito, linhas alternadas, contraste, chamativo, esparso e condensado
- [x] Layout compacto da matriz: hierarquia recuada numa só coluna
- [x] Layout de estrutura de tópicos da matriz: cada nível em coluna própria com total no topo
- [x] Layout tabular da matriz: níveis em colunas, sem recuo
- [x] Repetir cabeçalhos de linha: repete o nome em cada linha
- [x] Congelar cabeçalhos de linha: ficam visíveis ao rolar para o lado; ligado por padrão
- [x] Expandir e recolher na matriz: ícones + e - em linhas e colunas, de 8 a 60 pixels
- [x] Expansão automática da matriz: abre todos os níveis ao carregar
- [x] Limite de colunas da matriz: até 100 visíveis
- [x] Largura automática das colunas: ajustar ao conteúdo, crescer para caber ou fixa
- [x] Base do ajuste de largura: 20 primeiras colunas e 50 linhas
- [x] Larguras personalizadas: valor por coluna e botão para limpar
- [x] Largura de coluna por condição: fx muda a largura, inclusive para esconder
- [x] Redimensionar coluna: arraste ou menu da coluna
- [x] Grades horizontais e verticais: cor e largura de 1 a 10
- [x] Borda da grade: em tudo, cabeçalho de coluna, de linha ou valores; em cima, embaixo, esquerda e direita
- [x] Preenchimento de linha: espaço acima e abaixo
- [x] Tamanho de fonte global da grade: muda todos os textos juntos
- [x] Linhas em branco na matriz: separam grupos, com cor e borda
- [x] Cores alternadas da grade: texto e fundo por linha
- [x] Quebra de texto nas células: texto longo em várias linhas
- [x] Alternar valores para linhas: mostra medidas como linhas
- [x] Alinhamento de cabeçalho: esquerda, centro ou direita
- [x] Subtotais de linha: por nível, com rótulo, posição e formato
- [x] Subtotais de coluna: por nível, com rótulo e formato
- [x] Totais gerais: linha e coluna com rótulo e formato
- [x] Totais personalizados: soma, média, mínimo, máximo, contagem, contagem distinta ou nenhum
- [x] Formatar coluna específica: cor, alinhamento, unidade e casas, no cabeçalho, valores, subtotal ou total
- [x] Elementos de célula: fundo, fonte, barras, ícones e endereço por coluna
- [x] Ícone de URL: troca o endereço por um símbolo clicável
- [x] Tamanho da imagem na grade: altura e largura
- [x] Classificar tabela pelo cabeçalho: clique na coluna; Shift para várias
- [x] Reordenar colunas: arraste no painel de campos ou no cabeçalho
- [x] Copiar valor: conteúdo de uma célula
- [x] Copiar seleção: células escolhidas com cabeçalhos
- [x] Minigráfico: linha ou coluna dentro da célula, com eixo X e medida
- [x] Marcadores do minigráfico: maior, menor, primeiro, último, com cor, forma e tamanho
- [x] Limites do minigráfico: até 52 pontos por gráfico e 5 minigráficos por visual

## Visuais: cartão, KPI e medidor

Fonte: https://learn.microsoft.com/en-us/power-bi/visuals/power-bi-visualization-card https://learn.microsoft.com/en-us/power-bi/visuals/power-bi-visualization-kpi https://learn.microsoft.com/en-us/power-bi/visuals/power-bi-visualization-radial-gauge-charts
- [x] Cartão: um ou vários números em destaque no mesmo visual
- [x] Layout dos cartões: horizontal, vertical ou grade, com ordem de destaque, imagem e rótulos
- [x] Tamanho fixo dos cartões: altura e largura em pixels, com barra de rolagem
- [x] Ajustar cartões ao espaço: crescem para ocupar o visual
- [x] Categorias no cartão: repete os cartões por valor de um campo
- [x] Selecionar categoria no cartão: clique filtra os outros visuais; Ctrl marca várias
- [x] Cabeçalho de categoria no cartão: texto e imagem de fundo
- [x] Rótulos de referência: medidas de apoio com título, valor, detalhe e divisória
- [x] Imagem do cartão: grande, com encaixe e efeitos
- [x] Imagem do destaque: pequena, ao lado do valor, com posição e tamanho
- [x] Estado ao passar o mouse no cartão: muda imagem, cor e efeito
- [~] Gráfico de tendência no cartão: linha, coluna, barra ou mapa de forma (prévia) — linha, área, coluna e barra; falta o mapa de forma
- [x] Unidade do cartão: automática, nenhuma, mil, milhão e outras
- [x] Cartão antigo: visual clássico de um valor, ainda aberto em arquivos antigos
- [x] Cartão de várias linhas antigo: lista de campos por registro
- [x] KPI: indicador, tendência ao fundo e meta
- [x] Direção do KPI: maior é melhor ou menor é melhor, com três cores
- [x] Distância da meta do KPI: valor, percentual ou ambos
- [x] Rótulo de meta do KPI: ligar, desligar e formatar
- [x] Data no KPI: mostra o último ponto da tendência
- [x] Medidor radial: arco com valor, mínimo, máximo e meta
- [x] Valores do medidor: por campos ou digitados no formato
- [x] Cores e rótulos do medidor: preenchimento, meta, dados e destaque

## Visuais: mapas

Fonte: https://learn.microsoft.com/en-us/power-bi/visuals/power-bi-map-visualizations-overview https://learn.microsoft.com/en-us/power-bi/visuals/power-bi-shape-map https://learn.microsoft.com/en-us/power-bi/visuals/power-bi-visualization-filled-maps-choropleths https://learn.microsoft.com/en-us/power-bi/visuals/power-bi-visualizations-arcgis https://learn.microsoft.com/en-us/power-bi/visuals/power-bi-map-tips-and-tricks https://learn.microsoft.com/en-us/azure/azure-maps/power-bi-visual-getting-started https://learn.microsoft.com/en-us/azure/azure-maps/power-bi-visual-understanding-layers https://learn.microsoft.com/en-us/azure/azure-maps/power-bi-visual-add-bubble-layer https://learn.microsoft.com/en-us/azure/azure-maps/power-bi-visual-add-heat-map-layer https://learn.microsoft.com/en-us/azure/azure-maps/power-bi-visual-add-reference-layer https://learn.microsoft.com/en-us/azure/azure-maps/power-bi-visual-add-tile-layer https://learn.microsoft.com/en-us/azure/azure-maps/power-bi-visual-add-pie-chart-layer https://learn.microsoft.com/en-us/azure/azure-maps/power-bi-visual-add-bar-chart-layer
- [x] Mapa do Azure: mapa base com camadas, por endereço ou latitude e longitude
- [x] Estilos do mapa: em branco, cinza claro e escuro, contraste, noite, ruas, relevo e satélite
- [~] Elementos do mapa: rótulos, fronteiras, estados, municípios, prédios e ruas ligados ou não — sem fronteiras, estradas e prédios prontos; só por camadas ou blocos de imagem que a pessoa aponta
- [x] Controles do mapa: zoom, rotação, inclinação, estilo e seleção na área
- [x] Zoom automático do mapa: enquadra os dados
- [x] Camada de marcadores: bolhas, ícones ou imagem por endereço, com tamanho e borda
- [x] Agrupar bolhas: junta pontos próximos num círculo com contagem
- [x] Camada de barras 3D: caixa ou cilindro com altura, largura e transparência
- [x] Camada de mapa de calor: raio de 1 a 200 pixels (padrão 20), intensidade de 0 a 1 (padrão 0,5) e três cores
- [x] Camada de mapa preenchido: regiões coloridas por valor
- [x] Camada de pizza no mapa: fatias por legenda em cada ponto
- [x] Camada de caminhos: liga pontos em ordem para mostrar rotas
- [x] Camada de referência: arquivo GeoJSON, WKT, KML, SHP ou CSV, ou endereço
- [x] Estilo da camada de referência: preenchimento, borda e transparência por condição
- [x] Camada de blocos: mapa próprio por endereço {x}/{y}/{z}
- 2ª fase Camada de tráfego: trânsito ao vivo sobre o mapa (serviço de tráfego)
- [x] Ordem das camadas do mapa: acima ou abaixo dos rótulos e das ruas
- [x] Limites de valor da camada: mínimo e máximo para cortar extremos
- [x] Mapa de formas: regiões coloridas de mapas prontos ou próprios (prévia)
- [x] Projeção do mapa de formas: equirretangular, Mercator ou ortográfica
- [x] Mapa próprio no mapa de formas: arquivo TopoJSON ou GeoJSON com chaves
- [x] Chaves do tipo de mapa: lista dos nomes aceitos para casar com os dados
- [~] Cores do mapa de formas: por local, por legenda ou por saturação — existe; falta teste da legenda no mapa de forma
- [x] Mapa básico do Bing: bolhas por local; em descontinuação
- [x] Mapa coroplético do Bing: regiões sombreadas; em descontinuação
- 2ª fase Mapa ArcGIS: camadas, simbologia e referência da Esri (serviço da Esri)
- [x] Drill em mapas: país, estado e cidade como hierarquia
- [x] Categoria geográfica do campo: melhora a localização de endereços

## Visuais de IA e narrativa

Fonte: https://learn.microsoft.com/en-us/power-bi/visuals/power-bi-visualization-decomposition-tree https://learn.microsoft.com/en-us/power-bi/visuals/power-bi-visualization-influencers https://learn.microsoft.com/en-us/power-bi/visuals/power-bi-visualization-smart-narrative https://learn.microsoft.com/en-us/power-bi/visuals/power-bi-visualization-anomaly-detection https://learn.microsoft.com/en-us/power-bi/visuals/power-bi-visualization-q-and-a
- [x] Árvore de decomposição: abre uma medida por dimensões, na ordem que o leitor escolher
- [x] Divisão por IA na árvore: escolhe o campo com maior ou menor valor
- [x] Tipo de análise da árvore: absoluta ou relativa à média do nível
- [x] Bloquear nível da árvore: leitor não remove nem troca o nível
- [x] Barras por nível da árvore: quantidade mostrada e rolagem
- [x] Principais influenciadores: fatores que mais mudam o resultado, em ordem de peso
- [x] Alvo categórico nos influenciadores: probabilidade maior que nos demais, em vezes
- [x] Alvo numérico nos influenciadores: quanto aumenta ou diminui a média
- [x] Expandir por nos influenciadores: muda o detalhe da análise sem virar fator
- [x] Principais segmentos: grupos com combinação de fatores e alvo alto
- [x] Contagens nos influenciadores: anel na bolha com a parcela dos dados
- [x] Só mostrar valores influenciadores: caixa que filtra o gráfico lateral
- [x] Narrativa inteligente: texto automático de uma página ou visual
- [x] Valores dinâmicos na narrativa: números calculados que acompanham filtros
- [x] Editar narrativa: texto livre com formatação junto dos valores
- [x] Resumir visual: menu de contexto cria narrativa daquele visual
- [x] Ícone de narrativa no cabeçalho: resumo sob demanda
- [x] Detecção de anomalias: marca pontos fora do esperado em gráfico de linhas de tempo
- [x] Sensibilidade das anomalias: percentual que muda a quantidade marcada
- [x] Faixa esperada das anomalias: cor, estilo e transparência
- [x] Explicar anomalia: painel com fatores e força
- [x] Explicar por campos: escolhe quais campos entram na explicação
- [x] Requisitos das anomalias: mínimo de 4 pontos e uma só série
- [x] Visual de Perguntas e Respostas: pergunta em texto vira gráfico
- [x] Sugestões de perguntas: lista pronta clicável
- [x] Converter resposta em visual: transforma o resultado em gráfico comum

## Visuais: script, imagem, incorporados e galeria

Fonte: https://learn.microsoft.com/en-us/power-bi/visuals/power-bi-visualization-image-visual https://learn.microsoft.com/en-us/power-bi/visuals/paginated-report-visual https://learn.microsoft.com/en-us/power-bi/visuals/power-bi-visualization-powerapp https://learn.microsoft.com/en-us/power-bi/connect-data/desktop-python-visuals https://learn.microsoft.com/en-us/power-bi/create-reports/desktop-r-visuals https://learn.microsoft.com/en-us/power-bi/developer/visuals/power-bi-custom-visuals
- [x] Visual de imagem: arquivo do computador, endereço ou campo
- [x] Estados da imagem: todos, padrão, ao passar o mouse e pressionado
- [x] Encaixe da imagem: ajustar, preencher, centralizar ou esticar
- [x] Efeitos da imagem: exposição, contraste, saturação e desfoque
- [x] Visual Python: imagem gerada por script sobre os campos escolhidos
- [~] Visual R: imagem gerada por script sobre os campos escolhidos — o código existe, mas o R não está instalado nesta máquina e não foi testado
- [ ] Visual de relatório paginado: mostra o relatório ligado por parâmetros
- [ ] Barra e aplicação automática no visual paginado: liga ferramentas e filtros imediatos
- 2ª fase Visual do Power Apps: aplicativo dentro da página (serviço Power Apps)
- [x] Visual do Power Automate: botão que roda um fluxo
- [ ] Importar visual de arquivo: adiciona .pbiviz ao relatório
- 2ª fase Obter mais visuais: galeria pública com visuais certificados (loja on-line)
- 2ª fase Visuais da organização: catálogo interno (catálogo da empresa)
- [ ] Restaurar visuais padrão: desfaz a personalização do painel
- [ ] Fixar visual no painel: mantém visual importado entre arquivos

## Formatação comum dos visuais

Fonte: https://learn.microsoft.com/en-us/power-bi/visuals/power-bi-visualization-format-pane-overview https://learn.microsoft.com/en-us/power-bi/visuals/power-bi-visualizations-action-buttons https://learn.microsoft.com/en-us/power-bi/visuals/power-bi-visualization-customize-title-background-and-legend https://learn.microsoft.com/en-us/power-bi/visuals/power-bi-visualization-visual-tooltips https://learn.microsoft.com/en-us/power-bi/visuals/power-bi-visualization-help-tooltips https://learn.microsoft.com/en-us/power-bi/visuals/power-bi-visualization-small-multiples https://learn.microsoft.com/en-us/power-bi/visuals/power-bi-visualization-small-multiples-interact https://learn.microsoft.com/en-us/power-bi/create-reports/power-bi-display-units
- [x] Guias do painel de formato: Visual para o tipo e Geral para todos
- [x] Pesquisar no painel de formato: acha a opção pelo nome
- [x] Redefinir formato: volta um cartão ou tudo ao padrão
- [x] Tamanho do visual: altura e largura em pixels
- [x] Bloquear proporção: mantém a relação ao redimensionar
- [x] Posição do visual: horizontal e vertical em pixels
- [x] Preenchimento do visual: espaço interno nos quatro lados
- [x] Visual responsivo: muda o layout conforme o tamanho
- [x] Manter ordem das camadas: não traz o visual para a frente ao selecionar
- [x] Título do visual: texto fixo ou por fx, nível de título, fonte, cor, fundo, alinhamento e quebra
- [x] Subtítulo do visual: segunda linha com formato próprio
- [x] Divisória do título: cor, estilo, largura e opção de ignorar o preenchimento
- [x] Espaçamento do título: distância entre título, subtítulo, divisória e gráfico
- [x] Plano de fundo do visual: cor e transparência
- [x] Borda do visual: cor, cantos arredondados e espessura
- [x] Sombra do visual: cor, dentro ou fora, posição, desfoque, distância e ângulo
- [x] Brilho do visual: efeito em volta do contorno
- [x] Formato de dados do visual: máscara só para aquele visual, por medida ou coluna
- [x] Cabeçalho do visual: cor, borda, transparência e ícones escolhidos
- [x] Ícones do cabeçalho: drill, foco, filtro, mais opções, copiar, comentário, alerta e personalizar
- [x] Texto alternativo: descrição para leitor de tela, fixa ou por fx
- [x] Botão de filtro no visual: abre os filtros daquele visual por cima, com contagem dos ativos
- [x] Posição do botão de ação: dentro do título, acima ou abaixo
- [x] Legenda: posição, título, fonte, cor e estilo de linha e marcador
- [x] Dica de ferramenta padrão: campos do visual e extras com agregação
- [x] Só campos da dica: esconde os do visual e mostra os adicionados
- [x] Dica em forma de frase: modelo de texto com campos entre chaves e valores em negrito
- [x] Formato da dica: fonte, cor, fundo, transparência e ações
- [x] Dica de ajuda: ícone com texto ou página de explicação
- [x] Múltiplos pequenos: repete o gráfico por categoria em grade
- [x] Grade dos múltiplos pequenos: linhas e colunas até 6 por 6, com rolagem
- [x] Título dos múltiplos pequenos: posição, alinhamento e fonte
- [x] Clicar no título do múltiplo: destaca todos os dados daquela parte
- [x] Pincel de formatação: copia o formato de um visual para outro

## Formatação condicional

Fonte: https://learn.microsoft.com/en-us/power-bi/visuals/power-bi-visualization-conditional-formatting https://learn.microsoft.com/en-us/power-bi/visuals/power-bi-visualization-conditional-formatting-chart-line-legends https://learn.microsoft.com/en-us/power-bi/create-reports/desktop-conditional-table-formatting https://learn.microsoft.com/en-us/power-bi/create-reports/desktop-conditional-format-visual-titles https://learn.microsoft.com/en-us/power-bi/visuals/service-tips-and-tricks-for-color-formatting https://learn.microsoft.com/en-us/power-bi/create-reports/power-bi-hyperlinks-in-tables https://learn.microsoft.com/en-us/power-bi/create-reports/power-bi-images-tables
- [x] Botão fx: liga qualquer opção compatível a um campo ou medida
- [x] Estilo gradiente: mínimo e máximo, com cor central opcional
- [x] Limites do gradiente: menor e maior valor ou números próprios
- [x] Estilo por regras: faixas com condição e cor, por número ou percentual
- [x] Estilo por valor do campo: medida devolve cor em hex, RGB, HSL ou nome
- [x] Agregação da regra: soma, média, contagem e outras sobre o campo base
- [x] Formatar vazios: como zero, sem formato ou cor própria
- [x] Cor de fundo condicional: em células
- [x] Cor da fonte condicional: em células
- [x] Aplicar formato condicional a: só valores, valores e totais ou só totais
- [x] Barras de dados: cor positiva e negativa, direção, eixo, limites e só a barra
- [x] Ícones condicionais: conjuntos de setas, formas, indicadores e classificação, por regra
- [x] Posição do ícone condicional: à esquerda, à direita ou só o ícone
- [x] Ícone próprio por medida: endereço de imagem ou SVG
- [x] URL condicional: célula vira link vindo de outro campo
- [x] Título condicional: texto do título por medida de texto
- [x] Cor de dados condicional: colunas, barras, linhas, áreas, mapas e outros
- [x] Trecho de linha condicional: cada pedaço da linha com sua cor
- [x] Cor do tema por medida: nome de cor do tema no lugar do código
- [x] Aviso de campo com erro: ícone quando o campo da regra sumiu
- [x] Limpar formatação condicional: remove uma ou todas as regras do campo
- [x] Imagens em tabela: coluna marcada como URL da imagem, em tabela, matriz, segmentação e cartão
- [x] Links em tabela: coluna marcada como URL da Web, em texto, ícone ou outro campo

## Análises no gráfico

Fonte: https://learn.microsoft.com/en-us/power-bi/transform-model/desktop-analytics-pane https://learn.microsoft.com/en-us/power-bi/create-reports/desktop-high-density-sampling https://learn.microsoft.com/en-us/power-bi/create-reports/desktop-high-density-scatter-charts https://learn.microsoft.com/en-us/power-bi/visuals/power-bi-data-points https://learn.microsoft.com/en-us/power-bi/visuals/power-bi-visualization-anomaly-detection
- [x] Linha de tendência: direção geral, por série ou combinada
- [x] Linha constante no eixo X: referência vertical em valor fixo ou por fx
- [x] Linha constante no eixo Y: referência horizontal em valor fixo ou por fx
- [x] Linha de mínimo: menor valor da medida
- [x] Linha de máximo: maior valor da medida
- [x] Linha de média: média da medida
- [x] Linha de mediana: mediana da medida
- [x] Linha de percentil: percentil escolhido da medida
- [x] Formato da linha de referência: nome, cor, transparência, estilo, posição e rótulo
- [x] Sombreado da linha constante: preenche antes ou depois do valor
- [x] Sombreamento de simetria: na dispersão, mostra qual eixo tem valor maior
- [x] Linha de proporção: na dispersão, razão entre totais dos eixos
- [x] Barras de erro por campo: limites superior e inferior, absolutos ou relativos
- [x] Barras de erro por percentual: faixa calculada sobre a medida
- [x] Formato das barras de erro: cor, largura, borda, marcador e rótulo
- [x] Faixa de erro: área, linhas ou ambas, em gráfico de linhas
- [x] Barras de erro na dica: intervalo, absoluto, relativo ou oculto
- [x] Previsão: linha futura em gráfico de tempo com uma série
- [x] Opções da previsão: comprimento e intervalo de confiança
- [x] Formato da previsão: cor, estilo da linha e faixa de confiança
- [x] Marcador de anomalia: forma, tamanho, rotação, cor e borda
- [x] Amostragem de alta densidade em linhas: preserva picos ao reduzir pontos
- [x] Limite de séries: até 60 por visual
- [x] Limite de pontos: 3.500 na maioria, 10.000 em algumas dispersões, 30.000 no mapa e 150.000 em R
- [x] Amostragem de alta densidade na dispersão: mantém extremos e forma da nuvem
- [x] Redução de dados: por janela, primeiros, últimos ou amostra uniforme
- [~] Mostrar valor como: percentual do total geral, da coluna ou da linha — só % do total geral
- [ ] Mostrar itens sem dados: exibe categorias sem valor

## Filtros

Fonte: https://learn.microsoft.com/en-us/power-bi/create-reports/power-bi-reports-filters-and-highlighting https://learn.microsoft.com/en-us/power-bi/create-reports/power-bi-report-add-filter https://learn.microsoft.com/en-us/power-bi/create-reports/power-bi-report-filter https://learn.microsoft.com/en-us/power-bi/create-reports/power-bi-report-filter-types https://learn.microsoft.com/en-us/power-bi/create-reports/service-reports-visual-interactions https://learn.microsoft.com/en-us/power-bi/create-reports/desktop-multi-select https://learn.microsoft.com/en-us/power-bi/create-reports/service-interact-with-a-report-in-editing-view https://learn.microsoft.com/en-us/power-bi/create-reports/slicer-filter-relative-time https://learn.microsoft.com/en-us/power-bi/explore-reports/end-user-report-filter
- [x] Painel Filtros: cartões por nível, com o que está aplicado
- [x] Filtro de visual: vale para um visual
- [x] Filtro de página: vale para todos os visuais da página
- [x] Filtro de relatório: vale para todas as páginas
- [x] Filtro de detalhamento: contexto recebido de outra página
- [x] Filtro básico: lista com seleção, busca e contagem de linhas
- [x] Exigir seleção única no filtro: só um valor por vez
- [x] Filtro avançado: duas condições com e/ou
- [x] Condições de texto do filtro: contém, não contém, começa com, é, não é, em branco e vazio, com negações
- [x] Condições de número do filtro: menor, maior, igual, diferente e em branco
- [x] Condições de data do filtro: é, antes, depois, a partir de e em branco
- [x] Filtro N superiores: primeiros ou últimos N por um valor
- [x] Filtro de data relativa: último, este ou próximo, com quantidade e unidade; incluir hoje
- [x] Filtro de hora relativa: minutos ou horas a partir de agora
- [x] Filtro de medida: compara resultado agregado do visual
- [x] Incluir ou excluir ponto: menu de contexto cria filtro com a seleção
- [x] Filtro automático: criado para cada campo do visual
- [~] Filtro de drill-down: criado ao descer num item — filtra ao detalhar, sem cartão no painel
- [x] Filtro por endereço: recebido como parâmetro no link
- [x] Bloquear filtro: leitor vê e não muda
- [x] Ocultar filtro: leitor não vê
- [x] Renomear filtro: título próprio no cartão
- [x] Reordenar filtros: arraste dentro da seção
- [x] Classificar cartões de filtro: ordem crescente ou decrescente
- [x] Pesquisar no painel Filtros: acha cartão pelo nome
- [x] Ocultar painel Filtros: some para o leitor ou só na edição
- [x] Formatar painel Filtros: fundo, borda, título, cabeçalho e largura
- [x] Formatar cartões de filtro: aparência de disponível e de aplicado
- [x] Impedir mudança de tipo de filtro: trava básico ou avançado para o leitor
- [x] Salvar filtros do leitor: guarda ou não a última escolha
- [x] Botão Aplicar do painel: aplica todas as mudanças juntas
- [x] Limpar filtro: apaga a seleção do cartão
- [ ] Ver filtros que afetam o visual: lista no ícone do cabeçalho
- [x] Filtro cruzado: seleção num visual reduz os dados dos outros
- [x] Realce cruzado: seleção num visual apaga o que não é relacionado
- [x] Editar interações: escolhe filtrar, realçar ou nada entre dois visuais
- [x] Seleção múltipla de pontos: Ctrl e clique em um ou vários visuais
- [x] Seleção por retângulo: arraste com Ctrl ou Shift, ou tecla S no teclado

## Segmentações de dados

Fonte: https://learn.microsoft.com/en-us/power-bi/visuals/power-bi-visualization-slicers https://learn.microsoft.com/en-us/power-bi/visuals/power-bi-visualization-slicer-visual https://learn.microsoft.com/en-us/power-bi/visuals/power-bi-visualization-button-slicer https://learn.microsoft.com/en-us/power-bi/visuals/power-bi-visualization-list-slicer https://learn.microsoft.com/en-us/power-bi/visuals/power-bi-visualization-input-slicer https://learn.microsoft.com/en-us/power-bi/visuals/desktop-slicer-filter-date-range https://learn.microsoft.com/en-us/power-bi/create-reports/desktop-slicer-numeric-range https://learn.microsoft.com/en-us/power-bi/create-reports/slicer-filter-relative-time https://learn.microsoft.com/en-us/power-bi/create-reports/power-bi-slicer-filter-responsive https://learn.microsoft.com/en-us/power-bi/create-reports/power-bi-slicer-hierarchy-multiple-fields https://learn.microsoft.com/en-us/power-bi/create-reports/buttons-apply-all-clear-all-slicers
- [x] Segmentação de dados: filtro sempre visível na página
- [x] Segmentação em lista vertical: caixas de seleção
- [x] Segmentação suspensa: lista que abre ao clicar
- [x] Segmentação em bloco: valores como botões
- [x] Segmentação Entre: dois limites com controle deslizante
- [x] Segmentação Antes ou menor que: só limite final
- [x] Segmentação Depois ou maior que: só limite inicial
- [x] Segmentação de data relativa: último, próximo ou este, em dias, semanas, meses ou anos
- [x] Períodos de calendário na segmentação: semana, mês e ano inteiros
- [x] Segmentação de hora relativa: minutos ou horas
- [x] Seletor de data: calendário, controle deslizante e período relativo
- [x] Âncora do seletor de data: hoje, primeira data ou última data dos dados, com deslocamento
- [x] Data única no seletor: força um só dia
- [x] Seleção única na segmentação: um valor por vez
- [x] Seleção múltipla com Ctrl: exige a tecla ou aceita clique simples
- [x] Selecionar tudo na segmentação: opção no topo da lista
- [x] Limpar seleção da segmentação: ícone no cabeçalho
- [x] Pesquisar na segmentação: caixa de busca na lista
- [x] Mostrar selecionados primeiro: leva marcados ao topo
- [x] Resumo da segmentação: mostra a escolha no cabeçalho
- [x] Segmentação hierárquica: vários campos com expandir e recuo próprio
- [x] Ícone de hierarquia da segmentação: divisa, mais/menos ou acento
- [x] Segmentação responsiva: encolhe até virar ícone de filtro
- [x] Encaixe em números inteiros: controle deslizante pula de um em um
- [x] Sincronizar segmentações: escolhe em que páginas filtra e em quais aparece
- [x] Grupo de sincronização: une segmentações por nome, por campo e por filtro
- [~] Segmentação de botões: cartões clicáveis com imagem, rótulo e estados — clicáveis e com medida; falta teste da imagem
- [x] Layout da segmentação de botões: vertical, horizontal ou grade, fixo ou ajustado
- [x] Rótulo de realce nos botões: medida por item que reage a outros visuais
- [x] Forçar seleção: sempre um item marcado
- [~] Segmentação em lista nova: hierarquia, modo suspenso, busca e itens formatáveis — hierarquia, suspensa, busca e aparência testadas uma a uma; falta juntar tudo num estilo só
- [x] Restringir a nós finais: só o último nível pode ser marcado
- [x] Colar valores na segmentação: seleciona itens a partir da área de transferência
- [x] Segmentação de entrada: leitor digita o texto ou número do filtro
- [x] Operadores da segmentação de entrada: contém todos, contém algum, não contém, começa com, não começa, é e não é
- [x] Filtro numérico digitado: valor, maior que, menor que ou intervalo 1-2
- [x] Etiquetas da segmentação de entrada: editar, remover e agrupar valores
- [x] Modo de entrada sem coluna: guarda o texto digitado para uso em outra ação
- [x] Botão Aplicar todas as segmentações: só atualiza ao clicar
- [x] Botão Limpar todas as segmentações: desfaz todas de uma vez
- [x] Estilo da segmentação: cores de cabeçalho, itens, borda e controle deslizante

## Navegação: drill, detalhamento, dicas de página, indicadores e botões

Fonte: https://learn.microsoft.com/en-us/power-bi/create-reports/desktop-drillthrough https://learn.microsoft.com/en-us/power-bi/create-reports/desktop-tooltips https://learn.microsoft.com/en-us/power-bi/create-reports/desktop-bookmarks https://learn.microsoft.com/en-us/power-bi/create-reports/desktop-buttons https://learn.microsoft.com/en-us/power-bi/create-reports/power-bi-customize-button https://learn.microsoft.com/en-us/power-bi/create-reports/button-navigators https://learn.microsoft.com/en-us/power-bi/create-reports/buttons-apply-all-clear-all-slicers https://learn.microsoft.com/en-us/power-bi/create-reports/translytical-task-flow-overview https://learn.microsoft.com/en-us/power-bi/create-reports/power-bi-automate-visual https://learn.microsoft.com/en-us/power-bi/explore-reports/end-user-drill https://learn.microsoft.com/en-us/power-bi/create-reports/translytical-task-flow-button https://learn.microsoft.com/en-us/power-bi/create-reports/desktop-inline-hierarchy-labels https://learn.microsoft.com/en-us/power-bi/create-reports/translytical-task-flow-report-alerts
- [x] Fazer drill up: sobe um nível da hierarquia
- [x] Modo de drill down: clique num ponto desce só naquele item
- [x] Ir para o próximo nível: todos os itens passam ao nível de baixo
- [x] Expandir tudo um nível: mostra o nível de baixo junto do atual
- [x] Aplicar drill a: só o visual ou a página inteira
- [x] Página de detalhamento: página de destino filtrada pelo item clicado
- [~] Campos de detalhamento: por categoria ou por valor resumido — por categoria testado; falta teste por valor resumido
- [x] Manter todos os filtros no detalhamento: leva também os outros filtros
- [x] Botão Voltar automático: criado na página de detalhamento
- [x] Detalhamento entre relatórios: abre outro relatório com o mesmo campo
- [x] Botão de detalhamento: ação com página de destino; fica desativado sem seleção
- [x] Dica de página: página pequena aparece ao passar o mouse
- [x] Campos da dica de página: escolhem em quais dados ela aparece sozinha
- [~] Dica de página manual: escolhida no formato do visual — existe; falta teste
- [x] Tamanho de dica: modelo de tela próprio para dica de página
- [~] Indicador: guarda página, filtros, segmentações, seleção, ordem, drill e visibilidade — filtros, foco e visibilidade testados; falta teste de ordem e nível de detalhe
- [x] Opções do indicador: dados, exibição, página atual, todos os visuais ou só os escolhidos
- [x] Atualizar indicador: regrava com o estado atual
- [x] Renomear, excluir e reordenar indicadores: no painel de indicadores
- [x] Grupo de indicadores: reúne e separa itens
- [x] Exibir indicadores em sequência: apresentação com próximo e anterior
- [x] Navegador de indicadores: botões criados e atualizados sozinhos
- [x] Navegador de páginas: botões com nome e ordem das páginas
- [x] Páginas do navegador: mostrar ocultas, dicas ou escolher uma a uma
- [x] Layout do navegador: horizontal, vertical ou grade, com espaçamento
- [x] Botão com ação Voltar: volta à página anterior
- [x] Botão com ação de indicador: aplica um indicador
- [x] Botão com ação de navegação: vai a uma página, fixa ou por fx
- [x] Botão com ação de URL: abre endereço, fixo ou por fx
- [x] Botão de Perguntas e Respostas: abre a janela de perguntas
- [x] Botão de função de dados: grava, altera ou apaga dado na fonte e atualiza o relatório
- [x] Alerta dentro do relatório: aviso guardado como dado e mostrado conforme o contexto
- [x] Estados do botão: padrão, ao passar o mouse, pressionado, desabilitado e carregando
- [x] Forma do botão: retângulo, arredondado, seta, paralelogramo e outras
- [x] Ícone do botão: pronto ou próprio, com encaixe, posição e tamanho
- [x] Texto do botão: por estado, com fonte e alinhamento
- [x] Efeitos do botão: preenchimento, imagem, borda, sombra, brilho e rotação
- [x] Dica do botão: texto fixo ou por fx
- [x] Ação em formas e imagens: qualquer elemento vira link de navegação
- [x] Ctrl e clique no botão: testa a ação durante a edição
- [x] Entradas da função de dados: segmentação de botão, lista ou texto, campo ou medida viram parâmetros
- [x] Parâmetro opcional da função: usa o valor padrão se ficar vazio
- [x] Mensagem da função de dados: retorno de texto ou erro amigável ao leitor
- [x] Aviso dentro do relatório: notificação lida de uma tabela
- [ ] Rótulos de hierarquia em linha: mostra e classifica por todos os níveis ao expandir

## Página, tela, camadas e elementos

Fonte: https://learn.microsoft.com/en-us/power-bi/create-reports/power-bi-report-display-settings https://learn.microsoft.com/en-us/power-bi/create-reports/desktop-gridlines-snap-to-grid https://learn.microsoft.com/en-us/power-bi/create-reports/desktop-grouping-visuals https://learn.microsoft.com/en-us/power-bi/create-reports/power-bi-reports-add-text-and-shapes https://learn.microsoft.com/en-us/power-bi/create-reports/service-add-hyperlink-to-text-box https://learn.microsoft.com/en-us/power-bi/create-reports/desktop-visual-elements-for-reports https://learn.microsoft.com/en-us/power-bi/create-reports/power-bi-set-landing-page https://learn.microsoft.com/en-us/power-bi/create-reports/desktop-report-view https://learn.microsoft.com/en-us/power-bi/create-reports/power-bi-design-ribbon https://learn.microsoft.com/en-us/power-bi/visuals/power-bi-visualization-move-and-resize https://learn.microsoft.com/en-us/power-bi/visuals/power-bi-visualization-copy-paste
- [x] Renomear página: duplo clique na guia
- [x] Reordenar páginas: arraste das guias
- [x] Página inicial do relatório: só uma por arquivo, abre primeiro
- [x] Exibição da página: ajustar à página, à largura ou tamanho real
- [x] Tamanho da página: 16:9, 4:3, carta, dica ou personalizado
- [x] Tamanhos prontos de tela: 1280x720, 1920x1080, 2560x1440 e 3840x2160
- [x] Alinhamento vertical da página: em cima, no meio ou embaixo
- [x] Tela de fundo: cor, imagem, encaixe e transparência da página
- [x] Papel de parede: cor ou imagem fora da página; padrão branco
- [x] Linhas de grade da tela: guia visual para posicionar
- [x] Ajustar à grade: encaixa ao mover e redimensionar
- [x] Guias inteligentes: mostram alinhamento com outros objetos ao arrastar
- [x] Bloquear objetos: impede mover e redimensionar
- [x] Mover visual: arraste ou setas; Shift dá passos maiores
- [x] Redimensionar visual: alças ou medidas exatas
- [x] Copiar e colar visual: na página, entre páginas e entre arquivos
- [x] Copiar visual como imagem: inclui título e legenda
- [x] Alinhar visuais: esquerda, centro, direita, em cima, no meio e embaixo
- [x] Distribuir visuais: espaços iguais na horizontal ou vertical
- [x] Trazer para frente: um passo ou à frente de todos
- [x] Enviar para trás: um passo ou atrás de todos
- [x] Painel Seleção: lista objetos com mostrar, ocultar, renomear e reordenar
- [x] Ordem das camadas: mudar pelo painel Seleção
- [x] Ordem de tabulação: sequência de leitura pelo teclado, por objeto
- [x] Agrupar visuais: move e formata em conjunto; aceita grupo dentro de grupo
- [x] Mesclar grupos: une dois grupos num só
- [x] Fundo do grupo: cor atrás dos itens
- [x] Selecionar vários visuais: Ctrl e clique ou retângulo
- [x] Caixa de texto: fonte, tamanho, cor, alinhamento, listas, sobrescrito e subscrito
- [x] Link na caixa de texto: endereço em parte do texto
- [x] Valor dinâmico na caixa de texto: medida com unidade, casas de 0 a 15 e cor
- [x] Formas: retângulos, setas, linhas, estrelas e outras com texto, rotação e borda
- [~] Inserir imagem: arquivo do computador com encaixe e efeito — sem efeitos
- [x] Cabeçalho moderno do visual: ícones sobrepostos sem ocupar espaço do gráfico

## Temas

Fonte: https://learn.microsoft.com/en-us/power-bi/create-reports/desktop-report-themes https://learn.microsoft.com/en-us/power-bi/create-reports/report-themes-create-custom https://learn.microsoft.com/en-us/power-bi/create-reports/power-bi-visual-style-presets https://learn.microsoft.com/en-us/power-bi/create-reports/power-bi-reports-visual-defaults https://learn.microsoft.com/en-us/power-bi/create-reports/desktop-organizational-themes
- [x] Galeria de temas: prontos, com claros, escuros e para daltonismo
- [x] Voltar ao tema padrão: remove tema aplicado
- [x] Tema base: Fluent 2, Clássico 2026 ou Clássico 2018
- [x] Personalizar tema: cores, textos, visuais, página e painel de filtros
- [x] Importar tema: arquivo JSON
- [x] Baixar tema: exporta o atual em JSON
- [x] Cores de dados do tema: lista em ordem, com variações geradas quando acabam
- [x] Cores de sentimento do tema: bom, neutro e ruim, usadas na cascata e no KPI
- [x] Cores divergentes do tema: máximo, centro, mínimo e nulo para gradientes
- [x] Cores estruturais do tema: níveis de texto, fundos, realce da tabela e links
- [x] Classes de texto do tema: destaque, cabeçalho, título e rótulo, com fonte, tamanho e cor
- [x] Estilos de visual no tema: padrão de qualquer opção de formato por tipo de visual
- [x] Página no tema: tamanho, fundo e papel de parede padrão
- [~] Cor personalizada: hexadecimal ou RGB no seletor, com cores recentes — existe; falta teste
- [x] Predefinição de estilo: grupo de formatos com nome por tipo de visual
- [x] Salvar predefinição a partir do visual: grava o formato atual no tema
- [x] Predefinição padrão: aplicada em visuais novos daquele tipo
- [x] Validação do tema: esquema JSON aponta erro ao importar
- 2ª fase Temas da organização: galeria mantida pelo administrador (compartilhados na empresa)

## Layout de celular

Fonte: https://learn.microsoft.com/en-us/power-bi/create-reports/power-bi-create-mobile-optimized-report-about https://learn.microsoft.com/en-us/power-bi/create-reports/power-bi-create-mobile-optimized-report-mobile-layout-view https://learn.microsoft.com/en-us/power-bi/create-reports/power-bi-create-mobile-optimized-report-initial-layout https://learn.microsoft.com/en-us/power-bi/create-reports/power-bi-create-mobile-optimized-report-format-visuals https://learn.microsoft.com/en-us/power-bi/create-reports/power-bi-create-mobile-optimized-report-order-layers
- [x] Exibição de layout móvel: tela retrato por página
- [x] Criar layout móvel automático: distribui os visuais lendo da esquerda para a direita
- [x] Painel Visuais da página: arrasta itens para a tela do celular
- [x] Remover todos da tela móvel: sem apagar da página original
- [x] Filtrar visuais por situação: visíveis ou ocultos
- [x] Formato só do celular: muda fonte, grade e forma sem alterar o computador
- [x] Desfazer formato móvel: volta a herdar do computador por opção ou visual
- [x] Camadas no celular: ordem própria pelo painel Seleção
- [x] Visual fora do layout móvel: não aparece no celular

## Dados do visual e agregação

Fonte: https://learn.microsoft.com/en-us/power-bi/visuals/power-bi-visualization-export-data https://learn.microsoft.com/en-us/power-bi/visuals/service-reports-show-data https://learn.microsoft.com/en-us/power-bi/create-reports/service-aggregates https://learn.microsoft.com/en-us/power-bi/create-reports/desktop-grouping-and-binning https://learn.microsoft.com/en-us/power-bi/create-reports/desktop-sort-by-column https://learn.microsoft.com/en-us/power-bi/create-reports/desktop-insights https://learn.microsoft.com/en-us/power-bi/create-reports/desktop-insights-find-where-different https://learn.microsoft.com/en-us/power-bi/create-reports/service-insights https://learn.microsoft.com/en-us/power-bi/create-reports/desktop-show-value-as https://learn.microsoft.com/en-us/power-bi/create-reports/power-bi-personalize-visuals https://learn.microsoft.com/en-us/power-bi/explore-reports/end-user-change-sort https://learn.microsoft.com/en-us/power-bi/explore-reports/end-user-spotlight https://learn.microsoft.com/en-us/power-bi/explore-reports/explore-data-service https://learn.microsoft.com/en-us/power-bi/explore-reports/end-user-insight-types
- [~] Alterar resumo do campo: não resumir, soma, média, mínimo, máximo, contagem, contagem distinta, desvio, variância e mediana — todas as opções; falta conferir o valor calculado
- [~] Resumo de campo de texto: primeiro, último, contagem distinta e contagem — só as contagens; falta teste
- [x] Renomear campo só no visual: não muda o modelo
- [~] Mostrar como tabela: dados do gráfico embaixo ou ao lado — abre numa janela, não ao lado
- [ ] Mostrar tabela do ponto: registros por trás do item clicado
- [~] Exportar dados resumidos: valores do visual com filtros aplicados — falta teste com filtro aplicado
- [~] Exportar dados subjacentes: linhas do modelo, conforme permissão do arquivo — exporta a tabela inteira, sem os filtros do visual
- [x] Exportar em CSV: até 30.000 linhas
- [x] Exportar em XLSX: até 150.000 linhas
- [ ] Exportar com layout atual: tabela e matriz como aparecem
- 2ª fase Exportar com conexão ao vivo: Excel ligado ao modelo, até 500.000 linhas (modelo publicado)
- [ ] Opção de exportação do relatório: nada, só resumido ou resumido e subjacente
- [x] Classificar eixo: por qualquer campo do visual, crescente ou decrescente
- [x] Modo de foco: visual em tela cheia dentro do relatório
- [ ] Destaque: esmaece os outros visuais
- [ ] Explicar aumento ou diminuição: gráficos com as causas da variação entre dois pontos
- [ ] Encontrar onde a distribuição é diferente: compara a parte com o todo
- [ ] Insights rápidos: até 32 cartões com achados automáticos do modelo
- [ ] Tipos de insight: maiores e menores, mudança, correlação, constante, dominante, atípico, tendência, sazonalidade e proporção estável
- [ ] Personalizar visual: leitor muda tipo, campos, legenda e agregação sem alterar o original
- [ ] Perspectiva na personalização: limita os campos oferecidos
- [ ] Desfazer personalização: por visual ou no relatório todo
- [ ] Explorar dados: tela livre para montar matriz e gráfico a partir de um visual
- [ ] Resumo automático na exploração: grade e gráfico lado a lado ou empilhados

## Desempenho e otimização

Fonte: https://learn.microsoft.com/en-us/power-bi/create-reports/performance-analyzer https://learn.microsoft.com/en-us/power-bi/create-reports/desktop-set-visual-query-limits https://learn.microsoft.com/en-us/power-bi/create-reports/desktop-optimize-ribbon https://learn.microsoft.com/en-us/power-bi/create-reports/desktop-optimize-ribbon-scenarios https://learn.microsoft.com/en-us/power-bi/transform-model/desktop-evaluation-configuration
- [x] Analisador de desempenho: mede o tempo de cada visual
- [x] Iniciar e parar gravação: mede enquanto se usa o relatório
- [x] Atualizar visuais no analisador: todos ou só um
- [x] Consulta DAX do visual: tempo e cópia do texto
- [ ] Consulta direta do visual: tempo da fonte externa
- [x] Exibição do visual: tempo de desenho
- [x] Outros no analisador: preparo e espera por outros visuais
- [x] Exportar medições: arquivo JSON
- [x] Ordenar medições: por tempo em cada coluna
- [x] Executar consulta na exibição DAX: abre a consulta copiada para testar
- [x] Limites de consulta simulados: compartilhada, premium, Analysis Services, próprios ou nenhum
- [x] Tempo limite de consulta: 225 segundos na capacidade e 600 no Analysis Services
- [x] Atualizar visuais pausados: roda todos sob demanda
- [x] Predefinições de otimização: interatividade, redução de consulta ou própria
- [ ] Máximo de avaliações simultâneas: quantas consultas o editor roda juntas
- [ ] Memória por avaliação: limite usado em cada consulta
- [ ] Trabalhos simultâneos: tabelas carregadas em paralelo, com Padrão, Um ou Próprio

## Acessibilidade

Fonte: https://learn.microsoft.com/en-us/power-bi/create-reports/desktop-accessibility-overview https://learn.microsoft.com/en-us/power-bi/create-reports/desktop-accessibility-creating-reports https://learn.microsoft.com/en-us/power-bi/create-reports/desktop-accessibility-creating-tools https://learn.microsoft.com/en-us/power-bi/create-reports/desktop-accessibility-consuming-tools
- [~] Navegação completa por teclado: painéis, faixa, tela, visuais e pontos — Tab chega aos visuais e botões, não aos pontos; falta teste
- [~] Leitor de tela: lê título, tipo do visual, texto alternativo e valores — lê só o título do visual; falta teste
- [ ] Alto contraste: segue o tema do sistema ou o escolhido
- [~] Tabela acessível de dados: valores do visual em grade para leitura — numa janela; falta teste pelo teclado
- [ ] Mostrar visuais como tabelas: todo o relatório em grades (prévia)
- [ ] Ocultar da ordem de tabulação: itens decorativos ficam fora da leitura
- [ ] Marcadores por série: diferenciam sem depender de cor
- [ ] Aviso de atalhos: tecla ? mostra a lista
- [ ] Janelas acessíveis: medidas rápidas, formato condicional, perguntas e avisos operáveis pelo teclado

## Atalhos de teclado do relatório e do modelo

Fonte: https://learn.microsoft.com/en-us/power-bi/create-reports/desktop-accessibility-keyboard-shortcuts
- [ ] Ctrl+F6: passa o foco entre seções
- [ ] Tab e Shift+Tab: avança e volta dentro da seção
- [ ] Enter ou Espaço: marca e desmarca objeto
- [ ] Ctrl+Espaço: marca vários objetos
- [~] Alt: mostra dicas de tecla da faixa — existe; falta teste
- [ ] Alt+Shift+F10: foco no menu do visual
- [ ] Alt+Shift+F11: mostra os dados do visual
- [ ] Ctrl+Seta direita: entra no visual
- [~] Esc: sai da camada ou do visual — sai do foco e limpa a seleção
- [ ] Ctrl+Enter: marca vários pontos
- [ ] Ctrl+Shift+C: limpa a seleção
- [ ] Ctrl+H: mostra ou oculta a dica
- [~] Setas no visual selecionado: movem pouco; com Shift, movem mais — com Shift move menos (1 px)
- [ ] Ctrl+G no relatório: agrupa visuais
- [ ] Ctrl+Home e Ctrl+End na tabela: primeira e última célula
- [ ] Page Up e Page Down na tabela: primeira e última linha visível
- [ ] Shift+Setas na tabela: marca linhas seguidas
- [ ] Ctrl+Alt+O: abre o link da célula
- [ ] Shift+F10: menu de contexto
- [ ] Shift+Seta direita na matriz: expande
- [ ] Shift+Seta esquerda na matriz: recolhe
- [ ] Alt+Shift+1: recolhe todas as tabelas do painel
- [ ] Alt+Shift+9: expande todas as tabelas do painel
- [ ] Ctrl+Mais e Ctrl+Menos: zoom da tela
- [ ] Alt+Page Up e Alt+Page Down: rola para os lados
- [ ] Setas, Home e End na segmentação: anda entre itens
- [ ] F6: ativa o painel Seleção
- [ ] Ctrl+Shift+F: sobe uma camada
- [ ] Ctrl+Shift+B: desce uma camada
- [ ] Ctrl+Shift+S: mostra ou oculta objeto
- [ ] Ctrl+Tab ao inserir dados: sai da grade
- [ ] Ctrl+Alt+R no modelo: vai do cartão à relação
- [ ] Shift+Alt+R no modelo: volta ao cartão anterior
- [ ] Enter na relação: abre propriedades

## Atalhos do editor de fórmulas DAX

Fonte: https://learn.microsoft.com/en-us/power-bi/create-reports/desktop-accessibility-keyboard-shortcuts
- [~] Enter ou Ctrl+Enter na fórmula: confirma — existe; falta teste
- [~] Shift+Enter: nova linha abaixo — existe; falta teste
- [ ] Ctrl+Shift+Enter: nova linha acima
- [ ] Ctrl+G na fórmula: vai para a linha
- [ ] Alt+Seta: move a linha
- [ ] Shift+Alt+Seta: copia a linha
- [ ] Ctrl+Shift+K: apaga a linha
- [~] Ctrl+Del: apaga a palavra — tecla do próprio campo de texto; falta teste
- [ ] Ctrl+Shift+barra invertida: vai ao parêntese par
- [~] Ctrl+Home e Ctrl+End na fórmula: início e fim do código — tecla do próprio campo de texto; falta teste
- [ ] Ctrl+]: aumenta o recuo
- [ ] Ctrl+[: diminui o recuo
- [ ] Alt+Clique: cria outro cursor
- [ ] Ctrl+Alt+Setas: cursor em várias linhas
- [ ] Ctrl+L: marca a linha
- [ ] Ctrl+Shift+L: marca todas as ocorrências da seleção
- [ ] Ctrl+F2: marca todas as ocorrências da palavra
- [ ] Ctrl+D: marca a próxima ocorrência
- [ ] Ctrl+/: comenta ou tira o comentário
- [ ] Ctrl+Espaço na fórmula: mostra sugestões
- [ ] Ctrl+I: mostra ou oculta detalhes da sugestão
- [ ] Ctrl+J: expande ou recolhe a barra
- [ ] Ctrl+M na fórmula: solta o Tab para sair da barra
- [ ] Ctrl+Mais e Ctrl+Menos na fórmula: tamanho da letra

## Atalhos do editor de consultas

Fonte: https://learn.microsoft.com/en-us/power-query/keyboard-shortcuts
- [x] Ctrl+Alt+D: obter dados
- [x] Ctrl+Alt+T: inserir dados
- [x] Ctrl+M na consulta: consulta em branco
- [x] Ctrl+Shift+M: editor avançado
- [x] Ctrl+Alt+C: coluna personalizada
- [x] Ctrl+K: escolher colunas
- [x] Ctrl+G na consulta: ir para coluna
- [x] Ctrl+E: coluna de exemplos
- [x] Alt+F5: atualizar a consulta
- [x] Alt+Q: pesquisar comandos
- [x] Alt+Seta para baixo: menu de filtro da coluna
- [x] Ctrl+Seta para baixo no cabeçalho: menu de tipo

## Copilot e preparo dos dados para IA

Fonte: https://learn.microsoft.com/en-us/power-bi/create-reports/copilot-introduction https://learn.microsoft.com/en-us/power-bi/create-reports/copilot-power-bi-desktop https://learn.microsoft.com/en-us/power-bi/create-reports/copilot-reports-overview https://learn.microsoft.com/en-us/power-bi/create-reports/copilot-create-reports https://learn.microsoft.com/en-us/power-bi/create-reports/copilot-create-narrative https://learn.microsoft.com/en-us/power-bi/create-reports/copilot-ask-data-question https://learn.microsoft.com/en-us/power-bi/create-reports/copilot-semantic-models https://learn.microsoft.com/en-us/power-bi/create-reports/copilot-prepare-data-ai https://learn.microsoft.com/en-us/power-bi/create-reports/copilot-prepare-data-ai-data-schema https://learn.microsoft.com/en-us/power-bi/create-reports/copilot-prepare-data-ai-instructions https://learn.microsoft.com/en-us/power-bi/create-reports/copilot-prepare-data-ai-verified-answers https://learn.microsoft.com/en-us/power-bi/create-reports/copilot-search-new-content https://learn.microsoft.com/en-us/power-bi/transform-model/copilot-web-modeling
- [ ] Painel do Copilot: conversa ao lado do relatório ou do modelo
- [ ] Sugerir conteúdo: esboço de páginas com base nos dados
- [ ] Criar página com o Copilot: visuais escolhidos a partir do pedido
- [ ] Editar visuais com o Copilot: adicionar, trocar tipo ou campo e excluir
- [ ] Desfazer ação do Copilot: volta as últimas mudanças feitas por ele
- [~] Resumir relatório: texto da página ou do relatório, com referência aos visuais — só a página, sem referência aos visuais
- [ ] Resumir modelo: explica tabelas e possíveis usos
- [~] Perguntar aos dados: resposta em texto, número ou gráfico, mesmo fora do relatório — só vira gráfico, sem resposta em texto
- [ ] Ver raciocínio da resposta: filtros e cálculo usados
- [~] Narrativa com Copilot: visual de resumo com páginas ou visuais incluídos e notas de origem — resumo da página, sem escolher visuais nem notas de origem
- [ ] Ajustar resumo por pedido: muda tom, tamanho e foco; pedido até 10.000 caracteres
- [ ] Escrever consulta DAX por pedido: na exibição de consulta, com manter ou descartar
- [ ] Explicar DAX: descreve a consulta selecionada
- [ ] Sugerir medidas por pedido: cria fórmula a partir de texto
- [ ] Descrição de medida por IA: preenche o campo a partir da fórmula
- [ ] Modelagem por conversa: cria e altera tabelas, colunas, medidas, relações e papéis
- [ ] Análise do modelo por IA: aponta nomes ruins e melhorias de estrutura
- [ ] Aprovar mudanças da IA no modelo: revisão antes de aplicar
- [ ] Seletor de habilidade: responder dados, analisar visuais ou criar páginas
- [ ] Limpar conversa do Copilot: recomeça sem histórico
- [ ] Esquema de dados para IA: escolhe campos que a IA pode usar
- [ ] Instruções para IA: texto com termos e regras do negócio
- [ ] Respostas verificadas: visual aprovado ligado a frases de gatilho e filtros
- [ ] Aprovado para Copilot: marca o modelo como pronto para perguntas
- [ ] Busca de conteúdo pelo Copilot: acha relatório por nome, página, título, campo e descrição
- [ ] Relatório como aplicativo: IA gera aplicativo interativo sobre o modelo, com conversa e edição (prévia)

## Perguntas e Respostas: configuração

Fonte: https://learn.microsoft.com/en-us/power-bi/natural-language/q-and-a-intro https://learn.microsoft.com/en-us/power-bi/natural-language/q-and-a-tooling-intro https://learn.microsoft.com/en-us/power-bi/natural-language/q-and-a-tooling-teach-q-and-a https://learn.microsoft.com/en-us/power-bi/natural-language/q-and-a-tooling-advanced https://learn.microsoft.com/en-us/power-bi/create-reports/service-q-and-a-create-featured-questions
- [~] Perguntas com filtro, período e primeiros N: interpreta frases com data relativa e ordem — só os primeiros N, sem filtro nem período; falta teste
- [~] Pedir tipo de gráfico na pergunta: "como gráfico de pizza" — só pizza, tabela e lista; falta teste
- [ ] Autocompletar pergunta: sugere campos e valores
- [ ] Sublinhado de termos: duplo vermelho no que não reconhece, com sugestões; cores ajustáveis
- [ ] Sinônimos de campos: outros nomes para tabelas e colunas
- [ ] Relações de linguagem: verbos, adjetivos e preposições ligando campos
- [ ] Ensinar termo: define palavra como sinônimo ou filtro
- [ ] Gerenciar termos: lista e exclui o que foi ensinado
- [ ] Rever perguntas: lista das feitas nos últimos 28 dias para corrigir
- [ ] Sugerir perguntas próprias: aparecem no visual
- [ ] Ocultar campo das perguntas: tira do vocabulário
- [ ] Rótulo de linha: campo que representa cada registro
- [ ] Esquema linguístico: arquivo YAML exportável e importável
- [ ] Perguntas em destaque: definidas no modelo publicado

## Relatórios paginados

Fonte: https://learn.microsoft.com/en-us/power-bi/paginated-reports/paginated-reports-report-builder-power-bi https://learn.microsoft.com/en-us/power-bi/paginated-reports/report-builder-power-bi https://learn.microsoft.com/en-us/power-bi/paginated-reports/web-authoring/paginated-formatted-table https://learn.microsoft.com/en-us/power-bi/paginated-reports/web-authoring/create-parameters https://learn.microsoft.com/en-us/power-bi/paginated-reports/report-design/tablix-data-region-report-builder https://learn.microsoft.com/en-us/power-bi/paginated-reports/report-design/visualizations/chart-types-report-builder https://learn.microsoft.com/en-us/power-bi/paginated-reports/toc.json
- [ ] Relatório paginado: documento por página para imprimir, com todas as linhas
- [ ] Arquivo RDL: definição do relatório salva no computador
- [ ] Assistentes do relatório paginado: tabela, matriz, gráfico e mapa
- [ ] Editor paginado simples: monta tabela na web com arrastar e soltar
- [ ] Tabela, matriz e lista: mesma região de dados com grupos e detalhes
- [ ] Grupos do relatório paginado: linhas e colunas, com hierarquia recursiva
- [ ] Totais em grupos: linha ou coluna de total
- [ ] Mesclar células do paginado: em cabeçalhos e corpo
- [ ] Classificação interativa: leitor clica no cabeçalho
- [ ] Repetir cabeçalho em cada página: linhas e colunas
- [ ] Quebra de página: por grupo, tabela ou retângulo
- [ ] Cabeçalho e rodapé do paginado: com número de página, data e opção de sumir na primeira ou última
- [ ] Margens e tamanho do papel: medidas exatas da página
- [ ] Mapa do documento: índice para saltar
- [ ] Mostrar e ocultar itens: abrir detalhes pelo clique
- [ ] Ação de detalhamento paginado: abre outro relatório com parâmetros
- [ ] Sub-relatório: relatório dentro de outro, com parâmetros
- [ ] Gráficos do paginado: área, barra, coluna, linha, pizza, polar, intervalo, dispersão, forma e ações
- [ ] Mapa de árvore e explosão solar no paginado: hierarquia em retângulos ou anéis
- [ ] Medidores do paginado: ponteiros, faixas e escalas
- [ ] Indicadores do paginado: ícones por faixa de valor
- [ ] Minigráficos e barras de dados do paginado: dentro das células
- [ ] Mapas do paginado: camadas, regras de cor e legenda
- [ ] Faixas no gráfico paginado: destacam intervalo do eixo
- [ ] Quebra de escala no gráfico paginado: esconde trecho vazio do eixo
- [ ] Média móvel no gráfico paginado: série calculada
- [ ] Efeitos do gráfico paginado: 3D, bisel e textura
- [ ] Imagem no paginado: incorporada, externa, do banco ou de fundo
- [ ] Fonte de dados do paginado: SQL Server, Oracle, Teradata, ODBC, Analysis Services e modelos
- [ ] Conjunto de dados do paginado: consulta em texto ou por construtor, com tempo limite
- [ ] Inserir dados no paginado: tabela digitada dentro do arquivo
- [ ] Mensagem sem dados: texto quando a região vem vazia
- [ ] Campos calculados do paginado: expressão sobre o conjunto
- [ ] Filtro do paginado: no conjunto, na região ou no grupo
- [ ] Parâmetros do paginado: texto, número, data e lógico, com padrão e valores disponíveis
- [ ] Parâmetro de vários valores: seleção múltipla
- [ ] Parâmetros em cascata: um limita o próximo
- [ ] Organizar painel de parâmetros: posição e ordem
- [ ] Parâmetro por endereço: valor enviado no link
- [ ] Expressões do paginado: em valor, cor, visibilidade e quase toda propriedade
- [ ] Coleções internas: Globals, User, Parameters, Fields, ReportItems e Variables
- [ ] Código próprio no paginado: funções em Visual Basic
- [ ] Agregações do paginado: Sum, Avg, Count, CountDistinct, CountRows, Min, Max, First, Last, Aggregate e Union
- [ ] Estatística do paginado: StDev, StDevP, Var e VarP
- [ ] Acumulados do paginado: RunningValue, RowNumber e Previous
- [ ] Pesquisas do paginado: Lookup, LookupSet e Multilookup
- [ ] Escopo no paginado: InScope e Level
- [ ] Exportar paginado em PDF: com etiquetas de acessibilidade
- [ ] Exportar paginado em Word: documento com tabelas
- [ ] Exportar paginado em Excel: planilha por página
- [ ] Exportar paginado em PowerPoint: slide por página
- [ ] Exportar paginado em CSV e XML: só dados
- [ ] Exportar paginado em imagem e MHTML: TIFF e outros, ou página web única
- [ ] Visualizar e imprimir paginado: prévia com navegação e configuração de página
- [ ] Diagnóstico do paginado: tempos de consulta e montagem
- [ ] Idioma do paginado: localidade por relatório ou caixa de texto

## Arquivos, exportar e imprimir

Fonte: https://learn.microsoft.com/en-us/power-bi/collaborate-share/end-user-pdf https://learn.microsoft.com/en-us/power-bi/collaborate-share/end-user-powerpoint https://learn.microsoft.com/en-us/power-bi/explore-reports/end-user-print https://learn.microsoft.com/en-us/power-bi/create-reports/desktop-templates https://learn.microsoft.com/en-us/power-bi/create-reports/desktop-upload-desktop-files https://learn.microsoft.com/en-us/power-bi/create-reports/service-export-to-pbix https://learn.microsoft.com/en-us/power-bi/create-reports/desktop-sharepoint-save-share https://learn.microsoft.com/en-us/power-bi/developer/projects/projects-overview https://learn.microsoft.com/en-us/power-bi/transform-model/desktop-external-tools https://learn.microsoft.com/en-us/power-bi/create-reports/power-bi-report-settings https://learn.microsoft.com/en-us/power-bi/fundamentals/desktop-diagnostics https://learn.microsoft.com/en-us/power-bi/create-reports/service-create-qr-code-for-report https://learn.microsoft.com/en-us/power-bi/create-reports/service-quick-create-report
- [~] Arquivo PBIX: relatório, consultas, modelo e dados num só arquivo — o arquivo próprio (.sobi) faz esse papel; não abre nem grava .pbix
- [ ] Arquivo PBIT: modelo com páginas, consultas e parâmetros, sem dados
- [ ] Descrição do modelo PBIT: texto mostrado ao abrir
- [ ] Abrir PBIT: pede parâmetros e carrega os dados
- [ ] Projeto PBIP: pasta com arquivos de texto do relatório e do modelo
- [ ] Pastas do projeto: .Report e .SemanticModel, com .gitignore
- [ ] Formato TMDL no projeto: um arquivo por tabela do modelo
- [ ] Formato PBIR no projeto: um arquivo por página, visual e indicador
- [ ] Validação do projeto: esquema JSON por arquivo, usado pelo editor de código
- [ ] Mudança externa no projeto: aplicativo avisa e aplica alterações feitas fora
- [ ] Limite de caminho do projeto: 260 caracteres no Windows
- [~] Recuperação automática: recupera o arquivo após falha — grava a cada mudança; falta teste de falha
- [x] Exportar para PDF: todas as páginas visíveis, até 50
- [ ] Valores atuais ou padrão na exportação: com ou sem os filtros do momento
- [~] Páginas ocultas na exportação: caixa para deixar de fora — as ocultas sempre ficam de fora, sem escolha
- [~] Exportar só a página atual: em PDF ou PowerPoint — só em PNG e SVG
- [ ] Exportar para PowerPoint como imagem: um slide por página, com título e texto alternativo
- [ ] Imprimir página: orientação, margens e escala
- [ ] Imprimir visual: a partir do modo de foco
- 2ª fase Publicar: envia ao espaço de trabalho; substitui se o nome for igual (servidor)
- 2ª fase Baixar PBIX do serviço: cópia ligada ou com o modelo (relatório publicado)
- 2ª fase Abrir e salvar no OneDrive ou SharePoint: arquivo compartilhado (nuvem)
- 2ª fase Compartilhar pelo aplicativo: envia arquivo ou relatório (outras pessoas)
- 2ª fase Código QR do relatório: imagem que abre o relatório no celular (relatório publicado)
- [~] Relatório rápido: cola tabela de até 512 KB e recebe página automática com resumo — cola a tabela, sem página automática
- [ ] Ferramentas externas: guia que abre programas ligados ao modelo local
- [ ] Registrar ferramenta externa: arquivo .pbitool.json na pasta própria
- [ ] Configurações do relatório: filtros persistentes, busca, exportação, personalização e páginas
- [~] Posição das páginas: lista lateral ou guias embaixo na leitura — só guias embaixo
- [ ] Diagnóstico do aplicativo: rastreamento e pacote de informações
- [ ] Tipos de atualização no aplicativo: só visuais, dados ou estrutura

## Consumo do relatório

Fonte: https://learn.microsoft.com/en-us/power-bi/explore-reports/end-user-bookmarks https://learn.microsoft.com/en-us/power-bi/explore-reports/end-user-report-view https://learn.microsoft.com/en-us/power-bi/explore-reports/end-user-comment https://learn.microsoft.com/en-us/power-bi/explore-reports/end-user-favorite https://learn.microsoft.com/en-us/power-bi/explore-reports/end-user-search-sort https://learn.microsoft.com/en-us/power-bi/explore-reports/end-user-related https://learn.microsoft.com/en-us/power-bi/explore-reports/end-user-fresh https://learn.microsoft.com/en-us/power-bi/explore-reports/end-user-experience https://learn.microsoft.com/en-us/power-bi/explore-reports/explore-data-service https://learn.microsoft.com/en-us/power-bi/create-reports/insights https://learn.microsoft.com/en-us/power-bi/explore-reports/end-user-insight-types
- [~] Modo de leitura: usa filtros, drill e dicas sem mudar o relatório — a escolha do leitor fica gravada no relatório
- [~] Modo de edição: altera o relatório publicado — alterna com a leitura; não há relatório publicado
- [ ] Tela cheia: esconde menus e painéis
- [~] Zoom do relatório: percentual e ajuste à janela — só os ajustes, sem percentual
- [ ] Redefinir relatório: volta aos filtros do autor
- [ ] Indicador pessoal: visão do leitor, até 20 por relatório, com opção de ser a padrão
- [ ] Copiar visual para colar: imagem com dados e link
- [ ] Favoritos: estrela em relatório, painel e aplicativo
- [~] Recentes: itens abertos por último — lista por data; falta teste
- [~] Página inicial: recomendados, recentes e atalhos — só a lista e as ações
- [ ] Busca global: por nome, dono e tipo
- [ ] Classificar e filtrar listas: por tipo, dono e data
- [ ] Conteúdo relacionado: relatórios, painéis e modelo ligados
- [ ] Data da última atualização: horário e contato do responsável
- [ ] Salvar exploração: guarda a análise ou transforma em relatório
- 2ª fase Comentários: em painel, relatório ou visual, até 2.000 caracteres; guardam os filtros vistos (conversa entre pessoas)
- 2ª fase Menções em comentários: @ avisa a pessoa (várias pessoas)
- [ ] Painel de insights: lista anomalias, tendências e análise de KPI da página, com guias Principais e Todos
- [ ] Insights de um visual: análise só do gráfico escolhido
- [ ] Aviso de insight ao abrir: notificação que se desliga sozinha se for ignorada
- [ ] Tipos de insight do bloco: maiores e menores, mudança, correlação, constante, maior contribuinte, atípico, tendência, sazonal, proporção estável e data atípica

## Painéis e blocos

Fonte: https://learn.microsoft.com/en-us/power-bi/create-reports/service-dashboards https://learn.microsoft.com/en-us/power-bi/create-reports/service-dashboard-tiles https://learn.microsoft.com/en-us/power-bi/create-reports/service-dashboard-create https://learn.microsoft.com/en-us/power-bi/create-reports/service-dashboard-add-widget https://learn.microsoft.com/en-us/power-bi/create-reports/service-dashboard-edit-tile https://learn.microsoft.com/en-us/power-bi/create-reports/service-dashboard-themes https://learn.microsoft.com/en-us/power-bi/create-reports/service-dashboard-pin-live-tile-from-report https://learn.microsoft.com/en-us/power-bi/create-reports/service-pin-tile-to-another-dashboard https://learn.microsoft.com/en-us/power-bi/create-reports/service-create-dashboard-mobile-phone-view https://learn.microsoft.com/en-us/power-bi/create-reports/service-dashboard-copy https://learn.microsoft.com/en-us/power-bi/connect-data/service-real-time-streaming
- [x] Painel: uma tela com blocos de vários relatórios
- [x] Fixar visual: cria bloco a partir do relatório
- [x] Fixar página dinâmica: página inteira interativa como bloco
- [x] Fixar resposta de pergunta: resultado vira bloco
- [ ] Fixar insight rápido: cartão achado vira bloco
- [ ] Fixar intervalo do Excel: tabela ou gráfico da pasta de trabalho
- [x] Fixar bloco em outro painel: cópia do bloco
- [x] Bloco de imagem: endereço da imagem com link
- [x] Bloco de texto: conteúdo formatado com link
- 2ª fase Bloco de vídeo: endereço de vídeo incorporado (vídeo on-line)
- [x] Bloco de conteúdo da web: código HTML incorporado
- [x] Mover e redimensionar bloco: arraste na grade
- [x] Detalhes do bloco: título, subtítulo, última atualização e link próprio
- [x] Clique no bloco: abre o relatório, a página ou o link
- [x] Foco do bloco: amplia com filtro temporário
- [x] Exportar dados do bloco: CSV
- [x] Excluir bloco: não apaga o visual do relatório
- [x] Pergunta no painel: caixa de texto no topo
- [x] Tema do painel: claro, escuro, daltônico, próprio ou JSON
- [x] Manter tema no bloco: do relatório ou do painel
- [x] Imagem de fundo do painel: por endereço
- [x] Fluxo de blocos: opção nas configurações do painel
- [x] Duplicar painel: cópia no mesmo lugar
- [x] Layout de celular do painel: ordem e tamanho próprios
- [x] Bloco em tempo real: cartão, linha, barra, coluna ou medidor com dados contínuos
- [x] Modelo por push: recebe linhas por API e guarda histórico (em retirada pela Microsoft)
- [x] Modelo de streaming: guarda só janela curta, como 1 hora, sem relatório (em retirada)
- 2ª fase Análise de uso do painel: visualizações por dia (vários leitores)

## Alertas e assinaturas

Fonte: https://learn.microsoft.com/en-us/power-bi/create-reports/service-set-data-alerts https://learn.microsoft.com/en-us/power-bi/explore-reports/business-user-set-alerts https://learn.microsoft.com/en-us/power-bi/collaborate-share/end-user-subscribe https://learn.microsoft.com/en-us/power-bi/collaborate-share/power-bi-dynamic-report-subscriptions https://learn.microsoft.com/en-us/power-bi/create-reports/copilot-summaries-in-subscriptions
- [x] Alerta de dados em bloco: cartão, KPI ou medidor numérico
- [x] Condição do alerta: acima ou abaixo do limite
- [x] Frequência do alerta: no máximo a cada hora ou uma vez por dia
- [x] Vários alertas por bloco: cada um com nome e ligado ou desligado
- [x] Limite de alertas: até 250 por pessoa
- [x] Central de notificações: lista os avisos recebidos
- [x] Alerta em visual de relatório: medida, condição, limite e aviso
- [x] Gerenciar alertas: lista geral para editar e excluir
- 2ª fase Alerta por email: envia mensagem quando dispara (envio de email)
- [~] Alerta dispara fluxo: chama automação externa — existe; falta teste
- [x] Assinatura agendada: envia ou gera o relatório em horário marcado; até 24 por relatório ou painel
- [x] Frequência da assinatura: por hora, dia, semana, mês ou após atualização
- [x] Horário da assinatura: em ponto ou aos 15, 30 e 45 minutos, com fuso
- [x] Período da assinatura: início e fim
- [x] Anexo da assinatura: relatório completo em PDF ou PowerPoint, até 50 páginas e 25 MB
- [x] Assinatura com os filtros atuais: guarda a visão do momento
- [x] Assinatura desligada: pausa sem excluir
- [x] Executar assinatura agora: envio imediato
- [x] Resumo de IA na assinatura: texto junto da imagem
- 2ª fase Destinatários da assinatura: outras pessoas e grupos (envio de email)
- 2ª fase Assinatura dinâmica: filtro e destinatário vindos de uma tabela (envio a várias pessoas)

## Atualização, gateway e fluxos de dados

Fonte: https://learn.microsoft.com/en-us/power-bi/connect-data/refresh-data https://learn.microsoft.com/en-us/power-bi/connect-data/refresh-scheduled-refresh https://learn.microsoft.com/en-us/power-bi/connect-data/service-gateway-onprem https://learn.microsoft.com/en-us/power-bi/connect-data/service-semantic-model-settings-pane https://learn.microsoft.com/en-us/power-bi/connect-data/refresh-summaries https://learn.microsoft.com/en-us/power-bi/connect-data/service-parameters https://learn.microsoft.com/en-us/power-bi/transform-model/dataflows/dataflows-introduction-self-service https://learn.microsoft.com/en-us/power-bi/transform-model/service-semantic-model-version-history https://learn.microsoft.com/en-us/power-bi/transform-model/service-edit-data-models https://learn.microsoft.com/en-us/power-bi/transform-model/service-model-options
- [~] Atualizar agora: carga imediata do modelo — só arquivos por caminho e o app Dados
- [ ] Atualização agendada: dias, horários e fuso
- [ ] Limite de agendamentos: 8 por dia no Pro e 48 no premium
- [ ] Aviso de falha da atualização: ao dono e a contatos
- [ ] Desativação por falhas: agenda para após 4 falhas seguidas ou 2 meses sem visita
- [ ] Histórico de atualizações: início, fim, tipo, situação e erro
- [ ] Detalhes da atualização: tempo por tabela e partição
- [ ] Cancelar atualização: interrompe a que está rodando
- [ ] Só estrutura ou só dados: sincroniza colunas sem carga, ou o contrário
- 2ª fase Parâmetros do modelo publicado: muda valor sem abrir o arquivo (só no serviço on-line)
- 2ª fase Credenciais da fonte no serviço: por conexão, com privacidade (só no serviço on-line)
- [ ] Cache de consulta: resultados guardados da página inicial
- [ ] Formato de modelo grande: além do limite comum
- [ ] Histórico de versões do modelo: guarda, nomeia e restaura
- 2ª fase Mapa de agendamentos: horários ocupados por modelo (capacidade compartilhada)
- 2ª fase Gateway padrão: liga fontes locais ao serviço para várias pessoas (ponte com a nuvem)
- 2ª fase Gateway pessoal: liga fontes locais para uma pessoa (ponte com a nuvem)
- 2ª fase Gateway de rede virtual: fontes em rede do Azure (nuvem)
- 2ª fase Réplicas de consulta: divide leitura entre cópias (muitos usuários)
- [ ] Fluxo de dados: consultas reaproveitadas por vários modelos
- [ ] Tabela vinculada em fluxo: usa resultado de outro fluxo
- [ ] Tabela calculada em fluxo: transforma dado já guardado
- 2ª fase Editar modelo na web: tabelas, relações, medidas e papéis no navegador, com salvamento automático (só no serviço on-line)
- 2ª fase Modo de exibição do modelo na web: abre protegido contra mudança, com troca para edição (só no serviço on-line)
- 2ª fase Edição simultânea do modelo: várias pessoas no mesmo modelo (várias pessoas)

## Métricas e scorecards

Fonte: https://learn.microsoft.com/en-us/power-bi/create-reports/service-goals-introduction https://learn.microsoft.com/en-us/power-bi/create-reports/service-goals-create https://learn.microsoft.com/en-us/power-bi/create-reports/service-goals-create-connected https://learn.microsoft.com/en-us/power-bi/create-reports/service-goals-status-rules https://learn.microsoft.com/en-us/power-bi/create-reports/service-goals-subgoals https://learn.microsoft.com/en-us/power-bi/create-reports/service-goals-check-in https://learn.microsoft.com/en-us/power-bi/create-reports/service-goals-custom-status https://learn.microsoft.com/en-us/power-bi/create-reports/service-goals-linked-goals https://learn.microsoft.com/en-us/power-bi/create-reports/service-goals-get-started-hierarchies https://learn.microsoft.com/en-us/power-bi/create-reports/service-goals-set-permissions https://learn.microsoft.com/en-us/power-bi/create-reports/service-goals-subscriptions https://learn.microsoft.com/en-us/power-bi/create-reports/service-goals-move
- [x] Scorecard: lista de metas com situação e tendência, até 1.000 itens
- [x] Meta manual: valor atual e alvo digitados
- [x] Meta conectada: valor ou alvo vindo de um visual
- [x] Datas da meta: início e vencimento
- [x] Submetas: até 4 níveis
- [x] Acumular submetas: soma, média, mínimo ou máximo
- [x] Situações prontas: lista padrão que pode ser restaurada
- [x] Situações próprias: nome e cor, com ordem
- [x] Regras de situação: por valor, percentual do alvo ou data, com situação padrão
- [x] Registrar andamento: data, valor, situação e nota
- [x] Histórico da meta: gráfico com os registros
- [x] Ciclo de acompanhamento: diário por padrão, com outro período à escolha
- [x] Metas vinculadas: mesma meta em outro scorecard
- [x] Hierarquia do scorecard: mesma lista por região, área ou produto, até 5 com 5 níveis
- [x] Exibição compacta ou em lista: muda o desenho do scorecard
- [x] Filtrar metas: por texto, situação e responsável
- [x] Colunas do scorecard: mostrar, ocultar e renomear
- [x] Visual de métricas no relatório: scorecard dentro da página
- [ ] Mover scorecard: para outro espaço
- 2ª fase Responsáveis da meta: uma ou mais pessoas (várias pessoas)
- 2ª fase Permissões por meta: ver, atualizar valor, nota ou situação (várias pessoas)
- 2ª fase Seguir meta: aviso quando muda (avisos entre pessoas)
- 2ª fase Assinatura do scorecard: envio por email (envio de email)

## Espaços de trabalho, aplicativos e governança

Fonte: https://learn.microsoft.com/en-us/power-bi/collaborate-share/service-new-workspaces https://learn.microsoft.com/en-us/power-bi/collaborate-share/service-roles-new-workspaces https://learn.microsoft.com/en-us/power-bi/collaborate-share/service-create-distribute-apps https://learn.microsoft.com/en-us/power-bi/collaborate-share/service-endorsement-overview https://learn.microsoft.com/en-us/power-bi/collaborate-share/service-data-lineage https://learn.microsoft.com/en-us/power-bi/collaborate-share/service-dataset-impact-analysis https://learn.microsoft.com/en-us/power-bi/collaborate-share/service-modern-usage-metrics https://learn.microsoft.com/en-us/power-bi/collaborate-share/service-template-apps-overview https://learn.microsoft.com/en-us/fabric/cicd/deployment-pipelines/intro-to-deployment-pipelines https://learn.microsoft.com/en-us/fabric/cicd/git-integration/intro-to-git-integration https://learn.microsoft.com/en-us/power-bi/explore-reports/org-app-items https://learn.microsoft.com/en-us/power-bi/collaborate-share/service-featured-content
- [ ] Meu espaço de trabalho: área pessoal de itens
- [ ] Pastas no espaço de trabalho: organizam relatórios e modelos
- 2ª fase Espaço de trabalho de equipe: área comum de itens (várias pessoas)
- 2ª fase Papéis do espaço: administrador, membro, colaborador e leitor (várias pessoas)
- 2ª fase Lista de contatos do espaço: recebe avisos (várias pessoas)
- 2ª fase Aplicativo: conjunto publicado de relatórios com navegação própria (distribuição)
- 2ª fase Públicos do aplicativo: conteúdo diferente por grupo (distribuição)
- [ ] Navegação do aplicativo: seções, links e ordem
- 2ª fase Atualizar aplicativo: publica as mudanças quando o autor quiser (distribuição)
- 2ª fase Instalação automática do aplicativo: entra sozinho para as pessoas (distribuição)
- 2ª fase Aplicativo de modelo: pacote com parâmetros para outras empresas (distribuição)
- 2ª fase Promover item: selo de recomendado (várias pessoas)
- 2ª fase Certificar item: selo oficial por pessoas autorizadas (várias pessoas)
- 2ª fase Descobrir modelos: aparecem na busca e aceitam pedido de acesso (várias pessoas)
- [ ] Exibição de linhagem: diagrama de fontes, modelos, relatórios e painéis
- [ ] Análise de impacto: mostra o que depende do modelo antes de mudar
- 2ª fase Avisar afetados: mensagem aos donos (várias pessoas)
- 2ª fase Métricas de uso do relatório: aberturas, leitores e tempo (vários leitores)
- [ ] Marcas do item: etiquetas para organizar
- 2ª fase Integração com Git: envia, atualiza e compara versões (repositório remoto)
- 2ª fase Pipeline de implantação: desenvolvimento, teste e produção com comparação (servidor)
- 2ª fase Aplicativo como item: vários por espaço, com relatórios, paginados, blocos de anotações e mapas (distribuição)
- 2ª fase Conteúdo em destaque: aparece na página inicial dos colegas (várias pessoas)

## Compartilhar e incorporar

Fonte: https://learn.microsoft.com/en-us/power-bi/collaborate-share/service-share-dashboards https://learn.microsoft.com/en-us/power-bi/collaborate-share/service-publish-to-web https://learn.microsoft.com/en-us/power-bi/collaborate-share/service-embed-secure https://learn.microsoft.com/en-us/power-bi/collaborate-share/service-url-filters https://learn.microsoft.com/en-us/power-bi/collaborate-share/office-integration/service-analyze-in-excel https://learn.microsoft.com/en-us/power-bi/collaborate-share/office-integration/service-power-bi-powerpoint-add-in-about https://learn.microsoft.com/en-us/power-bi/collaborate-share/office-integration/service-embed-report-microsoft-teams https://learn.microsoft.com/en-us/power-bi/collaborate-share/office-integration/service-flow-integration https://learn.microsoft.com/en-us/power-bi/collaborate-share/service-request-access https://learn.microsoft.com/en-us/power-bi/collaborate-share/office-integration/service-power-bi-powerpoint-add-in-view-present https://learn.microsoft.com/en-us/power-bi/collaborate-share/office-integration/service-power-bi-powerpoint-add-in-annotate https://learn.microsoft.com/en-us/power-bi/collaborate-share/office-integration/storytelling-powerbi-controller https://learn.microsoft.com/en-us/power-bi/collaborate-share/office-integration/share-live-visuals-outlook-loop https://learn.microsoft.com/en-us/power-bi/collaborate-share/office-integration/service-teams-notifications https://learn.microsoft.com/en-us/power-bi/collaborate-share/office-integration/service-sharepoint-viewer
- 2ª fase Link de compartilhamento: toda a empresa, quem tem acesso ou pessoas escolhidas (outras pessoas)
- 2ª fase Acesso direto: concede leitura, recompartilhar e criação (outras pessoas)
- 2ª fase Pedir acesso: mensagem ao dono (outras pessoas)
- 2ª fase Compartilhar visão filtrada: link com a seleção atual (outras pessoas)
- [ ] Filtro no endereço: ?filter=Tabela/Campo eq 'valor'
- [ ] Operadores do filtro no endereço: eq, ne, ge, gt, le, lt, in e and; até 10 filtros
- 2ª fase Publicar na web: endereço público sem senha (internet)
- 2ª fase Incorporar em site: moldura com login (servidor)
- 2ª fase Opções do endereço incorporado: página inicial, painéis e barra de ações (só no serviço on-line)
- 2ª fase Incorporar no SharePoint: parte da página (nuvem)
- 2ª fase Guia no Teams: relatório em canal ou conversa (nuvem)
- 2ª fase Relatório vivo no PowerPoint: página ou visual interativo no slide (relatório publicado)
- 2ª fase Analisar no Excel: tabela dinâmica ligada ao modelo (modelo publicado)
- 2ª fase Tabela conectada no Excel: consulta atualizável ao modelo (modelo publicado)
- [ ] Automatizar com fluxos: atualizar, exportar e avisar
- 2ª fase Convidados externos: pessoas de outra empresa (outras pessoas)
- 2ª fase Congelar visual no PowerPoint: vira imagem fixa (relatório publicado)
- 2ª fase Anotar visual no PowerPoint: texto preso ao ponto e atualizado com o dado (relatório publicado)
- 2ª fase Controle de vários visuais no PowerPoint: ação em lote sobre os suplementos (prévia) (relatório publicado)
- 2ª fase Visual vivo no Outlook e Loop: componente que segue atualizado (prévia) (nuvem)
- 2ª fase Notificações no Teams: compartilhamentos e pedidos de acesso (várias pessoas)
- 2ª fase Ver PBIX no navegador: abre arquivo do OneDrive ou SharePoint (nuvem)

## Segurança e administração

Fonte: https://learn.microsoft.com/en-us/fabric/security/service-admin-row-level-security https://learn.microsoft.com/en-us/fabric/admin/admin-center https://learn.microsoft.com/en-us/fabric/admin/about-tenant-settings https://learn.microsoft.com/en-us/fabric/admin/tenant-settings-index https://learn.microsoft.com/en-us/fabric/admin/track-user-activities https://learn.microsoft.com/en-us/power-bi/enterprise/service-security-sensitivity-label-overview https://learn.microsoft.com/en-us/power-bi/enterprise/service-premium-what-is https://learn.microsoft.com/en-us/power-bi/connect-data/service-datasets-build-permissions
- 2ª fase Membros dos papéis de linha: pessoas e grupos por papel (várias pessoas)
- 2ª fase Testar como papel no serviço: vê os dados como outro (várias pessoas)
- 2ª fase Permissão de criação: usar o modelo em novos relatórios (várias pessoas)
- 2ª fase Rótulos de confidencialidade: público, geral, confidencial e outros, seguem na exportação (política da empresa)
- 2ª fase Herança do rótulo: do modelo para relatórios e painéis (política da empresa)
- 2ª fase Prevenção de perda de dados: detecta dado sensível e avisa (política da empresa)
- 2ª fase Portal de administração: configurações, capacidades, usuários e auditoria (administração da empresa)
- 2ª fase Configurações do locatário: ligar para todos, grupos ou ninguém (administração da empresa)
- 2ª fase Controles de exportação: Excel, CSV, PDF, PowerPoint, imagem e impressão (administração da empresa)
- 2ª fase Controle de publicação na web: quem pode gerar código (administração da empresa)
- 2ª fase Controle de visuais personalizados: só certificados ou da organização (administração da empresa)
- 2ª fase Domínios: agrupam espaços por área (administração da empresa)
- 2ª fase Log de auditoria: ações por usuário, data e item (administração da empresa)
- 2ª fase Capacidades: recursos dedicados de F2 a F8192 (servidor)
- 2ª fase Mensagem antes de publicar: texto do administrador (administração da empresa)
- 2ª fase Identidade da marca: logotipo, capa e cor do portal (administração da empresa)
- [~] Recuperar itens excluídos: prazo de retenção — vai para a lixeira, sem prazo nem botão para restaurar
- 2ª fase Códigos de incorporação: lista e revogação (administração da empresa)

## Aplicativo para celular

Fonte: https://learn.microsoft.com/en-us/power-bi/explore-reports/mobile/mobile-apps-for-mobile-devices https://learn.microsoft.com/en-us/power-bi/explore-reports/mobile/mobile-reports-in-the-mobile-apps https://learn.microsoft.com/en-us/power-bi/explore-reports/mobile/mobile-app-interaction-settings https://learn.microsoft.com/en-us/power-bi/explore-reports/mobile/mobile-apps-offline-data https://learn.microsoft.com/en-us/power-bi/explore-reports/mobile/mobile-apps-geographic-filtering https://learn.microsoft.com/en-us/power-bi/explore-reports/mobile/mobile-apps-scan-barcode https://learn.microsoft.com/en-us/power-bi/explore-reports/mobile/mobile-apps-qr-code https://learn.microsoft.com/en-us/power-bi/explore-reports/mobile/mobile-set-data-alerts-in-the-mobile-apps https://learn.microsoft.com/en-us/power-bi/explore-reports/mobile/mobile-share-dashboard-from-the-mobile-apps https://learn.microsoft.com/en-us/power-bi/explore-reports/mobile/mobile-apps-dark-mode https://learn.microsoft.com/en-us/power-bi/explore-reports/mobile/mobile-apps-home-page https://learn.microsoft.com/en-us/power-bi/explore-reports/mobile/mobile-app-quick-access-shortcuts https://learn.microsoft.com/en-us/power-bi/explore-reports/mobile/mobile-apps-nfc-tags https://learn.microsoft.com/en-us/power-bi/explore-reports/mobile/mobile-apple-watch https://learn.microsoft.com/en-us/power-bi/explore-reports/mobile/mobile-apps-split-screen https://learn.microsoft.com/en-us/power-bi/explore-reports/mobile/mobile-apps-metrics
- 2ª fase Relatório no celular: usa o layout móvel em retrato ou a página em paisagem (aplicativo para celular)
- 2ª fase Rodapé do relatório: páginas, filtros, redefinir, girar e mais ações; fixo ou dinâmico (aplicativo para celular)
- 2ª fase Toque simples ou duplo: define como selecionar no visual (aplicativo para celular)
- 2ª fase Seleção múltipla por toque: opção do aplicativo (aplicativo para celular)
- 2ª fase Puxar para atualizar: ou por botão (aplicativo para celular)
- 2ª fase Uso sem conexão: guarda até 250 MB para leitura (aplicativo para celular)
- 2ª fase Filtro por localização: usa cidade ou estado atual (aplicativo para celular)
- 2ª fase Ler código de barras: filtra pelo produto lido (aplicativo para celular)
- 2ª fase Ler código QR: abre relatório ou bloco (aplicativo para celular)
- 2ª fase Tema escuro do celular: modo claro ou escuro (aplicativo para celular)
- 2ª fase Anotar e compartilhar captura: desenho e texto sobre a tela (aplicativo para celular)
- 2ª fase Alertas no celular: aviso na tela do aparelho (aplicativo para celular)
- 2ª fase Atalhos do celular: abrem relatório ou painel direto da tela inicial (Android) (aplicativo para celular)
- 2ª fase Início do celular: frequentes, recentes, recomendados, métricas e atividade (aplicativo para celular)
- 2ª fase Etiqueta NFC: aproximar o aparelho abre o item (aplicativo para celular)
- 2ª fase Relógio Apple: mostra KPI e cartões do painel (aplicativo para celular)
- 2ª fase Tela dividida no tablet: ao lado de outro aplicativo (aplicativo para celular)
- 2ª fase Métricas no celular: registrar andamento e notas (aplicativo para celular)
<!--/inventario-->

## Autoavaliação
Último teste, em 24/12/2026: 685 de 685 comandos acionados e 37 de 37 partes. A rodada inteira, em 3001,8 s com a máquina muito ocupada, passou em 36 partes; `bi-fontes-rede` estourou o tempo de espera e passou sozinha logo depois, em 54,8 s.

**Nota: 6/10** pela régua da paridade. Dados, linguagem M, DAX e modelo estão perto do original. Os gráficos, a tabela, a matriz, os textos e os botões ganharam a maior parte das opções. Filtros avançados, navegação, relatórios paginados, painéis e alertas ainda não.

Pior que o original:
- DAX sem as funções `INFO` e sem calendários próprios no modelo. As funções de semana usam sempre semana de domingo a sábado.
- "Parar de esperar" uma consulta DAX libera a tela, mas o cálculo termina no servidor.
- A segurança por linha vale para conferir o relatório em "Exibir como". Quem abre o arquivo nesta máquina vê tudo.
- No modelo como código (TMDL), propriedades sem equivalente aqui são aceitas com aviso e ignoradas.
- SQL Server, Oracle, MySQL, PostgreSQL e os outros bancos montam a conexão pelo driver do fabricante, mas nunca foram testados com um servidor de verdade. Não há DirectQuery: os dados sempre são importados.
- Só parte das etapas vai para o banco: escolher, renomear, filtrar, ordenar, agrupar, contar e primeiras linhas. Comparação de texto é conferida aqui. O resto roda neste computador.
- Na linguagem M faltam Snappy, LZ4, Brotli e Zstandard na leitura de binários, Delta Lake, cubos e HDFS.
- Os mapas usam pontos e contornos locais. Não há mapa de ruas, e os contornos prontos de estados e países ainda não vêm no programa: a pessoa importa o arquivo.
- O visual em R monta e pede autorização, mas nunca foi testado, porque o R não está instalado aqui. O visual em Python foi testado.
- Perguntas e anomalias usam regras próprias e a IA local; entendem menos formas de perguntar que o original.
- Sem página de detalhamento, dica por página, agrupamento de visuais e layout de celular.
- Sem relatórios paginados, painéis, alertas, métricas e analisador de desempenho.
- Os cálculos leem as tabelas inteiras na memória. O teste usa 240 linhas; o desempenho com muitos dados não foi medido.
- Arquivo escolhido pela tela não se atualiza sozinho; é preciso importar de novo.
- A narrativa depende do modelo local. Com o modelo pequeno dos testes, o texto sai fraco.

Diferença proposital: o relatório é gravado a cada mudança, e o arquivo próprio é o `.sobi`, com os dados dentro.

Bugs conhecidos:
- Os visuais piscam por um instante depois de cada mudança, porque a página é redesenhada inteira.
- Rótulos da rosca saem cortados em visual estreito.
- Em botão pequeno, o "…" do visual selecionado cobre o fim do texto.
- No triângulo retângulo, o texto não fica bem no meio da forma.
- No modo de leitura, a escolha feita na segmentação fica gravada no relatório.
- Com Shift, as setas movem o visual menos (1 px); no original movem mais.
