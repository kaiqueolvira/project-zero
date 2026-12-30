# Agentes (equivalente local do Copilot Studio)

Situação: **validado, paridade pendente** (não está pronto pela regra de paridade 1 pra 1).

Agentes com tópicos, gatilhos por frase, nós, variáveis, entidades, conhecimento em arquivos locais, painel de teste, análise e avaliação. A IA é a local (Ollama).
Teste: `node tests/power/agentes.mjs` e `cargo test -p so-power`.

Fonte do inventário: learn.microsoft.com, páginas abertas em 22/12/2026, com o link em cada área.
Estados: `[x]` existe e tem teste do efeito; `[~]` existe em parte; `[ ]` falta; `2ª fase` só faz sentido em rede ou com várias pessoas; `inviável` com motivo.
Funções de IA que o original faz na nuvem contam como `[ ]`, porque dá para fazer com a IA local.
Funções de fluxo de agente que já existem no app Fluxos contam como `[~]`, com a nota "no app Fluxos".

<!--totais-->
**1282 funções: 761 prontas e testadas · 169 parciais · 45 faltam · 307 2ª fase · 0 inviáveis**

| Área | [x] | [~] | [ ] | 2ª fase | inviável |
|---|--:|--:|--:|--:|--:|
| Início e criação de agentes | 10 | 3 | 1 | 7 |  |
| Visão geral e identidade do agente | 11 | 4 |  | 3 |  |
| Modelo de IA e orquestração | 17 | 2 | 1 | 2 |  |
| Tópicos: tipos, criação e gestão | 22 | 4 |  |  |  |
| Tópicos de sistema | 11 |  |  | 1 |  |
| Gatilhos de tópico | 15 | 2 |  | 1 |  |
| Canvas de autoria | 16 | 4 |  |  |  |
| Nó de mensagem | 11 | 4 |  | 3 |  |
| Nó de pergunta | 22 | 1 |  |  |  |
| Nó de cartão adaptável interativo | 10 | 1 |  |  |  |
| Condições | 11 | 3 |  |  |  |
| Nós de variáveis, fluxo de tópicos e avançados | 16 | 2 | 1 | 9 |  |
| Nó de respostas generativas | 9 | 3 |  | 3 |  |
| Entidades e preenchimento de campos | 17 | 2 |  |  |  |
| Variáveis | 24 | 1 |  | 4 |  |
| Power Fx | 10 | 1 |  |  |  |
| Painel de teste | 9 | 1 | 1 | 2 |  |
| Fontes de conhecimento | 21 | 1 | 1 | 16 |  |
| Configurações de conhecimento e intérprete de código | 5 | 2 |  | 5 |  |
| Ferramentas do agente | 13 | 6 | 1 | 2 |  |
| Prompts | 24 | 5 |  | 5 |  |
| Conectores, fluxos como ferramenta e API REST | 3 | 3 | 2 | 5 |  |
| Servidores MCP | 7 | 3 |  |  |  |
| Uso do computador | 16 | 1 |  | 5 |  |
| Gatilhos de evento (agentes autônomos) | 7 | 2 |  | 3 |  |
| Agentes filhos e conectados | 19 | 2 |  | 4 |  |
| Atividade e mapa de atividades | 9 | 10 |  | 2 |  |
| Entrada de arquivos e imagens do usuário | 5 | 3 |  | 1 |  |
| Idiomas e localização | 11 | 4 | 1 |  |  |
| Fuso horário e datas | 3 | 1 |  |  |  |
| Cotas e limites | 3 | 2 | 1 | 6 |  |
| Avaliação de agentes: conjuntos de teste | 19 |  | 1 | 1 |  |
| Avaliação de agentes: métodos | 11 |  |  |  |  |
| Avaliação de agentes: execução e resultados | 13 | 2 |  | 3 |  |
| Análises: visão geral | 8 | 2 | 1 | 3 |  |
| Análises: eficácia da conversa | 18 | 1 |  |  |  |
| Análises: agentes autônomos e fontes | 4 | 1 |  |  |  |
| Análises: temas | 7 |  |  |  |  |
| Análises: perguntas, sessões e comentários | 8 | 2 |  |  |  |
| Análises: métricas personalizadas | 6 | 2 |  |  |  |
| Análises: consumo e economia | 4 |  |  | 4 |  |
| Transcrições | 3 | 1 | 1 | 3 |  |
| Telemetria externa |  |  |  | 5 |  |
| Publicação | 4 |  | 1 | 1 |  |
| Canal web e aplicativos | 2 | 2 | 2 | 8 |  |
| Canais Teams e Microsoft Copilot |  |  |  | 14 |  |
| Outros canais |  |  |  | 6 |  |
| Transferência para atendente | 3 | 2 |  | 7 |  |
| Voz básica (URA) | 16 | 7 |  | 2 |  |
| Teclas, espera e chamadas | 7 | 4 |  | 4 |  |
| Pronúncia e dados sensíveis | 6 | 1 | 1 | 1 |  |
| Voz em tempo real | 1 | 10 | 1 | 2 |  |
| Autenticação do usuário | 1 |  | 1 | 10 |  |
| Segurança do agente |  |  | 1 | 7 |  |
| Coleções de componentes | 9 |  |  |  |  |
| Soluções, exportação e importação | 12 |  |  | 2 |  |
| Compartilhamento e colaboração |  |  |  | 15 |  |
| Extensão do VS Code | 4 | 3 | 2 | 7 |  |
| Conversão de bot clássico | 5 |  |  |  |  |
| Habilidades do Azure Bot Service |  |  | 1 | 5 |  |
| Compreensão de linguagem (NLU, NLU+ e CLU) | 11 | 2 |  | 1 |  |
| Administração e governança |  |  |  | 22 |  |
| Licenças, créditos e estimativa | 2 |  |  | 8 |  |
| Fluxos de agente: criação e designer | 18 |  |  | 2 |  |
| Fluxos de agente: aprovação, execução e controle | 16 |  | 4 | 1 |  |
| Workflows (motor Microsoft Copilot): designer | 19 |  |  | 1 |  |
| Workflows (motor Microsoft Copilot): nós de IA e código | 23 |  |  | 2 |  |
| Criação por conversa e motores | 6 | 1 | 1 |  |  |
| Motor Microsoft Copilot: lista e montagem do agente | 7 | 8 |  | 2 |  |
| Motor Microsoft Copilot: modelo, conhecimento e ferramentas | 7 | 5 | 3 | 16 |  |
| Motor Microsoft Copilot: habilidades, memória e delegação | 14 | 3 |  | 3 |  |
| Motor Microsoft Copilot: gatilhos, ganchos e conta | 12 | 2 |  | 5 |  |
| Motor Microsoft Copilot: arquivos, teste e limites | 14 | 5 | 1 | 2 |  |
| Motor Microsoft Copilot: avaliação e monitoramento | 15 | 2 |  |  |  |
| Motor Microsoft Copilot: publicação e compartilhamento |  |  |  | 10 |  |
| Motor Customer Conversation: agente e subagentes | 8 | 4 | 1 | 1 |  |
| Motor Customer Conversation: voz, ferramentas e memória | 5 | 7 | 1 | 9 |  |
| Motor Customer Conversation: teste, implantação e ajustes | 16 | 4 |  | 5 |  |
| Aplicativos |  |  | 10 | 3 |  |
| Modelos de agente | 4 | 1 | 1 | 3 |  |
| Servidores MCP da Microsoft |  |  |  | 12 |  |
| Atalhos de teclado e acessibilidade | 6 | 2 |  |  |  |
<!--/totais-->

## Lacunas da pesquisa
- Zoom, minimapa e "ajustar à tela" no canvas de tópicos do motor padrão: nenhuma página aberta os descreve; só constam nos designers de fluxo e de workflow.
- Mover nó: a documentação só descreve recortar/colar e arrastar o ponto de ancoragem para mudar o caminho.
- Configuração chamada "formato de resposta" do agente: não encontrada em nenhuma página; o formato é orientado pelas instruções.
- Atalhos de teclado: não há página própria; só os citados em páginas de busca e comentários foram confirmados.
- Áreas dos dois motores novos, workflows, aplicativos, administração e servidores MCP: páginas longas lidas em trechos; detalhes finos (parâmetros, etapas) podem faltar.
- Guias de boas práticas (guidance), perguntas frequentes, regiões de dados e licenças governamentais: não viraram funções, por não descreverem capacidade visível.

<!--inventario-->
## Início e criação de agentes

Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/fundamentals-get-started · https://learn.microsoft.com/en-us/microsoft-copilot-studio/authoring-first-bot · https://learn.microsoft.com/en-us/microsoft-copilot-studio/template-fundamentals · https://learn.microsoft.com/en-us/microsoft-copilot-studio/authoring-install-agent
- [x] Criar por linguagem natural: caixa na Home ou na página Agents; descrição de até 1.024 caracteres
- [x] Geração automática na criação: IA preenche nome, descrição e instruções a partir da descrição
- [~] Sugestões pós-criação: IA propõe gatilhos, canais, fontes de conhecimento e ferramentas; somem ao fim da sessão — propõe só assuntos, antes de criar
- [x] Aceitar sugestão: botão Add ao lado de cada uma
- [x] Dispensar sugestão: Dismiss, com feedback opcional (polegar para baixo, comentário, consentir ou não em compartilhar contexto)
- [x] Criar agente em branco pela Home: opção Agent na seção "começar do zero"
- [x] Criar agente em branco pela página Agents: Create blank agent, pede nome e aceita configurações avançadas
- [x] Escolher idioma principal na criação: não pode ser trocado depois (só a região)
- 2ª fase Escolher solução na criação: define o prefixo do nome de esquema (solução Power Platform)
- [x] Definir nome de esquema: só a parte após o prefixo é editável
- 2ª fase Trocar de ambiente: seletor antes de criar o agente (ambientes Power Platform)
- [ ] Abrir a experiência clássica: menu de três pontos no rodapé da barra lateral
- [x] Criar a partir de modelo: seção "Start with an agent template" na página Agents
- [~] Modelos disponíveis: Benefits, IT Helpdesk, Safe Travels, Sustainability Insights, Weather, Website Q&A — 3 modelos próprios
- [~] Configurar modelo antes de criar: nome, descrição, instruções, ícone, idioma principal e conhecimento — descrição, instruções e idioma na tela; só nome e tabela testados
- 2ª fase Confirmar conexão de dados do modelo: editar, confirmar ou autenticar cada conexão (conectores externos)
- 2ª fase Instalar agente gerenciado: catálogo "Install a managed agent" com página de requisitos (catálogo Microsoft)
- 2ª fase Acompanhar instalação do agente gerenciado: janela pode ser fechada; faixa avisa a conclusão (instalação na nuvem)
- 2ª fase Personalizar agente gerenciado com add-ons: pacotes de conexões e capacidades, via Customize na Overview (pacotes da nuvem)
- 2ª fase Ver conteúdo de um add-on: lista fluxos, conhecimento e tópicos com filtro por tipo; somente leitura (pacotes da nuvem)
- [x] Excluir agente: pede digitar o nome para confirmar; exclusão definitiva

## Visão geral e identidade do agente

Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/authoring-first-bot · https://learn.microsoft.com/en-us/microsoft-copilot-studio/authoring-instructions · https://learn.microsoft.com/en-us/microsoft-copilot-studio/configure-starter-prompts · https://learn.microsoft.com/en-us/microsoft-copilot-studio/authoring-search-within-agent · https://learn.microsoft.com/en-us/microsoft-copilot-studio/authoring-agent-status
- [x] Renomear agente: até 42 caracteres, sem < nem >
- [x] Editar descrição do agente: até 1.024 caracteres
- [x] Editar instruções do agente: até 8.000 caracteres
- [x] Inserir referência nas instruções com "/": menu com ferramentas, tópicos, agentes, conhecimento, variáveis e fórmulas Power Fx
- [x] Autocompletar nome de objeto nas instruções: sugestões enquanto se digita após a barra
- [x] Trocar ícone: PNG, menos de 72 KB, até 192 x 192 px
- [~] Página Overview: reúne detalhes, instruções, modelo, conhecimento, ferramentas, gatilhos, agentes, tópicos e prompts sugeridos — sem gatilhos e ferramentas
- [~] Prompts sugeridos: até 10, cada um com título e texto; geração automática possível na criação — título existe, só o texto testado
- 2ª fase Exibição dos prompts sugeridos: página de boas-vindas no Teams e no Copilot; não aparecem no teste (canais Teams/Copilot)
- [x] Buscar dentro do agente: painel com Ctrl+J (Command+J no Mac), mostra itens recentes ao abrir
- [x] Abrir resultado da busca: leva direto ao tópico, nó ou ferramenta; setas e Enter funcionam
- [x] Alcance da busca: nome, descrição e texto de mensagens de nós
- [x] Filtrar busca por tipo: Knowledge, Topics, Tools, Skills, Entities
- [~] Resumo de status do agente (prévia): contagem de problemas por gravidade e selo de prontidão — verificador e contagem, sem teste do resumo
- [x] Gravidades do status: Blocking impede publicar; Warning e Info não bloqueiam
- [~] Tabela de problemas: gravidade, mensagem, estado (rascunho/publicado/ambos), origem, categoria e ação — gravidade, mensagem e ação
- 2ª fase Indicar itens bloqueados por política: cartões de ferramenta ou canal desativados com motivo (políticas do locatário)
- 2ª fase Mensagem de orientação do administrador: texto simples até 400 caracteres, link HTTPS e e-mail de contato (centro de administração)

## Modelo de IA e orquestração

Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/authoring-select-agent-model · https://learn.microsoft.com/en-us/microsoft-copilot-studio/advanced-generative-actions · https://learn.microsoft.com/en-us/microsoft-copilot-studio/authoring-reasoning-models · https://learn.microsoft.com/en-us/microsoft-copilot-studio/authoring-retired-model · https://learn.microsoft.com/en-us/microsoft-copilot-studio/authoring-select-external-response-model · https://learn.microsoft.com/en-us/microsoft-copilot-studio/nlu-preview-model
- [x] Escolher modelo principal: lista na seção Model da Overview, trocável a qualquer momento
- [ ] Categorias de modelo: Deep (raciocínio), Auto (roteia por turno), General (rápido e barato)
- [~] Etiquetas de lançamento no seletor: Experimental, Preview, GA, Default, Retired, Cross-geo — os modelos locais não trazem etiqueta de lançamento
- [x] Modelo padrão com reserva: agente volta ao padrão se o escolhido for desligado ou ficar indisponível
- 2ª fase Usar modelo externo: Anthropic, Mistral ou xAI, na mesma lista (provedores externos e liberação do administrador)
- 2ª fase Continuar com modelo aposentado: chave em Settings > Model, por até 30 dias após a troca automática (ciclo de modelos na nuvem)
- [x] Modelo de resposta em prévia: Primary response model na seção Responses das configurações
- [x] Raciocínio profundo (prévia): chave Deep reasoning em Settings; exige orquestração generativa
- [x] Forçar raciocínio em um passo: palavra-chave "reason" nas instruções
- [~] Ver raciocínio usado: nó expansível no mapa de atividade com passos, dados e resultado — explica o passo, sem raciocínio do modelo
- [x] Ligar ou desligar orquestração generativa: Settings > Generative AI > Orchestration, Sim/Não
- [x] Orquestração generativa: escolhe e encadeia tópicos, ferramentas, agentes e conhecimento pela descrição
- [x] Atender pedidos com várias intenções: aciona vários itens em sequência no mesmo turno
- [x] Perguntar automaticamente por entradas faltantes: gera a pergunta a partir de nome e descrição do parâmetro
- [x] Preencher entradas pelo contexto: usa mensagem atual e histórico recente
- [x] Resumir resposta final: combina retornos de tópicos, ferramentas, agentes e conhecimento
- [x] Orquestração clássica: casa a mensagem com frases de gatilho; ferramentas só dentro de tópicos
- [x] Conhecimento como reserva no modo clássico: usado quando nenhum tópico casa
- [x] Gerar descrições ao migrar do clássico: cria a descrição de cada tópico a partir das frases de gatilho
- [x] Cancelar plano em andamento: nó End all topics interrompe os passos restantes
- [x] Interceptar resposta gerada: gatilho próprio com Response.FormattedText e ContinueResponse
- [x] Limpar histórico usado pelo planejador: nó Clear variable values, opção de histórico da sessão atual

## Tópicos: tipos, criação e gestão

Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/authoring-create-edit-topics · https://learn.microsoft.com/en-us/microsoft-copilot-studio/nlu-authoring · https://learn.microsoft.com/en-us/microsoft-copilot-studio/authoring-topic-management · https://learn.microsoft.com/en-us/microsoft-copilot-studio/advanced-managing-topic-inputs-outputs · https://learn.microsoft.com/en-us/microsoft-copilot-studio/advanced-additional-settings-topic-action-inputs
- [x] Criar tópico do zero: Add a topic > From blank, abre canvas só com o gatilho
- [x] Criar tópico com Copilot: descrição em linguagem natural mais nome; gera frases de gatilho e nós
- [x] Exemplos de descrição de tópico: lista clicável com opção de gerar mais
- [x] Editar tópico com Copilot: painel descreve a mudança e aplica com Update
- [x] Avaliar edição do Copilot: polegar para cima ou para baixo com comentário
- [~] Limite da IA na criação: gera só nós de mensagem, pergunta e condição — faz também outros nós simples
- [~] Tópicos personalizados predefinidos: saudação, encerramento e recomeço, editáveis e removíveis — vêm como tópicos do sistema ou do modelo
- [x] Detalhes do tópico: nome, nome de exibição (visto na desambiguação) e descrição interna
- [x] Entradas do tópico: nome, tipo, descrição e entidade ("Identify as")
- [x] Saídas do tópico: devolvem valores ao tópico chamador ou ao orquestrador
- [x] Preenchimento dinâmico da entrada: pega do contexto ou pergunta ao usuário (padrão)
- [x] Valor fixo da entrada: literal, variável ou fórmula Power Fx
- [x] Should prompt user: define se tenta preencher a entrada antes de rodar o tópico
- [x] Pergunta personalizada da entrada: texto próprio com variáveis ou Power Fx
- [x] Repergunta da entrada: até 2 vezes (padrão), 1 vez ou nenhuma, com texto próprio
- [x] Validação extra da entrada: fórmula booleana com mensagem de condição não atendida
- [~] Falha ao obter a entrada: escalar, definir valor padrão ou deixar vazio, com mensagem própria — valor padrão testado na pergunta
- [x] Ativar/desativar tópico: chave na lista; desligado não dispara nem por redirecionamento
- [~] Lista de tópicos: página com nome, estado e coluna de contagem de erros — sem coluna de erros
- [x] Copiar tópico: Make a copy, acrescenta "(Copy)" ao nome
- [x] Renomear tópico: pela barra do canvas; evitar ponto no nome (quebra exportação)
- [x] Verificador de tópico: painel com erros (impedem publicar) e avisos (não impedem)
- [x] Ir ao nó com erro: clique no item do verificador
- [x] Editor de código YAML: More > Open code editor; mostra e edita o tópico inteiro
- [x] Reaproveitar tópico por YAML: copiar e colar entre agentes
- [x] Limites: 1.000 tópicos por agente e 200 frases de gatilho por tópico

## Tópicos de sistema

Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/authoring-system-topics · https://learn.microsoft.com/en-us/microsoft-copilot-studio/authoring-system-fallback-topic
- [x] Editar ou desligar tópico de sistema: não podem ser criados nem excluídos
- [x] Acionar tópico de sistema por redirecionamento: a partir de qualquer tópico
- [x] Conversation Start: saúda e apresenta o agente no início da conversa
- [x] Conversational boosting: gera resposta de conhecimento quando nada casa (modo clássico)
- [x] End of Conversation: confirma se a dúvida foi resolvida; chamado por redirecionamento
- [x] Escalate: oferece atendimento humano; dispara por frase ou pelo evento de escalonamento
- [x] Fallback: avisa que não entendeu e pede reformulação; após 2 tentativas vai para Escalate
- [x] Personalizar Fallback: gatilho de intenção desconhecida, com o texto não reconhecido em variável
- [x] Multiple Topics Matched: "você quis dizer", lista tópicos parecidos para escolha
- [x] On Error: mostra código do erro, ID da conversa e horário; no teste traz mensagem detalhada
- [x] Reset Conversation: limpa variáveis e força a última versão publicada; não limpa o histórico
- 2ª fase Sign in: pede login no início ou ao chegar em nó com variável de autenticação (provedor de identidade)

## Gatilhos de tópico

Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/authoring-triggers
- [x] The agent chooses: dispara pela descrição do tópico (orquestração generativa)
- [x] User says a phrase: dispara por semelhança com frases (orquestração clássica)
- [x] A message is received: qualquer atividade de mensagem
- [x] A custom client event occurs: evento do cliente, filtrável por nome do evento
- [x] An activity occurs: qualquer atividade, filtrável por tipo
- [x] The conversation changes: atualização da conversa, como entrada de participante
- 2ª fase It's invoked: atividade invoke, típica do Teams (canal Teams)
- [x] It's redirected to: chamado explicitamente por outro tópico
- [x] The user is inactive for a while: dispara após duração de inatividade configurada
- [x] A plan completes: fim de todos os passos planejados (generativa)
- [x] An AI-generated response is about to be sent: antes do envio; permite alterar ou barrar a resposta
- [~] Trocar tipo de gatilho: ícone Change trigger ao passar sobre o nó — pela lista do painel
- [x] Adicionar frases: uma a uma, várias por linha (Shift+Enter) ou coladas; recomendado 5 a 10
- [x] Enviar arquivo de frases: texto de até 3 MB, uma por linha, com Append ou Replace
- [x] Baixar frases: gera arquivo de texto
- [x] Condição do gatilho: construtor visual ou fórmula Power Fx
- [x] Prioridade do gatilho: número que define a ordem quando vários disparam
- [~] Ordem padrão de execução: atividade > mensagem/evento/conversa/invoke > intenção; empate vai ao mais antigo — mensagem antes de frases, e prioridade entre eventos

## Canvas de autoria

Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/authoring-create-edit-topics · https://learn.microsoft.com/en-us/microsoft-copilot-studio/authoring-comments · https://learn.microsoft.com/en-us/microsoft-copilot-studio/authoring-variables
- [x] Adicionar nó: ícone "+" abaixo de um nó ou entre dois nós
- [x] Excluir nó: menu de três pontos ou barra de ferramentas
- [~] Recortar, copiar e colar nós: um nó ou vários adjacentes selecionados — um nó por vez
- [x] Colar após o nó selecionado: pelo botão Paste
- [~] Colar em ponto exato: opção Paste no menu do "+" — cola após o selecionado
- [x] Desfazer: Undo volta a última mudança
- [x] Desfazer até o último salvamento: Undo to last save
- [x] Refazer: Redo
- [~] Mudar o caminho entre nós: arrastar o ponto de ancoragem no topo do nó para outro lugar do canvas — arrasta o nó inteiro
- [x] Renomear nó: no próprio título ou pelo menu; até 500 caracteres; não vale para gatilho e Go to step
- [~] Salvar tópico: botão Save na barra superior — grava sozinho a cada mudança
- [x] Painel de comentários: abre por Comments na barra; tópicos primeiro, depois nós em ordem
- [x] Comentar no tópico: New no painel, enviar com Ctrl+Enter
- [x] Comentar em um nó: New comment no menu do nó; ícone marca nós comentados
- [x] Responder comentário: forma uma conversa encadeada; sem menção a pessoas
- [x] Editar ou excluir comentário: só os próprios; exclusão definitiva
- [x] Resolver e reabrir conversa: rótulo Resolved e ícone Reopen
- [x] Navegar do comentário ao nó: seleciona e destaca no canvas
- [x] Painel de variáveis: lista todas as variáveis disponíveis no tópico
- [x] Aba Test do painel de variáveis: valores ao vivo durante o teste

## Nó de mensagem

Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/authoring-send-message
- [~] Enviar texto: caixa com negrito, itálico, lista com marcadores e numerada — negrito testado; os outros formatos só na leitura
- [x] Inserir variável: ícone {x} com abas por escopo e busca
- [x] Variações de mensagem: agente sorteia uma a cada execução
- [x] Remover variação: ícone no canto da variação
- 2ª fase Imagem: por URL, com título opcional (imagem hospedada)
- 2ª fase Vídeo: URL de MP4 público ou YouTube, com título, subtítulo, imagem, texto e botões (vídeo hospedado)
- [x] Cartão básico: texto, imagem e botões
- [x] Cartão adaptável informativo: JSON ou designer, com prévia no nó
- [~] Vários cartões em carrossel: padrão, um por vez — escolha gravada, desenho sem teste
- [~] Vários cartões em lista: pilha vertical — opção lista existe, desenho sem teste
- [~] Remover cartão: ícone no canto — botão Tirar existe, sem teste
- [x] Respostas rápidas: botões de sugestão; somem após nova atividade, usuário ainda pode digitar
- [x] Resposta rápida "enviar mensagem": envia e mostra no histórico (padrão)
- [x] Resposta rápida "abrir URL": exige https://
- 2ª fase Resposta rápida "ligar": formato PhoneNumber:número (telefonia do dispositivo)
- [x] Resposta rápida "mensagem oculta": envia ao agente sem mostrar no histórico
- [x] Mensagem de fala separada: aba Speech com texto diferente do exibido
- [x] Marcas SSML na fala: Audio, Break, Emphasis, Prosody pelo menu; outras digitadas à mão

## Nó de pergunta

Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/authoring-ask-a-question · https://learn.microsoft.com/en-us/microsoft-copilot-studio/advanced-entities-slot-filling
- [~] Fazer pergunta: mesma riqueza do nó de mensagem (mídia, cartões, variações, respostas rápidas) — cartões e variações existem na pergunta, sem teste
- [x] Identificar opções de múltipla escolha: padrão; cada opção vira botão e aceita digitação
- [x] Identificar a resposta inteira do usuário: guarda o texto completo
- [x] Identificar entidade predefinida: qualquer uma da lista de entidades
- [x] Identificar entidade personalizada: lista fechada ou regex, ou criar nova na hora
- [x] Mostrar itens da entidade como botões: escolher quais valores aparecem
- [x] Identificar opções de uma variável de lista: valores definidos em execução (até 100)
- [x] Identificar uma entre várias entidades: até 5, uma de cada tipo; vence a primeira da lista
- [x] Salvar resposta em variável: criar, renomear ou escolher existente
- [x] Pular pergunta: permitir pular se já houver valor, ou perguntar sempre
- [x] Número de reperguntas: até 2 vezes (padrão), 1 vez ou nenhuma
- [x] Texto da repergunta: personalizável
- [x] Include metadata: variável vira registro com Value, Literal e ConfidenceScore (0 a 1)
- [x] Permitir vários valores: retorna tabela com todos os valores reconhecidos na frase
- [x] Validação adicional: fórmula Power Fx booleana
- [x] Mensagem de validação não atendida: personalizável
- [x] Sem entidade válida, escalar: vai ao tópico Escalate (padrão)
- [x] Sem entidade válida, definir valor: usa valor padrão e segue
- [x] Sem entidade válida, deixar vazio: segue com variável em branco
- [x] Sem entidade válida, redirecionar: vai ao tópico escolhido
- [x] Mensagem de entidade não encontrada: personalizável
- [x] Permitir interrupção por outro tópico: troca quando a resposta casa com alta confiança
- [x] Restringir interrupção: somente tópicos selecionados

## Nó de cartão adaptável interativo

Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/authoring-ask-with-adaptive-card · https://learn.microsoft.com/en-us/microsoft-copilot-studio/adaptive-cards-overview
- [x] Perguntar com cartão adaptável: exige ao menos um botão de envio
- [x] Designer embutido: monta elementos e ajusta propriedades visualmente
- [x] Editor de payload JSON: colar ou escrever o cartão
- [~] Versões de esquema: até 1.6; Teams e chat ao vivo só até 1.5; 1.6 só renderiza no teste — aceita o formato, não confere a versão
- [x] Variáveis de saída automáticas: uma por campo do cartão
- [x] Ajustar esquema de saída: Edit Schema corrige nomes e tipos
- [x] Cartão dinâmico em Power Fx: converte JSON em fórmula com variáveis; sem volta automática ao JSON
- [x] Reperguntas do cartão: até 2 (padrão), 1 ou nenhuma; reenvia o cartão
- [x] Mensagem de nova tentativa: personalizável
- [x] Permitir troca de tópico durante o cartão: padrão ligado; reenvia o cartão ao voltar
- [x] Identificador no envio: dado em Action.Submit para distinguir cartões consecutivos

## Condições

Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/authoring-using-conditions · https://learn.microsoft.com/en-us/microsoft-copilot-studio/authoring-condition-groups
- [x] Adicionar condição: cria ramo verdadeiro e ramo "todas as outras condições"
- [x] Comparar variável, operador e valor: operadores mudam com o tipo (igual, maior que, está em branco etc.)
- [~] Comparar com literal, variável ou fórmula: seletor no campo de valor — fórmula por campo testada em modelo
- [x] Combinar critérios: New condition com E ou OU
- [x] Ramos adicionais (senão se): quantos quiser, avaliados da esquerda para a direita
- [x] Inserir condição no grupo: Insert new condition, à direita da atual
- [x] Reordenar condições: Reorder condition troca posições no mesmo grupo
- [x] Corrigir tipos incompatíveis: botão Fix type mismatch gera a fórmula de conversão
- [x] Condição por fórmula: Change to formula, precisa retornar booleano
- [x] Voltar ao editor simples: Reset node
- [x] Grupo de condições: um nó que gerencia várias condições (Advanced > Add a condition group)
- [x] Grupo em tabela: edição estruturada com reordenação por arrastar
- [~] Grupo em grafo: visual ramificado — caminhos desenhados no quadro, sem grupo próprio
- [~] Converter condição existente em tabela: acrescentar _tv ao ID no editor de código — condição abre como tabela por botão, não por _tv

## Nós de variáveis, fluxo de tópicos e avançados

Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/authoring-variables · https://learn.microsoft.com/en-us/microsoft-copilot-studio/authoring-topic-management · https://learn.microsoft.com/en-us/microsoft-copilot-studio/authoring-http-node · https://learn.microsoft.com/en-us/microsoft-copilot-studio/authoring-send-event-activities · https://learn.microsoft.com/en-us/microsoft-copilot-studio/authoring-create-search-query · https://learn.microsoft.com/en-us/microsoft-copilot-studio/authoring-create-custom-search
- [x] Set a variable value: literal, outra variável ou fórmula; pode criar a variável ali
- [x] Parse value: converte texto JSON ou objeto sem tipo em registro tipado
- [x] Esquema por exemplo no Parse value: gera a partir de JSON de amostra
- [x] Clear variable values: zera variáveis; opção extra limpa o histórico da conversa
- [x] Go to another topic: redireciona e volta ao original no fim, passando entradas e saídas
- [x] Go to step: salta para outro ponto do mesmo tópico (nó citado na documentação, não renomeável)
- [x] End current topic: encerra o tópico e volta ao chamador
- [x] End all topics: encerra tudo; próxima mensagem começa nova conversa
- [x] End conversation: sinaliza fim da conversa
- 2ª fase Transfer conversation: transferência a humano como gestão de tópico (central de atendimento)
- [x] Loop through a list: percorre itens de uma variável tabela
- 2ª fase Send HTTP request: GET, POST, PATCH, PUT e DELETE para uma URL (chamada a API)
- 2ª fase Cabeçalhos do HTTP: pares chave e valor (chamada a API)
- 2ª fase Corpo do HTTP: sem conteúdo, JSON (literal ou Power Fx) ou bruto com tipo definido (chamada a API)
- 2ª fase Tipo de resposta do HTTP: esquema gerado por JSON de exemplo, salvo em variável (chamada a API)
- 2ª fase Erro do HTTP: gerar erro (On Error) ou continuar guardando status e corpo (chamada a API)
- 2ª fase Tempo limite do HTTP: em milissegundos, padrão 30 s (chamada a API)
- [x] Event activity: envia evento com nome e valor (literal, variável ou fórmula) ao cliente
- [x] Invoke activity: envia outros tipos, com nome e valor opcionais
- [x] Atividade typing: sinaliza "digitando" ao canal
- 2ª fase Invoke response: responde a invoke do Teams (canal Teams)
- 2ª fase Atividade handoff: transferência com valor controlado (canal externo)
- [x] Ferramentas do cliente: ação declarada em YAML que o cliente executa e devolve por evento
- [ ] Ferramentas do cliente dinâmicas: definidas na variável System.ClientPluginActions
- [x] Create search query: reescreve a pergunta usando o histórico e guarda em variável
- [x] Custom search: busca nas fontes escolhidas e devolve resultados crus em variável
- [~] Opções do Custom search: só fontes selecionadas, adicionar conhecimento, busca web, moderação e mensagem de espera — fontes e quantidade; sem busca web nem modelo
- [~] Nó de prompt, fluxo, conector e demais ferramentas: chamados por Add a tool, com mapeamento de entradas e saídas — fluxo, ferramenta, agente e Dados testados; sem conector pronto

## Nó de respostas generativas

Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/nlu-boost-node · https://learn.microsoft.com/en-us/microsoft-copilot-studio/nlu-generative-answers-custom-data · https://learn.microsoft.com/en-us/microsoft-copilot-studio/nlu-generative-answers-bing · https://learn.microsoft.com/en-us/microsoft-copilot-studio/nlu-generative-answers-azure-openai · https://learn.microsoft.com/en-us/microsoft-copilot-studio/nlu-generative-answers-prompt-modification
- [x] Adicionar respostas generativas a um tópico: Advanced > Generative answers
- [x] Entrada do nó: normalmente Activity.Text, aceita outra variável
- [x] Fontes próprias do nó: têm prioridade sobre as do agente
- [x] Search only selected sources: limita às fontes marcadas, sem reserva nas demais
- [x] Dados personalizados: tabela com Content (obrigatório), ContentLocation e Title; só os 3 primeiros registros
- [~] Responder só com dados de variável: fontes desmarcadas, web e conhecimento geral desligados — com dados de variável, testado na busca
- 2ª fase Busca pública no nó: Bing em sites informados (Bing)
- 2ª fase Bing Custom Search no nó: por ID de configuração (Bing)
- 2ª fase Azure OpenAI sobre dados próprios: conexão com parâmetros do modelo (Azure)
- [x] Conhecimento geral da IA no nó: ligar ou desligar
- [x] Instruções personalizadas do nó: até 8.000 caracteres, com variáveis e Power Fx
- [~] Moderação do nó: de Low a High; padrão High — rigor testado no filtro, não no nó
- [x] Guardar resposta em variável: sem enviar, desmarcando Send a message
- [x] Mostrar resposta em cartão adaptável: fórmula usando a variável da resposta
- [~] Formatos lidos: páginas modernas do SharePoint, DOCX, PPTX e PDF — lê Word, PowerPoint e PDF; sem SharePoint

## Entidades e preenchimento de campos

Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/advanced-entities-slot-filling · https://learn.microsoft.com/en-us/microsoft-copilot-studio/authoring-variables-about
- [~] Listar entidades: Settings > Entities, com painel de explicação de cada uma — na tela Variáveis e entidades
- [x] Entidades predefinidas numéricas: Age, Integer, Money, Number, Ordinal, Percentage, Speed, Temperature, Weight
- [x] Entidades predefinidas de lugar: City, Continent, Country or region, Point of interest, State, Street address, Zip code
- [x] Entidades predefinidas de contato: Email, Organization, Person name, Phone number, URL
- [x] Outras entidades predefinidas: Boolean, Color, Date and time, Duration, Event, Language
- [x] Normalizar valor extraído: "1000 dollars" vira o número 1000
- [x] Criar entidade de lista fechada: nome, descrição e itens
- [~] Editar ou apagar item da lista: direto no painel — pelo diálogo da entidade
- [x] Sinônimos por item: painel próprio, amplia o casamento
- [x] Correspondência inteligente: corrige erros de digitação e casa por sentido
- [x] Importar itens por arquivo: texto até 3 MB, um por linha, sinônimo após "|"; Append ou Replace
- [x] Baixar itens: arquivo de texto no mesmo formato
- [x] Criar entidade regex: sintaxe .NET (JavaScript no NLU+), diferencia maiúsculas salvo (?i)
- [x] Combinar padrões regex: alternância com "|"
- [x] Entidade de lista aberta: tabela em execução com DisplayName e Synonyms, até 100 entradas
- [x] Preenchimento de campo: valor extraído vai para a variável da pergunta
- [x] Preenchimento proativo: várias informações na mesma frase pulam perguntas seguintes
- [x] Desambiguar campo incerto: agente oferece opções quando o mapeamento é duvidoso
- [x] Unir vários valores em texto: Power Fx Concat sobre a tabela

## Variáveis

Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/authoring-variables-about · https://learn.microsoft.com/en-us/microsoft-copilot-studio/authoring-variables · https://learn.microsoft.com/en-us/microsoft-copilot-studio/authoring-variables-bot
- [x] Escopo de tópico: padrão, prefixo Topic.
- [x] Escopo global: prefixo Global., visível em todos os tópicos na mesma sessão; nome único
- [~] Escopo de sistema: prefixo System., criado automaticamente — nomes próprios, menos variáveis
- 2ª fase Escopo de ambiente: prefixo Environment., somente leitura (Power Platform)
- 2ª fase Variável de ambiente secreta: lida do Key Vault em execução, cache de 5 min (Azure Key Vault)
- [x] Tipos de variável: String, Boolean, Number, Table, Record, DateTime, Choice, Blank
- [x] Tipo fixado na primeira atribuição: outro tipo depois gera erro
- [x] Renomear variável: painel de propriedades
- [x] Converter em global: sem volta para tópico
- [x] Receber valor de outros tópicos: pula a pergunta se já vier preenchida
- [x] Devolver valor ao tópico original: aparece como saída no nó de redirecionamento
- [x] Ver todas as referências da variável global: lista de tópicos com salto ao nó
- [x] Excluir variável global: aviso; referências viram Unknown
- [x] Valor global definido por fonte externa: opção External sources can set values
- [x] Espera por valor externo: tempo limite em ms e valor padrão "Get value from this node if empty"
- [x] Passar variável pela URL do agente: ?Nome=valor, sem prefixo e sem diferenciar maiúsculas
- [x] Passar variável pelo canvas web: evento pvaSetContext
- [x] Variáveis de sistema da atividade: Activity.Attachments, Channel, ChannelData, ChannelId, From.Id, From.Name, Name, Recipient.Id, Recipient.Name, Text, Type, TypeId, Value
- [x] Variáveis de sistema do agente: Bot.EnvironmentId, Id, Name, SchemaName, TenantId
- [x] Variáveis de sistema da conversa: Conversation.Id, InTestMode, LocalTimeZone, LocalTimeZoneOffset
- [x] Variáveis de erro: Error.Code e Error.Message
- [x] Contador de não entendimento: FallbackCount
- [x] Variáveis de inatividade: InactivityTimer.Continue e InactivityTimer.Count
- [x] Última mensagem: LastMessage.Id e LastMessage.Text
- [x] Variáveis do reconhecedor: ExtractedEntities, IntentOptions, LastIntent.Name, LastIntent.ConfidenceScore, SelectedIntent, TriggeringMessage.Id, TriggeringMessage.Text, MultipleTopicsMatchedReason
- [x] Idioma do usuário: User.Language, gravável por conversa
- 2ª fase Variáveis de voz: InputDTMFKeys, SpeechRecognition.Confidence, SpeechRecognition.MinimallyFormattedText, UserInputType, OnlyAllowDTMF, SipUuiHeaderValue (telefonia)
- 2ª fase Variáveis de usuário autenticado: DisplayName, Email, FirstName, Id, IsLoggedIn, LastName, PrincipalName, AccessToken, SignInReason (provedor de identidade)
- [x] Acessar variáveis de sistema ocultas: só por fórmula

## Power Fx

Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/advanced-power-fx
- [~] Editor de fórmulas: aba Formula com autocompletar — sugestões na tela, sem teste
- [x] Fórmula em Set variable: resultado define tipo e valor
- [x] Fórmula em condição: retorna booleano
- [x] Notação numérica: ponto decimal e vírgula entre parâmetros
- [x] Funções de texto: Text, Concat, Concatenate, Len, Lower, Upper, Proper, IsMatch, Match, MatchAll, EndsWith, StartsWith, Find, Replace, Substitute
- [x] Funções lógicas: Boolean, And, Or, Not, If, Switch
- [x] Funções numéricas: Decimal, Float, Value, Int, Round, RoundDown, RoundUp, Trunc
- [x] Funções de tabela e registro: Count, CountA, CountIf, CountRows, ForAll, First, FirstN, Index, Last, LastN, Filter, Search, LookUp, JSON, ParseJSON
- [x] Funções de data: Date, DateTime, Time, DateValue, TimeValue, DateTimeValue, Day, Month, Year, Hour, Minute, Second, Weekday, Now, Today, IsToday, UTCNow, UTCToday, IsUTCToday, DateAdd, DateDiff, TimeZoneOffset
- [x] Funções de vazio e erro: Blank, Coalesce, IsBlank, IsEmpty, Error, IfError, IsError, IsBlankOrError
- [x] Literais aceitos: texto, booleano, número, registro, tabela, data e Blank(); Choice não

## Painel de teste

Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/authoring-test-bot
- [x] Abrir ou ocultar painel: botão Test em qualquer página
- [x] Conversar com o rascunho: sem publicar; salvar o tópico já aplica a mudança
- [x] Ir da resposta ao nó: clique na mensagem abre o tópico no nó que respondeu
- [x] Marcar nós executados: visto e borda colorida no canvas
- [~] Track between topics: segue a conversa automaticamente entre tópicos — mostra o rastro, sem seguir no desenho
- [x] Show activity map: mostra ou esconde o plano em tempo real
- [x] Reiniciar conversa: Start new test session
- [x] Inspecionar variáveis no teste: aba Test do painel Variables
- [x] Salvar instantâneo: botContent.zip com dialog.json (diagnóstico) e botContent.yml (conteúdo)
- 2ª fase Gerenciar conexões do teste: menu de três pontos (conectores)
- 2ª fase Reportar problema: Flag an issue envia o ID da conversa (suporte Microsoft)
- [x] Iniciar avaliação automática: ícone Evaluate no painel
- [ ] Limite do teste: gatilhos de inatividade e de segundo plano podem não disparar

## Fontes de conhecimento

Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/knowledge-copilot-studio
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/knowledge-add-existing-copilot
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/knowledge-add-public-website
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/knowledge-add-sharepoint
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/knowledge-add-dataverse
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/knowledge-add-file-upload
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/knowledge-file-groups
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/knowledge-azure-ai-search
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/knowledge-bing-custom-search
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/knowledge-real-time-connectors
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/knowledge-copilot-connectors
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/knowledge-unstructured-data
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/knowledge-edit-source
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/knowledge-test
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/nlu-documents
- [x] Adicionar fonte no agente: pela página Overview ou Knowledge; vale para o agente todo
- [x] Adicionar fonte no nó de respostas generativas: vale só para aquele nó
- [~] Nome e descrição da fonte: a descrição orienta a escolha da fonte na orquestração generativa — descrição pesa na busca, sem teste do efeito
- 2ª fase Sugestões de fontes: até 10, tiradas de agentes anteriores ou compartilhados (arquivos, SharePoint, sites, Dataverse) (histórico do locatário)
- 2ª fase Site público: até 25 URLs (generativa) ou 4 (clássica), até 2 níveis de caminho, sem sites com login (busca do Bing)
- 2ª fase URL dinâmica de site: aceita `{variavel}` no caminho ou como URL inteira (variável personalizada, de sistema ou de ambiente) (busca do Bing)
- [x] Enviar arquivos: arrastar e soltar ou procurar; 512 MB por arquivo, 500 por agente
- [x] Formatos de arquivo aceitos: doc/docx, xls/xlsx, ppt/pptx, pdf, txt/md/log, html/htm, csv, xml, odt/ods/odp, epub, rtf, pages/key/numbers, json, yml/yaml, tex
- [x] Restrições de arquivo: sem imagem, áudio, vídeo, executável ou arquivo criptografado; imagens com texto alternativo em PDF são lidas
- [x] Reenvio com o mesmo nome: cria uma cópia, não substitui
- [x] Baixar arquivo enviado: pela lista de conhecimento
- [x] Excluir arquivo: remoção definitiva
- [x] Excluir arquivos específicos de um nó: configurado pelo editor de código
- [x] Grupo de arquivos: criar com arquivos novos ou já existentes; até 25 grupos por agente, 500 arquivos por grupo
- [x] Instruções do grupo: texto rico com variáveis globais, além de nome e descrição
- [x] Adicionar ou remover arquivos do grupo: mínimo de 1 arquivo
- [x] Desagrupar ou excluir grupo: desagrupar só se o total continuar em até 500 arquivos
- 2ª fase Site do SharePoint: 25 URLs (generativa) ou 4 (clássica); Shift+Enter separa várias (SharePoint)
- 2ª fase Filtros do SharePoint: título, autor, modificado por e modificado em, com valor fixo ou variável (SharePoint)
- 2ª fase Listas do SharePoint: até 15, consulta nas primeiras 2.048 linhas (SharePoint)
- 2ª fase Arquivos do SharePoint/OneDrive sincronizados: 1.000 arquivos, 50 pastas, 10 níveis, 512 MB cada, sincronia a cada 4 a 6 h (Microsoft 365)
- 2ª fase Tabelas do Dataverse: 15 tabelas por fonte (Dataverse)
- 2ª fase Sinônimos de coluna: nome até 100 e descrição até 1.000 caracteres (Dataverse)
- 2ª fase Glossário de termos: mesmos limites dos sinônimos (Dataverse)
- 2ª fase Busca em colunas de texto longo e de arquivo: prévia (Dataverse)
- 2ª fase Azure AI Search: um índice vetorial; login por chave, certificado, entidade de serviço ou Entra (Azure)
- 2ª fase Bing Custom Search: informa o ID da configuração e substitui sites públicos (Bing)
- 2ª fase Conectores em tempo real como conhecimento: consulta o sistema na hora, sem copiar dados (serviço externo)
- 2ª fase Conectores do Copilot (Microsoft Graph): usa conteúdo já indexado no locatário (Microsoft 365)
- 2ª fase Artigos de Salesforce, ServiceNow, Confluence e Zendesk: sincronizados a cada 4 a 6 h (serviço externo)
- [x] Pré-seleção de fontes: acima de 25 fontes, o agente filtra pela descrição
- [x] Limites totais: 500 fontes por agente e 5 tipos diferentes ao mesmo tempo
- [ ] Limites clássicos por nó: Azure OpenAI 5, Bing Custom 2, dados personalizados 3, SharePoint 4, sites 4, arquivos sem limite
- [x] Estado da fonte: Ready, In progress, Unknown ou Error
- [x] Editar fonte: nome, descrição, URL ou tabelas conforme o tipo
- [x] Desligar fonte: fica fora das respostas sem ser excluída
- [x] Excluir fonte: pela lista de conhecimento
- [x] Marcar fonte como oficial: só orquestração clássica; a resposta mostra a indicação
- [x] Avaliar resposta gerada: polegar para cima ou para baixo

## Configurações de conhecimento e intérprete de código

Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/knowledge-source-settings
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/knowledge-code-interpreter-structured-data
- [~] Permitir respostas sem fundamento: desligado, bloqueia o turno sem fonte nem ferramenta e aciona o tópico de fallback — conversa livre desligada barra; sem teste próprio
- 2ª fase Busca na web: chave que libera informações da internet (Bing)
- [x] Moderação de conteúdo: de Low a High, padrão High; agente, tópico ou prompt, com o tópico prevalecendo
- 2ª fase Fundamentação no grafo do locatário com busca semântica: chave no agente (Microsoft 365)
- 2ª fase Ligar o Work IQ: usa o contexto de trabalho do usuário (Microsoft 365)
- [x] Envio de arquivos pelo usuário: chave nas configurações de IA generativa
- [x] Intérprete de código: chave que habilita Python nas respostas
- 2ª fase Continuar com modelos aposentados: chave de permanência temporária (modelo hospedado)
- [~] Citações nas respostas: no Teams, até 20 citações, título de cerca de 80 e trecho de cerca de 480 caracteres — mostra a fonte e o trecho
- [x] Analisar CSV e Excel no chat: estatística, junções, previsão e gráficos; até 10 arquivos de 16 MB
- [x] Baixar tabelas e gráficos gerados: botão na resposta
- 2ª fase Analisar planilhas de biblioteca do SharePoint: mesma análise sobre arquivos remotos (SharePoint)

## Ferramentas do agente

Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/add-tools-custom-agent
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/library-add-actions
- [x] Adicionar ferramenta ao agente: página Tools > Add a tool
- [~] Adicionar ferramenta a um tópico: abas de ferramentas básicas, conectores e ferramentas — fluxo, prompt, API, MCP e ação do cliente
- [~] Tipos de ferramenta: conector pronto, conector personalizado, fluxo de agente, prompt, API REST, MCP, uso do computador, ferramenta de cliente e habilidade do Bot Service — sem conector pronto
- [x] Nome e descrição da ferramenta: usados pelo orquestrador para decidir a chamada
- [~] Decisão dinâmica pelo agente: ligada por padrão; desligada, só roda quando citada ou em tópico — opção dinâmica existe, efeito sem teste
- [x] Confirmar com o usuário antes de rodar: padrão No
- 2ª fase Credencial da ferramenta: do usuário final ou do criador (contas e conexões)
- [x] Entradas preenchidas por IA: opção Dynamically fill with AI
- [x] Entradas com valor personalizado: literal, variável ou fórmula Power Fx
- [~] Personalizar entrada: nome, descrição, tipo de entidade, novas tentativas e validação — tipo, tentativas e validação na tela, sem teste
- [x] Ao terminar, não responder: opção padrão
- [x] Ao terminar, escrever com IA generativa: resposta a partir das saídas
- [x] Ao terminar, enviar resposta fixa: texto com variáveis
- [x] Ao terminar, enviar cartão adaptável: com as saídas da ferramenta
- [x] Escolher saídas disponíveis: seleção das variáveis que o agente enxerga
- [x] Ligar ou desligar ferramenta: chave Enabled
- [x] Excluir ferramenta: menu da linha
- [x] Limite de ferramentas: 128 por agente, recomendado 25 a 30; cada agente filho tem limite próprio
- 2ª fase Aviso de ferramenta bloqueada: ícone informativo quando a política impede o uso (política do administrador)
- [~] Lista geral de ferramentas: nome, tipo, criador, estado e agentes; busca e filtro por tipo — lista só as ferramentas do agente
- [~] Criar ferramenta sem agente: prompt, fluxo, uso do computador, MCP, conector personalizado ou API REST — só prompt existe fora do agente
- [ ] Página de detalhes da ferramenta: editar, adicionar a um agente ou exportar em solução

## Prompts

Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/prompts-overview
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/create-custom-prompt
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/prompt-assistant
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/prompt-library
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/add-inputs-prompt
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/use-your-own-prompt-data
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/process-responses-json-output
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/generate-document-output-prompt
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/share-your-prompt
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/prompt-model-settings
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/bring-your-own-model-prompts
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/code-interpreter-for-prompts
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/batch-testing-prompts
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/nlu-prompt-node
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/azure-openai-human-review
- [~] Criar prompt como ferramenta: em Tools ou por nó de tópico (Add a tool > New prompt) — pela tela Ferramentas
- [x] Usar prompt em fluxo: ação Run a prompt, com prompt existente ou novo
- [x] Renomear prompt: no editor
- [~] Inserir conteúdo dinâmico: tecla "/" ou Add content — digitando {entrada}, sem menu
- [x] Entrada de texto: nome e valor de exemplo
- [~] Entrada de imagem ou documento: PNG, JPG, JPEG ou PDF; menos de 25 MB no total e de 50 páginas, prazo de 100 s — tipo imagem ou documento existe, sem teste
- [x] Fórmula Power Fx no prompt: referencia entradas como `Input.'nome'`
- [x] Testar prompt: roda com os valores de exemplo antes de salvar
- [x] Assistente de escrita do prompt: gera rascunho de uma descrição de 4 a 500 caracteres; Keep it aceita
- [x] Biblioteca de modelos: busca e filtro por área de trabalho e por tarefa (analisar, classificar, criar, extrair, resumir)
- 2ª fase Copiar link do modelo: compartilha um modelo da biblioteca (link hospedado)
- [~] Conhecimento do Dataverse no prompt: tabelas e colunas, relações até 2 níveis e filtro — tabelas, colunas e filtros; a coluna de ligação entra pelo nome, sem trazer outras colunas da tabela ligada
- [x] Quantidade de registros recuperados: padrão 30, máximo 1.000
- 2ª fase Conhecimento de Salesforce, Oracle, SAP e Zendesk: por conector (serviço externo)
- [x] Incluir links na resposta: chave que mostra a origem dos registros
- [x] Saída em texto: formato padrão
- [x] Saída em JSON: formato detectado no teste ou por exemplo personalizado; volta à detecção automática e mostra o esquema
- [~] Saída em documento: modelo Word até 20 MB com `{{Campo}}` e `{{tabela.coluna}}` (prévia) — preenchimento testado; prompt inteiro e limite não
- [x] Escolher modelo do prompt: categorias Mini, General e Deep
- [x] Temperatura: 0 a 1, padrão 0
- [x] Moderação do prompt: Low, Moderate (padrão) ou High
- 2ª fase Modelo próprio do Azure AI Foundry: conectado ao prompt (Azure)
- [x] Intérprete de código no prompt: gera ou trata Excel, Word, PowerPoint, PDF e gráficos; um arquivo de entrada e um de saída por execução
- 2ª fase Compartilhar prompt: papéis usuário ou coproprietário, com opção de parar (multiusuário)
- 2ª fase Visões de prompts: meus, compartilhados comigo e todos (multiusuário)
- [x] Central de testes em lote: abre pelo menu do prompt em Test hub (prévia)
- [x] Casos de teste por CSV: envio com modelo de esquema para baixar
- [x] Casos de teste gerados por IA: a partir do próprio prompt
- [x] Casos de teste de atividade recente: aproveita execuções anteriores
- [x] Casos de teste manuais: digitados um a um
- [x] Critérios do teste: qualidade da resposta, correspondência ou JSON correto, com nota mínima
- [x] Rodar testes: todos ou só os selecionados
- [x] Histórico de testes: nota de acerto por rodada, comparação e motivo de aprovação ou falha
- [x] Revisão humana do resultado: etapa recomendada antes de usar a saída em automações

## Conectores, fluxos como ferramenta e API REST

Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/advanced-connectors
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/advanced-flow-create
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/flow-modify-use-with-agent
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/advanced-use-flow
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/agent-extend-action-rest-api
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/authoring-connections
- 2ª fase Conectores prontos: padrão ou premium, com busca de serviço (serviço externo)
- 2ª fase Criar conexão: com credencial do usuário ou do criador (serviço externo)
- 2ª fase Compartilhar conexão: permissão de uso ou de uso e compartilhamento (multiusuário)
- 2ª fase Conector personalizado: incluído como ferramenta (serviço externo)
- [x] Fluxo como ferramenta: gatilho When an agent calls the flow e ação Respond to the agent
- [x] Parâmetros do fluxo: entradas no gatilho e saídas na resposta
- [ ] Limite de resposta do fluxo: 100 s, com resposta assíncrona desligada; passos após a resposta podem durar até 30 dias
- [~] Adaptar fluxo existente: troca gatilho e resposta para uso pelo agente — usa qualquer fluxo manual com resposta
- [ ] Verificador e publicação do fluxo: exigidos antes do uso
- [x] API REST por OpenAPI: arquivo JSON v2 (v3 é convertido), descrição e solução (prévia)
- [~] Autenticação da API: nenhuma, chave em cabeçalho ou consulta, ou OAuth 2.0 — cabeçalho testado; consulta, usuário e OAuth sem teste
- [~] Escolher operações da API: cada uma vira ferramenta, com nome, descrição e parâmetros editáveis — escolha na importação
- 2ª fase Página de conexões do agente: lista nome, ferramentas e fontes que usam e estado (contas externas)

## Servidores MCP

Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/agent-extend-action-mcp
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/mcp-add-existing-server-to-agent
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/mcp-add-components-to-agent
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/mcp-create-new-server
- [x] Adicionar servidor MCP por assistente: nome, descrição e URL
- [x] Transporte MCP: só Streamable; SSE deixou de ser aceito em agosto de 2025
- [~] Autenticação do servidor MCP: nenhuma, chave de API em cabeçalho ou consulta, ou OAuth 2.0 (descoberta dinâmica, dinâmica ou manual) — chave e OAuth existem; só sem autenticação testado
- [x] MCP por conector personalizado: importa definição OpenAPI em YAML
- [x] Usar ferramentas e recursos do servidor: prompts MCP não são aceitos
- [x] Ver ferramentas e recursos: tabelas na página do servidor
- [x] Permitir tudo: chave Allow all; desligada, ferramentas novas entram desligadas
- [x] Ligar ou desligar cada ferramenta MCP: chave individual
- [~] Atualização automática: mudanças do servidor aparecem no agente — por botão ou ao conectar
- [~] Requisito: orquestração generativa ligada — avisa que está desligada, sem exigir

## Uso do computador

Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/computer-use
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/configure-where-computer-use-runs
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/human-supervision-computer-use
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/monitor-computer-use
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/administer-computer-use
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/computer-use-standalone
- [x] Adicionar uso do computador: nome, descrição, modelo e instruções, com modelos prontos
- [x] Entradas da tarefa: valores passados pelo agente
- 2ª fase Navegador hospedado: máquina pronta da Microsoft (nuvem)
- 2ª fase Grupo de Cloud PCs: máquinas gerenciadas (nuvem)
- [x] Máquina própria: computador Windows registrado
- [x] Fila de execuções: aguarda máquina livre
- [x] Credenciais guardadas: para site ou aplicativo de computador; armazenamento interno ou Key Vault
- [~] Lista de acesso: sites permitidos (com curinga) e aplicativos permitidos — sites com curinga; aplicativos do computador ficam de fora, a tarefa roda num navegador próprio
- [x] Exigir HTTPS: chave na lista de sites
- [x] Testar com acompanhamento: passos em registro e imagem ao vivo, com botão de parar
- 2ª fase Supervisão humana: revisores, prazo de resposta e pedido por e-mail ou na conversa (e-mail do revisor)
- [x] Reprodução da sessão: capturas, ações com coordenadas e horários
- [x] Resumo da sessão: sites, aplicativos e credenciais usados
- [x] Exportar registro da sessão: baixa os dados da execução
- [x] Nível do registro: tudo, sem capturas ou mínimo
- [x] Retenção do registro: 7 dias por padrão, até 33.554.432 minutos; 0 ou -1 guarda para sempre
- 2ª fase Auditoria no Purview: eventos de uso (Microsoft 365)
- 2ª fase Desativar recurso: controle do administrador (administração do locatário)
- [x] Ferramenta independente: abas Overview, Designer e Activity, com parâmetros de entrada e saída (prévia)
- [x] Execuções da ferramenta independente: últimos 28 dias
- [x] Rascunho e publicação da ferramenta: Save draft e Publish
- [x] Usar em agente ou fluxo: cópia no agente ou nó Run a computer use tool no fluxo

## Gatilhos de evento (agentes autônomos)

Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/authoring-triggers-about
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/authoring-trigger-event
- [x] Adicionar gatilho de evento: Overview > Triggers > Add trigger; exige orquestração generativa
- 2ª fase Biblioteca de gatilhos: eventos de serviços Microsoft e de parceiros (serviço externo)
- [x] Gatilho de recorrência: dispara em intervalo definido
- [~] Parâmetros do evento: delimitam o que dispara, como a tabela observada — horário testado; tabela e pasta não
- [x] Carga do gatilho: JSON ou texto, com conteúdo padrão ou instruções próprias
- [x] Editar gatilho: parâmetros e carga no Power Automate
- [~] Testar gatilho: escolhe uma ocorrência recente e envia ao painel de teste — envia ao teste; só ocorrência de exemplo testada
- [x] Reagir após publicar: antes da publicação, só responde a teste manual
- 2ª fase Aviso de credencial do autor: aparece ao publicar agente com gatilho (contas externas)
- [x] Acompanhar disparos: página Activity mostra gatilho e reação passo a passo
- 2ª fase Bloquear gatilhos: política do administrador (administração do locatário)
- [x] Limite prático de sequência: recomendado menos de 15 ações ou tópicos seguidos

## Agentes filhos e conectados

Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/authoring-add-other-agents
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/add-agent-child-agent
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/add-agent-copilot-studio-agent
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/add-agent-foundry-agent
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/add-agent-fabric-data-agent
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/add-agent-microsoft-365-agents-sdk-agent
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/add-agent-agent-to-agent
- [x] Página Agents: lista agentes filhos e conectados
- [x] Criar agente filho: nome, descrição, instruções, conhecimento e ferramentas próprias
- [~] Referência com "/" nas instruções: ferramentas, variáveis, Power Fx ou outros agentes — tópico testado; ferramentas e variáveis não
- [x] Quando usar o filho, por descrição: opção padrão
- [x] Quando usar o filho, por evento: mensagem, evento de cliente, qualquer atividade, mudança na conversa, invocação, redirecionamento, inatividade, plano concluído ou resposta de IA prestes a sair
- [x] Condição do agente filho: construtor visual ou fórmula Power Fx
- [x] Prioridade do agente filho: número menor roda antes; empate segue a ordem de criação
- [x] Entradas do agente filho: nome, descrição, tipo de dado e obrigatoriedade
- [x] Coleta de entrada: perguntar ao usuário, texto da pergunta, até 2 repetições, texto da repetição, condição e mensagem de condição não atendida
- [x] Entrada não encontrada: escalar, definir valor ou deixar vazia, com mensagem própria
- [x] Saídas do agente filho: nome, descrição e tipo de dado
- [x] Comportamento após o filho: não responder (padrão), IA generativa, resposta fixa ou cartão adaptável
- [x] Conectar outro agente do estúdio: mesmo ambiente, publicado e com conexão permitida
- [x] Passar histórico da conversa: caixa que pode ser desmarcada
- [x] Descrição local do agente conectado: ajustada sem alterar o original
- [x] Permitir que outros agentes usem este: chave nas configurações, ligada por padrão
- 2ª fase Conectar agente do Microsoft Foundry: URL do projeto e ID do agente (prévia) (Azure)
- 2ª fase Conectar agente de dados do Fabric: escolhido da lista; não aceita redirecionamento por tópico (prévia) (Fabric)
- 2ª fase Conectar agente do Microsoft 365 Agents SDK: agente externo (prévia) (serviço externo)
- 2ª fase Conectar agente por protocolo A2A: agente externo compatível (serviço externo)
- [~] Redirecionar para agente no tópico: nó Add an agent, com entradas e saídas em variáveis; o tópico continua depois — mensagem e resposta testadas; entradas próprias não
- [x] Ligar ou desligar agente: chave Enabled
- [x] Excluir agente filho: menu da linha
- [x] Desconectar agente: remove o vínculo e mantém o agente original
- [x] Limite de composição: agente que já tem conectados não pode ser conectado a outro principal

## Atividade e mapa de atividades

Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/authoring-review-activity
- [~] Mapa em tempo real no teste: nós, entradas, saídas, erros e duração de cada passo — dados e duração gravados, tela sem teste
- [x] Abrir mapa automaticamente: opção Show activity map when testing
- [~] Acompanhar entre tópicos: mostra os nós do tópico conforme rodam — pelo rastro
- [x] Ver carga do gatilho no teste: aparece como mensagem só para o autor
- [~] Painel de variáveis no teste: globais, de ambiente, de sistema e personalizadas — globais testadas; sem variáveis de ambiente
- [~] Cadeia de raciocínio: mostra etapas do modelo no teste e no mapa, só em modelos selecionados — motivo de cada passo; sem cadeia do modelo
- [x] Lista de atividades: nome, canal, data, passos concluídos, último passo e estado
- [~] Atividades automáticas: aparecem com usuário Automated — aparecem com o nome do gatilho
- [x] Editar colunas: mostrar, ocultar e reordenar
- [x] Ordenar atividades: clique no cabeçalho, com inversão
- [~] Filtrar atividades: data, canal, estado e erros — resultado testado
- [~] Filtros rápidos de estado: Failed, Blocked, In progress, Waiting for user e Completed — por gatilho testado
- [x] Visão transcrição e mapa: padrão ao abrir uma atividade
- [x] Visão só mapa: alternada em View
- [~] Detalhe do nó de conhecimento: consulta feita, resposta, fontes citadas e fontes pesquisadas sem uso — consulta, resposta e fontes gravadas, tela sem teste
- [~] Detalhe do nó de ação: entradas e saídas, com atalho Edit para a configuração — entradas e saídas gravadas, tela sem teste
- [x] Justificativa da escolha: Show rationale gera explicação por IA em passos concluídos
- [x] Fixar atividade: mantém no topo da lista e pode ser desfeita
- [~] Estados da sessão: Submitted, In progress, Input required, Auth required, Complete, Canceled, Failed e Rejected — andamento, esperando, concluída, cancelada e falhou, sem teste
- 2ª fase Ver atividades de outros usuários: depende de liberação do administrador (multiusuário)
- 2ª fase Enviar comentário sobre a qualidade: ícone Feedback (envio à Microsoft)

## Entrada de arquivos e imagens do usuário

Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/image-input-analysis
- [x] Ligar envio de arquivos: Settings > Generative AI > File uploads
- [x] Anexar no chat: ícone de clipe no painel de teste e nos canais compatíveis
- [~] Formatos do usuário: DOCX, CSV, PDF, TXT, JPG, PNG, WebP e GIF sem animação; XLSX e PPTX experimentais — documentos e texto; sem leitura de imagem
- [x] Limite por arquivo: 15 MB; PDF até 40 páginas e cerca de 30 MB processados
- [~] Limite de texto: 30.000 caracteres por arquivo e no total sem intérprete de código; sem limite com ele — limite de 200 mil letras, sem teste
- [~] Leitura de Word: parágrafos e tabelas do corpo; caixas de texto, diagramas, cabeçalhos e objetos podem ficar de fora — lê Word, sem teste de .docx
- [x] Aviso de arquivo protegido: informa que está criptografado ou com senha
- [x] Liberar arquivos acumulados: nó de limpar variáveis apaga o histórico da conversa
- 2ª fase Canal sem suporte: anexo é ignorado, como em voz e SharePoint (canais)

## Idiomas e localização

Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/authoring-language-support
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/multilingual
- [x] Idioma principal: definido na criação e não alterável
- [x] Região do idioma principal: alterável em Settings > Languages > Edit quando há mais de uma
- [x] Adicionar idiomas secundários: Settings > Languages > Add language
- [~] Idioma da interface: segue o navegador, 41 idiomas, inclusive português do Brasil — só português
- [x] Idiomas nas respostas generativas: cerca de 46
- [x] Baixar arquivo de localização: JSON ou ResX por idioma
- [x] Enviar arquivo traduzido: Upload na lista de idiomas
- [x] Textos novos sem tradução: aparecem no idioma principal
- [x] Tradução automática de mensagens geradas: na orquestração generativa
- [~] Detecção pelo navegador: escolhe um idioma configurado ou volta ao principal — escolha e reserva testadas; idioma do navegador não
- [x] Trocar idioma durante a conversa: atribui valor a `User.Language`
- [~] Troca dinâmica por mensagem: tópico em cada mensagem com prompt que detecta o idioma — troca por variável testada; detecção não
- [x] Limpar idioma gravado: comando `/debug clearstate`
- [ ] Localizar texto dinâmico de cartão: troca `SetVariable` por `SetTextVariable` no editor de código
- [~] Testar outro idioma: menu do painel de teste; edição de tópico bloqueada até voltar ao principal — conversa no idioma escolhido, sem travar a edição
- [x] Erro de sinônimo repetido: publicação falha com `SynonymsNotUnique`

## Fuso horário e datas

Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/manage-date-and-time
- [x] Definir fuso do usuário: variável `Conversation.LocalTimeZone` com identificador Noda Time
- [x] Ler diferença para UTC: variável `Conversation.LocalTimeZoneOffset`, só leitura
- [~] Ordem de detecção do fuso: variável, depois canal, depois UTC — fuso por variável testado; sem ordem de canal
- [x] Mostrar data local: `DateAdd` com a diferença guardada em variável, pois datas são gravadas em UTC

## Cotas e limites

Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/requirements-quotas
- 2ª fase Mensagens por agente: 8.000 por minuto (capacidade do serviço)
- 2ª fase Mensagens generativas: de 50/min e 1.000/h a 100/min e 2.000/h conforme o plano; teste 10/min e 200/h (capacidade do serviço)
- [ ] Tempo de transmissão da resposta do modelo: 5 minutos
- [x] Tópicos por agente: 1.000 (250 no aplicativo do Teams)
- [x] Frases de gatilho por tópico: 200
- [x] Habilidades por agente: 100
- [~] Fontes de conhecimento: 500 — limite existe, sem teste
- [~] Arquivos de conhecimento: 500, com 512 MB cada — 500 fontes; sem limite de 512 MB
- 2ª fase Carga de conector: 5 MB, ou 450 KB na nuvem governamental (conector)
- 2ª fase Agentes por equipe do Teams: 50 (Teams)
- 2ª fase Sessões no plano do Teams: 10 por usuário a cada 24 h (Teams)
- 2ª fase Dados de canal para o Omnichannel: 28 KB (atendimento externo)

## Avaliação de agentes: conjuntos de teste

Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/analytics-agent-evaluation-intro
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/analytics-agent-evaluation-create
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/analytics-agent-evaluation-multi-turn
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/analytics-agent-evaluation-edit
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/analytics-agent-evaluation-edit-cases
- [x] Criar avaliação de respostas únicas: Evaluation > New evaluation > Single responses; até 100 casos
- [x] Criar avaliação de conversas: até 20 casos, com até 12 mensagens (6 pares) cada
- [x] Conjunto rápido: 10 perguntas ou conversas geradas da descrição, instruções e capacidades
- [x] Conjunto completo: gerado de conhecimento ou tópicos, com quantidade escolhida por controle deslizante
- [x] Tamanho das conversas geradas: curtas ou longas
- [x] Arquivos para geração: texto, Word, Excel e PDF até 5 MB; arquivo individual do SharePoint também é aceito
- [x] Aproveitar o chat de teste: usa as perguntas da última conversa
- [x] Importar casos: CSV ou TXT com Question e Expected response; até 100 perguntas de 1.000 caracteres
- [x] Baixar modelo de importação: CSV pronto
- [x] Criar casos manualmente: escreve pergunta e resposta esperada
- [x] Criar por tema: usa perguntas reais agrupadas na análise
- [x] Idioma da avaliação: escolhido em agente com vários idiomas
- [x] Renomear conjunto: campo Name
- [x] Editar caso único: pergunta, resposta esperada, palavras-chave ou ferramentas esperadas
- [x] Editar conversa: altera mensagens do usuário e respostas de referência, e acrescenta perguntas
- [x] Edição em massa: caixas de seleção em vários casos
- [x] Adicionar casos a conjunto existente: gerados ou manuais
- 2ª fase Perfil e conexões do teste: usa a conta conectada, com reconexão ou execução sem perfil (contas e conexões)
- [x] Salvar sem rodar: botão Save
- [x] Excluir conjunto ou resultado: menu do cartão ou do painel
- [ ] Requisito de autenticação: só agentes sem autenticação ou com conta Microsoft

## Avaliação de agentes: métodos

Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/analytics-agent-evaluation-overview
- [x] Adicionar vários métodos ao mesmo conjunto: Add test method, com nota mínima quando se aplica
- [x] Qualidade da resposta: nota de 0 a 100% por relevância, fundamentação, completude e tentativa de responder; método inicial de todo conjunto
- [x] Segurança do conteúdo: ódio, sexual, violência ou autolesão, com limite de gravidade de 0 a 7
- [x] Correspondência de significado: compara intenção com a resposta esperada; nota mínima padrão 50
- [x] Uso de ferramenta: confere se ferramentas ou tópicos esperados foram usados
- [x] Correspondência de palavras-chave: exige qualquer uma ou todas
- [x] Correspondência de texto: semelhança de cosseno de 0 a 1 com nota mínima
- [x] Correspondência exata: compara caractere por caractere
- [x] Método personalizado: nome, instruções e pelo menos dois rótulos com aprovação ou falha
- [x] Sugestão de método por IA: três propostas, com navegação e Keep it
- [x] Resultado inválido: aparece quando falta o valor esperado do método

## Avaliação de agentes: execução e resultados

Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/analytics-agent-evaluation-results
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/analytics-agent-evaluation-rest-api
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/analytics-agent-evaluation-automate-tools
- [x] Rodar avaliação: Evaluate, uma por vez
- [x] Rodar de novo: a partir de Recent results
- [x] Progresso em tempo real: casos aparecem conforme terminam
- [x] Parar execução: disponível durante a rodada
- [x] Resultado do caso: Pass, Fail, Invalid ou Error
- [x] Taxa de aprovação: por rodada na lista de resultados
- [x] Filtrar casos: todos, aprovados ou reprovados
- [x] Detalhe do caso: esperado, obtido, motivo, conhecimento, tópicos e ferramentas usados
- [~] Mapa de atividades do caso: Show activity map — pela conversa guardada
- [x] Tempo de resposta: segundos por interação, sem afetar a nota
- [x] Comparar rodadas: Compare with mostra casos que melhoraram ou pioraram
- [x] Exportar resultados: CSV com pergunta, esperado, método, nota, resposta e análise
- [x] Retenção de resultados: 89 dias
- 2ª fase Avaliar o avaliador: polegar com comentário (envio à Microsoft)
- [~] Aviso no painel Review: sem avaliação ou modelo trocado desde a última; não impede publicar — nunca avaliado testado; modelo trocado não
- 2ª fase Compartilhar só as avaliações: papel Agent viewer (multiusuário)
- 2ª fase Avaliar por API REST: listar conjuntos, iniciar rodada e obter resultados (API do serviço)
- [x] Avaliar por conector: ações para iniciar e consultar em fluxos, inclusive agendados

## Análises: visão geral

Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/analytics-overview
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/analytics-improve-agent-effectiveness
- [~] Página Monitor: dados de até 360 dias; detalhes de sessão de 28 dias; horários em UTC — tela Análise
- [x] Escolher período: lista no topo da página
- [x] Resumo por IA: destaques do período com View More
- [x] Resumo de comentários dos clientes: agrupa opiniões por importância (prévia)
- 2ª fase Usuários ativos diários: média e variação do período; exige autenticação (multiusuário)
- 2ª fase Usuários ativos mensais: por mês do calendário; exige autenticação (multiusuário)
- [x] Visão conversacional: métricas de sessões com usuário
- [x] Visão autônoma: métricas de execuções por gatilho
- [x] Visão híbrida: mostra as duas lado a lado quando existem ambas
- 2ª fase Compartilhar só análises: papel Analytics Viewer, apenas para pessoas (multiusuário)
- [x] Análise do tópico: resultados, uso total, satisfação e tendência em More > Monitor; só no ambiente padrão
- [ ] Frequência de atualização: gerais em até 2 h, IA diária, temas semanal e custo em algumas horas
- [~] Tempo de encerramento: 30 min sem atividade; telefone encerra 3 min após fim da conversa — 30 minutos testados; sem regra de telefone
- [x] Teste fora da conta: conversas do painel de teste não entram

## Análises: eficácia da conversa

Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/analytics-improve-agent-effectiveness
- [x] Resultado das conversas: resolvida, escalada, abandonada e sem engajamento, em gráfico por dia
- [x] Baixar resultados em CSV: respeita séries escondidas no gráfico
- [x] Painel de detalhes dos resultados: pizza, motivos e tópicos que mais levaram a cada resultado
- [x] Resolvida confirmada: usuário confirma sucesso em End of Conversation
- [x] Resolvida implícita: concluída pela lógica do agente, sem confirmação
- [x] Escalada prevista: regra criada pelo autor
- [x] Escalada não prevista: limite de falhas atingido
- [x] Escalada a pedido: solicitação do usuário
- [x] Abandonada: sessão engajada expira após 30 min sem resolver nem escalar
- [x] Resultado definido por ferramenta: parâmetro `conversationOutcome` no código
- [~] Reações: contagem de polegar para cima e para baixo, com tendência — contagem na análise
- [x] Ligar ou desligar coleta de reações: Settings > User feedback, com aviso editável ao usuário
- [x] Nota de satisfação: média de 1 a 5; 1 e 2 insatisfeito, 3 neutro, 4 e 5 satisfeito
- [x] Satisfação por sessão: barra empilhada por categoria e tendência
- [x] Sentimento: percentual de sessões negativas em amostra; ligado em Settings > Advanced (prévia)
- [x] Agentes filhos e conectados: volume, sucesso, estado e tipo; cinco primeiros e See all
- [x] Taxa de resposta gerada: perguntas respondidas e não respondidas, com variação
- [x] Qualidade das respostas: boa ou ruim em amostra, com motivo
- [x] Uso de ferramentas: cinco mais usadas, tendência e taxa de sucesso; filtra principal ou filhos

## Análises: agentes autônomos e fontes

Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/analytics-improve-agent-health
- [~] Resultado das execuções: gráfico por sessão, com exportação CSV — CSV testado; gráfico não
- [x] Duração das execuções: média de sucesso e falha e evolução
- [x] Uso de gatilhos: frequência, eventos mais comuns e eventos com mais falhas
- [x] Uso de fontes de conhecimento: cinco principais, tipo, perguntas, qualidade e reações
- [x] Tendência e erros das fontes: percentual por tipo, para agente principal ou filhos

## Análises: temas

Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/analytics-themes
- [x] Temas sugeridos: até 10 grupos, refeitos por semana; exige 50 perguntas de 50 sessões em 7 dias (prévia)
- [x] Classificação diária: novas perguntas entram em um ou mais temas ou em Unclassified
- [x] Lista de temas: perguntas, respondidas, qualidade e reações; cinco primeiros e See all
- [x] Detalhar tema: até 100 perguntas dos últimos 30 dias com métricas do tema
- [x] Métricas de fontes no tema: qualidade e reações por fonte
- [x] Avaliar tema: cria conjunto de teste com até 100 perguntas
- [x] Baixar perguntas do tema: CSV

## Análises: perguntas, sessões e comentários

Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/analytics-questions-sessions
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/analytics-drill-down-lists
- [x] Lista de perguntas: respondida, qualidade, reação, data e fonte
- [~] Detalhe da pergunta: horário, texto, resposta, comentário, qualidade e motivo — abre a conversa de origem
- [x] Lista de sessões: início, duração, mensagens, resultado, motivo, canal, satisfação e sentimento; até 10.000 por dia em 28 dias
- [x] Abrir transcrição: a partir de pergunta, reação, comentário ou sessão
- [x] Lista de comentários: só reações com texto
- [~] Lista de reações: aberta pela fatia do gráfico — filtro por reação testado; sem abrir pelo gráfico
- [x] Filtros combinados: período, estado, qualidade, reação, comentário, resultado, motivo, canal, satisfação e fonte
- [x] Limpar filtros: mantém o período
- [x] Avaliar itens listados: cria conjunto de teste com a lista filtrada
- [x] Baixar lista: perguntas ou reações em CSV

## Análises: métricas personalizadas

Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/analytics-custom-metrics
- [x] Criar métrica em linguagem natural: até 3 por agente conversacional (prévia)
- [x] Tipos de métrica: binária, várias classes (até 10 categorias) ou nota numérica com média
- [x] Exemplos prontos: acompanhamento necessário, tipo de resultado e qualidade do lead
- [x] Prévia da métrica: resultado, gráfico e sessões de amostra com justificativa
- [~] Ver prompt de cálculo: só leitura — pedido guardado, tela sem teste
- [~] Cálculo: 7 dias anteriores ao salvar e depois diário — 7 dias anteriores; sem cálculo diário
- [x] Editar métrica: apaga o histórico e recalcula
- [x] Excluir métrica: com confirmação

## Análises: consumo e economia

Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/analytics-consumption
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/analytics-cost-savings
- 2ª fase Créditos consumidos: total no período e tendência (cobrança do serviço)
- 2ª fase Distribuição de custo: créditos por tipo de atividade (cobrança do serviço)
- 2ª fase Limite mensal de créditos: usado e restante (cobrança do serviço)
- 2ª fase Sessões cobradas: só licenças antigas (cobrança do serviço)
- [x] Economia por execução: tempo ou dinheiro estimado frente a outro método
- [x] Economia por ferramenta: tempo ou custo por ferramenta, com variação
- [x] Moeda da economia: escolhida na calculadora
- [x] Adicionar, editar ou remover painel de economia: menu da visão geral

## Transcrições

Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/analytics-transcripts-studio
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/analytics-transcripts-powerapps
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/admin-transcript-controls
- [x] Baixar sessões: CSV por dia, até 50.000 sessões por linha, últimos 28 dias
- [x] Colunas do CSV: ID, início, resultado, motivo, resolução implícita, turnos, conversa, primeira mensagem, tópico, canal, satisfação e comentários
- [x] Limite do texto baixado: 512 caracteres por resposta do agente
- 2ª fase Exportar tabela completa de transcrições: JSON das atividades via ConversationTranscript (Dataverse)
- [ ] Registro por inatividade: grava após 30 min; divide registros acima de 1 MB
- [~] Transcrição detalhada: inclui nó, tipo, início, fim e tópico; Settings > Advanced > Enhance Transcripts — conversa inteira no CSV
- 2ª fase Retenção no Dataverse: 30 dias por padrão, alterável por tarefa de exclusão (Dataverse)
- 2ª fase Controlar gravação e acesso a transcrições: definido pelo administrador (administração do ambiente)

## Telemetria externa

Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/telemetry-overview
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/advanced-bot-framework-composer-capture-telemetry
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/advanced-environment-level-agent-telemetry
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/analytics-viva-insights
- 2ª fase Application Insights por agente: cadeia de conexão em Settings > Advanced (Azure)
- 2ª fase Opções do registro: mensagens, detalhes da conversa, propriedades sensíveis e execução de nós (Azure)
- 2ª fase Painel pronto de monitoramento: conversas, latência, exceções, ferramentas e tópicos, editável (prévia) (Azure)
- 2ª fase Telemetria por ambiente: rastros OpenTelemetry de agente, ferramenta e mensagem (prévia) (Azure)
- 2ª fase Análise no Viva Insights: relatórios de uso dos agentes na organização (Microsoft 365)

## Publicação

Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/publication-fundamentals-publish-channels
- [x] Publicar agente: botão Publish com confirmação; vale para todos os canais ligados
- [x] Publicar de novo: mudanças só chegam ao usuário após nova publicação e em nova sessão
- [x] Atualizar conversa em andamento: usuário escreve "start over" em canais contínuos
- [x] Erros de publicação: página mostra estado, código e mensagem
- 2ª fase Página Channels: lista canais, com motivo quando um está bloqueado (política e canais)
- [ ] Diferenças por canal: cartão, opções múltiplas (6 no Teams, 13 no Facebook), Markdown e boas-vindas variam

## Canal web e aplicativos

Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/publication-connect-bot-to-web-channels
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/publication-connect-bot-to-custom-application
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/publication-communicate-with-agent-from-native-app
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/customize-default-canvas
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/configure-bot-greeting
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/publication-add-bot-to-power-pages
- 2ª fase Site de demonstração: página pronta para testes com link para copiar (página hospedada)
- [~] Mensagem de boas-vindas da demonstração: texto editável — pelo tópico Saudação, sem teste de edição
- [~] Sugestões de conversa da demonstração: lista de frases de gatilho — sugestões clicadas no teste, não no uso
- 2ª fase Incorporar em site próprio: código HTML com endereço de token (site público)
- 2ª fase Copiar Token Endpoint: na configuração do canal (serviço de mensagens)
- 2ª fase Aplicativo próprio por Direct Line: inicia conversa, envia e recebe atividades e renova token (serviço de mensagens)
- 2ª fase Código web para aplicativo: copiado do cartão Mobile app (serviço de mensagens)
- 2ª fase SDK para Android, iOS e Windows: texto e cartões, só sem autenticação (serviço de mensagens)
- 2ª fase Publicar no Power Pages: pelo estúdio de design do site (Power Pages)
- [ ] Aparência do chat web: ícones, cor de fundo e nome por JavaScript e CSS
- [ ] Tela de chat própria: baseada no Bot Framework Web Chat, inclusive localização e envio de arquivo
- [x] Saudação automática: página dispara o tópico Greeting ao abrir
- [x] Desviar saudação: Greeting redireciona para outro tópico
- 2ª fase Janela de conexão no chat: trata `Action.OpenUrlDialog` com origem confiável (contas externas)

## Canais Teams e Microsoft Copilot

Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/publication-add-bot-to-microsoft-teams
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/publication-agent-display-name-suffix
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/publication-terms-of-use-teams
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/advanced-proactive-message
- 2ª fase Adicionar canal Teams e Copilot: com opção de incluir ou não o Microsoft Copilot (Microsoft 365)
- 2ª fase Aparência no Teams: ícone, cor, descrições curta e longa (Teams)
- 2ª fase Dados do desenvolvedor: nome, site, privacidade e termos de uso (Teams)
- 2ª fase Instalar para si: botão See agent in Teams (Teams)
- 2ª fase Copiar link de instalação: em Availability options (Teams)
- 2ª fase Mostrar a colegas e usuários compartilhados: na loja de agentes (Microsoft 365)
- 2ª fase Enviar ao catálogo da organização: aprovação do administrador com estado atualizável (administração do locatário)
- 2ª fase Permitir em equipes: usuários adicionam a uma equipe e mencionam com @ (Teams)
- 2ª fase Permitir em grupos e reuniões: opção separada (Teams)
- 2ª fase Saudação privada a membros: só bots clássicos (Teams)
- 2ª fase Baixar manifesto: pacote .zip para instalação manual (Teams)
- 2ª fase Desconectar canal: Remove channel; pode ser religado (Teams)
- 2ª fase Sufixo no nome exibido: identifica o agente no canal (Microsoft 365)
- 2ª fase Mensagem proativa: agente envia mensagem sem o usuário iniciar, por fluxo (Teams)

## Outros canais

Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/publication-add-bot-to-facebook
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/publication-add-bot-to-sharepoint
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/publication-add-bot-to-whatsapp
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/publication-connect-bot-to-azure-bot-service-channels
- 2ª fase Facebook Messenger: ID e segredo do aplicativo, uma ou mais páginas com token e retorno verificado (Facebook)
- 2ª fase SharePoint: implantar em um site, abrir e remover (SharePoint)
- 2ª fase WhatsApp: número via Azure Communication Services com QR code; sem novas conexões por esse meio após 23/10/2026 (WhatsApp)
- 2ª fase Cartões no WhatsApp: até 3 botões, lista de até 10 opções ou abrir link (WhatsApp)
- 2ª fase Autenticar pelo telefone no WhatsApp: consulta o número em uma API própria (WhatsApp)
- 2ª fase Canais do Azure Bot Service: Slack, Telegram, Twilio, Line, Kik, GroupMe, Cortana, Direct Line Speech e e-mail por bot intermediário (Azure)

## Transferência para atendente

Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/advanced-hand-off
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/customer-copilot-overview
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/configure-generic-handoff
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/configuration-hand-off-omnichannel
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/customer-copilot-genesys-handoff
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/customer-copilot-liveperson-handoff
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/customer-copilot-salesforce-handoff
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/customer-copilot-servicenow
- 2ª fase Nó Transfer conversation: transfere e aceita mensagem privada ao atendente (central de atendimento)
- [x] Transferência implícita: pedido do usuário aciona o tópico Escalate
- [x] Transferência explícita: nó colocado em qualquer tópico
- [~] Escalar sem central: tópico mostra link, telefone ou instruções — cria um aviso no Fluxos
- [~] Contexto enviado: tópicos, últimas frases, ID, idioma, mensagem ao atendente e variáveis (`va_*`) — conversa inteira no aviso, só local
- 2ª fase Dynamics 365 Customer Service: conectar, atualizar, desativar ou desconectar (Dynamics 365)
- [x] Encerrar por inatividade: tópico com duração por lista ou fórmula em segundos e nó End conversation
- 2ª fase Genesys: transferência com contexto (Genesys)
- 2ª fase LivePerson: transferência com contexto (LivePerson)
- 2ª fase Salesforce: transferência com contexto (Salesforce)
- 2ª fase ServiceNow: transferência com contexto (ServiceNow)
- 2ª fase Central genérica: adaptador próprio lê o evento `handoff.initiate` (central de atendimento)

## Voz básica (URA)

Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/voice-overview
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/voice-basic-overview
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/voice-configuration
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/voice-generative-answers
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/voice-test
- [x] Ligar voz: Settings > Voice > Enable voice, tipo Basic ou Real-time
- [x] Voz como modo padrão de criação: chave que define Speech & DTMF nos nós
- [x] Tópicos de voz do sistema: silêncio detectado, fala não reconhecida e tecla desconhecida
- [~] Melhorar reconhecimento com dados do agente: usa frases de gatilho; ligado por padrão — opção gravada, sem reconhecedor próprio
- [x] Aviso de voz gerada por IA: saudação configurável
- [x] Permitir interrupção: por nó de mensagem ou pergunta, por fala ou tecla
- [x] Tempo entre teclas: limite entre dígitos
- [x] Tempo para tecla final: limite de espera da tecla de término
- [x] Tempo de silêncio: por agente, com exceção por nó ou desligado
- [x] Novas perguntas em silêncio: nenhuma, uma ou duas, com mensagem própria
- [x] Ação após silêncio: desligar, escalar, definir valor, esvaziar ou ir a um tópico
- [~] Fim da fala: tempo de pausa que encerra a fala — opção existe; sem microfone
- [~] Tempo de reconhecimento de fala: padrão de 12.000 ms — opção existe; sem microfone
- [x] Sensibilidade da fala: equilibra voz e ruído
- [~] Mensagem de espera: texto ou áudio, com atraso e tempo mínimo — texto gravado, sem música
- [x] Marcação SSML: áudio, pausa, ênfase, prosódia e idioma, por menu
- [x] Encerrar ligação: nó End conversation
- 2ª fase Detectar secretária eletrônica: tópico de sistema que deixa recado (telefonia)
- 2ª fase Transferir para número externo: PSTN ou roteamento direto, com cabeçalho UUI de até 256 caracteres (telefonia)
- [~] Variáveis de voz: número de origem e destino, tipo de entrada, tecla, confiança e texto reconhecido — tecla, certeza e tipo de entrada
- [x] Só teclado: variável `System.Conversation.OnlyAllowDTMF`
- [~] Respostas generativas por voz: avisos de IA, espera, desculpa e leitura das referências — aviso e texto falado
- [x] Testar voz por texto: Chat mode > Speech & DTMF
- [x] Simular teclas no teste: comando `/DTMFkey 123`
- [~] Simular dados da ligação: comando `/debug set` com nome e valor — comando testado com global, não com a ligação

## Teclas, espera e chamadas

Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/voice-dtmf
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/voice-hold-resume
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/voice-sip-x-header
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/voice-post-call-actions
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/voice-random-message-selection
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/voice-consent-based-record
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/voice-teams-phone-agent
- [x] Comando global por tecla: gatilho DTMF global command received
- [x] Teclas em opções: manual em múltipla escolha; automática em lista e booleano
- [~] Vários dígitos: mínimo, máximo e tecla final opcional — tecla final testada
- [x] Ler opções ao usuário: configuração em Entity recognition
- [x] Memória de teclas: guarda teclas antecipadas para próximas perguntas
- [x] Colocar em espera: automática ou quando o usuário pede, por agente ou por pergunta
- [~] Palavras de pausa e retomada: listas editáveis — listas próprias, com as frases padrão testadas
- [~] Mensagens e música de espera: mensagem inicial, música por endereço, repetição, tempo e resposta ao retomar — mensagem testada; música e repetição sem teste
- 2ª fase Receber cabeçalhos SIP: até 5, nome de 64 e valor de 256 caracteres, lidos com Parse value (telefonia)
- 2ª fase Enviar cabeçalhos SIP: até 5 em transferência externa (telefonia)
- [x] Ações após a chamada: gatilho de atividade End of conversation
- [~] Motivo do fim: `CUSTOMER_HANGUP`, `BLIND_TRANSFER` ou `CCAAS_TRANSFER` — pessoa e silêncio testados; transferência não
- [x] Variação aleatória da repetição: sorteia ou toca em ordem as mensagens de nova pergunta
- 2ª fase Consentimento para gravar: tópico User Consent e chave na fila (telefonia)
- 2ª fase Agente no Teams Phone: atende ligações do Teams (telefonia)

## Pronúncia e dados sensíveis

Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/voice-custom-pronunciation
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/voice-custom-lexicon
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/voice-sensitive-data
- [x] Pronúncia personalizada: termo por idioma com IPA ou Sounds like; até 2.500 por idioma (prévia)
- [x] Ouvir pronúncia: botão de reprodução ao lado do termo
- [ ] Treinar pronúncias: Train, exigido antes de publicar
- [x] Importar pronúncias: CSV até 3 MB, acrescentando ou substituindo
- [~] Léxico próprio: arquivo citado por SSML com endereço — pronúncias próprias por CSV, sem arquivo de léxico
- [x] Variável sensível: chave Sensitive data remove o valor de transcrições e registros
- [x] Herança de sensibilidade: variável que recebe valor sensível também fica protegida
- [x] Entradas e saídas sensíveis do tópico: chave por parâmetro
- 2ª fase Registrar dado sensível na telemetria: opção desligada por padrão (Azure)

## Voz em tempo real

Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/voice-realtime-voice-agents
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/voice-realtime-configure
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/voice-realtime-customize
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/voice-realtime-test
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/voice-realtime-publish
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/voice-realtime-monitor-application-insights
- [~] Escolher tipo em tempo real: decisão definitiva para o agente — recusa da troca testada; opção não muda o som
- [ ] Modelo de voz: GPT-Realtime, GPT-Realtime-Mini ou GPT-5-Chat (prévia)
- [~] Voz do agente: dez vozes no modelo em tempo real; catálogo maior no GPT-5-Chat — vozes instaladas no Windows
- [~] Vozes por idioma secundário: só GPT-5-Chat — voz por idioma existe, sem teste
- [x] Velocidade da fala: lenta, normal ou rápida, só GPT-5-Chat
- [~] Tom da voz: baixo, médio ou alto, só GPT-5-Chat — existe, sem teste próprio
- [~] Fim de fala por silêncio: limiar 0,6, margem inicial 300 ms e silêncio 750 ms por padrão — opções existem; sem microfone
- [~] Fim de fala por sentido: rapidez baixa, média ou alta — opções existem; sem microfone
- [~] Teclado, silêncio e espera: configurações globais; silêncio desligado por padrão, com 7.000 ms — silêncio e espera testados
- [~] Variáveis de contexto: canal, números, conversa, cabeçalhos, data e hora UTC — canal, conversa e fuso; sem números
- [~] Testar por microfone: silenciar, abrir teclado e esconder transcrição — sem microfone: o reconhecimento do navegador usa a nuvem
- [~] Trocar modo do teste: texto ou voz, com opção de baixar instantâneo — sem baixar o instantâneo
- 2ª fase Publicar em voz e mensagens: mesmo agente nos dois tipos de canal (Dynamics 365)
- 2ª fase Monitorar chamadas: ciclo da ligação, latência, tokens e ferramentas (Azure)

## Autenticação do usuário

Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/configuration-end-user-authentication
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/configuration-authentication-azure-ad
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/advanced-end-user-authentication
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/configure-enduser-authentication
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/configure-no-maker-authentication
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/configure-sso
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/configure-sso-teams
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/configure-sso-3p
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/advanced-custom-connector-on-behalf-of
- [ ] Sem autenticação: qualquer pessoa com o link conversa
- 2ª fase Autenticar com Microsoft: padrão, usa Entra ID em Teams, SharePoint, Power Apps e Copilot (provedor de identidade)
- 2ª fase Autenticar manualmente: Entra ID com credencial federada, certificado ou segredo, ou OAuth 2.0 genérico (provedor de identidade)
- 2ª fase Exigir entrada: chave que cria o tópico de sistema de login (provedor de identidade)
- 2ª fase Login dentro de tópico: nó Authenticate com caminhos de sucesso e falha (provedor de identidade)
- 2ª fase Variáveis do usuário: nome, e-mail, ID, situação de login, token e motivo (provedor de identidade)
- [x] Testar variáveis de login: `/debug set bot.UserDisplayName "valor"`
- 2ª fase Credencial por ferramenta: autor ou usuário (contas externas)
- 2ª fase Impedir credencial do autor: controle do administrador (administração do ambiente)
- 2ª fase Login único em site próprio: troca de token do Entra ID ou OAuth (provedor de identidade)
- 2ª fase Login único no Teams: registro do aplicativo e escopo (Teams)
- 2ª fase Conector em nome do usuário: autenticação OBO (provedor de identidade)

## Segurança do agente

Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/configure-web-security
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/multi-tenant-overview
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/security-and-governance
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/security-agent-runtime-view
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/security-scan
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/external-security-provider
- 2ª fase Exigir acesso seguro ao canal web: cliente apresenta segredo ou token (canal web)
- 2ª fase Dois segredos trocáveis: copiar e gerar novamente (canal web)
- 2ª fase Modo de vários locatários: agente usado por outras organizações (prévia) (multiusuário)
- [ ] Verificação automática antes de publicar: alerta sobre falta de login, credencial do autor ou compartilhamento amplo
- 2ª fase Estado de proteção do agente: resumo na lista de agentes (serviço de segurança)
- 2ª fase Painel de segurança: ameaças, autenticação, políticas e moderação em 7, 14 ou 30 dias (serviço de segurança)
- 2ª fase Proteção externa contra ameaças: provedor avalia cada chamada de ferramenta (prévia) (serviço externo)
- 2ª fase Auditoria no Purview e Sentinel: ações de criação e uso (Microsoft 365)

## Coleções de componentes

Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/authoring-export-import-copilot-components
- [x] Criar coleção: pelas configurações do agente ou pela página Component collections
- [x] Componentes aceitos: tópicos, conhecimento, ferramentas, agentes filhos, MCP, conectores, fluxos e entidades
- [x] Dependências automáticas: incluídas na seleção
- [x] Conectar agentes à coleção: vários podem usar os mesmos componentes
- [x] Adicionar componentes de um agente: com busca e categorias
- [x] Agente principal: restringe a coleção e permite excluir dependências
- [x] Compartilhar coleção: leitor ou editor
- [x] Exportar coleção: pacote .zip gerenciado
- [x] Importar coleção: pelas configurações do agente

## Soluções, exportação e importação

Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/authoring-solutions-overview
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/authoring-solutions-import-export
- [x] Explorador de soluções: menu lateral ou opção View solution do agente
- [x] Criar solução: nome, editor e versão
- [x] Solução preferida: destino padrão de novos agentes
- [x] Adicionar agente e objetos exigidos: Add existing e Add required objects
- [x] Exportar solução: versão automática ou digitada, tipo gerenciado ou não gerenciado, em .zip
- [x] Importar solução: com registro de erro para baixar
- [x] Itens não exportados: comentários, ícone e detalhes de canal; autenticação precisa ser refeita
- [x] Restrição de nome: tópico com ponto no nome impede exportar
- [x] Variáveis de ambiente na solução: incluídas à parte
- [x] Atualizar solução: por versão nova
- [x] Remover camada não gerenciada: volta ao conteúdo do pacote
- [x] Agente gerenciado só leitura: aparece com cadeado
- 2ª fase Pipelines entre ambientes: implantação automatizada (vários ambientes hospedados)
- 2ª fase Exportar entre equipes do Teams: pelo aplicativo Power Apps (Teams)

## Compartilhamento e colaboração

Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/admin-share-bots
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/configure-sharing-agents-embedded-maker-credentials
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/admin-sharing-controls-limits
- 2ª fase Compartilhar para conversa com pessoas: usuários individuais (multiusuário)
- 2ª fase Compartilhar com grupo de segurança: grupos Microsoft 365 só com segurança habilitada (diretório corporativo)
- 2ª fase Compartilhar com toda a organização: papel User, ou None para retirar (diretório corporativo)
- 2ª fase Pré-requisito do compartilhamento: autenticação Entra ID com login exigido (identidade)
- 2ª fase Compartilhar para edição conjunta: papel Editor só para pessoas, não para grupos (multiusuário)
- 2ª fase Aviso por e-mail ao compartilhar: opcional no menu do painel (e-mail)
- 2ª fase Papel Analytics viewer: vê só a página de análises; sem editar, testar ou publicar (multiusuário)
- 2ª fase Papel Agent viewer: vê e executa conjuntos de avaliação; renomeia, cancela e exclui avaliações (multiusuário)
- 2ª fase Conflito de edição simultânea: descartar mudanças e recarregar ou salvar uma cópia do tópico (multiusuário)
- 2ª fase Parar de compartilhar: remover pessoa, grupo ou organização (multiusuário)
- 2ª fase Conceder papéis do ambiente ao compartilhar: Environment Maker e Bot Transcript Viewer (Dataverse)
- 2ª fase Compartilhar fluxo usado pelo agente: adicionar editor na página do fluxo (multiusuário)
- 2ª fase Regra de credenciais do criador embutidas: All sharing allowed (só avisa) ou Safe sharing enforced (bloqueia), por ambiente (administração)
- 2ª fase Bloqueio de publicação insegura: publicar pode ser barrado se uma conexão não puder ser compartilhada (administração)
- 2ª fase Limites de compartilhamento: permitir ou não Editor e Viewer, só pessoas, número máximo de leitores; até 1 h para valer (administração)

## Extensão do VS Code

Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/visual-studio-code-extension-overview
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/visual-studio-code-extension-install-configure
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/visual-studio-code-extension-clone-agent
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/visual-studio-code-extension-edit-agent-components
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/visual-studio-code-extension-synchronization
- [ ] Requisitos: VS Code 1.80 ou posterior, Windows x64 (10 1809+) ou macOS
- 2ª fase Instalar a extensão: pela aba de extensões ou pelo Marketplace (loja de extensões)
- 2ª fase Entrar com conta Microsoft: lista ambientes e agentes acessíveis (login)
- 2ª fase Clonar agente para pasta local: pelo painel Agents, paleta de comandos ou URL copiada (baixa da nuvem)
- [~] Editar o agente em YAML: destaque de sintaxe — edita, grava e recusa; destaque sem teste
- [ ] Autocompletar: Ctrl+Espaço conforme o nível do nó
- [x] Buscar em todo o agente: Ctrl+F
- [~] Painel de problemas: Ctrl+Shift+M; erros e avisos com salto ao local — erro leva ao nó; sem o atalho
- [~] Editar componentes em arquivos: conhecimento, ferramentas, tópicos, gatilhos e habilidades — só tópicos
- [x] Convenção de nomes de arquivo: kebab-case com sufixo .topic.yaml, .tool.yaml, .trigger.yaml
- 2ª fase Preview: mostra mudanças remotas sem aplicar (sincronização)
- 2ª fase Get: baixa e aplica mudanças remotas nos arquivos (sincronização)
- 2ª fase Apply: envia as mudanças locais e altera o agente na hora (sincronização)
- [x] Resolver conflitos: quando o mesmo componente mudou dos dois lados
- 2ª fase Reattach Agent: religa a pasta a outro agente ou ambiente (sincronização)
- [x] Controle de versão com Git: histórico e revisão por pull request

## Conversão de bot clássico

Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/unified-authoring-conversion
- [x] Copiar e converter bot clássico: Overview > Copy this chatbot > Copy and convert this bot
- [x] Renomear o agente resultante: nome padrão editável antes de criar
- [x] O que é copiado: tópicos do canvas, entidades, sinônimos e ligações com fluxos
- [x] O que precisa ser refeito: autenticação, canais, segurança e habilidades
- [x] Restrição de idioma: a cópia fica no idioma do bot de origem

## Habilidades do Azure Bot Service

Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/configuration-add-skills
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/advanced-use-skills
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/advanced-use-pva-as-a-skill
- 2ª fase Registrar habilidade: Settings > Skills > Add a skill, informando a URL do manifesto (serviço externo)
- 2ª fase Validação do manifesto: exige HTTPS, JSON válido e até 500 KB, com mensagens de erro específicas (serviço externo)
- [ ] Limites: 100 habilidades por agente, 100 ações por habilidade, 25 entradas e 25 saídas por ação
- 2ª fase Chamar habilidade em tópico: Add node > Add a tool, ligando entradas e saídas a variáveis (serviço externo)
- 2ª fase Usar bot clássico como habilidade: baixar manifesto de teste ou publicado (Azure Bot Service)
- 2ª fase Lista de chamadores permitidos: Security > Allowlist com ID do aplicativo e nome opcional (Azure Bot Service)

## Compreensão de linguagem (NLU, NLU+ e CLU)

Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/nlu-overview
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/nlu-plus-configure
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/nlu-plus-confidence-threshold
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/advanced-clu-integration
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/advanced-clu-get-started
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/advanced-clu-entity-registration
- [x] Escolher o motor na orquestração clássica: NLU padrão, NLU+ ou Azure CLU
- [~] NLU padrão: modelo pronto, acionado por frases de gatilho — por semelhança de palavras
- [x] NLU+: modelo treinado com os dados do agente; exige licença Dynamics 365 Contact Center
- [x] Anotar entidade em frase de gatilho: {Topic.Variavel/item} ou {Global.Variavel/item}
- [x] Anotar amostras na entidade: {valor} ou {ENTIDADE/valor}; uma entidade por amostra
- [x] Treinar o modelo NLU+: quantas vezes quiser, um treino por vez; vale o último concluído
- [x] Limiar de confiança do agente: de 0 a 1, padrão 0,3, para troca de tópico
- [x] Limiar por tópico: em Trigger > Advanced; prevalece sobre o do agente
- [x] Variáveis da intenção reconhecida: System.Recognizer.LastIntent.Name e .ConfidenceScore
- 2ª fase Ligar o CLU: escolher conexão, nome do projeto e implantação (Azure AI Language)
- [x] Cópia antes de trocar para CLU: baixa ZIP e depois apaga as frases de gatilho existentes
- [x] Mapear intenção a tópico: campo Intent name no gatilho
- [~] Registrar entidade externa: nome, descrição e tipo inferido de JSON de exemplo — entidade vem do arquivo do modelo; sem tipo tirado de um JSON
- [x] Mapear em lote: assistente lê o arquivo do modelo, liga tópicos, cria os que faltam e registra entidades

## Administração e governança

Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/whats-new
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/admin-agent-inventory
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/govern-agents-identities-overview
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/admin-api-quarantine
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/admin-api-delete
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/admin-api-reassign-ownership-orphaned-agent
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/admin-customer-managed-keys
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/admin-network-isolation-vnet
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/admin-network-isolation-firewall
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/admin-data-loss-prevention
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/manage-data-movement-outside-us
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/environments-first-run-experience
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/admin-block-viral-signups
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/image-render-embedded-url
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/configure-privacy-statement-link
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/admin-connector-consent-bypass
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/admin-transcript-controls
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/personal-data-summary
- 2ª fase Inventário de agentes: nome, motor, dono, criação, ambiente e última publicação de todos os agentes (administração)
- 2ª fase Identidade do agente: Entra Agent ID criado automaticamente; registros de aplicativo nos antigos (Entra ID)
- 2ª fase Quarentena: consultar, colocar e retirar por API; quem cria ainda vê e testa o agente (administração)
- 2ª fase Excluir agente por API: remoção definitiva junto com a identidade (administração)
- 2ª fase Trocar dono de agente órfão: por API, com novo dono do mesmo locatário (administração)
- 2ª fase Chave de criptografia do cliente: definição, versões publicadas, telemetria e conversas (nuvem)
- 2ª fase Rede virtual: acesso privado a cofre de chaves, telemetria e conectores (Azure)
- 2ª fase Firewall de IP: restringe quem cria e quem usa, com modo só auditoria (nuvem)
- 2ª fase Política de dados: conectores em Business, Non-business ou Blocked, aplicada em tempo real (administração)
- 2ª fase Exigir login por política: impede publicar agente sem autenticação (administração)
- 2ª fase Bloquear conectores como ferramentas: também barra servidores MCP que dependem deles (administração)
- 2ª fase Bloquear requisições HTTP: por conector ou filtro de endereços (administração)
- 2ª fase Bloquear habilidades, canais e gatilhos de evento: por política (administração)
- 2ª fase Movimentação de dados entre regiões: administrador libera IA generativa fora da região (nuvem)
- 2ª fase Criar ambiente: nome, região, recursos antecipados, tipo, finalidade, Dataverse e pagamento por uso (Power Platform)
- 2ª fase Bloquear autocadastro e compra individual: por PowerShell (locatário)
- 2ª fase Bloqueio de imagens e links nas respostas: bloquear tudo, só os não confiáveis ou permitir tudo; link vira texto (política do ambiente)
- 2ª fase Link de política de privacidade: mostrado no início da conversa, texto fixo (política do ambiente)
- 2ª fase Dispensar cartão de consentimento de conector: por agente, via PowerShell (administração)
- 2ª fase Controles de transcrição: permitir que criadores vejam e permitir gravação (administração do ambiente)
- 2ª fase Pedidos de dados pessoais: descobrir, exportar e excluir (administração)
- 2ª fase Controle de fontes de conhecimento: impedir envio local, SharePoint/OneDrive ou sites públicos, em separado ou juntos (administração)

## Licenças, créditos e estimativa

Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/requirements-licensing
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/requirements-messages-management
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/agent-usage-estimator
- 2ª fase Licença do locatário e licença por criador: usuários finais não precisam (licenciamento)
- 2ª fase Tarifa de resposta clássica: 1 crédito (cobrança)
- 2ª fase Tarifa de resposta generativa: 2 créditos (cobrança)
- 2ª fase Tarifa de ação do agente: 5 créditos (cobrança)
- 2ª fase Tarifa de busca no grafo do locatário: 10 créditos (cobrança)
- 2ª fase Tarifa de fluxo de agente: 13 créditos por 100 ações (cobrança)
- 2ª fase Tarifa de ferramentas de IA: básica 1 e padrão 15 créditos por 10 respostas; premium 10 créditos por 1.000 tokens (cobrança)
- 2ª fase Tarifa de processamento de conteúdo: 8 créditos por página (cobrança)
- [x] Estimador de uso: soma créditos mensais de vários agentes e detalha por atividade
- [x] Exportar estimativa: relatório em PDF

## Fluxos de agente: criação e designer

Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/flows-overview
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/flow-designer
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/agent-node-workflow
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/prompt-node-workflow
- [x] Criar fluxo no designer: um gatilho e pelo menos uma ação
- [x] Tipos de gatilho: manual, agendado, por evento e chamado por agente
- [x] Categorias de ação: IA, humano no processo, ferramentas internas e conectores
- [x] Ferramentas internas: repetição, condição, operações de dados, data e hora, fluxos filhos
- 2ª fase Converter fluxo do Power Automate: troca o plano; sem volta (Power Automate)
- [x] Expandir ou recolher grupos: todos de uma vez
- [x] Zoom e ajuste à tela: ampliar, reduzir e Fit view
- [x] Minimapa: ir a um trecho de fluxo grande
- [x] Buscar operação dentro do fluxo: ícone de busca na barra
- [x] Adicionar ação: "+" entre cartões, com busca
- [x] Excluir ação: menu do cartão, com confirmação
- [x] Editar parâmetros: painel de configuração do cartão
- [x] Histórico de versões: lista por gravação e abre versão no designer
- [x] Verificar erros: em vermelho, com lista geral; impedem publicar
- [x] Publicar fluxo: só sem erros
- [x] Testar fluxo: manual ou automático, com resultado por ação; não consome créditos
- [x] Nó de agente: chama agente publicado ou cria um novo, com mensagem própria da execução
- 2ª fase Pedir ajuda humana em caso de dúvida: opção do nó de agente (e-mail)
- [x] Nó de prompt: uma chamada de IA com instrução, conteúdo dinâmico e escolha de modelo
- [x] Saída do nó de prompt: texto, JSON ou documento Word por modelo

## Fluxos de agente: aprovação, execução e controle

Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/flows-advanced-approvals
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/flows-request-for-information
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/agent-flow-savings
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/flow-manage-monitor
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/flow-asynchronous-response
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/agent-flow-express-mode
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/flow-agent
- 2ª fase Aprovação em várias etapas: ação Run a multistage approval (aprovadores)
- [x] Etapa manual: tipo de aprovação, título, responsáveis e entradas
- [x] Etapa de IA: instruções, entradas com "/", escolha de modelo e teste com justificativa
- [x] Encaminhamento da decisão de IA: próxima etapa definida para aprovado e rejeitado
- [x] Condição entre etapas: regras sobre entradas; sem ela, rejeição encerra
- [x] Pedir informação a pessoas: pausa o fluxo e envia formulário; vale a primeira resposta
- [x] Tipos de campo do pedido: texto, sim/não, e-mail, número e data
- [x] Opções do campo: escolha única ou múltipla, obrigatório ou não, texto de exemplo
- [x] Usar respostas adiante: cada campo vira parâmetro
- [x] Regra de economia de tempo: minutos manuais por execução
- [x] Regra de economia de dinheiro: por hora ou valor fixo; arredonda ao inteiro
- [x] Acompanhar economia: até 1 h de atraso; testes não contam
- [x] Aba Overview do fluxo: editar nome, descrição e conexões, ligar, desligar e excluir
- [x] Aba Activity do fluxo: histórico com situação e duração, abrindo cada execução
- [x] Reenviar ou cancelar execuções: várias por vez
- [x] Aba Analytics do fluxo: execuções, taxa de falha e tendências; até 30 min de atraso
- [ ] Resposta assíncrona: chave em Respond to the agent para passar de 2 min
- [ ] Resposta imediata: retirar a ação de resposta do fluxo
- [ ] Modo expresso: até 2 min, cerca de 100 ações, variável de 1.024 caracteres e 64 KB por mensagem; sem atraso nem webhook
- [ ] Requisitos para virar ferramenta: gatilho por agente, resposta síncrona, publicado e até 100 s
- [x] Adicionar fluxo ao agente ou a um só tópico

## Workflows (motor Microsoft Copilot): designer

Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/workflows-experience/flows-overview
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/workflows-experience/flow-designer
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/workflows-experience/flow-agent
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/workflows-experience/manage-connections-workflow
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/workflows-experience/flows-request-for-information
- [x] Página Workflows: lista com créditos dos últimos 30 dias e coluna de ligado ou desligado
- [x] Criar workflow: canvas com nó inicial para o gatilho
- [x] Criar cópia: usa o último rascunho salvo; a cópia nasce desligada
- [x] Zoom e ajuste à tela: ampliar, reduzir e Fit view
- [x] Organizar automaticamente: Tidy up
- [x] Disposição vertical: alterna a orientação
- [x] Adicionar etapa: busca por ação ou conector
- [x] Excluir etapa: ícone no canto do cartão
- [x] Entradas do gatilho Power Apps: texto, sim/não, arquivo, e-mail, número ou data; descrição e obrigatoriedade
- [x] Lista de erros: por ação e geral; bloqueiam a publicação
- [x] Testar um nó isolado: aba Test com entradas, saída e reinício
- [x] Simular entradas: valores digitados por campo, com tipo indicado
- [x] Carregar valores de execução anterior: entre as 10 mais recentes
- [x] Testar o workflow inteiro: salva e publica antes de executar
- [x] Formulário de entradas do gatilho manual: controle conforme o tipo, inclusive arquivo e JSON
- [x] Cancelar execução em andamento: botão na barra
- [x] Histórico no painel Activity: situações Running, Waiting, Succeeded, Failed e Canceled, com filtro
- 2ª fase Conta por conexão: conta de cada usuário ou conta compartilhada (contas de serviço)
- [x] Pedir informação a revisor: mesmos cinco tipos de campo
- [x] Usar workflow como ferramenta de agente: publicado, com gatilho por agente e resposta em até 100 s

## Workflows (motor Microsoft Copilot): nós de IA e código

Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/workflows-experience/agent-node-workflow
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/workflows-experience/agent-success-criteria
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/workflows-experience/microsoft-365-copilot-node-workflow
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/workflows-experience/classify-node-workflow
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/workflows-experience/extract-node-workflow
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/workflows-experience/code-node-workflow
- [x] Nó de agente embutido: instruções, modelo, ferramentas e conhecimento só daquele workflow
- [x] Nó de agente existente: chama agente publicado com mensagem própria
- 2ª fase Work IQ no nó: usa e-mail, agenda e arquivos do usuário (Microsoft 365)
- [x] Saída do agente: texto, estrutura com campos ou esquema JSON próprio
- [x] Arquivos como saída do agente: DOCX, XLSX, PPTX, PDF ou CSV
- [x] Pedir ajuda humana em caso de dúvida: por e-mail ao dono da conexão
- [x] Critérios de sucesso: lista de resultados esperados, verificada ao fim da execução
- [x] Resultado do critério: passou, falhou ou não mensurável, com motivo
- [x] Taxa de sucesso por agente: últimos 7, 14 ou 28 dias em Monitor
- 2ª fase Nó Copilot: conversa, agente específico (Researcher, Analyst) ou tarefa Cowork nova ou retomada (Microsoft 365)
- [x] Nó Classificar: categorias descritas em linguagem natural, um ramo para cada
- [x] Categoria padrão: ramo Other criado automaticamente
- [x] Exemplos de classificação: entrada de amostra por categoria
- [x] Confiança da classificação: nota 0 a 1 e probabilidade por categoria, só no modelo Decision
- [x] Nó Extrair: valores e tabelas de documentos
- [x] Campos sugeridos por documento de amostra
- [x] Modelos prontos de extração: por tipo de documento
- [x] Campos manuais: nome, tipo, descrição e listas para itens repetidos
- [x] Testar extração: documento enviado, entrada manual ou execução anterior
- [x] Nó Código: Python 3.12 em main(inputs)
- [x] Gerar ou alterar código com IA: descrição em linguagem natural
- [x] Entradas do código: pares nome e valor; literais chegam como texto
- [x] Saída do código: resposta padrão, estrutura ou esquema JSON
- [x] Tempo limite do código: 1 a 300 s, padrão 60
- [x] Ambiente isolado do código: sem rede, instalação de pacotes, terminal nem estado; bibliotecas de dados, gráficos, Office, PDF e OCR inclusas

## Criação por conversa e motores

Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/harnesses-overview
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/create-automation-natural-language
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/agents-experience/switch-experiences
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/upgrade-to-microsoft-copilot-from-standard-harness
- [~] Três motores: Microsoft Copilot, Customer Conversation e padrão, com recursos e cobrança próprios — três modos de escolha (frases, treinado, orquestração), sem cobrança
- [x] Descrever a solução na página inicial: gera workflow, agente ou os dois
- [x] Perguntas de esclarecimento: feitas durante a construção
- [x] Cartões dos artefatos gerados: abrir para ver ou ajustar
- [x] Excluir artefato pela conversa: menu do cartão, com confirmação
- [x] Retomar conversas anteriores: página Chat
- [ ] Abrir a experiência clássica: vale só para a sessão atual
- [x] Atualizar agente do motor padrão: pedido na conversa; cria cópia e não leva Power Fx nem agentes filhos

## Motor Microsoft Copilot: lista e montagem do agente

Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/agents-experience/agents-page
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/agents-experience/overview
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/agents-experience/build-new-agent
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/agents-experience/authoring-instructions
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/agents-experience/settings-overview
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/agents-experience/authoring-agent-status
- [~] Lista de agentes: nome, situação, dono, última mudança, motor e créditos de 30 dias — nome e última mudança
- [x] Buscar agente por nome
- [x] Ordenar lista: clique no cabeçalho, com inversão
- [~] Excluir agente: definitivo, com confirmação — com confirmação
- [~] Abas do agente: montagem, teste, avaliação e monitoramento — seções na lateral, não abas
- [x] Dados fixados antes do primeiro salvamento: nome de esquema, solução e idioma principal
- [~] Ícone: catálogo ou PNG de até 100 KB, com cor de fundo e de destaque — PNG até 72 KB; sem catálogo nem cores
- [x] Instruções em linguagem natural: campo na aba Build
- [x] Importar instruções: um arquivo .md em UTF-8 de até 1 MB; substitui o texto atual
- [x] Nível de moderação: Minimum, Low, Medium, High ou Maximum
- [x] Permitir que outros agentes se conectem: chave em AI & behavior
- 2ª fase Autenticação: nenhuma ou conta Microsoft (login)
- 2ª fase Segurança do canal web: dois segredos, copiar e regenerar (Direct Line)
- [~] Avaliação pelo usuário: liga ou desliga polegar em cada resposta — polegar existe, sem chave para desligar
- [~] Mensagem de saudação: editável; vazia volta ao texto padrão — pelo tópico de sistema
- [~] Prompts sugeridos: adicionar na aba Greeting & prompts — título existe, só o texto testado
- [~] Painel de revisão de problemas: ícone com contador; separa bloqueios e avisos — verificador

## Motor Microsoft Copilot: modelo, conhecimento e ferramentas

Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/agents-experience/knowledge-add-existing-copilot
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/agents-experience/knowledge-add-public-website
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/agents-experience/knowledge-sharepoint-lists
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/agents-experience/knowledge-add-azure-sql-tables
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/agents-experience/knowledge-add-dataverse-tables
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/agents-experience/knowledge-edit-source
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/agents-experience/authoring-select-agent-model
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/agents-experience/knowledge-copilot-studio
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/agents-experience/knowledge-sources-overview
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/agents-experience/tools-overview
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/agents-experience/tools-available
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/agents-experience/add-tools-custom-agent
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/agents-experience/tools-add-workflow
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/agents-experience/tools-manage
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/agents-experience/mcp-apps
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/agents-experience/end-user-connections
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/agents-experience/add-work-iq
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/agents-experience/foundry-iq-connect
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/agents-experience/fabric-iq-connect
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/agents-experience/computer-use-overview
- [x] Modelo automático: opção Auto escolhe o primeiro recomendado disponível
- [x] Escolher modelo específico: lista no painel de componentes
- [x] Arquivos como conhecimento: PDF, Word, Excel e PowerPoint
- 2ª fase Sites públicos como conhecimento (internet)
- 2ª fase SharePoint e OneDrive como conhecimento (Microsoft 365)
- 2ª fase ServiceNow, Confluence, Jira e Azure DevOps como conhecimento (serviço externo)
- 2ª fase Bing Custom Search como conhecimento (Bing)
- 2ª fase Dataverse e conectores Copilot como conhecimento (nuvem)
- [ ] Sugestões de fontes: exibidas no diálogo de conhecimento
- [~] Citações nas respostas: ligadas à fonte usada — mostra a fonte e o trecho
- [ ] Catálogo de plugins: abas All, Connectors, Workflows e Skills, com busca
- [~] Escolher ações de um conector: só as marcadas ficam disponíveis — escolha das operações da API, sem teste parcial
- [x] Criar workflow como ferramenta: a partir do diálogo
- 2ª fase Adicionar servidor MCP: existente ou novo (servidor MCP)
- [x] Ligar ou desligar ferramentas de um servidor MCP: chave por item
- [x] Editar ferramenta: nome, descrição e entradas; saídas só leitura
- [x] Remover ferramenta: não apaga o conector ou servidor
- [ ] Aplicativos MCP: interface interativa da ferramenta dentro da conversa, em linha ou tela cheia
- 2ª fase Cartão de conexão necessária: configurar, tentar de novo ou negar (conta em serviço)
- 2ª fase Página de conexões do usuário: situação Connected, Not connected, Expired ou Stale (conta em serviço)
- 2ª fase Work IQ: incluído por padrão, com escolha de cargas (Microsoft 365)
- 2ª fase Foundry IQ: uma conexão por agente (Azure)
- 2ª fase Fabric IQ: consulta a modelos de dados (Fabric)
- 2ª fase Uso do computador: chave por agente; navegador hospedado e sites liberados pelo administrador (nuvem)
- 2ª fase Buscar em todos os sites: chave ligada por padrão; impede adicionar site específico (internet)
- [~] Nome e descrição da fonte: obrigatórios em site; descrição gerada e editável — nome e descrição editáveis; descrição não é gerada
- 2ª fase Listas do SharePoint: consultas analíticas, até 10 listas e 120.000 linhas (SharePoint)
- 2ª fase Tabelas e visões do Azure SQL como conhecimento (banco na nuvem)
- 2ª fase Tabelas do Dataverse: até 15 por fonte (Dataverse)
- [~] Situação da indexação: selo Indexing, Ready ou Partially indexed na fonte — pronta e erro testados; sem indexação parcial
- [~] Editar e remover fonte: remoção imediata, sem confirmação — com confirmação

## Motor Microsoft Copilot: habilidades, memória e delegação

Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/agents-experience/skills-overview
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/agents-experience/skills-create
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/agents-experience/skills-add-existing
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/agents-experience/skills-manage
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/agents-experience/memory-overview
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/agents-experience/memory-manage-privacy
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/agents-experience/memory-instructions
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/agents-experience/task-agents-overview
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/agents-experience/authoring-add-other-agents
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/agents-experience/manage-connected-agents
- [x] Habilidade: nome, descrição e instruções em Markdown, acionada pela descrição
- [~] Habilidades internas: leitura de CSV, DOCX, HTML, MD, PDF, PPTX e XLSX — lê no conhecimento, não como habilidade
- [~] Gerar habilidade com IA: perguntas, revisão, baixar ou adicionar — proposta e revisão testadas; sem perguntas antes
- [x] Criar habilidade do zero: nome só com minúsculas, números e hífens
- [x] Enviar habilidade: arquivo Markdown ou ZIP com SKILL.md
- [x] Baixar habilidade: arquivo Markdown
- [x] Substituir habilidade enviada: menu Replace
- [x] Editar e excluir habilidade: com confirmação na exclusão
- 2ª fase Procurar habilidades compartilhadas: adiciona uma cópia ligada à original (multiusuário)
- 2ª fase Compartilhar habilidade: só você, pessoas ou grupos (multiusuário)
- [x] Memória: chave que liga ou desliga; notas curtas separadas por usuário
- [x] O que a memória guarda: papel, preferências, correções, trabalho em andamento, referências e registros
- [x] Portal de memória: ver, buscar, excluir uma ou todas
- [x] Gerir memória pela conversa: perguntar, corrigir ou mandar esquecer
- [x] Retenção da memória: 28 dias sem uso
- [x] Orientar a memória nas instruções: o que lembrar, quando perguntar e quando atualizar
- [~] Agentes de tarefa: subtarefas com contexto próprio, em paralelo, guiadas pelas instruções — filhos com contexto próprio, um por vez
- [x] Modelo diferente por tarefa: pedido nas instruções; padrão é o do agente principal
- 2ª fase Agentes conectados: Copilot Studio, Foundry, A2A ou Agents SDK; só um nível (outros serviços)
- [x] Editar ou remover agente conectado: nome e descrição

## Motor Microsoft Copilot: gatilhos, ganchos e conta

Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/agents-experience/authoring-add-event-trigger
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/agents-experience/hooks-overview
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/agents-experience/authoring-agent-account
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/agents-experience/end-user-manage-shared-agent
- [~] Adicionar gatilho: conexão, instruções extras, opções e parâmetros avançados — horário testado; sem conexão
- [x] Gatilho recorrente: por horário, sem conexão
- 2ª fase Gatilho por evento de serviço: Outlook, SharePoint e outros (serviço externo)
- 2ª fase Gatilho de conversa: Chat with the agent substitui a página de canais (canais)
- [x] Execução em nova conversa ou na mesma sessão: opção Runs in
- 2ª fase Permitir edição pelo usuário: chave por opção do gatilho (multiusuário)
- [x] Ganchos: executam um workflow a cada evento do agente
- [x] Gancho de início: devolve contexto adicional
- [x] Gancho de mensagem do usuário: pode reescrever a mensagem ou ocultar a saída
- [x] Gancho antes da ferramenta: pode negar, trocar parâmetros ou acrescentar contexto
- [x] Gancho depois da ferramenta: pode trocar o resultado
- [x] Gancho após falha de ferramenta: orienta o agente
- [~] Gancho de erro: repetir, pular ou abortar, com mensagem ao usuário — pular e abortar testados; repetir não
- [x] Limitar gancho a ferramentas específicas: campo Tools
- [x] Modo de falha do gancho: continuar (padrão) ou parar
- [x] Criar workflow inicial para o gancho: já com entradas e saídas certas
- [x] Editar e remover gancho: menu da lista
- 2ª fase Conta própria do agente: caixa de e-mail e presença no Teams (Microsoft 365)
- 2ª fase Página de gestão do agente compartilhado: ligar serviços, pausar gatilho e aplicar atualização (multiusuário)

## Motor Microsoft Copilot: arquivos, teste e limites

Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/agents-experience/troubleshooting-error-codes
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/agents-experience/attachments-overview
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/agents-experience/created-files-overview
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/agents-experience/preview-overview
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/agents-experience/authoring-activity-trace
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/agents-experience/authoring-test-bot
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/agents-experience/preview-history
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/agents-experience/runtime-limits
- [x] Anexar arquivo à mensagem: Office, PDF, imagem, texto, CSV, HTML e MD; até 16 MiB cada
- 2ª fase Anexar por URL: baixada em até 30 s (internet)
- [x] Criar arquivos na conversa: documento, planilha, apresentação, PDF, gráfico ou código, até 10 MB
- [x] Cartão de arquivo criado: nome, tipo, prévia e baixar
- [x] Refazer arquivo criado: pedido na mensagem seguinte
- [x] Retenção de anexos e arquivos: 28 dias após a última atividade
- [x] Modo de depuração: alterna visão do criador e do usuário final
- [~] Rastro de atividade: conhecimento, ferramenta, conector, fluxo, habilidade, tarefa, erro e conclusão — nós e conhecimento
- [~] Detalhar passo: entrada, saída, tempo e erro — entrada, saída e tempo gravados, tela sem teste
- [x] Ir do rastro ao componente: abre na aba Build
- [~] Editar durante o teste: vale já na próxima mensagem — aplica ao gravar
- [x] Copiar resposta
- [x] Avaliar resposta no teste: polegar e comentário
- [~] Nova conversa de teste: a anterior vai ao histórico — recomeça e guarda a anterior
- [x] Histórico de testes: data, nome, situação, canal, último passo e créditos
- [x] Filtrar histórico por situação e buscar por ID
- [~] Reabrir conversa só para leitura — conversas guardadas
- 2ª fase Estimativa de créditos na conversa (cobrança)
- [x] Limite de turno: 90 min e 200 chamadas de ferramenta
- [ ] Tempo por chamada: ferramenta 120 s, workflow 300 s, agente conectado 600 s
- [x] Janela de conversa: 100 mensagens; as antigas saem
- [x] Código de erro na falha: aparece no teste, no histórico, no rastro e na avaliação

## Motor Microsoft Copilot: avaliação e monitoramento

Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/agents-experience/analytics-agent-evaluation-results
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/agents-experience/analytics-agent-evaluation-create
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/agents-experience/analytics-agent-evaluation-overview
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/agents-experience/analytics-agent-evaluation-view
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/agents-experience/analytics-overview
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/agents-experience/authoring-review-activity
- [x] Criar avaliação por CSV: até 5 MB, com modelo para baixar
- [~] Gerar 10 conversas com IA: pela descrição e instruções — conversas pela IA; o rápido pede 5
- [x] Escrever conversas à mão: resposta esperada opcional
- [x] Limites do conjunto: 20 conversas, 6 pares cada, 1.000 caracteres por pergunta ou resposta, nome com 50
- [x] Métodos: qualidade geral, segurança de conteúdo, sentido, uso de recurso, palavra-chave, similaridade, exata e classificação; até cinco
- [x] Segurança de conteúdo: violência, ódio, autolesão ou sexual, severidade de 0 a 7, padrão 3
- [~] Resumo da avaliação: execuções, nota média, duração e créditos — acerto testado; sem nota média nem créditos
- [x] Detalhe do caso: resposta completa e resultado de cada método
- [x] Comparar execuções: notas e datas lado a lado
- [x] Exportar resultados: CSV
- [x] Indicadores do Monitor: sessões, usuários, execuções autônomas, duração, sucesso e falha
- [x] Comparação com o período anterior: em percentual
- [x] Reações: totais, lista com filtro e conversa de origem
- [x] Uso de ferramentas: quais foram chamadas
- [x] Lista de sessões: 28 dias, com filtros e busca
- [x] Baixar sessões: até 29 dias
- [x] Executar de novo a avaliação: cada execução fica guardada em separado

## Motor Microsoft Copilot: publicação e compartilhamento

Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/agents-experience/integrate-copilot-studio-web-native-apps
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/agents-experience/publication-publish-agent
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/agents-experience/publication-channels-overview
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/agents-experience/publication-channels-mcp-agent-to-agent
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/agents-experience/authoring-share-agent
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/agents-experience/copilot-studio-mcp
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/agents-experience/copilot-studio-mcp-configure
- 2ª fase Publicar: diálogo com pendências, canais e progresso (publicação)
- 2ª fase Publicar mudanças: revisão antes de substituir a versão (publicação)
- 2ª fase Tentar de novo após falha: botão Retry (publicação)
- 2ª fase Ativar agente autônomo: só para si ou compartilhado (contas de serviço)
- 2ª fase Canais disponíveis: Copilot, Teams, site de demonstração e aplicativo web (canais)
- 2ª fase Expor agente como servidor MCP ou agente A2A (clientes externos)
- 2ª fase Níveis de acesso: Can edit, Can use e Can view analytics (multiusuário)
- 2ª fase Compartilhar com toda a organização (multiusuário)
- 2ª fase Copilot Studio MCP: criar, testar, publicar e monitorar agentes a partir de outro cliente (serviço em nuvem)
- 2ª fase Ligar aplicativo próprio ao agente: cliente em .NET, JavaScript ou Python (agente publicado)

## Motor Customer Conversation: agente e subagentes

Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/agents-experience/overview-customer-conversation
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/agents-experience/build-new-agent-customer-conversation
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/agents-experience/authoring-instructions-customer-conversation
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/agents-experience/sub-agents-overview-customer-conversation
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/agents-experience/sub-agents-add-customer-conversation
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/agents-experience/skills-create-customer-conversation
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/agents-experience/topics-create-customer-conversation
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/agents-experience/events-overview-customer-conversation
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/agents-experience/events-configure-customer-conversation
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/agents-experience/authoring-select-agent-model-customer-conversation
- [x] Criar por descrição: gera nome, descrição e instruções do agente principal
- [x] Descrição do agente: até 1.024 caracteres
- [x] Instruções gerais, de voz e de chat: abas separadas no agente principal
- [~] Referenciar recursos nas instruções: digitar "/" — tópico testado; ferramentas e variáveis não
- [x] Subagente: nome até 42 caracteres, descrição até 1.024 e instruções até 20.000
- [x] Recursos próprios do subagente: habilidades, ferramentas e conhecimento
- [x] Variáveis de entrada e saída do subagente
- [~] Habilidade generativa: nome até 64 caracteres, descrição até 200 — nome até 64; descrição vai até 1.024
- [x] Habilidade de tópico: tópico existente ou novo no canvas
- [~] Eventos padrão: início, fim, erro, login no site, reinício e silêncio — tópicos de sistema; sem login no site
- 2ª fase Eventos biométricos: código por SMS, consentimento e coleta de fala (serviço de voz)
- [x] Ligar ou desligar evento: não pode ser removido
- [~] Editar evento: abre como tópico — abre como tópico, sem teste
- [ ] Modo do modelo: otimizado para custo ou para latência

## Motor Customer Conversation: voz, ferramentas e memória

Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/agents-experience/tools-add-rest-api-customer-conversation
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/agents-experience/speech-chat-overview-customer-conversation
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/agents-experience/speech-chat-configure-customer-conversation
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/agents-experience/tools-prebuilt-customer-conversation
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/agents-experience/tools-prebuilt-add-customer-conversation
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/agents-experience/add-tools-custom-agent-customer-conversation
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/agents-experience/knowledge-sources-overview-customer-conversation
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/agents-experience/memory-overview-customer-conversation
- [~] Voz da fala: escolha, velocidade, tom e prévia no modo de custo — voz, velocidade e prévia testadas; tom não
- [ ] Vozes do modo de latência: Alloy, Ash, Ballad, Coral, Echo, Sage, Shimmer, Verse, Marin e Cedar
- 2ª fase Teclas do telefone: ligar, 3.000 ms entre teclas e # para terminar (telefonia)
- [~] Sensibilidade da fala: controle deslizante no modo de custo — gravada e usada; barra sem teste próprio
- [~] Detecção de fala pelo servidor: limiar, trecho anterior e duração do silêncio — opções existem; sem microfone
- [~] Detecção semântica: rapidez Low, Medium ou High — opções existem; sem microfone
- [~] Fim da fala: espera padrão de 700 ms no modo de custo — opção existe; sem microfone
- [~] Tempo limite de silêncio: desligado por padrão; 7.000 ms quando ligado — tempo testado; vem ligado por padrão
- 2ª fase Mensagem de espera: texto ou áudio, atraso 500 ms e mínimo 5.000 ms (telefonia)
- 2ª fase Escalar para Teams Phone: número, SIP ou fila (telefonia)
- 2ª fase Escalar por e-mail: um ou mais destinatários (e-mail)
- 2ª fase Escalar para atendimento ao cliente (central de atendimento)
- [x] Escalonamento padrão: marcar uma ferramenta para agentes sem configuração
- 2ª fase Autenticação por voz biométrica (serviço de voz)
- [~] Tipos de ferramenta: sistema, prompt, MCP, conector, workflow e REST — sem conector
- [x] Conhecimento por arquivos enviados
- 2ª fase Conhecimento por sites, Dynamics 365, SharePoint, Dataverse, Salesforce e ServiceNow (serviços externos)
- [x] Memória do cliente: nome, pendências e resumo das conversas anteriores
- [x] Parâmetros próprios de memória: até 5, texto, número ou booleano, com até 10 valores permitidos
- [x] Consolidação do parâmetro: manter só o mais novo ou acumular em lista
- 2ª fase Continuidade entre canais: identificador de contato comum (vários canais)
- 2ª fase Importar API REST: OpenAPI em JSON ou YAML até 5 MB (API externa)

## Motor Customer Conversation: teste, implantação e ajustes

Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/agents-experience/preview-test-customer-conversation
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/agents-experience/analytics-agent-evaluation-customer-conversation
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/agents-experience/publication-deploy-customer-conversation
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/agents-experience/publication-deploy-overview-customer-conversation
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/agents-experience/publication-channels-overview-customer-conversation
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/agents-experience/analytics-overview-customer-conversation
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/agents-experience/settings-overview-customer-conversation
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/agents-experience/settings-details-security-customer-conversation
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/agents-experience/settings-language-customer-conversation
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/agents-experience/settings-topics-customer-conversation
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/agents-experience/settings-variables-customer-conversation
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/agents-experience/settings-connections-customer-conversation
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/agents-experience/settings-entities-customer-conversation
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/agents-experience/settings-component-collections-customer-conversation
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/agents-experience/settings-advanced-customer-conversation
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/agents-experience/authoring-solutions-import-export-customer-conversation
- [~] Testar por texto ou por voz: Web Chat e Voice Call com transcrição ao vivo — texto e transcrição testados; sem microfone
- [x] Mapa de atividade ao lado do teste
- [x] Avaliação: resposta única ou conversa; 10 perguntas rápidas ou até 100
- [x] Avaliar rascunho ou versão publicada: escolha no conjunto
- 2ª fase Site de demonstração: mensagem de boas-vindas e sugestões de início (hospedagem)
- 2ª fase Chat em site próprio: personalizar marca e copiar script (site)
- 2ª fase Teams Phone, Dynamics 365, Genesys ou outra central (telefonia e central)
- [x] Monitoramento: sessões, engajamento, execuções com sucesso, reações e duração
- [x] Resumo por IA das análises
- [x] Resultados de conversa: abandonada, escalada, resolvida ou sem engajamento
- [x] Satisfação e sentimento: painéis próprios
- [~] Economia e métricas personalizadas: painéis próprios — métricas próprias; sem economia
- [x] Respostas sem fonte: chave para usar conhecimento geral do modelo
- 2ª fase Uso de informação da web: chave (Bing)
- [x] Envio de arquivos: PDF, TXT, CSV, XLSX e imagens até 15 MB
- [x] Ícone do agente: gerar, procurar ou enviar
- [x] Idiomas principal e secundários
- [x] Exportar e importar traduções: JSON ou ResX
- [x] Motor de NLU dos tópicos: Copilot Studio ou Azure CLU
- [~] Variáveis compartilhadas: abas Custom e System, com busca e criação — lista e criação; busca sem teste
- [x] Entidades compartilhadas: prontas, lista fechada e expressão regular
- [x] Coleções de componentes: instaladas, disponíveis, criar e importar
- [~] Transcrição detalhada, análise de sentimento e metadados: aba Advanced — sentimento e transcrição na Análise, sem aba
- 2ª fase Telemetria: Application Insights e OpenTelemetry (Azure)
- [x] Exportar e importar agente: por solução

## Aplicativos

Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/apps-experience/apps-overview
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/apps-experience/create-app
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/apps-experience/data-and-connections
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/apps-experience/publish-share-app
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/apps-experience/get-started
- [ ] Criar aplicativo por descrição: perguntas e geração de um app funcional
- [ ] Anexar arquivos como contexto: documento, planilha ou imagem
- [ ] Prévia interativa durante a criação
- [ ] Refinar por conversa: visual, campos, textos e ações
- [ ] Mandar captura de tela como contexto
- [ ] Anotar na tela do app: marcar a parte a mudar
- [ ] Alternar entre prévia e código
- [ ] Dados de exemplo gerados: podem reiniciar
- [ ] Dados no navegador: só naquele perfil
- 2ª fase Dados da organização: SharePoint, Dataverse e conexões (fontes corporativas)
- [ ] Executar o app: botão de reprodução
- 2ª fase Publicar versão estável: com validação (hospedagem)
- 2ª fase Compartilhar app: pessoas, grupos ou link (multiusuário)

## Modelos de agente

Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/template-fundamentals
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/template-m365-ext-benefits
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/template-it-helpdesk
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/template-safe-travels
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/template-sustainability-insights
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/template-weather
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/template-website-q-and-a
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/authoring-template-topics
- [~] Criar a partir de modelo: nome, descrição, instruções, ícone, idioma, conexão e conhecimento — só nome e tabela testados
- 2ª fase Modelo Benefits: dúvidas sobre benefícios da empresa (SAP SuccessFactors)
- [x] Modelo IT Helpdesk: suporte de TI com base de conhecimento
- [x] Modelo Safe Travels: orientações de viagem a funcionários
- [x] Modelo Sustainability Insights: metas e progresso de sustentabilidade, com tópicos prontos
- 2ª fase Modelo Weather: tempo atual, hoje e amanhã (previsão do tempo)
- 2ª fase Modelo Website Q&A: respostas a partir do site informado (internet)
- [ ] Idioma dos modelos: só inglês
- [x] Tópicos de lição do bot clássico: quatro exemplos, do simples à entidade própria

## Servidores MCP da Microsoft

Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/mcp-copilot-tools
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/mcp-user-tools
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/mcp-mail-tools
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/mcp-calendar-tools
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/mcp-teams-tools
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/mcp-word-tools
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/mcp-onedrive-tools
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/mcp-sharepoint-tools
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/mcp-dataverse
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/mcp-fabric-iq-ontology
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/mcp-windows-365-agents
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/mcp-management
- 2ª fase User: perfil, gestor, subordinados e lista de pessoas (Microsoft 365)
- 2ª fase Mail: criar, buscar, ler, responder, enviar, atualizar e excluir mensagens (Microsoft 365)
- 2ª fase Calendar: criar, alterar, aceitar, recusar, cancelar eventos e achar horário (Microsoft 365)
- 2ª fase Teams: conversas, mensagens, canais, equipes e membros (Microsoft 365)
- 2ª fase Word: criar documento, ler, comentar e responder comentário (Microsoft 365)
- 2ª fase OneDrive: ler, criar, renomear, mover, copiar, compartilhar e excluir (Microsoft 365)
- 2ª fase SharePoint: sites, bibliotecas, arquivos, listas, itens e colunas (Microsoft 365)
- 2ª fase Dataverse: listar e descrever tabelas, consultar, criar e atualizar registros (Dataverse)
- 2ª fase Fabric IQ Ontology: listar entidades e consultar (Fabric)
- 2ª fase Windows 365: mouse, teclado, tela, janelas, comandos e navegador em PC na nuvem (nuvem)
- 2ª fase MCP Management: listar, detalhar e criar servidores MCP (nuvem)
- 2ª fase Copilot: enviar mensagem, continuar conversa e anexar arquivos como base (Microsoft 365)

## Atalhos de teclado e acessibilidade

Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/authoring-search-within-agent
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/authoring-comments
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/adaptive-card-accessibility-tips
- [x] Ctrl+J ou Command+J: busca dentro do agente
- [~] Setas e Enter na busca: percorrer resultados e abrir — Enter testado; setas não
- [x] Ctrl+Enter: publicar comentário
- [~] Rótulo nos campos do cartão: propriedade label lida por leitores de tela — rótulo mostrado; leitor de tela sem teste
- [x] Mensagem de erro do campo do cartão: propriedade errorMessage
- [x] Título semântico no cartão: TextBlock com style heading
- [x] Dica do botão de mostrar ou ocultar: propriedade tooltip
- [x] Posição do rótulo em lista de escolha: ao lado ou acima (padrão)
<!--/inventario-->

## Autoavaliação
Último teste na tela, em 24/12/2026: 21 de 21 partes na rodada completa (243,6 s), com 276 de 280 comandos acionados. Os 4 restantes foram cobertos em seguida, repetindo sozinhas as partes `cartoes` e `uso`, que passaram: 280 de 280. Testes internos dos agentes: 71 de 71.

**Nota: 6/10** pela régua da paridade. Dá para montar um agente com tópicos, orquestração, ferramentas, agentes filhos, servidores MCP, conhecimento, prompts, memória, ganchos, voz, idiomas e pacotes, testar com rastro, avaliar e acompanhar o uso.

Pior que o original:
- A IA local é menor que a da nuvem: escolher tópico, planejar e responder com fontes erra mais. Os testes conferem o caminho com respostas de mentira, não a qualidade do modelo.
- Voz: a fala do agente usa as vozes do Windows. A pessoa digita ou usa o ditado do Windows (Win+H); o reconhecimento do navegador manda o áudio para a nuvem, por isso ficou de fora.
- O modelo treinado de intenções compara palavras; é mais simples que o do original e não vai junto no arquivo exportado.
- A análise de planilhas usa um cálculo próprio, não Python. A previsão é uma reta, sem estação do ano.
- Falta o uso do computador (mouse e teclado) e os canais de publicação.

Limitações conhecidas:
- Perguntas das entradas do tópico, opções de campos de formulário e textos de voz não entram na tradução.
- Duas teclas iguais em ouvintes diferentes não geram aviso.
- Importar instruções de um arquivo respeita o limite de 8.000 letras.
- Limpar as variáveis globais deixa vazio, não volta ao valor inicial.
- Economia e uso do mês são projeções.
- "Abrir" num fluxo criado por conversa abre o app Fluxos, não o fluxo.
- Um erro repetido na janela do cartão aparece duas vezes.

Corrigidos nesta rodada: o desenho cobria o título ao seguir o teste; a tecla curta disparava antes da combinação maior; o aviso de treino ficava na tela depois de treinar; a caixa de criar conversando cortava embaixo.
