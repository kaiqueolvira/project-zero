# Dados (equivalente local do Dataverse)

Situação: **validado, paridade pendente** (não está pronto pela regra de paridade 1 pra 1).

Tudo fica em `dados/dados.db` (SQLite) e em `dados/arquivos`. É a fonte dos apps BI, Aplicativos, Fluxos e Agentes.
As fórmulas usam o nome lógico das colunas, vírgula entre argumentos e ponto nos decimais.

Estados: `[x]` existe e tem teste do efeito; `[~]` existe em parte; `[ ]` falta; `2ª fase` só faz sentido em rede ou com várias pessoas; `inviável` com motivo.
Funções de IA que o original faz na nuvem contam como `[ ]`, porque dá para fazer com a IA local.

<!--totais-->
**1058 funções: 915 prontas e testadas · 5 parciais · 7 faltam · 131 2ª fase · 0 inviáveis**

| Área | [x] | [~] | [ ] | 2ª fase | inviável |
|---|--:|--:|--:|--:|--:|
| Tabelas | 61 |  | 2 | 15 |  |
| Tabelas elásticas | 10 |  |  | 1 |  |
| Colunas: criação e propriedades | 27 |  | 1 | 2 |  |
| Tipos de coluna | 43 | 1 |  | 4 |  |
| Data e hora: comportamento e formato | 11 |  |  |  |  |
| Numeração automática | 12 |  |  |  |  |
| Colunas de fórmula (Power Fx) | 24 |  |  |  |  |
| Colunas calculadas | 17 |  |  | 1 |  |
| Colunas cumulativas (rollup) | 14 |  |  |  |  |
| Status e transições | 4 |  |  |  |  |
| Escolhas (choices) | 15 |  |  |  |  |
| Relações | 24 |  |  | 10 |  |
| Mapeamento de colunas e hierarquia | 7 |  |  |  |  |
| Chaves alternativas | 8 |  |  |  |  |
| Exibições (views) | 30 |  |  | 1 |  |
| Operadores de filtro e FetchXML | 37 |  |  | 4 |  |
| Grade no app: exibições do usuário | 31 |  |  | 2 |  |
| Controle de grade do Power Apps | 27 |  |  |  |  |
| Visualização de coluna na grade (prévia) | 5 |  |  |  |  |
| Formulários: tipos e gestão | 15 |  |  | 2 |  |
| Designer de formulário | 36 |  |  |  |  |
| Formulários: componentes e controles | 18 |  | 1 | 3 |  |
| Formulários: mais controles | 6 |  | 1 | 4 |  |
| Eventos e scripts de formulário | 8 |  |  |  |  |
| Regras de negócio | 29 |  |  |  |  |
| Gráficos | 18 |  | 1 |  |  |
| Painéis (dashboards) | 19 | 1 |  | 3 |  |
| Edição de dados | 11 |  |  |  |  |
| Excel, CSV e outras importações | 24 |  |  | 5 |  |
| Fluxos de dados (dataflows) | 9 |  |  |  |  |
| Pesquisa | 19 | 1 |  | 1 |  |
| Detecção de duplicidade | 11 |  |  | 1 |  |
| Auditoria | 13 | 2 |  | 3 |  |
| Segurança |  |  |  | 29 |  |
| Soluções | 35 |  |  | 4 |  |
| Referências de conexão |  |  |  | 4 |  |
| Variáveis de ambiente | 8 |  |  | 1 |  |
| Definições de configuração (settings) | 6 |  |  |  |  |
| Fluxos de trabalho clássicos | 24 |  |  | 3 |  |
| Ações personalizadas | 9 |  |  |  |  |
| Fluxos de processo de negócio | 23 |  |  | 1 |  |
| Funções e plug-ins com pouco código (prévia) | 9 |  |  | 1 |  |
| Linha do tempo: configuração | 28 |  |  | 1 |  |
| Linha do tempo: uso | 22 |  |  | 2 |  |
| Calendário | 9 |  |  |  |  |
| Conexões, comentários de avaliação e estado da linha | 10 |  |  |  |  |
| Tabelas virtuais |  |  |  | 12 |  |
| Recursos de IA | 14 |  |  | 2 |  |
| Retenção e exclusão em massa | 12 |  |  | 1 |  |
| Traduções, mensagens, ícones e ajuda | 12 |  |  | 1 |  |
| Modelos de documento | 5 |  |  |  |  |
| Integração analítica |  |  |  | 1 |  |
| Atalhos de teclado | 22 |  |  |  |  |
| Configurações pessoais | 12 |  |  | 3 |  |
| Configurações do sistema | 12 |  | 1 | 3 |  |
<!--/totais-->

## Lacunas da pesquisa
- Lista completa de tipos de gráfico: a documentação aberta só dá exemplos; Funnel, Line e Tag não confirmados como opção de criação.
- Fluxo clássico em segundo plano: opções "sob demanda", escopo e início automático não têm página lida com a lista completa.
- Atalhos da grade nova: não foi achada página própria; constam só os da grade editável.
- Menus de contexto: não há página única; itens espalhados nas áreas de tabela, coluna e grade, só os citados nas páginas lidas.
- Lidas só em parte: pesquisa do Dataverse (parte final, operadores), hierarquia de segurança, linha do tempo, regras de máscara, modelos Word e Excel, tabelas virtuais, Synapse Link, resumo por IA, plug-ins, solution checker.
- Só visão geral lida: pipelines, Git, inteligência do Dataverse, MCP e business skills.
- Não abertas: modelo semântico, link com Microsoft Fabric, relatórios, configuração das abas de e-mail, marketing, vendas, serviço e metas do sistema, restauração de linhas excluídas.

<!--inventario-->
## Tabelas

Fontes: https://learn.microsoft.com/en-us/power-apps/maker/data-platform/types-of-entities · https://learn.microsoft.com/en-us/power-apps/maker/data-platform/create-edit-entities-portal · https://learn.microsoft.com/en-us/power-apps/maker/data-platform/create-edit-entities-solution-explorer · https://learn.microsoft.com/en-us/power-apps/maker/data-platform/update-forms-and-views
- [x] Listar tabelas: abas Recommended (só padrão), Custom (só personalizadas) e All (todas)
- [x] Filtrar lista de tabelas pelo cabeçalho: Filter by por propriedade (Type, Managed, Tags)
- [x] Tipo Standard: tabela comum; é o tipo indicado para a maioria dos casos
- [x] Tipo Activity: tabela de atividade com assunto, início, fim, vencimento e duração; coluna primária sempre Subject; dono só usuário/equipe
- 2ª fase Tipo Virtual: linhas lidas de fonte externa em tempo de execução (fonte de dados externa)
- 2ª fase Tipo Elastic: para volumes acima de dezenas de milhões de linhas (roda sobre Azure Cosmos DB)
- [x] Exibir atividade nos menus: opção Display in Activity menus ao criar tabela Activity; não muda depois de salvar
- [x] Atividades prontas: Appointment, Email, Fax, Letter, Phone Call, Recurring Appointment, Task
- 2ª fase Propriedade User or team: linha pertence a usuário ou equipe; imutável após criar (dono por usuário ou equipe)
- 2ª fase Propriedade Organization: acesso controlado no nível da organização; imutável após criar; não vale para Activity (acesso por organização)
- 2ª fase Propriedade Filtered: acesso liberado conforme o valor de uma coluna; imutável após criar (acesso por usuário)
- [x] Criar tabela: Start from blank no designer visual
- [x] Criar tabela: Set advanced properties (painel New table com todas as propriedades)
- [x] Criar tabela: importar arquivo Excel ou .CSV, por escolha ou arrastar e soltar; prévia das 20 primeiras linhas e carga completa após salvar
- [x] Criar tabela por arquivo: Edit column na prévia para trocar nome ou tipo de dados
- 2ª fase Criar tabela: importar lista do SharePoint (prévia), por URL, site recente ou nova conexão (SharePoint Online)
- 2ª fase Criar tabela por lista: Edit table properties e Row ownership antes de criar (SharePoint Online)
- [x] Criar tabela: Start with Copilot, por descrição em linguagem natural, com opções de quantidade, tamanho e relações
- 2ª fase Criar tabela: Create a virtual table por assistente (fonte externa)
- [x] Designer visual: arrastar tabelas na tela para reposicionar
- [x] Designer visual: zoom + e zoom −
- [x] Designer visual: Fit view ajusta tudo à área visível
- [x] Designer visual: Show map / Hide map (minimapa)
- [x] Designer visual: New table e Existing table (acrescenta uma ou mais tabelas existentes)
- [x] Designer visual: Hide data / View data abre e fecha o editor de linhas
- [x] Designer visual: Create relationships com Ctrl+clique em duas tabelas
- [x] Designer visual: criar relação arrastando a alça da tabela até outra
- [x] Designer visual: Remove apaga a tabela nova com seus dados; tabela existente só sai do designer — aqui tirar do desenho nunca apaga: excluir é outro comando, com confirmação
- [x] Designer visual: menu ... do cartão com Hide/View data, Row ownership, Properties e Remove
- [x] Designer visual: escolher colunas exibidas no cartão da tabela (mais/menos), exibindo ou ocultando a relação do lookup
- [x] Designer visual: editor de linhas para criar, editar e excluir linhas, criar colunas, trocar propriedade e propriedades
- [x] Designer visual, limites de colunas: não cria Rich text, Customer, Autonumber nem Formula — sem esse limite aqui
- [x] Designer visual, limites de relações: aceita nova↔nova 1:N e N:1 e existente→nova 1:N; não aceita N:N nem existente↔existente — sem esse limite aqui
- [x] Display name: nome no singular; editável depois
- [x] Plural display name: nome no plural; editável depois
- [x] Description: finalidade da tabela
- [x] Enable Attachments: anexa notas e arquivos às linhas; depois de ligado não desliga
- [x] Primary column, nome: padrão "Name"; nome interno `<prefixo>_name`
- [x] Primary column, tamanho máximo: padrão 100 (opção do explorador clássico)
- [x] Primary column, tranca: nome e descrição não mudam pelo painel depois de salvar
- [x] Schema name: gerado do nome com o prefixo do publicador; sem espaços; imutável após salvar
- [x] Choose a table image: ícone da tabela nas áreas de design; não aparece nos apps
- [x] Color: cor da tabela em apps orientados a modelo
- [x] Apply duplicate detection rules: permite criar regras de duplicidade para a tabela
- [x] Track changes: rastreia o que mudou desde a última sincronização
- [x] Provide custom help: liga e define a Help URL do botão de ajuda
- [x] Audit changes to its data: grava mudanças das linhas; requer auditoria do ambiente
- [x] Leverage quick create form if available: usa o formulário de criação rápida no botão Create
- 2ª fase Enable long term retention: permite políticas de retenção de longo prazo (armazenamento gerenciado na nuvem)
- [x] Creating a new activity: associa atividades às linhas; não desliga depois
- [x] Doing a mail merge: permite mala direta com a tabela
- 2ª fase Setting up OneNote integration: notas do OneNote nas linhas (OneNote e SharePoint)
- 2ª fase Setting up SharePoint document management: documentos da linha no SharePoint (SharePoint)
- [x] Can have connections: permite conexões informais entre linhas; não desliga depois
- 2ª fase Can have a contact email: permite enviar e-mail à linha; cria coluna de e-mail se faltar; não desliga depois (envio de e-mail)
- 2ª fase Have an access team: permite modelos de equipe de acesso (vários usuários)
- [x] Can be linked to feedback: comentários e notas por linha; não desliga depois
- [x] Appear in search results: inclui a tabela na pesquisa
- [x] Can be taken offline: deixa os dados disponíveis sem rede — aqui os dados já ficam no computador
- 2ª fase Can be added to a queue: permite uso em filas; não desliga depois (vários usuários)
- [ ] Business process flows: habilita fluxos de processo na tabela; não desliga depois (explorador clássico)
- [x] Areas that display this table: áreas do mapa do site que mostram a tabela (clássico; não vale para apps orientados a modelo)
- [x] Enable for mobile e Read-only in mobile: uso e somente leitura nos apps móveis (clássico)
- [x] Enable for phone express: uso no app de telefone (clássico)
- 2ª fase Offline capability for Dynamics 365 for Outlook e Reading pane: opções para o Outlook (clássico) (Outlook)
- [x] Primary Image: define a coluna de imagem que representa a linha; [None], Default Image ou coluna personalizada
- [x] Editar tabela: Properties na barra de comandos
- [x] Hub da tabela, Schema: atalhos para Columns, Relationships e Keys
- [x] Hub da tabela, Data experiences: atalhos para Forms, Views, Charts e Dashboards
- [x] Hub da tabela, Customizations: atalhos para Business rules e Commands
- [x] Hub da tabela, Table columns and data: ver e criar linhas; botão "+n more" escolhe colunas exibidas
- [x] Designer da tabela: Edit abre edição de linhas e colunas, propriedades e criação de app orientado a modelo
- [x] Update forms and views, Add these columns: colunas visíveis na prévia; padrão são as recém-criadas ou acrescentadas
- [x] Update forms and views, To these forms: principais, criação rápida e exibição rápida; padrão todos os principais; não duplica coluna
- [x] Update forms and views, And to these views: públicas, localização avançada, associada, localização rápida e pesquisa; padrão todas menos pesquisa; não duplica coluna
- [ ] Editar tabela dentro do designer de app: Data > ... > Edit table, com Update and close
- [x] Excluir tabela personalizada: apaga os dados e as linhas filhas de relação parental; não vale para tabela de solução gerenciada
- [x] Bloqueio de exclusão por dependência: mostra erro; dependências são vistas pelo explorador

## Tabelas elásticas

Fonte: https://learn.microsoft.com/en-us/power-apps/maker/data-platform/create-edit-elastic-tables
- [x] Criar tabela elástica: New table > Set advanced properties > Type = Elastic
- [x] Time to live: coluna criada automaticamente; valor em segundos contado da última modificação; a linha some ao expirar
- [x] Esquema flexível: colunas JSON guardam estruturas variáveis
- 2ª fase Escala automática por carga e volume (Azure)
- [x] Relações aceitas: 1:N; N:1 quando a tabela N é padrão
- [x] Recursos aceitos: propriedade de linha (usuário ou organização), rastreio de mudanças, auditoria, offline móvel, pesquisa, exclusão em massa, coluna de arquivo, segurança de coluna
- [x] Restrição de transação: sem transação entre vários registros
- [x] Restrição de filtro: não filtra por colunas de tabelas relacionadas em exibições nem consultas
- [x] Recursos não aceitos: regras de negócio, gráficos, fluxos de processo, N:N com tabela padrão, chave alternativa, duplicidade, calculada e cumulativa, comparação de colunas, compartilhamento de tabela, índice composto, cascata, ordenar por lookup, conexões, equipes de acesso, filas, anexos, importar/exportar
- [x] Consultas agregadas não aceitas: distinct com outra ordenação, distinct paginado ou com várias ordens, ordenar com agrupar, agrupar em junção externa, distinct em tabela de usuário — sem esse limite aqui
- [x] Tipos de coluna não aceitos: Currency, Formula, Whole number com formato (duração, idioma, fuso) e Customer

## Colunas: criação e propriedades

Fontes: https://learn.microsoft.com/en-us/power-apps/maker/data-platform/create-edit-field-portal · https://learn.microsoft.com/en-us/power-apps/maker/data-platform/create-edit-field-solution-explorer · https://learn.microsoft.com/en-us/power-apps/maker/data-platform/fields-overview · https://learn.microsoft.com/en-us/power-apps/maker/data-platform/set-managed-properties-for-field · https://learn.microsoft.com/en-us/power-apps/maker/data-platform/delete-fields
- [x] Criar coluna pela área Columns da tabela: New column abre o painel de propriedades
- [x] Criar coluna pelo designer de formulário ou de exibição
- [x] Listar colunas: filtros All, Custom e Customizable (clássico)
- [x] Display Name: rótulo; editável depois
- [x] Name: nome único com prefixo do publicador; imutável após criar
- [x] Data type: imutável após salvar, exceto texto ↔ numeração automática
- [x] Format: opções conforme o tipo de dados
- [x] Behavior: Simple, Calculated ou Rollup
- [x] Required = Optional: salva sem valor
- [x] Required = Business Recommended: salva sem valor; mostra símbolo azul ao lado
- [x] Required = Business Required: bloqueia salvar sem valor; não bloqueia se a coluna só está em guia ou seção oculta
- [x] SystemRequired: nível fixo do sistema; o criador não define
- [x] Searchable: aparece na localização avançada e na criação de exibições; ligado por padrão
- [x] Searchable indisponível: fórmula, imagem e PartyList; em Customer fica sempre ligado
- [x] Sortable: ordenação em painéis interativos; desligado por padrão
- [x] Sortable indisponível: Choices, Customer, File, Formula, Image e PartyList
- [x] Description: vira dica ao passar o mouse no rótulo
- 2ª fase Allow form fill assistance (prévia): sugestões de IA na coluna; dá para desligar em dados sensíveis (IA em nuvem)
- [x] Maximum length: limite de caracteres abaixo do máximo do tipo; reduzir não corta dados existentes
- [ ] IME mode: Active (padrão), Auto, Disabled ou Inactive; só cliente web antigo
- 2ª fase Enable column security: restringe a coluna além da tabela (proteção por usuário)
- [x] Enable auditing: inclui a coluna na auditoria
- [x] Appears in dashboard's global filter: vira filtro global em painel interativo
- [x] Minimum value e Maximum value: faixa aceita em colunas numéricas
- [x] Decimal places: casas decimais em ponto flutuante e decimal
- [x] Propriedade gerenciada Allow customizations: chave geral; se falsa, as outras não valem
- [x] Propriedades gerenciadas da coluna: Display name can be modified, Can change requirement level, Can change additional properties
- [x] Excluir coluna personalizada: perde os dados; não vale para solução gerenciada; coluna em uso precisa ser removida dos componentes antes
- [x] Show Dependencies: lista componentes que usam a coluna
- [x] Excluir lookup: remove também a relação 1:N

## Tipos de coluna

Fontes: https://learn.microsoft.com/en-us/power-apps/maker/data-platform/types-of-fields · https://learn.microsoft.com/en-us/power-apps/maker/data-platform/create-edit-field-portal · https://learn.microsoft.com/en-us/power-apps/maker/data-platform/create-edit-field-solution-explorer
- [x] Text: uma linha; padrão 100, máximo 4.000 caracteres
- [x] Text Area: várias linhas; padrão 100, máximo 4.000; número de linhas exibidas configurável
- [x] Multiline Text: padrão 150, máximo 1.048.576 caracteres; número de linhas exibidas configurável
- [x] Email: texto validado como e-mail e exibido como link mailto
- [x] URL: texto validado como URL e exibido como link
- [x] Phone: texto validado como telefone e exibido como link de chamada
- 2ª fase Ticker Symbol: texto com link para a cotação (serviço de cotação)
- [x] Autonumber: texto gerado ao criar a linha (ver área própria)
- [x] Whole Number, sem formato: −2.147.483.648 a 2.147.483.647
- [x] Whole Number, Duration: lista de intervalos ou texto "x minutes", "x hours", "x days"; aceita decimal em horas e dias; arredonda ao minuto
- [x] Whole Number, Timezone: lista de fusos horários
- [x] Whole Number, Language code: lista de idiomas do ambiente; grava o LCID
- [x] Big (BigInt): até 9.223.372.036.854.775.807; não aparece em apps de tela nem orientados a modelo
- [x] Decimal Number: até 10 casas; faixa de ±100.000.000.000; valor exato
- [x] Floating Point Number: até 5 casas; faixa de ±100.000.000.000; valor aproximado
- [x] Currency: faixa de ±922.337.203.685.477
- [x] Currency, precisão por Pricing Decimal Precision: valor único da organização
- [x] Currency, precisão por Currency Precision: usa a da moeda da linha
- [x] Currency, precisão específica: de 0 a 4 casas
- [~] Currency, colunas automáticas: a primeira cria o lookup Currency e Exchange Rate; cada uma cria também `<nome>_Base`, só leitura — falta: cria moeda, taxa e valor na base; a moeda é uma escolha do cadastro, não uma pesquisa
- [x] Moedas ativas da organização: cadastro com taxa de câmbio frente à moeda base
- [x] Moeda padrão do usuário: opção pessoal
- [x] Precisão numérica no app: até 15 dígitos exatos
- [x] Date and Time: a partir de 01/01/1753 00:00
- [x] Date Only: data sem hora visível
- [x] Choice: uma opção da lista
- [x] Choices: várias opções; não funciona em fluxos de trabalho, processos, ações, regras de negócio, gráficos, cumulativas nem calculadas
- [x] Yes/No: rótulos configuráveis; padrão Yes e No; no formulário vira opção, caixa ou lista
- [x] Lookup simples: aponta para uma linha de uma tabela
- [x] Customer: lookup para conta ou contato
- 2ª fase Owner: usuário ou equipe dona da linha (dono por usuário ou equipe)
- [x] PartyList: várias linhas de várias tabelas, como Para e Cc; só o sistema cria
- [x] Regarding: uma linha entre várias tabelas, nas atividades
- [x] Lookup de várias tabelas (polimórfico): não se cria no portal, só por código
- 2ª fase Lookup, nome exibido: mostra a coluna primária da linha alvo mesmo a quem não pode ler a linha (permissão por linha e usuário)
- [x] Status: Active e Inactive nas tabelas personalizadas; não aceita novas opções
- [x] Status Reason: opções editáveis, cada uma ligada a um Status
- [x] Unique Identifier: GUID de cada linha, criado pelo sistema
- [x] Time Stamp: número de versão da linha, usado pelo sistema
- [x] File: tamanho máximo padrão 32 MB; até 131.072 KB no designer; tamanho imutável após salvar; não funciona em processos, regras, gráficos, cumulativas nem calculadas
- [x] File no formulário: enviar ou excluir vale na hora, sem esperar salvar; obrigatoriedade não é validada
- [x] Image: jpg, jpeg, gif, bmp ou png, menor que 30 MB; convertida para jpg; GIF animado guarda só o 1º quadro
- [x] Image, Maximum image size: padrão 10.240 KB, mínimo 1 KB, máximo 30.720 KB
- [x] Image, miniatura: recorte quadrado até 144×144 px
- [x] Image, Primary Image: uma por tabela; mostrada no cabeçalho do formulário
- [x] Image no formulário: Choose file, Open (tamanho real em nova guia) e Delete
- [x] Formula: valor por Power Fx (ver área própria)
- 2ª fase Prompt: resultado de IA guardado na coluna (ver área de IA) (IA em nuvem)

## Data e hora: comportamento e formato

Fonte: https://learn.microsoft.com/en-us/power-apps/maker/data-platform/behavior-format-date-time-field
- [x] Behavior User local: grava em UTC e mostra no fuso do usuário; padrão de Date and time
- [x] Behavior Time zone independent: sem conversão; padrão de Date only
- [x] Behavior Date only: não guarda hora
- [x] Format Date and time: mostra data e hora
- [x] Format Date only: mostra só a data; a hora continua gravada, salvo no Behavior Date only
- [x] Trocar User local para outro comportamento: uma única vez; afeta só valores novos ou alterados
- [x] Fuso do usuário: vem das opções pessoais, não do sistema operacional
- [x] Hora omitida na digitação: assume 00:00
- [x] Horário inexistente na virada do horário de verão: ajusta, volta ao anterior, mostra erro ou esconde no seletor
- [x] Bloquear a troca em solução gerenciada: CanChangeDateTimeBehavior = False
- [x] Operadores inválidos no Date only: Older Than X Minutes, Older Than X Hours, Last X Hours, Next X Hours

## Numeração automática

Fontes: https://learn.microsoft.com/en-us/power-apps/maker/data-platform/autonumber-fields · https://learn.microsoft.com/en-us/power-apps/developer/data-platform/create-auto-number-attributes
- [x] String prefixed number: prefixo fixo opcional e número crescente, como Contoso-1000
- [x] Date prefixed number: data UTC formatada e número; vários formatos de data à escolha
- [x] Custom: junta texto fixo, sequência, data e texto aleatório
- [x] Marcador {SEQNUM:n}: sequência com no mínimo n dígitos, completada com zeros; passa de n sem erro; n mínimo 1
- [x] Marcador {RANDSTRING:n}: alfanumérico aleatório de 1 a 6 caracteres; 7 ou mais dá erro ao salvar a linha
- [x] Marcador {DATETIMEUTC:formato}: data UTC em formato .NET, como yyyyMMddhhmmss
- [x] Vários marcadores aleatórios e de data no mesmo formato
- [x] Seed value: início da sequência; padrão 1000; não vai junto na solução
- [x] Converter texto existente em numeração automática, e desligar de volta, a qualquer momento
- [x] Buracos na sequência: linha iniciada e cancelada perde o número
- [x] Edição do formato de uma coluna já criada
- [x] Controle no formulário: precisa ser desabilitado à parte; o valor aparece depois de salvar

## Colunas de fórmula (Power Fx)

Fontes: https://learn.microsoft.com/en-us/power-apps/maker/data-platform/formula-columns · https://learn.microsoft.com/en-us/power-platform/power-fx/formula-reference-formula-columns
- [x] Criar coluna de fórmula: tipo fx Formula com editor e Intellisense, que sugere e corrige
- [x] Tipo resultante deduzido da fórmula: fórmula editável desde que não mude o tipo
- [x] Get formula suggestions (prévia): fórmula a partir de linguagem natural, só com uma tabela
- [x] Operadores: + - * / % in exactin &
- [x] Tipos de retorno: texto, decimal, inteiro, flutuante, Sim/Não, escolha e data/hora; moeda não é produzida
- [x] Precisão decimal: 0 a 10; padrão 2
- [x] Funções lógicas: And, Or, Not, If, IfError, Switch, IsBlank, IsError, Blank, Error
- [x] Funções numéricas: Abs, Average, Decimal, Exp, Float, Int, Ln, Max, Min, Mod, Power, Round, RoundDown, RoundUp, Sqrt, Sum, Trunc, Value
- [x] Funções de texto: Char, Concatenate, EndsWith, Left, Len, Lower, Mid, Replace, Right, StartsWith, Substitute, Text, Trim, TrimEnds, Upper
- [x] Funções de data: DateAdd, DateDiff, Day, Hour, ISOWeekNum, IsUTCToday, Minute, Month, Now, Second, UTCNow, UTCToday, Weekday, WeekNum, Year
- [x] WeekNum e Weekday: não aceitam o argumento de início da semana
- [x] Text e Value: só números inteiros; Text de número exige formato; sem "." e "," de localidade
- [x] Número em função de texto: exige Text(número, formato); não há conversão automática
- [x] Moeda na fórmula: só por Decimal(coluna); não usa moeda de tabela relacionada nem colunas _Base
- [x] DateDiff: User local só combina com User local; independente de fuso combina com independente ou só data
- [x] Nulo numérico vale 0 nas contas intermediárias
- [x] Limite de expressão: 1.000 caracteres
- [x] Limite de profundidade: 10 fórmulas encadeadas
- [x] Referência a outras fórmulas: permitida; a si mesma ou em ciclo, não
- [x] Faixa de cálculo: ±100.000.000.000; sem valor mínimo e máximo configuráveis
- [x] Colunas não aceitas na fórmula: inteiro com formato idioma, duração ou fuso; texto com formato e-mail, área de texto, cotação ou URL
- [x] Ordenação desligada: fórmula com coluna relacionada, coluna lógica, outra fórmula ou calculada, ou UTCNow()
- [x] Uso em cumulativa: só fórmula simples da mesma linha e sem função de tempo
- [x] Sem gatilho: fórmula não dispara fluxo, plug-in nem regra de duplicidade; não mostra valor offline no celular

## Colunas calculadas

Fonte: https://learn.microsoft.com/en-us/power-apps/maker/data-platform/define-calculated-fields
- [x] Criar coluna calculada: Behavior = Calculated, com editor de CONDITION e ACTION
- [x] Tipos aceitos: Text, Choice, Yes/No, Whole Number, Decimal, Currency, Date Time
- [x] Condição: tabela atual ou relacionada, coluna, operador, tipo e valor
- [x] Várias condições: todas com AND ou todas com OR; trocar uma troca todas
- [x] Ação: fórmula com Intellisense
- [x] Coluna da tabela pai: `<Lookup>.<Coluna>`; não vale para lookup de várias tabelas, como Customer
- [x] ADDHOURS, ADDDAYS, ADDWEEKS, ADDMONTHS, ADDYEARS (inteiro, data): somam tempo à data
- [x] SUBTRACTHOURS, SUBTRACTDAYS, SUBTRACTWEEKS, SUBTRACTMONTHS, SUBTRACTYEARS (inteiro, data): tiram tempo da data
- [x] DIFFINMINUTES, DIFFINHOURS, DIFFINDAYS, DIFFINWEEKS, DIFFINMONTHS, DIFFINYEARS (data, data): diferença inteira; exigem mesmo comportamento de data
- [x] CONCAT(texto, ...): junta textos; aspas internas com \"
- [x] TRIMLEFT(texto, n) e TRIMRIGHT(texto, n): tiram n caracteres do começo ou do fim
- [x] Now(): data atual; coluna com ela não ordena
- [x] Data literal: não aceita; só comparação com outras colunas de data
- [x] Limite de consulta: 50 calculadas únicas por exibição, gráfico ou visualização
- [x] Limite de encadeamento: 5; sem ciclos; no máximo duas tabelas
- [x] Moeda relacionada: conta feita sobre o valor base e a taxa da linha
- 2ª fase Coluna protegida na conta: o editor avisa e sugere proteger a calculada (proteção por usuário)
- [x] Coluna simples não vira calculada; calculada não dispara fluxo, plug-in nem duplicidade

## Colunas cumulativas (rollup)

Fonte: https://learn.microsoft.com/en-us/power-apps/maker/data-platform/define-rollup-fields
- [x] Criar cumulativa: Behavior = Rollup; editor com Source table, Related table e Aggregation
- [x] Funções: SUM, COUNT, MIN, MAX, AVG
- [x] Tipos aceitos: moeda, data/hora, só data, decimal, duração, idioma, fuso e inteiro
- [x] Filtros na origem e na relacionada: várias condições
- [x] Agregar pela hierarquia: linhas filhas, com ou sem tabela relacionada
- [x] Agregar atividades: todas as atividades ligadas, inclusive por Activity Party com filtro de tipo de participação
- [x] Coluna auxiliar `<nome>_date`: hora do último cálculo
- [x] Coluna auxiliar `<nome>_state`: 0 NotCalculated, 1 Calculated, 2 OverflowError, 3 OtherError, 4 RetryLimitExceeded, 5 HierarchicalRecursionLimitReached, 6 LoopDetected, 7 CurrencyMissing
- [x] Recalculate no formulário: ícone de calculadora mostra valor e hora; até 50.000 linhas e 10 níveis de hierarquia
- [x] Tarefa Mass Calculate Rollup Field: recalcula tudo 12 h após criar ou alterar; ações Resume, Postpone, Pause — aqui o valor é calculado a cada leitura, sem tarefa
- [x] Tarefa Calculate Rollup Field: cálculo incremental por tabela, mínimo de 1 hora; ações Modify Recurrence, Resume, Postpone, Pause — aqui o valor é calculado a cada leitura, sem tarefa
- [x] Limites: 200 cumulativas por ambiente e 50 por tabela (MaxRollupFieldsPerOrg e MaxRollupFieldsPerEntity)
- [x] Arredondamento: valores são ajustados à precisão da cumulativa antes de agregar
- [x] Restrições: não agrega outra cumulativa nem N:N; não dispara fluxo; só relação 1:N direta

## Status e transições

Fonte: https://learn.microsoft.com/en-us/power-apps/maker/data-platform/define-status-reason-transitions
- [x] Acrescentar razões de status por Status: cada Status precisa de ao menos uma
- [x] Edit Status Reason Transitions: define para quais razões cada uma pode ir (tabela Case e personalizadas; explorador clássico)
- [x] Enable Status Reason Transitions: liga ou desliga; desligar guarda as transições definidas
- [x] Regra de validade: cada razão de status ativo precisa de caminho até um status inativo

## Escolhas (choices)

Fontes: https://learn.microsoft.com/en-us/power-apps/maker/data-platform/custom-picklists · https://learn.microsoft.com/en-us/power-apps/maker/data-platform/create-edit-global-option-sets · https://learn.microsoft.com/en-us/power-apps/maker/data-platform/create-edit-field-solution-explorer
- [x] Escolha global: criada na solução por New > Choice e reutilizada em várias colunas
- [x] Escolha local: opções só daquela coluna
- [x] Sync with global choice: Yes usa a global escolhida; No cria opções próprias
- [x] New choice e Edit choice: criar ou editar a global a partir da coluna
- [x] Selecting multiple choices is allowed: vira seleção múltipla
- [x] Default choice: opção inicial
- [x] Label da opção: texto exibido
- [x] Value da opção: número único gerado com prefixo do publicador; editável
- [x] Cor da opção: usada em gráficos
- [x] Descrição da opção: não aparece ao usuário
- [x] External value da opção: mapeia valor de fonte externa em tabela virtual
- [x] Hidden: esconde a opção em apps orientados a modelo de visual moderno; não vale para seleção múltipla
- [x] Name, External type name e Description da escolha global
- [x] Reordenar opções: subir e descer
- [x] Remover opção: linhas que a usam ficam com valor inválido

## Relações

Fontes: https://learn.microsoft.com/en-us/power-apps/maker/data-platform/create-edit-entity-relationships · https://learn.microsoft.com/en-us/power-apps/maker/data-platform/create-edit-1n-relationships-portal · https://learn.microsoft.com/en-us/power-apps/maker/data-platform/create-edit-1n-relationships-solution-explorer · https://learn.microsoft.com/en-us/power-apps/maker/data-platform/create-edit-nn-relationships-portal · https://learn.microsoft.com/en-us/power-apps/maker/data-platform/create-edit-nn-relationships-solution-explorer · https://learn.microsoft.com/en-us/power-apps/maker/data-platform/set-managed-properties-relationships
- [x] Listar relações da tabela: área Relationships
- [x] One-to-many (1:N): cria lookup na tabela relacionada
- [x] Many-to-one (N:1): a mesma relação vista pela tabela filha; cria lookup na atual
- [x] Many-to-many (N:N): cria tabela de interseção
- [x] Criar relação ao adicionar coluna Lookup
- [x] Lookup column display name, name, description e requirement (Optional, Business Recommended, Business Required)
- [x] Relationship name: único; em N:N também Relationship table name
- [x] Searchable da relação: some da localização avançada se desligado
- [x] Várias relações entre o mesmo par de tabelas
- [x] Editar relação no portal: só nome de exibição e descrição do lookup
- [x] Display option: Do not Display, Use Custom Label ou Use Plural Name
- [x] Custom label: rótulo da lista relacionada
- [x] Display area: Details, Marketing, Sales ou Service
- [x] Display order: a partir de 10.000; menor aparece antes
- 2ª fase Cascade All: age em todas as linhas relacionadas (dono e compartilhamento por usuário)
- 2ª fase Cascade Active: age só nas ativas (dono e compartilhamento por usuário)
- 2ª fase Cascade User-owned: age nas do mesmo dono da principal (dono e compartilhamento por usuário)
- 2ª fase Cascade None: não faz nada (dono e compartilhamento por usuário)
- [x] Remove Link: limpa o lookup das relacionadas
- [x] Restrict: impede excluir a principal enquanto houver relacionadas
- 2ª fase Ação Assign: Cascade All, Active, User-owned ou None (vários usuários)
- 2ª fase Ação Reparent: Cascade All, Active, User-owned ou None (dono por usuário)
- 2ª fase Ação Share: Cascade All, Active, User-owned ou None (vários usuários)
- 2ª fase Ação Unshare: Cascade All, Active, User-owned ou None (vários usuários)
- [x] Ação Delete: Cascade All, Remove Link ou Restrict
- [x] Ação Merge: Cascade All ou None
- 2ª fase Ação Rollup View: Cascade All, Active, User-owned ou None (dono por usuário)
- [x] Relação parental: qualquer uma com cascata em Assign, Delete, Reparent, Share ou Unshare; em geral uma por par de tabelas
- [x] Limite: tabela personalizada não pode ser principal em cascata sobre tabela de sistema — aqui vale também para as tabelas prontas
- [x] Limite: a filha só pode ter uma relação com cascata (sem dois pais)
- 2ª fase Limpeza de acesso herdado: tarefa revoga permissões ao trocar Reparent ou Share para None (vários usuários)
- [x] Excluir relação 1:N: apaga o lookup; bloqueada por dependências
- [x] Excluir relação N:N: apaga a tabela de interseção e os vínculos
- [x] Propriedade gerenciada da relação: só Allow customizations

## Mapeamento de colunas e hierarquia

Fontes: https://learn.microsoft.com/en-us/power-apps/maker/data-platform/map-entity-fields · https://learn.microsoft.com/en-us/power-apps/maker/data-platform/define-query-hierarchical-data
- [x] Mapear colunas da relação 1:N: preenche a linha filha nova com valores da principal, editáveis antes de salvar
- [x] Filtrar relações mapeáveis: lista Type = Mappable (clássico)
- [x] New mapping: escolhe uma coluna de origem e uma de destino; precisa publicar
- [x] Generate Mappings: cria por nomes e tipos parecidos e substitui os existentes
- [x] Regras do mapeamento: mesmo tipo e formato; destino com tamanho igual ou maior; um mapeamento por destino; origem visível no formulário
- [x] Marcar relação hierárquica: opção Hierarchical em relação da tabela com ela mesma; uma por tabela
- [x] Consultar hierarquia: operadores Under e Not Under na localização avançada e nos fluxos

## Chaves alternativas

Fontes: https://learn.microsoft.com/en-us/power-apps/maker/data-platform/define-alternate-keys-portal · https://learn.microsoft.com/en-us/power-apps/maker/data-platform/define-alternate-keys-reference-records
- [x] Listar chaves: área Keys da tabela
- [x] New key: Display name, Name e colunas escolhidas
- [x] Tipos aceitos: Decimal, inteiro, texto de uma linha, data/hora, lookup e choice; não aceita coluna com segurança
- [x] Unicidade: impede linha com a mesma combinação; nulo não é validado
- [x] Limites: 10 chaves por tabela, 16 colunas e 900 bytes por chave
- [x] Estados da chave: Pending, In Progress, Active, Failed; só vale quando Active
- [x] Caracteres que travam atualização pela chave: / # < > * % & : \ ? +
- [x] Excluir chave: remover da solução ou do ambiente

## Exibições (views)

Fontes: https://learn.microsoft.com/en-us/power-apps/maker/model-driven-apps/create-edit-views · https://learn.microsoft.com/en-us/power-apps/maker/model-driven-apps/create-or-edit-model-driven-app-view · https://learn.microsoft.com/en-us/power-apps/maker/model-driven-apps/choose-and-configure-columns · https://learn.microsoft.com/en-us/power-apps/maker/model-driven-apps/configure-sorting · https://learn.microsoft.com/en-us/power-apps/maker/model-driven-apps/create-edit-view-filters · https://learn.microsoft.com/en-us/power-apps/maker/model-driven-apps/specify-default-views · https://learn.microsoft.com/en-us/power-apps/maker/model-driven-apps/remove-views · https://learn.microsoft.com/en-us/power-apps/maker/model-driven-apps/manage-view-access · https://learn.microsoft.com/en-us/power-apps/maker/model-driven-apps/managed-properties-views
- [x] Exibição pública: uso geral, no seletor, em subgrades e painéis
- [x] Exibição Quick Find: resultado da busca rápida e define as colunas pesquisadas
- [x] Exibição Advanced Find: resultado da localização avançada e colunas padrão de exibições novas
- [x] Exibição Associated: lista padrão de linhas relacionadas
- [x] Exibição Lookup: lista ao escolher linha em lookup; mostra só as 3 primeiras colunas
- [x] Exibição pessoal: do usuário; visível só a ele até compartilhar
- [x] Exibições criadas com a tabela: Active, Inactive, Quick Find Active, Advanced Find, Associated e Lookup
- [x] New view: nome, descrição e sugestão opcional de colunas por IA
- [x] + View column ou arrastar do painel Table columns
- [x] Painel de colunas: filtros Default, Standard e Custom
- [x] Aba Related: colunas de tabelas relacionadas
- [x] Remove column: pelo menu do cabeçalho
- [x] Largura da coluna: arrastar a divisa
- [x] Mover coluna: arrastar ou Move Right / Move Left
- [x] Ordenar pelo cabeçalho: A-Z, Z-A, crescente ou decrescente
- [x] Ordenar por várias colunas: Shift ao escolher a ordem ou Then sort by no painel
- [x] Remover ordenação ou filtro: X no painel de propriedades
- [x] Filter by no cabeçalho: filtro direto na coluna
- [x] Edit filters: construtor de expressões
- [x] Add row: condição com coluna, operador e valor
- [x] Add group: grupo com And (padrão) ou Or
- [x] Collapse: mostra o grupo como expressão
- [x] Add related table: condição em tabela N:1, 1:N ou N:N; o vínculo aceita só Contains data
- [x] Make group e Ungroup: agrupar e desagrupar condições marcadas
- [x] Save e Save and publish: rascunho ou disponível no app
- [x] Set as default view: exibição pública padrão da tabela
- [x] Turn off / Turn on: esconde ou volta exibição pública; a padrão não pode ser desligada
- [x] Excluir exibição pública personalizada: Delete from this environment ou Remove from this solution; as de sistema não são excluídas
- [x] Colunas de busca (find columns) e indicador de presença: só no designer clássico
- 2ª fase Acesso por função: exibição de sistema visível só a funções escolhidas; exige EnableRoleBasedSystemViews (vários usuários)
- [x] Propriedade gerenciada Customizable: por exibição ou para todas da tabela

## Operadores de filtro e FetchXML

Fontes: https://learn.microsoft.com/en-us/power-apps/developer/data-platform/fetchxml/reference/operators · https://learn.microsoft.com/en-us/power-apps/developer/data-platform/fetchxml/reference/fetch · https://learn.microsoft.com/en-us/power-apps/developer/data-platform/fetchxml/reference/link-entity · https://learn.microsoft.com/en-us/power-apps/developer/data-platform/fetchxml/reference/attribute · https://learn.microsoft.com/en-us/power-apps/developer/data-platform/fetchxml/reference/condition
- [x] Igualdade: eq, ne (neq obsoleto)
- [x] Comparação: gt, ge, lt, le para número, data e texto
- [x] Faixa: between, not-between para número e data
- [x] Lista: in, not-in
- [x] Vazio: null, not-null em todos os tipos
- [x] Texto por padrão: like, not-like
- [x] Texto por início: begins-with, not-begin-with
- [x] Texto por fim: ends-with, not-end-with
- [x] Escolha múltipla: contain-values, not-contain-values
- [x] Usuário: eq-userid, ne-userid, eq-userlanguage
- 2ª fase Dono: eq-userteams, eq-useroruserteams (vários usuários)
- 2ª fase Hierarquia de gestão: eq-useroruserhierarchy, eq-useroruserhierarchyandteams (vários usuários)
- 2ª fase Unidade de negócio: eq-businessid, ne-businessid (vários usuários)
- [x] Hierarquia de linhas: above, under, not-under, eq-or-above, eq-or-under
- [x] Dia: today, yesterday, tomorrow
- [x] Data exata: on, on-or-before, on-or-after
- [x] Período atual: this-week, this-month, this-year, this-fiscal-period, this-fiscal-year
- [x] Período anterior: last-seven-days, last-week, last-month, last-year, last-fiscal-period, last-fiscal-year
- [x] Período seguinte: next-seven-days, next-week, next-month, next-year, next-fiscal-period, next-fiscal-year
- [x] Últimos X: last-x-hours, days, weeks, months, years, fiscal-periods, fiscal-years
- [x] Próximos X: next-x-hours, days, weeks, months, years, fiscal-periods, fiscal-years
- [x] Mais antigo que X: olderthan-x-minutes, hours, days, weeks, months, years
- [x] Fiscal específico: in-fiscal-year, in-fiscal-period, in-fiscal-period-and-year, in-or-before-fiscal-period-and-year, in-or-after-fiscal-period-and-year
- [x] Semana: de domingo a sábado em last-week
- [x] Comparar com outra coluna da mesma tabela: valueof em condition
- [x] Filtrar tabela ligada após junção externa: entityname em condition
- [x] fetch top: até 5.000 linhas; não combina com page, count nem returntotalrecordcount
- [x] fetch count, page e paging-cookie: paginação
- [x] fetch returntotalrecordcount: total de linhas
- [x] fetch distinct: sem linhas repetidas
- [x] fetch aggregate: agregação, limite padrão de 50.000 registros; aggregatelimit reduz
- [x] fetch useraworderby: ordena escolha pelo número em vez do rótulo
- 2ª fase fetch datasource="retained": só linhas em retenção longa (armazenamento gerenciado)
- [x] fetch latematerialize e options: ajustes de desempenho do servidor
- [x] Agregações: avg, count, countcolumn, max, min, sum
- [x] countcolumn com distinct: conta valores únicos
- [x] groupby: agrupa por coluna
- [x] dategrouping: day, week, month, quarter, year, fiscal-period, fiscal-year
- [x] usertimezone: agrupa datas no fuso do usuário (padrão) ou em UTC
- [x] rowaggregate="CountChildren": conta filhas na hierarquia
- [x] link-entity: name, from, to, alias, link-type (padrão inner) e intersect; vale para N:1, 1:N e N:N

## Grade no app: exibições do usuário

Fontes: https://learn.microsoft.com/en-us/power-apps/user/grid-filters · https://learn.microsoft.com/en-us/power-apps/user/grid-filters-advanced
- [x] Seletor de exibições: My Views e System Views com busca; selo Default na padrão
- [x] Edit columns: adicionar (com busca, Standard, Custom, All e Related), remover, mover ou arrastar
- [x] Edit filters: editar, excluir, Add row, Add group, Add related entity, Make group, Ungroup, Apply
- [x] Advanced lookup ao escolher valor de condição de lookup
- [x] Reset to default: desfaz mudanças de colunas ou filtros
- [x] Filter by keyword: filtra a exibição atual pelo começo do texto
- [x] Quick find: busca na exibição de localização rápida da tabela
- [x] Busca iniciada por *: aviso de lentidão; pode ser bloqueada
- [x] Contador de linhas da exibição
- [x] Contador de registros da página, como 21-40 de 100
- [x] Navegação por páginas
- [x] Barra de letras (jump bar): filtra pela primeira letra da coluna ordenada
- [x] Ordenar no cabeçalho; Shift soma colunas
- [x] Filtrar no cabeçalho por vários valores
- [x] Filtrar lookup por lista com sugestões; até 100 resultados
- [x] Filtrar data: em ou após, próximo ano fiscal, semana passada e outros
- [x] Filtrar atividades por tipo
- [x] Group by: uma coluna por vez; datas por dia, semana, mês, trimestre ou ano; não vale para lookup; não salva na exibição
- [x] Ungroup: desfaz agrupamento
- [x] Totals: soma, máximo, mínimo ou média no rodapé e por grupo; não salva na exibição
- [x] Show as: troca entre controles configurados (como calendário) e lembra a escolha
- [x] Ajustar largura mínima da coluna por arraste
- [x] Asterisco no nome: exibição alterada e não salva
- [x] Save as new view: nome e descrição
- [x] Save changes to current view: exige permissão de escrita
- [x] Set current view as my default e Reset default view
- [x] Manage and share views, ordem: pessoais antes, sistema antes ou A a Z
- [x] Manage and share views, Hide / Show: esconde só para o usuário; a padrão não pode ser escondida
- [x] Manage and share views, Edit info: nome e descrição
- 2ª fase Manage and share views, Share: compartilha exibição pessoal (vários usuários)
- 2ª fase Manage and share views, Assign: passa a outro dono (vários usuários)
- [x] Manage and share views, Delete e Activate / Deactivate
- [x] Download Fetch XML da exibição: exige privilégio próprio

## Controle de grade do Power Apps

Fontes: https://learn.microsoft.com/en-us/power-apps/maker/model-driven-apps/the-power-apps-grid-control · https://learn.microsoft.com/en-us/power-apps/maker/model-driven-apps/power-apps-grid-control · https://learn.microsoft.com/en-us/power-apps/maker/model-driven-apps/specify-properties-for-unified-interface-apps
- [x] Aplicar controle a uma subgrade ou a todas as exibições da tabela, por Web, Phone e Tablet
- [x] Rolagem infinita: seleciona até 1.000 linhas
- [x] Enable editing: edição na célula; padrão No
- [x] Enable filtering: padrão Yes
- [x] Enable sorting: padrão Yes
- [x] Enable grouping: padrão No; não funciona com paginação
- [x] Enable aggregation: soma, mínimo, máximo e média; padrão No
- [x] Allow column reordering: arrastar ou Move left / right; padrão No
- [x] Enable multiselect: várias linhas; padrão Yes
- [x] Allow range selection: selecionar faixa e copiar para o Excel; padrão Yes
- [x] Enable jump bar: padrão No
- [x] Enable pagination: botões de página no lugar da rolagem; padrão No
- [x] Enable OptionSet colors: cor de fundo da opção; padrão No
- [x] Show row status icons: inválida, salvando, pendente; padrão Yes
- [x] Show data type icons: ícone do tipo no cabeçalho; padrão No
- [x] Navigation types allowed: All (padrão), Primary only ou None
- [x] Reflow behavior: Reflow (padrão), Grid only ou List only
- [x] Show avatar no modo lista: padrão Yes
- [x] Number of columns for list view: padrão 3, máximo 10
- [x] Enable banded rows for list view: faixas de cor; padrão No
- [x] Show column labels for list view: padrão No
- [x] Child items e Child items parent ID: grade aninhada com tabela, exibição e coluna de vínculo
- [x] Disable editing in child items grid: padrão No
- [x] Customizer control: liga um componente de código para mudar células
- [x] Use first column for lookup edits: padrão No
- [x] Card Form: formulário de cartão para o modo lista
- [x] Limites do modo lista: sem ordenar, selecionar tudo nem barra de letras

## Visualização de coluna na grade (prévia)

Fonte: https://learn.microsoft.com/en-us/power-apps/maker/data-platform/column-visualizations-grids
- [x] Escolher visualização na própria coluna: vale em todas as grades e exibições; None volta ao texto
- [x] Radial Dial: anel de 0 a 100 com o valor no centro
- [x] Line Chart: minilinha de números separados por vírgula em coluna de texto
- [x] Heat Map: barra colorida (verde, âmbar, vermelho) de 0 a 100; aceita choice
- [x] Star Rating: 0 a 5 estrelas; decimal preenche parte

## Formulários: tipos e gestão

Fontes: https://learn.microsoft.com/en-us/power-apps/maker/model-driven-apps/types-forms · https://learn.microsoft.com/en-us/power-apps/maker/model-driven-apps/create-and-edit-forms · https://learn.microsoft.com/en-us/power-apps/maker/model-driven-apps/create-edit-quick-create-forms · https://learn.microsoft.com/en-us/power-apps/maker/model-driven-apps/create-edit-quick-view-forms · https://learn.microsoft.com/en-us/power-apps/maker/model-driven-apps/create-card-forms · https://learn.microsoft.com/en-us/power-apps/maker/model-driven-apps/assign-form-order · https://learn.microsoft.com/en-us/power-apps/maker/model-driven-apps/control-access-forms · https://learn.microsoft.com/en-us/power-apps/maker/model-driven-apps/manage-auto-save
- [x] Main form: tela principal da linha; o novo copia o principal existente
- [x] Quick create form: painel lateral para criar linha; um único formulário vale para todos
- [x] Quick view form: só leitura, dentro de outro formulário, ligado a um lookup; sem cabeçalho, rodapé nem scripts
- [x] Card form: resumo compacto em exibições e subgrades
- [x] New form: tipo, nome, descrição e sugestão opcional de colunas (quick view e quick create)
- [x] Título do formulário: exibido ao usuário; obrigatório
- [x] Descrição do formulário: só para criadores
- [x] Max Width: padrão 1900 px
- [x] Show image: mostra a imagem primária no cabeçalho
- [x] Save only e Save and publish
- [x] Form order: ordem por conjunto (Main, Quick Create, Quick View, Card), arrastando ou por teclado
- 2ª fase Form settings, Security role: Everyone ou funções escolhidas; só formulário principal (vários usuários)
- [x] Form settings, Fallback form: formulário para quem não tem outro liberado
- 2ª fase Form settings, Form access checker: confere quem acessa cada formulário (vários usuários)
- [x] Ativar e desativar formulário principal
- [x] Salvamento automático: 30 segundos após a mudança e ao sair da linha; pode ser desligado
- [x] Indicador de mudanças não salvas com botão de salvar

## Designer de formulário

Fontes: https://learn.microsoft.com/en-us/power-apps/maker/model-driven-apps/form-designer-overview · https://learn.microsoft.com/en-us/power-apps/maker/model-driven-apps/add-move-or-delete-fields-on-form · https://learn.microsoft.com/en-us/power-apps/maker/model-driven-apps/add-move-configure-or-delete-components-on-form · https://learn.microsoft.com/en-us/power-apps/maker/model-driven-apps/add-move-or-delete-sections-on-form · https://learn.microsoft.com/en-us/power-apps/maker/model-driven-apps/add-move-or-delete-tabs-on-form · https://learn.microsoft.com/en-us/power-apps/maker/model-driven-apps/form-designer-header-properties · https://learn.microsoft.com/en-us/power-apps/maker/model-driven-apps/section-properties-legacy · https://learn.microsoft.com/en-us/power-apps/maker/model-driven-apps/form-properties-legacy
- [x] Prévia em tempo real (WYSIWYG) do formulário
- [x] Barra de comandos: Save, Publish, Undo, Redo, Cut, Paste, Paste before, Delete
- [x] Trocar tamanho da prévia: várias telas
- [x] Zoom por controle deslizante e Fit to width
- [x] Show hidden: mostra elementos ocultos na prévia
- [x] Painel Columns: busca, filtro e Show only unused columns
- [x] Painel Components: busca e prévia do componente
- [x] Painel Tree view: hierarquia para achar e selecionar elementos
- [x] Painel Form libraries: ver e adicionar bibliotecas JavaScript
- [x] Adicionar coluna: arrastar, clicar ou Add to selected section
- [x] Mover coluna, componente, seção ou guia: arrastar ou recortar e colar
- [x] Arrastar sobre o título da guia troca a guia ativa
- [x] Criar coluna da tabela no designer: New table column
- [x] Editar coluna da tabela no designer: Edit table column
- [x] Coluna, Label e Hide label
- [x] Coluna, Hide on phone
- [x] Coluna, Hide: oculta por padrão; mostrada por regra ou script
- [x] Coluna, Lock: não pode ser removida
- [x] Coluna, Read-only
- [x] Coluna, Form field width: ocupa várias colunas da seção
- [x] Coluna, Form field height: número de linhas
- [x] Coluna, Use all available vertical space
- [x] + Component: troca o controle da coluna, por Web, Mobile e Tablet
- [x] Seção: 1 a 4 colunas; só em formulário principal e de exibição rápida
- [x] Seção: Label, Name, Hide label, Hide on phone, Hide e Lock
- [x] Seção, Component label position: Left ou Top
- [x] Seção (clássico): linha no topo, largura do rótulo de 50 a 250 e alinhamento esquerda, centro ou direita
- [x] Seção Reference panel: coluna única com abas verticais para subgrade, exibição rápida e base de conhecimento
- [x] Guia: 1 a 3 colunas com largura de 1 a 100%
- [x] Guia: Label, Name, Expand this tab by default, Hide e Hide on phone
- [x] Excluir guia: precisa sobrar uma; bloqueada se houver coluna obrigatória ou travada
- [x] Cabeçalho: até 4 valores visíveis, só leitura
- [x] Cabeçalho expansível (header flyout): edita as colunas do cabeçalho; pode ser oculto
- [x] Parâmetros do formulário por URL: nome e tipo declarados; desconhecidos são recusados
- [x] Dependent columns: impede remover coluna usada por script
- [x] Page Navigation: mostrar ou ocultar itens de navegação (clássico)

## Formulários: componentes e controles

Fontes: https://learn.microsoft.com/en-us/power-apps/maker/model-driven-apps/form-designer-add-configure-subgrid · https://learn.microsoft.com/en-us/power-apps/maker/model-driven-apps/form-designer-add-configure-quickview · https://learn.microsoft.com/en-us/power-apps/maker/model-driven-apps/form-designer-add-configure-lookup · https://learn.microsoft.com/en-us/power-apps/maker/model-driven-apps/additional-controls-for-dynamics-365-for-phones-and-tablets · https://learn.microsoft.com/en-us/power-apps/maker/model-driven-apps/iframe-properties-legacy · https://learn.microsoft.com/en-us/power-apps/maker/model-driven-apps/timer-control-legacy · https://learn.microsoft.com/en-us/power-apps/maker/model-driven-apps/sub-grid-properties-legacy
- [x] Subgrade: tabela, exibição padrão, Label, Name, Hide label, Hide on phone e largura
- [x] Subgrade, Show related records: só linhas ligadas à atual
- [x] Subgrade, Allow users to change view, Show all views e Selected views
- [x] Subgrade, Hide search box
- [x] Subgrade, Show chart only, Default chart e Allow users to change chart
- [x] Subgrade, Maximum number of rows: de 2 a 250
- 2ª fase Subgrade, Team template: na tabela de usuários com a exibição de equipe (vários usuários)
- [x] Exibição rápida (quick view): escolhe lookup e um ou mais formulários; some se o lookup estiver vazio
- [x] Lookup, Disable most recently used items
- [x] Lookup, Use Main Form Dialog for Create e for Edit: abre em janela sobreposta
- [x] Lookup, Default view, Allow users to change view, Show all views e Selected views
- [x] Lookup, Filter by related rows: duas relações a combinar e opção de o usuário desligar o filtro
- [x] Formulário incorporado (Form component control): edita linha relacionada no próprio formulário
- [x] Calendário: atividades por dia, semana ou mês, com criar e excluir
- [ ] App de tela incorporado com dados do registro
- 2ª fase Site externo (iframe): URL, altura, borda, rolagem (conforme necessário, sempre, nunca), dependências e restrição de scripts (página externa)
- [x] HTML ou imagem por recurso da Web
- 2ª fase Pesquisa de conhecimento (Dynamics 365 Customer Service)
- [x] Caixa de seleção: Sim/Não
- [x] Conjunto de opções: escolha
- [x] Caneta (pen input): assinatura em texto de várias linhas; desenhar, apagar e selecionar; tamanho mínimo sugerido 15.000
- [x] Timer: contagem até uma data, com condições de sucesso, aviso e cancelamento; só no corpo e no designer clássico

## Formulários: mais controles

Fontes: https://learn.microsoft.com/en-us/power-apps/maker/model-driven-apps/additional-controls-for-dynamics-365-for-phones-and-tablets · https://learn.microsoft.com/en-us/power-apps/maker/model-driven-apps/form-designer-add-configure-lookup
- [x] Editor de texto rico: WYSIWYG com entrada e saída em HTML; aceita colagem formatada
- [x] Alternador (toggle): Sim/Não
- 2ª fase Leitor de cartão de visita (AI Builder)
- 2ª fase Relatório do Power BI no formulário ou painel (Power BI)
- 2ª fase Controles de colaboração: aprovações, arquivos, reuniões, notas e tarefas (Microsoft 365 e Teams)
- 2ª fase Controle de notícias, só no clássico (Bing News)
- [x] Get more components: traz controles fora da lista padrão
- [x] Lookup simples e lookup em gaveta: opção de tirar o link que abre a linha
- [ ] Lookup clássico: vínculo com tabela virtual (Related Virtual Entity e Lookup View Id)
- [x] Lookup de várias tabelas no formulário: mostra só as tabelas incluídas no app
- [x] Combinações aceitas em Filter by related rows: 1:N com 1:N, N:1 ou N:N; N:1 ou N:N com a própria tabela

## Eventos e scripts de formulário

Fonte: https://learn.microsoft.com/en-us/power-apps/maker/model-driven-apps/configure-event-handlers-legacy
- [x] Evento OnLoad do formulário
- [x] Evento OnSave do formulário
- [x] Evento TabStateChange da guia: ao expandir ou recolher
- [x] Evento OnChange da coluna: ao mudar o valor e perder o foco
- [x] Evento OnReadyStateComplete do iframe
- [x] Manipulador de evento: biblioteca, função, Enabled, contexto de execução como 1º parâmetro e lista de parâmetros
- [x] Limite: 50 manipuladores por elemento
- [x] Add library: escolher ou criar recurso da Web JavaScript

## Regras de negócio

Fontes: https://learn.microsoft.com/en-us/power-apps/maker/data-platform/data-platform-create-business-rule · https://learn.microsoft.com/en-us/power-apps/maker/model-driven-apps/create-business-rules-recommendations-apply-logic-form
- [x] Criar regra pela tabela, solução ou designer de formulário
- [x] Nome e descrição da regra
- [x] Escopo Entity: formulários e servidor; único que vale em app de tela
- [x] Escopo All Forms: todos os formulários principais e de criação rápida da tabela
- [x] Escopo Specific form: um formulário
- [x] Condição: origem, campo, operador, tipo e valor; gera expressão visível
- [x] Várias cláusulas na condição: Rule Logic AND ou OR
- [x] Condições encadeadas: ramo "sim" (visto) e ramo "não" (x)
- [x] Ação Set Field Value: valor fixo, de outra coluna, fórmula simples ou limpar; todos os escopos
- [x] Ação Set Default Value: só quando vazio; todos os escopos
- [x] Ação Show Error Message: impede salvar e mostra mensagem; todos os escopos
- [x] Ação Lock/Unlock: somente leitura ou editável; só app orientado a modelo
- [x] Ação Set Visibility: mostra ou oculta coluna; só app orientado a modelo
- [x] Ação Set Business Required: obrigatória com asterisco vermelho ou opcional; só app orientado a modelo
- [x] Ação Recommendation: lâmpada com sugestão que aplica valores se aceita; permite várias ações em Details
- [x] Arrastar componentes da aba Components para os sinais de +
- [x] Validate: confere a regra
- [x] Save
- [x] Activate / Deactivate: na lista de regras; precisa desativar para editar
- [x] Snapshot: imagem de toda a regra
- [x] Minimapa: navegação em regras grandes
- [x] Texto da regra só leitura no rodapé, gerado conforme se monta
- [x] Show only active business rules: filtro no designer de formulário
- [x] Traduzir mensagens de erro: exportar e importar rótulos
- [x] Tipos não aceitos: Choices, File e Language; colunas compostas como Full Name também não — aqui também aceita esses tipos
- [x] Coluna fora do formulário: a regra não roda
- [x] Limite recomendado: 150 regras por tabela
- [x] Datas Date Only: tratadas em UTC
- [x] Grade editável: nem todas as ações; sem recomendação; subgrade editável não aceita

## Gráficos

Fontes: https://learn.microsoft.com/en-us/power-apps/maker/model-driven-apps/create-edit-system-chart · https://learn.microsoft.com/en-us/power-apps/user/track-your-progress-with-dashboard-and-charts · https://learn.microsoft.com/en-us/power-apps/maker/model-driven-apps/add-chart-to-form
- [x] New chart: séries (vertical) e categoria (horizontal)
- [x] Tipos citados na documentação: Column, Bar, Area, Pie e Doughnut
- [x] Empilhar: Stacked e 100% Stacked em barra, coluna ou área
- [x] Agregações numéricas: Count All, Count Non-empty, Average, Max, Min, Sum; não numéricas só contagens
- [x] Nulos ficam fora de mínimo, máximo e média; zeros entram
- [x] Add a series: várias séries com tipo próprio
- [x] Add a category: comparação com até 2 categorias e 1 série
- [x] Categoria de data: agrupar por período
- [x] Top / Bottom: só os N maiores ou menores
- [x] Export chart: baixa XML da configuração
- [x] Import chart: carrega XML; tabela, colunas e exibições precisam existir
- [ ] Switch to Classic: designer antigo
- [x] Dica ao passar o mouse sobre o gráfico
- [x] Expand Chart: tela cheia
- [x] View Records: gráfico junto das linhas
- [x] Refresh: atualiza o gráfico
- [x] Drill down: agrupa o trecho por outra coluna, troca o tipo e volta pela trilha
- [x] Gráfico em formulário: subgrade com Show chart only
- [x] Limite: cumulativa não vira gráfico; alguns ordenamentos por calculada dão erro

## Painéis (dashboards)

Fontes: https://learn.microsoft.com/en-us/power-apps/maker/model-driven-apps/create-edit-dashboards · https://learn.microsoft.com/en-us/power-apps/maker/model-driven-apps/set-properties-chart-list-included-dashboard · https://learn.microsoft.com/en-us/power-apps/maker/model-driven-apps/configure-interactive-experience-dashboards · https://learn.microsoft.com/en-us/power-apps/user/track-your-progress-with-dashboard-and-charts
- [x] Painel do sistema: criado pelo criador; visto por todos após publicar
- [x] Painel pessoal: criado pelo usuário no app
- 2ª fase Compartilhar painel pessoal (vários usuários)
- [x] Set as default: painel padrão do usuário
- [x] Layouts padrão: 2 colunas, 3 colunas, 3 de largura variada e 4 colunas
- 2ª fase Layout Power BI embedded (Power BI)
- [x] Componentes: gráfico ou lista, até 6 por painel
- [x] Add Component: Record Type, View e Chart
- [x] Propriedades do gráfico: Name, Label, mostrar rótulo, tabela, exibição e gráfico padrão, Show Chart Only, Display Chart Selection
- [x] Propriedades da lista: Name, Label, mostrar rótulo, tabela, exibição padrão, caixa de busca e índice A a Z
- [x] View Selector: Off, Show All Views ou Show Selected Views
- [x] Painel interativo de vários fluxos: layouts em 2, 3 ou 4 colunas; cada fluxo com sua tabela, sem limite de fluxos
- [x] Painel interativo de fluxo único: um fluxo à esquerda, filtros visuais e blocos à direita
- [x] Painel de tabela específica: Filter Table já preenchida
- [~] Fluxo baseado em View ou Queue; Queue só em tabela com fila — falta: exibição sim; falta fila
- [x] Filtro visual: gráficos que filtram o painel ao clicar
- [x] Filtro global: colunas marcadas para isso
- [x] Filtro de período: Filter By e Time Frame
- [x] Alternar visão padrão e visão em blocos
- [x] Ordenar fluxo por colunas marcadas; padrão Modified On
- [x] Cores por valor da coluna em gráficos e fluxos; não vale para rosca e etiquetas
- [x] Editar ou excluir cada fluxo
- 2ª fase Enable security roles: painel só para funções escolhidas (vários usuários)

## Edição de dados

Fontes: https://learn.microsoft.com/en-us/power-apps/maker/canvas-apps/create-edit-tables · https://learn.microsoft.com/en-us/power-apps/user/edit-rows · https://learn.microsoft.com/en-us/power-apps/user/create-a-record · https://learn.microsoft.com/en-us/power-apps/user/lookup-field · https://learn.microsoft.com/en-us/power-apps/user/merge-duplicate-records
- [x] Editar linhas direto na grade do designer da tabela; New row acrescenta
- [x] Criar linha pelo + da navegação: criação rápida com Save and Close ou Save & Create New
- [x] + New na lista: formulário completo com Save e Save & Close
- [x] Símbolos no campo: asterisco obrigatório, + recomendado, cadeado só leitura
- [x] Aviso de mudanças não salvas ao sair da linha
- [x] Editar várias linhas: selecionar duas ou mais e Edit; trocar formulário; exige privilégio Bulk Edit
- [x] Lookup: sugestões ao digitar, pelo começo do texto
- [x] Lookup: curinga com asterisco, como *ski*
- [x] Lookup: últimas linhas usadas e favoritas
- [x] Lookup: New Record, Change View, filtrar por tipo de tabela e lupa que mostra tudo
- [x] Mesclar linhas: escolher a principal e os valores a manter; filhas vão junto

## Excel, CSV e outras importações

Fontes: https://learn.microsoft.com/en-us/power-apps/maker/data-platform/data-platform-import-export · https://learn.microsoft.com/en-us/power-apps/maker/data-platform/data-platform-excel-addin · https://learn.microsoft.com/en-us/power-apps/user/import-data · https://learn.microsoft.com/en-us/power-apps/user/export-data-excel · https://learn.microsoft.com/en-us/power-apps/user/export-to-excel-online · https://learn.microsoft.com/en-us/power-apps/user/export-excel-dynamic-worksheet · https://learn.microsoft.com/en-us/power-apps/user/export-excel-static-worksheet · https://learn.microsoft.com/en-us/power-apps/user/export-excel-pivottable
- [x] Portal, Import data from Excel: várias tabelas de uma vez, por arquivo Excel ou CSV
- [x] Portal, Mapping status e Map status: ver colunas não mapeadas, com erro e obrigatórias
- [x] Portal, atualizar ou inserir: usa chave primária ou alternativa; mostra total de inserções e atualizações
- [x] Portal, Import from Excel (prévia): escolher planilha do arquivo
- [x] Portal, Import from Excel (prévia): mapeamento sugerido
- [x] Portal, Import from Excel (prévia): chave para atualizar; "None" só insere
- [x] Portal, avisos de importação: em andamento, sucesso e erro com registro para baixar
- [x] Portal, Export data: CSV por tabela; limite de 12 minutos
- [x] Modelo por exportação: exportar, alterar e reimportar o mesmo arquivo
- [x] Tipos fora da importação e exportação: Timezone, Choices, Image e File — aqui a importação e a exportação aceitam também esses tipos
- [x] Colunas de sistema fora: dono, criado e modificado por/em e semelhantes — aqui saem na exportação quando pedidas
- 2ª fase Edit data in Excel: abre a tabela no Excel com suplemento (suplemento e login online)
- 2ª fase Suplemento do Excel: Refresh, Publish, New, excluir linha e Design para escolher colunas (suplemento online)
- [x] App, Download Template: modelo Excel com colunas da exibição
- [x] App, Import from Excel, CSV ou XML: um arquivo por vez; até 8 MB, .zip até 32 MB
- [x] App, CSV: escolher delimitador de dados e de campo
- [x] App, chave alternativa: escolher para atualizar linhas em CSV e XML
- [x] App, Allow Duplicates: aceitar ou barrar duplicadas
- [x] App, Review Mapping: obrigatórias, opcionais e Ignore
- [x] App, mapear valores de conjunto de opções
- [x] App, estados: Submitted, Parsing, Transforming, Importing, Completed
- [x] App, resultado: contagem de Success, Failures e Partial Failures
- [x] App, Export Error Rows: arquivo só com as linhas que falharam
- [x] App, desfazer: Delete import source file, Delete imported records ou Delete All
- [x] Exportar para Excel com formatação e lista suspensa nas opções
- [x] Exportar Static Worksheet: tudo ou Page only; até 100.000 linhas
- 2ª fase Exportar Dynamic Worksheet: colunas à escolha e atualização pelo Excel; até 100.000 linhas (conexão com o servidor)
- 2ª fase Exportar Dynamic PivotTable: até 100.000 linhas (conexão com o servidor)
- 2ª fase Open in Excel Online: editar e salvar de volta (Excel Online)

## Fluxos de dados (dataflows)

Fontes: https://learn.microsoft.com/en-us/power-apps/maker/data-platform/create-and-use-dataflows · https://learn.microsoft.com/en-us/power-apps/maker/data-platform/import-export-data
- [x] New dataflow: nome e destino Dataverse ou só análise (Data Lake)
- [x] Escolher fonte: arquivos, SQL, SharePoint, OData, Salesforce, JSON e outras
- [x] Editar consulta: editor Power Query com etapas visuais
- [x] Editor avançado: ver e escrever o código da consulta
- [x] Map to Standard: mapeia para tabela padrão do modelo comum; troca nome e tipo; faltantes ficam nulas
- [x] Atualização manual
- [x] Atualização por frequência: passos de 30 minutos com início em UTC
- [x] Atualização em dias e horas: diária ou semanal, com fuso
- [x] Baixar histórico de atualização

## Pesquisa

Fontes: https://learn.microsoft.com/en-us/power-apps/user/relevance-search · https://learn.microsoft.com/en-us/power-apps/user/facets-and-filters · https://learn.microsoft.com/en-us/power-apps/user/quick-find · https://learn.microsoft.com/en-us/power-apps/user/advanced-find · https://learn.microsoft.com/en-us/power-platform/admin/configure-relevance-search-organization
- [x] Pesquisa global: caixa no topo do app, em todas as tabelas indexadas
- [x] Buscas recentes: até 3 por navegador
- [x] Linhas recentes: até 7, por tipo de tabela
- [x] Sugestões ao digitar: a partir de 3 caracteres, com trecho em negrito
- [x] Busca aproximada: aceita um caractere errado, sinônimos e abreviações
- [x] Frase exata: entre aspas duplas
- [x] Aba Top results: 20 melhores, mais uma aba por tabela, por relevância
- [x] Motivo do resultado: ícone mostra o texto que casou
- [x] Facetas: até 4 por tabela, configuráveis nas opções pessoais
- [~] Facetas globais: dono, alterado em e criado em — falta: criado e alterado em; dono só existe em rede
- [x] Valores da faceta: 4 maiores, com contagem; Show more leva a 15
- [x] Faceta de data: período De e Até
- [x] Limitar a busca a uma tabela no seletor da caixa
- [x] Colunas pesquisáveis: texto, várias linhas, Choice e Lookup; número e data não
- [x] Conteúdo de arquivos: PDF, Office, HTML, XML, ZIP, EML, texto e JSON, notas e anexos; até 2 MB
- [x] Pesquisa por categorias (sem Dataverse search): até 10 tabelas e 80 linhas por tabela; começo do texto ou curinga
- [x] Filter with: restringe a uma tabela
- [x] Localização avançada moderna: escolhe a tabela e abre a grade com Edit filters
- [x] Localização avançada antiga: tabela, critérios, colunas, ordem e tabelas relacionadas
- 2ª fase Ligar ou desligar a pesquisa no ambiente: índice removido em 12 h (administração em nuvem)
- [x] Colunas pesquisadas: definidas pela exibição Quick Find

## Detecção de duplicidade

Fontes: https://learn.microsoft.com/en-us/power-platform/admin/set-up-duplicate-detection-rules-keep-data-clean · https://learn.microsoft.com/en-us/power-platform/admin/run-bulk-system-jobs-detect-duplicate-records · https://learn.microsoft.com/en-us/power-apps/user/merge-duplicate-records
- [x] Nova regra: nome, descrição, tabela base e tabela comparada (mesma ou outra)
- [x] Critérios por coluna: Exact Match, Same First Characters e Same Last Characters com número de caracteres
- [x] Exclude inactive matching records
- [x] Case-sensitive
- [x] Ignore Blank Values; com um só critério, vazios são sempre ignorados
- [x] Current matchcode length: limite dos critérios
- [x] Publish e Unpublish: até 5 regras publicadas por tabela base
- [x] Regras prontas para conta e contato
- [x] Aviso ao criar ou alterar: mostra as semelhantes e permite Ignore And Save
- [x] Aviso ao importar
- [x] Tarefa em massa: tabela, exibição, critérios, nome, início e repetição em dias
- 2ª fase Aviso por e-mail ao fim da tarefa (envio de e-mail)

## Auditoria

Fonte: https://learn.microsoft.com/en-us/power-platform/admin/manage-dataverse-auditing
- [x] Ligar auditoria em três níveis: ambiente, tabela e coluna
- [x] Auditoria por tabela: Audit changes to its data em Advanced options
- [x] Auditoria por coluna: Enable auditing em Advanced options
- [x] Auditar conjuntos de tabelas: comuns, vendas, marketing e atendimento
- [~] Eventos registrados: criar, alterar, excluir, compartilhar, associar e desassociar N:N, mudar funções e apagar registros de auditoria — falta: criar, alterar, excluir, restaurar, associar, desassociar e mesclar; compartilhar e acesso são de rede
- [x] Alteração só gera registro quando o valor muda de fato
- [x] Audit History: aba Related da linha, com valor antigo e novo
- [x] Filter on: filtra o histórico por coluna
- [x] Audit Summary: lista geral de registros; só ordena por Changed Date
- [~] Enable/Disable Filters no resumo: vários filtros juntos — falta: ação, coluna e período juntos; falta por pessoa
- [x] Valores grandes: cortados em 5 KB, cerca de 5.000 caracteres
- [x] Rótulo original de Choice no registro: opção StoreLabelNameforPicklistAudits
- [x] Retenção: Forever ou personalizada até 24.855 dias; vale para registros novos
- [x] Apagar registros de auditoria: Delete Logs
- [x] Apagar o histórico de uma linha: exige privilégio próprio
- 2ª fase Log access: registra entradas no sistema (vários usuários e servidor)
- 2ª fase Read logs: registra leituras (Microsoft Purview)
- 2ª fase Single e Multiple record auditing por tabela: abertura de linha e de lista (Microsoft Purview)

## Segurança

Fontes: https://learn.microsoft.com/en-us/power-platform/admin/security-roles-privileges · https://learn.microsoft.com/en-us/power-platform/admin/create-edit-security-role · https://learn.microsoft.com/en-us/power-platform/admin/field-level-security · https://learn.microsoft.com/en-us/power-platform/admin/create-manage-masking-rules · https://learn.microsoft.com/en-us/power-platform/admin/hierarchy-security · https://learn.microsoft.com/en-us/power-platform/admin/manage-teams · https://learn.microsoft.com/en-us/power-apps/user/share-row · https://learn.microsoft.com/en-us/power-apps/user/assign-or-share-records · https://learn.microsoft.com/en-us/power-apps/user/access-checker · https://learn.microsoft.com/en-us/power-apps/user/access-team
- 2ª fase Criar função de segurança: nome, unidade de negócio, descrição e herança de privilégio de equipe (vários usuários)
- 2ª fase Copiar função de segurança (vários usuários)
- 2ª fase Funções cumulativas: a pessoa soma os acessos de todas (vários usuários)
- 2ª fase Incluir ou remover membros da função (vários usuários)
- 2ª fase Privilégios de tabela: Create, Read, Write, Delete, Append, Append To, Assign e Share (vários usuários)
- 2ª fase Níveis de acesso: None, User, Business Unit, Parent: Child Business Unit e Organization (vários usuários)
- 2ª fase Tabela da organização: privilégio só com Organization ou None (vários usuários)
- 2ª fase Privilégios diversos e de privacidade, como exportar e imprimir (vários usuários)
- 2ª fase Copy table permissions: replica de uma tabela para outras (vários usuários)
- 2ª fase Permission Settings: No Access, Full Access, Collaborate, Private, Reference e Custom (vários usuários)
- 2ª fase Filtrar tabelas da função: todas, com ou sem permissão; busca e visão compacta (vários usuários)
- 2ª fase Equipe Owner: dona de linhas, com funções próprias (vários usuários)
- 2ª fase Equipe Access: acesso por linha, sem posse (vários usuários)
- 2ª fase Equipe de grupo do Microsoft Entra (diretório em nuvem)
- 2ª fase Dados da equipe: nome, descrição, unidade de negócio, administrador e tipo (vários usuários)
- 2ª fase Incluir ou remover usuário na subgrade Access Team Members (vários usuários)
- 2ª fase Segurança de coluna: Enable column security (vários usuários)
- 2ª fase Perfil de segurança de coluna: Read, Read unmasked, Update e Create, com equipes e usuários (vários usuários)
- 2ª fase Read unmasked: All Records, One record ou Not Allowed (vários usuários)
- 2ª fase Valor protegido aparece como asteriscos (vários usuários)
- 2ª fase Não protegíveis: coluna virtual, lookup, fórmula, nome primário e colunas de sistema (vários usuários)
- 2ª fase Regra de máscara: nome, expressão regular, caractere de máscara e teste em texto simples e rico (ambiente gerenciado)
- 2ª fase Atribuir linhas: a mim, a usuário ou a equipe; aceita várias (vários usuários)
- 2ª fase Compartilhar linhas: usuário ou equipe com permissões marcadas; rever e remover acesso (vários usuários)
- 2ª fase Check Access: mostra o acesso próprio ou de outra pessoa à linha (vários usuários)
- 2ª fase Origem do acesso: posse, função, compartilhamento ou hierarquia (vários usuários)
- 2ª fase Hierarquia por gerente: gerente altera dados dos diretos e lê os indiretos (vários usuários)
- 2ª fase Hierarquia por cargo: atravessa unidades de negócio (vários usuários)
- 2ª fase Profundidade da hierarquia: limita os níveis de leitura (vários usuários)

## Soluções

Fontes: https://learn.microsoft.com/en-us/power-apps/maker/data-platform/solutions-overview · https://learn.microsoft.com/en-us/power-apps/maker/data-platform/create-solution · https://learn.microsoft.com/en-us/power-apps/maker/data-platform/solutions-area · https://learn.microsoft.com/en-us/power-apps/maker/data-platform/preferred-solution · https://learn.microsoft.com/en-us/power-apps/maker/data-platform/export-solutions · https://learn.microsoft.com/en-us/power-apps/maker/data-platform/import-update-export-solutions · https://learn.microsoft.com/en-us/power-apps/maker/data-platform/update-solutions · https://learn.microsoft.com/en-us/power-apps/maker/data-platform/solution-layers · https://learn.microsoft.com/en-us/power-apps/maker/data-platform/solution-history · https://learn.microsoft.com/en-us/power-apps/maker/data-platform/view-component-dependencies · https://learn.microsoft.com/en-us/power-apps/maker/data-platform/object-checker · https://learn.microsoft.com/en-us/power-apps/maker/data-platform/use-powerapps-checker
- [x] Nova solução: Display Name, Name, Publisher, Version, Configuration Page e Description
- [x] Name da solução: só letras, números e sublinhado; fixo depois de salvar
- [x] Soluções padrão: Common Data Service Default Solution e Default Solution (todos os componentes)
- [x] Solução preferida: recebe componentes criados fora de uma solução
- [x] Novo publicador: nome, nome único, descrição, prefixo e prefixo de valor de escolha
- [x] Trocar o publicador: em Settings, só na não gerenciada
- [x] Editar propriedades da solução
- [x] Excluir solução: na não gerenciada os componentes ficam; some só o contêiner
- [x] New: criar componente dentro da solução
- [x] Add existing: trazer componente que já existe
- [x] Remove from this solution: tira sem apagar do ambiente
- [x] Delete from this environment: apaga de vez, com os dados
- [x] Publish all customizations
- [x] Páginas da solução: Overview, Objects, History, Pipelines e Source control
- [x] Árvore de objetos com busca de objetos e subcomponentes
- [x] Colunas da lista: Display name, Name, Type, Managed, Customized e Last modified
- [x] Exportar: publicar tudo antes, número de versão automático ou digitado, e verificação opcional
- [x] Exportar como Managed ou Unmanaged, em .zip; solução gerenciada não sai de novo
- [x] Exportar no clássico: aviso de componentes faltantes e configurações do sistema
- [x] Importar .zip ou .cab: até 95 MB
- [x] Importar: escolher conexões e preencher variáveis de ambiente
- [x] Importar: lista de dependências faltantes
- [x] Importar: ligar ou não etapas de plug-in e fluxos
- [x] Importar com falha: baixar registro em XML
- [x] Atualizar com Upgrade: apaga o que saiu da nova versão (padrão)
- [x] Atualizar com Stage for Upgrade: adia a exclusão até Apply Solution Upgrade
- [x] Atualizar com Update: mantém o que saiu
- [x] Propriedades gerenciadas: definem o que pode ser personalizado depois
- [x] Camadas da solução: uma não gerenciada sobre as gerenciadas e a do sistema
- [x] Ver camadas de um componente: propriedades alteradas e todas
- [x] See history: operação, suboperação, início, fim, versão, publicador e resultado; 180 dias
- [x] Show dependencies: abas Delete blocked by, Used by e Uses
- [x] Object checker: verifica app orientado a modelo e mapa do site, com correção sugerida
- 2ª fase Solution checker: análise estática com lista de problemas (serviço de análise)
- 2ª fase Pipelines: implantar em outros ambientes (vários ambientes)
- 2ª fase Connect to Git: sincroniza objetos (Azure DevOps)
- [x] Create a plan: documento gerado a partir da solução
- 2ª fase Open AppSource: buscar soluções prontas (loja online)
- [x] Switch to classic: explorador antigo

## Referências de conexão

Fonte: https://learn.microsoft.com/en-us/power-apps/maker/data-platform/create-connection-reference
- 2ª fase Criar referência: Display name, descrição, Connector e Connection (conectores em nuvem)
- 2ª fase Criação automática ao fazer conexão no fluxo ou no Studio (conectores em nuvem)
- 2ª fase Trocar a conexão da referência sem mexer nos fluxos (conectores em nuvem)
- 2ª fase Avisar fluxo que usa conexão direta e trocar por referência (conectores em nuvem)

## Variáveis de ambiente

Fonte: https://learn.microsoft.com/en-us/power-apps/maker/data-platform/environmentvariables
- [x] Criar variável: Display name, Name, tipo, Current Value e Default Value
- [x] Tipos: Decimal number, Text, JSON, Two options, Data source e Secret
- [x] Current Value vence o Default Value
- [x] Remover o valor da solução: para não levar ao próximo ambiente
- [x] Pedir valor na importação quando não existe
- [x] Data source: conector, conexão e tipo de parâmetro
- 2ª fase Secret: valor guardado fora (Azure Key Vault)
- [x] Criar variável automaticamente ao ligar fonte de dados no app
- [x] Usar em apps, fluxos, plug-ins e painéis Power BI

## Definições de configuração (settings)

Fonte: https://learn.microsoft.com/en-us/power-apps/maker/data-platform/create-edit-configure-settings
- [x] Criar definição: Display name, Name, descrição, tipo, valor padrão, nível de liberação e link de ajuda
- [x] Tipos: Number, String e Yes/No; não muda depois de criar
- [x] Onde o valor pode mudar: ambiente e app, só ambiente, só app ou nenhum
- [x] Valor do ambiente vence o padrão; valor do app vence os dois
- [x] Incluir definição existente na solução, com ou sem o valor do ambiente
- [x] Editar ou remover definição

## Fluxos de trabalho clássicos

Fontes: https://learn.microsoft.com/en-us/power-apps/maker/data-platform/overview-realtime-workflows · https://learn.microsoft.com/en-us/power-apps/maker/data-platform/configure-workflow-steps · https://learn.microsoft.com/en-us/power-apps/maker/data-platform/monitor-manage-processes · https://learn.microsoft.com/en-us/power-apps/maker/data-platform/best-practices-workflow-processes · https://learn.microsoft.com/en-us/power-automate/workflow-processes · https://learn.microsoft.com/en-us/power-automate/configure-workflow-steps
- [x] Criar: New > Automation > Process > Workflow; nome, tabela e segundo plano ou tempo real
- [x] Fluxo em segundo plano: roda depois, sem a pessoa esperar
- [x] Fluxo em tempo real: roda na hora e pode barrar a operação
- [x] Converter entre segundo plano e tempo real; espera precisa sair antes
- [x] Gatilhos: linha criada, mudança de status, atribuição, mudança de colunas e exclusão
- [x] Momento no tempo real: criação só After; exclusão só Before; demais Before ou After
- 2ª fase Executar como: dono do fluxo ou quem fez a mudança; dono pode ser trocado (conta de quem executa)
- [x] Estágios: agrupam passos só para leitura
- [x] Ação Create Row
- [x] Ação Update Row: a própria linha, linhas N:1 ou criadas antes no fluxo
- 2ª fase Ação Assign Row (vários usuários)
- 2ª fase Ação Send Email: mensagem nova ou modelo (envio de e-mail)
- [x] Ação Start Child Workflow
- [x] Ação Change Status
- [x] Ação Stop Workflow: Succeeded ou Canceled, com mensagem
- [x] Custom Step: ação ou condição feita por desenvolvedor
- [x] Definir valores: set, append, increment, decrement, multiply e clear
- [x] Form Assistant: valores dinâmicos da linha e das ligadas em N:1, com alternativa e valor padrão
- [x] Check Condition: Equals, Does Not Equal, Contains Data, Does Not Contain Data, Under e Not Under
- [x] Conditional Branch: "senão, se"
- [x] Default Action: "senão"
- [x] Wait Condition: pausa até a condição valer; só em segundo plano
- [x] Parallel Wait Branch: espera alternativa, como prazo limite
- [x] Modelo de processo: criar fluxo a partir de um modelo salvo
- [x] Proteção contra repetição sem fim: para após 16 execuções seguidas na mesma linha
- [x] Ver erros: aba Process Session e opção de guardar registros de falha
- [x] Estados: Ready, Suspended, Locked e Completed, com motivos como Waiting, In Progress, Succeeded, Failed e Canceled

## Ações personalizadas

Fontes: https://learn.microsoft.com/en-us/power-apps/maker/data-platform/create-actions · https://learn.microsoft.com/en-us/power-apps/maker/data-platform/configure-actions · https://learn.microsoft.com/en-us/power-apps/maker/data-platform/invoke-custom-actions-workflow-dialog
- [x] Criar processo de categoria Action: nome, tabela ou None (global), do zero ou de modelo
- [x] Nome único com prefixo do publicador
- [x] Argumentos de entrada e saída: nome, tipo, obrigatório e descrição; ordem editável
- [x] Tipos de argumento: Boolean, DateTime, Decimal, Table, entityCollection, entityReference, Float, Integer, Money, Picklist e String
- [x] Enable rollback: desfaz tudo se um passo falhar
- [x] Activate as: processo ou modelo
- [x] Estágios e passos como nos fluxos em tempo real
- [x] Desativar antes de editar
- [x] Chamar a ação dentro de um fluxo de trabalho, sem código

## Fluxos de processo de negócio

Fontes: https://learn.microsoft.com/en-us/power-automate/business-process-flows-overview · https://learn.microsoft.com/en-us/power-automate/create-business-process-flow · https://learn.microsoft.com/en-us/power-automate/enhance-business-process-flows-branching · https://learn.microsoft.com/en-us/power-automate/bpf-add-on-demand-workflow · https://learn.microsoft.com/en-us/power-apps/user/work-with-business-processes
- [x] Criar: New > Automation > Process > Business process flow; nome, nome lógico e tabela
- [x] Descrição do processo: até 2.000 caracteres
- [x] Componente Stage: nome, categoria, tabela e relação com o estágio anterior
- [x] Categorias de estágio: escolha global editável
- [x] Componente Step: rótulo, coluna e Required
- [x] Passo obrigatório trava o avanço; Sim/Não obrigatório precisa ser Sim
- [x] Componente Condition: ramos por regras do estágio anterior, só AND ou só OR
- [x] Connector: junta ramos em um estágio
- [x] Componente Workflow: na entrada ou saída do estágio
- [x] Global Workflow: ao ativar, concluir ou abandonar o processo
- [x] Action Step: botão Execute que roda ação ou fluxo
- [x] Limites: 10 ativos por tabela, 30 estágios, 30 passos por estágio, 5 tabelas
- [x] Reordenar blocos por arrastar e soltar
- [x] Validate, Save, Snapshot e minimapa
- [x] Activate: liberar para uso
- [x] Order Process Flow: define o processo padrão das linhas novas
- 2ª fase Edit Security Roles: quem pode usar o processo (vários usuários)
- [x] Barra do processo no topo do formulário, com estágio atual destacado
- [x] Next Stage: avança e abre ou cria a linha da próxima tabela
- [x] Voltar a estágio anterior: Set Active
- [x] Fixar o estágio na lateral
- [x] Switch Process: troca o processo; cada um guarda onde parou
- [x] Concluir ou abandonar o processo
- [x] Tabela personalizada: marcar opção de processos na definição; não desfaz

## Funções e plug-ins com pouco código (prévia)

Fontes: https://learn.microsoft.com/en-us/power-apps/maker/data-platform/functions-overview · https://learn.microsoft.com/en-us/power-apps/maker/data-platform/low-code-plug-ins
- [x] Criar função: New > Automation > Function
- [x] Propriedades da função: Display name, Name, descrição, solução e expressão Power Fx
- [x] Entradas e saídas: Boolean, String, Float, Decimal, DateTime e Integer
- [x] Tabelas referenciadas: até 5 por função
- [x] Testar função com valores e Play
- [x] Editar ou excluir função
- [x] Plug-in automático: roda em Create, Update ou Delete de uma tabela
- [x] Momento do plug-in: antes (Pre-operation) ou depois (Post operation) de gravar
- [x] Plug-in instantâneo: acionado à mão, escopo global ou da tabela; substituído por funções
- 2ª fase Usar conector dentro do plug-in (conectores em nuvem)

## Linha do tempo: configuração

Fonte: https://learn.microsoft.com/en-us/power-apps/maker/model-driven-apps/set-up-timeline-control
- [x] Adicionar o componente Timeline ao formulário; aceita mais de um
- [x] Nome do controle: sem espaços
- [x] Records shown on page: 10 por padrão, até 50; depois, Load more
- [x] Tipos exibidos: Activities, Notes e Posts
- [x] Quick entry record type: nota (padrão) ou publicação
- [x] Sort order default: decrescente por padrão
- [x] Enable filter pane: ligado por padrão
- [x] Expand filter pane: desligado por padrão
- [x] Edit filter pane: filtros já aplicados ao abrir
- [x] Enable search bar: ligada por padrão
- [x] Expand all records: desligado por padrão
- [x] Comandos de e-mail: Reply, Reply All e Forward, com ordem
- [x] What you've missed: resumo de novidades no topo, ligado por padrão
- [x] Ligar cada tipo de atividade em separado; aviso acima de 10 tipos
- [x] Etiqueta de status: Active, Overdue e Closed
- [x] Create directly from timeline, por tipo de atividade
- [x] Formulário para criar e abrir: padrão, criação rápida, principal ou diálogo principal
- [x] Comandos por atividade: até 5, em ordem escolhida (prévia)
- [x] Regarding records: linhas ligadas de conta, contato e outras
- [x] Formulário de cartão por atividade: Header até 6 colunas (2 visíveis), Details até 4 (3 visíveis)
- [x] Coluna de data de ordenação das atividades
- [x] Agrupamento de atividades: Extended, Related ou None em conta e contato
- [x] Notas: ordenar por criação ou alteração
- [x] Notas: configurar cabeçalho, corpo e rodapé, com rótulo e quando mostrar
- [x] Notas: Quick save com Ctrl+S
- [x] Notas: configuração própria do editor rico por recurso da Web
- 2ª fase Publicações: do usuário e automáticas (apps do Dynamics 365)
- [x] Tabela personalizada na linha do tempo: precisa ser do tipo Activity
- [x] Linha do tempo em painel: opções reduzidas, sem notas

## Linha do tempo: uso

Fontes: https://learn.microsoft.com/en-us/power-apps/user/add-activities · https://learn.microsoft.com/en-us/power-apps/user/use-@mentions
- [x] Create a timeline record: compromisso, e-mail, telefonema, tarefa e nota
- [x] Filtrar por tipo de linha
- [x] Filtrar por tipo de atividade
- [x] Filtrar por status e por motivo do status, com contagem
- [x] Filtrar por vencimento: próximas 24 h, 7 ou 30 dias e o mesmo para trás
- [x] Filtrar por data de alteração: 24 h, 7 ou 30 dias
- [x] Clear all filters
- [x] Remember my filters: guarda os filtros
- [x] Buscar por título, assunto, corpo e descrição, com destaque
- [x] Expandir ou recolher uma linha ou todas
- [x] Refresh timeline
- [x] Ordenar do novo para o antigo ou o contrário
- [x] Display layout: Roomy (padrão) ou Cozy
- [x] Reset to default
- [x] E-mail aberto dentro da linha do tempo
- [x] E-mails em conversa: 10 respostas mais recentes e Show more
- [x] Nota com título, texto rico e imagem: até 100.000 caracteres
- [x] Anexo em nota: um arquivo por nota
- [x] Prévia de anexo: JPG, PNG e PDF; Ctrl + clique baixa direto
- 2ª fase Menção a pessoas com @ (vários usuários)
- [x] Referência a conta ou contato com #
- [x] Ações de tarefa e compromisso: Assign, Close Activity, Add to Queue, Open Row e Delete
- [x] Ações de nota: Edit e Delete
- 2ª fase Ações de publicação: Like, Reply e Delete (vários usuários)

## Calendário

Fontes: https://learn.microsoft.com/en-us/power-apps/maker/model-driven-apps/add-calendar-control · https://learn.microsoft.com/en-us/power-apps/user/calendar-view
- [x] Trocar a grade da exibição por calendário: vale para todas as exibições da tabela
- [x] Colunas do calendário: Start date, End date, Description e Duration
- [x] Visões Day, Week e Month
- [x] Primeiro dia da semana: padrão domingo, configurável
- [x] Mostrar número da semana
- [x] Show As: alternar Calendar e Read Only Grid
- [x] Resumo ao clicar, com More Details e Delete
- [x] Criar por duplo clique no dia ou por arrastar horários; duração padrão de 30 minutos
- [x] Buscar pelo começo do título

## Conexões, comentários de avaliação e estado da linha

Fontes: https://learn.microsoft.com/en-us/power-apps/maker/data-platform/configure-connection-roles · https://learn.microsoft.com/en-us/power-apps/user/add-connection-role · https://learn.microsoft.com/en-us/power-apps/maker/data-platform/configure-entity-feedback · https://learn.microsoft.com/en-us/power-apps/user/deactivate-activate-account-contact
- [x] Conectar linhas sem relação formal: função, descrição, início e fim; exige Can have connections
- [x] Criar função de conexão: nome, categoria e descrição
- [x] Categorias: Business, Family, Social, Sales, Other, Stakeholder, Sales Team e Service; editáveis
- [x] Tipos de linha permitidos na função de conexão
- [x] Funções recíprocas: uma ou várias; pode apontar para si mesma
- [x] Avaliação de linhas: Allow feedback na tabela; não desliga depois
- [x] Campos da avaliação: título, origem, nota mínima, máxima, nota e comentários
- [x] Nota normalizada: calculada de 0 a 1
- [x] Desativar linha: vira só leitura, mantendo relações
- [x] Ativar linha de novo

## Tabelas virtuais

Fontes: https://learn.microsoft.com/en-us/power-apps/maker/data-platform/create-virtual-tables-using-connectors · https://learn.microsoft.com/en-us/power-apps/maker/data-platform/create-edit-virtual-entities · https://learn.microsoft.com/en-us/power-apps/maker/data-platform/setup-virtual-table-relationships · https://learn.microsoft.com/en-us/power-apps/maker/data-platform/limits-tshoot-virtual-tables · https://learn.microsoft.com/en-us/power-apps/maker/data-platform/create-virtual-tables-using-excel
- 2ª fase Criar tabela virtual: New > Table > Virtual table, com assistente (fonte externa)
- 2ª fase Fontes: SQL Server, SharePoint, Fabric, Salesforce, Oracle, Snowflake, PostgreSQL e Azure Databricks (fonte externa)
- 2ª fase Excel no OneDrive: precisa de tabela e coluna GUID (OneDrive)
- 2ª fase Fonte OData v4: nome, URL e tempo limite (serviço externo)
- 2ª fase Provedor próprio por plug-in (serviço externo)
- 2ª fase Ler, criar, alterar e excluir na fonte sem copiar dados (fonte externa)
- 2ª fase Referência de conexão automática ou manual (fonte externa)
- 2ª fase Variável de ambiente ligada à tabela virtual (fonte externa)
- 2ª fase Relações N:1 e várias tabelas, com tabela local ou do mesmo provedor; virtual não fica no lado 1 (fonte externa)
- 2ª fase Exige um campo de texto e uma chave GUID ou inteira (fonte externa)
- 2ª fase Limites: 1.000 linhas por consulta e texto até 4.000 caracteres (fonte externa)
- 2ª fase Sem auditoria, cumulativas, calculadas, painéis, gráficos, File e Image (fonte externa)

## Recursos de IA

Fontes: https://learn.microsoft.com/en-us/power-apps/maker/data-platform/configure-form-row-summary · https://learn.microsoft.com/en-us/power-apps/user/form-filling-assistance · https://learn.microsoft.com/en-us/power-apps/user/find-data-with-ai · https://learn.microsoft.com/en-us/power-apps/user/visualize-data-in-copilot · https://learn.microsoft.com/en-us/power-apps/maker/data-platform/data-platform-copilot · https://learn.microsoft.com/en-us/power-apps/maker/data-platform/data-platform-intelligence · https://learn.microsoft.com/en-us/power-apps/maker/data-platform/data-platform-business-skill-overview · https://learn.microsoft.com/en-us/power-apps/maker/data-platform/data-platform-mcp · https://learn.microsoft.com/en-us/power-apps/maker/data-platform/data-validation-email-column
- [x] Resumo de linha: prompt com colunas escolhidas por Add ou /
- [x] Test prompt: prévia com a linha alterada por último
- [x] Aplicar o resumo a formulários principais e exibições da tabela
- [x] Show row summary: mostrar ou ocultar sem perder o prompt
- [x] Preenchimento assistido: sugestões no campo, com fonte ao passar o mouse
- [x] Aceitar ou limpar uma ou todas as sugestões
- [x] Smart paste: preenche a partir do texto ou imagem copiados
- [x] Preencher por arquivo: txt, docx, csv, pdf, png, jpg, jpeg e bmp
- [x] Filtrar grade por frase em linguagem natural
- [x] Visualize: gráfico gerado da exibição; editar tipo e colunas, salvar e filtrar a grade ao clicar
- [x] Pedir gráfico por frase
- [x] Conhecimento para o copiloto: sinônimos e definições
- 2ª fase Business skills: instruções de processo para agentes (IA em nuvem)
- [x] Servidor MCP do Dataverse
- [x] Coluna de prompt: até 5 por tabela; roda ao criar ou mudar entrada, com filtro de condição
- 2ª fase Validação inteligente de e-mail (prévia): sintaxe, domínio descartável e endereço de teste; avisa sem impedir (serviço em nuvem)

## Retenção e exclusão em massa

Fontes: https://learn.microsoft.com/en-us/power-apps/maker/data-platform/data-retention-overview · https://learn.microsoft.com/en-us/power-apps/maker/data-platform/data-retention-set · https://learn.microsoft.com/en-us/power-apps/maker/data-platform/data-retention-manage · https://learn.microsoft.com/en-us/power-apps/maker/data-platform/data-retention-view · https://learn.microsoft.com/en-us/power-platform/admin/delete-bulk-records · https://learn.microsoft.com/en-us/power-platform/admin/view-take-action-bulk-deletion-jobs
- [x] Enable long term retention na tabela: liga também as filhas
- [x] Nova política: tabela, nome, critério por exibição, início e frequência
- [x] Frequências: Once, Daily, Weekly, Monthly e Yearly
- [x] Histórico de execuções da política com total de linhas
- [x] Editar, desativar ou excluir política
- [x] Change to retained data em Edit filters: consulta só leitura dos dados retidos
- [x] Exclusão em massa: assistente com tabela, critérios, início e repetição
- [x] Permanent deletion: sem guardar para restauração
- [x] Restaurar linhas de uma exclusão em massa
- [x] Acompanhar tarefa: status, consulta e falhas
- [x] Pausar (a partir de 1.000 linhas), adiar, retomar ou cancelar
- [x] Mudar a repetição da tarefa
- 2ª fase Aviso por e-mail ao terminar (envio de e-mail)

## Traduções, mensagens, ícones e ajuda

Fontes: https://learn.microsoft.com/en-us/power-apps/maker/data-platform/export-customized-entity-field-text-translation · https://learn.microsoft.com/en-us/power-apps/maker/data-platform/import-translated-entity-field-text · https://learn.microsoft.com/en-us/power-apps/maker/data-platform/edit-system-entity-messages · https://learn.microsoft.com/en-us/power-apps/maker/model-driven-apps/change-custom-entity-icons · https://learn.microsoft.com/en-us/power-apps/maker/data-platform/display-custom-icons-instead · https://learn.microsoft.com/en-us/power-apps/maker/data-platform/create-custom-help-pages
- [x] Export translations: .zip com CrmTranslations.xml para editar no Excel, uma coluna por idioma
- [x] Import translations: textos de até 500 caracteres; republicar depois
- [x] Editar mensagem de tabela do sistema: texto próprio e comentário (prévia)
- [x] Ícone de tabela personalizada: SVG, GIF, PNG ou JPG, 16x16, até 10 KB
- [x] Ícone para formulários da tabela: 32x32
- [x] Ícones na lista por valor da coluna: função JavaScript com imagem e dica; não vale em exibição pessoal
- [x] Painel de ajuda próprio: por tabela, formulário, painel, idioma e app
- [x] Editor da ajuda: negrito, itálico, sublinhado, tachado, marcadores, numeração e desfazer
- [x] Seções recolhíveis na ajuda
- [x] Links na ajuda: mesma janela ou nova
- 2ª fase Vídeo e imagem na ajuda por link (conteúdo hospedado na internet)
- [x] Balões e marcas de destaque apontando partes da tela
- [x] Levar páginas de ajuda na solução

## Modelos de documento

Fontes: https://learn.microsoft.com/en-us/power-apps/maker/model-driven-apps/templates-overview · https://learn.microsoft.com/en-us/power-platform/admin/using-word-templates-dynamics-365 · https://learn.microsoft.com/en-us/power-platform/admin/analyze-your-data-with-excel-templates
- [x] Modelo Word: escolher tabela e relações 1:N, N:1 e N:N; baixa .docx com os dados
- [x] Gerar documento Word preenchido a partir da linha
- [x] Limite: até 100 linhas relacionadas por relação
- [x] Modelo Word pessoal ou da organização
- [x] Modelo Excel: escolher tabela e exibição e baixar

## Integração analítica

Fonte: https://learn.microsoft.com/en-us/power-apps/maker/data-platform/azure-synapse-link-data-lake
- 2ª fase Synapse Link: ligar, escolher tabelas, acompanhar, desligar e religar (Azure)

## Atalhos de teclado

Fonte: https://learn.microsoft.com/en-us/power-apps/user/keyboard-shortcuts
- [x] Geral: F2 ativa avisos e janelas suspensas
- [x] Geral: Ctrl+F6 e Ctrl+Shift+F6 percorrem as regiões da página
- [x] Formulário: Ctrl+S salva
- [x] Formulário: Enter executa; Esc cancela ou fecha
- [x] Formulário: Tab e Shift+Tab mudam de coluna; setas mudam de opção; Ctrl+Home vai à região da página
- [x] Lookup: seta para baixo mostra recentes; Enter abre; Esc fecha; setas direita e esquerda mostram ou ocultam detalhes
- [x] E-mail: Alt+0 ajuda; Alt+1 editor; Alt+2 HTML; Alt+3 prévia; Alt+F10 barra; Alt+- recolhe a barra
- [x] E-mail: Ctrl+Z, Shift+Ctrl+Z, Ctrl+B, Ctrl+I e Ctrl+U
- [x] Grade editável: setas movem entre células; Enter desce
- [x] Grade editável: digitar substitui; espaço continua a edição; F2 seleciona o valor
- [x] Grade editável, data: F4 ou Alt+seta para baixo abre o calendário
- [x] Grade editável, lista: espaço abre; setas percorrem; Enter escolhe; Esc cancela
- [x] Grade editável, Sim/Não: espaço alterna; F4 ou Alt+seta para baixo abre a lista
- [x] Grade editável, cabeçalho: espaço abre ordenar e filtrar
- [x] Grade editável: Page Down e Page Up trocam de página
- [x] Painel interativo: Enter ou espaço ativa; Tab muda de elemento; setas mudam de item; Ctrl+Alt+A vai à barra global
- [x] Filtro global: Home e End na árvore; Delete remove o filtro
- [x] Fluxos do painel: Ctrl+F6 e Ctrl+Shift+F6 trocam de fluxo
- [x] Gráfico: setas percorrem os pontos; Enter ou espaço filtra
- [x] Data e hora: Enter, espaço ou seta para baixo abre; Home e End vão às pontas; Esc fecha
- [x] Resultados de busca: setas percorrem resultados e lista de exibições
- [x] Processo de negócio: seta para baixo entra nas colunas; Enter expande o estágio

## Configurações pessoais

Fonte: https://learn.microsoft.com/en-us/power-apps/user/set-personal-options
- [x] Appearance: densidade da tela
- [x] General: painel e aba iniciais
- [x] General: linhas por página, de 25 a 250
- [x] General: modo da localização avançada, simples ou detalhado
- [x] General: fuso horário
- [x] General: moeda padrão
- [x] General: alto contraste
- [x] General: prefixo telefônico do país
- [x] Activities: visão padrão do calendário e horário de trabalho
- [x] Formats: região e formatos de número, moeda, hora e data, com prévia
- [x] Email Templates: criar e editar modelos pessoais
- [x] Email Signatures: criar e editar assinaturas
- 2ª fase Email: outros enviam por mim e rastreio de mensagens (servidor de e-mail)
- 2ª fase Synchronization: filtros e campos do Outlook e Exchange (Exchange)
- 2ª fase Privacy: envio de relatório de erro (envio à Microsoft)

## Configurações do sistema

Fontes: https://learn.microsoft.com/en-us/power-platform/admin/settings-behavior · https://learn.microsoft.com/en-us/power-platform/admin/system-settings-dialog-box-general-tab · https://learn.microsoft.com/en-us/power-platform/admin/system-settings-dialog-box-formats-tab · https://learn.microsoft.com/en-us/power-platform/admin/turn-duplicate-detection-rules-off-whole-organization
- [x] Salvamento automático: 30 segundos após a mudança; ligado por padrão
- [x] Ordem do nome completo: padrão nome e sobrenome
- [x] Casas decimais de preço: padrão 2
- [x] Mostrar moeda por símbolo (padrão) ou código
- [x] Formatos da organização: número, moeda, hora e data, com prévia
- [x] Extensões de anexo bloqueadas
- [x] Limite da localização rápida: aviso acima de 10.000 linhas
- [x] Tabelas da pesquisa por categorias
- [x] Prefixo telefônico padrão do país
- [x] Endereço de ajuda próprio: global ou por tabela, com parâmetros
- [x] Modo aplicativo: sem menus do navegador; desligado por padrão
- [x] Tela de boas-vindas ao entrar
- [ ] Mostrar botão Switch to classic
- 2ª fase Compartilhar linha reatribuída com o dono antigo (vários usuários)
- 2ª fase Canal de atualização: mensal ou semestral (serviço em nuvem)
- 2ª fase Duplicidade: ligar no ambiente e escolher ao criar ou alterar e ao voltar online (ambiente com vários usuários e modo offline)
<!--/inventario-->

## Autoavaliação
Último teste: 203 de 203 comandos acionados, 22 de 22 partes, numa rodada só, repetida em 29/12/2026.

**Nota: 5/10** pela régua da paridade. O que existe funciona e tem teste, mas ainda cobre menos da metade das funções, contando as parciais.

Pior que o original:
- Sem fluxos de processo de negócio, variáveis de ambiente e tabelas de atividade.
- Formulários: sem scripts, sem formulário incorporado, sem calendário e sem controles de terceiros.
- Linha do tempo só tem notas simples e auditoria.
- Solução usa formato próprio (`.sodados`), sem versão nem camadas.
- Regras de negócio: sem tradução das mensagens de erro.
- Gráficos rápidos e resumos em moeda usam sempre R$; o câmbio por registro só aparece no texto do registro.

Diferenças propositais:
- Salvar já vale na hora; não existe a etapa de publicar.
- A moeda do registro é uma escolha do cadastro, não uma pesquisa em outra tabela.
- O desenho das tabelas não apaga nada ao tirar um cartão; excluir a tabela é outro comando, com confirmação.
- O desenho aceita os tipos de coluna e de relação que o original recusa ali.

Bugs conhecidos: nenhum aberto entre os que os testes cobrem.
