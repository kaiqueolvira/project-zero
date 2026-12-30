# Inventário de funções — Microsoft Dataverse (portal do criador)

**Lacunas (não aberto ou não confirmado):**

- Lista completa de tipos de gráfico: a documentação aberta só dá exemplos; Funnel, Line e Tag não confirmados como opção de criação.
- Fluxo clássico em segundo plano: opções "sob demanda", escopo e início automático não têm página lida com a lista completa.
- Atalhos da grade nova: não foi achada página própria; constam só os da grade editável.
- Menus de contexto: não há página única; itens espalhados nas áreas de tabela, coluna e grade, só os citados nas páginas lidas.
- Lidas só em parte: pesquisa do Dataverse (parte final, operadores), hierarquia de segurança, linha do tempo, regras de máscara, modelos Word e Excel, tabelas virtuais, Synapse Link, resumo por IA, plug-ins, solution checker.
- Só visão geral lida: pipelines, Git, inteligência do Dataverse, MCP e business skills.
- Não abertas: modelo semântico, link com Microsoft Fabric, relatórios, configuração das abas de e-mail, marketing, vendas, serviço e metas do sistema, restauração de linhas excluídas.

## Tabelas
Fontes: https://learn.microsoft.com/en-us/power-apps/maker/data-platform/types-of-entities · https://learn.microsoft.com/en-us/power-apps/maker/data-platform/create-edit-entities-portal · https://learn.microsoft.com/en-us/power-apps/maker/data-platform/create-edit-entities-solution-explorer · https://learn.microsoft.com/en-us/power-apps/maker/data-platform/update-forms-and-views

- Listar tabelas: abas Recommended (só padrão), Custom (só personalizadas) e All (todas)
- Filtrar lista de tabelas pelo cabeçalho: Filter by por propriedade (Type, Managed, Tags)
- Tipo Standard: tabela comum; é o tipo indicado para a maioria dos casos
- Tipo Activity: tabela de atividade com assunto, início, fim, vencimento e duração; coluna primária sempre Subject; dono só usuário/equipe
- Tipo Virtual: linhas lidas de fonte externa em tempo de execução {rede: fonte de dados externa}
- Tipo Elastic: para volumes acima de dezenas de milhões de linhas {rede: roda sobre Azure Cosmos DB}
- Exibir atividade nos menus: opção Display in Activity menus ao criar tabela Activity; não muda depois de salvar
- Atividades prontas: Appointment, Email, Fax, Letter, Phone Call, Recurring Appointment, Task
- Propriedade User or team: linha pertence a usuário ou equipe; imutável após criar
- Propriedade Organization: acesso controlado no nível da organização; imutável após criar; não vale para Activity
- Propriedade Filtered: acesso liberado conforme o valor de uma coluna; imutável após criar
- Criar tabela: Start from blank no designer visual
- Criar tabela: Set advanced properties (painel New table com todas as propriedades)
- Criar tabela: importar arquivo Excel ou .CSV, por escolha ou arrastar e soltar; prévia das 20 primeiras linhas e carga completa após salvar
- Criar tabela por arquivo: Edit column na prévia para trocar nome ou tipo de dados
- Criar tabela: importar lista do SharePoint (prévia), por URL, site recente ou nova conexão {rede: SharePoint Online}
- Criar tabela por lista: Edit table properties e Row ownership antes de criar {rede: SharePoint Online}
- Criar tabela: Start with Copilot, por descrição em linguagem natural, com opções de quantidade, tamanho e relações {rede: IA em nuvem}
- Criar tabela: Create a virtual table por assistente {rede: fonte externa}
- Designer visual: arrastar tabelas na tela para reposicionar
- Designer visual: zoom + e zoom −
- Designer visual: Fit view ajusta tudo à área visível
- Designer visual: Show map / Hide map (minimapa)
- Designer visual: New table e Existing table (acrescenta uma ou mais tabelas existentes)
- Designer visual: Hide data / View data abre e fecha o editor de linhas
- Designer visual: Create relationships com Ctrl+clique em duas tabelas
- Designer visual: criar relação arrastando a alça da tabela até outra
- Designer visual: Remove apaga a tabela nova com seus dados; tabela existente só sai do designer
- Designer visual: menu ... do cartão com Hide/View data, Row ownership, Properties e Remove
- Designer visual: escolher colunas exibidas no cartão da tabela (mais/menos), exibindo ou ocultando a relação do lookup
- Designer visual: editor de linhas para criar, editar e excluir linhas, criar colunas, trocar propriedade e propriedades
- Designer visual, limites de colunas: não cria Rich text, Customer, Autonumber nem Formula
- Designer visual, limites de relações: aceita nova↔nova 1:N e N:1 e existente→nova 1:N; não aceita N:N nem existente↔existente
- Display name: nome no singular; editável depois
- Plural display name: nome no plural; editável depois
- Description: finalidade da tabela
- Enable Attachments: anexa notas e arquivos às linhas; depois de ligado não desliga
- Primary column, nome: padrão "Name"; nome interno `<prefixo>_name`
- Primary column, tamanho máximo: padrão 100 (opção do explorador clássico)
- Primary column, tranca: nome e descrição não mudam pelo painel depois de salvar
- Schema name: gerado do nome com o prefixo do publicador; sem espaços; imutável após salvar
- Choose a table image: ícone da tabela nas áreas de design; não aparece nos apps
- Color: cor da tabela em apps orientados a modelo
- Apply duplicate detection rules: permite criar regras de duplicidade para a tabela
- Track changes: rastreia o que mudou desde a última sincronização
- Provide custom help: liga e define a Help URL do botão de ajuda
- Audit changes to its data: grava mudanças das linhas; requer auditoria do ambiente
- Leverage quick create form if available: usa o formulário de criação rápida no botão Create
- Enable long term retention: permite políticas de retenção de longo prazo {rede: armazenamento gerenciado na nuvem}
- Creating a new activity: associa atividades às linhas; não desliga depois
- Doing a mail merge: permite mala direta com a tabela
- Setting up OneNote integration: notas do OneNote nas linhas {rede: OneNote e SharePoint}
- Setting up SharePoint document management: documentos da linha no SharePoint {rede: SharePoint}
- Can have connections: permite conexões informais entre linhas; não desliga depois
- Can have a contact email: permite enviar e-mail à linha; cria coluna de e-mail se faltar; não desliga depois {rede: envio de e-mail}
- Have an access team: permite modelos de equipe de acesso {rede: vários usuários}
- Can be linked to feedback: comentários e notas por linha; não desliga depois
- Appear in search results: inclui a tabela na pesquisa
- Can be taken offline: deixa os dados disponíveis sem rede
- Can be added to a queue: permite uso em filas; não desliga depois {rede: vários usuários}
- Business process flows: habilita fluxos de processo na tabela; não desliga depois (explorador clássico)
- Areas that display this table: áreas do mapa do site que mostram a tabela (clássico; não vale para apps orientados a modelo)
- Enable for mobile e Read-only in mobile: uso e somente leitura nos apps móveis (clássico)
- Enable for phone express: uso no app de telefone (clássico)
- Offline capability for Dynamics 365 for Outlook e Reading pane: opções para o Outlook (clássico) {rede: Outlook}
- Primary Image: define a coluna de imagem que representa a linha; [None], Default Image ou coluna personalizada
- Editar tabela: Properties na barra de comandos
- Hub da tabela, Schema: atalhos para Columns, Relationships e Keys
- Hub da tabela, Data experiences: atalhos para Forms, Views, Charts e Dashboards
- Hub da tabela, Customizations: atalhos para Business rules e Commands
- Hub da tabela, Table columns and data: ver e criar linhas; botão "+n more" escolhe colunas exibidas
- Designer da tabela: Edit abre edição de linhas e colunas, propriedades e criação de app orientado a modelo
- Update forms and views, Add these columns: colunas visíveis na prévia; padrão são as recém-criadas ou acrescentadas
- Update forms and views, To these forms: principais, criação rápida e exibição rápida; padrão todos os principais; não duplica coluna
- Update forms and views, And to these views: públicas, localização avançada, associada, localização rápida e pesquisa; padrão todas menos pesquisa; não duplica coluna
- Editar tabela dentro do designer de app: Data > ... > Edit table, com Update and close
- Excluir tabela personalizada: apaga os dados e as linhas filhas de relação parental; não vale para tabela de solução gerenciada
- Bloqueio de exclusão por dependência: mostra erro; dependências são vistas pelo explorador

## Tabelas elásticas
Fonte: https://learn.microsoft.com/en-us/power-apps/maker/data-platform/create-edit-elastic-tables

- Criar tabela elástica: New table > Set advanced properties > Type = Elastic {rede: Azure Cosmos DB}
- Time to live: coluna criada automaticamente; valor em segundos contado da última modificação; a linha some ao expirar
- Esquema flexível: colunas JSON guardam estruturas variáveis
- Escala automática por carga e volume {rede: Azure}
- Relações aceitas: 1:N; N:1 quando a tabela N é padrão
- Recursos aceitos: propriedade de linha (usuário ou organização), rastreio de mudanças, auditoria, offline móvel, pesquisa, exclusão em massa, coluna de arquivo, segurança de coluna
- Restrição de transação: sem transação entre vários registros
- Restrição de filtro: não filtra por colunas de tabelas relacionadas em exibições nem consultas
- Recursos não aceitos: regras de negócio, gráficos, fluxos de processo, N:N com tabela padrão, chave alternativa, duplicidade, calculada e cumulativa, comparação de colunas, compartilhamento de tabela, índice composto, cascata, ordenar por lookup, conexões, equipes de acesso, filas, anexos, importar/exportar
- Consultas agregadas não aceitas: distinct com outra ordenação, distinct paginado ou com várias ordens, ordenar com agrupar, agrupar em junção externa, distinct em tabela de usuário
- Tipos de coluna não aceitos: Currency, Formula, Whole number com formato (duração, idioma, fuso) e Customer

## Colunas: criação e propriedades
Fontes: https://learn.microsoft.com/en-us/power-apps/maker/data-platform/create-edit-field-portal · https://learn.microsoft.com/en-us/power-apps/maker/data-platform/create-edit-field-solution-explorer · https://learn.microsoft.com/en-us/power-apps/maker/data-platform/fields-overview · https://learn.microsoft.com/en-us/power-apps/maker/data-platform/set-managed-properties-for-field · https://learn.microsoft.com/en-us/power-apps/maker/data-platform/delete-fields

- Criar coluna pela área Columns da tabela: New column abre o painel de propriedades
- Criar coluna pelo designer de formulário ou de exibição
- Listar colunas: filtros All, Custom e Customizable (clássico)
- Display Name: rótulo; editável depois
- Name: nome único com prefixo do publicador; imutável após criar
- Data type: imutável após salvar, exceto texto ↔ numeração automática
- Format: opções conforme o tipo de dados
- Behavior: Simple, Calculated ou Rollup
- Required = Optional: salva sem valor
- Required = Business Recommended: salva sem valor; mostra símbolo azul ao lado
- Required = Business Required: bloqueia salvar sem valor; não bloqueia se a coluna só está em guia ou seção oculta
- SystemRequired: nível fixo do sistema; o criador não define
- Searchable: aparece na localização avançada e na criação de exibições; ligado por padrão
- Searchable indisponível: fórmula, imagem e PartyList; em Customer fica sempre ligado
- Sortable: ordenação em painéis interativos; desligado por padrão
- Sortable indisponível: Choices, Customer, File, Formula, Image e PartyList
- Description: vira dica ao passar o mouse no rótulo
- Allow form fill assistance (prévia): sugestões de IA na coluna; dá para desligar em dados sensíveis {rede: IA em nuvem}
- Maximum length: limite de caracteres abaixo do máximo do tipo; reduzir não corta dados existentes
- IME mode: Active (padrão), Auto, Disabled ou Inactive; só cliente web antigo
- Enable column security: restringe a coluna além da tabela
- Enable auditing: inclui a coluna na auditoria
- Appears in dashboard's global filter: vira filtro global em painel interativo
- Minimum value e Maximum value: faixa aceita em colunas numéricas
- Decimal places: casas decimais em ponto flutuante e decimal
- Propriedade gerenciada Allow customizations: chave geral; se falsa, as outras não valem
- Propriedades gerenciadas da coluna: Display name can be modified, Can change requirement level, Can change additional properties
- Excluir coluna personalizada: perde os dados; não vale para solução gerenciada; coluna em uso precisa ser removida dos componentes antes
- Show Dependencies: lista componentes que usam a coluna
- Excluir lookup: remove também a relação 1:N

## Tipos de coluna
Fontes: https://learn.microsoft.com/en-us/power-apps/maker/data-platform/types-of-fields · https://learn.microsoft.com/en-us/power-apps/maker/data-platform/create-edit-field-portal · https://learn.microsoft.com/en-us/power-apps/maker/data-platform/create-edit-field-solution-explorer

- Text: uma linha; padrão 100, máximo 4.000 caracteres
- Text Area: várias linhas; padrão 100, máximo 4.000; número de linhas exibidas configurável
- Multiline Text: padrão 150, máximo 1.048.576 caracteres; número de linhas exibidas configurável
- Email: texto validado como e-mail e exibido como link mailto
- URL: texto validado como URL e exibido como link
- Phone: texto validado como telefone e exibido como link de chamada
- Ticker Symbol: texto com link para a cotação {rede: serviço de cotação}
- Autonumber: texto gerado ao criar a linha (ver área própria)
- Whole Number, sem formato: −2.147.483.648 a 2.147.483.647
- Whole Number, Duration: lista de intervalos ou texto "x minutes", "x hours", "x days"; aceita decimal em horas e dias; arredonda ao minuto
- Whole Number, Timezone: lista de fusos horários
- Whole Number, Language code: lista de idiomas do ambiente; grava o LCID
- Big (BigInt): até 9.223.372.036.854.775.807; não aparece em apps de tela nem orientados a modelo
- Decimal Number: até 10 casas; faixa de ±100.000.000.000; valor exato
- Floating Point Number: até 5 casas; faixa de ±100.000.000.000; valor aproximado
- Currency: faixa de ±922.337.203.685.477
- Currency, precisão por Pricing Decimal Precision: valor único da organização
- Currency, precisão por Currency Precision: usa a da moeda da linha
- Currency, precisão específica: de 0 a 4 casas
- Currency, colunas automáticas: a primeira cria o lookup Currency e Exchange Rate; cada uma cria também `<nome>_Base`, só leitura
- Moedas ativas da organização: cadastro com taxa de câmbio frente à moeda base
- Moeda padrão do usuário: opção pessoal
- Precisão numérica no app: até 15 dígitos exatos
- Date and Time: a partir de 01/01/1753 00:00
- Date Only: data sem hora visível
- Choice: uma opção da lista
- Choices: várias opções; não funciona em fluxos de trabalho, processos, ações, regras de negócio, gráficos, cumulativas nem calculadas
- Yes/No: rótulos configuráveis; padrão Yes e No; no formulário vira opção, caixa ou lista
- Lookup simples: aponta para uma linha de uma tabela
- Customer: lookup para conta ou contato
- Owner: usuário ou equipe dona da linha
- PartyList: várias linhas de várias tabelas, como Para e Cc; só o sistema cria
- Regarding: uma linha entre várias tabelas, nas atividades
- Lookup de várias tabelas (polimórfico): não se cria no portal, só por código
- Lookup, nome exibido: mostra a coluna primária da linha alvo mesmo a quem não pode ler a linha
- Status: Active e Inactive nas tabelas personalizadas; não aceita novas opções
- Status Reason: opções editáveis, cada uma ligada a um Status
- Unique Identifier: GUID de cada linha, criado pelo sistema
- Time Stamp: número de versão da linha, usado pelo sistema
- File: tamanho máximo padrão 32 MB; até 131.072 KB no designer; tamanho imutável após salvar; não funciona em processos, regras, gráficos, cumulativas nem calculadas
- File no formulário: enviar ou excluir vale na hora, sem esperar salvar; obrigatoriedade não é validada
- Image: jpg, jpeg, gif, bmp ou png, menor que 30 MB; convertida para jpg; GIF animado guarda só o 1º quadro
- Image, Maximum image size: padrão 10.240 KB, mínimo 1 KB, máximo 30.720 KB
- Image, miniatura: recorte quadrado até 144×144 px
- Image, Primary Image: uma por tabela; mostrada no cabeçalho do formulário
- Image no formulário: Choose file, Open (tamanho real em nova guia) e Delete
- Formula: valor por Power Fx (ver área própria)
- Prompt: resultado de IA guardado na coluna (ver área de IA) {rede: IA em nuvem}

## Data e hora: comportamento e formato
Fonte: https://learn.microsoft.com/en-us/power-apps/maker/data-platform/behavior-format-date-time-field

- Behavior User local: grava em UTC e mostra no fuso do usuário; padrão de Date and time
- Behavior Time zone independent: sem conversão; padrão de Date only
- Behavior Date only: não guarda hora
- Format Date and time: mostra data e hora
- Format Date only: mostra só a data; a hora continua gravada, salvo no Behavior Date only
- Trocar User local para outro comportamento: uma única vez; afeta só valores novos ou alterados
- Fuso do usuário: vem das opções pessoais, não do sistema operacional
- Hora omitida na digitação: assume 00:00
- Horário inexistente na virada do horário de verão: ajusta, volta ao anterior, mostra erro ou esconde no seletor
- Bloquear a troca em solução gerenciada: CanChangeDateTimeBehavior = False
- Operadores inválidos no Date only: Older Than X Minutes, Older Than X Hours, Last X Hours, Next X Hours

## Numeração automática
Fontes: https://learn.microsoft.com/en-us/power-apps/maker/data-platform/autonumber-fields · https://learn.microsoft.com/en-us/power-apps/developer/data-platform/create-auto-number-attributes

- String prefixed number: prefixo fixo opcional e número crescente, como Contoso-1000
- Date prefixed number: data UTC formatada e número; vários formatos de data à escolha
- Custom: junta texto fixo, sequência, data e texto aleatório
- Marcador {SEQNUM:n}: sequência com no mínimo n dígitos, completada com zeros; passa de n sem erro; n mínimo 1
- Marcador {RANDSTRING:n}: alfanumérico aleatório de 1 a 6 caracteres; 7 ou mais dá erro ao salvar a linha
- Marcador {DATETIMEUTC:formato}: data UTC em formato .NET, como yyyyMMddhhmmss
- Vários marcadores aleatórios e de data no mesmo formato
- Seed value: início da sequência; padrão 1000; não vai junto na solução
- Converter texto existente em numeração automática, e desligar de volta, a qualquer momento
- Buracos na sequência: linha iniciada e cancelada perde o número
- Edição do formato de uma coluna já criada
- Controle no formulário: precisa ser desabilitado à parte; o valor aparece depois de salvar

## Colunas de fórmula (Power Fx)
Fontes: https://learn.microsoft.com/en-us/power-apps/maker/data-platform/formula-columns · https://learn.microsoft.com/en-us/power-platform/power-fx/formula-reference-formula-columns

- Criar coluna de fórmula: tipo fx Formula com editor e Intellisense, que sugere e corrige
- Tipo resultante deduzido da fórmula: fórmula editável desde que não mude o tipo
- Get formula suggestions (prévia): fórmula a partir de linguagem natural, só com uma tabela {rede: IA em nuvem}
- Operadores: + - * / % in exactin &
- Tipos de retorno: texto, decimal, inteiro, flutuante, Sim/Não, escolha e data/hora; moeda não é produzida
- Precisão decimal: 0 a 10; padrão 2
- Funções lógicas: And, Or, Not, If, IfError, Switch, IsBlank, IsError, Blank, Error
- Funções numéricas: Abs, Average, Decimal, Exp, Float, Int, Ln, Max, Min, Mod, Power, Round, RoundDown, RoundUp, Sqrt, Sum, Trunc, Value
- Funções de texto: Char, Concatenate, EndsWith, Left, Len, Lower, Mid, Replace, Right, StartsWith, Substitute, Text, Trim, TrimEnds, Upper
- Funções de data: DateAdd, DateDiff, Day, Hour, ISOWeekNum, IsUTCToday, Minute, Month, Now, Second, UTCNow, UTCToday, Weekday, WeekNum, Year
- WeekNum e Weekday: não aceitam o argumento de início da semana
- Text e Value: só números inteiros; Text de número exige formato; sem "." e "," de localidade
- Número em função de texto: exige Text(número, formato); não há conversão automática
- Moeda na fórmula: só por Decimal(coluna); não usa moeda de tabela relacionada nem colunas _Base
- DateDiff: User local só combina com User local; independente de fuso combina com independente ou só data
- Nulo numérico vale 0 nas contas intermediárias
- Limite de expressão: 1.000 caracteres
- Limite de profundidade: 10 fórmulas encadeadas
- Referência a outras fórmulas: permitida; a si mesma ou em ciclo, não
- Faixa de cálculo: ±100.000.000.000; sem valor mínimo e máximo configuráveis
- Colunas não aceitas na fórmula: inteiro com formato idioma, duração ou fuso; texto com formato e-mail, área de texto, cotação ou URL
- Ordenação desligada: fórmula com coluna relacionada, coluna lógica, outra fórmula ou calculada, ou UTCNow()
- Uso em cumulativa: só fórmula simples da mesma linha e sem função de tempo
- Sem gatilho: fórmula não dispara fluxo, plug-in nem regra de duplicidade; não mostra valor offline no celular

## Colunas calculadas
Fonte: https://learn.microsoft.com/en-us/power-apps/maker/data-platform/define-calculated-fields

- Criar coluna calculada: Behavior = Calculated, com editor de CONDITION e ACTION
- Tipos aceitos: Text, Choice, Yes/No, Whole Number, Decimal, Currency, Date Time
- Condição: tabela atual ou relacionada, coluna, operador, tipo e valor
- Várias condições: todas com AND ou todas com OR; trocar uma troca todas
- Ação: fórmula com Intellisense
- Coluna da tabela pai: `<Lookup>.<Coluna>`; não vale para lookup de várias tabelas, como Customer
- ADDHOURS, ADDDAYS, ADDWEEKS, ADDMONTHS, ADDYEARS (inteiro, data): somam tempo à data
- SUBTRACTHOURS, SUBTRACTDAYS, SUBTRACTWEEKS, SUBTRACTMONTHS, SUBTRACTYEARS (inteiro, data): tiram tempo da data
- DIFFINMINUTES, DIFFINHOURS, DIFFINDAYS, DIFFINWEEKS, DIFFINMONTHS, DIFFINYEARS (data, data): diferença inteira; exigem mesmo comportamento de data
- CONCAT(texto, ...): junta textos; aspas internas com \"
- TRIMLEFT(texto, n) e TRIMRIGHT(texto, n): tiram n caracteres do começo ou do fim
- Now(): data atual; coluna com ela não ordena
- Data literal: não aceita; só comparação com outras colunas de data
- Limite de consulta: 50 calculadas únicas por exibição, gráfico ou visualização
- Limite de encadeamento: 5; sem ciclos; no máximo duas tabelas
- Moeda relacionada: conta feita sobre o valor base e a taxa da linha
- Coluna protegida na conta: o editor avisa e sugere proteger a calculada
- Coluna simples não vira calculada; calculada não dispara fluxo, plug-in nem duplicidade

## Colunas cumulativas (rollup)
Fonte: https://learn.microsoft.com/en-us/power-apps/maker/data-platform/define-rollup-fields

- Criar cumulativa: Behavior = Rollup; editor com Source table, Related table e Aggregation
- Funções: SUM, COUNT, MIN, MAX, AVG
- Tipos aceitos: moeda, data/hora, só data, decimal, duração, idioma, fuso e inteiro
- Filtros na origem e na relacionada: várias condições
- Agregar pela hierarquia: linhas filhas, com ou sem tabela relacionada
- Agregar atividades: todas as atividades ligadas, inclusive por Activity Party com filtro de tipo de participação
- Coluna auxiliar `<nome>_date`: hora do último cálculo
- Coluna auxiliar `<nome>_state`: 0 NotCalculated, 1 Calculated, 2 OverflowError, 3 OtherError, 4 RetryLimitExceeded, 5 HierarchicalRecursionLimitReached, 6 LoopDetected, 7 CurrencyMissing
- Recalculate no formulário: ícone de calculadora mostra valor e hora; até 50.000 linhas e 10 níveis de hierarquia
- Tarefa Mass Calculate Rollup Field: recalcula tudo 12 h após criar ou alterar; ações Resume, Postpone, Pause
- Tarefa Calculate Rollup Field: cálculo incremental por tabela, mínimo de 1 hora; ações Modify Recurrence, Resume, Postpone, Pause
- Limites: 200 cumulativas por ambiente e 50 por tabela (MaxRollupFieldsPerOrg e MaxRollupFieldsPerEntity)
- Arredondamento: valores são ajustados à precisão da cumulativa antes de agregar
- Restrições: não agrega outra cumulativa nem N:N; não dispara fluxo; só relação 1:N direta

## Status e transições
Fonte: https://learn.microsoft.com/en-us/power-apps/maker/data-platform/define-status-reason-transitions

- Acrescentar razões de status por Status: cada Status precisa de ao menos uma
- Edit Status Reason Transitions: define para quais razões cada uma pode ir (tabela Case e personalizadas; explorador clássico)
- Enable Status Reason Transitions: liga ou desliga; desligar guarda as transições definidas
- Regra de validade: cada razão de status ativo precisa de caminho até um status inativo

## Escolhas (choices)
Fontes: https://learn.microsoft.com/en-us/power-apps/maker/data-platform/custom-picklists · https://learn.microsoft.com/en-us/power-apps/maker/data-platform/create-edit-global-option-sets · https://learn.microsoft.com/en-us/power-apps/maker/data-platform/create-edit-field-solution-explorer

- Escolha global: criada na solução por New > Choice e reutilizada em várias colunas
- Escolha local: opções só daquela coluna
- Sync with global choice: Yes usa a global escolhida; No cria opções próprias
- New choice e Edit choice: criar ou editar a global a partir da coluna
- Selecting multiple choices is allowed: vira seleção múltipla
- Default choice: opção inicial
- Label da opção: texto exibido
- Value da opção: número único gerado com prefixo do publicador; editável
- Cor da opção: usada em gráficos
- Descrição da opção: não aparece ao usuário
- External value da opção: mapeia valor de fonte externa em tabela virtual
- Hidden: esconde a opção em apps orientados a modelo de visual moderno; não vale para seleção múltipla
- Name, External type name e Description da escolha global
- Reordenar opções: subir e descer
- Remover opção: linhas que a usam ficam com valor inválido

## Relações
Fontes: https://learn.microsoft.com/en-us/power-apps/maker/data-platform/create-edit-entity-relationships · https://learn.microsoft.com/en-us/power-apps/maker/data-platform/create-edit-1n-relationships-portal · https://learn.microsoft.com/en-us/power-apps/maker/data-platform/create-edit-1n-relationships-solution-explorer · https://learn.microsoft.com/en-us/power-apps/maker/data-platform/create-edit-nn-relationships-portal · https://learn.microsoft.com/en-us/power-apps/maker/data-platform/create-edit-nn-relationships-solution-explorer · https://learn.microsoft.com/en-us/power-apps/maker/data-platform/set-managed-properties-relationships

- Listar relações da tabela: área Relationships
- One-to-many (1:N): cria lookup na tabela relacionada
- Many-to-one (N:1): a mesma relação vista pela tabela filha; cria lookup na atual
- Many-to-many (N:N): cria tabela de interseção
- Criar relação ao adicionar coluna Lookup
- Lookup column display name, name, description e requirement (Optional, Business Recommended, Business Required)
- Relationship name: único; em N:N também Relationship table name
- Searchable da relação: some da localização avançada se desligado
- Várias relações entre o mesmo par de tabelas
- Editar relação no portal: só nome de exibição e descrição do lookup
- Display option: Do not Display, Use Custom Label ou Use Plural Name
- Custom label: rótulo da lista relacionada
- Display area: Details, Marketing, Sales ou Service
- Display order: a partir de 10.000; menor aparece antes
- Cascade All: age em todas as linhas relacionadas
- Cascade Active: age só nas ativas
- Cascade User-owned: age nas do mesmo dono da principal
- Cascade None: não faz nada
- Remove Link: limpa o lookup das relacionadas
- Restrict: impede excluir a principal enquanto houver relacionadas
- Ação Assign: Cascade All, Active, User-owned ou None {rede: vários usuários}
- Ação Reparent: Cascade All, Active, User-owned ou None
- Ação Share: Cascade All, Active, User-owned ou None {rede: vários usuários}
- Ação Unshare: Cascade All, Active, User-owned ou None {rede: vários usuários}
- Ação Delete: Cascade All, Remove Link ou Restrict
- Ação Merge: Cascade All ou None
- Ação Rollup View: Cascade All, Active, User-owned ou None
- Relação parental: qualquer uma com cascata em Assign, Delete, Reparent, Share ou Unshare; em geral uma por par de tabelas
- Limite: tabela personalizada não pode ser principal em cascata sobre tabela de sistema
- Limite: a filha só pode ter uma relação com cascata (sem dois pais)
- Limpeza de acesso herdado: tarefa revoga permissões ao trocar Reparent ou Share para None {rede: vários usuários}
- Excluir relação 1:N: apaga o lookup; bloqueada por dependências
- Excluir relação N:N: apaga a tabela de interseção e os vínculos
- Propriedade gerenciada da relação: só Allow customizations

## Mapeamento de colunas e hierarquia
Fontes: https://learn.microsoft.com/en-us/power-apps/maker/data-platform/map-entity-fields · https://learn.microsoft.com/en-us/power-apps/maker/data-platform/define-query-hierarchical-data

- Mapear colunas da relação 1:N: preenche a linha filha nova com valores da principal, editáveis antes de salvar
- Filtrar relações mapeáveis: lista Type = Mappable (clássico)
- New mapping: escolhe uma coluna de origem e uma de destino; precisa publicar
- Generate Mappings: cria por nomes e tipos parecidos e substitui os existentes
- Regras do mapeamento: mesmo tipo e formato; destino com tamanho igual ou maior; um mapeamento por destino; origem visível no formulário
- Marcar relação hierárquica: opção Hierarchical em relação da tabela com ela mesma; uma por tabela
- Consultar hierarquia: operadores Under e Not Under na localização avançada e nos fluxos

## Chaves alternativas
Fontes: https://learn.microsoft.com/en-us/power-apps/maker/data-platform/define-alternate-keys-portal · https://learn.microsoft.com/en-us/power-apps/maker/data-platform/define-alternate-keys-reference-records

- Listar chaves: área Keys da tabela
- New key: Display name, Name e colunas escolhidas
- Tipos aceitos: Decimal, inteiro, texto de uma linha, data/hora, lookup e choice; não aceita coluna com segurança
- Unicidade: impede linha com a mesma combinação; nulo não é validado
- Limites: 10 chaves por tabela, 16 colunas e 900 bytes por chave
- Estados da chave: Pending, In Progress, Active, Failed; só vale quando Active
- Caracteres que travam atualização pela chave: / # < > * % & : \ ? +
- Excluir chave: remover da solução ou do ambiente

## Exibições (views)
Fontes: https://learn.microsoft.com/en-us/power-apps/maker/model-driven-apps/create-edit-views · https://learn.microsoft.com/en-us/power-apps/maker/model-driven-apps/create-or-edit-model-driven-app-view · https://learn.microsoft.com/en-us/power-apps/maker/model-driven-apps/choose-and-configure-columns · https://learn.microsoft.com/en-us/power-apps/maker/model-driven-apps/configure-sorting · https://learn.microsoft.com/en-us/power-apps/maker/model-driven-apps/create-edit-view-filters · https://learn.microsoft.com/en-us/power-apps/maker/model-driven-apps/specify-default-views · https://learn.microsoft.com/en-us/power-apps/maker/model-driven-apps/remove-views · https://learn.microsoft.com/en-us/power-apps/maker/model-driven-apps/manage-view-access · https://learn.microsoft.com/en-us/power-apps/maker/model-driven-apps/managed-properties-views

- Exibição pública: uso geral, no seletor, em subgrades e painéis
- Exibição Quick Find: resultado da busca rápida e define as colunas pesquisadas
- Exibição Advanced Find: resultado da localização avançada e colunas padrão de exibições novas
- Exibição Associated: lista padrão de linhas relacionadas
- Exibição Lookup: lista ao escolher linha em lookup; mostra só as 3 primeiras colunas
- Exibição pessoal: do usuário; visível só a ele até compartilhar
- Exibições criadas com a tabela: Active, Inactive, Quick Find Active, Advanced Find, Associated e Lookup
- New view: nome, descrição e sugestão opcional de colunas por IA {rede: IA em nuvem, só na sugestão}
- + View column ou arrastar do painel Table columns
- Painel de colunas: filtros Default, Standard e Custom
- Aba Related: colunas de tabelas relacionadas
- Remove column: pelo menu do cabeçalho
- Largura da coluna: arrastar a divisa
- Mover coluna: arrastar ou Move Right / Move Left
- Ordenar pelo cabeçalho: A-Z, Z-A, crescente ou decrescente
- Ordenar por várias colunas: Shift ao escolher a ordem ou Then sort by no painel
- Remover ordenação ou filtro: X no painel de propriedades
- Filter by no cabeçalho: filtro direto na coluna
- Edit filters: construtor de expressões
- Add row: condição com coluna, operador e valor
- Add group: grupo com And (padrão) ou Or
- Collapse: mostra o grupo como expressão
- Add related table: condição em tabela N:1, 1:N ou N:N; o vínculo aceita só Contains data
- Make group e Ungroup: agrupar e desagrupar condições marcadas
- Save e Save and publish: rascunho ou disponível no app
- Set as default view: exibição pública padrão da tabela
- Turn off / Turn on: esconde ou volta exibição pública; a padrão não pode ser desligada
- Excluir exibição pública personalizada: Delete from this environment ou Remove from this solution; as de sistema não são excluídas
- Colunas de busca (find columns) e indicador de presença: só no designer clássico
- Acesso por função: exibição de sistema visível só a funções escolhidas; exige EnableRoleBasedSystemViews {rede: vários usuários}
- Propriedade gerenciada Customizable: por exibição ou para todas da tabela

## Operadores de filtro e FetchXML
Fontes: https://learn.microsoft.com/en-us/power-apps/developer/data-platform/fetchxml/reference/operators · https://learn.microsoft.com/en-us/power-apps/developer/data-platform/fetchxml/reference/fetch · https://learn.microsoft.com/en-us/power-apps/developer/data-platform/fetchxml/reference/link-entity · https://learn.microsoft.com/en-us/power-apps/developer/data-platform/fetchxml/reference/attribute · https://learn.microsoft.com/en-us/power-apps/developer/data-platform/fetchxml/reference/condition

- Igualdade: eq, ne (neq obsoleto)
- Comparação: gt, ge, lt, le para número, data e texto
- Faixa: between, not-between para número e data
- Lista: in, not-in
- Vazio: null, not-null em todos os tipos
- Texto por padrão: like, not-like
- Texto por início: begins-with, not-begin-with
- Texto por fim: ends-with, not-end-with
- Escolha múltipla: contain-values, not-contain-values
- Usuário: eq-userid, ne-userid, eq-userlanguage
- Dono: eq-userteams, eq-useroruserteams {rede: vários usuários}
- Hierarquia de gestão: eq-useroruserhierarchy, eq-useroruserhierarchyandteams {rede: vários usuários}
- Unidade de negócio: eq-businessid, ne-businessid {rede: vários usuários}
- Hierarquia de linhas: above, under, not-under, eq-or-above, eq-or-under
- Dia: today, yesterday, tomorrow
- Data exata: on, on-or-before, on-or-after
- Período atual: this-week, this-month, this-year, this-fiscal-period, this-fiscal-year
- Período anterior: last-seven-days, last-week, last-month, last-year, last-fiscal-period, last-fiscal-year
- Período seguinte: next-seven-days, next-week, next-month, next-year, next-fiscal-period, next-fiscal-year
- Últimos X: last-x-hours, days, weeks, months, years, fiscal-periods, fiscal-years
- Próximos X: next-x-hours, days, weeks, months, years, fiscal-periods, fiscal-years
- Mais antigo que X: olderthan-x-minutes, hours, days, weeks, months, years
- Fiscal específico: in-fiscal-year, in-fiscal-period, in-fiscal-period-and-year, in-or-before-fiscal-period-and-year, in-or-after-fiscal-period-and-year
- Semana: de domingo a sábado em last-week
- Comparar com outra coluna da mesma tabela: valueof em condition
- Filtrar tabela ligada após junção externa: entityname em condition
- fetch top: até 5.000 linhas; não combina com page, count nem returntotalrecordcount
- fetch count, page e paging-cookie: paginação
- fetch returntotalrecordcount: total de linhas
- fetch distinct: sem linhas repetidas
- fetch aggregate: agregação, limite padrão de 50.000 registros; aggregatelimit reduz
- fetch useraworderby: ordena escolha pelo número em vez do rótulo
- fetch datasource="retained": só linhas em retenção longa {rede: armazenamento gerenciado}
- fetch latematerialize e options: ajustes de desempenho do servidor
- Agregações: avg, count, countcolumn, max, min, sum
- countcolumn com distinct: conta valores únicos
- groupby: agrupa por coluna
- dategrouping: day, week, month, quarter, year, fiscal-period, fiscal-year
- usertimezone: agrupa datas no fuso do usuário (padrão) ou em UTC
- rowaggregate="CountChildren": conta filhas na hierarquia
- link-entity: name, from, to, alias, link-type (padrão inner) e intersect; vale para N:1, 1:N e N:N

## Grade no app: exibições do usuário
Fontes: https://learn.microsoft.com/en-us/power-apps/user/grid-filters · https://learn.microsoft.com/en-us/power-apps/user/grid-filters-advanced

- Seletor de exibições: My Views e System Views com busca; selo Default na padrão
- Edit columns: adicionar (com busca, Standard, Custom, All e Related), remover, mover ou arrastar
- Edit filters: editar, excluir, Add row, Add group, Add related entity, Make group, Ungroup, Apply
- Advanced lookup ao escolher valor de condição de lookup
- Reset to default: desfaz mudanças de colunas ou filtros
- Filter by keyword: filtra a exibição atual pelo começo do texto
- Quick find: busca na exibição de localização rápida da tabela
- Busca iniciada por *: aviso de lentidão; pode ser bloqueada
- Contador de linhas da exibição
- Contador de registros da página, como 21-40 de 100
- Navegação por páginas
- Barra de letras (jump bar): filtra pela primeira letra da coluna ordenada
- Ordenar no cabeçalho; Shift soma colunas
- Filtrar no cabeçalho por vários valores
- Filtrar lookup por lista com sugestões; até 100 resultados
- Filtrar data: em ou após, próximo ano fiscal, semana passada e outros
- Filtrar atividades por tipo
- Group by: uma coluna por vez; datas por dia, semana, mês, trimestre ou ano; não vale para lookup; não salva na exibição
- Ungroup: desfaz agrupamento
- Totals: soma, máximo, mínimo ou média no rodapé e por grupo; não salva na exibição
- Show as: troca entre controles configurados (como calendário) e lembra a escolha
- Ajustar largura mínima da coluna por arraste
- Asterisco no nome: exibição alterada e não salva
- Save as new view: nome e descrição
- Save changes to current view: exige permissão de escrita
- Set current view as my default e Reset default view
- Manage and share views, ordem: pessoais antes, sistema antes ou A a Z
- Manage and share views, Hide / Show: esconde só para o usuário; a padrão não pode ser escondida
- Manage and share views, Edit info: nome e descrição
- Manage and share views, Share: compartilha exibição pessoal {rede: vários usuários}
- Manage and share views, Assign: passa a outro dono {rede: vários usuários}
- Manage and share views, Delete e Activate / Deactivate
- Download Fetch XML da exibição: exige privilégio próprio

## Controle de grade do Power Apps
Fontes: https://learn.microsoft.com/en-us/power-apps/maker/model-driven-apps/the-power-apps-grid-control · https://learn.microsoft.com/en-us/power-apps/maker/model-driven-apps/power-apps-grid-control · https://learn.microsoft.com/en-us/power-apps/maker/model-driven-apps/specify-properties-for-unified-interface-apps

- Aplicar controle a uma subgrade ou a todas as exibições da tabela, por Web, Phone e Tablet
- Rolagem infinita: seleciona até 1.000 linhas
- Enable editing: edição na célula; padrão No
- Enable filtering: padrão Yes
- Enable sorting: padrão Yes
- Enable grouping: padrão No; não funciona com paginação
- Enable aggregation: soma, mínimo, máximo e média; padrão No
- Allow column reordering: arrastar ou Move left / right; padrão No
- Enable multiselect: várias linhas; padrão Yes
- Allow range selection: selecionar faixa e copiar para o Excel; padrão Yes
- Enable jump bar: padrão No
- Enable pagination: botões de página no lugar da rolagem; padrão No
- Enable OptionSet colors: cor de fundo da opção; padrão No
- Show row status icons: inválida, salvando, pendente; padrão Yes
- Show data type icons: ícone do tipo no cabeçalho; padrão No
- Navigation types allowed: All (padrão), Primary only ou None
- Reflow behavior: Reflow (padrão), Grid only ou List only
- Show avatar no modo lista: padrão Yes
- Number of columns for list view: padrão 3, máximo 10
- Enable banded rows for list view: faixas de cor; padrão No
- Show column labels for list view: padrão No
- Child items e Child items parent ID: grade aninhada com tabela, exibição e coluna de vínculo
- Disable editing in child items grid: padrão No
- Customizer control: liga um componente de código para mudar células
- Use first column for lookup edits: padrão No
- Card Form: formulário de cartão para o modo lista
- Limites do modo lista: sem ordenar, selecionar tudo nem barra de letras

## Visualização de coluna na grade (prévia)
Fonte: https://learn.microsoft.com/en-us/power-apps/maker/data-platform/column-visualizations-grids

- Escolher visualização na própria coluna: vale em todas as grades e exibições; None volta ao texto
- Radial Dial: anel de 0 a 100 com o valor no centro
- Line Chart: minilinha de números separados por vírgula em coluna de texto
- Heat Map: barra colorida (verde, âmbar, vermelho) de 0 a 100; aceita choice
- Star Rating: 0 a 5 estrelas; decimal preenche parte

## Formulários: tipos e gestão
Fontes: https://learn.microsoft.com/en-us/power-apps/maker/model-driven-apps/types-forms · https://learn.microsoft.com/en-us/power-apps/maker/model-driven-apps/create-and-edit-forms · https://learn.microsoft.com/en-us/power-apps/maker/model-driven-apps/create-edit-quick-create-forms · https://learn.microsoft.com/en-us/power-apps/maker/model-driven-apps/create-edit-quick-view-forms · https://learn.microsoft.com/en-us/power-apps/maker/model-driven-apps/create-card-forms · https://learn.microsoft.com/en-us/power-apps/maker/model-driven-apps/assign-form-order · https://learn.microsoft.com/en-us/power-apps/maker/model-driven-apps/control-access-forms · https://learn.microsoft.com/en-us/power-apps/maker/model-driven-apps/manage-auto-save

- Main form: tela principal da linha; o novo copia o principal existente
- Quick create form: painel lateral para criar linha; um único formulário vale para todos
- Quick view form: só leitura, dentro de outro formulário, ligado a um lookup; sem cabeçalho, rodapé nem scripts
- Card form: resumo compacto em exibições e subgrades
- New form: tipo, nome, descrição e sugestão opcional de colunas (quick view e quick create) {rede: IA em nuvem, só na sugestão}
- Título do formulário: exibido ao usuário; obrigatório
- Descrição do formulário: só para criadores
- Max Width: padrão 1900 px
- Show image: mostra a imagem primária no cabeçalho
- Save only e Save and publish
- Form order: ordem por conjunto (Main, Quick Create, Quick View, Card), arrastando ou por teclado
- Form settings, Security role: Everyone ou funções escolhidas; só formulário principal {rede: vários usuários}
- Form settings, Fallback form: formulário para quem não tem outro liberado
- Form settings, Form access checker: confere quem acessa cada formulário {rede: vários usuários}
- Ativar e desativar formulário principal
- Salvamento automático: 30 segundos após a mudança e ao sair da linha; pode ser desligado
- Indicador de mudanças não salvas com botão de salvar

## Designer de formulário
Fontes: https://learn.microsoft.com/en-us/power-apps/maker/model-driven-apps/form-designer-overview · https://learn.microsoft.com/en-us/power-apps/maker/model-driven-apps/add-move-or-delete-fields-on-form · https://learn.microsoft.com/en-us/power-apps/maker/model-driven-apps/add-move-configure-or-delete-components-on-form · https://learn.microsoft.com/en-us/power-apps/maker/model-driven-apps/add-move-or-delete-sections-on-form · https://learn.microsoft.com/en-us/power-apps/maker/model-driven-apps/add-move-or-delete-tabs-on-form · https://learn.microsoft.com/en-us/power-apps/maker/model-driven-apps/form-designer-header-properties · https://learn.microsoft.com/en-us/power-apps/maker/model-driven-apps/section-properties-legacy · https://learn.microsoft.com/en-us/power-apps/maker/model-driven-apps/form-properties-legacy

- Prévia em tempo real (WYSIWYG) do formulário
- Barra de comandos: Save, Publish, Undo, Redo, Cut, Paste, Paste before, Delete
- Trocar tamanho da prévia: várias telas
- Zoom por controle deslizante e Fit to width
- Show hidden: mostra elementos ocultos na prévia
- Painel Columns: busca, filtro e Show only unused columns
- Painel Components: busca e prévia do componente
- Painel Tree view: hierarquia para achar e selecionar elementos
- Painel Form libraries: ver e adicionar bibliotecas JavaScript
- Adicionar coluna: arrastar, clicar ou Add to selected section
- Mover coluna, componente, seção ou guia: arrastar ou recortar e colar
- Arrastar sobre o título da guia troca a guia ativa
- Criar coluna da tabela no designer: New table column
- Editar coluna da tabela no designer: Edit table column
- Coluna, Label e Hide label
- Coluna, Hide on phone
- Coluna, Hide: oculta por padrão; mostrada por regra ou script
- Coluna, Lock: não pode ser removida
- Coluna, Read-only
- Coluna, Form field width: ocupa várias colunas da seção
- Coluna, Form field height: número de linhas
- Coluna, Use all available vertical space
- + Component: troca o controle da coluna, por Web, Mobile e Tablet
- Seção: 1 a 4 colunas; só em formulário principal e de exibição rápida
- Seção: Label, Name, Hide label, Hide on phone, Hide e Lock
- Seção, Component label position: Left ou Top
- Seção (clássico): linha no topo, largura do rótulo de 50 a 250 e alinhamento esquerda, centro ou direita
- Seção Reference panel: coluna única com abas verticais para subgrade, exibição rápida e base de conhecimento
- Guia: 1 a 3 colunas com largura de 1 a 100%
- Guia: Label, Name, Expand this tab by default, Hide e Hide on phone
- Excluir guia: precisa sobrar uma; bloqueada se houver coluna obrigatória ou travada
- Cabeçalho: até 4 valores visíveis, só leitura
- Cabeçalho expansível (header flyout): edita as colunas do cabeçalho; pode ser oculto
- Parâmetros do formulário por URL: nome e tipo declarados; desconhecidos são recusados
- Dependent columns: impede remover coluna usada por script
- Page Navigation: mostrar ou ocultar itens de navegação (clássico)

## Formulários: componentes e controles
Fontes: https://learn.microsoft.com/en-us/power-apps/maker/model-driven-apps/form-designer-add-configure-subgrid · https://learn.microsoft.com/en-us/power-apps/maker/model-driven-apps/form-designer-add-configure-quickview · https://learn.microsoft.com/en-us/power-apps/maker/model-driven-apps/form-designer-add-configure-lookup · https://learn.microsoft.com/en-us/power-apps/maker/model-driven-apps/additional-controls-for-dynamics-365-for-phones-and-tablets · https://learn.microsoft.com/en-us/power-apps/maker/model-driven-apps/iframe-properties-legacy · https://learn.microsoft.com/en-us/power-apps/maker/model-driven-apps/timer-control-legacy · https://learn.microsoft.com/en-us/power-apps/maker/model-driven-apps/sub-grid-properties-legacy

- Subgrade: tabela, exibição padrão, Label, Name, Hide label, Hide on phone e largura
- Subgrade, Show related records: só linhas ligadas à atual
- Subgrade, Allow users to change view, Show all views e Selected views
- Subgrade, Hide search box
- Subgrade, Show chart only, Default chart e Allow users to change chart
- Subgrade, Maximum number of rows: de 2 a 250
- Subgrade, Team template: na tabela de usuários com a exibição de equipe {rede: vários usuários}
- Exibição rápida (quick view): escolhe lookup e um ou mais formulários; some se o lookup estiver vazio
- Lookup, Disable most recently used items
- Lookup, Use Main Form Dialog for Create e for Edit: abre em janela sobreposta
- Lookup, Default view, Allow users to change view, Show all views e Selected views
- Lookup, Filter by related rows: duas relações a combinar e opção de o usuário desligar o filtro
- Formulário incorporado (Form component control): edita linha relacionada no próprio formulário
- Calendário: atividades por dia, semana ou mês, com criar e excluir
- App de tela incorporado com dados do registro
- Site externo (iframe): URL, altura, borda, rolagem (conforme necessário, sempre, nunca), dependências e restrição de scripts {rede: página externa}
- HTML ou imagem por recurso da Web
- Pesquisa de conhecimento {rede: Dynamics 365 Customer Service}
- Caixa de seleção: Sim/Não
- Conjunto de opções: escolha
- Caneta (pen input): assinatura em texto de várias linhas; desenhar, apagar e selecionar; tamanho mínimo sugerido 15.000
- Timer: contagem até uma data, com condições de sucesso, aviso e cancelamento; só no corpo e no designer clássico

## Formulários: mais controles
Fontes: https://learn.microsoft.com/en-us/power-apps/maker/model-driven-apps/additional-controls-for-dynamics-365-for-phones-and-tablets · https://learn.microsoft.com/en-us/power-apps/maker/model-driven-apps/form-designer-add-configure-lookup

- Editor de texto rico: WYSIWYG com entrada e saída em HTML; aceita colagem formatada
- Alternador (toggle): Sim/Não
- Leitor de cartão de visita {rede: AI Builder}
- Relatório do Power BI no formulário ou painel {rede: Power BI}
- Controles de colaboração: aprovações, arquivos, reuniões, notas e tarefas {rede: Microsoft 365 e Teams}
- Controle de notícias, só no clássico {rede: Bing News}
- Get more components: traz controles fora da lista padrão
- Lookup simples e lookup em gaveta: opção de tirar o link que abre a linha
- Lookup clássico: vínculo com tabela virtual (Related Virtual Entity e Lookup View Id)
- Lookup de várias tabelas no formulário: mostra só as tabelas incluídas no app
- Combinações aceitas em Filter by related rows: 1:N com 1:N, N:1 ou N:N; N:1 ou N:N com a própria tabela

## Eventos e scripts de formulário
Fonte: https://learn.microsoft.com/en-us/power-apps/maker/model-driven-apps/configure-event-handlers-legacy

- Evento OnLoad do formulário
- Evento OnSave do formulário
- Evento TabStateChange da guia: ao expandir ou recolher
- Evento OnChange da coluna: ao mudar o valor e perder o foco
- Evento OnReadyStateComplete do iframe
- Manipulador de evento: biblioteca, função, Enabled, contexto de execução como 1º parâmetro e lista de parâmetros
- Limite: 50 manipuladores por elemento
- Add library: escolher ou criar recurso da Web JavaScript

## Regras de negócio
Fontes: https://learn.microsoft.com/en-us/power-apps/maker/data-platform/data-platform-create-business-rule · https://learn.microsoft.com/en-us/power-apps/maker/model-driven-apps/create-business-rules-recommendations-apply-logic-form

- Criar regra pela tabela, solução ou designer de formulário
- Nome e descrição da regra
- Escopo Entity: formulários e servidor; único que vale em app de tela
- Escopo All Forms: todos os formulários principais e de criação rápida da tabela
- Escopo Specific form: um formulário
- Condição: origem, campo, operador, tipo e valor; gera expressão visível
- Várias cláusulas na condição: Rule Logic AND ou OR
- Condições encadeadas: ramo "sim" (visto) e ramo "não" (x)
- Ação Set Field Value: valor fixo, de outra coluna, fórmula simples ou limpar; todos os escopos
- Ação Set Default Value: só quando vazio; todos os escopos
- Ação Show Error Message: impede salvar e mostra mensagem; todos os escopos
- Ação Lock/Unlock: somente leitura ou editável; só app orientado a modelo
- Ação Set Visibility: mostra ou oculta coluna; só app orientado a modelo
- Ação Set Business Required: obrigatória com asterisco vermelho ou opcional; só app orientado a modelo
- Ação Recommendation: lâmpada com sugestão que aplica valores se aceita; permite várias ações em Details
- Arrastar componentes da aba Components para os sinais de +
- Validate: confere a regra
- Save
- Activate / Deactivate: na lista de regras; precisa desativar para editar
- Snapshot: imagem de toda a regra
- Minimapa: navegação em regras grandes
- Texto da regra só leitura no rodapé, gerado conforme se monta
- Show only active business rules: filtro no designer de formulário
- Traduzir mensagens de erro: exportar e importar rótulos
- Tipos não aceitos: Choices, File e Language; colunas compostas como Full Name também não
- Coluna fora do formulário: a regra não roda
- Limite recomendado: 150 regras por tabela
- Datas Date Only: tratadas em UTC
- Grade editável: nem todas as ações; sem recomendação; subgrade editável não aceita

## Gráficos
Fontes: https://learn.microsoft.com/en-us/power-apps/maker/model-driven-apps/create-edit-system-chart · https://learn.microsoft.com/en-us/power-apps/user/track-your-progress-with-dashboard-and-charts · https://learn.microsoft.com/en-us/power-apps/maker/model-driven-apps/add-chart-to-form

- New chart: séries (vertical) e categoria (horizontal)
- Tipos citados na documentação: Column, Bar, Area, Pie e Doughnut
- Empilhar: Stacked e 100% Stacked em barra, coluna ou área
- Agregações numéricas: Count All, Count Non-empty, Average, Max, Min, Sum; não numéricas só contagens
- Nulos ficam fora de mínimo, máximo e média; zeros entram
- Add a series: várias séries com tipo próprio
- Add a category: comparação com até 2 categorias e 1 série
- Categoria de data: agrupar por período
- Top / Bottom: só os N maiores ou menores
- Export chart: baixa XML da configuração
- Import chart: carrega XML; tabela, colunas e exibições precisam existir
- Switch to Classic: designer antigo
- Dica ao passar o mouse sobre o gráfico
- Expand Chart: tela cheia
- View Records: gráfico junto das linhas
- Refresh: atualiza o gráfico
- Drill down: agrupa o trecho por outra coluna, troca o tipo e volta pela trilha
- Gráfico em formulário: subgrade com Show chart only
- Limite: cumulativa não vira gráfico; alguns ordenamentos por calculada dão erro

## Painéis (dashboards)
Fontes: https://learn.microsoft.com/en-us/power-apps/maker/model-driven-apps/create-edit-dashboards · https://learn.microsoft.com/en-us/power-apps/maker/model-driven-apps/set-properties-chart-list-included-dashboard · https://learn.microsoft.com/en-us/power-apps/maker/model-driven-apps/configure-interactive-experience-dashboards · https://learn.microsoft.com/en-us/power-apps/user/track-your-progress-with-dashboard-and-charts

- Painel do sistema: criado pelo criador; visto por todos após publicar
- Painel pessoal: criado pelo usuário no app
- Compartilhar painel pessoal {rede: vários usuários}
- Set as default: painel padrão do usuário
- Layouts padrão: 2 colunas, 3 colunas, 3 de largura variada e 4 colunas
- Layout Power BI embedded {rede: Power BI}
- Componentes: gráfico ou lista, até 6 por painel
- Add Component: Record Type, View e Chart
- Propriedades do gráfico: Name, Label, mostrar rótulo, tabela, exibição e gráfico padrão, Show Chart Only, Display Chart Selection
- Propriedades da lista: Name, Label, mostrar rótulo, tabela, exibição padrão, caixa de busca e índice A a Z
- View Selector: Off, Show All Views ou Show Selected Views
- Painel interativo de vários fluxos: layouts em 2, 3 ou 4 colunas; cada fluxo com sua tabela, sem limite de fluxos
- Painel interativo de fluxo único: um fluxo à esquerda, filtros visuais e blocos à direita
- Painel de tabela específica: Filter Table já preenchida
- Fluxo baseado em View ou Queue; Queue só em tabela com fila
- Filtro visual: gráficos que filtram o painel ao clicar
- Filtro global: colunas marcadas para isso
- Filtro de período: Filter By e Time Frame
- Alternar visão padrão e visão em blocos
- Ordenar fluxo por colunas marcadas; padrão Modified On
- Cores por valor da coluna em gráficos e fluxos; não vale para rosca e etiquetas
- Editar ou excluir cada fluxo
- Enable security roles: painel só para funções escolhidas {rede: vários usuários}

## Edição de dados
Fontes: https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/create-edit-tables · https://learn.microsoft.com/en-us/power-apps/user/edit-rows · https://learn.microsoft.com/en-us/power-apps/user/create-a-record · https://learn.microsoft.com/en-us/power-apps/user/lookup-field · https://learn.microsoft.com/en-us/power-apps/user/merge-duplicate-records

- Editar linhas direto na grade do designer da tabela; New row acrescenta
- Criar linha pelo + da navegação: criação rápida com Save and Close ou Save & Create New
- + New na lista: formulário completo com Save e Save & Close
- Símbolos no campo: asterisco obrigatório, + recomendado, cadeado só leitura
- Aviso de mudanças não salvas ao sair da linha
- Editar várias linhas: selecionar duas ou mais e Edit; trocar formulário; exige privilégio Bulk Edit
- Lookup: sugestões ao digitar, pelo começo do texto
- Lookup: curinga com asterisco, como *ski*
- Lookup: últimas linhas usadas e favoritas
- Lookup: New Record, Change View, filtrar por tipo de tabela e lupa que mostra tudo
- Mesclar linhas: escolher a principal e os valores a manter; filhas vão junto

## Excel, CSV e outras importações
Fontes: https://learn.microsoft.com/en-us/power-apps/maker/data-platform/data-platform-import-export · https://learn.microsoft.com/en-us/power-apps/maker/data-platform/data-platform-excel-addin · https://learn.microsoft.com/en-us/power-apps/user/import-data · https://learn.microsoft.com/en-us/power-apps/user/export-data-excel · https://learn.microsoft.com/en-us/power-apps/user/export-to-excel-online · https://learn.microsoft.com/en-us/power-apps/user/export-excel-dynamic-worksheet · https://learn.microsoft.com/en-us/power-apps/user/export-excel-static-worksheet · https://learn.microsoft.com/en-us/power-apps/user/export-excel-pivottable

- Portal, Import data from Excel: várias tabelas de uma vez, por arquivo Excel ou CSV
- Portal, Mapping status e Map status: ver colunas não mapeadas, com erro e obrigatórias
- Portal, atualizar ou inserir: usa chave primária ou alternativa; mostra total de inserções e atualizações
- Portal, Import from Excel (prévia): escolher planilha do arquivo
- Portal, Import from Excel (prévia): mapeamento sugerido {rede: busca vetorial em nuvem}
- Portal, Import from Excel (prévia): chave para atualizar; "None" só insere
- Portal, avisos de importação: em andamento, sucesso e erro com registro para baixar
- Portal, Export data: CSV por tabela; limite de 12 minutos
- Modelo por exportação: exportar, alterar e reimportar o mesmo arquivo
- Tipos fora da importação e exportação: Timezone, Choices, Image e File
- Colunas de sistema fora: dono, criado e modificado por/em e semelhantes
- Edit data in Excel: abre a tabela no Excel com suplemento {rede: suplemento e login online}
- Suplemento do Excel: Refresh, Publish, New, excluir linha e Design para escolher colunas {rede: suplemento online}
- App, Download Template: modelo Excel com colunas da exibição
- App, Import from Excel, CSV ou XML: um arquivo por vez; até 8 MB, .zip até 32 MB
- App, CSV: escolher delimitador de dados e de campo
- App, chave alternativa: escolher para atualizar linhas em CSV e XML
- App, Allow Duplicates: aceitar ou barrar duplicadas
- App, Review Mapping: obrigatórias, opcionais e Ignore
- App, mapear valores de conjunto de opções
- App, estados: Submitted, Parsing, Transforming, Importing, Completed
- App, resultado: contagem de Success, Failures e Partial Failures
- App, Export Error Rows: arquivo só com as linhas que falharam
- App, desfazer: Delete import source file, Delete imported records ou Delete All
- Exportar para Excel com formatação e lista suspensa nas opções
- Exportar Static Worksheet: tudo ou Page only; até 100.000 linhas
- Exportar Dynamic Worksheet: colunas à escolha e atualização pelo Excel; até 100.000 linhas {rede: conexão com o servidor}
- Exportar Dynamic PivotTable: até 100.000 linhas {rede: conexão com o servidor}
- Open in Excel Online: editar e salvar de volta {rede: Excel Online}

## Fluxos de dados (dataflows)
Fontes: https://learn.microsoft.com/en-us/power-apps/maker/data-platform/create-and-use-dataflows · https://learn.microsoft.com/en-us/power-apps/maker/data-platform/import-export-data

- New dataflow: nome e destino Dataverse ou só análise (Data Lake) {rede: serviço de fluxo de dados}
- Escolher fonte: arquivos, SQL, SharePoint, OData, Salesforce, JSON e outras {rede: conectores em nuvem}
- Editar consulta: editor Power Query com etapas visuais
- Editor avançado: ver e escrever o código da consulta
- Map to Standard: mapeia para tabela padrão do modelo comum; troca nome e tipo; faltantes ficam nulas
- Atualização manual {rede: serviço de fluxo de dados}
- Atualização por frequência: passos de 30 minutos com início em UTC {rede: agendador em nuvem}
- Atualização em dias e horas: diária ou semanal, com fuso {rede: agendador em nuvem}
- Baixar histórico de atualização {rede: serviço de fluxo de dados}

## Pesquisa
Fontes: https://learn.microsoft.com/en-us/power-apps/user/relevance-search · https://learn.microsoft.com/en-us/power-apps/user/facets-and-filters · https://learn.microsoft.com/en-us/power-apps/user/quick-find · https://learn.microsoft.com/en-us/power-apps/user/advanced-find · https://learn.microsoft.com/en-us/power-platform/admin/configure-relevance-search-organization

- Pesquisa global: caixa no topo do app, em todas as tabelas indexadas
- Buscas recentes: até 3 por navegador
- Linhas recentes: até 7, por tipo de tabela
- Sugestões ao digitar: a partir de 3 caracteres, com trecho em negrito
- Busca aproximada: aceita um caractere errado, sinônimos e abreviações
- Frase exata: entre aspas duplas
- Aba Top results: 20 melhores, mais uma aba por tabela, por relevância
- Motivo do resultado: ícone mostra o texto que casou
- Facetas: até 4 por tabela, configuráveis nas opções pessoais
- Facetas globais: dono, alterado em e criado em
- Valores da faceta: 4 maiores, com contagem; Show more leva a 15
- Faceta de data: período De e Até
- Limitar a busca a uma tabela no seletor da caixa
- Colunas pesquisáveis: texto, várias linhas, Choice e Lookup; número e data não
- Conteúdo de arquivos: PDF, Office, HTML, XML, ZIP, EML, texto e JSON, notas e anexos; até 2 MB
- Pesquisa por categorias (sem Dataverse search): até 10 tabelas e 80 linhas por tabela; começo do texto ou curinga
- Filter with: restringe a uma tabela
- Localização avançada moderna: escolhe a tabela e abre a grade com Edit filters
- Localização avançada antiga: tabela, critérios, colunas, ordem e tabelas relacionadas
- Ligar ou desligar a pesquisa no ambiente: índice removido em 12 h {rede: administração em nuvem}
- Colunas pesquisadas: definidas pela exibição Quick Find

## Detecção de duplicidade
Fontes: https://learn.microsoft.com/en-us/power-platform/admin/set-up-duplicate-detection-rules-keep-data-clean · https://learn.microsoft.com/en-us/power-platform/admin/run-bulk-system-jobs-detect-duplicate-records · https://learn.microsoft.com/en-us/power-apps/user/merge-duplicate-records

- Nova regra: nome, descrição, tabela base e tabela comparada (mesma ou outra)
- Critérios por coluna: Exact Match, Same First Characters e Same Last Characters com número de caracteres
- Exclude inactive matching records
- Case-sensitive
- Ignore Blank Values; com um só critério, vazios são sempre ignorados
- Current matchcode length: limite dos critérios
- Publish e Unpublish: até 5 regras publicadas por tabela base
- Regras prontas para conta e contato
- Aviso ao criar ou alterar: mostra as semelhantes e permite Ignore And Save
- Aviso ao importar
- Tarefa em massa: tabela, exibição, critérios, nome, início e repetição em dias
- Aviso por e-mail ao fim da tarefa {rede: envio de e-mail}

## Auditoria
Fonte: https://learn.microsoft.com/en-us/power-platform/admin/manage-dataverse-auditing

- Ligar auditoria em três níveis: ambiente, tabela e coluna
- Auditoria por tabela: Audit changes to its data em Advanced options
- Auditoria por coluna: Enable auditing em Advanced options
- Auditar conjuntos de tabelas: comuns, vendas, marketing e atendimento
- Eventos registrados: criar, alterar, excluir, compartilhar, associar e desassociar N:N, mudar funções e apagar registros de auditoria
- Alteração só gera registro quando o valor muda de fato
- Audit History: aba Related da linha, com valor antigo e novo
- Filter on: filtra o histórico por coluna
- Audit Summary: lista geral de registros; só ordena por Changed Date
- Enable/Disable Filters no resumo: vários filtros juntos
- Valores grandes: cortados em 5 KB, cerca de 5.000 caracteres
- Rótulo original de Choice no registro: opção StoreLabelNameforPicklistAudits
- Retenção: Forever ou personalizada até 24.855 dias; vale para registros novos
- Apagar registros de auditoria: Delete Logs
- Apagar o histórico de uma linha: exige privilégio próprio
- Log access: registra entradas no sistema {rede: vários usuários e servidor}
- Read logs: registra leituras {rede: Microsoft Purview}
- Single e Multiple record auditing por tabela: abertura de linha e de lista {rede: Microsoft Purview}

## Segurança
Fontes: https://learn.microsoft.com/en-us/power-platform/admin/security-roles-privileges · https://learn.microsoft.com/en-us/power-platform/admin/create-edit-security-role · https://learn.microsoft.com/en-us/power-platform/admin/field-level-security · https://learn.microsoft.com/en-us/power-platform/admin/create-manage-masking-rules · https://learn.microsoft.com/en-us/power-platform/admin/hierarchy-security · https://learn.microsoft.com/en-us/power-platform/admin/manage-teams · https://learn.microsoft.com/en-us/power-apps/user/share-row · https://learn.microsoft.com/en-us/power-apps/user/assign-or-share-records · https://learn.microsoft.com/en-us/power-apps/user/access-checker · https://learn.microsoft.com/en-us/power-apps/user/access-team

- Criar função de segurança: nome, unidade de negócio, descrição e herança de privilégio de equipe {rede: vários usuários}
- Copiar função de segurança {rede: vários usuários}
- Funções cumulativas: a pessoa soma os acessos de todas {rede: vários usuários}
- Incluir ou remover membros da função {rede: vários usuários}
- Privilégios de tabela: Create, Read, Write, Delete, Append, Append To, Assign e Share {rede: vários usuários}
- Níveis de acesso: None, User, Business Unit, Parent: Child Business Unit e Organization {rede: vários usuários}
- Tabela da organização: privilégio só com Organization ou None {rede: vários usuários}
- Privilégios diversos e de privacidade, como exportar e imprimir {rede: vários usuários}
- Copy table permissions: replica de uma tabela para outras {rede: vários usuários}
- Permission Settings: No Access, Full Access, Collaborate, Private, Reference e Custom {rede: vários usuários}
- Filtrar tabelas da função: todas, com ou sem permissão; busca e visão compacta {rede: vários usuários}
- Equipe Owner: dona de linhas, com funções próprias {rede: vários usuários}
- Equipe Access: acesso por linha, sem posse {rede: vários usuários}
- Equipe de grupo do Microsoft Entra {rede: diretório em nuvem}
- Dados da equipe: nome, descrição, unidade de negócio, administrador e tipo {rede: vários usuários}
- Incluir ou remover usuário na subgrade Access Team Members {rede: vários usuários}
- Segurança de coluna: Enable column security {rede: vários usuários}
- Perfil de segurança de coluna: Read, Read unmasked, Update e Create, com equipes e usuários {rede: vários usuários}
- Read unmasked: All Records, One record ou Not Allowed {rede: vários usuários}
- Valor protegido aparece como asteriscos {rede: vários usuários}
- Não protegíveis: coluna virtual, lookup, fórmula, nome primário e colunas de sistema {rede: vários usuários}
- Regra de máscara: nome, expressão regular, caractere de máscara e teste em texto simples e rico {rede: ambiente gerenciado}
- Atribuir linhas: a mim, a usuário ou a equipe; aceita várias {rede: vários usuários}
- Compartilhar linhas: usuário ou equipe com permissões marcadas; rever e remover acesso {rede: vários usuários}
- Check Access: mostra o acesso próprio ou de outra pessoa à linha {rede: vários usuários}
- Origem do acesso: posse, função, compartilhamento ou hierarquia {rede: vários usuários}
- Hierarquia por gerente: gerente altera dados dos diretos e lê os indiretos {rede: vários usuários}
- Hierarquia por cargo: atravessa unidades de negócio {rede: vários usuários}
- Profundidade da hierarquia: limita os níveis de leitura {rede: vários usuários}

## Soluções
Fontes: https://learn.microsoft.com/en-us/power-apps/maker/data-platform/solutions-overview · https://learn.microsoft.com/en-us/power-apps/maker/data-platform/create-solution · https://learn.microsoft.com/en-us/power-apps/maker/data-platform/solutions-area · https://learn.microsoft.com/en-us/power-apps/maker/data-platform/preferred-solution · https://learn.microsoft.com/en-us/power-apps/maker/data-platform/export-solutions · https://learn.microsoft.com/en-us/power-apps/maker/data-platform/import-update-export-solutions · https://learn.microsoft.com/en-us/power-apps/maker/data-platform/update-solutions · https://learn.microsoft.com/en-us/power-apps/maker/data-platform/solution-layers · https://learn.microsoft.com/en-us/power-apps/maker/data-platform/solution-history · https://learn.microsoft.com/en-us/power-apps/maker/data-platform/view-component-dependencies · https://learn.microsoft.com/en-us/power-apps/maker/data-platform/object-checker · https://learn.microsoft.com/en-us/power-apps/maker/data-platform/use-powerapps-checker

- Nova solução: Display Name, Name, Publisher, Version, Configuration Page e Description
- Name da solução: só letras, números e sublinhado; fixo depois de salvar
- Soluções padrão: Common Data Service Default Solution e Default Solution (todos os componentes)
- Solução preferida: recebe componentes criados fora de uma solução
- Novo publicador: nome, nome único, descrição, prefixo e prefixo de valor de escolha
- Trocar o publicador: em Settings, só na não gerenciada
- Editar propriedades da solução
- Excluir solução: na não gerenciada os componentes ficam; some só o contêiner
- New: criar componente dentro da solução
- Add existing: trazer componente que já existe
- Remove from this solution: tira sem apagar do ambiente
- Delete from this environment: apaga de vez, com os dados
- Publish all customizations
- Páginas da solução: Overview, Objects, History, Pipelines e Source control
- Árvore de objetos com busca de objetos e subcomponentes
- Colunas da lista: Display name, Name, Type, Managed, Customized e Last modified
- Exportar: publicar tudo antes, número de versão automático ou digitado, e verificação opcional
- Exportar como Managed ou Unmanaged, em .zip; solução gerenciada não sai de novo
- Exportar no clássico: aviso de componentes faltantes e configurações do sistema
- Importar .zip ou .cab: até 95 MB
- Importar: escolher conexões e preencher variáveis de ambiente
- Importar: lista de dependências faltantes
- Importar: ligar ou não etapas de plug-in e fluxos
- Importar com falha: baixar registro em XML
- Atualizar com Upgrade: apaga o que saiu da nova versão (padrão)
- Atualizar com Stage for Upgrade: adia a exclusão até Apply Solution Upgrade
- Atualizar com Update: mantém o que saiu
- Propriedades gerenciadas: definem o que pode ser personalizado depois
- Camadas da solução: uma não gerenciada sobre as gerenciadas e a do sistema
- Ver camadas de um componente: propriedades alteradas e todas
- See history: operação, suboperação, início, fim, versão, publicador e resultado; 180 dias
- Show dependencies: abas Delete blocked by, Used by e Uses
- Object checker: verifica app orientado a modelo e mapa do site, com correção sugerida
- Solution checker: análise estática com lista de problemas {rede: serviço de análise}
- Pipelines: implantar em outros ambientes {rede: vários ambientes}
- Connect to Git: sincroniza objetos {rede: Azure DevOps}
- Create a plan: documento gerado a partir da solução {rede: IA em nuvem}
- Open AppSource: buscar soluções prontas {rede: loja online}
- Switch to classic: explorador antigo

## Referências de conexão
Fonte: https://learn.microsoft.com/en-us/power-apps/maker/data-platform/create-connection-reference

- Criar referência: Display name, descrição, Connector e Connection {rede: conectores em nuvem}
- Criação automática ao fazer conexão no fluxo ou no Studio {rede: conectores em nuvem}
- Trocar a conexão da referência sem mexer nos fluxos {rede: conectores em nuvem}
- Avisar fluxo que usa conexão direta e trocar por referência {rede: conectores em nuvem}

## Variáveis de ambiente
Fonte: https://learn.microsoft.com/en-us/power-apps/maker/data-platform/environmentvariables

- Criar variável: Display name, Name, tipo, Current Value e Default Value
- Tipos: Decimal number, Text, JSON, Two options, Data source e Secret
- Current Value vence o Default Value
- Remover o valor da solução: para não levar ao próximo ambiente
- Pedir valor na importação quando não existe
- Data source: conector, conexão e tipo de parâmetro {rede: conectores em nuvem}
- Secret: valor guardado fora {rede: Azure Key Vault}
- Criar variável automaticamente ao ligar fonte de dados no app
- Usar em apps, fluxos, plug-ins e painéis Power BI

## Definições de configuração (settings)
Fonte: https://learn.microsoft.com/en-us/power-apps/maker/data-platform/create-edit-configure-settings

- Criar definição: Display name, Name, descrição, tipo, valor padrão, nível de liberação e link de ajuda
- Tipos: Number, String e Yes/No; não muda depois de criar
- Onde o valor pode mudar: ambiente e app, só ambiente, só app ou nenhum
- Valor do ambiente vence o padrão; valor do app vence os dois
- Incluir definição existente na solução, com ou sem o valor do ambiente
- Editar ou remover definição

## Fluxos de trabalho clássicos
Fontes: https://learn.microsoft.com/en-us/power-apps/maker/data-platform/overview-realtime-workflows · https://learn.microsoft.com/en-us/power-apps/maker/data-platform/configure-workflow-steps · https://learn.microsoft.com/en-us/power-apps/maker/data-platform/monitor-manage-processes · https://learn.microsoft.com/en-us/power-apps/maker/data-platform/best-practices-workflow-processes · https://learn.microsoft.com/en-us/power-automate/workflow-processes · https://learn.microsoft.com/en-us/power-automate/configure-workflow-steps

- Criar: New > Automation > Process > Workflow; nome, tabela e segundo plano ou tempo real
- Fluxo em segundo plano: roda depois, sem a pessoa esperar
- Fluxo em tempo real: roda na hora e pode barrar a operação
- Converter entre segundo plano e tempo real; espera precisa sair antes
- Gatilhos: linha criada, mudança de status, atribuição, mudança de colunas e exclusão
- Momento no tempo real: criação só After; exclusão só Before; demais Before ou After
- Executar como: dono do fluxo ou quem fez a mudança; dono pode ser trocado
- Estágios: agrupam passos só para leitura
- Ação Create Row
- Ação Update Row: a própria linha, linhas N:1 ou criadas antes no fluxo
- Ação Assign Row {rede: vários usuários}
- Ação Send Email: mensagem nova ou modelo {rede: envio de e-mail}
- Ação Start Child Workflow
- Ação Change Status
- Ação Stop Workflow: Succeeded ou Canceled, com mensagem
- Custom Step: ação ou condição feita por desenvolvedor
- Definir valores: set, append, increment, decrement, multiply e clear
- Form Assistant: valores dinâmicos da linha e das ligadas em N:1, com alternativa e valor padrão
- Check Condition: Equals, Does Not Equal, Contains Data, Does Not Contain Data, Under e Not Under
- Conditional Branch: "senão, se"
- Default Action: "senão"
- Wait Condition: pausa até a condição valer; só em segundo plano
- Parallel Wait Branch: espera alternativa, como prazo limite
- Modelo de processo: criar fluxo a partir de um modelo salvo
- Proteção contra repetição sem fim: para após 16 execuções seguidas na mesma linha
- Ver erros: aba Process Session e opção de guardar registros de falha
- Estados: Ready, Suspended, Locked e Completed, com motivos como Waiting, In Progress, Succeeded, Failed e Canceled

## Ações personalizadas
Fontes: https://learn.microsoft.com/en-us/power-apps/maker/data-platform/create-actions · https://learn.microsoft.com/en-us/power-apps/maker/data-platform/configure-actions · https://learn.microsoft.com/en-us/power-apps/maker/data-platform/invoke-custom-actions-workflow-dialog

- Criar processo de categoria Action: nome, tabela ou None (global), do zero ou de modelo
- Nome único com prefixo do publicador
- Argumentos de entrada e saída: nome, tipo, obrigatório e descrição; ordem editável
- Tipos de argumento: Boolean, DateTime, Decimal, Table, entityCollection, entityReference, Float, Integer, Money, Picklist e String
- Enable rollback: desfaz tudo se um passo falhar
- Activate as: processo ou modelo
- Estágios e passos como nos fluxos em tempo real
- Desativar antes de editar
- Chamar a ação dentro de um fluxo de trabalho, sem código

## Fluxos de processo de negócio
Fontes: https://learn.microsoft.com/en-us/power-automate/business-process-flows-overview · https://learn.microsoft.com/en-us/power-automate/create-business-process-flow · https://learn.microsoft.com/en-us/power-automate/enhance-business-process-flows-branching · https://learn.microsoft.com/en-us/power-automate/bpf-add-on-demand-workflow · https://learn.microsoft.com/en-us/power-apps/user/work-with-business-processes

- Criar: New > Automation > Process > Business process flow; nome, nome lógico e tabela
- Descrição do processo: até 2.000 caracteres
- Componente Stage: nome, categoria, tabela e relação com o estágio anterior
- Categorias de estágio: escolha global editável
- Componente Step: rótulo, coluna e Required
- Passo obrigatório trava o avanço; Sim/Não obrigatório precisa ser Sim
- Componente Condition: ramos por regras do estágio anterior, só AND ou só OR
- Connector: junta ramos em um estágio
- Componente Workflow: na entrada ou saída do estágio
- Global Workflow: ao ativar, concluir ou abandonar o processo
- Action Step: botão Execute que roda ação ou fluxo
- Limites: 10 ativos por tabela, 30 estágios, 30 passos por estágio, 5 tabelas
- Reordenar blocos por arrastar e soltar
- Validate, Save, Snapshot e minimapa
- Activate: liberar para uso
- Order Process Flow: define o processo padrão das linhas novas
- Edit Security Roles: quem pode usar o processo {rede: vários usuários}
- Barra do processo no topo do formulário, com estágio atual destacado
- Next Stage: avança e abre ou cria a linha da próxima tabela
- Voltar a estágio anterior: Set Active
- Fixar o estágio na lateral
- Switch Process: troca o processo; cada um guarda onde parou
- Concluir ou abandonar o processo
- Tabela personalizada: marcar opção de processos na definição; não desfaz

## Funções e plug-ins com pouco código (prévia)
Fontes: https://learn.microsoft.com/en-us/power-apps/maker/data-platform/functions-overview · https://learn.microsoft.com/en-us/power-apps/maker/data-platform/low-code-plug-ins

- Criar função: New > Automation > Function
- Propriedades da função: Display name, Name, descrição, solução e expressão Power Fx
- Entradas e saídas: Boolean, String, Float, Decimal, DateTime e Integer
- Tabelas referenciadas: até 5 por função
- Testar função com valores e Play
- Editar ou excluir função
- Plug-in automático: roda em Create, Update ou Delete de uma tabela
- Momento do plug-in: antes (Pre-operation) ou depois (Post operation) de gravar
- Plug-in instantâneo: acionado à mão, escopo global ou da tabela; substituído por funções
- Usar conector dentro do plug-in {rede: conectores em nuvem}

## Linha do tempo: configuração
Fonte: https://learn.microsoft.com/en-us/power-apps/maker/model-driven-apps/set-up-timeline-control

- Adicionar o componente Timeline ao formulário; aceita mais de um
- Nome do controle: sem espaços
- Records shown on page: 10 por padrão, até 50; depois, Load more
- Tipos exibidos: Activities, Notes e Posts
- Quick entry record type: nota (padrão) ou publicação
- Sort order default: decrescente por padrão
- Enable filter pane: ligado por padrão
- Expand filter pane: desligado por padrão
- Edit filter pane: filtros já aplicados ao abrir
- Enable search bar: ligada por padrão
- Expand all records: desligado por padrão
- Comandos de e-mail: Reply, Reply All e Forward, com ordem {rede: envio de e-mail}
- What you've missed: resumo de novidades no topo, ligado por padrão
- Ligar cada tipo de atividade em separado; aviso acima de 10 tipos
- Etiqueta de status: Active, Overdue e Closed
- Create directly from timeline, por tipo de atividade
- Formulário para criar e abrir: padrão, criação rápida, principal ou diálogo principal
- Comandos por atividade: até 5, em ordem escolhida (prévia)
- Regarding records: linhas ligadas de conta, contato e outras
- Formulário de cartão por atividade: Header até 6 colunas (2 visíveis), Details até 4 (3 visíveis)
- Coluna de data de ordenação das atividades
- Agrupamento de atividades: Extended, Related ou None em conta e contato
- Notas: ordenar por criação ou alteração
- Notas: configurar cabeçalho, corpo e rodapé, com rótulo e quando mostrar
- Notas: Quick save com Ctrl+S
- Notas: configuração própria do editor rico por recurso da Web
- Publicações: do usuário e automáticas {rede: apps do Dynamics 365}
- Tabela personalizada na linha do tempo: precisa ser do tipo Activity
- Linha do tempo em painel: opções reduzidas, sem notas

## Linha do tempo: uso
Fontes: https://learn.microsoft.com/en-us/power-apps/user/add-activities · https://learn.microsoft.com/en-us/power-apps/user/use-@mentions

- Create a timeline record: compromisso, e-mail, telefonema, tarefa e nota
- Filtrar por tipo de linha
- Filtrar por tipo de atividade
- Filtrar por status e por motivo do status, com contagem
- Filtrar por vencimento: próximas 24 h, 7 ou 30 dias e o mesmo para trás
- Filtrar por data de alteração: 24 h, 7 ou 30 dias
- Clear all filters
- Remember my filters: guarda os filtros
- Buscar por título, assunto, corpo e descrição, com destaque
- Expandir ou recolher uma linha ou todas
- Refresh timeline
- Ordenar do novo para o antigo ou o contrário
- Display layout: Roomy (padrão) ou Cozy
- Reset to default
- E-mail aberto dentro da linha do tempo
- E-mails em conversa: 10 respostas mais recentes e Show more
- Nota com título, texto rico e imagem: até 100.000 caracteres
- Anexo em nota: um arquivo por nota
- Prévia de anexo: JPG, PNG e PDF; Ctrl + clique baixa direto
- Menção a pessoas com @ {rede: vários usuários}
- Referência a conta ou contato com #
- Ações de tarefa e compromisso: Assign, Close Activity, Add to Queue, Open Row e Delete
- Ações de nota: Edit e Delete
- Ações de publicação: Like, Reply e Delete {rede: vários usuários}

## Calendário
Fontes: https://learn.microsoft.com/en-us/power-apps/maker/model-driven-apps/add-calendar-control · https://learn.microsoft.com/en-us/power-apps/user/calendar-view

- Trocar a grade da exibição por calendário: vale para todas as exibições da tabela
- Colunas do calendário: Start date, End date, Description e Duration
- Visões Day, Week e Month
- Primeiro dia da semana: padrão domingo, configurável
- Mostrar número da semana
- Show As: alternar Calendar e Read Only Grid
- Resumo ao clicar, com More Details e Delete
- Criar por duplo clique no dia ou por arrastar horários; duração padrão de 30 minutos
- Buscar pelo começo do título

## Conexões, comentários de avaliação e estado da linha
Fontes: https://learn.microsoft.com/en-us/power-apps/maker/data-platform/configure-connection-roles · https://learn.microsoft.com/en-us/power-apps/user/add-connection-role · https://learn.microsoft.com/en-us/power-apps/maker/data-platform/configure-entity-feedback · https://learn.microsoft.com/en-us/power-apps/user/deactivate-activate-account-contact

- Conectar linhas sem relação formal: função, descrição, início e fim; exige Can have connections
- Criar função de conexão: nome, categoria e descrição
- Categorias: Business, Family, Social, Sales, Other, Stakeholder, Sales Team e Service; editáveis
- Tipos de linha permitidos na função de conexão
- Funções recíprocas: uma ou várias; pode apontar para si mesma
- Avaliação de linhas: Allow feedback na tabela; não desliga depois
- Campos da avaliação: título, origem, nota mínima, máxima, nota e comentários
- Nota normalizada: calculada de 0 a 1
- Desativar linha: vira só leitura, mantendo relações
- Ativar linha de novo

## Tabelas virtuais
Fontes: https://learn.microsoft.com/en-us/power-apps/maker/data-platform/create-virtual-tables-using-connectors · https://learn.microsoft.com/en-us/power-apps/maker/data-platform/create-edit-virtual-entities · https://learn.microsoft.com/en-us/power-apps/maker/data-platform/setup-virtual-table-relationships · https://learn.microsoft.com/en-us/power-apps/maker/data-platform/limits-tshoot-virtual-tables · https://learn.microsoft.com/en-us/power-apps/maker/data-platform/create-virtual-tables-using-excel

- Criar tabela virtual: New > Table > Virtual table, com assistente {rede: fonte externa}
- Fontes: SQL Server, SharePoint, Fabric, Salesforce, Oracle, Snowflake, PostgreSQL e Azure Databricks {rede: fonte externa}
- Excel no OneDrive: precisa de tabela e coluna GUID {rede: OneDrive}
- Fonte OData v4: nome, URL e tempo limite {rede: serviço externo}
- Provedor próprio por plug-in {rede: serviço externo}
- Ler, criar, alterar e excluir na fonte sem copiar dados {rede: fonte externa}
- Referência de conexão automática ou manual {rede: fonte externa}
- Variável de ambiente ligada à tabela virtual {rede: fonte externa}
- Relações N:1 e várias tabelas, com tabela local ou do mesmo provedor; virtual não fica no lado 1 {rede: fonte externa}
- Exige um campo de texto e uma chave GUID ou inteira {rede: fonte externa}
- Limites: 1.000 linhas por consulta e texto até 4.000 caracteres {rede: fonte externa}
- Sem auditoria, cumulativas, calculadas, painéis, gráficos, File e Image {rede: fonte externa}

## Recursos de IA
Fontes: https://learn.microsoft.com/en-us/power-apps/maker/data-platform/configure-form-row-summary · https://learn.microsoft.com/en-us/power-apps/user/form-filling-assistance · https://learn.microsoft.com/en-us/power-apps/user/find-data-with-ai · https://learn.microsoft.com/en-us/power-apps/user/visualize-data-in-copilot · https://learn.microsoft.com/en-us/power-apps/maker/data-platform/data-platform-copilot · https://learn.microsoft.com/en-us/power-apps/maker/data-platform/data-platform-intelligence · https://learn.microsoft.com/en-us/power-apps/maker/data-platform/data-platform-business-skill-overview · https://learn.microsoft.com/en-us/power-apps/maker/data-platform/data-platform-mcp · https://learn.microsoft.com/en-us/power-apps/maker/data-platform/data-validation-email-column

- Resumo de linha: prompt com colunas escolhidas por Add ou / {rede: IA em nuvem}
- Test prompt: prévia com a linha alterada por último {rede: IA em nuvem}
- Aplicar o resumo a formulários principais e exibições da tabela {rede: IA em nuvem}
- Show row summary: mostrar ou ocultar sem perder o prompt {rede: IA em nuvem}
- Preenchimento assistido: sugestões no campo, com fonte ao passar o mouse {rede: IA em nuvem}
- Aceitar ou limpar uma ou todas as sugestões {rede: IA em nuvem}
- Smart paste: preenche a partir do texto ou imagem copiados {rede: IA em nuvem}
- Preencher por arquivo: txt, docx, csv, pdf, png, jpg, jpeg e bmp {rede: IA em nuvem}
- Filtrar grade por frase em linguagem natural {rede: IA em nuvem}
- Visualize: gráfico gerado da exibição; editar tipo e colunas, salvar e filtrar a grade ao clicar {rede: IA em nuvem}
- Pedir gráfico por frase {rede: IA em nuvem}
- Conhecimento para o copiloto: sinônimos e definições {rede: Copilot Studio}
- Business skills: instruções de processo para agentes {rede: IA em nuvem}
- Servidor MCP do Dataverse {rede: serviço em nuvem}
- Coluna de prompt: até 5 por tabela; roda ao criar ou mudar entrada, com filtro de condição {rede: IA em nuvem}
- Validação inteligente de e-mail (prévia): sintaxe, domínio descartável e endereço de teste; avisa sem impedir {rede: serviço em nuvem}

## Retenção e exclusão em massa
Fontes: https://learn.microsoft.com/en-us/power-apps/maker/data-platform/data-retention-overview · https://learn.microsoft.com/en-us/power-apps/maker/data-platform/data-retention-set · https://learn.microsoft.com/en-us/power-apps/maker/data-platform/data-retention-manage · https://learn.microsoft.com/en-us/power-apps/maker/data-platform/data-retention-view · https://learn.microsoft.com/en-us/power-platform/admin/delete-bulk-records · https://learn.microsoft.com/en-us/power-platform/admin/view-take-action-bulk-deletion-jobs

- Enable long term retention na tabela: liga também as filhas {rede: ambiente gerenciado}
- Nova política: tabela, nome, critério por exibição, início e frequência {rede: ambiente gerenciado}
- Frequências: Once, Daily, Weekly, Monthly e Yearly {rede: ambiente gerenciado}
- Histórico de execuções da política com total de linhas {rede: ambiente gerenciado}
- Editar, desativar ou excluir política {rede: ambiente gerenciado}
- Change to retained data em Edit filters: consulta só leitura dos dados retidos {rede: ambiente gerenciado}
- Exclusão em massa: assistente com tabela, critérios, início e repetição
- Permanent deletion: sem guardar para restauração
- Restaurar linhas de uma exclusão em massa
- Acompanhar tarefa: status, consulta e falhas
- Pausar (a partir de 1.000 linhas), adiar, retomar ou cancelar
- Mudar a repetição da tarefa
- Aviso por e-mail ao terminar {rede: envio de e-mail}

## Traduções, mensagens, ícones e ajuda
Fontes: https://learn.microsoft.com/en-us/power-apps/maker/data-platform/export-customized-entity-field-text-translation · https://learn.microsoft.com/en-us/power-apps/maker/data-platform/import-translated-entity-field-text · https://learn.microsoft.com/en-us/power-apps/maker/data-platform/edit-system-entity-messages · https://learn.microsoft.com/en-us/power-apps/maker/model-driven-apps/change-custom-entity-icons · https://learn.microsoft.com/en-us/power-apps/maker/data-platform/display-custom-icons-instead · https://learn.microsoft.com/en-us/power-apps/maker/data-platform/create-custom-help-pages

- Export translations: .zip com CrmTranslations.xml para editar no Excel, uma coluna por idioma
- Import translations: textos de até 500 caracteres; republicar depois
- Editar mensagem de tabela do sistema: texto próprio e comentário (prévia)
- Ícone de tabela personalizada: SVG, GIF, PNG ou JPG, 16x16, até 10 KB
- Ícone para formulários da tabela: 32x32
- Ícones na lista por valor da coluna: função JavaScript com imagem e dica; não vale em exibição pessoal
- Painel de ajuda próprio: por tabela, formulário, painel, idioma e app
- Editor da ajuda: negrito, itálico, sublinhado, tachado, marcadores, numeração e desfazer
- Seções recolhíveis na ajuda
- Links na ajuda: mesma janela ou nova
- Vídeo e imagem na ajuda por link {rede: conteúdo hospedado na internet}
- Balões e marcas de destaque apontando partes da tela
- Levar páginas de ajuda na solução

## Modelos de documento
Fontes: https://learn.microsoft.com/en-us/power-apps/maker/model-driven-apps/templates-overview · https://learn.microsoft.com/en-us/power-platform/admin/using-word-templates-dynamics-365 · https://learn.microsoft.com/en-us/power-platform/admin/analyze-your-data-with-excel-templates

- Modelo Word: escolher tabela e relações 1:N, N:1 e N:N; baixa .docx com os dados
- Gerar documento Word preenchido a partir da linha
- Limite: até 100 linhas relacionadas por relação
- Modelo Word pessoal ou da organização
- Modelo Excel: escolher tabela e exibição e baixar

## Integração analítica
Fonte: https://learn.microsoft.com/en-us/power-apps/maker/data-platform/azure-synapse-link-data-lake

- Synapse Link: ligar, escolher tabelas, acompanhar, desligar e religar {rede: Azure}

## Atalhos de teclado
Fonte: https://learn.microsoft.com/en-us/power-apps/user/keyboard-shortcuts

- Geral: F2 ativa avisos e janelas suspensas
- Geral: Ctrl+F6 e Ctrl+Shift+F6 percorrem as regiões da página
- Formulário: Ctrl+S salva
- Formulário: Enter executa; Esc cancela ou fecha
- Formulário: Tab e Shift+Tab mudam de coluna; setas mudam de opção; Ctrl+Home vai à região da página
- Lookup: seta para baixo mostra recentes; Enter abre; Esc fecha; setas direita e esquerda mostram ou ocultam detalhes
- E-mail: Alt+0 ajuda; Alt+1 editor; Alt+2 HTML; Alt+3 prévia; Alt+F10 barra; Alt+- recolhe a barra
- E-mail: Ctrl+Z, Shift+Ctrl+Z, Ctrl+B, Ctrl+I e Ctrl+U
- Grade editável: setas movem entre células; Enter desce
- Grade editável: digitar substitui; espaço continua a edição; F2 seleciona o valor
- Grade editável, data: F4 ou Alt+seta para baixo abre o calendário
- Grade editável, lista: espaço abre; setas percorrem; Enter escolhe; Esc cancela
- Grade editável, Sim/Não: espaço alterna; F4 ou Alt+seta para baixo abre a lista
- Grade editável, cabeçalho: espaço abre ordenar e filtrar
- Grade editável: Page Down e Page Up trocam de página
- Painel interativo: Enter ou espaço ativa; Tab muda de elemento; setas mudam de item; Ctrl+Alt+A vai à barra global
- Filtro global: Home e End na árvore; Delete remove o filtro
- Fluxos do painel: Ctrl+F6 e Ctrl+Shift+F6 trocam de fluxo
- Gráfico: setas percorrem os pontos; Enter ou espaço filtra
- Data e hora: Enter, espaço ou seta para baixo abre; Home e End vão às pontas; Esc fecha
- Resultados de busca: setas percorrem resultados e lista de exibições
- Processo de negócio: seta para baixo entra nas colunas; Enter expande o estágio

## Configurações pessoais
Fonte: https://learn.microsoft.com/en-us/power-apps/user/set-personal-options

- Appearance: densidade da tela
- General: painel e aba iniciais
- General: linhas por página, de 25 a 250
- General: modo da localização avançada, simples ou detalhado
- General: fuso horário
- General: moeda padrão
- General: alto contraste
- General: prefixo telefônico do país
- Activities: visão padrão do calendário e horário de trabalho
- Formats: região e formatos de número, moeda, hora e data, com prévia
- Email Templates: criar e editar modelos pessoais
- Email Signatures: criar e editar assinaturas
- Email: outros enviam por mim e rastreio de mensagens {rede: servidor de e-mail}
- Synchronization: filtros e campos do Outlook e Exchange {rede: Exchange}
- Privacy: envio de relatório de erro {rede: envio à Microsoft}

## Configurações do sistema
Fontes: https://learn.microsoft.com/en-us/power-platform/admin/settings-behavior · https://learn.microsoft.com/en-us/power-platform/admin/system-settings-dialog-box-general-tab · https://learn.microsoft.com/en-us/power-platform/admin/system-settings-dialog-box-formats-tab · https://learn.microsoft.com/en-us/power-platform/admin/turn-duplicate-detection-rules-off-whole-organization

- Salvamento automático: 30 segundos após a mudança; ligado por padrão
- Ordem do nome completo: padrão nome e sobrenome
- Casas decimais de preço: padrão 2
- Mostrar moeda por símbolo (padrão) ou código
- Formatos da organização: número, moeda, hora e data, com prévia
- Extensões de anexo bloqueadas
- Limite da localização rápida: aviso acima de 10.000 linhas
- Tabelas da pesquisa por categorias
- Prefixo telefônico padrão do país
- Endereço de ajuda próprio: global ou por tabela, com parâmetros
- Modo aplicativo: sem menus do navegador; desligado por padrão
- Tela de boas-vindas ao entrar
- Mostrar botão Switch to classic
- Compartilhar linha reatribuída com o dono antigo {rede: vários usuários}
- Canal de atualização: mensal ou semestral {rede: serviço em nuvem}
- Duplicidade: ligar no ambiente e escolher ao criar ou alterar e ao voltar online
