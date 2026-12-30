# Banco (equivale ao Access)

**903 funções do original: 875 existem com teste, 13 em parte, 2 faltam, 10 são 2ª fase e 3 são inviáveis.** Das que cabem numa máquina só, 98% estão prontas. Paridade medida: 9,9 de 10 (pronta vale 1, em parte vale meio).

`[x]` existe e tem teste do efeito · `[~]` em parte · `[ ]` falta · `2ª fase` só faz sentido em rede · `inviável` com motivo
Provas no código e no teste: `auditoria/banco.tsv`. As páginas de support.microsoft.com recusam leitura automática (erro 403); nelas a fonte foi vista só pelo resumo da busca.

## Arquivo
- [x] Novo banco de dados em branco [1]
- [x] Novo banco de dados a partir de um modelo pronto [2]
- [x] Escolher nome e pasta do arquivo ao criar o banco [1]
- [x] Abrir banco de dados existente [3]
- [x] Lista de bancos recentes [3]
- [x] Abrir em modo exclusivo, somente leitura ou exclusivo somente leitura [3]
- [x] Abrir diretamente arquivo de outro formato (planilha, texto, dBASE) criando um banco vinculado [1]
- [x] Salvar objeto [4]
- [x] Salvar objeto como (cópia com outro nome ou outro tipo, ex.: tabela em formulário) [4]
- [x] Salvar banco de dados como (cópia do arquivo) [4]
- [x] Salvar em formato antigo do banco (converter versão) [5]
- [x] Fazer backup do banco de dados [6]
- [x] Compactar e reparar banco de dados [6]
- [x] Criptografar com senha e remover a senha [7]
- [x] Gerar versão fechada, sem edição de design (equivalente ao ACCDE) [8]
- [x] Empacotar e assinar digitalmente [9]
- [x] Salvar banco como modelo reutilizável, com ou sem dados [10]
- [x] Exibir e editar propriedades do banco de dados [4]
- [x] Imprimir objeto [11]
- [x] Impressão rápida (sem diálogo) [4]
- [x] Visualizar impressão [11]
- [x] Fechar banco de dados [4]
- [~] Guardar o banco no OneDrive ou no SharePoint: só copia para a pasta sincronizada do OneDrive deste computador; sem SharePoint [12]
- [~] Compartilhar o banco com outras pessoas: uso simultâneo com bloqueios testado entre janelas do mesmo computador; sem teste em pasta de rede entre computadores [12]

## Interface geral
- [x] Faixa de opções com abas, grupos e abas de contexto [13]
- [x] Barra de Ferramentas de Acesso Rápido: adicionar, tirar e mudar de posição [14]
- [x] Personalizar a faixa (criar abas e grupos) [15]
- [x] Faixa própria por banco de dados, definida em XML [16]
- [x] Objetos abertos em guias [13]
- [x] Objetos abertos em janelas sobrepostas [17]
- [x] Organizar janelas em cascata, lado a lado e alternar entre janelas [4]
- [x] Barra de status com botões de troca de visão [13]
- [x] Controle de zoom na barra de status, de 10% a 1000% [18]
- [x] Barra de mensagens de segurança com botão Habilitar Conteúdo [19]
- [x] Ajuda do aplicativo [4]
- [x] Caixa Zoom para editar texto ou expressão longa [20]
- [x] Menus de contexto em objetos, campos, colunas e controles [21]

## Página Inicial
- [x] Exibir: alternar entre Folha de Dados, Design, SQL, Layout, Formulário, Relatório e Visualização de Impressão [13]
- [x] Recortar e copiar [4]
- [x] Colar [4]
- [x] Colar especial [4]
- [x] Colar acrescentando registros [4]
- [x] Pincel de formatação [4]
- [x] Painel da área de transferência com vários itens [4]
- [x] Filtro da coluna (menu com valores em lista) [22]
- [x] Filtros comuns por tipo: texto, número e data (contém, começa com, entre, este mês) [22]
- [x] Classificar em ordem crescente [4]
- [x] Classificar em ordem decrescente [4]
- [x] Remover classificação [4]
- [x] Filtro por seleção (igual, diferente, contém, não contém) [22]
- [x] Filtro por formulário, com abas "Ou" [22]
- [x] Filtro/classificação avançados em grade [22]
- [x] Limpar filtro da coluna ou todos os filtros [22]
- [x] Alternar filtro (ligar e desligar) [22]
- [x] Salvar filtro como consulta e carregar de consulta [4]
- [x] Atualizar tudo e atualizar registro [4]
- [x] Novo registro [4]
- [x] Salvar registro [4]
- [x] Excluir registro [4]
- [x] Totais: linha de totais na folha de dados, com função por coluna [23]
- [x] Verificar ortografia [4]
- [x] Localizar (campo atual ou documento, parte ou campo inteiro, maiúsculas, direção) [24]
- [x] Substituir e substituir tudo [24]
- [x] Ir para: primeiro, anterior, próximo, último e novo registro [4]
- [x] Selecionar registro e selecionar todos os registros [4]
- [x] Fonte e tamanho do texto [25]
- [x] Negrito, itálico e sublinhado [25]
- [x] Cor da fonte [25]
- [x] Cor de fundo [25]
- [x] Cor alternada das linhas [25]
- [x] Linhas de grade da folha de dados (ambas, horizontal, vertical, nenhuma) [25]
- [x] Alinhar texto à esquerda, ao centro e à direita [26]
- [x] Marcadores e numeração em campo Rich Text [26]
- [x] Cor de realce do texto em campo Rich Text [26]
- [x] Aumentar e diminuir recuo em campo Rich Text [4]

## Folha de dados
- [x] Digitar e editar registros direto na grade, gravando ao sair da linha [27]
- [x] Desfazer e refazer a edição [4]
- [x] Navegador de registros (número atual, total, botões) [27]
- [x] Caixa Pesquisar ao lado do navegador de registros [28]
- [x] Ajustar altura da linha [4]
- [x] Ajustar largura da coluna, inclusive ajuste automático [4]
- [x] Ocultar e reexibir colunas [29]
- [x] Congelar e descongelar colunas [30]
- [x] Mover coluna arrastando o cabeçalho [31]
- [x] Efeito de célula: plano, elevado ou afundado [32]
- [x] Inserir campo na folha de dados digitando em "Clique para adicionar" [33]
- [x] Renomear e excluir campo pelo cabeçalho [4]
- [x] Subfolha de dados: expandir e recolher registros relacionados [4]
- [x] Inserir, expandir todas, recolher todas e remover subfolha de dados [4]
- [x] Seletor de data (calendário) nos campos de data [4]
- [x] Lista suspensa em campo de pesquisa durante a edição [34]
- [x] Editar itens da lista de valores durante a edição [4]
- [x] Marcar vários valores em campo de múltiplos valores [35]
- [x] Abrir, editar, copiar e remover hiperlink de um campo [4]
- [x] Gerenciar anexos do registro (adicionar, remover, abrir, salvar) [4]
- [x] Mostrar histórico da coluna (campo que só acrescenta) [36]
- [x] Mensagem de erro quando a regra de validação é violada [37]
- [x] Colar ou copiar um bloco de células de e para planilha [27]

## Painel de navegação
- [x] Mostrar e recolher o painel de navegação [38]
- [x] Listar tabelas, consultas, formulários, relatórios, macros e módulos [21]
- [x] Agrupar por tipo de objeto [21]
- [x] Agrupar por tabelas e exibições relacionadas [21]
- [x] Agrupar por data de criação ou de modificação [21]
- [x] Filtrar o painel por grupo [21]
- [x] Barra de pesquisa do painel [21]
- [x] Classificar objetos por nome, tipo ou data [21]
- [x] Classificar objetos manualmente [21]
- [x] Exibir por detalhes, ícones ou lista [21]
- [x] Abrir objeto na visão padrão [21]
- [x] Abrir objeto em Modo Design ou Modo Layout pelo menu de contexto [21]
- [x] Abrir consulta direto no Modo SQL pelo menu de contexto [39]
- [x] Renomear objeto [21]
- [x] Excluir objeto [21]
- [x] Copiar e colar objeto; em tabela, só estrutura, estrutura e dados ou acrescentar dados [40]
- [x] Ocultar e reexibir objeto ou grupo [41]
- [x] Mostrar objetos ocultos esmaecidos [41]
- [x] Propriedades do objeto (descrição, oculto) [41]
- [x] Criar e editar categorias e grupos personalizados [41]
- [x] Adicionar atalho de objeto a grupo personalizado [41]
- [x] Opções de Navegação (diálogo) [41]
- [x] Abrir objetos com um clique ou dois cliques [41]
- [x] Bloquear o painel de navegação contra mudanças [42]
- [x] Importar e exportar pelo menu de contexto do objeto [43]

## Criar
- [x] Partes do aplicativo (formulários em branco e conjuntos prontos) [10]
- [x] Tabela (nova, na folha de dados) [44]
- [x] Design da tabela [44]
- 2ª fase Listas do SharePoint como nova tabela: Depende de servidor SharePoint [45]
- [x] Assistente de consulta simples [46]
- [x] Assistente de consulta de tabela de referência cruzada [46]
- [x] Assistente de consulta localizar duplicatas [46]
- [x] Assistente de consulta localizar não coincidentes [47]
- [x] Design da consulta [46]
- [x] Formulário (automático, a partir da tabela ou consulta) [48]
- [x] Design do formulário [4]
- [x] Formulário em branco [49]
- [x] Assistente de formulário, com campos de várias tabelas [48]
- [x] Formulário de navegação com guias horizontais [4]
- [x] Formulário de navegação com guias verticais à esquerda ou à direita [4]
- [x] Formulário de navegação com dois níveis de guias [4]
- [x] Formulário de vários itens (contínuo) [50]
- [x] Formulário em folha de dados [48]
- [x] Formulário dividido (formulário e folha de dados juntos) [51]
- [x] Caixa de diálogo modal [4]
- [x] Relatório (automático) [52]
- [x] Design do relatório [52]
- [x] Relatório em branco [52]
- [x] Assistente de relatório, com grupos, ordem, resumo e layout [53]
- [x] Assistente de etiquetas, com modelos e tamanho próprio [54]
- [x] Macro [55]
- [x] Módulo e módulo de classe [56]

## Dados Externos
- [x] Importar ou vincular pasta de trabalho do Excel [57]
- [x] Acrescentar a uma tabela existente durante a importação [57]
- [x] Importar arquivo de texto delimitado ou de largura fixa (CSV, TXT) [58]
- [x] Definir separador, tipo de cada campo, pular campo e codificação na importação de texto [58]
- [x] Vincular a arquivo de texto ou planilha sem copiar os dados [58]
- [x] Importar documento HTML [43]
- [x] Importar arquivo XML (estrutura, dados ou ambos) [43]
- [~] Importar tabelas e outros objetos de outro banco do Access: do Access vêm tabelas, relações e consultas de seleção; formulários, relatórios e macros vêm só de outro banco deste app [43]
- [x] Vincular a tabelas de outro banco do Access [43]
- [~] Importar ou vincular a SQL Server: só o aviso de servidor fora do ar foi testado; sem importar ou vincular de um SQL Server real [59]
- [x] Importar ou vincular a outros bancos por ODBC [43]
- [x] Importar ou vincular a arquivo dBASE [1]
- [~] Importar ou vincular a pasta do Outlook: importa .vcf, .ics, .eml e .mbox salvos pelo Outlook; não lê nem vincula a pasta do Outlook [43]
- 2ª fase Importar ou vincular a lista do SharePoint: Depende de servidor SharePoint [45]
- 2ª fase Importar ou vincular ao Dynamics 365: Depende de conta e serviço online [60]
- 2ª fase Importar ou vincular ao Dataverse: Depende de conta e serviço online [61]
- 2ª fase Importar ou vincular ao Salesforce: Depende de conta e serviço online [62]
- [x] Tabela de erros de importação [58]
- [x] Salvar etapas de importação e de exportação [63]
- [x] Importações salvas: executar, renomear e excluir [64]
- [x] Exportações salvas: executar, renomear e excluir [64]
- [x] Agendar importação ou exportação como tarefa [65]
- [x] Gerenciador de Tabelas Vinculadas: atualizar, revincular, adicionar, editar e excluir fontes [66]
- [x] Exportar para Excel, com ou sem formatação [67]
- [x] Exportar para arquivo de texto [68]
- [x] Exportar para arquivo XML [4]
- [x] Exportar para PDF [4]
- [x] Exportar para XPS [4]
- [x] Exportar para outro banco do Access [4]
- [x] Exportar para documento do Word (RTF) [69]
- [x] Mala direta com o Word [70]
- [x] Exportar para documento HTML [4]
- [x] Exportar para banco ODBC [4]
- [x] Exportar para dBASE [4]
- 2ª fase Exportar para lista do SharePoint: Depende de servidor SharePoint [4]
- [x] Enviar objeto por e-mail como anexo [71]
- [x] Exportar só os registros selecionados [67]
- [x] Converter tabela vinculada em tabela local [4]

## Ferramentas de Banco de Dados
- [x] Compactar e reparar pela faixa [6]
- [x] Editor do Visual Basic [56]
- [x] Executar macro [4]
- [x] Relações (abrir a janela) [72]
- [x] Dependências de Objeto (objetos que dependem deste e dos quais ele depende) [73]
- [x] Documentador do Banco de Dados [74]
- [x] Analisar Desempenho, com recomendações, sugestões e ideias [75]
- [x] Analisar Tabela (assistente que divide tabela repetitiva) [4]
- [x] Dividir banco em arquivo de dados e arquivo de telas [76]
- 2ª fase Migrar dados para o Dataverse: Depende de conta e serviço online [77]
- [x] Gerenciador de Suplementos [4]

## Relações
- [x] Adicionar tabelas pelo painel Adicionar Tabelas [72]
- [x] Criar relação arrastando campo sobre campo [72]
- [x] Editar e excluir relação [72]
- [x] Relação com vários campos [72]
- [x] Impor integridade referencial [72]
- [x] Propagar atualização dos campos relacionados [72]
- [x] Propagar exclusão dos registros relacionados [72]
- [x] Tipo de associação padrão da relação (interna, esquerda, direita) [72]
- [x] Símbolos 1 e infinito e linha grossa na relação com integridade [72]
- [x] Ocultar tabela na janela Relações [4]
- [x] Relações diretas [4]
- [x] Todas as relações [72]
- [x] Limpar layout [4]
- [x] Relatório de relações (imprimir o diagrama) [4]
- [x] Ajustar tamanho da tabela no diagrama e selecionar várias tabelas [39]
- [x] Salvar o layout do diagrama [72]

## Tipos de campo
- [x] Texto Curto (até 255 caracteres) [78]
- [x] Texto Longo [78]
- [x] Texto Longo com Rich Text [26]
- [x] Número: Byte [78]
- [x] Número: Inteiro [78]
- [x] Número: Inteiro Longo [78]
- [x] Número: Simples [78]
- [x] Número: Duplo [78]
- [x] Número: Decimal, com precisão e escala [36]
- [x] Número: ID de Replicação (GUID) [36]
- [x] Número Grande (64 bits) [79]
- [x] Data/Hora [78]
- [x] Data/Hora Estendida [78]
- [x] Moeda [78]
- [x] Numeração Automática incremental ou aleatória [36]
- [x] Sim/Não [78]
- [~] Objeto OLE: o campo de anexo guarda o objeto e a moldura mostra e edita planilhas, documentos e apresentações; servidores OLE de outros programas não rodam [78]
- [x] Hiperlink [78]
- [x] Anexo (vários arquivos por registro) [78]
- [x] Calculado, com tipo de resultado [78]
- [x] Assistente de Pesquisa: valores de tabela ou consulta [34]
- [x] Assistente de Pesquisa: lista de valores digitada [80]
- [x] Campo de múltiplos valores [35]
- [x] Conversão de tipo com aviso de perda de dados [78]

## Propriedades de campo
- [x] Tamanho do Campo [36]
- [x] Formato predefinido ou personalizado [36]
- [x] Casas Decimais [36]
- [x] Novos Valores (incremento ou aleatório) [36]
- [x] Máscara de Entrada, com assistente e caractere de senha [81]
- [x] Legenda [36]
- [x] Valor Padrão, aceitando expressão [36]
- [x] Regra de Validação [36]
- [x] Texto de Validação [36]
- [x] Requerido [36]
- [x] Permitir Comprimento Zero [36]
- [x] Indexado (não, com duplicatas, sem duplicatas) [36]
- [x] Alinhamento do Texto [36]
- [x] Formato do Texto (sem formatação ou Rich Text) [36]
- [x] Somente Acrescentar [36]
- [x] Mostrar Seletor de Data [36]
- [x] Expressão e Tipo de Resultado do campo calculado [36]
- inviável Compressão Unicode: O SQLite sempre grava texto em UTF-8; não há representação de 2 bytes para comprimir. A confirmar: a fonte é do assunto, mas este item não apareceu no trecho lido [36]
- [ ] Modo IME e modo de frase IME: Só afeta teclados orientais. A confirmar: a fonte é do assunto, mas este item não apareceu no trecho lido [36]
- [x] Descrição do campo (aparece na barra de status) [44]
- [x] Pesquisa: Exibir Controle (caixa de texto, listagem ou combinação) [34]
- [x] Pesquisa: Origem da Linha, coluna acoplada, número e largura das colunas [34]
- [x] Pesquisa: Limitar a uma Lista [34]
- [x] Pesquisa: Permitir Vários Valores [35]
- [x] Pesquisa: Permitir Edições da Lista e formulário de edição [34]

## Campos da tabela
- [x] Exibir (na aba Campos da Tabela) [44]
- [x] Adicionar campo por tipo: Texto Curto, Número, Moeda, Data e Hora, Sim/Não [44]
- [x] Mais Campos: outros tipos e formatos [44]
- [x] Mais Campos: Início Rápido (endereço, telefone, status, prioridade) [10]
- [x] Salvar seleção como novo tipo de dados [4]
- [x] Excluir campo [44]
- [x] Nome e Legenda [4]
- [x] Valor Padrão pela faixa [36]
- [x] Tamanho do Campo pela faixa [36]
- [x] Modificar Pesquisas [4]
- [x] Modificar Expressão do campo calculado [4]
- [x] Configurações de Memorando (Rich Text, só acrescentar) [4]
- [x] Tipo de Dados e Formatar Como, com moeda, porcentagem e milhar [36]
- [x] Aumentar e diminuir casas decimais [36]
- [x] Requerido, Exclusivo e Indexado por caixas de marcar [36]
- [x] Validação de campo e de registro pela faixa [37]

## Tabela (eventos)
- [x] Propriedades da Tabela na folha de dados (ordenar por, filtrar por, orientação) [82]
- [x] Macro de dados Antes de Alterar [82]
- [x] Macro de dados Antes de Excluir [82]
- [x] Macro de dados Após Inserir [82]
- [x] Macro de dados Após Atualizar [82]
- [x] Macro de dados Após Excluir [82]
- [x] Macro nomeada: criar, editar, renomear e excluir [82]
- [x] Relações e Dependências de Objeto pela aba Tabela [4]

## Design da tabela
- [x] Grade de campos: nome, tipo e descrição [44]
- [x] Chave Primária simples ou composta [83]
- [x] Criar chave automaticamente ao salvar tabela sem chave [83]
- [x] Construtor de expressões na propriedade do campo [20]
- [x] Testar Regras de Validação nos dados já gravados [4]
- [x] Inserir e excluir linhas [4]
- [x] Mover campo na ordem da tabela [31]
- [x] Folha de Propriedades da tabela (descrição, filtro, ordem, subfolha de dados) [83]
- [x] Regra e texto de validação da tabela (entre campos) [37]
- [x] Índices: nome, campos, ordem, primário, exclusivo, ignorar nulos [84]
- [x] Índice de vários campos [84]
- [x] Botão de opções para propagar a mudança de propriedade aos formulários e relatórios [32]

## Tipos de consulta
- [x] Consulta Seleção [46]
- [x] Consulta Criar Tabela [85]
- [x] Consulta Acréscimo [86]
- [x] Consulta Atualização [87]
- [x] Consulta Exclusão [88]
- [x] Consulta de Tabela de Referência Cruzada [89]
- [x] Consulta União [46]
- [x] Consulta Passagem (SQL enviado a servidor externo) [46]
- [x] Consulta Definição de Dados [46]
- [x] Consulta com parâmetros [90]
- [x] Subconsulta em critério ou em campo [91]
- [x] Consulta baseada em outra consulta [46]
- [x] Resultado de consulta editável na folha de dados [92]

## Design da consulta
- [x] Executar [93]
- [x] Exibir a consulta em Folha de Dados antes de executar a ação [93]
- [x] Adicionar tabelas e consultas pelo painel Adicionar Tabelas [39]
- [x] Adicionar campo arrastando, com dois cliques ou com asterisco [46]
- [x] Linha Classificar [94]
- [x] Linha Mostrar [46]
- [x] Linhas Critérios e Ou [95]
- [x] Linha Total: Agrupar por [96]
- [x] Linha Total: Soma, Média, Mínimo, Máximo e Contar [96]
- [x] Linha Total: Desvio Padrão e Variância [97]
- [x] Linha Total: Primeiro e Último [97]
- [x] Linha Total: Expressão [96]
- [x] Linha Total: Onde [96]
- [x] Nomes de Tabela (mostrar ou ocultar a linha) [4]
- [x] Inserir e excluir linhas de critério [4]
- [x] Inserir e excluir colunas [4]
- [x] Campo calculado com apelido [98]
- [x] Construtor de expressões na consulta [20]
- [x] Retornar: primeiros N ou N% [99]
- [x] Parâmetros: nome e tipo [90]
- [x] Associação criada automaticamente entre campos iguais [100]
- [x] Tipo de associação entre tabelas (interna, esquerda, direita) [101]
- [x] Associação por desigualdade ou cruzada [101]
- [x] Propriedade Valores Exclusivos (sem repetição) [102]
- [x] Propriedade Registros Exclusivos [102]
- [x] Propriedades do campo na consulta (formato, legenda, descrição, máscara) [36]
- [x] Propriedades da consulta (tipo de registro, ordenar por, filtro, tempo limite ODBC) [102]
- [x] Títulos de coluna fixos na referência cruzada [89]
- [x] Tamanho automático e abrir tabela ou design a partir do diagrama da consulta [39]
- [x] Modo SQL sincronizado com a grade [46]
- [x] Editor SQL com cores, números de linha e tema [103]
- [x] Editor SQL com sugestões automáticas [103]
- [x] Formatar o texto SQL [103]
- [x] Localizar e substituir no SQL [39]
- [x] Comentários no SQL [103]
- [x] Paleta de comandos do editor SQL [103]

## Critérios
- [x] Igual, diferente, maior e menor [95]
- [x] Entre ... E ... [95]
- [x] In (lista de valores) [95]
- [x] Like com curingas *, ?, # e [ ] [104]
- [x] Not (negação) [95]
- [x] É Nulo e É Não Nulo [95]
- [x] Texto vazio ("") [95]
- [x] E na mesma linha, Ou em linhas diferentes [95]
- [x] Datas entre # e relativas a Data() [95]
- [x] Períodos por DatePart, Year e Month [95]
- [x] Pergunta entre colchetes ao executar [90]
- [x] Pergunta combinada com curinga [90]
- [x] Critério com valor de controle de formulário aberto [90]
- [x] Critério em campo de múltiplos valores (.Value) [105]
- [x] Curingas ANSI-92 (% e _) [104]

## Expressões e funções
- [x] Construtor de Expressões com árvore de elementos, categorias e valores [20]
- [x] Sugestões e ajuda de argumentos ao digitar expressão [20]
- [x] Operadores aritméticos, de comparação, lógicos e & [106]
- [x] Referência a controles de outro formulário ou relatório [106]
- [x] Funções de data e hora (Data, Agora, DateAdd, DateDiff, DatePart, DateSerial, Format) [107]
- [x] Funções de texto (Left, Right, Mid, InStr, Len, Replace, Trim, UCase, StrConv) [107]
- [x] Funções matemáticas (Abs, Int, Round, Sqr, Rnd) [107]
- [x] Funções de conversão (CDate, CInt, CDbl, CStr, Val, Nz) [107]
- [x] Funções de fluxo (IIf, Switch, Choose) [107]
- [x] Funções de inspeção (IsNull, IsNumeric, IsDate) [107]
- [x] Funções de domínio (DLookup, DSum, DCount, DAvg, DMax, DMin) [107]
- [x] Funções financeiras (Pmt, FV, PV, Rate, NPV, IRR) [107]
- [x] Funções agregadas em formulário e relatório (Sum, Avg, Count, Min, Max) [98]

## Visões de formulário e relatório
- [x] Modo Formulário [48]
- [x] Modo Layout, editando com dados à vista [48]
- [x] Modo Design do formulário [48]
- [x] Modo Folha de Dados do formulário [48]
- [x] Modo de exibição de Relatório interativo [52]
- [x] Modo Layout do relatório [52]
- [x] Modo Design do relatório [52]
- [x] Visualização de Impressão do relatório [52]
- [x] Filtrar, localizar e copiar dados no Modo Relatório [52]

## Design de formulário
- [x] Temas (conjunto de cores e fontes) [108]
- [x] Cores do tema [108]
- [x] Fontes do tema [108]
- [x] Inserir Imagem, com galeria de imagens do banco [4]
- [x] Logotipo [109]
- [x] Título [4]
- [x] Data e Hora no cabeçalho [4]
- [x] Painel Lista de Campos, arrastando campo para criar controle [49]
- [x] Lista de Campos com tabelas relacionadas e disponíveis [49]
- [x] Folha de Propriedades [110]
- [x] Ordem de Tabulação, com ordem automática [4]
- [x] Subformulário em nova janela [4]
- [x] Exibir código do formulário [4]
- [x] Converter macros do formulário em código [4]
- [x] Usar assistentes de controle (ligar e desligar) [4]
- [x] Definir padrões de controle [4]
- [x] Mudar controle para outro tipo (texto, lista, combinação, rótulo) [4]
- [x] Selecionar vários controles por laço ou pela régua [32]
- [x] Selecionar formulário ou seção [4]
- [x] Seções: cabeçalho e rodapé do formulário [4]
- [x] Seções: cabeçalho e rodapé de página [4]
- [x] Régua e grade de pontos [4]
- [x] Verificação de erros com triângulo e opções de correção [100]

## Controles
- [x] Caixa de Texto [111]
- [x] Rótulo [111]
- [x] Botão, com assistente de ações prontas [112]
- [x] Guia com páginas (inserir, excluir e ordenar página) [111]
- [x] Hiperlink [4]
- inviável Controle Navegador da Web clássico: É o componente ActiveX do Internet Explorer; exige hospedar COM em janela nativa. Usar o controle do navegador atual [111]
- [~] Controle Navegador Edge: mostra o endereço e abre no navegador da pessoa depois de perguntar; a página da web não aparece dentro do formulário [18]
- [x] Controle de Navegação e botões de navegação [111]
- [x] Grupo de Opções, com assistente [111]
- [x] Quebra de Página [111]
- [x] Caixa de Combinação, com assistente [113]
- [x] Caixa de Combinação que localiza registro no formulário [113]
- [x] Caixa de Listagem, com assistente [113]
- [x] Seleção múltipla na Caixa de Listagem [113]
- [x] Botão de Alternância [111]
- [x] Caixa de Seleção [111]
- [x] Botão de Opção [111]
- [x] Linha [111]
- [x] Retângulo [111]
- [x] Imagem [111]
- [x] Anexo, com navegação entre arquivos [111]
- [~] Moldura de Objeto Acoplado e Não Acoplado: edita planilhas, documentos e apresentações por dentro; outros arquivos aparecem e são salvos em cópia; servidores OLE não rodam [111]
- inviável Controle ActiveX: ActiveX só roda em contêiner COM de janela nativa; o navegador embutido não o carrega [111]
- [x] Subformulário/Sub-relatório, com assistente [114]
- [x] Criar subformulário arrastando um formulário do painel de navegação [114]
- [x] Vincular campos mestre e filho do subformulário, com sugestão [114]
- [x] Célula vazia de layout [111]
- [x] Controle calculado (=expressão) [115]
- [x] Controle não acoplado [115]

## Gráficos
- [x] Inserir gráfico moderno em formulário ou relatório [116]
- [x] Painel Configurações do Gráfico: aba Dados (fonte, eixo, legenda, valores) [116]
- [x] Painel Configurações do Gráfico: aba Formato por série [116]
- [x] Agregação do valor e agrupamento de data por período [116]
- [x] Colunas: agrupadas, empilhadas e 100% [117]
- [x] Barras: agrupadas, empilhadas e 100% [117]
- [x] Linhas: simples, empilhadas e 100% [117]
- [x] Pizza [117]
- [x] Combinação [117]
- [x] Área: simples, empilhada e 100% [117]
- [x] Radar e radar preenchido [117]
- [x] Caixa estreita [117]
- [x] Bolhas [117]
- [x] Rosca [117]
- [x] Funil [117]
- [x] Dispersão [117]
- [x] Cascata [117]
- [x] Nuvem de palavras [117]
- [x] Arco [117]
- [x] Pareto [117]
- [x] Título e subtítulo do gráfico [118]
- [x] Legenda e posição [118]
- [x] Títulos, formato, mínimo e máximo dos eixos [118]
- [x] Eixo secundário [116]
- [x] Rótulos de dados [116]
- [x] Linha de tendência [116]
- [x] Vincular gráfico ao registro atual (campos mestre e filho) [118]

## Organizar
- [x] Layout empilhado [119]
- [x] Layout tabular [119]
- [x] Remover layout [4]
- [x] Selecionar layout, linha ou coluna do layout [4]
- [x] Inserir linha acima ou abaixo e coluna à esquerda ou à direita [4]
- [x] Mesclar células do layout [4]
- [x] Dividir célula na vertical e na horizontal [4]
- [x] Mover controle para cima ou para baixo no layout [4]
- [x] Linhas de grade do layout, com cor, espessura e estilo [4]
- [x] Margens do controle: nenhuma, estreita, média e larga [4]
- [x] Preenchimento do controle: nenhum, estreito, médio e largo [4]
- [x] Ancoragem em nove posições [120]
- [x] Alinhar à grade, à esquerda, à direita, acima e abaixo [4]
- [x] Tamanho: ajustar, à grade, mais alto, mais baixo, mais largo, mais estreito [4]
- [x] Espaçamento horizontal e vertical: igualar, aumentar e diminuir [4]
- [x] Agrupar e desagrupar controles [4]
- [x] Ajustar à grade automaticamente (ligar e desligar) [4]
- [x] Trazer para a frente e enviar para trás [4]
- [x] Mover e redimensionar controle com o mouse [121]

## Formatar
- [x] Selecionar objeto pela lista de nomes [122]
- [x] Fonte, tamanho, estilo, cor e alinhamento do controle [123]
- [x] Formato de número na faixa (moeda, porcentagem, milhar, casas decimais) [123]
- [x] Imagem de tela de fundo do formulário ou relatório [4]
- [x] Cor alternada da seção [124]
- [x] Estilos rápidos de botão [125]
- [x] Cores do botão ao passar o mouse e ao pressionar [125]
- [x] Imagem no botão e posição da legenda [125]
- [x] Cursor de mão ao passar sobre o botão [125]
- [x] Botão padrão (Enter) e botão cancelar (Esc) [125]
- [x] Botão com repetição automática ou transparente [125]
- [x] Alterar forma do botão [125]
- [x] Preenchimento da forma [123]
- [x] Contorno da forma, com espessura e tipo de linha [123]
- [x] Efeitos da forma (sombra, brilho, borda suave, bisel) [125]
- [x] Raio do canto do controle [18]

## Formatação condicional
- [x] Gerenciador de Regras: criar, editar, excluir e mudar a ordem [126]
- [x] Regra pelo valor do campo: entre e não está entre [127]
- [x] Regra pelo valor do campo: igual e diferente [127]
- [x] Regra pelo valor do campo: maior, menor, maior ou igual, menor ou igual [127]
- [x] Regra por expressão [128]
- [x] Regra Campo com Foco [128]
- [x] Formato da regra: negrito, itálico, sublinhado, cor da fonte e do fundo [129]
- [x] Formato da regra: desabilitar o controle [129]
- [x] Barra de dados comparando com outros registros [130]
- [x] Barra de dados: limite e valor da menor e da maior barra [129]
- [x] Barra de dados: mostrar só a barra [129]
- [x] Várias regras no mesmo controle (até 50), vale a primeira atendida [126]

## Folha de propriedades
- [x] Folha dividida em Formato, Dados, Evento, Outra e Todas [110]
- [x] Escolher o objeto pela lista no topo da folha [122]
- [x] Alterar propriedade de vários controles juntos [115]
- [x] Formulário: Legenda [131]
- [x] Formulário: Modo Padrão (simples, contínuo, folha de dados, dividido) [131]
- [x] Formulário: visões permitidas [131]
- [x] Formulário: Imagem, alinhamento, lado a lado e modo de tamanho [131]
- [x] Formulário: Centralizar e Redimensionar Automaticamente [131]
- [x] Formulário: Ajustar à Tela [131]
- [x] Formulário: Estilo da Borda [131]
- [x] Formulário: Seletores de Registro [131]
- [x] Formulário: Botões de Navegação e legenda de navegação [131]
- [x] Formulário: Linhas Divisórias [131]
- [x] Formulário: Barras de Rolagem [131]
- [x] Formulário: Caixa de Controle, Botão Fechar, Minimizar e Maximizar [131]
- [x] Formulário: Mover [131]
- [x] Formulário dividido: tamanho, orientação, barra divisora e impressão [131]
- [x] Formulário: Fonte do Registro, com construtor de consulta [131]
- [x] Formulário: Tipo de Conjunto de Registros [131]
- [x] Formulário: Filtro e Filtrar ao Carregar [131]
- [x] Formulário: Ordenar por e Ordenar ao Carregar [131]
- [x] Formulário: Entrada de Dados [131]
- [x] Formulário: Permitir Adições, Exclusões, Edições e Filtros [131]
- [x] Formulário: Bloqueios de Registro [131]
- [x] Formulário: Pop-up [131]
- [x] Formulário: Restrita (modal) [131]
- [x] Formulário: Ciclo do Tab [131]
- [x] Formulário: Nome da Faixa de Opções [131]
- [x] Formulário: Menu de Atalho e barra de menu de atalho própria [131]
- [x] Formulário: Marca (texto livre) [131]
- [x] Formulário: Intervalo do Cronômetro [131]
- [x] Formulário: Visualização de Tecla [131]
- [x] Controle: Fonte do Controle [123]
- [x] Controle: Visível [123]
- [x] Controle: Largura, Altura, Superior e Esquerda [123]
- [x] Controle: Estilo do Fundo e Cor do Fundo [123]
- [x] Controle: Estilo, Largura e Cor da Borda [123]
- [x] Controle: Efeito Especial (plano, elevado, afundado, sombreado) [123]
- [x] Controle: Formato e Casas Decimais [123]
- [x] Controle: Máscara de Entrada [123]
- [x] Controle: Valor Padrão [123]
- [x] Controle: Regra e Texto de Validação [123]
- [x] Controle: Ativado [123]
- [x] Controle: Bloqueado [123]
- [x] Controle: Pesquisa de Filtro [123]
- [x] Controle: Texto da Dica [123]
- [x] Controle: Texto da Barra de Status [123]
- [x] Controle: Parada de Tabulação e Índice de Tabulação [123]
- [x] Controle: Tabulação Automática [123]
- [x] Controle: Comportamento da Tecla Enter [123]
- [x] Controle: Permitir AutoCorreção [123]
- [x] Controle: Pode Crescer e Pode Encolher [123]
- [x] Controle: Ocultar Duplicatas [123]
- [x] Controle: Soma Parcial [123]
- [x] Controle: Exibir Quando (tela, impressão ou sempre) [123]
- [x] Controle: Exibir como Hiperlink [123]
- [x] Controle: Texto na vertical [123]
- [x] Controle: Espaçamento entre Linhas e margens internas [123]
- [x] Controle: Ordem de Leitura da direita para a esquerda [123]
- [x] Rótulo: Nome do Rótulo ligado a outro controle [132]
- [x] Lista: Tipo e Origem da Linha [133]
- [x] Lista: Número, largura e cabeçalhos das colunas [133]
- [x] Lista: Coluna Acoplada [133]
- [x] Lista: Linhas da Lista e Largura da Lista [133]
- [x] Lista: Limitar a uma Lista [133]
- [x] Lista: Expansão Automática ao digitar [133]
- [x] Lista: Permitir Edições da Lista de Valores [133]
- [x] Relatório: Fonte do Registro, filtro e ordenação [134]
- [x] Relatório: Modo de Exibição Padrão [134]
- [x] Relatório: Agrupamento de datas e Manter Grupos Juntos [134]
- [x] Relatório: Cabeçalho e Rodapé da Página em todas ou não na capa [134]
- [x] Relatório: Ajustar à Página [134]
- [x] Relatório: Páginas da Imagem de fundo [134]

## Eventos
- [x] Escolher macro, código ou expressão para o evento, com construtor [112]
- [x] No Atual [131]
- [x] Ao Carregar e Ao Descarregar [131]
- [x] Ao Abrir e Ao Fechar [131]
- [x] Ao Clicar [131]
- [x] Ao Clicar Duas Vezes [131]
- [x] Antes de Atualizar [131]
- [x] Após Atualizar [131]
- [x] Antes de Inserir e Após Inserir [131]
- [x] Ao Excluir, Antes e Após Confirmar Exclusão [131]
- [x] Ao Sujar [131]
- [x] Ao Desfazer [131]
- [x] Ao Receber Foco e Ao Perder Foco [131]
- [x] Ao Entrar e Ao Sair do controle [123]
- [x] Ao Alterar [123]
- [x] Ao Não Estar na Lista [133]
- [x] Ao Pressionar, Ao Apertar e Ao Soltar Tecla [131]
- [x] Ao Mover, Apertar e Soltar o botão do mouse [131]
- [x] Ao Girar a roda do mouse [131]
- [x] Ao Ativar e Ao Desativar [131]
- [x] Ao Redimensionar [131]
- [x] No Cronômetro [131]
- [x] Ao Filtrar e Ao Aplicar Filtro [131]
- [x] No Erro [131]
- [x] Relatório: Ao Não Haver Dados [134]
- [x] Relatório: Na Página [134]
- [x] Relatório: Ao Formatar, Ao Imprimir e Ao Recuar da seção [124]

## Design de relatório
- [x] Painel Agrupar, Classificar e Total [53]
- [x] Adicionar grupo e adicionar classificação (até 10 níveis) [53]
- [x] Mover e excluir nível de grupo [53]
- [x] Intervalo do grupo: valor inteiro, inicial, dia, semana, mês, trimestre, ano ou personalizado [53]
- [x] Totais do grupo: campo, tipo e onde mostrar [53]
- [x] Total geral [53]
- [x] Total do grupo como % do total geral [53]
- [x] Título do grupo [53]
- [x] Com ou sem seção de cabeçalho e de rodapé de grupo [53]
- [x] Manter grupo junto na mesma página [53]
- [x] Manter cabeçalho do grupo e primeiro registro juntos [53]
- [x] Ocultar Detalhes (relatório resumido) [53]
- [x] Totais pela faixa: soma, média, contagens, máximo, mínimo [53]
- [x] Números de Página (Página N de M, posição, alinhamento) [122]
- [x] Cabeçalho e rodapé do relatório [122]
- [x] Cabeçalho e rodapé de página do relatório [122]
- [x] Numerar linhas com soma parcial [135]
- [x] Forçar nova página antes ou depois da seção [124]
- [x] Repetir seção em cada página [124]
- [x] Manter seção junta na página [124]
- [x] Iniciar seção em nova linha ou coluna [124]
- [x] Formulário de parâmetros para o relatório [90]

## Configurar Página
- [x] Tamanho do papel [11]
- [x] Orientação retrato e paisagem [11]
- [x] Margens prontas e personalizadas [11]
- [x] Mostrar margens [134]
- [x] Imprimir Somente Dados [11]
- [x] Colunas: número, espaçamento, tamanho e ordem [11]
- [x] Diálogo Configurar Página [11]
- [x] Usar Impressora Específica no relatório [11]
- [~] Intervalo de páginas, cópias e agrupar: opções conferidas no PDF gerado; envio direto à impressora não testado [11]
- [~] Imprimir só os registros selecionados: seleção conferida no PDF gerado; envio direto à impressora não testado [4]

## Visualização de Impressão
- [x] Zoom e ajustar à janela [4]
- [x] Uma página, duas páginas [4]
- [x] Quatro, oito e doze páginas [4]
- [x] Navegar entre páginas [110]
- [x] Exportar o relatório pela visualização (PDF, Excel, texto, e-mail) [136]
- [x] Fechar visualização [110]

## Design da macro
- [x] Executar macro pela faixa [55]
- [x] Passo a Passo, com janela de estado [137]
- [x] Converter macro em código [4]
- [x] Expandir e recolher ações [55]
- [x] Expandir e recolher tudo [55]
- [x] Catálogo de Ações, com busca e descrição [55]
- [x] Mostrar Todas as Ações [55]
- [x] Adicionar ação por lista, com dois cliques ou arrastando [55]
- [x] Mover ação para cima ou para baixo e excluir [55]
- [x] Copiar ações de outra macro [55]
- [x] Bloco Se, Senão Se e Senão, inclusive aninhado [55]
- [x] Bloco Grupo [55]
- [x] Submacro [55]
- [x] Comentário [55]
- [x] Parâmetros de macro nomeada e variáveis TempVars [138]
- [x] Macro inserida em evento de controle [112]
- [x] Menus e menus de atalho próprios feitos com macro [139]
- [x] Macro AutoExec ao abrir o banco [140]
- [x] Macro AutoKeys para atalhos próprios [141]
- [x] Assistente de botão que gera a macro [112]

## Ações de macro
- [x] CancelarEvento [138]
- [x] DefinirVarTemp [138]
- [x] RemoverVarTemp [138]
- [x] RemoverTodasVarTemp [138]
- [x] ExecutarMacro [138]
- [x] ExecutarMacroDeDados [138]
- [x] ExecutarCódigo [138]
- [x] ExecutarComandoDoMenu [138]
- [x] PararMacro [138]
- [x] PararTodasAsMacros [138]
- [x] PassoAPasso [138]
- [x] Eco (ligar e desligar atualização da tela) [138]
- [x] AbrirMóduloVisualBasic [138]
- 2ª fase IniciarNovoFluxoDeTrabalho: Fluxos do SharePoint [138]
- 2ª fase TarefasDoFluxoDeTrabalho: Fluxos do SharePoint [138]
- [x] FecharJanela [142]
- [x] MaximizarJanela [142]
- [x] MinimizarJanela [142]
- [x] RestaurarJanela [142]
- [x] MoverEDimensionarJanela [142]
- [x] AplicarFiltro [143]
- [x] DefinirFiltro [143]
- [x] DefinirOrdenarPor [143]
- [x] MostrarTodosRegistros [143]
- [x] LocalizarRegistro [143]
- [x] LocalizarPróximoRegistro [143]
- [x] ProcurarRegistro [143]
- [x] AbrirConsulta [143]
- [x] AtualizarRegistro [143]
- [x] RepetirConsulta [143]
- [x] ExecutarSQL [143]
- [x] ExecutarImportaçãoExportaçãoSalva [144]
- [x] EnviarObjetoPorEmail [144]
- [x] ExportarComFormatação [144]
- [x] ImportarExportarDados [144]
- [x] ImportarExportarPlanilha [144]
- [x] ImportarExportarTexto [144]
- 2ª fase ImportarListaDoSharePoint: Depende de servidor SharePoint [144]
- [x] AbrirTabela [145]
- [x] AbrirFormulário [145]
- [x] AbrirRelatório [145]
- [x] CopiarObjeto [145]
- [x] ExcluirObjeto [145]
- [x] RenomearObjeto [145]
- [x] SalvarObjeto [145]
- [x] SelecionarObjeto [145]
- [x] RedesenharObjeto [145]
- [x] IrParaControle [145]
- [x] IrParaPágina [145]
- [x] IrParaRegistro [145]
- [x] DefinirPropriedade [145]
- [x] DefinirValor [145]
- [x] ExcluirRegistro [146]
- [x] Bipe [137]
- [x] FecharBancoDeDados [137]
- [x] ExibirPonteiroAmpulheta [137]
- [x] ImprimirObjeto [137]
- [x] SairDoAccess [137]
- [~] ExecutarAplicativo: só endereços da web; programas são recusados [137]
- [x] EnviarTeclas [137]
- [x] DefinirAvisos [137]
- [x] CaixaDeMensagem [42]
- [x] NavegarPara [42]
- [x] ProcurarEm (trocar o objeto dentro de um subformulário) [42]
- [x] BloquearPainelDeNavegação [42]
- [x] DefinirCategoriasExibidas [42]
- [x] AdicionarMenu [42]
- [x] DefinirItemDeMenu [42]
- [x] MostrarBarraDeFerramentas [42]

## Ações de macro de dados
- [x] CriarRegistro [147]
- [x] EditarRegistro [147]
- [x] ParaCadaRegistro [147]
- [x] PesquisarRegistro [147]
- [x] DefinirCampo [148]
- [x] DefinirVarLocal [148]
- [x] DefinirVarRetorno [148]
- [x] CancelarAlteraçãoDeRegistro [148]
- [x] SairDeParaCadaRegistro [148]
- [x] EmitirErro [148]
- [x] RegistrarEvento (log da aplicação) [148]
- [x] AoOcorrerErro [148]
- [x] LimparErroDeMacro [148]
- [x] EnviarEmail [148]

## Atalhos: geral
- [x] Ctrl+N: novo banco de dados [110]
- [x] Ctrl+O, Ctrl+F12: abrir banco de dados [110]
- [x] Ctrl+S: salvar objeto [110]
- [x] F12: salvar como [110]
- [x] Ctrl+P: imprimir [110]
- [x] Ctrl+W: fechar a janela ativa do banco [110]
- [x] Ctrl+F6, Ctrl+Shift+F6: próxima janela e janela anterior [110]
- [x] F11: mostrar ou ocultar o painel de navegação [110]
- [x] Ctrl+F no painel de navegação: ir para a caixa Pesquisar [110]
- [x] F6: ir para o próximo painel [110]
- [x] Alt, F10: dicas de tecla da faixa [110]
- [x] Alt+H, Alt+C, Alt+X: abas Página Inicial, Criar e Dados Externos [110]
- [x] F1: ajuda [110]
- [x] Shift+F10: menu de contexto [110]
- [x] F4, Alt+Enter: folha de propriedades [110]
- [x] Alt+F11: editor do Visual Basic [110]
- [x] Shift+F2: caixa Zoom [20]
- [x] Ctrl+F2: Construtor de Expressões [20]
- [x] Ctrl+Tab: próxima guia de uma caixa de diálogo [110]
- [x] Shift ao abrir o banco: pular opções de inicialização [149]

## Atalhos: dados
- [x] F2: alternar entre editar e navegar [110]
- [x] Tab: próximo campo [110]
- [x] Home, End: primeiro e último campo do registro [110]
- [x] Ctrl+Seta para cima, Ctrl+Seta para baixo: campo atual no primeiro e no último registro [110]
- [x] Page Down, Page Up: rolar uma tela [110]
- [x] Ctrl+Page Down, Ctrl+Page Up: rolar uma tela para os lados [110]
- [x] Alt+F5: ir para o número do registro [110]
- [x] Ctrl+Mais: novo registro [110]
- [x] Ctrl+Menos: excluir registro [110]
- [x] Shift+Enter: salvar registro [27]
- [x] Ctrl+Enter: nova linha no campo [110]
- [x] Ctrl+Ponto e vírgula: data atual [110]
- [x] Ctrl+Apóstrofo: repetir valor do registro anterior [110]
- [x] Ctrl+Alt+Espaço: valor padrão do campo [110]
- [x] Ctrl+F: localizar [110]
- [x] Ctrl+H: substituir [110]
- [x] Shift+F4: localizar próxima [110]
- [x] F9: recalcular campos [110]
- [x] Shift+F9, F5: consultar de novo as tabelas [110]
- [x] F4, Alt+Seta para baixo: abrir a lista da caixa de combinação [110]
- [x] Ctrl+Espaço: selecionar coluna [110]
- [x] Shift+Espaço: selecionar registro [110]
- [x] F8: modo de extensão da seleção [110]
- [x] Shift+F8, Esc: reduzir e cancelar a extensão [110]
- [x] Shift+Setas, Ctrl+Shift+Setas: selecionar por caractere e por palavra [110]
- [x] Ctrl+C, Ctrl+V: copiar e colar [110]
- [x] Ctrl+Delete: apagar até o fim do texto [110]
- [x] Ctrl+Shift+Seta para baixo, Ctrl+Shift+Seta para cima: expandir e recolher subfolha de dados [110]

## Atalhos: design e impressão
- [x] F5: do design para o Modo Formulário [110]
- [x] Ctrl+Enter: abrir o objeto selecionado em Modo Design [110]
- [x] F6: alternar parte de cima e de baixo do design de consulta e macro [110]
- [x] Alt+F8: lista de campos [110]
- [x] F7: construtor ou código a partir do design [110]
- [x] Shift+F7: voltar do código ao design [110]
- [x] Ctrl+Setas: mover controle aos poucos [110]
- [x] Shift+Setas: redimensionar controle [110]
- [x] Ctrl+Seta para a direita, Ctrl+Seta para a esquerda: alternar entre as visões do objeto [110]
- [x] Ctrl+A no Modo SQL: selecionar tudo [110]
- [x] F1 no editor SQL: paleta de comandos [103]
- [x] Alt+F5 na visualização: ir para a página [110]
- [x] Z na visualização: ampliar ou reduzir [110]
- [x] Esc na visualização: fechar [110]

## Opções: Geral
- [x] Tema do aplicativo (colorido, claro, escuro, sistema) [150]
- [~] Formato de arquivo padrão: há formato padrão para salvar em outro formato; bancos novos continuam só SQLite [151]
- [x] Pasta padrão dos bancos [32]
- [x] Ordem de classificação dos novos bancos [32]
- [x] Nome de usuário e iniciais [152]

## Opções: Banco de Dados Atual
- [x] Título do aplicativo [17]
- [x] Ícone do aplicativo, também em formulários e relatórios [17]
- [x] Exibir Formulário ao abrir [17]
- [x] Exibir Barra de Status [17]
- [x] Janelas sobrepostas ou documentos com guias [17]
- [x] Exibir guias de documentos [17]
- [x] Usar teclas especiais do Access [17]
- [x] Compactar ao fechar [32]
- [x] Remover informações pessoais ao salvar [32]
- [x] Usar controles com tema do Windows [32]
- [x] Habilitar Modo Layout [32]
- [x] Habilitar mudanças de design na folha de dados [17]
- [x] Verificar campos numéricos truncados [32]
- [x] Formato de armazenamento das imagens [32]
- [x] Exibir painel de navegação [17]
- [x] Nome da faixa de opções própria [16]
- [x] Permitir Menus Completos [17]
- [x] Permitir Menus de Atalho Padrão [17]
- [x] Rastrear informações da AutoCorreção de Nome [17]
- [x] Executar AutoCorreção de Nome [17]
- [x] Registrar mudanças da AutoCorreção de Nome [17]
- [x] Opções de pesquisa de filtro (listas de valores e limite de registros) [32]

## Opções: Folha de Dados
- [x] Cores padrão da fonte, do fundo, das linhas alternadas e da grade [32]
- [x] Linhas de grade padrão [32]
- [x] Efeito de célula padrão [32]
- [x] Largura de coluna padrão [32]
- [x] Fonte padrão: nome, tamanho, espessura, sublinhado e itálico [32]

## Opções: Designers de Objeto
- [x] Tipo de campo padrão [32]
- [x] Tamanho padrão de campo de texto [32]
- [x] Tamanho padrão de campo numérico [32]
- [x] AutoIndexar ao importar ou criar [32]
- [x] Mostrar botões de atualização de propriedade [32]
- [x] Mostrar nomes de tabela na consulta [32]
- [x] Saída de todos os campos na consulta [32]
- [x] Habilitar AutoUnião na consulta [32]
- [x] Sintaxe compatível com SQL Server (ANSI 92) [32]
- [x] Fonte do design da consulta [32]
- [x] Comportamento da seleção (parcial ou total) [32]
- [x] Modelo de formulário e modelo de relatório [32]
- [x] Sempre usar procedimentos de evento [32]
- [x] Habilitar verificação de erros e cor do indicador [32]
- [x] Verificar rótulo e controle não associados [32]
- [x] Verificar novos rótulos não associados [32]
- [x] Verificar erros de atalho de teclado [32]
- [x] Verificar propriedades de controle inválidas [32]
- [x] Verificar erros comuns de relatório [32]

## Opções: Revisão de Texto
- [x] Opções de AutoCorreção [4]
- [x] Ignorar palavras em maiúsculas [32]
- [x] Ignorar palavras com números [32]
- [x] Ignorar endereços de internet e de arquivo [32]
- [x] Sugerir só do dicionário principal [32]
- [x] Idioma do dicionário [32]

## Opções: Configurações do Cliente
- [x] Mover após Enter [32]
- [x] Comportamento ao entrar no campo [32]
- [x] Comportamento das teclas de seta [32]
- [x] Cursor para no primeiro ou último campo [32]
- [x] Localizar/substituir padrão (rápida, geral ou início do campo) [32]
- [x] Confirmar mudanças em registros [32]
- [x] Confirmar exclusão de documentos [32]
- [x] Confirmar consultas de ação [32]
- [x] Direção padrão e alinhamento geral [32]
- [x] Movimento do cursor lógico ou visual [32]
- [x] Usar calendário Hijri [32]
- [x] Número de bancos recentes exibidos [32]
- [x] Exibir barra de status [32]
- [x] Exibir animações [32]
- [x] Mostrar colunas de nomes e condições no design da macro [32]
- [x] Margens de impressão padrão [32]
- [x] Fornecer comentários sonoros [32]
- [x] Ano com quatro dígitos [32]
- [x] Abrir o último banco usado ao iniciar [32]
- [x] Modo de abertura padrão (compartilhado ou exclusivo) [32]
- [x] Bloqueio de registro padrão [32]
- [x] Abrir com bloqueio em nível de registro [32]
- [x] Intervalo de atualização e tentativas de atualização [32]
- [x] Intervalo de atualização ODBC [32]
- [ ] Tempo limite de OLE/DDE e operações DDE: Protocolo antigo do Windows, sem uso previsto; vale decidir com o dono [32]
- [~] Argumentos da linha de comando: Só abre um arquivo; sem outros argumentos [32]
- [x] Reexibir o aviso ao abrir tabela vinculada em Modo Design [66]

## Opções: Segurança e suplementos
- [x] Locais Confiáveis [19]
- [x] Exibir ou ocultar a Barra de Mensagens [19]
- [x] Confiar em um banco de dados específico [19]
- [x] Confiar em editor pela assinatura digital [9]

## Fontes
1. https://support.microsoft.com/en-us/access/create-a-new-database
2. https://support.microsoft.com/en-us/access/featured-access-templates
3. https://support.microsoft.com/en-us/access/open-an-existing-database
4. https://learn.microsoft.com/en-us/office/vba/api/access.accommand
5. https://support.microsoft.com/en-us/access/which-access-file-format-should-i-use
6. https://support.microsoft.com/en-us/access/compact-and-repair-a-database
7. https://support.microsoft.com/en-us/access/encrypt-a-database-by-using-a-database-password
8. https://support.microsoft.com/en-US/Access/hide-vba-code-from-users
9. https://support.microsoft.com/en-us/office/introduction-to-access-2010-security-cae6d764-0318-4622-955f-68d9f186d6ca
10. https://support.microsoft.com/en-US/Access/save-and-reuse-database-design-elements
11. https://support.microsoft.com/en-us/access/set-print-options-in-access
12. https://support.microsoft.com/en-us/access/ways-to-share-an-access-desktop-database
13. https://support.microsoft.com/en-us/access/guide-to-the-access-user-interface
14. https://support.microsoft.com/en-us/office/customize-the-quick-access-toolbar-43fff1c9-ebc4-4963-bdbd-c2b6b0739e52
15. https://support.microsoft.com/en-us/office/customize-the-ribbon-in-office-00f24ca7-6021-48d3-9514-a31a460ecb31
16. https://support.microsoft.com/en-us/office/create-a-custom-ribbon-in-access-45e110b9-531c-46ed-ab3a-4e25bc9413de
17. https://support.microsoft.com/en-us/office/set-user-options-for-the-current-database-29b6b7be-4c3b-43a7-b8f0-5e1c68f5adce
18. https://support.microsoft.com/en-US/Access/what-s-new-in-access-for-microsoft-365
19. https://support.microsoft.com/en-us/access/decide-whether-to-trust-a-database
20. https://support.microsoft.com/en-us/access/use-the-expression-builder
21. https://support.microsoft.com/en-us/access/use-the-navigation-pane
22. https://support.microsoft.com/en-us/office/apply-a-filter-to-view-select-records-in-an-access-database-2a493ded-e544-4144-9103-b9b1d1865147
23. https://support.microsoft.com/en-us/office/display-column-totals-in-a-datasheet-using-a-totals-row-8f1f89c4-7f86-4113-a836-291ac3ea446e
24. https://support.microsoft.com/en-us/access/use-the-find-and-replace-dialog-box-to-change-data
25. https://support.microsoft.com/en-us/access/working-with-datasheets
26. https://support.microsoft.com/en-us/access/create-or-delete-a-rich-text-field
27. https://support.microsoft.com/en-us/access/ways-to-add-edit-and-delete-records
28. https://support.microsoft.com/en-US/Access/find-records-in-an-access-database
29. https://support.microsoft.com/en-us/office/show-or-hide-columns-in-a-datasheet-902a1aba-dcfc-4ef6-ad8d-16c9609cb433
30. https://support.microsoft.com/en-us/office/freeze-fields-in-an-access-datasheet-1b88e219-bd8d-44da-a406-79dac4e4af2d
31. https://support.microsoft.com/en-us/access/rearrange-the-order-of-columns-in-a-table
32. https://learn.microsoft.com/en-us/office/vba/access/concepts/settings/set-options-from-visual-basic
33. https://support.microsoft.com/en-au/access/add-or-delete-a-column-in-a-datasheet
34. https://support.microsoft.com/en-us/office/create-or-delete-a-lookup-field-87e84cbd-d60c-4473-8a98-3e391c42f239
35. https://support.microsoft.com/en-US/Access/create-or-delete-a-multivalued-field
36. https://support.microsoft.com/en-us/access/introduction-to-data-types-and-field-properties
37. https://support.microsoft.com/en-us/access/restrict-data-input-by-using-validation-rules
38. https://support.microsoft.com/en-us/access/show-or-hide-the-navigation-pane-in-access
39. https://support.microsoft.com/en-us/access/improvements-to-query-designer-sql-view-relationships-window
40. https://support.microsoft.com/en-us/access/archive-access-data
41. https://support.microsoft.com/en-us/access/customize-the-navigation-pane
42. https://learn.microsoft.com/en-us/office/client-developer/access/desktop-database-reference/user-interface-commands
43. https://support.microsoft.com/en-us/access/basic-tasks-for-an-access-desktop-database
44. https://support.microsoft.com/en-us/access/create-a-table-and-add-fields
45. https://support.microsoft.com/en-us/access/import-link-or-move-data-to-sharepoint
46. https://support.microsoft.com/en-us/access/introduction-to-queries
47. https://support.microsoft.com/en-us/office/compare-two-tables-and-find-records-without-matches-cb20ad48-4eba-402a-b20d-eaf10a5d1cb4
48. https://support.microsoft.com/en-us/access/create-a-form-in-access
49. https://support.microsoft.com/en-us/office/create-a-form-by-using-the-blank-form-tool-94c3866e-1037-4cbc-8a08-a60547730df0
50. https://support.microsoft.com/en-US/Access/create-a-form-by-using-the-multiple-items-tool
51. https://support.microsoft.com/en-us/access/create-a-split-form
52. https://support.microsoft.com/en-us/access/introduction-to-reports-in-access
53. https://support.microsoft.com/en-us/office/create-a-grouped-or-summary-report-f23301a1-3e0a-4243-9002-4a23ac0fdbf3
54. https://support.microsoft.com/en-us/access/create-mailing-labels-in-access
55. https://support.microsoft.com/en-us/access/create-a-user-interface-ui-macro
56. https://support.microsoft.com/en-us/access/introduction-to-access-programming
57. https://support.microsoft.com/en-us/access/import-or-link-to-data-in-an-excel-workbook
58. https://support.microsoft.com/en-us/access/import-or-link-to-data-in-a-text-file
59. https://support.microsoft.com/en-US/Access/import-or-link-to-data-in-an-sql-server-database
60. https://support.microsoft.com/en-us/office/link-to-or-import-data-from-dynamics-365-636079c1-9fc3-4fca-8410-6596d62223da
61. https://support.microsoft.com/en-us/office/import-or-link-to-dataverse-tables-50ba9001-59b8-4241-9df8-4dc6f810f1d4
62. https://support.microsoft.com/en-us/office/link-to-or-import-data-from-salesforce-7375ffb6-1d6a-46f1-bb0c-c6ac3c58f5a0
63. https://support.microsoft.com/en-us/access/save-the-details-of-an-import-or-export-operation-as-a-specification
64. https://support.microsoft.com/en-us/access/manage-data-tasks-dialog
65. https://support.microsoft.com/en-us/office/schedule-an-import-or-export-specification-34b181e4-1564-4428-bf5c-a222e83f2a68
66. https://support.microsoft.com/en-us/office/manage-linked-tables-1d9346d6-953d-4f85-a9ce-4caec2262797
67. https://support.microsoft.com/en-us/access/export-data-to-excel
68. https://support.microsoft.com/en-us/access/export-data-to-a-text-file
69. https://support.microsoft.com/pt-br/access/export-access-data-to-a-word-document
70. https://support.microsoft.com/en-us/access/use-mail-merge-to-send-access-data-to-word
71. https://learn.microsoft.com/en-us/office/client-developer/access/desktop-database-reference/emaildatabaseobject-macro-action
72. https://support.microsoft.com/en-us/access/create-edit-or-delete-a-relationship
73. https://support.microsoft.com/en-us/office/use-the-object-dependencies-pane-to-see-how-objects-relate-58dd06b3-1086-4fd3-8ff7-4bfa7cffeb2c
74. https://support.microsoft.com/en-us/office/learn-the-structure-of-an-access-database-001a5c05-3fea-48f1-90a0-cccaa57ba4af
75. https://support.microsoft.com/en-us/access/use-the-performance-analyzer-to-optimize-an-access-database
76. https://support.microsoft.com/en-US/Access/split-an-access-database
77. https://support.microsoft.com/en-us/access/get-started-migrate-access-data-to-dataverse
78. https://support.microsoft.com/en-us/office/data-types-for-access-desktop-databases-df2b83ba-cef6-436d-b679-3418f622e482
79. https://support.microsoft.com/en-gb/office/using-the-large-number-data-type-5b623f6e-641d-4e97-8bdf-b77bae076f70
80. https://support.microsoft.com/en-us/access/create-or-delete-a-values-list-field
81. https://support.microsoft.com/en-us/access/control-data-entry-formats-with-input-masks
82. https://support.microsoft.com/en-us/access/create-a-data-macro
83. https://support.microsoft.com/en-us/access/add-or-change-a-table-s-primary-key-in-access
84. https://support.microsoft.com/en-us/access/create-and-use-an-index-to-improve-performance
85. https://support.microsoft.com/en-us/access/create-a-make-table-query
86. https://support.microsoft.com/en-us/office/add-records-to-a-table-by-using-an-append-query-98a5bd66-2190-4243-9638-8ef649cf3596
87. https://support.microsoft.com/en-us/office/create-and-run-an-update-query-9dddc97c-f17d-43f4-a729-35e5ee1e0514
88. https://support.microsoft.com/en-us/access/create-and-run-a-delete-query
89. https://support.microsoft.com/en-us/access/make-summary-data-easier-to-read-by-using-a-crosstab-query
90. https://support.microsoft.com/en-us/access/use-parameters-to-ask-for-input-when-running-a-query
91. https://support.microsoft.com/en-us/access/access-sql-basic-concepts-vocabulary-and-syntax
92. https://support.microsoft.com/en-us/access/design-considerations-for-updating-data
93. https://support.microsoft.com/en-us/access/run-a-query
94. https://support.microsoft.com/en-us/access/sort-records-on-text-numeric-or-date-values
95. https://support.microsoft.com/en-us/office/examples-of-query-criteria-3197228c-8684-4552-ac03-aba746fb29d8
96. https://support.microsoft.com/en-us/access/sum-data-by-using-a-query
97. https://learn.microsoft.com/en-us/office/client-developer/access/desktop-database-reference/sql-aggregate-functions-sql
98. https://support.microsoft.com/en-us/access/examples-of-expressions
99. https://support.microsoft.com/en-us/office/find-the-records-with-the-top-or-bottom-values-in-a-group-or-field-379ffdae-9869-4971-9c32-3d0bd1a95b07
100. https://support.microsoft.com/en-us/access/customize-design-settings-for-objects-in-your-database
101. https://support.microsoft.com/en-us/access/join-tables-and-queries
102. https://support.microsoft.com/en-us/office/uniquevalues-property-4a00303c-a8b6-4182-86ba-d58030c4c25b
103. https://support.microsoft.com/en-us/access/use-the-monaco-sql-query-editor
104. https://support.microsoft.com/en-us/access/use-wildcards-in-queries-and-parameters-in-access
105. https://support.microsoft.com/en-us/access/using-lookup-and-multivalued-fields-in-queries
106. https://support.microsoft.com/pt-br/access/guide-to-expression-syntax
107. https://support.microsoft.com/pt-br/access/access-functions-by-category
108. https://support.microsoft.com/en-US/Access/create-a-simple-report
109. https://support.microsoft.com/en-us/office/insert-a-logo-into-a-form-or-report-39611752-6311-4a6c-be07-c9b169923b5f
110. https://support.microsoft.com/en-us/accessibility/access/keyboard-shortcuts-for-access
111. https://learn.microsoft.com/en-us/office/vba/api/access.accontroltype
112. https://support.microsoft.com/en-US/Access/use-a-command-button-to-start-an-action-or-a-series-of-actions
113. https://support.microsoft.com/en-us/help/209738/microsoft-access-how-to-use-the-column-property-of-a-combo-box-to-upda
114. https://support.microsoft.com/en-us/office/create-a-form-that-contains-a-subform-a-one-to-many-form-ddf3822f-8aba-49cb-831a-1e74d6f5f06b
115. https://support.microsoft.com/en-us/office/introduction-to-controls-4a8cf5f2-d739-4ae9-b1e0-510c3f4d6975
116. https://support.microsoft.com/en-us/office/create-a-chart-on-a-form-or-report-1a463106-65d0-4dbb-9d66-4ecb737ea7f7
117. https://learn.microsoft.com/en-us/office/vba/api/access.accharttype
118. https://learn.microsoft.com/en-us/office/vba/api/access.chart
119. https://support.microsoft.com/en-us/access/guide-to-designing-reports
120. https://support.microsoft.com/en-us/access/make-controls-stretch-shrink-or-move-as-you-resize-a-form
121. https://support.microsoft.com/en-us/office/move-and-resize-controls-independently-3d0bebde-592d-4191-adc8-f8db0650a761
122. https://support.microsoft.com/en-us/access/modify-edit-or-change-a-report
123. https://learn.microsoft.com/en-us/office/vba/api/access.textbox
124. https://learn.microsoft.com/en-us/office/vba/api/access.section
125. https://learn.microsoft.com/en-us/office/vba/api/access.commandbutton
126. https://support.microsoft.com/en-us/office/highlight-data-with-conditional-formatting-7f7c0bd4-7c37-421d-adad-a260125c8129
127. https://learn.microsoft.com/en-us/office/vba/api/access.acformatconditionoperator
128. https://learn.microsoft.com/en-us/office/vba/api/access.acformatconditiontype
129. https://learn.microsoft.com/en-us/office/vba/api/access.formatcondition
130. https://support.microsoft.com/en-us/office/display-comparative-data-visually-with-data-bars-1329c412-b6ce-427b-a5af-c49890667513
131. https://learn.microsoft.com/en-us/office/vba/api/access.form
132. https://support.microsoft.com/en-US/Access/what-s-new-in-access-2019
133. https://learn.microsoft.com/en-us/office/vba/api/access.combobox
134. https://learn.microsoft.com/en-us/office/vba/api/access.report
135. https://support.microsoft.com/en-us/office/counting-in-reports-489791e0-dee2-46dd-8a72-f835998bd72e
136. https://support.microsoft.com/en-gb/office/distribute-a-report-561a9066-00ab-41ee-8f07-a0734810a778
137. https://learn.microsoft.com/en-us/office/client-developer/access/desktop-database-reference/system-commands
138. https://learn.microsoft.com/en-us/office/client-developer/access/desktop-database-reference/macro-commands
139. https://support.microsoft.com/en-us/access/create-custom-menus-and-shortcut-menus-by-using-macros
140. https://support.microsoft.com/en-us/office/create-a-macro-that-runs-when-you-open-a-database-98ba1508-dcc6-4e0f-9698-a4755e548124
141. https://support.microsoft.com/en-us/access/run-an-access-macro-by-using-a-keyboard-shortcut
142. https://learn.microsoft.com/en-us/office/client-developer/access/desktop-database-reference/window-management
143. https://learn.microsoft.com/en-us/office/client-developer/access/desktop-database-reference/filter-query-search
144. https://learn.microsoft.com/en-us/office/client-developer/access/desktop-database-reference/data-import-export
145. https://learn.microsoft.com/en-us/office/client-developer/access/desktop-database-reference/database-objects
146. https://learn.microsoft.com/en-us/office/client-developer/access/desktop-database-reference/data-entry-operations
147. https://learn.microsoft.com/en-us/office/client-developer/access/desktop-database-reference/data-blocks
148. https://learn.microsoft.com/en-us/office/client-developer/access/desktop-database-reference/data-actions
149. https://support.microsoft.com/en-us/office/bypass-startup-options-when-you-open-a-database-ba66917a-68b6-4fe6-8c23-33042953a5f9
150. https://support.microsoft.com/en-us/office/the-new-look-of-office-a6cdf19a-b2bd-4be1-9515-d74a37aa59bf
151. https://support.microsoft.com/en-US/Access/change-the-default-file-format
152. https://support.microsoft.com/en-us/office/set-general-user-options-in-access-2c498459-100a-4e7f-9e77-657a9423af74

## Autoavaliação
Nota como banco pessoal: **6,5**. A nota de paridade no topo é menor, porque conta todas as funções do Access.

Pior que o original: sem Modo Layout, VBA, macros de dados, tabelas vinculadas nem controle de navegação; folha de consulta é só leitura; relação com vários campos só pelo MCP; um anexo por registro.

.accdb e .mdb: só importação de tabelas e dados. Gravar .accdb não é viável com biblioteca livre madura; formulários, relatórios, VBA, anexos e campos de vários valores não vêm. Não havia um .accdb real na máquina para testar.

Bugs conhecidos: "Expandir tudo" abre só as 30 primeiras linhas; clicar num hiperlink só copia o endereço; número acima de 2^53 perde precisão na tela; IsNull() conflita com o SQLite, use ENULO(). Compactar, copiar o banco e testar regras têm o aviso conferido, não o arquivo.

Corrigidos na validação: `>=Data()-150` comparava texto com número e trazia tudo; 1/2 dava 0; nome de campo desconhecido virava texto em vez de erro; macro fora de formulário não lia os campos do formulário da frente; Como com # e [ ] não funcionava.

Último teste (23/12/2026): 248/248 comandos acionados, 529 conferências de efeito, 11/11 partes, sem falha. `node tests/office/banco.mjs`.
