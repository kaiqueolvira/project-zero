# Inventário de funções: Microsoft Power Automate (fluxos de nuvem e Power Automate para desktop)

Fonte única: learn.microsoft.com, páginas abertas em 22/12/2026.

## Lacunas

- Entradas do gatilho manual: só data e arquivo aparecem nas páginas abertas; a lista completa de tipos não foi confirmada
- Atalhos do designer de nuvem: não há página própria (endereços testados deram 404); só três atalhos confirmados
- Aplicativo móvel e botões: páginas removidas, redirecionam para o aviso de descontinuação; funções antigas não listadas
- Copilot no designer de nuvem: retirado em 30/11/2026; só o aviso foi confirmado
- Condição (nuvem): sem página com a lista completa de operadores
- Ação interna de formatar número: sem página própria encontrada; só a função formatNumber foi confirmada
- Demais conectores: só foram abertos File System, OneDrive, Excel, SharePoint, Dataverse, Outlook, Teams, Aprovações e Notificações
- Mineração de processos: só a visão geral, o painel e os filtros; o aplicativo para desktop (Minit) não foi aberto
- Desktop, exceções: resumidas por grupo, sem listar cada nome por ação
- Desktop, parâmetros: citadas as opções principais; nem todo parâmetro de cada ação está escrito
- Desktop, operações dos conectores de nuvem, SharePoint e Outlook 365: iguais às áreas de conectores da Parte 1; não repetidas
- Desktop, administração (instalação silenciosa, governança, segurança, licenças) e guias passo a passo: em parte não abertos
- Desktop, conferência parcial: imagens de VM hospedada, credenciais (Azure Key Vault e CyberArk) e utilização de capacidade
- Nomes em português são tradução própria; as páginas abertas estão em inglês
- Divergências entre páginas: níveis de ramificação do processo empresarial (10 ou 5), novas tentativas padrão (8 ou 12) e espera de aprovação (28 ou 30 dias)

# PARTE 1: FLUXOS DE NUVEM

## Página inicial e navegação

Fonte: https://learn.microsoft.com/en-us/power-automate/getting-started

- Início (Home): painel esquerdo leva à página inicial do produto
- Criar (Create): cria a partir de modelo ou do zero
- Modelos (Templates): navegar e pesquisar modelos
- Aprender (Learn): atalho para a documentação
- Meus fluxos (My flows): ver e editar fluxos próprios e compartilhados
- Páginas mais usadas: Aprovações, Soluções, Mineração de processos, Modelos de IA e Atividade de fluxo da área de trabalho no menu por padrão
- Mais (More): lista de páginas extras para fixar (Tabelas, Atividade de fluxos de nuvem, Conexões etc.)
- Fixar item no menu: botão de alfinete dentro de Mais
- Desafixar item: botão de alfinete ou reticências > Desafixar
- Mover para cima / Mover para baixo: reordena itens fixados pelas reticências
- Descobrir tudo (Discover all): página com todos os recursos, também fixável
- Links do Power Platform: centro de administração, Power BI, Power Apps {rede: serviços na nuvem}
- Pesquisa no topo: campo usado para criar fluxos
- Seletor de ambiente: grupos "Criar fluxos" e "Outros ambientes" {rede: ambientes do locatário}
- Filtro de ambientes: por função (administrador, criador com acesso a dados, criador sem acesso total, só execução), plataforma de dados e tipo (produção, sandbox) {rede: multiusuário}
- Detalhes do ambiente: aparecem ao passar o mouse na lista {rede: ambientes do locatário}
- Configurações (engrenagem): idioma, hora, notificações e diretórios
- Definir solução preferencial: link em Configurações
- Ver minhas licenças: lista de licenças do usuário {rede: licenciamento}
- Temas: escolha de tema na lista
- Senha e preferências de contato: abre alteração de dados da conta {rede: conta online}
- Ajuda (ponto de interrogação): documentação, treinamento, comunidade, novidades do blog {rede: conteúdo online}
- Seções de aprendizado na página inicial: aprendizado por nível, mais para explorar, novidades {rede: conteúdo online}

## Criação, modelos e gestão de fluxos

Fontes: https://learn.microsoft.com/en-us/power-automate/overview-cloud , https://learn.microsoft.com/en-us/power-automate/create-cloud-flow-without-copilot , https://learn.microsoft.com/en-us/power-automate/get-started-logic-template , https://learn.microsoft.com/en-us/power-automate/get-started-logic-flow , https://learn.microsoft.com/en-us/power-automate/overview-manage-cloud-flows , https://learn.microsoft.com/en-us/power-automate/find-saved-cloud-flow , https://learn.microsoft.com/en-us/power-automate/export-import-flow-non-solution , https://learn.microsoft.com/en-us/power-automate/how-tos-restore-deleted-flow , https://learn.microsoft.com/en-us/power-automate/limits-and-config

- Fluxo automatizado: criado a partir de um gatilho de evento
- Fluxo instantâneo: iniciado por botão
- Fluxo agendado: diálogo pede nome, início e "repetir a cada" (número e unidade)
- Criar do zero (Create from blank): abre o designer com um cartão "Adicionar gatilho"
- Nome automático: gerado quando o usuário não informa um
- Criar por modelo: pesquisar ou navegar por categoria, confirmar conexões e Continuar
- Personalizar modelo: adicionar, editar ou remover gatilhos e ações
- Abas de Meus fluxos: Fluxos de nuvem, Fluxos da área de trabalho, Ações generativas (prévia), Compartilhados comigo
- Pesquisar na lista: filtra só os fluxos já carregados na página
- Carregar mais: traz mais fluxos à lista
- Página de detalhes do fluxo: nome, descrição, proprietário, data de criação, tipo e conexões usadas
- Editar fluxo: comando na barra ou ícone na linha
- Ligar ou desligar fluxo: ao desligar, não inicia novas execuções e as em andamento terminam
- Excluir fluxo: cancela execuções em andamento e pendentes
- Restaurar fluxo excluído: até 21 dias; volta desativado; via conector de gerenciamento ou PowerShell {rede: serviço e administração}
- Exportar pacote (.zip): nome, descrição e recursos dependentes de um fluxo; só dono ou codono
- Configurar recurso do pacote: "Atualizar" (padrão) ou "Criar como novo"
- Comentário por recurso no pacote exportado: texto livre
- Importar pacote (.zip): cria novo ou atualiza existente
- Limite de fluxos por usuário: 600 em Meus fluxos
- Expiração por erros: fluxo que falha continuamente é desligado após 14 dias
- Expiração por inatividade: sem disparo por 90 dias pode ser desligado
- Desligamento por limitação: limitado continuamente por 14 dias

## Designer de fluxos de nuvem (novo)

Fontes: https://learn.microsoft.com/en-us/power-automate/flows-designer , https://learn.microsoft.com/en-us/power-automate/classic-vs-modern-designer , https://learn.microsoft.com/en-us/power-automate/work-with-triggers-actions , https://learn.microsoft.com/en-us/power-automate/actions-introduction

- Voltar: seta à esquerda retorna à página anterior
- Renomear fluxo: editar o nome no topo e salvar
- Desfazer: reverte a última modificação do fluxo
- Refazer: repõe o que foi desfeito
- Enviar comentários: formulário com três perguntas {rede: envio à Microsoft}
- Verificador de fluxo: botão que lista erros e avisos
- Salvar: mensagem verde no sucesso; X vermelho e descrição do erro na falha
- Bloqueios de salvamento: parâmetro obrigatório vazio, erro de sintaxe em expressão, conexão sem autenticação
- Erro no cartão: a ação com problema mostra a mensagem
- Testar: botão liberado depois de salvar
- Alternador Novo designer: troca entre designer novo e clássico sem mudar a definição
- Tela (canvas): arrastar para navegar
- Layout vertical: cartões de cima para baixo, com "+" entre eles
- Inserir ação pelo "+": abre o painel Adicionar uma ação no ponto escolhido
- Painel Adicionar ação, Favoritos: conectores e ações marcados com estrela
- Painel Adicionar ação, Recursos de IA: seção própria
- Painel Adicionar ação, Ferramentas internas: variáveis, laços, condição, data, número, dados
- Painel Adicionar ação, Por conector: lista completa, com os 20 mais usados primeiro
- Favoritar com estrela: aparece ao passar o mouse na ação ou no conector
- Pesquisar ação ou conector: campo com opção "Ver mais"
- Painel de configuração: abre à esquerda ao selecionar um cartão
- Recolher ou expandir o painel de configuração: botões << e >>
- Aba Parâmetros: campos da ação
- Parâmetros avançados: opções extras exibidas sob demanda
- Aba Configurações: grupos Geral, Rede, Executar após, Segurança e Rastreamento
- Aba Exibição de código (Code View): JSON da ação; reflete o que é editado nos parâmetros
- Aba Testes: liga resultado estático
- Renomear ação: clicar no título do cartão
- Adicionar nota: texto associado à ação ou gatilho; símbolo no canto do cartão e leitura ao passar o mouse
- Fixar ação (Pin action): mantém um painel e abre outro ao lado para comparar
- Desafixar ação: menu de contexto ou ícone de alfinete
- Excluir ação ou gatilho: menu com confirmação
- Substituir gatilho: excluir o atual e escolher outro no cartão "Adicionar gatilho"
- Copiar ação: botão direito > Copiar ação ou Ctrl+C; vale para ações simples e contêineres
- Colar ação: botão direito no "+" > Colar uma ação ou Ctrl+V; no mesmo fluxo ou em outro; nome recebe "-copy"
- Arrastar e soltar ações: zonas de destino com tracejado azul
- Expandir ou recolher tudo: abre ou fecha todos os grupos de ações
- Mais zoom / Menos zoom: botões no canto inferior esquerdo
- Ajustar à tela (Fit view): enquadra o fluxo inteiro
- Minimapa: vai a uma parte de um fluxo grande
- Pesquisar no fluxo: localiza uma operação na tela
- Layout em painel ou em linha: propriedades no painel lateral ou dentro do cartão
- Painel de teste embutido: dispara e mostra o resultado sem sair do designer
- Salvar cópia local em falha: cópia do fluxo guardada no navegador, mesmo com erros
- Recuperar fluxo (Recover flow): carrega a cópia local não salva
- Aviso ao sair com alterações: pergunta se quer salvar
- Compatibilidade: fluxos com gatilho Power Apps V1, comentários, grupo de changeset ou ações não OpenAPI abrem só no clássico

## Designer clássico e coautoria

Fontes: https://learn.microsoft.com/en-us/power-automate/multi-step-logic-flow , https://learn.microsoft.com/en-us/power-automate/classic-vs-modern-designer , https://learn.microsoft.com/en-us/power-automate/work-with-triggers-actions

- Layout do clássico: cartões grandes que expandem com a configuração dentro
- Nova etapa (New step): botão no fim do fluxo
- Inserir no meio: "+" na seta entre dois cartões
- Copiar para minha área de transferência: pelas reticências da ação
- Aba Minha área de transferência: lista as ações copiadas para colar
- Copiar entre abas do navegador: suportado no clássico
- Reordenar por arraste da barra de título: bloqueado se a ação usa saída da etapa ultrapassada
- Bloqueio de exclusão: não exclui ação cuja saída é usada em outra
- Mostrar ou ocultar opções avançadas: alternador no rodapé do cartão
- Espiar código (Peek code): JSON da ação
- Comentários em conversa: criar, responder, editar, resolver e excluir em ações e gatilhos {rede: coautoria}
- Menção com @: avisa a pessoa por e-mail; "Compartilhar e notificar" se ela não for codona {rede: multiusuário}
- Contador de comentários no cartão: não aparece em condição, opção e escopo {rede: coautoria}
- Copresença: lista quem está editando ao mesmo tempo {rede: multiusuário}
- Conflito de edição: atualizar a definição ou salvar uma cópia {rede: multiusuário}
- Editor de expressão experimental: caixa grande, conteúdo dinâmico sem trocar de aba, guarda expressão com erro

## Editor de expressões e conteúdo dinâmico

Fontes: https://learn.microsoft.com/en-us/power-automate/flows-designer , https://learn.microsoft.com/en-us/power-automate/classic-vs-modern-designer , https://learn.microsoft.com/en-us/power-automate/customize-triggers

- Inserir conteúdo dinâmico: botão de raio ao lado do campo
- Inserir expressão: botão fx ao lado do campo
- Barra "/": abre a escolha entre conteúdo dinâmico e expressão
- Pesquisar conteúdo dinâmico e funções: caixa de busca nas duas vistas
- Ver mais (See more): mostra saídas ocultas da lista
- Editor multilinha: aceita expressões longas
- Alça de redimensionar: aumenta a caixa em 1 ou 2 linhas
- Tela cheia do editor: amplia o pop-up para a página
- Autocompletar função e dicas de parâmetro: só no designer novo
- Inserir conteúdo dinâmico dentro da expressão: posicionar o cursor na função e escolher o item
- Gerar expressão pelo Filtrar matriz: montar a condição, "Editar no modo avançado" e copiar
- Limite de expressão: 8.192 caracteres; resultado avaliado até 131.072

## Rascunhos e histórico de versões

Fonte: https://learn.microsoft.com/en-us/power-automate/drafts-versioning

- Salvar rascunho: guarda mesmo com erros; só fluxos em solução
- Publicar: coloca a versão em execução
- Indicador de estado: "Rascunho" ou "Publicado" ao lado do título
- Histórico de versões: painel agrupado por dia com selos Última versão, Publicada e Publicada anteriormente
- Ver versão anterior: abre a versão escolhida para revisão
- Restaurar versão: vira o novo rascunho após confirmação
- Retenção: rascunhos 6 meses, publicadas 12 meses
- Limites: sem notas ou títulos por versão, sem filtro, sem comparação lado a lado, rascunho não é testável
- Exportação: leva só a última versão publicada

## Gatilhos

Fontes: https://learn.microsoft.com/en-us/power-automate/triggers-introduction , https://learn.microsoft.com/en-us/power-automate/run-scheduled-tasks , https://learn.microsoft.com/en-us/power-automate/customize-triggers , https://learn.microsoft.com/en-us/power-automate/date-time-values , https://learn.microsoft.com/en-us/power-automate/approval-attachments , https://learn.microsoft.com/en-us/power-automate/oauth-authentication , https://learn.microsoft.com/en-us/power-automate/limits-and-config , https://learn.microsoft.com/en-us/azure/logic-apps/logic-apps-workflow-actions-triggers , https://learn.microsoft.com/en-us/power-automate/guidance/coding-guidelines/optimize-power-automate-triggers

- Disparar um fluxo manualmente: gatilho de botão
- Adicionar entrada ao gatilho manual: campos pedidos na execução; tipos confirmados: data e arquivo (demais em Lacunas)
- Recorrência, intervalo e frequência: segundo, minuto, hora, dia, semana ou mês
- Recorrência, fuso horário: lista de fusos
- Recorrência, hora de início: formato YYYY-MM-DDTHH:MM:SSZ
- Recorrência diária: "nestas horas" e "nestes minutos"
- Recorrência semanal: "nestes dias", horas e minutos (0 a 59, separados por vírgula)
- Recorrência mensal: roda na mesma data de cada mês
- Limites da recorrência: mínimo 60 segundos, máximo 500 dias
- Gatilho automatizado por sondagem: consulta o serviço em intervalos; ao religar, processa os pendentes {rede: serviço externo}
- Gatilho automatizado por webhook: recebe evento na hora; não vê eventos enquanto desligado {rede: serviço externo}
- Quando uma solicitação HTTP é recebida: cria URL de chamada {rede: endpoint público}
- Esquema JSON do corpo HTTP: digitado ou gerado por "Usar carga de exemplo"
- Método aceito no gatilho HTTP: GET, PUT, POST, PATCH ou DELETE
- Caminho relativo no gatilho HTTP: parâmetros na URL
- Quem pode disparar o HTTP: qualquer usuário do locatário, usuários específicos ou qualquer pessoa {rede: identidade corporativa}
- Regenerar chave SAS da URL HTTP: invalida a assinatura antiga {rede: serviço}
- Gatilho HTTP de sondagem: chama endpoint na recorrência e avalia a resposta {rede: chamada externa}
- Gatilho HTTP Webhook: URLs de assinatura e cancelamento {rede: chamada externa}
- Condições de gatilho: uma ou mais expressões iniciadas por @; todas precisam ser verdadeiras
- Condição OU no gatilho: usar @or(...)
- Sem registro quando a condição falha: não cria execução no histórico
- Controle de simultaneidade do gatilho: desligado = sem limite; ligado = 1 a 100, padrão 25
- Execuções em espera: 10 mais o grau de paralelismo quando o controle está ligado
- Dividir em (Split on): uma execução por item da matriz; até 100.000 itens (5.000 no perfil baixo; 100 com simultaneidade)
- Instância única: opção que só dispara depois do fim da execução anterior

## Controles

Fontes: https://learn.microsoft.com/en-us/power-automate/add-condition , https://learn.microsoft.com/en-us/power-automate/use-expressions-in-conditions , https://learn.microsoft.com/en-us/power-automate/apply-to-each , https://learn.microsoft.com/en-us/power-automate/scopes , https://learn.microsoft.com/en-us/power-automate/parallel-modern-approvals , https://learn.microsoft.com/en-us/power-automate/guidance/coding-guidelines/implement-parallel-execution , https://learn.microsoft.com/en-us/azure/logic-apps/logic-apps-control-flow-switch-statement , https://learn.microsoft.com/en-us/azure/logic-apps/logic-apps-control-flow-loops , https://learn.microsoft.com/en-us/azure/logic-apps/logic-apps-control-flow-branches , https://learn.microsoft.com/en-us/azure/logic-apps/logic-apps-workflow-actions-triggers , https://learn.microsoft.com/en-us/power-automate/limits-and-config

- Condição: compara dois valores e segue por Verdadeiro ou Falso
- Operadores de condição citados: é igual a, contém, é maior ou igual a
- Condição em modo avançado: edição por expressão (and, or, empty, greater, less)
- Condição dentro de condição: permitida, respeitando o aninhamento
- Opção (Switch): compara por igualdade com casos de valor único e estático
- Caso padrão da Opção: roda quando nenhum caso corresponde
- Limite da Opção: 25 casos
- Aplicar a cada: percorre uma matriz; seleciona a saída de etapa anterior
- Simultaneidade do Aplicar a cada: padrão 1; ajustável de 1 a 50
- Aninhamento do Aplicar a cada: os laços internos sempre rodam em sequência
- Itens do Aplicar a cada: até 100.000 (5.000 no perfil baixo)
- Fazer até (Do until): executa e testa a condição no fim de cada volta
- Fazer até, contagem: padrão 60, máximo 5.000 voltas
- Fazer até, tempo limite: padrão PT1H (ISO 8601)
- Escopo: agrupa ações em um bloco que recolhe e expande
- Status do escopo: Êxito, Falha, Ignorado etc. para o conjunto
- Terminar (Terminate): encerra com status Com falha, Cancelado ou Com êxito; cancela em andamento e pula o resto
- Terminar com falha: código e mensagem de erro
- Adicionar ramificação paralela: pelo "+" entre etapas
- Unir ramificações: a etapa seguinte espera todas
- Executar após: êxito, falha, ignorado ou tempo limite, por ação anterior
- Aninhamento máximo: 8 níveis; acima disso não salva
- Ações por fluxo: máximo 500
- Nome de ação ou gatilho: até 80 caracteres; descrição até 256

## Operações de dados

Fontes: https://learn.microsoft.com/en-us/power-automate/data-operations , https://learn.microsoft.com/en-us/azure/logic-apps/logic-apps-workflow-actions-triggers

- Compor (Compose): junta entradas em uma saída única, de qualquer tipo
- Unir (Join): transforma matriz em texto com separador escolhido
- Selecionar (Select): remodela cada objeto por mapa chave/valor; mantém a quantidade
- Filtrar matriz (Filter array): reduz itens por condição, diferencia maiúsculas; resultado pode ser vazio
- Filtrar matriz em modo avançado: condição como expressão
- Criar tabela CSV: colunas automáticas ou personalizadas (cabeçalho e valor)
- Criar tabela HTML: colunas automáticas ou personalizadas
- Analisar JSON (Parse JSON): cria campos utilizáveis a partir de conteúdo e esquema
- Gerar esquema por exemplo: colar carga de amostra

## Variáveis

Fontes: https://learn.microsoft.com/en-us/power-automate/create-variable-store-values , https://learn.microsoft.com/en-us/power-automate/limits-and-config

- Inicializar variável: nome, tipo e valor inicial opcional; só no nível global, uma por ação
- Tipos de variável: inteiro, flutuante, booliano, texto, matriz e objeto
- Definir variável: troca o valor pelo mesmo tipo
- Incrementar variável: inteiro ou flutuante; padrão 1
- Decrementar variável: inteiro ou flutuante; padrão 1
- Acrescentar à variável de texto: valor obrigatório ao final
- Acrescentar à variável de matriz: valor vira o último item
- Obter valor: função variables() ou conteúdo dinâmico com o nome da variável
- Limite: 250 variáveis por fluxo

## Data e hora

Fontes: https://learn.microsoft.com/en-us/power-automate/convert-time-zone , https://learn.microsoft.com/en-us/power-automate/date-time-values , https://learn.microsoft.com/en-us/azure/connectors/connectors-native-delay , https://learn.microsoft.com/en-us/power-automate/limits-and-config

- Converter fuso horário: hora base, fuso de origem, fuso de destino e formato opcional
- Atraso (Delay): quantidade e unidade (segundo, minuto, hora, dia, semana, mês)
- Atrasar até (Delay until): carimbo YYYY-MM-DDThh:mm:ssZ
- Atraso mínimo: 1 segundo (5 no perfil baixo)
- Formatos padrão de um caractere: por exemplo g (geral curto) e D (data longa)
- Formatos personalizados: por exemplo dd/MM/yyyy HH:mm e hh:mm tt

## HTTP e resposta

Fontes: https://learn.microsoft.com/en-us/azure/logic-apps/logic-apps-workflow-actions-triggers , https://learn.microsoft.com/en-us/azure/connectors/connectors-native-http , https://learn.microsoft.com/en-us/power-automate/limits-and-config , https://learn.microsoft.com/en-us/power-automate/guidance/coding-guidelines/asychronous-flow-pattern

- HTTP: GET, PUT, POST, PATCH ou DELETE com URI {rede: chamada externa}
- Cabeçalhos HTTP: pares chave/valor {rede: chamada externa}
- Parâmetros de consulta HTTP: pares chave/valor {rede: chamada externa}
- Corpo HTTP: JSON, texto, multipart/form-data ou x-www-form-urlencoded {rede: chamada externa}
- Autenticação HTTP: tipo escolhido no campo Autenticação {rede: chamada externa}
- Padrão assíncrono: acompanha resposta 202 até concluir; pode ser desligado {rede: chamada externa}
- Resposta (Response): código 2xx, 4xx ou 5xx, cabeçalhos e corpo; só com gatilho HTTP, fora de laços e ramos paralelos {rede: servidor de entrada}
- Resposta assíncrona: devolve 202 imediatamente {rede: servidor de entrada}
- Tempo de solicitação síncrona: 120 segundos, entrada e saída {rede: chamada externa}
- Tamanho de mensagem: 100 MB; 1 GB com divisão em partes {rede: chamada externa}

## Aprovações

Fontes: https://learn.microsoft.com/en-us/power-automate/get-started-approvals , https://learn.microsoft.com/en-us/connectors/approvals/ , https://learn.microsoft.com/en-us/power-automate/approve-reject-requests , https://learn.microsoft.com/en-us/power-automate/approvals-howto , https://learn.microsoft.com/en-us/power-automate/modern-approvals , https://learn.microsoft.com/en-us/power-automate/approval-attachments , https://learn.microsoft.com/en-us/power-automate/create-approval-response-options , https://learn.microsoft.com/en-us/power-automate/group-approvals , https://learn.microsoft.com/en-us/power-automate/approvals-markdown-support , https://learn.microsoft.com/en-us/power-automate/approvals-known-issues , https://learn.microsoft.com/en-us/power-automate/teams/manage-approvals-app

- Iniciar e aguardar uma aprovação: pausa o fluxo até a resposta {rede: outros aprovadores}
- Criar uma aprovação: envia sem esperar {rede: outros aprovadores}
- Aguardar uma aprovação: espera pelo ID criado antes {rede: outros aprovadores}
- Iniciar e aguardar aprovação de texto: aprovador aceita ou altera texto sugerido {rede: outros aprovadores}
- Tipo Aprovar/Rejeitar, todos devem aprovar: uma rejeição encerra {rede: outros aprovadores}
- Tipo Aprovar/Rejeitar, primeiro a responder {rede: outros aprovadores}
- Tipo Respostas personalizadas, aguardar todas {rede: outros aprovadores}
- Tipo Respostas personalizadas, aguardar uma {rede: outros aprovadores}
- Opções de resposta personalizadas: lista livre; e-mail do Outlook mostra até 5 {rede: outros aprovadores}
- Campos da solicitação: título, atribuído a, detalhes, link do item, descrição do link e solicitante
- Anexos na aprovação: nome com extensão e conteúdo binário
- Markdown nos detalhes: títulos, listas, tabelas, links e ênfase; imagens não
- Habilitar notificações: liga ou desliga avisos {rede: e-mail e Teams}
- Habilitar reatribuição: permite passar a outra pessoa {rede: multiusuário}
- Saídas da aprovação: resultado, comentários, respondente e datas
- Central de aprovações, Recebidas: lista de pendências {rede: multiusuário}
- Central de aprovações, Enviadas: lista das criadas {rede: multiusuário}
- Aprovar ou rejeitar com comentário: na central ou no e-mail {rede: multiusuário}
- Reatribuir aprovação: menu do item {rede: multiusuário}
- Cancelar aprovação enviada: aba Enviadas {rede: multiusuário}
- Aprovação sequencial: uma etapa após a outra {rede: multiusuário}
- Aprovação paralela: ramos independentes {rede: multiusuário}
- Aprovação para grupo: resposta de um membro vale pelo grupo {rede: diretório}
- Aprovação para convidado externo {rede: diretório}
- Aprovação longa: dois fluxos (criar e reagir à resposta) acima de 30 dias {rede: Dataverse}
- Idioma da aprovação: segue o idioma do destinatário {rede: conta online}
- Criar, aprovar e cancelar pelo aplicativo Aprovações do Teams {rede: Teams}

## Arquivos

Fontes: https://learn.microsoft.com/en-us/connectors/filesystem/ , https://learn.microsoft.com/en-us/connectors/onedriveforbusiness/

- Sistema de Arquivos, Acrescentar ao arquivo
- Sistema de Arquivos, Copiar arquivo
- Sistema de Arquivos, Criar arquivo: substitui se já existir
- Sistema de Arquivos, Excluir arquivo
- Sistema de Arquivos, Extrair arquivo compactado para pasta: por exemplo .zip
- Sistema de Arquivos, Obter conteúdo do arquivo: por identificador
- Sistema de Arquivos, Obter conteúdo usando caminho
- Sistema de Arquivos, Obter metadados do arquivo: por identificador
- Sistema de Arquivos, Obter metadados usando caminho
- Sistema de Arquivos, Listar arquivos na pasta: arquivos e subpastas
- Sistema de Arquivos, Listar arquivos na pasta raiz
- Sistema de Arquivos, Renomear arquivo
- Sistema de Arquivos, Atualizar arquivo
- Gatilho do Sistema de Arquivos, quando um arquivo é criado (só propriedades): ignora subpastas
- Gatilho do Sistema de Arquivos, quando um arquivo é adicionado ou modificado (só propriedades): ignora subpastas
- OneDrive, Converter arquivo: por identificador ou por caminho {rede: OneDrive}
- OneDrive, Copiar arquivo: por identificador ou por caminho {rede: OneDrive}
- OneDrive, Criar arquivo {rede: OneDrive}
- OneDrive, Criar link de compartilhamento: por identificador ou por caminho {rede: OneDrive}
- OneDrive, Excluir arquivo {rede: OneDrive}
- OneDrive, Extrair arquivo compactado para pasta: até 50 MB e 100 arquivos {rede: OneDrive}
- OneDrive, Localizar arquivos na pasta: pesquisa ou padrão de nome; também por caminho {rede: OneDrive}
- OneDrive, Obter conteúdo do arquivo: por identificador ou caminho {rede: OneDrive}
- OneDrive, Obter metadados do arquivo: por identificador ou caminho {rede: OneDrive}
- OneDrive, Obter miniatura: válida por 6 horas {rede: OneDrive}
- OneDrive, Listar arquivos na pasta ou na raiz {rede: OneDrive}
- OneDrive, Mover ou renomear arquivo: por identificador ou caminho {rede: OneDrive}
- OneDrive, Atualizar arquivo {rede: OneDrive}
- OneDrive, Carregar arquivo de URL {rede: OneDrive}
- Gatilho OneDrive, quando um arquivo é criado: com conteúdo (até 50 MB) ou só propriedades {rede: OneDrive}
- Gatilho OneDrive, quando um arquivo é modificado: com conteúdo (até 50 MB) ou só propriedades {rede: OneDrive}

## Tabelas do Excel

Fonte: https://learn.microsoft.com/en-us/connectors/excelonlinebusiness/

- Adicionar uma coluna de chave a uma tabela: entra à direita {rede: Excel Online}
- Adicionar uma linha a uma tabela {rede: Excel Online}
- Criar tabela {rede: Excel Online}
- Criar planilha {rede: Excel Online}
- Excluir uma linha: por coluna-chave; só a primeira correspondência {rede: Excel Online}
- Obter uma linha: por coluna-chave {rede: Excel Online}
- Atualizar uma linha: campos em branco ficam como estão; só a primeira correspondência {rede: Excel Online}
- Obter tabelas {rede: Excel Online}
- Obter planilhas {rede: Excel Online}
- Listar linhas presentes em uma tabela: 256 por padrão; paginação para mais {rede: Excel Online}
- Listar linhas, filtro: eq, ne, contains, startswith, endswith; um por coluna {rede: Excel Online}
- Listar linhas, ordenar: uma coluna {rede: Excel Online}
- Listar linhas, quantidade superior e ignorar {rede: Excel Online}
- Listar linhas, selecionar colunas: até 500 {rede: Excel Online}
- Listar linhas, formato de data e hora {rede: Excel Online}
- Listar comentários da pasta de trabalho {rede: Excel Online}
- Obter um comentário da pasta de trabalho {rede: Excel Online}
- Responder a comentário da pasta de trabalho {rede: Excel Online}
- Executar script do Office: ações listadas como preteridas; 3 chamadas por 10 s e 1.600 por dia {rede: Excel Online}

## Tabelas do Dataverse

Fontes: https://learn.microsoft.com/en-us/connectors/commondataserviceforapps/ , https://learn.microsoft.com/en-us/power-automate/dataverse/list-rows , https://learn.microsoft.com/en-us/power-automate/dataverse/create-update-delete-trigger

- Adicionar uma nova linha {rede: Dataverse}
- Atualizar uma linha {rede: Dataverse}
- Upsert de linha: atualiza ou cria {rede: Dataverse}
- Excluir uma linha {rede: Dataverse}
- Obter uma linha por ID {rede: Dataverse}
- Listar linhas: até 5.000 por página; paginação até 100.000 {rede: Dataverse}
- Listar linhas, selecionar colunas {rede: Dataverse}
- Listar linhas, filtrar linhas (OData) {rede: Dataverse}
- Listar linhas, ordenar por: asc ou desc {rede: Dataverse}
- Listar linhas, expandir consulta: traz tabelas relacionadas {rede: Dataverse}
- Listar linhas, contagem de linhas {rede: Dataverse}
- Listar linhas, consulta FetchXML {rede: Dataverse}
- Listar linhas, token de salto {rede: Dataverse}
- Pesquisar linhas (prévia) {rede: Dataverse}
- Relacionar linhas {rede: Dataverse}
- Desfazer relação de linhas {rede: Dataverse}
- Baixar arquivo ou imagem {rede: Dataverse}
- Carregar arquivo ou imagem {rede: Dataverse}
- Executar ação associada {rede: Dataverse}
- Executar ação não associada {rede: Dataverse}
- Executar solicitação de changeset: grupo tudo ou nada {rede: Dataverse}
- Executar operação em segundo plano (prévia) {rede: Dataverse}
- Modelos semânticos: criar, listar, excluir e perguntar em linguagem natural {rede: Dataverse}
- Variantes "do ambiente selecionado" das ações de linha {rede: Dataverse}
- Gatilho, quando uma linha é adicionada, modificada ou excluída: tipo de alteração, tabela e escopo {rede: Dataverse}
- Gatilho, quando uma ação é executada {rede: Dataverse}

## Listas e bibliotecas do SharePoint

Fonte: https://learn.microsoft.com/en-us/connectors/sharepointonline/

- Criar item {rede: SharePoint}
- Obter item {rede: SharePoint}
- Obter itens {rede: SharePoint}
- Atualizar item {rede: SharePoint}
- Excluir item {rede: SharePoint}
- Adicionar anexo {rede: SharePoint}
- Obter anexos {rede: SharePoint}
- Obter conteúdo do anexo {rede: SharePoint}
- Excluir anexo {rede: SharePoint}
- Obter listas, bibliotecas e exibições {rede: SharePoint}
- Obter alterações de item ou arquivo: exige controle de versão {rede: SharePoint}
- Criar, atualizar e excluir arquivo {rede: SharePoint}
- Obter conteúdo, metadados, propriedades e miniatura de arquivo {rede: SharePoint}
- Obter arquivos (só propriedades) {rede: SharePoint}
- Atualizar propriedades do arquivo {rede: SharePoint}
- Copiar ou mover arquivo {rede: SharePoint}
- Copiar ou mover pasta {rede: SharePoint}
- Criar nova pasta {rede: SharePoint}
- Listar pasta e pasta raiz {rede: SharePoint}
- Extrair pasta: de arquivo .zip {rede: SharePoint}
- Obter metadados da pasta {rede: SharePoint}
- Fazer check-out, check-in ou descartar check-out {rede: SharePoint}
- Criar conjunto de documentos {rede: SharePoint}
- Criar link de compartilhamento {rede: SharePoint}
- Conceder acesso ou parar de compartilhar {rede: SharePoint}
- Definir status de aprovação de conteúdo {rede: SharePoint}
- Criar solicitação de aprovação para item ou arquivo {rede: SharePoint}
- Resolver pessoa {rede: SharePoint}
- Enviar solicitação HTTP ao SharePoint {rede: SharePoint}
- Sites hub: ingressar, aprovar, cancelar ou marcar pendente {rede: SharePoint}
- Gerar documento a partir de modelo ou formulário {rede: SharePoint}
- Obter metadados de formulário {rede: SharePoint}
- Gatilho, item criado {rede: SharePoint}
- Gatilho, item criado ou modificado {rede: SharePoint}
- Gatilho, item ou arquivo modificado {rede: SharePoint}
- Gatilho, item excluído {rede: SharePoint}
- Gatilho, arquivo criado (só propriedades) {rede: SharePoint}
- Gatilho, arquivo criado ou modificado (só propriedades) {rede: SharePoint}
- Gatilho, arquivo excluído {rede: SharePoint}
- Gatilho, arquivo classificado por modelo {rede: SharePoint}
- Gatilho, formulário enviado {rede: SharePoint}
- Gatilho, resumo recorrente de atualizações (prévia) {rede: SharePoint}

## E-mail, calendário e contatos do Outlook

Fonte: https://learn.microsoft.com/en-us/connectors/office365/

- Enviar e-mail (V2) {rede: e-mail}
- Enviar e-mail de caixa compartilhada (V2) {rede: e-mail}
- Enviar e-mail com opções: aguarda a escolha do destinatário {rede: e-mail}
- Enviar e-mail de aprovação: aguarda resposta {rede: e-mail}
- Criar, atualizar e enviar rascunho {rede: e-mail}
- Responder e-mail (V3) {rede: e-mail}
- Encaminhar e-mail (V2) {rede: e-mail}
- Obter e-mail (V2) e e-mails (V3) {rede: e-mail}
- Obter anexo (V2) {rede: e-mail}
- Exportar e-mail (V2): formato EML {rede: e-mail}
- Mover e-mail (V2) {rede: e-mail}
- Excluir e-mail (V2) {rede: e-mail}
- Marcar como lido ou não lido (V3) {rede: e-mail}
- Sinalizar e-mail (V2) {rede: e-mail}
- Atribuir categoria: a um ou vários e-mails {rede: e-mail}
- Respostas automáticas (V2) e dicas de correio {rede: e-mail}
- Criar evento (V4) {rede: calendário}
- Obter evento (V3), eventos (V4) e exibição de calendário (V3) {rede: calendário}
- Atualizar evento (V4) {rede: calendário}
- Excluir evento (V2) {rede: calendário}
- Responder a convite (V2) {rede: calendário}
- Encontrar horários de reunião (V2) {rede: calendário}
- Obter calendários, salas e listas de salas (V2) {rede: calendário}
- Contatos: criar, obter, listar, atualizar, excluir e trocar foto (menos de 4 MB) {rede: contatos}
- Enviar solicitação HTTP ao Microsoft Graph {rede: e-mail}
- Gatilho, novo e-mail (V3): filtros por pasta, para, cc, de, importância, anexos e assunto {rede: e-mail}
- Gatilho, novo e-mail em caixa compartilhada (V2) {rede: e-mail}
- Gatilho, novo e-mail que me menciona (V3) {rede: e-mail}
- Gatilho, e-mail sinalizado (V3) {rede: e-mail}
- Gatilho, evento criado, modificado ou adicionado/atualizado/excluído (V3) {rede: calendário}
- Gatilho, evento prestes a começar (V3) {rede: calendário}

## Teams

Fontes: https://learn.microsoft.com/en-us/connectors/teams/ , https://learn.microsoft.com/en-us/power-automate/teams/teams-app-create

- Postar mensagem em chat ou canal {rede: Teams}
- Postar mensagem para mim {rede: Teams}
- Responder com mensagem em canal {rede: Teams}
- Postar cartão em chat ou canal {rede: Teams}
- Postar cartão adaptável e aguardar resposta {rede: Teams}
- Responder com cartão adaptável ou atualizar cartão {rede: Teams}
- Postar escolha de opções a um usuário e esperar {rede: Teams}
- Postar notificação no feed {rede: Teams}
- Equipes, canais, chats, marcas e seções: criar, listar, alterar e gerenciar membros {rede: Teams}
- Reuniões e chamadas: criar reunião, obter dados, gravações, transcrições e insights {rede: Teams}
- Obter mensagens e tokens de menção {rede: Teams}
- Enviar solicitação HTTP do Microsoft Graph {rede: Teams}
- Gatilho, solicitação de webhook do Teams recebida {rede: Teams}
- Gatilhos de mensagem: nova em canal, em chat, com menção, com palavra-chave ou reação {rede: Teams}
- Gatilhos de equipe e chamada: membro entra ou sai, participante, gravação e transcrição disponíveis {rede: Teams}
- Criar fluxo por modelo no aplicativo Fluxos de Trabalho {rede: Teams}
- Criar fluxo pelo menu de uma mensagem {rede: Teams}

## Configurações de ação e tratamento de erros

Fontes: https://learn.microsoft.com/en-us/power-automate/flows-designer , https://learn.microsoft.com/en-us/power-automate/limits-and-config , https://learn.microsoft.com/en-us/azure/logic-apps/error-exception-handling , https://learn.microsoft.com/en-us/azure/logic-apps/logic-apps-workflow-actions-triggers , https://learn.microsoft.com/en-us/power-automate/guidance/coding-guidelines/error-handling , https://learn.microsoft.com/en-us/power-automate/how-tos-use-sensitive-input , https://learn.microsoft.com/en-us/power-automate/dataverse/list-rows

- Tempo limite da ação: duração máxima para novas tentativas e resposta assíncrona
- Nova tentativa, Padrão: exponencial; 2 tentativas no perfil baixo, até 12 no médio e alto
- Nova tentativa, Nenhuma: não reenvia
- Nova tentativa, Intervalo exponencial: intervalo aleatório crescente, com mínimo e máximo
- Nova tentativa, Intervalo fixo: espera constante
- Limites de nova tentativa: até 90 vezes, de 5 segundos a 1 dia
- Erros que disparam nova tentativa: 408, 429, 5xx e falha de conexão
- Entradas seguras: esconde entradas no histórico; mostra cadeado na ação
- Saídas seguras: esconde saídas no histórico
- Paginação: limite configurável de itens, até 100.000
- Propriedades rastreadas: pares chave/valor, até 16.000 caracteres
- Transferência em partes: envia conteúdo grande dividido {rede: conector externo}
- Padrão Try/Catch/Finally: escopos ligados por Executar após
- Obter erro do escopo: função result() com Filtrar matriz
- Dados da execução atual: função workflow()
- Link da execução: montado com Compor para usar em aviso ou registro {rede: portal}
- Falha em cascata: ação dependente é marcada como falha sem rodar

## Teste e verificação

Fontes: https://learn.microsoft.com/en-us/power-automate/error-checker , https://learn.microsoft.com/en-us/power-automate/guidance/coding-guidelines/test-cloud-flows , https://learn.microsoft.com/en-us/power-automate/see-a-flow-run , https://learn.microsoft.com/en-us/power-automate/flows-designer

- Verificador de fluxo: painel com seções de erros e avisos por ação
- Ponto vermelho no verificador: indica problema (clássico)
- Ir à ação com erro: clicar no item do painel
- Abertura automática ao salvar com problemas
- Testar manualmente: executar a ação que dispara
- Testar automaticamente: repetir com dados de uma execução recente; exige um teste manual anterior
- Resultado por etapa: marca de êxito e segundos gastos
- Resultado estático: ação devolve dados simulados sem rodar; ícone de béquer
- Configurar resultado estático: status, código, cabeçalhos e corpo; modo JSON no clássico
- Mostrar saídas brutas: copia o corpo de uma execução

## Histórico, reenvio e cancelamento

Fontes: https://learn.microsoft.com/en-us/power-automate/fix-flow-failures , https://learn.microsoft.com/en-us/power-automate/how-tos-bulk-resubmit , https://learn.microsoft.com/en-us/power-automate/see-a-flow-run , https://learn.microsoft.com/en-us/power-automate/limits-and-config , https://learn.microsoft.com/en-us/power-automate/dataverse/cloud-flow-run-metadata

- Histórico de 28 dias: início, duração e status na página do fluxo
- Todas as execuções: lista completa em página própria
- Editar colunas do histórico: mostra saídas do gatilho
- Abrir execução: status, entradas, saídas e duração de cada etapa
- Detalhe do erro: etapa com ícone vermelho e painel com a correção
- Reenviar execução: repete com os mesmos dados do gatilho
- Reenviar em lote: até 20 por vez
- Reenvio de gatilho instantâneo por outros usuários: configuração do administrador {rede: administração}
- Cancelar execução: uma ou até 20 selecionadas
- Cancelar todas as execuções: em segundo plano, até 24 horas, com opção de desligar o fluxo
- Estados: Em execução, Aguardando, Cancelando, Cancelado, Êxito e Falha
- Duração máxima da execução: 30 dias
- Retenção do histórico: 30 dias no armazenamento
- Histórico no Dataverse: tabela FlowRun com retenção padrão de 28 dias, 14, 7 ou desativada {rede: Dataverse}

## Notificações

Fontes: https://learn.microsoft.com/en-us/power-automate/understand-flow-failure-notifications , https://learn.microsoft.com/en-us/power-automate/fix-flow-failures , https://learn.microsoft.com/en-us/connectors/flowpush/

- Alerta por falha de execução: só com correção conhecida; pausa de 28 dias por fluxo {rede: e-mail}
- Resumo semanal de falhas {rede: e-mail}
- E-mail com dicas de reparo: hora, o que houve, como corrigir e quantidade de falhas {rede: e-mail}
- Desligar dicas de reparo: menu de propriedades do fluxo
- Enviar notificação por celular: ação preterida com o fim do aplicativo em 31/08/2026 {rede: push}
- Enviar notificação por e-mail do conector Notificações: ação preterida {rede: e-mail}

## Análise, monitoramento e economia

Fontes: https://learn.microsoft.com/en-us/power-automate/guidance/coding-guidelines/monitoring-and-alerting , https://learn.microsoft.com/en-us/power-automate/automation-center-overview , https://learn.microsoft.com/en-us/power-automate/automation-center-recommendations , https://learn.microsoft.com/en-us/power-automate/automation-center-process-map , https://learn.microsoft.com/en-us/power-automate/savings , https://learn.microsoft.com/en-us/power-automate/operator-role

- Análise do fluxo: execuções, sucesso e falha, na página de detalhes; atualiza a cada 24 horas
- Gráfico de ações: uso diário de ações do fluxo
- Análise por ambiente: execuções, uso, erros, conectores e compartilhamento {rede: administração}
- Application Insights: telemetria de execuções, gatilhos e ações {rede: Azure}
- Centro de automação, Visão geral: fluxos de nível superior, total de execuções e taxa de erro
- Centro de automação, Histórico de execuções: lista hierárquica com fluxos filhos
- Centro de automação, Execuções atuais da área de trabalho: em execução e na fila, com atualização automática
- Centro de automação, Filas de trabalho: distribuição, SLA e itens
- Centro de automação, Máquinas: status e avisos {rede: máquinas registradas}
- Centro de automação, Erros: mais comuns nos últimos 7 dias, com outro período opcional
- Centro de automação, Atividade do AI Builder {rede: nuvem}
- Centro de automação, Utilização de capacidade {rede: licenças}
- Recomendações: cartões por tipo (erro, aviso, informação) e categoria, com histórico
- Mapa do processo, criar: a partir de uma execução ou da aba própria
- Mapa do processo, exibição Execuções: caminho e status de uma execução
- Mapa do processo, exibição Visão geral: todos os caminhos
- Mapa do processo, Insights (prévia): execuções, falhas, duração média e MTBF
- Mapa do processo, renomear ou excluir
- Mostrar ou ocultar colunas da lista de execuções
- Regra de economia de tempo: tempo manual por execução com êxito
- Regra de economia de dinheiro: por hora ou valor por execução
- Tendência de economia: cartão na página do fluxo
- Função Operador: vê execuções e exporta logs sem editar fluxos {rede: multiusuário}

## Compartilhamento e propriedade

Fontes: https://learn.microsoft.com/en-us/power-automate/create-team-flows , https://learn.microsoft.com/en-us/power-automate/change-cloud-flow-owner , https://learn.microsoft.com/en-us/power-automate/flow-groups , https://learn.microsoft.com/en-us/power-automate/associate-flow-to-app

- Adicionar proprietário: pessoa ou grupo com edição total {rede: multiusuário}
- Adicionar lista do SharePoint como coproprietária {rede: SharePoint}
- Remover proprietário {rede: multiusuário}
- Permissão só execução: para fluxos instantâneos {rede: multiusuário}
- Conexão fornecida por quem executa ou incorporada no fluxo {rede: multiusuário}
- Enviar uma cópia: destinatário recebe como modelo independente {rede: multiusuário}
- Trocar proprietário principal: fluxo em solução {rede: multiusuário}
- Proprietário por entidade de serviço {rede: diretório}
- Conexões incorporadas e outras: lista na página do fluxo
- Grupo de fluxos: até 25 fluxos dividem 250.000 ações por dia {rede: licenças}
- Associar fluxo a aplicativos: adicionar e remover associação {rede: Power Apps}

## Soluções e variáveis de ambiente

Fontes: https://learn.microsoft.com/en-us/power-automate/overview-solution-flows , https://learn.microsoft.com/en-us/power-automate/create-flow-solution , https://learn.microsoft.com/en-us/power-automate/edit-solution-aware-flow , https://learn.microsoft.com/en-us/power-automate/export-flow-solution , https://learn.microsoft.com/en-us/power-automate/import-flow-solution , https://learn.microsoft.com/en-us/power-automate/environment-variables

- Criar solução: nome de exibição, nome, fornecedor e versão {rede: Dataverse}
- Criar fornecedor {rede: Dataverse}
- Criar fluxo dentro da solução: automatizado, instantâneo ou agendado {rede: Dataverse}
- Adicionar fluxo existente: do Dataverse ou de fora {rede: Dataverse}
- Adicionar fluxos em massa por PowerShell {rede: administração}
- Editar ou desligar fluxo pela solução {rede: Dataverse}
- Cartão Soluções no fluxo: lista onde ele é usado {rede: Dataverse}
- Salvar como: duplica o fluxo com outro nome
- Exportar solução não gerenciada {rede: Dataverse}
- Importar solução: restaura o estado ligado ou desligado de origem {rede: Dataverse}
- Referências de conexão: separam a conexão do fluxo {rede: Dataverse}
- Criar variável de ambiente: valor reutilizável entre fluxos
- Usar variável de ambiente: pelo conteúdo dinâmico
- Trocar valor da variável na importação {rede: ambientes}
- Verificador de soluções: análise com resultado por solução {rede: serviço}

## Conexões e gateways

Fontes: https://learn.microsoft.com/en-us/power-automate/add-manage-connections , https://learn.microsoft.com/en-us/power-automate/gateway-manage , https://learn.microsoft.com/en-us/power-automate/fix-flow-failures

- Nova conexão: lista com pesquisa e credenciais {rede: serviço externo}
- Corrigir conexão: refaz a autenticação {rede: serviço externo}
- Excluir conexão {rede: serviço externo}
- Detalhes da conexão: status e data de criação
- Fluxos que usam a conexão
- Aplicativos que usam a conexão {rede: Power Apps}
- Conexão por gateway local {rede: gateway}
- Cluster de gateways: alta disponibilidade e distribuição de carga {rede: gateway}

## Conectores personalizados

Fontes: https://learn.microsoft.com/en-us/connectors/custom-connectors/define-blank , https://learn.microsoft.com/en-us/connectors/custom-connectors/define-openapi-definition , https://learn.microsoft.com/en-us/connectors/custom-connectors/write-code , https://learn.microsoft.com/en-us/connectors/custom-connectors/test-connection , https://learn.microsoft.com/en-us/connectors/custom-connectors/create-polling-trigger , https://learn.microsoft.com/en-us/connectors/custom-connectors/create-webhook-trigger , https://learn.microsoft.com/en-us/connectors/custom-connectors/share , https://learn.microsoft.com/en-us/connectors/custom-connectors/validate-custom-connector , https://learn.microsoft.com/en-us/power-automate/limits-and-config

- Criar do zero: assistente em etapas
- Importar arquivo OpenAPI
- Importar coleção do Postman
- Geral: ícone PNG ou JPG menor que 1 MB, cor, descrição, esquema, host e URL base
- Segurança: chave de API, autenticação básica ou OAuth, por exemplo
- Definição, ações: solicitação, parâmetros e resposta
- Definição, gatilho por sondagem {rede: API externa}
- Definição, gatilho por webhook {rede: API externa}
- Definição, referências reutilizáveis
- Código personalizado: classe Script em C# com ExecuteAsync, .NET Standard 2.0
- Testar: criar conexão e chamar a operação {rede: API externa}
- Testar conexão: operação que valida as credenciais {rede: API externa}
- Baixar definição OpenAPI
- Compartilhar conector {rede: multiusuário}
- Validar pelo verificador de soluções {rede: serviço}
- Limites: 50 conectores por usuário e 500 solicitações por minuto por conexão

## Fluxos filhos

Fonte: https://learn.microsoft.com/en-us/power-automate/create-child-flows

- Executar um fluxo filho: ação que lista fluxos da solução com gatilho manual
- Entradas do fluxo filho: definidas no gatilho manual
- Responder a um aplicativo ou fluxo: devolve saídas nomeadas
- Resposta HTTP como retorno alternativo {rede: conector premium}
- Conexões incorporadas obrigatórias no filho
- Pai espera o filho: até 30 dias, ou 1 ano só com ações internas e Dataverse
- Vínculo mantido ao exportar pai e filho juntos {rede: soluções}

## Fluxos do processo empresarial

Fontes: https://learn.microsoft.com/en-us/power-automate/business-process-flows-overview , https://learn.microsoft.com/en-us/power-automate/create-business-process-flow , https://learn.microsoft.com/en-us/power-automate/enhance-business-process-flows-branching , https://learn.microsoft.com/en-us/power-automate/create-instant-flows , https://learn.microsoft.com/en-us/power-automate/bpf-add-on-demand-workflow

- Criar processo: nome, nome lógico e tabela, dentro de uma solução {rede: Dataverse}
- Estágios: nome, tabela e categoria; até 30 por processo
- Etapas: colunas a preencher; até 30 por estágio
- Várias tabelas no processo: até 5
- Ramificação por condição: regra com E ou OU, não os dois juntos
- Profundidade de ramos: uma página diz 10 níveis e outra diz 5
- Próximo estágio, Estágio anterior e Definir estágio ativo
- Etapa de ação: botão que chama ação ou fluxo sob demanda
- Etapa de fluxo: executa fluxo instantâneo no estágio (prévia)
- Fluxo de trabalho por estágio: na entrada ou na saída
- Ordem dos processos: define qual vale para novas linhas
- Funções de segurança por processo {rede: multiusuário}
- Ativar processo: até 10 ativos por tabela
- Processos simultâneos na mesma linha: alternar entre eles
- Uso offline: em aplicativo habilitado e com uma tabela

## Copilot, ações generativas e AI Builder

Fontes: https://learn.microsoft.com/en-us/power-automate/copilot-overview , https://learn.microsoft.com/en-us/power-automate/expressions-copilot , https://learn.microsoft.com/en-us/power-automate/generative-actions-overview , https://learn.microsoft.com/en-us/power-automate/call-copilot-studio-agent , https://learn.microsoft.com/en-us/power-automate/power-automate-plugin-external-tools , https://learn.microsoft.com/en-us/power-automate/use-ai-builder , https://learn.microsoft.com/en-us/power-platform/important-changes-coming

- Painel Copilot no designer: retirado em 30/11/2026 {rede: IA na nuvem}
- Descrever para criar fluxo: retirado em 30/11/2026 {rede: IA na nuvem}
- Criar expressão por linguagem natural (prévia) {rede: IA na nuvem}
- Atualizar expressão existente por pedido (prévia) {rede: IA na nuvem}
- Corrigir expressão inválida por botão (prévia) {rede: IA na nuvem}
- Ação generativa (prévia): descreve a intenção e a IA escolhe as ações {rede: IA na nuvem}
- Ação generativa, sugestões: aceitar ou rejeitar entradas, saídas e conectores {rede: IA na nuvem}
- Ação generativa, referências: até 3 documentos do Word com menos de 10 MB {rede: IA na nuvem}
- Ação generativa, limite de entrada: 2.500 caracteres {rede: IA na nuvem}
- Chamar agente do Copilot Studio: Executar agente e aguardar {rede: IA na nuvem}
- Plugin para assistentes de IA: cria e edita fluxos em linguagem natural {rede: IA na nuvem}
- Copilot do centro de automação: perguntas sobre execuções e filas {rede: IA na nuvem}
- AI Builder: criar e usar modelos de IA pelo menu {rede: IA na nuvem}

## Mineração de processos e de tarefas

Fontes: https://learn.microsoft.com/en-us/power-automate/process-mining-overview , https://learn.microsoft.com/en-us/power-automate/process-mining-visualize , https://learn.microsoft.com/en-us/power-automate/process-mining-studio-overview , https://learn.microsoft.com/en-us/power-automate/process-mining-studio-tiles-overview , https://learn.microsoft.com/en-us/power-automate/process-mining-studio-filtering-overview , https://learn.microsoft.com/en-us/power-automate/task-mining-overview

- Criar processo a partir de registro de eventos
- Transformar e mapear dados
- Editar e atualizar processo
- Compartilhar processo {rede: multiusuário}
- Mapa do processo: camadas de frequência, desempenho e retrabalho
- Indicadores: duração mediana e média, laços, retrabalho e recursos
- Análise de variantes: aba própria do painel
- Abas de painel: criar e gerenciar
- Editar layout: adicionar, mover, redimensionar e personalizar cartões
- Cartões: indicador, rosca, mapa, barras verticais, barras horizontais, linhas, grade estatística e DNA de variantes
- Filtros persistentes: definidos no painel
- Filtros temporários: período, atributo, variante e conexão
- Atualizar dados: botão com data da última atualização
- Usar espaço de trabalho próprio do Power BI ou do Fabric (prévia) {rede: serviço}
- Mineração de tarefas: grava passos do usuário na área de trabalho e gera mapa

## Celular

Fonte: https://learn.microsoft.com/en-us/power-platform/important-changes-coming

- Aplicativo Power Automate para iOS e Android: preterido em 31/08/2026 e removido das lojas {rede: aplicativo móvel}
- Widget de execução na tela inicial: sem substituto direto {rede: aplicativo móvel}
- Notificação push em falha: substituir por ação de Teams ou e-mail com Executar após {rede: push}

## Atalhos do designer de nuvem

Fonte: https://learn.microsoft.com/en-us/power-automate/flows-designer

- Ctrl+C: copia a ação selecionada
- Ctrl+V: cola a ação
- "/" em um campo: abre conteúdo dinâmico e expressões

## Funções de expressão: texto

Fonte: https://learn.microsoft.com/en-us/azure/logic-apps/workflow-definition-language-functions-reference

- chunk(texto ou matriz, tamanho): parte em pedaços iguais
- concat(t1, t2, ...): junta textos
- endsWith(texto, busca): testa o final
- formatNumber(número, formato, localidade?): número em texto formatado
- guid(): gera identificador único
- indexOf(texto, busca): posição da primeira ocorrência, sem diferenciar maiúsculas
- isFloat(texto, localidade?): testa se é número decimal
- isInt(texto): testa se é inteiro
- lastIndexOf(texto, busca): posição da última ocorrência
- length(texto ou matriz): quantidade de itens ou caracteres
- nthIndexOf(texto, busca, ocorrência): posição da enésima ocorrência
- replace(texto, antigo, novo): troca trecho, diferenciando maiúsculas
- slice(texto, início, fim?): trecho por posições inicial e final
- split(texto, delimitador): texto em matriz
- startsWith(texto, busca): testa o começo
- substring(texto, início, comprimento): trecho por posição e tamanho
- toLower(texto): minúsculas
- toUpper(texto): maiúsculas
- trim(texto): tira espaços das pontas
- trimByteOrderMark(conteúdo): tira a marca BOM do início

## Funções de expressão: coleções

Fonte: https://learn.microsoft.com/en-us/azure/logic-apps/workflow-definition-language-functions-reference

- contains(coleção, valor): testa se o item existe
- empty(coleção): testa se está vazia
- first(coleção): primeiro item
- intersection(c1, c2, ...): itens em comum
- item(): item atual dentro de ação repetida sobre matriz
- join(coleção, delimitador): matriz em texto
- last(coleção): último item
- reverse(coleção): inverte a ordem
- skip(coleção, n): descarta os n primeiros
- sort(coleção, chave?): ordena
- take(coleção, n): pega os n primeiros
- union(c1, c2, ...): reúne todos os itens

## Funções de expressão: lógica

Fonte: https://learn.microsoft.com/en-us/azure/logic-apps/workflow-definition-language-functions-reference

- and(e1, e2, ...): verdadeiro se todas forem
- equals(a, b): testa equivalência
- greater(a, b): a maior que b
- greaterOrEquals(a, b): a maior ou igual a b
- if(expressão, seVerdadeiro, seFalso): escolhe um valor
- less(a, b): a menor que b
- lessOrEquals(a, b): a menor ou igual a b
- not(expressão): inverte
- or(e1, e2, ...): verdadeiro se alguma for
- strongEquals(v1, v2, ...): igualdade entre valores do mesmo tipo

## Funções de expressão: conversão

Fonte: https://learn.microsoft.com/en-us/azure/logic-apps/workflow-definition-language-functions-reference

- array(valor): matriz com um item
- base64(valor): codifica em base64
- base64ToBinary(valor): base64 em binário
- base64ToJson(valor): base64 em JSON
- base64ToString(valor): base64 em texto
- binary(valor): texto em binário base64
- bool(valor): em booliano
- createArray(o1, o2, ...): matriz com vários itens
- dataUri(valor): texto em URI de dados
- dataUriToBinary(valor): URI de dados em binário
- dataUriToString(valor): URI de dados em texto
- decimal(valor): texto em número decimal
- decodeBase64(valor): obsoleta; usar base64ToString
- decodeDataUri(valor): URI de dados em binário; preferir dataUriToBinary
- decodeUriComponent(valor): desfaz caracteres de escape de URI
- encodeBase64(valor): sinônimo de base64
- encodeUriComponent(valor): codifica para URI; preferir uriComponent
- float(valor, localidade?): texto em número flutuante
- int(valor): texto em inteiro
- json(valor): texto ou XML em JSON
- parse(valor): obsoleta; usar json
- string(valor): em texto
- uriComponent(valor): codifica para URI
- uriComponentToBinary(valor): componente de URI em binário
- uriComponentToString(valor): componente de URI em texto
- xml(valor): JSON em XML

## Funções de expressão: matemática

Fonte: https://learn.microsoft.com/en-us/azure/logic-apps/workflow-definition-language-functions-reference

- add(a, b): soma
- div(a, b): divisão
- max(n1, n2, ... ou matriz): maior valor
- min(n1, n2, ... ou matriz): menor valor
- mod(a, b): resto da divisão
- mul(a, b): multiplicação
- pow(base, expoente): potência
- rand(mínimo, máximo): inteiro aleatório; o máximo fica de fora
- range(início, quantidade): matriz de inteiros em sequência
- sub(a, b): subtração

## Funções de expressão: data e hora

Fonte: https://learn.microsoft.com/en-us/azure/logic-apps/workflow-definition-language-functions-reference

- addDays(data, dias, formato?): soma dias
- addHours(data, horas, formato?): soma horas
- addMinutes(data, minutos, formato?): soma minutos
- addSeconds(data, segundos, formato?): soma segundos
- addToTime(data, intervalo, unidade, formato?): soma na unidade escolhida
- convertFromUtc(data, fuso, formato?): de UTC para um fuso
- convertTimeZone(data, origem, destino, formato?): entre fusos
- convertToUtc(data, origem, formato?): de um fuso para UTC
- dateDifference(início, fim): diferença como intervalo
- dayOfMonth(data): dia do mês
- dayOfWeek(data): dia da semana
- dayOfYear(data): dia do ano
- formatDateTime(data, formato?, localidade?): aplica formato
- formatTimeSpan(intervalo, formato, localidade?): formata duração
- getFutureTime(intervalo, unidade, formato?): agora mais um período
- getPastTime(intervalo, unidade, formato?): agora menos um período
- parseDateTime(texto, localidade?, formato?): texto em data
- startOfDay(data, formato?): começo do dia
- startOfHour(data, formato?): começo da hora
- startOfMonth(data, formato?): começo do mês
- subtractFromTime(data, intervalo, unidade, formato?): subtrai período
- ticks(data): quantidade de tiques de 100 nanossegundos
- utcNow(formato?): data e hora atuais em UTC

## Funções de expressão: fluxo, gatilho e ações

Fonte: https://learn.microsoft.com/en-us/azure/logic-apps/workflow-definition-language-functions-reference

- action(): saída da ação atual
- actions(nome): saída de outra ação
- body(ação): corpo da saída da ação
- formDataMultiValues(ação, chave): vários valores de formulário na saída
- formDataValue(ação, chave): um valor de formulário na saída
- items(laço): item atual do laço indicado
- iterationIndexes(laço): número da volta em Fazer até
- listCallbackUrl(): URL de chamada do gatilho ou ação {rede: endpoint público}
- multipartBody(ação, índice): parte de saída multiparte
- outputs(ação): saídas da ação
- parameters(nome): valor de parâmetro da definição
- result(escopo): resultados das ações de topo do escopo ou laço
- trigger(): saída do gatilho
- triggerBody(): corpo do gatilho
- triggerFormDataMultiValues(chave): vários valores de formulário do gatilho
- triggerFormDataValue(chave): um valor de formulário do gatilho
- triggerMultipartBody(índice): parte do corpo multiparte do gatilho
- triggerOutputs(): saídas do gatilho
- variables(nome): valor da variável
- workflow(): dados do fluxo e da execução

## Funções de expressão: URI

Fonte: https://learn.microsoft.com/en-us/azure/logic-apps/workflow-definition-language-functions-reference

- uriHost(uri): servidor
- uriPath(uri): caminho
- uriPathAndQuery(uri): caminho e consulta
- uriPort(uri): porta
- uriQuery(uri): consulta
- uriScheme(uri): esquema

## Funções de expressão: JSON e XML

Fonte: https://learn.microsoft.com/en-us/azure/logic-apps/workflow-definition-language-functions-reference

- addProperty(objeto, propriedade, valor): acrescenta propriedade
- coalesce(o1, o2, ...): primeiro valor não nulo
- decodeXmlName(nome): decodifica nome de elemento XML
- decodeXmlValue(valor): decodifica valor XML
- encodeXmlName(nome): codifica nome de elemento XML
- encodeXmlValue(valor): codifica valor XML
- mergeObjects(o1, o2): mescla dois objetos, inclusive aninhados
- removeProperty(objeto, propriedade): retira propriedade
- setProperty(objeto, propriedade, valor): define propriedade
- xpath(xml, expressão): busca nós ou valores no XML

# PARTE 2: POWER AUTOMATE PARA DESKTOP

## Desktop: console

Fontes: https://learn.microsoft.com/en-us/power-automate/desktop-flows/console , https://learn.microsoft.com/en-us/power-automate/desktop-flows/create-flow , https://learn.microsoft.com/en-us/power-automate/desktop-flows/tags

- Quatro abas: início, meus fluxos, compartilhados e exemplos
- Barra de comandos: ações disponíveis para o fluxo selecionado
- Pesquisar fluxos: por texto, também pelo nome da etiqueta
- Novo fluxo: nome, modo do designer e opções
- Iniciar fluxo: botão ao lado do fluxo ou na barra
- Pedir variáveis de entrada ao iniciar: caixa de diálogo
- Coluna Status: situação atual de cada fluxo
- Editar fluxo: abre o designer
- Copiar exemplo: "Criar uma cópia" leva para meus fluxos
- Trocar ambiente: lista na barra {rede: ambientes}
- Trocar organização: menu do usuário {rede: locatários}
- Etiquetas: criar e aplicar a um ou vários fluxos
- Filtrar por etiquetas: modo Ou / modo E, com botão Limpar
- Etiqueta não renomeia: só excluir e criar outra

## Desktop: propriedades do fluxo

Fontes: https://learn.microsoft.com/en-us/power-automate/desktop-flows/console , https://learn.microsoft.com/en-us/power-automate/desktop-flows/run-desktop-flows-via-keyboard-shortcuts

- Nome e descrição: editáveis na guia Geral
- Descrição gerada pelo Copilot {rede: IA na nuvem}
- Etiquetas do fluxo
- Atalho de teclado do fluxo: tecla de função ou modificador mais tecla; por usuário e por máquina
- Captura de tela nos logs: imagem quando a execução falha
- Tempo limite do fluxo: desligado por padrão; define duração máxima
- Detalhes: proprietário, criação, modificação, ID e versão do esquema
- URL de execução: pronta para copiar
- Resolução para execução autônoma: liga e escolhe a tela {rede: execução pela nuvem}
- Sempre executar em picture-in-picture: propriedade do fluxo

## Desktop: configurações

Fontes: https://learn.microsoft.com/en-us/power-automate/desktop-flows/console , https://learn.microsoft.com/en-us/power-automate/desktop-flows/runtime-notifications , https://learn.microsoft.com/en-us/power-automate/desktop-flows/how-to/ui-automation-change-timeout-configuration , https://learn.microsoft.com/en-us/power-automate/desktop-flows/how-to/run-power-automate-elevated-rights

- Aparência: claro, escuro ou padrão do sistema
- Monitoramento/Notificações: Windows, janela de monitoramento ou nenhuma
- Tecla para pausar ou retomar fluxo
- Tecla para parar fluxo na hora
- Confirmação ao iniciar por URL ou atalho: ligada por padrão
- Verificar atualizações: manual, com aviso adiável {rede: download}
- Mostrar avisos de atualização: liga ou desliga
- Coleta de dados de diagnóstico: só administrador muda {rede: telemetria}
- Executar como administrador: necessário para mexer em aplicativos elevados
- Tempo limite da automação de interface: arquivo UIAutomationTimeOut.config

## Desktop: painéis do designer

Fontes: https://learn.microsoft.com/en-us/power-automate/desktop-flows/flow-designer , https://learn.microsoft.com/en-us/power-automate/desktop-flows/designer-workspace , https://learn.microsoft.com/en-us/power-automate/desktop-flows/actions-pane , https://learn.microsoft.com/en-us/power-automate/desktop-flows/debugging-flow

- Painel de ações: todas as ações agrupadas, à esquerda
- Pesquisar ação: a partir de dois caracteres, com resultado parcial
- Favoritar ação: estrela; vale para todos os fluxos da máquina
- Ações sugeridas: próximas ações propostas por IA {rede: IA na nuvem}
- Adicionar ação: duplo clique ou arrastar
- Janela da ação: parâmetros de entrada, variáveis produzidas e tratamento de erro
- Seletor de variável: ícone no campo
- Campo de senha: digitação direta criptografada por máquina ou variável
- Desligar variável produzida: desmarcar a caixa
- Reordenar ações: arrastar
- Habilitar ou desabilitar ação: menu de contexto; desabilitada é pulada
- Seleção múltipla: Ctrl ou Shift
- Copiar e colar ações: entre subfluxos e janelas; leva imagens e elementos de interface
- Compartilhar fluxo como texto: colar as ações copiadas em arquivo ou mensagem
- Pesquisar no fluxo: texto, ação ou variável, com painel de resultados
- Ir para linha: menu Editar
- Salvar e Salvar como: menu Arquivo
- Barra de status: situação, ações selecionadas, totais, erros e resultados de busca
- Atraso de execução: milissegundos entre ações no designer
- Painel de variáveis, de elementos de interface e de imagens
- Biblioteca de ativos: ações personalizadas, coleções de elementos e conectores {rede: ambiente}

## Desktop: modo fluxograma

Fonte: https://learn.microsoft.com/en-us/power-automate/desktop-flows/flowchart-flow-designer

- Criar em modo fluxograma: opção em prévia no novo fluxo
- Alternar sequência e fluxograma: menu Exibir; exige fluxo sem erros
- Inserir ação: botão "+" na linha ou arrastar
- Se em janela única: condições Senão se e ramo Senão
- Alternar (Switch) em janela única: casos e ramo padrão
- Mover ou remover condições e casos: Mais opções
- Nó de laço: linha de retorno para o corpo do laço
- Barra do nó: ponto de interrupção, editar, mais opções, erro, análise e tratamento
- Mover nó: muda só a posição visual
- Reordenar nó: muda a ordem de execução
- Selecionar vários nós: Ctrl
- Mostrar ou ocultar índice nos nós
- Arrastar área vazia: desloca a tela
- Zoom: Ctrl e roda do mouse, botões e redefinir
- Redefinir layout: reorganiza os nós
- Minimapa: aparece ao interagir com a tela
- Indicadores de execução: rodando, êxito, erro
- Ir para o nó: a partir do painel de erros

## Desktop: subfluxos

Fontes: https://learn.microsoft.com/en-us/power-automate/desktop-flows/designer-workspace , https://learn.microsoft.com/en-us/power-automate/desktop-flows/scoped-variables

- Subfluxo Main: começa o fluxo e fica sempre no topo
- Novo subfluxo: "+" na guia de subfluxos, com nome
- Abas de subfluxos: uma por subfluxo aberto
- Ordenar subfluxos: criação, nome ou ordem manual
- Escopo global ou local: definido na criação, sem troca depois
- Entradas e saídas de subfluxo local: passadas por Executar subfluxo
- Prefixo global.: identifica variável global dentro de subfluxo local
- Chamar subfluxo por nome dinâmico: expressão em Executar subfluxo

## Desktop: variáveis e tipos de dados

Fontes: https://learn.microsoft.com/en-us/power-automate/desktop-flows/manage-variables , https://learn.microsoft.com/en-us/power-automate/desktop-flows/variable-data-types , https://learn.microsoft.com/en-us/power-automate/desktop-flows/reserved-keywords

- Painel de variáveis: entrada/saída e do fluxo
- Pesquisar variável
- Renomear variável: atualiza os usos; nome repetido pede para mesclar
- Localizar usos
- Fixar variável
- Filtrar por tipo
- Limpar valores: ícone de borracha
- Visualizador de valor: duplo clique, com detalhes aninhados
- Valor e tipo padrão da variável do fluxo
- Alterar valor durante a depuração: com o fluxo pausado
- Marcar como confidencial: mascara o valor e não grava no histórico
- Variável de entrada: nome, tipo, padrão, nome externo, descrição, confidencial e opcional
- Variável de saída: nome, tipo, nome externo, descrição e confidencial
- Tipos de entrada: texto, número, booliano, objeto personalizado, lista, tabela, instância e sessão
- Subtipos de instância e sessão: navegador, Excel, Word, Outlook, Access e terminal
- Entrada opcional: aceita Blank
- Editor visual e JSON: para objeto, lista e tabela
- Tipo texto
- Tipo numérico
- Tipo booliano: True ou False
- Tipo data e hora
- Tipo lista: índice começa em 0
- Tipo tabela de dados: linhas e colunas, com cabeçalho
- Tipo linha de dados: por número ou nome da coluna
- Tipo objeto personalizado: pares propriedade/valor
- Tipo objeto de conector: resposta de conector {rede: conector}
- Tipo lista de tabelas de PDF: tabela, página inicial, página final e ordem
- Tipos de instância: navegador, janela, Excel, Outlook
- Tipos de conexão: SQL, Exchange e FTP
- Tipos arquivo, pasta e objeto do sistema de arquivos
- Tipos credencial, erro e nó XML
- Palavras reservadas: não servem para variável, subfluxo, rótulo ou bloco de erro

## Desktop: propriedades de variáveis

Fonte: https://learn.microsoft.com/en-us/power-automate/desktop-flows/datatype-properties

- Texto: Length, isEmpty, ToUpper, ToLower, Trimmed
- Data: Year, Month, Day, DayOfWeek, DayOfYear, Hour, Minute, Second
- Lista: Count
- Arquivo: FullName, RootPath, Directory, Name, NameWithoutExtension, Extension, Size, CreationTime, LastAccessed, LastModified, IsHidden, IsSystem e outras
- Pasta: FullName, RootPath, Parent, Name, CreationTime, LastModified, IsHidden, Exists, isEmpty, FilesCount, FoldersCount
- Mensagem de e-mail: MailFolder, Uid, From, To, Cc, Date, Subject, Body, BodyText, Attachments
- Mensagem do Outlook: acrescenta EntryId e Bcc
- Tabela de dados: RowsCount, Columns, IsEmpty, ColumnHeadersRow
- Linha de dados: ColumnsCount, ColumnsNames
- Navegador: Handle, HtmlDialogs, IsAlive, DisplayRectangleX, DisplayRectangleY e outras
- Janela e Excel: Handle
- Conexão SQL: ConnectionString, IsClosed
- Tabela de PDF: DataTable, TableStartingPage, TableEndingPage, TableOrderInPage
- Sessão CMD: IsAlive, ProcessId
- Credencial: Username, Password
- Nó XML: Children, InnerText, InnerXML, Name, OuterXML, Parent, Value
- Erro: ActionIndex, ActionName, ErrorDetails, Location, Message, SubflowName

## Desktop: expressões com %

Fonte: https://learn.microsoft.com/en-us/power-automate/desktop-flows/variable-manipulation

- Notação %nome%: usa variável ou expressão; %% escreve o sinal
- Texto fixo na expressão: entre aspas
- Aritmética: + - * /; + também junta textos
- Comparação: =, <>, <, <=, >, >=
- Lógica: AND, OR, NOT
- Parênteses: mudam a prioridade
- Acesso a item: %Lista[0]%, trecho %Lista[2:4]% e %Linha['Coluna']%
- Acesso a propriedade: %Variavel.Propriedade%
- StartsWith(texto, busca, ignorarCaixa): testa o começo
- NotStartsWith(texto, busca, ignorarCaixa): nega o começo
- EndsWith(texto, busca, ignorarCaixa): testa o fim
- NotEndsWith(texto, busca, ignorarCaixa): nega o fim
- Contains(texto, busca, ignorarCaixa): testa se contém
- NotContains(texto, busca, ignorarCaixa): testa se não contém
- IsEmpty(texto): testa vazio
- IsNotEmpty(texto): testa preenchido
- Valor Blank: variável nula, também em propriedades

## Desktop: tratamento de erros

Fontes: https://learn.microsoft.com/en-us/power-automate/desktop-flows/errors , https://learn.microsoft.com/en-us/power-automate/desktop-flows/actions-reference/flowcontrol , https://learn.microsoft.com/en-us/power-automate/desktop-flows/self-healing

- Erro de tempo de design: impede rodar, por exemplo campo obrigatório vazio
- Erro de tempo de execução: exceção que para o fluxo
- Avisos: não impedem a execução
- Painel de erros: tipo, descrição, subfluxo e linha, com filtros
- Detalhe do erro: duplo clique mostra local e mensagem
- Repetir ação em caso de erro: quantidade e intervalo em segundos; padrão uma vez
- Continuar execução: ir para a próxima ação, repetir a ação ou ir para rótulo
- Regra Definir variável
- Regra Executar subfluxo
- Avançado: regra separada para cada exceção da ação
- Bloco de erro: mesmo tratamento para várias ações; a repetição recomeça do início do bloco
- Política de repetição do bloco: nenhuma, fixa ou exponencial
- Capturar erros de lógica no bloco: por exemplo índice fora da lista
- Tratar erros que encerram o fluxo: opção do bloco
- Erro personalizado no bloco: regra por nome, avaliada de cima para baixo
- Obter último erro: com opção de limpar
- Autorreparo (prévia): IA acha elemento não encontrado; ligado por ação {rede: IA na nuvem}

## Desktop: execução e depuração

Fontes: https://learn.microsoft.com/en-us/power-automate/desktop-flows/debugging-flow , https://learn.microsoft.com/en-us/power-automate/desktop-flows/designer-workspace , https://learn.microsoft.com/en-us/power-automate/desktop-flows/safe-stop

- Executar, pausar e parar no designer
- Ponto de interrupção: clique à esquerda do número da linha
- Executar próxima ação: uma por vez
- Modo de passos: liga no menu Depurar
- Passar por cima (Step over): roda o subfluxo inteiro e pausa
- Sair (Step out): termina o subfluxo e pausa na chamada
- Executar a partir daqui: ignora ações anteriores; não vale dentro de laço, condição ou bloco de erro
- Executar a partir daqui com valores padrão das variáveis
- Parada segura: pelo console, designer ou portal; espera a ação que verifica o pedido
- Depurar em picture-in-picture: menu Depurar

## Desktop: verificador de fluxo

Fonte: https://learn.microsoft.com/en-us/power-automate/desktop-flows/static-analysis

- Análise contínua: roda a cada mudança no designer
- Nota percentual: proporção de regras cumpridas
- Relatório: regra e quantidade de ações ou variáveis que a violam
- Configurar regras: ligar, desligar, gravidade e limites {rede: administração}
- Executar, ver e baixar resultados por solução {rede: portal}
- Regra: senha tratada sem segurança
- Regra: recursão entre dois subfluxos
- Regra: nome de variável acima de 40 caracteres
- Regra: entradas e saídas sem valor padrão
- Regra: mais de 25 variáveis de entrada e saída
- Regra: bloco de erro vazio
- Regra: mais de cinco níveis de Se aninhado
- Regra: Se incompleto
- Regra: laço infinito
- Regra: uso indevido de ações de espera
- Regra: espera fixa acima de 600 segundos
- Regra: ações nunca alcançadas
- Regra: subfluxo desnecessário

## Desktop: gravador

Fonte: https://learn.microsoft.com/en-us/power-automate/desktop-flows/recording-flow , https://learn.microsoft.com/en-us/power-automate/desktop-flows/designer-workspace

- Gravar, pausar e concluir: converte os passos em ações
- Comentar durante a gravação
- Excluir ação gravada ou redefinir tudo
- Destaque do elemento sob o mouse, com aviso de espera
- Modo de captura: UI Automation ou MSAA
- Abrir navegador pelo gravador: Edge, Chrome, Firefox e outros
- Detectar navegador já aberto
- Tela própria para lista suspensa: um ou mais valores
- Tela própria para data e hora em página web
- Tela própria para cor: código hexadecimal
- Digitar por IME: menu Preencher campo de texto
- Gravação por imagem: usa imagem e OCR
- Extrair texto de imagem: área do texto e âncora fixa
- Janelas: gera ações de mover e redimensionar

## Desktop: elementos de interface e seletores

Fontes: https://learn.microsoft.com/en-us/power-automate/desktop-flows/ui-elements , https://learn.microsoft.com/en-us/power-automate/desktop-flows/inspect-ui-elements , https://learn.microsoft.com/en-us/power-automate/desktop-flows/build-custom-selectors , https://learn.microsoft.com/en-us/power-automate/desktop-flows/test-selectors , https://learn.microsoft.com/en-us/power-automate/desktop-flows/repair-selector , https://learn.microsoft.com/en-us/power-automate/desktop-flows/ui-elements-fallback-mechanism , https://learn.microsoft.com/en-us/power-automate/desktop-flows/use-update-ui-elements-collections , https://learn.microsoft.com/en-us/power-automate/desktop-flows/ai-assisted-ui-automation-repair

- Adicionar elemento: Ctrl e clique esquerdo sobre o alvo
- Elementos de área de trabalho e de web: ícones diferentes no painel
- Tecnologias de seletor: UIA, UIA3 Raw e MSAA
- Vários seletores por elemento: tenta o próximo quando um falha
- Construtor de seletores: editor visual e de texto
- Renomear seletor
- Desabilitar seletor
- Operadores: igual, diferente, contém, começa com, termina com e expressão regular
- Variável no seletor: entre %; no editor visual só com "igual a"
- Seletor por texto: menu Capturar com base no texto
- Testar seletor: êxito com destaque, vários encontrados ou falha
- Testar todos os seletores: pula os desabilitados
- Reparar seletor: recapturar e combinar com o antigo
- Imagem como alternativa: usada quando os seletores falham
- Remover elementos não usados
- Inspecionar elementos: árvore com atributos e valores
- Coleção de elementos: importar, remover, publicar, editar e copiar {rede: Dataverse}
- Compartilhar coleção: usuário, usuário com compartilhamento ou coproprietário {rede: multiusuário}
- Reparo assistido por IA (prévia) {rede: IA na nuvem}

## Desktop: imagens

Fonte: https://learn.microsoft.com/en-us/power-automate/desktop-flows/images

- Capturar imagem: selecionar área com lupa
- Captura com temporizador: tempos prontos ou personalizado
- Pastas de imagens
- Renomear, excluir e visualizar
- Localizar usos
- Remover imagens não usadas
- Algoritmo de comparação: básico (melhor abaixo de 200x200 pixels) ou avançado
- Tolerância: diferença aceita

## Desktop: navegadores e áreas de trabalho virtuais

Fontes: https://learn.microsoft.com/en-us/power-automate/desktop-flows/install-browser-extensions , https://learn.microsoft.com/en-us/power-automate/desktop-flows/automation-web , https://learn.microsoft.com/en-us/power-automate/desktop-flows/virtual-desktops

- Extensões para Edge, Chrome e Firefox: instaladas por Ferramentas
- WebDriver: alternativa à extensão, na pasta própria e x64
- Navegador de automação embutido: baseado no Internet Explorer, com aviso de retirada
- Agente para áreas de trabalho virtuais: Citrix e RDP {rede: máquina remota}

## Desktop: formulário personalizado

Fonte: https://learn.microsoft.com/en-us/power-automate/desktop-flows/custom-forms

- Designer de formulário: com pré-visualização
- Entrada de texto: várias linhas, estilo, tamanho máximo e padrão de validação
- Entrada de número: mínimo e máximo
- Entrada de data: mínimo e máximo
- Entrada de hora: mínimo e máximo
- Alternância: valor ligado e desligado
- Conjunto de opções: única ou múltipla
- Entrada de arquivo
- Validação: obrigatório e mensagem de erro
- Aparência: espaçamento, separador, altura, cor, fonte e imagem de fundo

## Desktop: Power Fx

Fontes: https://learn.microsoft.com/en-us/power-automate/desktop-flows/power-fx , https://learn.microsoft.com/en-us/power-automate/desktop-flows/natural-language-powerfx , https://learn.microsoft.com/en-us/power-automate/desktop-flows/scoped-variables

- Ligar Power Fx: só na criação do fluxo
- Expressão começa com "="
- Índice começa em 1
- Nomes de variáveis diferenciam maiúsculas
- Variável precisa ser inicializada antes do uso
- Ação Se aceita uma única expressão condicional
- Subfluxo local e variável com escopo: não disponíveis com Power Fx
- Gerar fórmula por linguagem natural (prévia) {rede: IA na nuvem}

## Desktop: Funções do Power Fx

Fonte: https://learn.microsoft.com/en-us/power-platform/power-fx/formula-reference-desktop-flows

- Abs: valor absoluto
- Acos: arco cosseno
- Acot: arco cotangente
- AddColumns: acrescenta colunas à tabela
- And: E lógico
- Asin: arco seno
- Atan: arco tangente
- Atan2: arco tangente por coordenada
- Average: média
- Blank: valor nulo
- Boolean: converte em booliano
- Char: código em caractere
- Clear: esvazia coleção
- ClearCollect: esvazia e recarrega coleção
- Coalesce: primeiro valor não vazio
- Collect: cria ou alimenta coleção
- Concat: junta textos de uma tabela
- Concatenate: junta textos
- Cos: cosseno
- Cot: cotangente
- Count: conta registros numéricos
- CountA: conta não vazios
- CountIf: conta por condição
- CountRows: conta registros
- Date: data por ano, mês e dia
- DateAdd: soma período à data
- DateDiff: diferença entre datas
- DateTime: data e hora por partes
- DateTimeValue: texto em data e hora
- DateValue: texto em data
- Day: dia
- Dec2Hex: número em hexadecimal
- Decimal: texto em decimal
- Degrees: radianos em graus
- Distinct: remove repetidos
- DropColumns: retira colunas
- EDate: soma meses mantendo o dia
- EncodeHTML: escapa para HTML
- EncodeUrl: escapa para URL
- EndsWith: testa o fim do texto
- EOMonth: último dia do mês deslocado
- Error: cria ou repassa erro
- Exp: exponencial de e
- Filter: filtra tabela
- Find: posição de um texto em outro
- First: primeiro registro
- FirstN: primeiros N registros
- Float: texto em flutuante
- ForAll: repete para cada registro
- GUID: cria ou converte GUID
- Hex2Dec: hexadecimal em número
- Hour: hora
- If: escolhe por condição
- IfError: alternativa em caso de erro
- Index: registro por posição
- Int: arredonda para baixo
- IsBlank: testa nulo
- IsBlankOrError: testa nulo ou erro
- IsEmpty: testa tabela vazia
- IsError: testa erro
- IsNumeric: testa número
- IsToday: testa se é hoje
- Language: idioma do usuário
- Last: último registro
- LastN: últimos N registros
- Left: começo do texto
- Len: tamanho do texto
- Ln: logaritmo natural
- Log: logaritmo em qualquer base
- LookUp: busca um registro
- Lower: minúsculas
- Max: maior valor
- Mid: meio do texto
- Min: menor valor
- Minute: minuto
- Mod: resto
- Month: mês
- Not: inverte
- Now: data e hora atuais
- Or: OU lógico
- Patch: altera ou cria registro
- Pi: número pi
- PlainText: tira marcas HTML e XML
- Power: potência
- Proper: iniciais maiúsculas
- Radians: graus em radianos
- Rand: aleatório de 0 a 1
- RandBetween: aleatório entre dois números
- Remove: exclui registros
- RenameColumns: renomeia colunas
- Replace: troca por posição
- Right: fim do texto
- Round: arredonda
- RoundDown: arredonda para baixo
- RoundUp: arredonda para cima
- Search: busca texto em colunas
- Second: segundo
- Sequence: gera números em sequência
- Set: define variável
- ShowColumns: mantém só certas colunas
- Shuffle: embaralha
- Sin: seno
- Sort: ordena por fórmula
- SortByColumns: ordena por colunas
- Split: divide texto em tabela
- Sqrt: raiz quadrada
- StartsWith: testa o começo do texto
- StdevP: desvio padrão
- Substitute: troca por correspondência
- Sum: soma
- Summarize: agrupa e resume
- Switch: escolhe por valor
- Table: cria tabela temporária
- Tan: tangente
- Text: formata em texto
- Time: hora por partes
- TimeValue: texto em hora
- TimeZoneOffset: diferença para UTC em minutos
- Today: data atual
- Trim: tira espaços extras
- TrimEnds: tira espaços só das pontas
- Trunc: corta decimais
- UniChar: código Unicode em caractere
- Upper: maiúsculas
- Value: texto em número
- VarP: variância
- Weekday: dia da semana
- WeekNum: número da semana
- With: calcula sobre um registro
- Year: ano

## Ações do desktop: Variáveis

Fonte: https://learn.microsoft.com/en-us/power-automate/desktop-flows/actions-reference/variables

- Criar nova tabela de dados: editor visual
- Inserir linha na tabela de dados: no fim ou antes de um índice
- Excluir linha da tabela de dados: por índice
- Atualizar item da tabela de dados: coluna, linha e novo valor
- Localizar ou substituir na tabela de dados: tudo ou não, regex, maiúsculas, célula inteira; tudo ou por coluna
- Inserir coluna na tabela de dados: no fim ou antes de um índice
- Excluir coluna da tabela de dados: por índice ou nome
- Excluir linhas vazias da tabela de dados
- Excluir linhas duplicadas da tabela de dados
- Limpar tabela de dados: mantém cabeçalhos
- Classificar tabela de dados: coluna e ordem crescente ou decrescente
- Filtrar tabela de dados: regras e diferenciação de maiúsculas
- Mesclar tabelas de dados: colunas extras adicionadas, ignoradas ou com erro
- Unir tabelas de dados (join): interna, à esquerda ou completa, com regras
- Ler de variável de texto CSV: separador, cabeçalho, aparar campos ou larguras fixas
- Converter tabela de dados em texto: CSV com ou sem cabeçalho e separador
- Truncar número: parte inteira, parte decimal ou arredondar
- Gerar número aleatório: mínimo, máximo, vários números e repetição
- Limpar lista
- Remover item da lista: por índice ou valor, todas as ocorrências
- Classificar lista: até três propriedades
- Embaralhar lista
- Mesclar listas
- Inverter lista
- Remover itens duplicados da lista: opção de ignorar maiúsculas
- Localizar itens comuns das listas
- Subtrair listas: itens da primeira ausentes na segunda
- Recuperar coluna da tabela de dados em lista
- Converter JSON em objeto personalizado
- Converter objeto personalizado em JSON
- Adicionar item à lista
- Criar nova lista
- Aumentar variável: valor a somar
- Diminuir variável: valor a subtrair
- Executar expressão Power Fx
- Definir variável: cria ou sobrescreve

## Ações do desktop: Condicionais

Fonte: https://learn.microsoft.com/en-us/power-automate/desktop-flows/actions-reference/conditionals

- Se: dois operandos e operador
- Senão se: condição adicional
- Senão: ramo restante
- Alternar (Switch): valor a verificar
- Caso: operador e valor
- Caso padrão: quando nenhum caso serve
- Operadores: igual, diferente, maior, maior ou igual, menor, menor ou igual, contém, vazio, começa com, termina com e negativas

## Ações do desktop: Loops

Fonte: https://learn.microsoft.com/en-us/power-automate/desktop-flows/actions-reference/loops

- Loop: início, fim e incremento
- Condição de loop: repete enquanto for verdadeira
- Para cada: lista, tabela ou linha de dados
- Próximo loop: pula para a volta seguinte
- Sair do loop: encerra o laço

## Ações do desktop: Controle de fluxo

Fonte: https://learn.microsoft.com/en-us/power-automate/desktop-flows/actions-reference/flowcontrol

- Se parada segura solicitada: bloco de limpeza; opção de parar o fluxo
- Comentário
- Fim: fecha um bloco
- Região: agrupa ações com nome
- Fim da região
- Executar subfluxo: por nome ou expressão, com argumentos
- Sair do subfluxo
- Rótulo: destino nomeado
- Ir para: desvia para um rótulo
- Obter último erro: com opção de limpar
- Lançar erro personalizado: nome e mensagem
- Em erro do bloco: nome, repetição, regras e erros que encerram o fluxo
- Parar fluxo: com êxito ou com mensagem de erro
- Esperar: segundos

## Ações do desktop: Executar fluxo

Fonte: https://learn.microsoft.com/en-us/power-automate/desktop-flows/actions-reference/runflow

- Executar fluxo da área de trabalho: escolhe fluxo, passa entradas e recebe saídas
- Esperar o fluxo concluir: opção; exceção própria para falha e tempo esgotado

## Ações do desktop: Sistema

Fonte: https://learn.microsoft.com/en-us/power-automate/desktop-flows/actions-reference/system

- Se processo: em execução ou não; usuário opcional
- Aguardar processo: iniciar ou parar, com erro de tempo limite
- Executar aplicativo: caminho, argumentos, pasta, estilo da janela e espera (continuar, carregar ou concluir)
- Encerrar processo: por ID ou nome
- Ping: servidor e tempo limite {rede: outro computador}
- Definir variável de ambiente do Windows: usuário ou sistema
- Obter variável de ambiente do Windows: com escopo opcional
- Excluir variável de ambiente do Windows: usuário ou sistema

## Ações do desktop: Estação de trabalho

Fonte: https://learn.microsoft.com/en-us/power-automate/desktop-flows/actions-reference/workstation

- Imprimir documento: impressora padrão
- Obter impressora padrão
- Definir impressora padrão
- Mostrar área de trabalho: minimizar tudo ou restaurar
- Bloquear estação de trabalho
- Reproduzir som: do sistema (5 sons) ou arquivo WAV
- Esvaziar lixeira
- Fazer captura de tela: todas, principal, escolhida ou janela em primeiro plano; área de transferência ou arquivo (BMP, EMF, EXIF, GIF, JPG, PNG, TIFF, WMF)
- Controlar protetor de tela: habilitar, desabilitar, iniciar ou parar
- Obter resolução da tela: largura, altura, bits e frequência
- Definir resolução da tela: por monitor
- Fazer logoff do usuário: opção forçar
- Desligar computador: desligar, reiniciar, suspender ou hibernar; opção forçar

## Ações do desktop: Script

Fonte: https://learn.microsoft.com/en-us/power-automate/desktop-flows/actions-reference/scripting

- Executar comando DOS: pasta, tempo limite, página de código e saída
- Executar VBScript: tempo limite e saída
- Executar JavaScript: tempo limite e saída
- Executar script do PowerShell: tempo limite e saída
- Executar script Python: versão e pastas de módulos
- Executar script .NET: C# ou VB.NET, importações, referências e parâmetros
- Gerar script por linguagem natural (prévia) {rede: IA na nuvem}

## Ações do desktop: Arquivo

Fonte: https://learn.microsoft.com/en-us/power-automate/desktop-flows/actions-reference/file

- Se o arquivo existir: existe ou não
- Aguardar arquivo: criado ou excluído
- Copiar arquivo(s): não fazer nada ou sobrescrever
- Mover arquivo(s): não fazer nada ou sobrescrever
- Excluir arquivo(s)
- Renomear arquivo(s): novo nome, somar, remover ou trocar texto, extensão, data ou sequência
- Ler texto do arquivo: texto único ou lista de linhas, com codificação
- Gravar texto no arquivo: sobrescrever ou acrescentar, nova linha e codificação
- Ler do arquivo CSV: codificação, cabeçalho, aparar e separador ou larguras fixas
- Gravar no arquivo CSV: tabela, linha ou lista; cabeçalho e separador
- Obter parte do caminho do arquivo: raiz, pasta, nome, nome sem extensão ou extensão
- Obter arquivo temporário: cria vazio com nome único
- Converter arquivo em Base64
- Converter Base64 em arquivo
- Converter arquivo em dados binários
- Converter dados binários em arquivo

## Ações do desktop: Pasta

Fonte: https://learn.microsoft.com/en-us/power-automate/desktop-flows/actions-reference/folder

- Se a pasta existir: existe ou não
- Obter arquivos na pasta: filtro, subpastas, falha por acesso negado e ordenação em três níveis
- Obter subpastas na pasta: filtro, subpastas e ordenação em três níveis
- Criar pasta
- Excluir pasta: com conteúdo
- Esvaziar pasta: mantém a pasta
- Copiar pasta: não fazer nada ou sobrescrever
- Mover pasta
- Renomear pasta
- Obter pasta especial: por exemplo Área de Trabalho, Favoritos e Inicializar

## Ações do desktop: Compactação

Fonte: https://learn.microsoft.com/en-us/power-automate/desktop-flows/actions-reference/compression

- Compactar arquivos (ZIP): nível nenhum, mais rápido, equilibrado ou melhor; senha e comentário
- Descompactar arquivos: senha, máscara de inclusão e de exclusão

## Ações do desktop: Automação da interface do usuário

Fonte: https://learn.microsoft.com/en-us/power-automate/desktop-flows/actions-reference/uiautomation

- Obter detalhes da janela: título, texto, posição e tamanho ou processo
- Obter detalhes de elemento da janela: valor de um atributo
- Obter caixas de seleção marcadas na janela: nomes ou estado
- Obter botão de opção selecionado na janela: nome ou estado
- Extrair dados da janela: valor, lista ou tabela; para Excel ou variável
- Extrair dados da tabela: em tabela de dados
- Fazer captura de tela de elemento: área de transferência ou arquivo
- Focar campo de texto na janela
- Preencher campo de texto na janela: substituir ou acrescentar; simular ação
- Pressionar botão na janela: também simulado
- Selecionar botão de opção na janela
- Definir estado da caixa de seleção na janela
- Definir valor da lista suspensa na janela: limpar, por nome (com regex) ou por índice
- Obter janela: específica ou em primeiro plano
- Focalizar janela: por elemento, instância ou título/classe
- Definir estado da janela: restaurada, maximizada ou minimizada
- Definir visibilidade da janela: mostrar ou ocultar
- Mover janela: posição X e Y
- Redimensionar janela: largura e altura
- Fechar janela
- Se a janela contiver: elemento ou texto, com estado
- Aguardar conteúdo da janela: aparecer ou sumir elemento ou texto
- Se imagem: encontrada ou não na tela ou janela; região e tolerância
- Aguardar imagem: aparecer ou sumir, com tempo limite
- Usar área de trabalho: clicar em ícones e barra de tarefas
- Selecionar guia na janela
- Passar o mouse sobre elemento na janela
- Clicar em elemento na janela: esquerdo, direito, duplo, meio, pressionar ou soltar; posição e deslocamento
- Selecionar opção de menu na janela
- Arrastar e soltar elemento na janela: com deslocamentos
- Expandir ou recolher nó da árvore na janela
- Se janela: aberta ou não, em foco ou não
- Aguardar janela: abrir, fechar, ganhar ou perder foco

## Ações do desktop: HTTP

Fonte: https://learn.microsoft.com/en-us/power-automate/desktop-flows/actions-reference/web

- Baixar da Web: GET ou POST, em variável ou arquivo, com tempo limite, agente e credenciais {rede: chamada externa}
- Invocar serviço Web SOAP: endpoint, cabeçalhos e corpo {rede: chamada externa}
- Invocar serviço Web: GET, POST, CONNECT, HEAD, PUT, DELETE, OPTIONS, TRACE ou PATCH; anexos e autenticação {rede: chamada externa}

## Ações do desktop: Automação do navegador

Fonte: https://learn.microsoft.com/en-us/power-automate/desktop-flows/actions-reference/webautomation

- Iniciar novo Internet Explorer: nova ou existente; navegador de automação em retirada
- Iniciar novo Firefox: nova instância ou anexar por título, URL ou primeiro plano
- Iniciar novo Chrome: nova instância ou anexar por título, URL ou primeiro plano
- Iniciar novo Microsoft Edge: nova instância ou anexar por título, URL ou primeiro plano
- Opções de início: janela normal, maximizada ou minimizada; limpar cache e cookies; pasta de dados; extensão ou WebDriver
- Criar nova guia
- Ir para a página da Web: URL, voltar, avançar ou recarregar
- Clicar em link na página da Web: tipo de clique e clique físico
- Clicar em link de download na página: pasta de destino
- Executar função JavaScript na página
- Passar o mouse sobre elemento na página
- Fechar navegador
- Extrair dados da página: valores, listas, linhas ou tabelas, com paginação
- Obter detalhes da página: descrição, palavras-chave, título, texto, código-fonte ou URL
- Obter detalhes de elemento da página: valor de atributo
- Fazer captura de tela da página: página ou elemento
- Focar campo de texto na página
- Preencher campo de texto na página: emular digitação ou teclas físicas
- Definir estado da caixa de seleção na página
- Selecionar botão de opção na página
- Definir valor da lista suspensa na página: limpar, por nome ou índice
- Pressionar botão na página
- Se a página da Web contiver: elemento ou texto
- Aguardar conteúdo da página: elemento ou texto aparecer ou sumir
- Diálogo pop-up: fechar, pressionar botão ou nada

## Ações do desktop: Excel

Fonte: https://learn.microsoft.com/en-us/power-automate/desktop-flows/actions-reference/excel

- Iniciar Excel: em branco ou documento; visível, senha, só leitura, suplementos e macros
- Anexar ao Excel em execução
- Ler da planilha: célula, intervalo, seleção ou tudo; como texto e com cabeçalho
- Gravar na planilha: célula específica ou ativa
- Obter célula ativa
- Salvar Excel: salvar ou salvar como, com formato
- Fechar Excel: não salvar, salvar ou salvar como
- Definir planilha ativa: por índice ou nome
- Adicionar nova planilha: primeira ou última
- Obter primeira coluna ou linha livre
- Obter nome da coluna: a partir do número
- Limpar células
- Classificar células: tabela, intervalo ou planilha
- Filtrar células: tabela, intervalo ou planilha, com regras
- Limpar filtros: tudo ou uma coluna
- Obter célula vazia: primeira, na coluna, na linha ou todas
- Redimensionar colunas ou linhas: ajuste automático ou medida
- Executar macro do Excel
- Obter planilha ativa
- Obter todas as planilhas
- Excluir planilha: por índice ou nome
- Renomear planilha: por índice ou nome
- Copiar planilha: para a mesma ou outra instância; primeira ou última
- Ativar célula: absoluta ou relativa
- Selecionar células: absoluta, relativa ou nomeada
- Obter intervalo selecionado
- Copiar células: célula, intervalo ou seleção
- Colar células: célula específica ou ativa
- Excluir da planilha: célula ou intervalo, deslocando à esquerda ou acima
- Inserir linha: acima da indicada
- Excluir linha
- Inserir coluna: à esquerda da indicada
- Excluir coluna
- Localizar e substituir células: por linhas ou colunas, com filtros de texto
- Obter primeira linha livre na coluna
- Ler fórmula: de célula ou célula nomeada
- Obter intervalo da tabela: também tabela dinâmica
- Preencher células automaticamente
- Acrescentar células: planilha ativa ou células nomeadas
- Procurar intervalo (LOOKUP)
- Definir cor das células: nome ou hexadecimal

## Ações do desktop: Word

Fonte: https://learn.microsoft.com/en-us/power-automate/desktop-flows/actions-reference/word

- Iniciar Word: em branco ou documento; visível, só leitura e senhas
- Anexar ao Word em execução
- Salvar Word: salvar ou salvar como
- Fechar Word: não salvar, salvar ou salvar como
- Ler do documento do Word: tudo, páginas ou indicador
- Gravar no documento do Word: começo, fim, antes ou depois de indicador
- Inserir imagem no documento: de arquivo ou área de transferência; começo, fim, junto a indicador ou texto
- Localizar e substituir palavras: curingas, maiúsculas e palavra inteira

## Ações do desktop: AI Builder (prévia)

Fonte: https://learn.microsoft.com/en-us/power-automate/desktop-flows/actions-reference/aibuilder

- Criar texto com GPT {rede: IA na nuvem}
- Analisar sentimento do texto {rede: IA na nuvem}
- Detectar idioma do texto {rede: IA na nuvem}
- Extrair entidades padrão {rede: IA na nuvem}
- Processar documentos: com modelo treinado {rede: IA na nuvem}
- Reconhecer texto em imagem ou documento {rede: IA na nuvem}
- Traduzir texto {rede: IA na nuvem}

## Ações do desktop: Banco de dados

Fonte: https://learn.microsoft.com/en-us/power-automate/desktop-flows/actions-reference/database

- Abrir conexão SQL: OLE DB/ODBC, SQL Server ou Oracle; cadeia digitada ou montada por assistente
- Executar instrução SQL: por conexão ou cadeia, com tempo limite; resultado em tabela
- Fechar conexão SQL
- Gerar SQL com Copilot {rede: IA na nuvem}

## Ações do desktop: Access

Fonte: https://learn.microsoft.com/en-us/power-automate/desktop-flows/actions-reference/access

- Iniciar Access: caminho, visível, senha e exclusivo
- Ler tabela do Access
- Executar consulta do Access: seleção ou ação, com parâmetros
- Executar macro do Access: macro ou VBA, com parâmetros
- Fechar Access: salvar ou não

## Ações do desktop: E-mail

Fonte: https://learn.microsoft.com/en-us/power-automate/desktop-flows/actions-reference/email

- Recuperar mensagens de e-mail: IMAP, todas, lidas ou não lidas, filtros e anexos {rede: servidor de e-mail}
- Processar mensagens de e-mail: excluir, mover, marcar não lida ou as duas {rede: servidor de e-mail}
- Enviar e-mail: SMTP, CC, CCO, HTML e anexos {rede: servidor de e-mail}

## Ações do desktop: Exchange Server

Fonte: https://learn.microsoft.com/en-us/power-automate/desktop-flows/actions-reference/exchange

- Conectar ao servidor Exchange {rede: servidor}
- Recuperar mensagens do Exchange: caixa própria ou compartilhada e filtros {rede: servidor}
- Enviar mensagem do Exchange {rede: servidor}
- Processar mensagens do Exchange: mover, excluir ou marcar não lida {rede: servidor}

## Ações do desktop: Outlook

Fonte: https://learn.microsoft.com/en-us/power-automate/desktop-flows/actions-reference/outlook

- Iniciar Outlook
- Recuperar mensagens do Outlook: todas, lidas ou não lidas, filtros e anexos {rede: conta de e-mail}
- Enviar e-mail pelo Outlook: conta ou caixa compartilhada {rede: conta de e-mail}
- Processar mensagens no Outlook: excluir, mover ou marcar não lida {rede: conta de e-mail}
- Salvar mensagens do Outlook: TXT, OFT, MSG, MSG Unicode, HTML ou MHT
- Responder a mensagem do Outlook: responder, responder a todos ou encaminhar {rede: conta de e-mail}
- Fechar Outlook

## Ações do desktop: Caixas de mensagem

Fonte: https://learn.microsoft.com/en-us/power-automate/desktop-flows/actions-reference/display

- Exibir mensagem: 5 ícones, 6 conjuntos de botões, botão padrão, sempre no topo e fechamento automático
- Exibir caixa de entrada: linha única, senha ou várias linhas
- Exibir seleção de data: data única ou intervalo, com ou sem hora
- Exibir seleção em lista: única, múltipla, limitada à lista e pré-seleção com +
- Exibir seleção de arquivo: filtro, múltipla e verificação de existência
- Exibir seleção de pasta
- Exibir formulário personalizado

## Ações do desktop: Mouse e teclado

Fonte: https://learn.microsoft.com/en-us/power-automate/desktop-flows/actions-reference/mouseandkeyboard

- Bloquear entrada: mouse e teclado do usuário
- Obter posição do mouse: relativa à tela ou janela
- Mover mouse: tela, janela ou posição atual; instantâneo ou animado em três velocidades
- Mover mouse para imagem: ocorrência, posição relativa, clique e tolerância
- Mover mouse para texto na tela (OCR): regex, ocorrência e clique
- Enviar clique do mouse: oito tipos, espera e posição
- Enviar teclas: janela em primeiro plano, elemento, instância ou título; atraso e teclas de hardware
- Pressionar ou soltar tecla: Alt, Ctrl, Shift e Win
- Definir estado da tecla: Caps Lock, Num Lock ou Scroll Lock
- Aguardar mouse: ponteiro virar ou deixar de ser uma forma
- Obter identificador do teclado
- Aguardar tecla de atalho: com tempo limite opcional
- Definir identificador do teclado

## Ações do desktop: Área de transferência

Fonte: https://learn.microsoft.com/en-us/power-automate/desktop-flows/actions-reference/clipboard

- Obter texto da área de transferência
- Definir texto da área de transferência
- Limpar conteúdo da área de transferência

## Ações do desktop: Texto

Fonte: https://learn.microsoft.com/en-us/power-automate/desktop-flows/actions-reference/text

- Acrescentar linha ao texto
- Obter subtexto: do início ou posição, até o fim ou quantidade
- Cortar texto: antes, depois ou entre marcas
- Preencher texto (pad): à esquerda ou à direita
- Aparar texto: início, fim ou ambos
- Inverter texto
- Alterar maiúsculas/minúsculas: maiúsculas, minúsculas, título ou frase
- Converter texto em número
- Converter número em texto: casas decimais e separador de milhar
- Converter texto em data e hora: formato personalizado opcional
- Converter data e hora em texto: nove formatos padrão ou personalizado
- Criar texto aleatório: tipos de caracteres e tamanho
- Unir texto: sem delimitador, padrão (espaço, tab, linha) ou personalizado
- Dividir texto: delimitador padrão, personalizado ou regex
- Analisar texto: primeira ou todas as ocorrências, regex; devolve -1 se não achar
- Substituir texto: regex, maiúsculas e sequências de escape
- Escapar texto para expressão regular
- Reconhecer entidades no texto: 16 tipos e 14 idiomas
- Criar conteúdo HTML: editor de texto rico

## Ações do desktop: Data e hora

Fonte: https://learn.microsoft.com/en-us/power-automate/desktop-flows/actions-reference/datetime

- Adicionar à data e hora: segundos a anos; aceita negativo
- Subtrair datas: em segundos, minutos, horas ou dias
- Obter data e hora atuais: data ou data e hora, com fuso

## Ações do desktop: PDF

Fonte: https://learn.microsoft.com/en-us/power-automate/desktop-flows/actions-reference/pdf

- Extrair texto do PDF: todas, uma página ou intervalo; opção para dados estruturados
- Extrair tabelas do PDF: unir tabelas entre páginas e usar cabeçalho
- Extrair imagens do PDF: nome e pasta
- Extrair páginas para novo PDF: seleção de páginas
- Mesclar arquivos PDF: senhas por arquivo

## Ações do desktop: Sessão CMD

Fonte: https://learn.microsoft.com/en-us/power-automate/desktop-flows/actions-reference/cmd

- Abrir sessão CMD: pasta e página de código
- Ler da sessão CMD: separar saída de erro
- Gravar na sessão CMD: com Enter opcional
- Aguardar texto na sessão CMD: regex e tempo limite
- Fechar sessão CMD

## Ações do desktop: Emulação de terminal

Fonte: https://learn.microsoft.com/en-us/power-automate/desktop-flows/actions-reference/terminalemulation

- Abrir sessão de terminal: Micro Focus Reflection ou HLLAPI; IBM 3270 ou 5250 {rede: computador central}
- Fechar sessão de terminal {rede: computador central}
- Mover cursor na sessão de terminal {rede: computador central}
- Obter texto da sessão de terminal: campo, tela, cursor ou posição {rede: computador central}
- Definir texto na sessão de terminal: cursor ou campo {rede: computador central}
- Enviar tecla à sessão de terminal {rede: computador central}
- Aguardar texto na sessão de terminal: tela ou campo {rede: computador central}
- Procurar texto na sessão de terminal {rede: computador central}

## Ações do desktop: OCR

Fonte: https://learn.microsoft.com/en-us/power-automate/desktop-flows/actions-reference/ocr

- Se texto na tela (OCR): existe ou não; regex e região
- Aguardar texto na tela (OCR): aparecer ou sumir
- Extrair texto com OCR: tela, janela ou arquivo de imagem
- Mecanismo OCR do Windows: padrão, com idioma instalado
- Mecanismo Tesseract: inglês, alemão, espanhol, francês, italiano ou outro com arquivos próprios

## Ações do desktop: Criptografia

Fonte: https://learn.microsoft.com/en-us/power-automate/desktop-flows/actions-reference/cryptography

- Criptografar texto com AES: chave de 128, 192 ou 256 bits, 5 preenchimentos, sal e vetor
- Descriptografar texto com AES
- Criptografar do arquivo com AES
- Descriptografar para arquivo com AES
- Gerar hash do texto: SHA256, SHA384 ou SHA512
- Gerar hash do arquivo: SHA256, SHA384 ou SHA512
- Gerar hash do texto com chave: HMAC SHA256, SHA384 ou SHA512
- Gerar hash do arquivo com chave: HMAC SHA256, SHA384 ou SHA512

## Ações do desktop: PGP

Fonte: https://learn.microsoft.com/en-us/power-automate/desktop-flows/actions-reference/pgp

- Criptografar arquivo com PGP: AES-128, 192, 256, Triple DES ou CAST5; compactação e ASCII
- Descriptografar arquivo com PGP: chave privada e senha

## Ações do desktop: Serviços do Windows

Fonte: https://learn.microsoft.com/en-us/power-automate/desktop-flows/actions-reference/services

- Se serviço: em execução, pausado, parado, instalado ou não instalado
- Aguardar serviço: em execução, pausado ou parado
- Iniciar serviço
- Parar serviço
- Pausar serviço
- Retomar serviço

## Ações do desktop: XML

Fonte: https://learn.microsoft.com/en-us/power-automate/desktop-flows/actions-reference/xml

- Ler XML do arquivo
- Gravar XML em arquivo: formatação e recuo
- Executar expressão XPath: todos ou só o primeiro valor
- Obter atributo do elemento XML: tipo de retorno
- Definir atributo do elemento XML
- Remover atributo do elemento XML
- Obter valor do elemento XML: tipo de retorno
- Definir valor do elemento XML
- Inserir elemento XML
- Remover elemento XML

## Ações do desktop: FTP

Fonte: https://learn.microsoft.com/en-us/power-automate/desktop-flows/actions-reference/ftp

- Abrir conexão FTP: servidor, porta e modo ativo {rede: servidor FTP}
- Abrir conexão FTP segura: SFTP, FTPS explícito ou implícito {rede: servidor FTP}
- Listar diretório FTP {rede: servidor FTP}
- Fechar conexão {rede: servidor FTP}
- Mudar diretório de trabalho {rede: servidor FTP}
- Baixar arquivos: automático, binário ou ASCII {rede: servidor FTP}
- Baixar pastas {rede: servidor FTP}
- Carregar arquivos {rede: servidor FTP}
- Carregar pastas {rede: servidor FTP}
- Excluir arquivo FTP {rede: servidor FTP}
- Renomear arquivo FTP {rede: servidor FTP}
- Criar diretório FTP {rede: servidor FTP}
- Excluir diretório FTP {rede: servidor FTP}
- Invocar comando FTP {rede: servidor FTP}
- Sincronizar diretórios: baixar ou enviar {rede: servidor FTP}

## Ações do desktop: CyberArk

Fonte: https://learn.microsoft.com/en-us/power-automate/desktop-flows/actions-reference/cyberark

- Obter senha do CyberArk {rede: cofre externo}

## Ações do desktop: Active Directory

Fonte: https://learn.microsoft.com/en-us/power-automate/desktop-flows/actions-reference/activedirectory

- Conectar ao servidor {rede: domínio}
- Fechar conexão {rede: domínio}
- Criar grupo {rede: domínio}
- Obter informações do grupo {rede: domínio}
- Obter membros do grupo {rede: domínio}
- Modificar grupo {rede: domínio}
- Criar objeto {rede: domínio}
- Excluir objeto {rede: domínio}
- Mover objeto {rede: domínio}
- Renomear objeto {rede: domínio}
- Criar usuário {rede: domínio}
- Obter informações do usuário {rede: domínio}
- Modificar usuário {rede: domínio}
- Desbloquear usuário {rede: domínio}
- Atualizar informações do usuário {rede: domínio}

## Ações do desktop: AWS

Fonte: https://learn.microsoft.com/en-us/power-automate/desktop-flows/actions-reference/aws

- Criar sessão EC2 {rede: AWS}
- Encerrar sessão EC2 {rede: AWS}
- Iniciar instância EC2 {rede: AWS}
- Parar instância EC2 {rede: AWS}
- Reiniciar instância EC2 {rede: AWS}
- Obter instâncias EC2 disponíveis {rede: AWS}
- Descrever instâncias {rede: AWS}
- Criar instantâneo {rede: AWS}
- Descrever instantâneos {rede: AWS}
- Excluir instantâneo {rede: AWS}
- Criar volume {rede: AWS}
- Anexar volume {rede: AWS}
- Desanexar volume {rede: AWS}
- Descrever volumes {rede: AWS}
- Excluir volume {rede: AWS}

## Ações do desktop: Azure

Fonte: https://learn.microsoft.com/en-us/power-automate/desktop-flows/actions-reference/azure

- Criar sessão {rede: Azure}
- Encerrar sessão {rede: Azure}
- Obter assinaturas {rede: Azure}
- Obter grupos de recursos {rede: Azure}
- Criar grupo de recursos {rede: Azure}
- Excluir grupo de recursos {rede: Azure}
- Obter discos {rede: Azure}
- Anexar disco {rede: Azure}
- Desanexar disco {rede: Azure}
- Criar disco gerenciado {rede: Azure}
- Excluir disco {rede: Azure}
- Obter instantâneos {rede: Azure}
- Criar instantâneo {rede: Azure}
- Excluir instantâneo {rede: Azure}
- Obter máquinas virtuais {rede: Azure}
- Descrever máquina virtual {rede: Azure}
- Iniciar máquina virtual {rede: Azure}
- Parar máquina virtual {rede: Azure}
- Desligar máquina virtual {rede: Azure}
- Reiniciar máquina virtual {rede: Azure}

## Ações do desktop: Google Cognitive

Fonte: https://learn.microsoft.com/en-us/power-automate/desktop-flows/actions-reference/googlecognitive

- Analisar sentimento {rede: Google Cloud}
- Analisar entidades {rede: Google Cloud}
- Analisar sintaxe {rede: Google Cloud}
- Detecção de rótulos {rede: Google Cloud}
- Detecção de pontos de referência {rede: Google Cloud}
- Detecção de texto {rede: Google Cloud}
- Detecção de logotipo {rede: Google Cloud}
- Detecção de propriedades da imagem {rede: Google Cloud}
- Detecção de pesquisa segura {rede: Google Cloud}

## Ações do desktop: IBM Cognitive

Fonte: https://learn.microsoft.com/en-us/power-automate/desktop-flows/actions-reference/ibmcognitive

- Converter documento {rede: IBM}
- Traduzir {rede: IBM}
- Identificar idioma {rede: IBM}
- Analisar tom {rede: IBM}
- Classificar imagem {rede: IBM}

## Ações do desktop: Microsoft Cognitive

Fonte: https://learn.microsoft.com/en-us/power-automate/desktop-flows/actions-reference/microsoftcognitive

- Verificação ortográfica {rede: serviço Microsoft}
- Analisar imagem {rede: serviço Microsoft}
- Descrever imagem {rede: serviço Microsoft}
- OCR {rede: serviço Microsoft}
- Marcar imagem {rede: serviço Microsoft}
- Detectar idioma {rede: serviço Microsoft}
- Frases-chave {rede: serviço Microsoft}
- Sentimento {rede: serviço Microsoft}

## Ações do desktop: Registro em log

Fonte: https://learn.microsoft.com/en-us/power-automate/desktop-flows/actions-reference/logging

- Registrar mensagem: nível informação, aviso ou erro

## Ações do desktop: Gatilhos

Fonte: https://learn.microsoft.com/en-us/power-automate/desktop-flows/actions-reference/triggers

- Gatilho de evento de elemento: clique ou teclado, com modificadores, botão, tecla, pressionar ou soltar
- Modo de agendamento do gatilho: uma vez ou sequencial, com tempo limite

## Ações do desktop: Filas de trabalho

Fonte: https://learn.microsoft.com/en-us/power-automate/desktop-flows/actions-reference/workqueues

- Processar itens da fila: filtro FetchXML e repetição automática {rede: Dataverse}
- Atualizar item da fila: processado ou exceção, com notas {rede: Dataverse}
- Adicionar item à fila: prioridade alta, normal ou baixa, entrada, expiração e referência única {rede: Dataverse}
- Adicionar vários itens à fila: a partir de tabela {rede: Dataverse}
- Recolocar item com atraso {rede: Dataverse}
- Atualizar notas de processamento: ou limpar {rede: Dataverse}
- Obter itens da fila por filtro {rede: Dataverse}

## Ações do desktop: Conectores de nuvem

Fonte: https://learn.microsoft.com/en-us/power-automate/desktop-flows/actions-reference/cloudconnectors

- Conectores já incluídos: Dataverse, SharePoint, Excel Online, Forms, Teams, Outlook, OneDrive (dois), OneNote, RSS e Word Online {rede: nuvem}
- Adicionar outros conectores: pela biblioteca de ativos {rede: nuvem}
- Incorporar referência de conexão {rede: multiusuário}
- Usar conexão própria no console {rede: multiusuário}
- Enviar arquivo a conector: converter antes para binário {rede: nuvem}

## Ações do desktop: SAP

Fonte: https://learn.microsoft.com/en-us/power-automate/desktop-flows/actions-reference/sap

- Iniciar SAP {rede: sistema SAP}
- Anexar ao SAP em execução {rede: sistema SAP}
- Criar nova sessão SAP {rede: sistema SAP}
- Selecionar item de navegação SAP {rede: sistema SAP}
- Selecionar item de menu SAP {rede: sistema SAP}
- Fechar conexão SAP {rede: sistema SAP}
- Iniciar transação SAP {rede: sistema SAP}
- Encerrar transação SAP {rede: sistema SAP}
- Clicar em elemento SAP {rede: sistema SAP}
- Obter detalhes de elemento SAP {rede: sistema SAP}
- Preencher campo de texto SAP {rede: sistema SAP}

## Ações do desktop: Teste

Fonte: https://learn.microsoft.com/en-us/power-automate/desktop-flows/actions-reference/testing

- Testar um fluxo da área de trabalho: entradas e saídas
- Testar um subfluxo: só subfluxos locais
- Validar (Assert): expressão e mensagem de falha

## Ações do desktop: Ambiente do Power Automate

Fonte: https://learn.microsoft.com/en-us/power-automate/desktop-flows/actions-reference/powerautomateenvironment

- Obter metadados do ambiente {rede: Power Platform}
- Obter metadados do fluxo: por exemplo nome, ID e subfluxo atual
- Recuperar variável de ambiente {rede: Power Platform}
- Recuperar variáveis de ambiente: aceita resultado parcial {rede: Power Platform}

## Ações do desktop: Variáveis secretas

Fonte: https://learn.microsoft.com/en-us/power-automate/desktop-flows/actions-reference/powerautomatesecretvariables

- Obter credencial {rede: cofre do portal}

## Ações do desktop: Power Platform

Fonte: https://learn.microsoft.com/en-us/power-automate/desktop-flows/actions-reference/power-platform

- Executar Power App: abre aplicativo, passa entradas, recebe saídas e chama subfluxos locais {rede: Power Apps}

## Desktop: exceções das ações

Fonte: https://learn.microsoft.com/en-us/power-automate/desktop-flows/actions-reference (seção "Exceptions" de cada grupo; nomes resumidos, não é a lista integral)

- Variáveis: índice fora do intervalo, tipo incompatível, coluna inexistente, falha ao ler CSV, JSON ou objeto
- Script: falha do script, tempo esgotado, pasta não encontrada
- Sistema: aplicativo ou arquivo não encontrado, acesso negado, processo inexistente, tempo esgotado
- Estação de trabalho: impressora, captura, resolução, som e modo não interativo
- Arquivo: origem, destino ou arquivo inexistente; falha ao ler, gravar, mover ou converter
- Pasta: pasta inexistente; falha ao listar, criar, copiar, mover ou renomear
- Compactação: arquivo ZIP inválido ou não encontrado; falha ao compactar
- Interface: janela ou elemento não encontrado; clique, escrita, captura ou extração com falha
- Navegador: URL inválida, falha ao abrir, elemento não encontrado, JavaScript com falha
- Excel: documento, planilha, linha ou coluna não encontrados; macro ou gravação com falha
- Word: aplicativo não instalado, documento ausente ou só leitura
- Banco de dados: conexão inválida, provedor ausente, erro no SQL
- E-mail e Outlook: autenticação, pasta ou anexo inexistente, falha no envio
- Caixas de mensagem: não abrem em modo não interativo
- Mouse e teclado: imagem ou texto não encontrado, teclas inválidas, fora da tela
- Texto: posição fora do intervalo, conversão ou regex inválida
- PDF: arquivo ausente, senha inválida, página fora do intervalo
- CMD: sessão fechada, pasta inexistente, tempo esgotado
- OCR: mecanismo não criado, idioma não instalado, tempo esgotado
- Criptografia: falha ao criptografar, descriptografar ou gerar hash
- Serviços: serviço não encontrado, já em execução ou parado
- XML: documento ou XPath inválido, atributo inexistente
- FTP: login, conexão, permissão e transferência
- Executar fluxo: fluxo filho falhou ou esgotou o tempo

## Desktop: formas de executar

Fontes: https://learn.microsoft.com/en-us/power-automate/desktop-flows/trigger-desktop-flows , https://learn.microsoft.com/en-us/power-automate/desktop-flows/run-desktop-flows-url-shortcuts , https://learn.microsoft.com/en-us/power-automate/desktop-flows/run-desktop-flows-via-keyboard-shortcuts , https://learn.microsoft.com/en-us/power-automate/desktop-flows/run-unattended-desktop-flows , https://learn.microsoft.com/en-us/power-automate/desktop-flows/run-desktop-flows-sequentially , https://learn.microsoft.com/en-us/power-automate/desktop-flows/run-desktop-flows-concurrently , https://learn.microsoft.com/en-us/power-automate/desktop-flows/run-desktop-flows-pip , https://learn.microsoft.com/en-us/power-automate/schedule-desktop-flows

- Assistida local: pelo console
- Por atalho na área de trabalho: criado no menu do fluxo
- Por URL: navegador, Executar, prompt ou Agendador de Tarefas; usa ID ou nome
- Por atalho de teclado do fluxo
- Por fluxo de nuvem: ação Executar um fluxo criado com o desktop, até 70 execuções por minuto por conexão {rede: nuvem}
- Autônoma: entra na máquina, roda e sai {rede: nuvem}
- Reutilizar sessão do Windows: ligado na máquina {rede: nuvem}
- Vídeo da falha: últimos 60 segundos em execução autônoma, salvo na máquina {rede: nuvem}
- Fila por máquina: ordem por prioridade e hora {rede: nuvem}
- Simultânea no Windows Server: usuários diferentes {rede: servidor}
- Picture-in-picture, sessão filha: janela própria, com só visualização e sempre no topo
- Picture-in-picture, área de trabalho virtual (prévia): isolada, sem mouse, teclado ou imagem
- Gatilho agendado (prévia): minuto, hora, dia, semana ou mês, com fuso {rede: nuvem}
- Habilitar, desabilitar, editar e excluir gatilho agendado {rede: nuvem}
- Execução perdida do agendamento: não é recuperada {rede: nuvem}

## Desktop: notificações de execução

Fonte: https://learn.microsoft.com/en-us/power-automate/desktop-flows/runtime-notifications

- Notificação do Windows: em execução, pausado, parado, êxito ou erro
- Janela de monitoramento: todos os fluxos, com subfluxo e ação atuais
- Sem notificações

## Desktop: logs e histórico

Fontes: https://learn.microsoft.com/en-us/power-automate/desktop-flows/configure-desktop-flow-logs , https://learn.microsoft.com/en-us/power-automate/desktop-flows/monitor-run-details , https://learn.microsoft.com/en-us/power-automate/desktop-flows/monitor-desktop-flow-runs , https://learn.microsoft.com/en-us/power-automate/desktop-flows/desktop-flow-activity , https://learn.microsoft.com/en-us/power-automate/desktop-flows/how-to/delete-desktop-flow-run-history , https://learn.microsoft.com/en-us/power-automate/desktop-flows/flowchart-flow-designer

- Lista de execuções: data, fluxo, status e modo {rede: portal}
- Atualização automática: até 50 execuções {rede: portal}
- Ver todas as execuções do mesmo fluxo pai {rede: portal}
- Detalhes da execução: pais, início e linha do tempo do status {rede: portal}
- Detalhes por ação: início, subfluxo, índice, nome e duração
- Log progressivo: acompanha durante a execução, na versão 2 {rede: Dataverse}
- Versão do log: V1, V2 ou ambas {rede: Dataverse}
- Nível do log: completo, depuração ou personalizado
- Desativar log de uma ação: menu do nó
- Desligar logs de ação: configuração do ambiente {rede: administração}
- Eventos da fila: guardados por 7 dias, ajustável {rede: nuvem}
- Atividade: abas de execuções, erros, máquinas e execuções atuais, com filtros {rede: portal}
- Modelo do Power BI para a atividade {rede: Power BI}
- Copilot para analisar a atividade (prévia) {rede: IA na nuvem}
- Excluir histórico em massa: tarefa no Dataverse {rede: Dataverse}

## Desktop: versões, modelos e recuperação

Fontes: https://learn.microsoft.com/en-us/power-automate/desktop-flows/version-control , https://learn.microsoft.com/en-us/power-automate/desktop-flows/create-desktop-flow-templates , https://learn.microsoft.com/en-us/power-automate/desktop-flows/how-to/restore-deleted-desktop-flow , https://learn.microsoft.com/en-us/power-automate/desktop-flows/how-to/share-export-desktop-flows , https://learn.microsoft.com/en-us/power-automate/desktop-flows/alm/alm-diff

- Salvar rascunho: não altera a versão publicada
- Publicar: versão usada pelo console e pela nuvem
- Histórico de versões: data, usuário e marca (mais recente, publicada, antes publicada)
- Ver versão: só leitura
- Restaurar versão: vira o rascunho mais recente
- Comparar duas versões: ações, subfluxos, variáveis, elementos e imagens
- Criar modelo: Salvar como, tipo Modelo
- Publicar modelo: exigido para criar fluxos a partir dele
- Criar fluxo a partir de modelo: cópia independente
- Gerenciar modelo: editar, renomear, excluir, copiar, etiquetas e propriedades
- Compartilhar modelo {rede: multiusuário}
- Recuperar fluxo excluído: por solução ou cópia do ambiente {rede: Dataverse}
- Recuperar ações pelos dados locais: arquivo script.robin da pasta do console

## Desktop: casos de teste

Fonte: https://learn.microsoft.com/en-us/power-automate/desktop-flows/test-desktop-flows

- Novo caso de teste: nome e fluxo a testar
- Aba Testes no console
- Executar teste: pelo console ou designer
- Resultado: Aprovado ou Reprovado, com mensagem da validação
- Várias validações por teste

## Desktop: ações personalizadas

Fontes: https://learn.microsoft.com/en-us/power-automate/desktop-flows/create-custom-actions , https://learn.microsoft.com/en-us/power-automate/desktop-flows/upload-custom-actions , https://learn.microsoft.com/en-us/power-automate/desktop-flows/use-custom-actions , https://learn.microsoft.com/en-us/power-automate/desktop-flows/custom-actions

- Criar módulo: biblioteca de classes .NET Framework 4.7.2
- Descrições e nome amigável: arquivo Resources.resx, com traduções
- Exceções próprias da ação
- Categorias, subcategorias e ordem
- Ação condicional: devolve verdadeiro ou falso
- Seletores: variações de uma mesma ação
- Assinar DLLs e empacotar em .cab
- Enviar ao ambiente: até 30 MB {rede: ambiente}
- Editar, atualizar e excluir grupo {rede: ambiente}
- Compartilhar: usuário, usuário com compartilhamento ou coproprietário {rede: multiusuário}
- Incluir no fluxo: pela biblioteca de ativos {rede: ambiente}

## Desktop: Copilot

Fontes: https://learn.microsoft.com/en-us/power-automate/desktop-flows/copilot-in-power-automate-for-desktop , https://learn.microsoft.com/en-us/power-automate/desktop-flows/create-flow-using-ai-recorder , https://learn.microsoft.com/en-us/power-automate/desktop-flows/repair-at-runtime

- Criar fluxo por linguagem natural (prévia) {rede: IA na nuvem}
- Acrescentar ações a fluxo existente (prévia) {rede: IA na nuvem}
- Tirar dúvidas do produto {rede: IA na nuvem}
- Resumir ações e subfluxos {rede: IA na nuvem}
- Gravar com Copilot: descontinuado {rede: IA na nuvem}
- Reparo durante a execução: aplicar sempre, uma vez, manual ou cancelar; será substituído pelo autorreparo {rede: IA na nuvem}

## Desktop: máquinas, filas e conexões

Fontes: https://learn.microsoft.com/en-us/power-automate/desktop-flows/manage-machines , https://learn.microsoft.com/en-us/power-automate/desktop-flows/manage-machine-groups , https://learn.microsoft.com/en-us/power-automate/desktop-flows/hosted-machines , https://learn.microsoft.com/en-us/power-automate/desktop-flows/hosted-machine-groups , https://learn.microsoft.com/en-us/power-automate/desktop-flows/monitor-desktop-flow-queues , https://learn.microsoft.com/en-us/power-automate/desktop-flows/work-queues-manage , https://learn.microsoft.com/en-us/power-automate/desktop-flows/work-queues-bulk-import , https://learn.microsoft.com/en-us/power-automate/desktop-flows/desktop-flow-connections

- Registrar máquina no ambiente {rede: nuvem}
- Modo de manutenção: para as execuções da máquina ou grupo {rede: nuvem}
- Compartilhar ou excluir máquina {rede: multiusuário}
- Grupo de máquinas: criar, entrar com senha e trocar {rede: nuvem}
- Máquina hospedada {rede: nuvem}
- Grupo hospedado: ajusta a quantidade de robôs à carga {rede: nuvem}
- Fila de execuções: Em execução, Na fila e Próxima {rede: nuvem}
- Prioridade da execução: Alta ou Normal {rede: nuvem}
- Mover para o topo {rede: nuvem}
- Cancelar execução do fluxo pai {rede: nuvem}
- Criar fila de trabalho: nome, descrição, chave e SLA {rede: Dataverse}
- Editar, compartilhar ou excluir fila {rede: Dataverse}
- Criar ou editar item da fila {rede: Dataverse}
- Status do item: na fila, processando, processado, em espera e exceções {rede: Dataverse}
- SLA da fila: tempo de vida e limite de risco {rede: Dataverse}
- Importar itens em massa: CSV, Excel ou fluxo de nuvem {rede: Dataverse}
- Conexão com usuário e senha ou credencial {rede: nuvem}
- Conexão por entrada na conta: só execuções assistidas {rede: nuvem}

## Desktop: compartilhamento

Fontes: https://learn.microsoft.com/en-us/power-automate/desktop-flows/manage , https://learn.microsoft.com/en-us/power-automate/desktop-flows/run-only-user-role

- Compartilhar fluxo: com permissões por pessoa {rede: multiusuário}
- Alterar ou remover acesso {rede: multiusuário}
- Só execução: usuário roda sem editar {rede: multiusuário}
- Reatribuir proprietário {rede: multiusuário}
- Duplicar fluxo: Salvar como, no portal

## Desktop: solução de problemas

Fonte: https://learn.microsoft.com/en-us/power-automate/desktop-flows/troubleshooter

- Diagnóstico de conectividade {rede: serviços online}
- Diagnóstico de entrada na conta {rede: conta online}
- Diagnóstico do Dataverse {rede: Dataverse}
- Diagnóstico de automação de interface e web
- Diagnóstico de picture-in-picture
- Diagnóstico de instalação: tipo, .NET, WebView2 e Windows Update
- Diagnóstico de conectividade para execução pela nuvem {rede: nuvem}
- Log detalhado: liga e desliga, com aviso no console
- Exportar logs: arquivo .zip

## Desktop: atalhos de teclado

Fontes: https://learn.microsoft.com/en-us/power-automate/desktop-flows/debugging-flow , https://learn.microsoft.com/en-us/power-automate/desktop-flows/designer-workspace , https://learn.microsoft.com/en-us/power-automate/desktop-flows/flowchart-flow-designer , https://learn.microsoft.com/en-us/power-automate/desktop-flows/ui-elements

- F5: executar
- Ctrl+Pause: pausar
- F11: passar por cima, no modo de passos
- Shift+F11: sair do subfluxo, no modo de passos
- Ctrl+S: salvar
- Ctrl+F: pesquisar no fluxo
- Ctrl+clique esquerdo: capturar elemento de interface
- F2: renomear elemento de coleção
- Tab e Shift+Tab: próximo e anterior no fluxograma
- Setas: navegar entre nós
- Enter: abrir propriedades do nó
- Shift+F10 ou tecla de aplicativos: menu do nó
- Delete: excluir nós
- Ctrl+X: recortar nós
- Ctrl+C: copiar nós
- Ctrl+V: colar nós
- Ctrl+Z: desfazer
- Ctrl+Y: refazer
- Ctrl+B: abrir subfluxo ou fluxo chamado
- Alt+F5: executar a partir do nó
- Ctrl+Shift+setas: mover nó na tela
- Shift+Alt+setas: mudar ordem de execução
