# Inventário de funções do Microsoft Copilot Studio (agentes)

Fonte única: learn.microsoft.com/en-us/microsoft-copilot-studio (páginas consultadas em 22/12/2026). Base = "standard harness" (experiência clássica, com tópicos e canvas); os dois harnesses novos têm áreas próprias no fim.

## Lacunas
- Zoom, minimapa e "ajustar à tela" no canvas de tópicos do motor padrão: nenhuma página aberta os descreve; só constam nos designers de fluxo e de workflow.
- Mover nó: a documentação só descreve recortar/colar e arrastar o ponto de ancoragem para mudar o caminho.
- Configuração chamada "formato de resposta" do agente: não encontrada em nenhuma página; o formato é orientado pelas instruções.
- Atalhos de teclado: não há página própria; só os citados em páginas de busca e comentários foram confirmados.
- Áreas dos dois motores novos, workflows, aplicativos, administração e servidores MCP: páginas longas lidas em trechos; detalhes finos (parâmetros, etapas) podem faltar.
- Guias de boas práticas (guidance), perguntas frequentes, regiões de dados e licenças governamentais: não viraram funções, por não descreverem capacidade visível.

## Início e criação de agentes
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/fundamentals-get-started · https://learn.microsoft.com/en-us/microsoft-copilot-studio/authoring-first-bot · https://learn.microsoft.com/en-us/microsoft-copilot-studio/template-fundamentals · https://learn.microsoft.com/en-us/microsoft-copilot-studio/authoring-install-agent
- Criar por linguagem natural: caixa na Home ou na página Agents; descrição de até 1.024 caracteres
- Geração automática na criação: IA preenche nome, descrição e instruções a partir da descrição
- Sugestões pós-criação: IA propõe gatilhos, canais, fontes de conhecimento e ferramentas; somem ao fim da sessão
- Aceitar sugestão: botão Add ao lado de cada uma
- Dispensar sugestão: Dismiss, com feedback opcional (polegar para baixo, comentário, consentir ou não em compartilhar contexto)
- Criar agente em branco pela Home: opção Agent na seção "começar do zero"
- Criar agente em branco pela página Agents: Create blank agent, pede nome e aceita configurações avançadas
- Escolher idioma principal na criação: não pode ser trocado depois (só a região)
- Escolher solução na criação: define o prefixo do nome de esquema {rede: solução Power Platform}
- Definir nome de esquema: só a parte após o prefixo é editável
- Trocar de ambiente: seletor antes de criar o agente {rede: ambientes Power Platform}
- Abrir a experiência clássica: menu de três pontos no rodapé da barra lateral
- Criar a partir de modelo: seção "Start with an agent template" na página Agents
- Modelos disponíveis: Benefits, IT Helpdesk, Safe Travels, Sustainability Insights, Weather, Website Q&A
- Configurar modelo antes de criar: nome, descrição, instruções, ícone, idioma principal e conhecimento
- Confirmar conexão de dados do modelo: editar, confirmar ou autenticar cada conexão {rede: conectores externos}
- Instalar agente gerenciado: catálogo "Install a managed agent" com página de requisitos {rede: catálogo Microsoft}
- Acompanhar instalação do agente gerenciado: janela pode ser fechada; faixa avisa a conclusão {rede: instalação na nuvem}
- Personalizar agente gerenciado com add-ons: pacotes de conexões e capacidades, via Customize na Overview {rede: pacotes da nuvem}
- Ver conteúdo de um add-on: lista fluxos, conhecimento e tópicos com filtro por tipo; somente leitura {rede: pacotes da nuvem}
- Excluir agente: pede digitar o nome para confirmar; exclusão definitiva

## Visão geral e identidade do agente
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/authoring-first-bot · https://learn.microsoft.com/en-us/microsoft-copilot-studio/authoring-instructions · https://learn.microsoft.com/en-us/microsoft-copilot-studio/configure-starter-prompts · https://learn.microsoft.com/en-us/microsoft-copilot-studio/authoring-search-within-agent · https://learn.microsoft.com/en-us/microsoft-copilot-studio/authoring-agent-status
- Renomear agente: até 42 caracteres, sem < nem >
- Editar descrição do agente: até 1.024 caracteres
- Editar instruções do agente: até 8.000 caracteres
- Inserir referência nas instruções com "/": menu com ferramentas, tópicos, agentes, conhecimento, variáveis e fórmulas Power Fx
- Autocompletar nome de objeto nas instruções: sugestões enquanto se digita após a barra
- Trocar ícone: PNG, menos de 72 KB, até 192 x 192 px
- Página Overview: reúne detalhes, instruções, modelo, conhecimento, ferramentas, gatilhos, agentes, tópicos e prompts sugeridos
- Prompts sugeridos: até 10, cada um com título e texto; geração automática possível na criação
- Exibição dos prompts sugeridos: página de boas-vindas no Teams e no Copilot; não aparecem no teste {rede: canais Teams/Copilot}
- Buscar dentro do agente: painel com Ctrl+J (Command+J no Mac), mostra itens recentes ao abrir
- Abrir resultado da busca: leva direto ao tópico, nó ou ferramenta; setas e Enter funcionam
- Alcance da busca: nome, descrição e texto de mensagens de nós
- Filtrar busca por tipo: Knowledge, Topics, Tools, Skills, Entities
- Resumo de status do agente (prévia): contagem de problemas por gravidade e selo de prontidão
- Gravidades do status: Blocking impede publicar; Warning e Info não bloqueiam
- Tabela de problemas: gravidade, mensagem, estado (rascunho/publicado/ambos), origem, categoria e ação
- Indicar itens bloqueados por política: cartões de ferramenta ou canal desativados com motivo {rede: políticas do locatário}
- Mensagem de orientação do administrador: texto simples até 400 caracteres, link HTTPS e e-mail de contato {rede: centro de administração}

## Modelo de IA e orquestração
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/authoring-select-agent-model · https://learn.microsoft.com/en-us/microsoft-copilot-studio/advanced-generative-actions · https://learn.microsoft.com/en-us/microsoft-copilot-studio/authoring-reasoning-models · https://learn.microsoft.com/en-us/microsoft-copilot-studio/authoring-retired-model · https://learn.microsoft.com/en-us/microsoft-copilot-studio/authoring-select-external-response-model · https://learn.microsoft.com/en-us/microsoft-copilot-studio/nlu-preview-model
- Escolher modelo principal: lista na seção Model da Overview, trocável a qualquer momento
- Categorias de modelo: Deep (raciocínio), Auto (roteia por turno), General (rápido e barato)
- Etiquetas de lançamento no seletor: Experimental, Preview, GA, Default, Retired, Cross-geo
- Modelo padrão com reserva: agente volta ao padrão se o escolhido for desligado ou ficar indisponível
- Usar modelo externo: Anthropic, Mistral ou xAI, na mesma lista {rede: provedores externos e liberação do administrador}
- Continuar com modelo aposentado: chave em Settings > Model, por até 30 dias após a troca automática {rede: ciclo de modelos na nuvem}
- Modelo de resposta em prévia: Primary response model na seção Responses das configurações
- Raciocínio profundo (prévia): chave Deep reasoning em Settings; exige orquestração generativa
- Forçar raciocínio em um passo: palavra-chave "reason" nas instruções
- Ver raciocínio usado: nó expansível no mapa de atividade com passos, dados e resultado
- Ligar ou desligar orquestração generativa: Settings > Generative AI > Orchestration, Sim/Não
- Orquestração generativa: escolhe e encadeia tópicos, ferramentas, agentes e conhecimento pela descrição
- Atender pedidos com várias intenções: aciona vários itens em sequência no mesmo turno
- Perguntar automaticamente por entradas faltantes: gera a pergunta a partir de nome e descrição do parâmetro
- Preencher entradas pelo contexto: usa mensagem atual e histórico recente
- Resumir resposta final: combina retornos de tópicos, ferramentas, agentes e conhecimento
- Orquestração clássica: casa a mensagem com frases de gatilho; ferramentas só dentro de tópicos
- Conhecimento como reserva no modo clássico: usado quando nenhum tópico casa
- Gerar descrições ao migrar do clássico: cria a descrição de cada tópico a partir das frases de gatilho
- Cancelar plano em andamento: nó End all topics interrompe os passos restantes
- Interceptar resposta gerada: gatilho próprio com Response.FormattedText e ContinueResponse
- Limpar histórico usado pelo planejador: nó Clear variable values, opção de histórico da sessão atual

## Tópicos: tipos, criação e gestão
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/authoring-create-edit-topics · https://learn.microsoft.com/en-us/microsoft-copilot-studio/nlu-authoring · https://learn.microsoft.com/en-us/microsoft-copilot-studio/authoring-topic-management · https://learn.microsoft.com/en-us/microsoft-copilot-studio/advanced-managing-topic-inputs-outputs · https://learn.microsoft.com/en-us/microsoft-copilot-studio/advanced-additional-settings-topic-action-inputs
- Criar tópico do zero: Add a topic > From blank, abre canvas só com o gatilho
- Criar tópico com Copilot: descrição em linguagem natural mais nome; gera frases de gatilho e nós
- Exemplos de descrição de tópico: lista clicável com opção de gerar mais
- Editar tópico com Copilot: painel descreve a mudança e aplica com Update
- Avaliar edição do Copilot: polegar para cima ou para baixo com comentário
- Limite da IA na criação: gera só nós de mensagem, pergunta e condição
- Tópicos personalizados predefinidos: saudação, encerramento e recomeço, editáveis e removíveis
- Detalhes do tópico: nome, nome de exibição (visto na desambiguação) e descrição interna
- Entradas do tópico: nome, tipo, descrição e entidade ("Identify as")
- Saídas do tópico: devolvem valores ao tópico chamador ou ao orquestrador
- Preenchimento dinâmico da entrada: pega do contexto ou pergunta ao usuário (padrão)
- Valor fixo da entrada: literal, variável ou fórmula Power Fx
- Should prompt user: define se tenta preencher a entrada antes de rodar o tópico
- Pergunta personalizada da entrada: texto próprio com variáveis ou Power Fx
- Repergunta da entrada: até 2 vezes (padrão), 1 vez ou nenhuma, com texto próprio
- Validação extra da entrada: fórmula booleana com mensagem de condição não atendida
- Falha ao obter a entrada: escalar, definir valor padrão ou deixar vazio, com mensagem própria
- Ativar/desativar tópico: chave na lista; desligado não dispara nem por redirecionamento
- Lista de tópicos: página com nome, estado e coluna de contagem de erros
- Copiar tópico: Make a copy, acrescenta "(Copy)" ao nome
- Renomear tópico: pela barra do canvas; evitar ponto no nome (quebra exportação)
- Verificador de tópico: painel com erros (impedem publicar) e avisos (não impedem)
- Ir ao nó com erro: clique no item do verificador
- Editor de código YAML: More > Open code editor; mostra e edita o tópico inteiro
- Reaproveitar tópico por YAML: copiar e colar entre agentes
- Limites: 1.000 tópicos por agente e 200 frases de gatilho por tópico

## Tópicos de sistema
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/authoring-system-topics · https://learn.microsoft.com/en-us/microsoft-copilot-studio/authoring-system-fallback-topic
- Editar ou desligar tópico de sistema: não podem ser criados nem excluídos
- Acionar tópico de sistema por redirecionamento: a partir de qualquer tópico
- Conversation Start: saúda e apresenta o agente no início da conversa
- Conversational boosting: gera resposta de conhecimento quando nada casa (modo clássico)
- End of Conversation: confirma se a dúvida foi resolvida; chamado por redirecionamento
- Escalate: oferece atendimento humano; dispara por frase ou pelo evento de escalonamento
- Fallback: avisa que não entendeu e pede reformulação; após 2 tentativas vai para Escalate
- Personalizar Fallback: gatilho de intenção desconhecida, com o texto não reconhecido em variável
- Multiple Topics Matched: "você quis dizer", lista tópicos parecidos para escolha
- On Error: mostra código do erro, ID da conversa e horário; no teste traz mensagem detalhada
- Reset Conversation: limpa variáveis e força a última versão publicada; não limpa o histórico
- Sign in: pede login no início ou ao chegar em nó com variável de autenticação {rede: provedor de identidade}

## Gatilhos de tópico
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/authoring-triggers
- The agent chooses: dispara pela descrição do tópico (orquestração generativa)
- User says a phrase: dispara por semelhança com frases (orquestração clássica)
- A message is received: qualquer atividade de mensagem
- A custom client event occurs: evento do cliente, filtrável por nome do evento
- An activity occurs: qualquer atividade, filtrável por tipo
- The conversation changes: atualização da conversa, como entrada de participante
- It's invoked: atividade invoke, típica do Teams {rede: canal Teams}
- It's redirected to: chamado explicitamente por outro tópico
- The user is inactive for a while: dispara após duração de inatividade configurada
- A plan completes: fim de todos os passos planejados (generativa)
- An AI-generated response is about to be sent: antes do envio; permite alterar ou barrar a resposta
- Trocar tipo de gatilho: ícone Change trigger ao passar sobre o nó
- Adicionar frases: uma a uma, várias por linha (Shift+Enter) ou coladas; recomendado 5 a 10
- Enviar arquivo de frases: texto de até 3 MB, uma por linha, com Append ou Replace
- Baixar frases: gera arquivo de texto
- Condição do gatilho: construtor visual ou fórmula Power Fx
- Prioridade do gatilho: número que define a ordem quando vários disparam
- Ordem padrão de execução: atividade > mensagem/evento/conversa/invoke > intenção; empate vai ao mais antigo

## Canvas de autoria
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/authoring-create-edit-topics · https://learn.microsoft.com/en-us/microsoft-copilot-studio/authoring-comments · https://learn.microsoft.com/en-us/microsoft-copilot-studio/authoring-variables
- Adicionar nó: ícone "+" abaixo de um nó ou entre dois nós
- Excluir nó: menu de três pontos ou barra de ferramentas
- Recortar, copiar e colar nós: um nó ou vários adjacentes selecionados
- Colar após o nó selecionado: pelo botão Paste
- Colar em ponto exato: opção Paste no menu do "+"
- Desfazer: Undo volta a última mudança
- Desfazer até o último salvamento: Undo to last save
- Refazer: Redo
- Mudar o caminho entre nós: arrastar o ponto de ancoragem no topo do nó para outro lugar do canvas
- Renomear nó: no próprio título ou pelo menu; até 500 caracteres; não vale para gatilho e Go to step
- Salvar tópico: botão Save na barra superior
- Painel de comentários: abre por Comments na barra; tópicos primeiro, depois nós em ordem
- Comentar no tópico: New no painel, enviar com Ctrl+Enter
- Comentar em um nó: New comment no menu do nó; ícone marca nós comentados
- Responder comentário: forma uma conversa encadeada; sem menção a pessoas
- Editar ou excluir comentário: só os próprios; exclusão definitiva
- Resolver e reabrir conversa: rótulo Resolved e ícone Reopen
- Navegar do comentário ao nó: seleciona e destaca no canvas
- Painel de variáveis: lista todas as variáveis disponíveis no tópico
- Aba Test do painel de variáveis: valores ao vivo durante o teste

## Nó de mensagem
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/authoring-send-message
- Enviar texto: caixa com negrito, itálico, lista com marcadores e numerada
- Inserir variável: ícone {x} com abas por escopo e busca
- Variações de mensagem: agente sorteia uma a cada execução
- Remover variação: ícone no canto da variação
- Imagem: por URL, com título opcional {rede: imagem hospedada}
- Vídeo: URL de MP4 público ou YouTube, com título, subtítulo, imagem, texto e botões {rede: vídeo hospedado}
- Cartão básico: texto, imagem e botões
- Cartão adaptável informativo: JSON ou designer, com prévia no nó
- Vários cartões em carrossel: padrão, um por vez
- Vários cartões em lista: pilha vertical
- Remover cartão: ícone no canto
- Respostas rápidas: botões de sugestão; somem após nova atividade, usuário ainda pode digitar
- Resposta rápida "enviar mensagem": envia e mostra no histórico (padrão)
- Resposta rápida "abrir URL": exige https://
- Resposta rápida "ligar": formato PhoneNumber:número {rede: telefonia do dispositivo}
- Resposta rápida "mensagem oculta": envia ao agente sem mostrar no histórico
- Mensagem de fala separada: aba Speech com texto diferente do exibido
- Marcas SSML na fala: Audio, Break, Emphasis, Prosody pelo menu; outras digitadas à mão

## Nó de pergunta
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/authoring-ask-a-question · https://learn.microsoft.com/en-us/microsoft-copilot-studio/advanced-entities-slot-filling
- Fazer pergunta: mesma riqueza do nó de mensagem (mídia, cartões, variações, respostas rápidas)
- Identificar opções de múltipla escolha: padrão; cada opção vira botão e aceita digitação
- Identificar a resposta inteira do usuário: guarda o texto completo
- Identificar entidade predefinida: qualquer uma da lista de entidades
- Identificar entidade personalizada: lista fechada ou regex, ou criar nova na hora
- Mostrar itens da entidade como botões: escolher quais valores aparecem
- Identificar opções de uma variável de lista: valores definidos em execução (até 100)
- Identificar uma entre várias entidades: até 5, uma de cada tipo; vence a primeira da lista
- Salvar resposta em variável: criar, renomear ou escolher existente
- Pular pergunta: permitir pular se já houver valor, ou perguntar sempre
- Número de reperguntas: até 2 vezes (padrão), 1 vez ou nenhuma
- Texto da repergunta: personalizável
- Include metadata: variável vira registro com Value, Literal e ConfidenceScore (0 a 1)
- Permitir vários valores: retorna tabela com todos os valores reconhecidos na frase
- Validação adicional: fórmula Power Fx booleana
- Mensagem de validação não atendida: personalizável
- Sem entidade válida, escalar: vai ao tópico Escalate (padrão)
- Sem entidade válida, definir valor: usa valor padrão e segue
- Sem entidade válida, deixar vazio: segue com variável em branco
- Sem entidade válida, redirecionar: vai ao tópico escolhido
- Mensagem de entidade não encontrada: personalizável
- Permitir interrupção por outro tópico: troca quando a resposta casa com alta confiança
- Restringir interrupção: somente tópicos selecionados

## Nó de cartão adaptável interativo
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/authoring-ask-with-adaptive-card · https://learn.microsoft.com/en-us/microsoft-copilot-studio/adaptive-cards-overview
- Perguntar com cartão adaptável: exige ao menos um botão de envio
- Designer embutido: monta elementos e ajusta propriedades visualmente
- Editor de payload JSON: colar ou escrever o cartão
- Versões de esquema: até 1.6; Teams e chat ao vivo só até 1.5; 1.6 só renderiza no teste
- Variáveis de saída automáticas: uma por campo do cartão
- Ajustar esquema de saída: Edit Schema corrige nomes e tipos
- Cartão dinâmico em Power Fx: converte JSON em fórmula com variáveis; sem volta automática ao JSON
- Reperguntas do cartão: até 2 (padrão), 1 ou nenhuma; reenvia o cartão
- Mensagem de nova tentativa: personalizável
- Permitir troca de tópico durante o cartão: padrão ligado; reenvia o cartão ao voltar
- Identificador no envio: dado em Action.Submit para distinguir cartões consecutivos

## Condições
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/authoring-using-conditions · https://learn.microsoft.com/en-us/microsoft-copilot-studio/authoring-condition-groups
- Adicionar condição: cria ramo verdadeiro e ramo "todas as outras condições"
- Comparar variável, operador e valor: operadores mudam com o tipo (igual, maior que, está em branco etc.)
- Comparar com literal, variável ou fórmula: seletor no campo de valor
- Combinar critérios: New condition com E ou OU
- Ramos adicionais (senão se): quantos quiser, avaliados da esquerda para a direita
- Inserir condição no grupo: Insert new condition, à direita da atual
- Reordenar condições: Reorder condition troca posições no mesmo grupo
- Corrigir tipos incompatíveis: botão Fix type mismatch gera a fórmula de conversão
- Condição por fórmula: Change to formula, precisa retornar booleano
- Voltar ao editor simples: Reset node
- Grupo de condições: um nó que gerencia várias condições (Advanced > Add a condition group)
- Grupo em tabela: edição estruturada com reordenação por arrastar
- Grupo em grafo: visual ramificado
- Converter condição existente em tabela: acrescentar _tv ao ID no editor de código

## Nós de variáveis, fluxo de tópicos e avançados
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/authoring-variables · https://learn.microsoft.com/en-us/microsoft-copilot-studio/authoring-topic-management · https://learn.microsoft.com/en-us/microsoft-copilot-studio/authoring-http-node · https://learn.microsoft.com/en-us/microsoft-copilot-studio/authoring-send-event-activities · https://learn.microsoft.com/en-us/microsoft-copilot-studio/authoring-create-search-query · https://learn.microsoft.com/en-us/microsoft-copilot-studio/authoring-create-custom-search
- Set a variable value: literal, outra variável ou fórmula; pode criar a variável ali
- Parse value: converte texto JSON ou objeto sem tipo em registro tipado
- Esquema por exemplo no Parse value: gera a partir de JSON de amostra
- Clear variable values: zera variáveis; opção extra limpa o histórico da conversa
- Go to another topic: redireciona e volta ao original no fim, passando entradas e saídas
- Go to step: salta para outro ponto do mesmo tópico (nó citado na documentação, não renomeável)
- End current topic: encerra o tópico e volta ao chamador
- End all topics: encerra tudo; próxima mensagem começa nova conversa
- End conversation: sinaliza fim da conversa
- Transfer conversation: transferência a humano como gestão de tópico {rede: central de atendimento}
- Loop through a list: percorre itens de uma variável tabela
- Send HTTP request: GET, POST, PATCH, PUT e DELETE para uma URL {rede: chamada a API}
- Cabeçalhos do HTTP: pares chave e valor {rede: chamada a API}
- Corpo do HTTP: sem conteúdo, JSON (literal ou Power Fx) ou bruto com tipo definido {rede: chamada a API}
- Tipo de resposta do HTTP: esquema gerado por JSON de exemplo, salvo em variável {rede: chamada a API}
- Erro do HTTP: gerar erro (On Error) ou continuar guardando status e corpo {rede: chamada a API}
- Tempo limite do HTTP: em milissegundos, padrão 30 s {rede: chamada a API}
- Event activity: envia evento com nome e valor (literal, variável ou fórmula) ao cliente
- Invoke activity: envia outros tipos, com nome e valor opcionais
- Atividade typing: sinaliza "digitando" ao canal
- Invoke response: responde a invoke do Teams {rede: canal Teams}
- Atividade handoff: transferência com valor controlado {rede: canal externo}
- Ferramentas do cliente: ação declarada em YAML que o cliente executa e devolve por evento
- Ferramentas do cliente dinâmicas: definidas na variável System.ClientPluginActions
- Create search query: reescreve a pergunta usando o histórico e guarda em variável
- Custom search: busca nas fontes escolhidas e devolve resultados crus em variável
- Opções do Custom search: só fontes selecionadas, adicionar conhecimento, busca web, moderação e mensagem de espera
- Nó de prompt, fluxo, conector e demais ferramentas: chamados por Add a tool, com mapeamento de entradas e saídas

## Nó de respostas generativas
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/nlu-boost-node · https://learn.microsoft.com/en-us/microsoft-copilot-studio/nlu-generative-answers-custom-data · https://learn.microsoft.com/en-us/microsoft-copilot-studio/nlu-generative-answers-bing · https://learn.microsoft.com/en-us/microsoft-copilot-studio/nlu-generative-answers-azure-openai · https://learn.microsoft.com/en-us/microsoft-copilot-studio/nlu-generative-answers-prompt-modification
- Adicionar respostas generativas a um tópico: Advanced > Generative answers
- Entrada do nó: normalmente Activity.Text, aceita outra variável
- Fontes próprias do nó: têm prioridade sobre as do agente
- Search only selected sources: limita às fontes marcadas, sem reserva nas demais
- Dados personalizados: tabela com Content (obrigatório), ContentLocation e Title; só os 3 primeiros registros
- Responder só com dados de variável: fontes desmarcadas, web e conhecimento geral desligados
- Busca pública no nó: Bing em sites informados {rede: Bing}
- Bing Custom Search no nó: por ID de configuração {rede: Bing}
- Azure OpenAI sobre dados próprios: conexão com parâmetros do modelo {rede: Azure}
- Conhecimento geral da IA no nó: ligar ou desligar
- Instruções personalizadas do nó: até 8.000 caracteres, com variáveis e Power Fx
- Moderação do nó: de Low a High; padrão High
- Guardar resposta em variável: sem enviar, desmarcando Send a message
- Mostrar resposta em cartão adaptável: fórmula usando a variável da resposta
- Formatos lidos: páginas modernas do SharePoint, DOCX, PPTX e PDF

## Entidades e preenchimento de campos
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/advanced-entities-slot-filling · https://learn.microsoft.com/en-us/microsoft-copilot-studio/authoring-variables-about
- Listar entidades: Settings > Entities, com painel de explicação de cada uma
- Entidades predefinidas numéricas: Age, Integer, Money, Number, Ordinal, Percentage, Speed, Temperature, Weight
- Entidades predefinidas de lugar: City, Continent, Country or region, Point of interest, State, Street address, Zip code
- Entidades predefinidas de contato: Email, Organization, Person name, Phone number, URL
- Outras entidades predefinidas: Boolean, Color, Date and time, Duration, Event, Language
- Normalizar valor extraído: "1000 dollars" vira o número 1000
- Criar entidade de lista fechada: nome, descrição e itens
- Editar ou apagar item da lista: direto no painel
- Sinônimos por item: painel próprio, amplia o casamento
- Correspondência inteligente: corrige erros de digitação e casa por sentido
- Importar itens por arquivo: texto até 3 MB, um por linha, sinônimo após "|"; Append ou Replace
- Baixar itens: arquivo de texto no mesmo formato
- Criar entidade regex: sintaxe .NET (JavaScript no NLU+), diferencia maiúsculas salvo (?i)
- Combinar padrões regex: alternância com "|"
- Entidade de lista aberta: tabela em execução com DisplayName e Synonyms, até 100 entradas
- Preenchimento de campo: valor extraído vai para a variável da pergunta
- Preenchimento proativo: várias informações na mesma frase pulam perguntas seguintes
- Desambiguar campo incerto: agente oferece opções quando o mapeamento é duvidoso
- Unir vários valores em texto: Power Fx Concat sobre a tabela

## Variáveis
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/authoring-variables-about · https://learn.microsoft.com/en-us/microsoft-copilot-studio/authoring-variables · https://learn.microsoft.com/en-us/microsoft-copilot-studio/authoring-variables-bot
- Escopo de tópico: padrão, prefixo Topic.
- Escopo global: prefixo Global., visível em todos os tópicos na mesma sessão; nome único
- Escopo de sistema: prefixo System., criado automaticamente
- Escopo de ambiente: prefixo Environment., somente leitura {rede: Power Platform}
- Variável de ambiente secreta: lida do Key Vault em execução, cache de 5 min {rede: Azure Key Vault}
- Tipos de variável: String, Boolean, Number, Table, Record, DateTime, Choice, Blank
- Tipo fixado na primeira atribuição: outro tipo depois gera erro
- Renomear variável: painel de propriedades
- Converter em global: sem volta para tópico
- Receber valor de outros tópicos: pula a pergunta se já vier preenchida
- Devolver valor ao tópico original: aparece como saída no nó de redirecionamento
- Ver todas as referências da variável global: lista de tópicos com salto ao nó
- Excluir variável global: aviso; referências viram Unknown
- Valor global definido por fonte externa: opção External sources can set values
- Espera por valor externo: tempo limite em ms e valor padrão "Get value from this node if empty"
- Passar variável pela URL do agente: ?Nome=valor, sem prefixo e sem diferenciar maiúsculas
- Passar variável pelo canvas web: evento pvaSetContext
- Variáveis de sistema da atividade: Activity.Attachments, Channel, ChannelData, ChannelId, From.Id, From.Name, Name, Recipient.Id, Recipient.Name, Text, Type, TypeId, Value
- Variáveis de sistema do agente: Bot.EnvironmentId, Id, Name, SchemaName, TenantId
- Variáveis de sistema da conversa: Conversation.Id, InTestMode, LocalTimeZone, LocalTimeZoneOffset
- Variáveis de erro: Error.Code e Error.Message
- Contador de não entendimento: FallbackCount
- Variáveis de inatividade: InactivityTimer.Continue e InactivityTimer.Count
- Última mensagem: LastMessage.Id e LastMessage.Text
- Variáveis do reconhecedor: ExtractedEntities, IntentOptions, LastIntent.Name, LastIntent.ConfidenceScore, SelectedIntent, TriggeringMessage.Id, TriggeringMessage.Text, MultipleTopicsMatchedReason
- Idioma do usuário: User.Language, gravável por conversa
- Variáveis de voz: InputDTMFKeys, SpeechRecognition.Confidence, SpeechRecognition.MinimallyFormattedText, UserInputType, OnlyAllowDTMF, SipUuiHeaderValue {rede: telefonia}
- Variáveis de usuário autenticado: DisplayName, Email, FirstName, Id, IsLoggedIn, LastName, PrincipalName, AccessToken, SignInReason {rede: provedor de identidade}
- Acessar variáveis de sistema ocultas: só por fórmula

## Power Fx
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/advanced-power-fx
- Editor de fórmulas: aba Formula com autocompletar
- Fórmula em Set variable: resultado define tipo e valor
- Fórmula em condição: retorna booleano
- Notação numérica: ponto decimal e vírgula entre parâmetros
- Funções de texto: Text, Concat, Concatenate, Len, Lower, Upper, Proper, IsMatch, Match, MatchAll, EndsWith, StartsWith, Find, Replace, Substitute
- Funções lógicas: Boolean, And, Or, Not, If, Switch
- Funções numéricas: Decimal, Float, Value, Int, Round, RoundDown, RoundUp, Trunc
- Funções de tabela e registro: Count, CountA, CountIf, CountRows, ForAll, First, FirstN, Index, Last, LastN, Filter, Search, LookUp, JSON, ParseJSON
- Funções de data: Date, DateTime, Time, DateValue, TimeValue, DateTimeValue, Day, Month, Year, Hour, Minute, Second, Weekday, Now, Today, IsToday, UTCNow, UTCToday, IsUTCToday, DateAdd, DateDiff, TimeZoneOffset
- Funções de vazio e erro: Blank, Coalesce, IsBlank, IsEmpty, Error, IfError, IsError, IsBlankOrError
- Literais aceitos: texto, booleano, número, registro, tabela, data e Blank(); Choice não

## Painel de teste
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/authoring-test-bot
- Abrir ou ocultar painel: botão Test em qualquer página
- Conversar com o rascunho: sem publicar; salvar o tópico já aplica a mudança
- Ir da resposta ao nó: clique na mensagem abre o tópico no nó que respondeu
- Marcar nós executados: visto e borda colorida no canvas
- Track between topics: segue a conversa automaticamente entre tópicos
- Show activity map: mostra ou esconde o plano em tempo real
- Reiniciar conversa: Start new test session
- Inspecionar variáveis no teste: aba Test do painel Variables
- Salvar instantâneo: botContent.zip com dialog.json (diagnóstico) e botContent.yml (conteúdo)
- Gerenciar conexões do teste: menu de três pontos {rede: conectores}
- Reportar problema: Flag an issue envia o ID da conversa {rede: suporte Microsoft}
- Iniciar avaliação automática: ícone Evaluate no painel
- Limite do teste: gatilhos de inatividade e de segundo plano podem não disparar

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
- Adicionar fonte no agente: pela página Overview ou Knowledge; vale para o agente todo
- Adicionar fonte no nó de respostas generativas: vale só para aquele nó
- Nome e descrição da fonte: a descrição orienta a escolha da fonte na orquestração generativa
- Sugestões de fontes: até 10, tiradas de agentes anteriores ou compartilhados (arquivos, SharePoint, sites, Dataverse) {rede: histórico do locatário}
- Site público: até 25 URLs (generativa) ou 4 (clássica), até 2 níveis de caminho, sem sites com login {rede: busca do Bing}
- URL dinâmica de site: aceita `{variavel}` no caminho ou como URL inteira (variável personalizada, de sistema ou de ambiente) {rede: busca do Bing}
- Enviar arquivos: arrastar e soltar ou procurar; 512 MB por arquivo, 500 por agente
- Formatos de arquivo aceitos: doc/docx, xls/xlsx, ppt/pptx, pdf, txt/md/log, html/htm, csv, xml, odt/ods/odp, epub, rtf, pages/key/numbers, json, yml/yaml, tex
- Restrições de arquivo: sem imagem, áudio, vídeo, executável ou arquivo criptografado; imagens com texto alternativo em PDF são lidas
- Reenvio com o mesmo nome: cria uma cópia, não substitui
- Baixar arquivo enviado: pela lista de conhecimento
- Excluir arquivo: remoção definitiva
- Excluir arquivos específicos de um nó: configurado pelo editor de código
- Grupo de arquivos: criar com arquivos novos ou já existentes; até 25 grupos por agente, 500 arquivos por grupo
- Instruções do grupo: texto rico com variáveis globais, além de nome e descrição
- Adicionar ou remover arquivos do grupo: mínimo de 1 arquivo
- Desagrupar ou excluir grupo: desagrupar só se o total continuar em até 500 arquivos
- Site do SharePoint: 25 URLs (generativa) ou 4 (clássica); Shift+Enter separa várias {rede: SharePoint}
- Filtros do SharePoint: título, autor, modificado por e modificado em, com valor fixo ou variável {rede: SharePoint}
- Listas do SharePoint: até 15, consulta nas primeiras 2.048 linhas {rede: SharePoint}
- Arquivos do SharePoint/OneDrive sincronizados: 1.000 arquivos, 50 pastas, 10 níveis, 512 MB cada, sincronia a cada 4 a 6 h {rede: Microsoft 365}
- Tabelas do Dataverse: 15 tabelas por fonte {rede: Dataverse}
- Sinônimos de coluna: nome até 100 e descrição até 1.000 caracteres {rede: Dataverse}
- Glossário de termos: mesmos limites dos sinônimos {rede: Dataverse}
- Busca em colunas de texto longo e de arquivo: prévia {rede: Dataverse}
- Azure AI Search: um índice vetorial; login por chave, certificado, entidade de serviço ou Entra {rede: Azure}
- Bing Custom Search: informa o ID da configuração e substitui sites públicos {rede: Bing}
- Conectores em tempo real como conhecimento: consulta o sistema na hora, sem copiar dados {rede: serviço externo}
- Conectores do Copilot (Microsoft Graph): usa conteúdo já indexado no locatário {rede: Microsoft 365}
- Artigos de Salesforce, ServiceNow, Confluence e Zendesk: sincronizados a cada 4 a 6 h {rede: serviço externo}
- Pré-seleção de fontes: acima de 25 fontes, o agente filtra pela descrição
- Limites totais: 500 fontes por agente e 5 tipos diferentes ao mesmo tempo
- Limites clássicos por nó: Azure OpenAI 5, Bing Custom 2, dados personalizados 3, SharePoint 4, sites 4, arquivos sem limite
- Estado da fonte: Ready, In progress, Unknown ou Error
- Editar fonte: nome, descrição, URL ou tabelas conforme o tipo
- Desligar fonte: fica fora das respostas sem ser excluída
- Excluir fonte: pela lista de conhecimento
- Marcar fonte como oficial: só orquestração clássica; a resposta mostra a indicação
- Avaliar resposta gerada: polegar para cima ou para baixo

## Configurações de conhecimento e intérprete de código
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/knowledge-source-settings
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/knowledge-code-interpreter-structured-data
- Permitir respostas sem fundamento: desligado, bloqueia o turno sem fonte nem ferramenta e aciona o tópico de fallback
- Busca na web: chave que libera informações da internet {rede: Bing}
- Moderação de conteúdo: de Low a High, padrão High; agente, tópico ou prompt, com o tópico prevalecendo
- Fundamentação no grafo do locatário com busca semântica: chave no agente {rede: Microsoft 365}
- Ligar o Work IQ: usa o contexto de trabalho do usuário {rede: Microsoft 365}
- Envio de arquivos pelo usuário: chave nas configurações de IA generativa
- Intérprete de código: chave que habilita Python nas respostas
- Continuar com modelos aposentados: chave de permanência temporária {rede: modelo hospedado}
- Citações nas respostas: no Teams, até 20 citações, título de cerca de 80 e trecho de cerca de 480 caracteres
- Analisar CSV e Excel no chat: estatística, junções, previsão e gráficos; até 10 arquivos de 16 MB
- Baixar tabelas e gráficos gerados: botão na resposta
- Analisar planilhas de biblioteca do SharePoint: mesma análise sobre arquivos remotos {rede: SharePoint}

## Ferramentas do agente
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/add-tools-custom-agent
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/library-add-actions
- Adicionar ferramenta ao agente: página Tools > Add a tool
- Adicionar ferramenta a um tópico: abas de ferramentas básicas, conectores e ferramentas
- Tipos de ferramenta: conector pronto, conector personalizado, fluxo de agente, prompt, API REST, MCP, uso do computador, ferramenta de cliente e habilidade do Bot Service
- Nome e descrição da ferramenta: usados pelo orquestrador para decidir a chamada
- Decisão dinâmica pelo agente: ligada por padrão; desligada, só roda quando citada ou em tópico
- Confirmar com o usuário antes de rodar: padrão No
- Credencial da ferramenta: do usuário final ou do criador {rede: contas e conexões}
- Entradas preenchidas por IA: opção Dynamically fill with AI
- Entradas com valor personalizado: literal, variável ou fórmula Power Fx
- Personalizar entrada: nome, descrição, tipo de entidade, novas tentativas e validação
- Ao terminar, não responder: opção padrão
- Ao terminar, escrever com IA generativa: resposta a partir das saídas
- Ao terminar, enviar resposta fixa: texto com variáveis
- Ao terminar, enviar cartão adaptável: com as saídas da ferramenta
- Escolher saídas disponíveis: seleção das variáveis que o agente enxerga
- Ligar ou desligar ferramenta: chave Enabled
- Excluir ferramenta: menu da linha
- Limite de ferramentas: 128 por agente, recomendado 25 a 30; cada agente filho tem limite próprio
- Aviso de ferramenta bloqueada: ícone informativo quando a política impede o uso {rede: política do administrador}
- Lista geral de ferramentas: nome, tipo, criador, estado e agentes; busca e filtro por tipo
- Criar ferramenta sem agente: prompt, fluxo, uso do computador, MCP, conector personalizado ou API REST
- Página de detalhes da ferramenta: editar, adicionar a um agente ou exportar em solução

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
- Criar prompt como ferramenta: em Tools ou por nó de tópico (Add a tool > New prompt)
- Usar prompt em fluxo: ação Run a prompt, com prompt existente ou novo
- Renomear prompt: no editor
- Inserir conteúdo dinâmico: tecla "/" ou Add content
- Entrada de texto: nome e valor de exemplo
- Entrada de imagem ou documento: PNG, JPG, JPEG ou PDF; menos de 25 MB no total e de 50 páginas, prazo de 100 s
- Fórmula Power Fx no prompt: referencia entradas como `Input.'nome'`
- Testar prompt: roda com os valores de exemplo antes de salvar
- Assistente de escrita do prompt: gera rascunho de uma descrição de 4 a 500 caracteres; Keep it aceita
- Biblioteca de modelos: busca e filtro por área de trabalho e por tarefa (analisar, classificar, criar, extrair, resumir)
- Copiar link do modelo: compartilha um modelo da biblioteca {rede: link hospedado}
- Conhecimento do Dataverse no prompt: tabelas e colunas, relações até 2 níveis e filtro {rede: Dataverse}
- Quantidade de registros recuperados: padrão 30, máximo 1.000 {rede: Dataverse}
- Conhecimento de Salesforce, Oracle, SAP e Zendesk: por conector {rede: serviço externo}
- Incluir links na resposta: chave que mostra a origem dos registros
- Saída em texto: formato padrão
- Saída em JSON: formato detectado no teste ou por exemplo personalizado; volta à detecção automática e mostra o esquema
- Saída em documento: modelo Word até 20 MB com `{{Campo}}` e `{{tabela.coluna}}` (prévia)
- Escolher modelo do prompt: categorias Mini, General e Deep
- Temperatura: 0 a 1, padrão 0
- Moderação do prompt: Low, Moderate (padrão) ou High
- Modelo próprio do Azure AI Foundry: conectado ao prompt {rede: Azure}
- Intérprete de código no prompt: gera ou trata Excel, Word, PowerPoint, PDF e gráficos; um arquivo de entrada e um de saída por execução
- Compartilhar prompt: papéis usuário ou coproprietário, com opção de parar {rede: multiusuário}
- Visões de prompts: meus, compartilhados comigo e todos {rede: multiusuário}
- Central de testes em lote: abre pelo menu do prompt em Test hub (prévia)
- Casos de teste por CSV: envio com modelo de esquema para baixar
- Casos de teste gerados por IA: a partir do próprio prompt
- Casos de teste de atividade recente: aproveita execuções anteriores
- Casos de teste manuais: digitados um a um
- Critérios do teste: qualidade da resposta, correspondência ou JSON correto, com nota mínima
- Rodar testes: todos ou só os selecionados
- Histórico de testes: nota de acerto por rodada, comparação e motivo de aprovação ou falha
- Revisão humana do resultado: etapa recomendada antes de usar a saída em automações

## Conectores, fluxos como ferramenta e API REST
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/advanced-connectors
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/advanced-flow-create
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/flow-modify-use-with-agent
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/advanced-use-flow
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/agent-extend-action-rest-api
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/authoring-connections
- Conectores prontos: padrão ou premium, com busca de serviço {rede: serviço externo}
- Criar conexão: com credencial do usuário ou do criador {rede: serviço externo}
- Compartilhar conexão: permissão de uso ou de uso e compartilhamento {rede: multiusuário}
- Conector personalizado: incluído como ferramenta {rede: serviço externo}
- Fluxo como ferramenta: gatilho When an agent calls the flow e ação Respond to the agent
- Parâmetros do fluxo: entradas no gatilho e saídas na resposta
- Limite de resposta do fluxo: 100 s, com resposta assíncrona desligada; passos após a resposta podem durar até 30 dias
- Adaptar fluxo existente: troca gatilho e resposta para uso pelo agente
- Verificador e publicação do fluxo: exigidos antes do uso
- API REST por OpenAPI: arquivo JSON v2 (v3 é convertido), descrição e solução (prévia)
- Autenticação da API: nenhuma, chave em cabeçalho ou consulta, ou OAuth 2.0
- Escolher operações da API: cada uma vira ferramenta, com nome, descrição e parâmetros editáveis
- Página de conexões do agente: lista nome, ferramentas e fontes que usam e estado {rede: contas externas}

## Servidores MCP
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/agent-extend-action-mcp
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/mcp-add-existing-server-to-agent
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/mcp-add-components-to-agent
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/mcp-create-new-server
- Adicionar servidor MCP por assistente: nome, descrição e URL
- Transporte MCP: só Streamable; SSE deixou de ser aceito em agosto de 2025
- Autenticação do servidor MCP: nenhuma, chave de API em cabeçalho ou consulta, ou OAuth 2.0 (descoberta dinâmica, dinâmica ou manual)
- MCP por conector personalizado: importa definição OpenAPI em YAML
- Usar ferramentas e recursos do servidor: prompts MCP não são aceitos
- Ver ferramentas e recursos: tabelas na página do servidor
- Permitir tudo: chave Allow all; desligada, ferramentas novas entram desligadas
- Ligar ou desligar cada ferramenta MCP: chave individual
- Atualização automática: mudanças do servidor aparecem no agente
- Requisito: orquestração generativa ligada

## Uso do computador
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/computer-use
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/configure-where-computer-use-runs
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/human-supervision-computer-use
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/monitor-computer-use
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/administer-computer-use
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/computer-use-standalone
- Adicionar uso do computador: nome, descrição, modelo e instruções, com modelos prontos
- Entradas da tarefa: valores passados pelo agente
- Navegador hospedado: máquina pronta da Microsoft {rede: nuvem}
- Grupo de Cloud PCs: máquinas gerenciadas {rede: nuvem}
- Máquina própria: computador Windows registrado
- Fila de execuções: aguarda máquina livre
- Credenciais guardadas: para site ou aplicativo de computador; armazenamento interno ou Key Vault
- Lista de acesso: sites permitidos (com curinga) e aplicativos permitidos
- Exigir HTTPS: chave na lista de sites
- Testar com acompanhamento: passos em registro e imagem ao vivo, com botão de parar
- Supervisão humana: revisores, prazo de resposta e pedido por e-mail ou na conversa {rede: e-mail do revisor}
- Reprodução da sessão: capturas, ações com coordenadas e horários
- Resumo da sessão: sites, aplicativos e credenciais usados
- Exportar registro da sessão: baixa os dados da execução
- Nível do registro: tudo, sem capturas ou mínimo
- Retenção do registro: 7 dias por padrão, até 33.554.432 minutos; 0 ou -1 guarda para sempre
- Auditoria no Purview: eventos de uso {rede: Microsoft 365}
- Desativar recurso: controle do administrador {rede: administração do locatário}
- Ferramenta independente: abas Overview, Designer e Activity, com parâmetros de entrada e saída (prévia)
- Execuções da ferramenta independente: últimos 28 dias
- Rascunho e publicação da ferramenta: Save draft e Publish
- Usar em agente ou fluxo: cópia no agente ou nó Run a computer use tool no fluxo

## Gatilhos de evento (agentes autônomos)
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/authoring-triggers-about
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/authoring-trigger-event
- Adicionar gatilho de evento: Overview > Triggers > Add trigger; exige orquestração generativa
- Biblioteca de gatilhos: eventos de serviços Microsoft e de parceiros {rede: serviço externo}
- Gatilho de recorrência: dispara em intervalo definido
- Parâmetros do evento: delimitam o que dispara, como a tabela observada
- Carga do gatilho: JSON ou texto, com conteúdo padrão ou instruções próprias
- Editar gatilho: parâmetros e carga no Power Automate
- Testar gatilho: escolhe uma ocorrência recente e envia ao painel de teste
- Reagir após publicar: antes da publicação, só responde a teste manual
- Aviso de credencial do autor: aparece ao publicar agente com gatilho {rede: contas externas}
- Acompanhar disparos: página Activity mostra gatilho e reação passo a passo
- Bloquear gatilhos: política do administrador {rede: administração do locatário}
- Limite prático de sequência: recomendado menos de 15 ações ou tópicos seguidos

## Agentes filhos e conectados
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/authoring-add-other-agents
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/add-agent-child-agent
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/add-agent-copilot-studio-agent
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/add-agent-foundry-agent
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/add-agent-fabric-data-agent
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/add-agent-microsoft-365-agents-sdk-agent
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/add-agent-agent-to-agent
- Página Agents: lista agentes filhos e conectados
- Criar agente filho: nome, descrição, instruções, conhecimento e ferramentas próprias
- Referência com "/" nas instruções: ferramentas, variáveis, Power Fx ou outros agentes
- Quando usar o filho, por descrição: opção padrão
- Quando usar o filho, por evento: mensagem, evento de cliente, qualquer atividade, mudança na conversa, invocação, redirecionamento, inatividade, plano concluído ou resposta de IA prestes a sair
- Condição do agente filho: construtor visual ou fórmula Power Fx
- Prioridade do agente filho: número menor roda antes; empate segue a ordem de criação
- Entradas do agente filho: nome, descrição, tipo de dado e obrigatoriedade
- Coleta de entrada: perguntar ao usuário, texto da pergunta, até 2 repetições, texto da repetição, condição e mensagem de condição não atendida
- Entrada não encontrada: escalar, definir valor ou deixar vazia, com mensagem própria
- Saídas do agente filho: nome, descrição e tipo de dado
- Comportamento após o filho: não responder (padrão), IA generativa, resposta fixa ou cartão adaptável
- Conectar outro agente do estúdio: mesmo ambiente, publicado e com conexão permitida
- Passar histórico da conversa: caixa que pode ser desmarcada
- Descrição local do agente conectado: ajustada sem alterar o original
- Permitir que outros agentes usem este: chave nas configurações, ligada por padrão
- Conectar agente do Microsoft Foundry: URL do projeto e ID do agente (prévia) {rede: Azure}
- Conectar agente de dados do Fabric: escolhido da lista; não aceita redirecionamento por tópico (prévia) {rede: Fabric}
- Conectar agente do Microsoft 365 Agents SDK: agente externo (prévia) {rede: serviço externo}
- Conectar agente por protocolo A2A: agente externo compatível {rede: serviço externo}
- Redirecionar para agente no tópico: nó Add an agent, com entradas e saídas em variáveis; o tópico continua depois
- Ligar ou desligar agente: chave Enabled
- Excluir agente filho: menu da linha
- Desconectar agente: remove o vínculo e mantém o agente original
- Limite de composição: agente que já tem conectados não pode ser conectado a outro principal

## Atividade e mapa de atividades
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/authoring-review-activity
- Mapa em tempo real no teste: nós, entradas, saídas, erros e duração de cada passo
- Abrir mapa automaticamente: opção Show activity map when testing
- Acompanhar entre tópicos: mostra os nós do tópico conforme rodam
- Ver carga do gatilho no teste: aparece como mensagem só para o autor
- Painel de variáveis no teste: globais, de ambiente, de sistema e personalizadas
- Cadeia de raciocínio: mostra etapas do modelo no teste e no mapa, só em modelos selecionados
- Lista de atividades: nome, canal, data, passos concluídos, último passo e estado
- Atividades automáticas: aparecem com usuário Automated
- Editar colunas: mostrar, ocultar e reordenar
- Ordenar atividades: clique no cabeçalho, com inversão
- Filtrar atividades: data, canal, estado e erros
- Filtros rápidos de estado: Failed, Blocked, In progress, Waiting for user e Completed
- Visão transcrição e mapa: padrão ao abrir uma atividade
- Visão só mapa: alternada em View
- Detalhe do nó de conhecimento: consulta feita, resposta, fontes citadas e fontes pesquisadas sem uso
- Detalhe do nó de ação: entradas e saídas, com atalho Edit para a configuração
- Justificativa da escolha: Show rationale gera explicação por IA em passos concluídos
- Fixar atividade: mantém no topo da lista e pode ser desfeita
- Estados da sessão: Submitted, In progress, Input required, Auth required, Complete, Canceled, Failed e Rejected
- Ver atividades de outros usuários: depende de liberação do administrador {rede: multiusuário}
- Enviar comentário sobre a qualidade: ícone Feedback {rede: envio à Microsoft}

## Entrada de arquivos e imagens do usuário
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/image-input-analysis
- Ligar envio de arquivos: Settings > Generative AI > File uploads
- Anexar no chat: ícone de clipe no painel de teste e nos canais compatíveis
- Formatos do usuário: DOCX, CSV, PDF, TXT, JPG, PNG, WebP e GIF sem animação; XLSX e PPTX experimentais
- Limite por arquivo: 15 MB; PDF até 40 páginas e cerca de 30 MB processados
- Limite de texto: 30.000 caracteres por arquivo e no total sem intérprete de código; sem limite com ele
- Leitura de Word: parágrafos e tabelas do corpo; caixas de texto, diagramas, cabeçalhos e objetos podem ficar de fora
- Aviso de arquivo protegido: informa que está criptografado ou com senha
- Liberar arquivos acumulados: nó de limpar variáveis apaga o histórico da conversa
- Canal sem suporte: anexo é ignorado, como em voz e SharePoint {rede: canais}

## Idiomas e localização
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/authoring-language-support
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/multilingual
- Idioma principal: definido na criação e não alterável
- Região do idioma principal: alterável em Settings > Languages > Edit quando há mais de uma
- Adicionar idiomas secundários: Settings > Languages > Add language
- Idioma da interface: segue o navegador, 41 idiomas, inclusive português do Brasil
- Idiomas nas respostas generativas: cerca de 46
- Baixar arquivo de localização: JSON ou ResX por idioma
- Enviar arquivo traduzido: Upload na lista de idiomas
- Textos novos sem tradução: aparecem no idioma principal
- Tradução automática de mensagens geradas: na orquestração generativa
- Detecção pelo navegador: escolhe um idioma configurado ou volta ao principal
- Trocar idioma durante a conversa: atribui valor a `User.Language`
- Troca dinâmica por mensagem: tópico em cada mensagem com prompt que detecta o idioma
- Limpar idioma gravado: comando `/debug clearstate`
- Localizar texto dinâmico de cartão: troca `SetVariable` por `SetTextVariable` no editor de código
- Testar outro idioma: menu do painel de teste; edição de tópico bloqueada até voltar ao principal
- Erro de sinônimo repetido: publicação falha com `SynonymsNotUnique`

## Fuso horário e datas
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/manage-date-and-time
- Definir fuso do usuário: variável `Conversation.LocalTimeZone` com identificador Noda Time
- Ler diferença para UTC: variável `Conversation.LocalTimeZoneOffset`, só leitura
- Ordem de detecção do fuso: variável, depois canal, depois UTC
- Mostrar data local: `DateAdd` com a diferença guardada em variável, pois datas são gravadas em UTC

## Cotas e limites
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/requirements-quotas
- Mensagens por agente: 8.000 por minuto {rede: capacidade do serviço}
- Mensagens generativas: de 50/min e 1.000/h a 100/min e 2.000/h conforme o plano; teste 10/min e 200/h {rede: capacidade do serviço}
- Tempo de transmissão da resposta do modelo: 5 minutos
- Tópicos por agente: 1.000 (250 no aplicativo do Teams)
- Frases de gatilho por tópico: 200
- Habilidades por agente: 100
- Fontes de conhecimento: 500
- Arquivos de conhecimento: 500, com 512 MB cada
- Carga de conector: 5 MB, ou 450 KB na nuvem governamental {rede: conector}
- Agentes por equipe do Teams: 50 {rede: Teams}
- Sessões no plano do Teams: 10 por usuário a cada 24 h {rede: Teams}
- Dados de canal para o Omnichannel: 28 KB {rede: atendimento externo}

## Avaliação de agentes: conjuntos de teste
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/analytics-agent-evaluation-intro
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/analytics-agent-evaluation-create
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/analytics-agent-evaluation-multi-turn
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/analytics-agent-evaluation-edit
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/analytics-agent-evaluation-edit-cases
- Criar avaliação de respostas únicas: Evaluation > New evaluation > Single responses; até 100 casos
- Criar avaliação de conversas: até 20 casos, com até 12 mensagens (6 pares) cada
- Conjunto rápido: 10 perguntas ou conversas geradas da descrição, instruções e capacidades
- Conjunto completo: gerado de conhecimento ou tópicos, com quantidade escolhida por controle deslizante
- Tamanho das conversas geradas: curtas ou longas
- Arquivos para geração: texto, Word, Excel e PDF até 5 MB; arquivo individual do SharePoint também é aceito
- Aproveitar o chat de teste: usa as perguntas da última conversa
- Importar casos: CSV ou TXT com Question e Expected response; até 100 perguntas de 1.000 caracteres
- Baixar modelo de importação: CSV pronto
- Criar casos manualmente: escreve pergunta e resposta esperada
- Criar por tema: usa perguntas reais agrupadas na análise
- Idioma da avaliação: escolhido em agente com vários idiomas
- Renomear conjunto: campo Name
- Editar caso único: pergunta, resposta esperada, palavras-chave ou ferramentas esperadas
- Editar conversa: altera mensagens do usuário e respostas de referência, e acrescenta perguntas
- Edição em massa: caixas de seleção em vários casos
- Adicionar casos a conjunto existente: gerados ou manuais
- Perfil e conexões do teste: usa a conta conectada, com reconexão ou execução sem perfil {rede: contas e conexões}
- Salvar sem rodar: botão Save
- Excluir conjunto ou resultado: menu do cartão ou do painel
- Requisito de autenticação: só agentes sem autenticação ou com conta Microsoft

## Avaliação de agentes: métodos
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/analytics-agent-evaluation-overview
- Adicionar vários métodos ao mesmo conjunto: Add test method, com nota mínima quando se aplica
- Qualidade da resposta: nota de 0 a 100% por relevância, fundamentação, completude e tentativa de responder; método inicial de todo conjunto
- Segurança do conteúdo: ódio, sexual, violência ou autolesão, com limite de gravidade de 0 a 7
- Correspondência de significado: compara intenção com a resposta esperada; nota mínima padrão 50
- Uso de ferramenta: confere se ferramentas ou tópicos esperados foram usados
- Correspondência de palavras-chave: exige qualquer uma ou todas
- Correspondência de texto: semelhança de cosseno de 0 a 1 com nota mínima
- Correspondência exata: compara caractere por caractere
- Método personalizado: nome, instruções e pelo menos dois rótulos com aprovação ou falha
- Sugestão de método por IA: três propostas, com navegação e Keep it
- Resultado inválido: aparece quando falta o valor esperado do método

## Avaliação de agentes: execução e resultados
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/analytics-agent-evaluation-results
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/analytics-agent-evaluation-rest-api
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/analytics-agent-evaluation-automate-tools
- Rodar avaliação: Evaluate, uma por vez
- Rodar de novo: a partir de Recent results
- Progresso em tempo real: casos aparecem conforme terminam
- Parar execução: disponível durante a rodada
- Resultado do caso: Pass, Fail, Invalid ou Error
- Taxa de aprovação: por rodada na lista de resultados
- Filtrar casos: todos, aprovados ou reprovados
- Detalhe do caso: esperado, obtido, motivo, conhecimento, tópicos e ferramentas usados
- Mapa de atividades do caso: Show activity map
- Tempo de resposta: segundos por interação, sem afetar a nota
- Comparar rodadas: Compare with mostra casos que melhoraram ou pioraram
- Exportar resultados: CSV com pergunta, esperado, método, nota, resposta e análise
- Retenção de resultados: 89 dias
- Avaliar o avaliador: polegar com comentário {rede: envio à Microsoft}
- Aviso no painel Review: sem avaliação ou modelo trocado desde a última; não impede publicar
- Compartilhar só as avaliações: papel Agent viewer {rede: multiusuário}
- Avaliar por API REST: listar conjuntos, iniciar rodada e obter resultados {rede: API do serviço}
- Avaliar por conector: ações para iniciar e consultar em fluxos, inclusive agendados

## Análises: visão geral
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/analytics-overview
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/analytics-improve-agent-effectiveness
- Página Monitor: dados de até 360 dias; detalhes de sessão de 28 dias; horários em UTC
- Escolher período: lista no topo da página
- Resumo por IA: destaques do período com View More
- Resumo de comentários dos clientes: agrupa opiniões por importância (prévia)
- Usuários ativos diários: média e variação do período; exige autenticação {rede: multiusuário}
- Usuários ativos mensais: por mês do calendário; exige autenticação {rede: multiusuário}
- Visão conversacional: métricas de sessões com usuário
- Visão autônoma: métricas de execuções por gatilho
- Visão híbrida: mostra as duas lado a lado quando existem ambas
- Compartilhar só análises: papel Analytics Viewer, apenas para pessoas {rede: multiusuário}
- Análise do tópico: resultados, uso total, satisfação e tendência em More > Monitor; só no ambiente padrão
- Frequência de atualização: gerais em até 2 h, IA diária, temas semanal e custo em algumas horas
- Tempo de encerramento: 30 min sem atividade; telefone encerra 3 min após fim da conversa
- Teste fora da conta: conversas do painel de teste não entram

## Análises: eficácia da conversa
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/analytics-improve-agent-effectiveness
- Resultado das conversas: resolvida, escalada, abandonada e sem engajamento, em gráfico por dia
- Baixar resultados em CSV: respeita séries escondidas no gráfico
- Painel de detalhes dos resultados: pizza, motivos e tópicos que mais levaram a cada resultado
- Resolvida confirmada: usuário confirma sucesso em End of Conversation
- Resolvida implícita: concluída pela lógica do agente, sem confirmação
- Escalada prevista: regra criada pelo autor
- Escalada não prevista: limite de falhas atingido
- Escalada a pedido: solicitação do usuário
- Abandonada: sessão engajada expira após 30 min sem resolver nem escalar
- Resultado definido por ferramenta: parâmetro `conversationOutcome` no código
- Reações: contagem de polegar para cima e para baixo, com tendência
- Ligar ou desligar coleta de reações: Settings > User feedback, com aviso editável ao usuário
- Nota de satisfação: média de 1 a 5; 1 e 2 insatisfeito, 3 neutro, 4 e 5 satisfeito
- Satisfação por sessão: barra empilhada por categoria e tendência
- Sentimento: percentual de sessões negativas em amostra; ligado em Settings > Advanced (prévia)
- Agentes filhos e conectados: volume, sucesso, estado e tipo; cinco primeiros e See all
- Taxa de resposta gerada: perguntas respondidas e não respondidas, com variação
- Qualidade das respostas: boa ou ruim em amostra, com motivo
- Uso de ferramentas: cinco mais usadas, tendência e taxa de sucesso; filtra principal ou filhos

## Análises: agentes autônomos e fontes
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/analytics-improve-agent-health
- Resultado das execuções: gráfico por sessão, com exportação CSV
- Duração das execuções: média de sucesso e falha e evolução
- Uso de gatilhos: frequência, eventos mais comuns e eventos com mais falhas
- Uso de fontes de conhecimento: cinco principais, tipo, perguntas, qualidade e reações
- Tendência e erros das fontes: percentual por tipo, para agente principal ou filhos

## Análises: temas
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/analytics-themes
- Temas sugeridos: até 10 grupos, refeitos por semana; exige 50 perguntas de 50 sessões em 7 dias (prévia)
- Classificação diária: novas perguntas entram em um ou mais temas ou em Unclassified
- Lista de temas: perguntas, respondidas, qualidade e reações; cinco primeiros e See all
- Detalhar tema: até 100 perguntas dos últimos 30 dias com métricas do tema
- Métricas de fontes no tema: qualidade e reações por fonte
- Avaliar tema: cria conjunto de teste com até 100 perguntas
- Baixar perguntas do tema: CSV

## Análises: perguntas, sessões e comentários
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/analytics-questions-sessions
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/analytics-drill-down-lists
- Lista de perguntas: respondida, qualidade, reação, data e fonte
- Detalhe da pergunta: horário, texto, resposta, comentário, qualidade e motivo
- Lista de sessões: início, duração, mensagens, resultado, motivo, canal, satisfação e sentimento; até 10.000 por dia em 28 dias
- Abrir transcrição: a partir de pergunta, reação, comentário ou sessão
- Lista de comentários: só reações com texto
- Lista de reações: aberta pela fatia do gráfico
- Filtros combinados: período, estado, qualidade, reação, comentário, resultado, motivo, canal, satisfação e fonte
- Limpar filtros: mantém o período
- Avaliar itens listados: cria conjunto de teste com a lista filtrada
- Baixar lista: perguntas ou reações em CSV

## Análises: métricas personalizadas
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/analytics-custom-metrics
- Criar métrica em linguagem natural: até 3 por agente conversacional (prévia)
- Tipos de métrica: binária, várias classes (até 10 categorias) ou nota numérica com média
- Exemplos prontos: acompanhamento necessário, tipo de resultado e qualidade do lead
- Prévia da métrica: resultado, gráfico e sessões de amostra com justificativa
- Ver prompt de cálculo: só leitura
- Cálculo: 7 dias anteriores ao salvar e depois diário
- Editar métrica: apaga o histórico e recalcula
- Excluir métrica: com confirmação

## Análises: consumo e economia
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/analytics-consumption
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/analytics-cost-savings
- Créditos consumidos: total no período e tendência {rede: cobrança do serviço}
- Distribuição de custo: créditos por tipo de atividade {rede: cobrança do serviço}
- Limite mensal de créditos: usado e restante {rede: cobrança do serviço}
- Sessões cobradas: só licenças antigas {rede: cobrança do serviço}
- Economia por execução: tempo ou dinheiro estimado frente a outro método
- Economia por ferramenta: tempo ou custo por ferramenta, com variação
- Moeda da economia: escolhida na calculadora
- Adicionar, editar ou remover painel de economia: menu da visão geral

## Transcrições
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/analytics-transcripts-studio
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/analytics-transcripts-powerapps
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/admin-transcript-controls
- Baixar sessões: CSV por dia, até 50.000 sessões por linha, últimos 28 dias
- Colunas do CSV: ID, início, resultado, motivo, resolução implícita, turnos, conversa, primeira mensagem, tópico, canal, satisfação e comentários
- Limite do texto baixado: 512 caracteres por resposta do agente
- Exportar tabela completa de transcrições: JSON das atividades via ConversationTranscript {rede: Dataverse}
- Registro por inatividade: grava após 30 min; divide registros acima de 1 MB
- Transcrição detalhada: inclui nó, tipo, início, fim e tópico; Settings > Advanced > Enhance Transcripts
- Retenção no Dataverse: 30 dias por padrão, alterável por tarefa de exclusão {rede: Dataverse}
- Controlar gravação e acesso a transcrições: definido pelo administrador {rede: administração do ambiente}

## Telemetria externa
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/telemetry-overview
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/advanced-bot-framework-composer-capture-telemetry
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/advanced-environment-level-agent-telemetry
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/analytics-viva-insights
- Application Insights por agente: cadeia de conexão em Settings > Advanced {rede: Azure}
- Opções do registro: mensagens, detalhes da conversa, propriedades sensíveis e execução de nós {rede: Azure}
- Painel pronto de monitoramento: conversas, latência, exceções, ferramentas e tópicos, editável (prévia) {rede: Azure}
- Telemetria por ambiente: rastros OpenTelemetry de agente, ferramenta e mensagem (prévia) {rede: Azure}
- Análise no Viva Insights: relatórios de uso dos agentes na organização {rede: Microsoft 365}

## Publicação
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/publication-fundamentals-publish-channels
- Publicar agente: botão Publish com confirmação; vale para todos os canais ligados
- Publicar de novo: mudanças só chegam ao usuário após nova publicação e em nova sessão
- Atualizar conversa em andamento: usuário escreve "start over" em canais contínuos
- Erros de publicação: página mostra estado, código e mensagem
- Página Channels: lista canais, com motivo quando um está bloqueado {rede: política e canais}
- Diferenças por canal: cartão, opções múltiplas (6 no Teams, 13 no Facebook), Markdown e boas-vindas variam

## Canal web e aplicativos
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/publication-connect-bot-to-web-channels
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/publication-connect-bot-to-custom-application
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/publication-communicate-with-agent-from-native-app
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/customize-default-canvas
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/configure-bot-greeting
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/publication-add-bot-to-power-pages
- Site de demonstração: página pronta para testes com link para copiar {rede: página hospedada}
- Mensagem de boas-vindas da demonstração: texto editável
- Sugestões de conversa da demonstração: lista de frases de gatilho
- Incorporar em site próprio: código HTML com endereço de token {rede: site público}
- Copiar Token Endpoint: na configuração do canal {rede: serviço de mensagens}
- Aplicativo próprio por Direct Line: inicia conversa, envia e recebe atividades e renova token {rede: serviço de mensagens}
- Código web para aplicativo: copiado do cartão Mobile app {rede: serviço de mensagens}
- SDK para Android, iOS e Windows: texto e cartões, só sem autenticação {rede: serviço de mensagens}
- Publicar no Power Pages: pelo estúdio de design do site {rede: Power Pages}
- Aparência do chat web: ícones, cor de fundo e nome por JavaScript e CSS
- Tela de chat própria: baseada no Bot Framework Web Chat, inclusive localização e envio de arquivo
- Saudação automática: página dispara o tópico Greeting ao abrir
- Desviar saudação: Greeting redireciona para outro tópico
- Janela de conexão no chat: trata `Action.OpenUrlDialog` com origem confiável {rede: contas externas}

## Canais Teams e Microsoft Copilot
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/publication-add-bot-to-microsoft-teams
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/publication-agent-display-name-suffix
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/publication-terms-of-use-teams
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/advanced-proactive-message
- Adicionar canal Teams e Copilot: com opção de incluir ou não o Microsoft Copilot {rede: Microsoft 365}
- Aparência no Teams: ícone, cor, descrições curta e longa {rede: Teams}
- Dados do desenvolvedor: nome, site, privacidade e termos de uso {rede: Teams}
- Instalar para si: botão See agent in Teams {rede: Teams}
- Copiar link de instalação: em Availability options {rede: Teams}
- Mostrar a colegas e usuários compartilhados: na loja de agentes {rede: Microsoft 365}
- Enviar ao catálogo da organização: aprovação do administrador com estado atualizável {rede: administração do locatário}
- Permitir em equipes: usuários adicionam a uma equipe e mencionam com @ {rede: Teams}
- Permitir em grupos e reuniões: opção separada {rede: Teams}
- Saudação privada a membros: só bots clássicos {rede: Teams}
- Baixar manifesto: pacote .zip para instalação manual {rede: Teams}
- Desconectar canal: Remove channel; pode ser religado {rede: Teams}
- Sufixo no nome exibido: identifica o agente no canal {rede: Microsoft 365}
- Mensagem proativa: agente envia mensagem sem o usuário iniciar, por fluxo {rede: Teams}

## Outros canais
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/publication-add-bot-to-facebook
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/publication-add-bot-to-sharepoint
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/publication-add-bot-to-whatsapp
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/publication-connect-bot-to-azure-bot-service-channels
- Facebook Messenger: ID e segredo do aplicativo, uma ou mais páginas com token e retorno verificado {rede: Facebook}
- SharePoint: implantar em um site, abrir e remover {rede: SharePoint}
- WhatsApp: número via Azure Communication Services com QR code; sem novas conexões por esse meio após 23/10/2026 {rede: WhatsApp}
- Cartões no WhatsApp: até 3 botões, lista de até 10 opções ou abrir link {rede: WhatsApp}
- Autenticar pelo telefone no WhatsApp: consulta o número em uma API própria {rede: WhatsApp}
- Canais do Azure Bot Service: Slack, Telegram, Twilio, Line, Kik, GroupMe, Cortana, Direct Line Speech e e-mail por bot intermediário {rede: Azure}

## Transferência para atendente
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/advanced-hand-off
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/customer-copilot-overview
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/configure-generic-handoff
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/configuration-hand-off-omnichannel
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/customer-copilot-genesys-handoff
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/customer-copilot-liveperson-handoff
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/customer-copilot-salesforce-handoff
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/customer-copilot-servicenow
- Nó Transfer conversation: transfere e aceita mensagem privada ao atendente {rede: central de atendimento}
- Transferência implícita: pedido do usuário aciona o tópico Escalate
- Transferência explícita: nó colocado em qualquer tópico
- Escalar sem central: tópico mostra link, telefone ou instruções
- Contexto enviado: tópicos, últimas frases, ID, idioma, mensagem ao atendente e variáveis (`va_*`) {rede: central de atendimento}
- Dynamics 365 Customer Service: conectar, atualizar, desativar ou desconectar {rede: Dynamics 365}
- Encerrar por inatividade: tópico com duração por lista ou fórmula em segundos e nó End conversation
- Genesys: transferência com contexto {rede: Genesys}
- LivePerson: transferência com contexto {rede: LivePerson}
- Salesforce: transferência com contexto {rede: Salesforce}
- ServiceNow: transferência com contexto {rede: ServiceNow}
- Central genérica: adaptador próprio lê o evento `handoff.initiate` {rede: central de atendimento}

## Voz básica (URA)
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/voice-overview
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/voice-basic-overview
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/voice-configuration
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/voice-generative-answers
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/voice-test
- Ligar voz: Settings > Voice > Enable voice, tipo Basic ou Real-time
- Voz como modo padrão de criação: chave que define Speech & DTMF nos nós
- Tópicos de voz do sistema: silêncio detectado, fala não reconhecida e tecla desconhecida
- Melhorar reconhecimento com dados do agente: usa frases de gatilho; ligado por padrão
- Aviso de voz gerada por IA: saudação configurável
- Permitir interrupção: por nó de mensagem ou pergunta, por fala ou tecla
- Tempo entre teclas: limite entre dígitos
- Tempo para tecla final: limite de espera da tecla de término
- Tempo de silêncio: por agente, com exceção por nó ou desligado
- Novas perguntas em silêncio: nenhuma, uma ou duas, com mensagem própria
- Ação após silêncio: desligar, escalar, definir valor, esvaziar ou ir a um tópico
- Fim da fala: tempo de pausa que encerra a fala
- Tempo de reconhecimento de fala: padrão de 12.000 ms
- Sensibilidade da fala: equilibra voz e ruído
- Mensagem de espera: texto ou áudio, com atraso e tempo mínimo
- Marcação SSML: áudio, pausa, ênfase, prosódia e idioma, por menu
- Encerrar ligação: nó End conversation
- Detectar secretária eletrônica: tópico de sistema que deixa recado {rede: telefonia}
- Transferir para número externo: PSTN ou roteamento direto, com cabeçalho UUI de até 256 caracteres {rede: telefonia}
- Variáveis de voz: número de origem e destino, tipo de entrada, tecla, confiança e texto reconhecido
- Só teclado: variável `System.Conversation.OnlyAllowDTMF`
- Respostas generativas por voz: avisos de IA, espera, desculpa e leitura das referências
- Testar voz por texto: Chat mode > Speech & DTMF
- Simular teclas no teste: comando `/DTMFkey 123`
- Simular dados da ligação: comando `/debug set` com nome e valor

## Teclas, espera e chamadas
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/voice-dtmf
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/voice-hold-resume
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/voice-sip-x-header
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/voice-post-call-actions
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/voice-random-message-selection
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/voice-consent-based-record
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/voice-teams-phone-agent
- Comando global por tecla: gatilho DTMF global command received
- Teclas em opções: manual em múltipla escolha; automática em lista e booleano
- Vários dígitos: mínimo, máximo e tecla final opcional
- Ler opções ao usuário: configuração em Entity recognition
- Memória de teclas: guarda teclas antecipadas para próximas perguntas
- Colocar em espera: automática ou quando o usuário pede, por agente ou por pergunta
- Palavras de pausa e retomada: listas editáveis
- Mensagens e música de espera: mensagem inicial, música por endereço, repetição, tempo e resposta ao retomar
- Receber cabeçalhos SIP: até 5, nome de 64 e valor de 256 caracteres, lidos com Parse value {rede: telefonia}
- Enviar cabeçalhos SIP: até 5 em transferência externa {rede: telefonia}
- Ações após a chamada: gatilho de atividade End of conversation
- Motivo do fim: `CUSTOMER_HANGUP`, `BLIND_TRANSFER` ou `CCAAS_TRANSFER`
- Variação aleatória da repetição: sorteia ou toca em ordem as mensagens de nova pergunta
- Consentimento para gravar: tópico User Consent e chave na fila {rede: telefonia}
- Agente no Teams Phone: atende ligações do Teams {rede: telefonia}

## Pronúncia e dados sensíveis
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/voice-custom-pronunciation
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/voice-custom-lexicon
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/voice-sensitive-data
- Pronúncia personalizada: termo por idioma com IPA ou Sounds like; até 2.500 por idioma (prévia)
- Ouvir pronúncia: botão de reprodução ao lado do termo
- Treinar pronúncias: Train, exigido antes de publicar
- Importar pronúncias: CSV até 3 MB, acrescentando ou substituindo
- Léxico próprio: arquivo citado por SSML com endereço
- Variável sensível: chave Sensitive data remove o valor de transcrições e registros
- Herança de sensibilidade: variável que recebe valor sensível também fica protegida
- Entradas e saídas sensíveis do tópico: chave por parâmetro
- Registrar dado sensível na telemetria: opção desligada por padrão {rede: Azure}

## Voz em tempo real
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/voice-realtime-voice-agents
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/voice-realtime-configure
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/voice-realtime-customize
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/voice-realtime-test
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/voice-realtime-publish
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/voice-realtime-monitor-application-insights
- Escolher tipo em tempo real: decisão definitiva para o agente
- Modelo de voz: GPT-Realtime, GPT-Realtime-Mini ou GPT-5-Chat (prévia)
- Voz do agente: dez vozes no modelo em tempo real; catálogo maior no GPT-5-Chat
- Vozes por idioma secundário: só GPT-5-Chat
- Velocidade da fala: lenta, normal ou rápida, só GPT-5-Chat
- Tom da voz: baixo, médio ou alto, só GPT-5-Chat
- Fim de fala por silêncio: limiar 0,6, margem inicial 300 ms e silêncio 750 ms por padrão
- Fim de fala por sentido: rapidez baixa, média ou alta
- Teclado, silêncio e espera: configurações globais; silêncio desligado por padrão, com 7.000 ms
- Variáveis de contexto: canal, números, conversa, cabeçalhos, data e hora UTC
- Testar por microfone: silenciar, abrir teclado e esconder transcrição
- Trocar modo do teste: texto ou voz, com opção de baixar instantâneo
- Publicar em voz e mensagens: mesmo agente nos dois tipos de canal {rede: Dynamics 365}
- Monitorar chamadas: ciclo da ligação, latência, tokens e ferramentas {rede: Azure}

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
- Sem autenticação: qualquer pessoa com o link conversa
- Autenticar com Microsoft: padrão, usa Entra ID em Teams, SharePoint, Power Apps e Copilot {rede: provedor de identidade}
- Autenticar manualmente: Entra ID com credencial federada, certificado ou segredo, ou OAuth 2.0 genérico {rede: provedor de identidade}
- Exigir entrada: chave que cria o tópico de sistema de login {rede: provedor de identidade}
- Login dentro de tópico: nó Authenticate com caminhos de sucesso e falha {rede: provedor de identidade}
- Variáveis do usuário: nome, e-mail, ID, situação de login, token e motivo {rede: provedor de identidade}
- Testar variáveis de login: `/debug set bot.UserDisplayName "valor"`
- Credencial por ferramenta: autor ou usuário {rede: contas externas}
- Impedir credencial do autor: controle do administrador {rede: administração do ambiente}
- Login único em site próprio: troca de token do Entra ID ou OAuth {rede: provedor de identidade}
- Login único no Teams: registro do aplicativo e escopo {rede: Teams}
- Conector em nome do usuário: autenticação OBO {rede: provedor de identidade}

## Segurança do agente
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/configure-web-security
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/multi-tenant-overview
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/security-and-governance
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/security-agent-runtime-view
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/security-scan
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/external-security-provider
- Exigir acesso seguro ao canal web: cliente apresenta segredo ou token {rede: canal web}
- Dois segredos trocáveis: copiar e gerar novamente {rede: canal web}
- Modo de vários locatários: agente usado por outras organizações (prévia) {rede: multiusuário}
- Verificação automática antes de publicar: alerta sobre falta de login, credencial do autor ou compartilhamento amplo
- Estado de proteção do agente: resumo na lista de agentes {rede: serviço de segurança}
- Painel de segurança: ameaças, autenticação, políticas e moderação em 7, 14 ou 30 dias {rede: serviço de segurança}
- Proteção externa contra ameaças: provedor avalia cada chamada de ferramenta (prévia) {rede: serviço externo}
- Auditoria no Purview e Sentinel: ações de criação e uso {rede: Microsoft 365}

## Coleções de componentes
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/authoring-export-import-copilot-components
- Criar coleção: pelas configurações do agente ou pela página Component collections
- Componentes aceitos: tópicos, conhecimento, ferramentas, agentes filhos, MCP, conectores, fluxos e entidades
- Dependências automáticas: incluídas na seleção
- Conectar agentes à coleção: vários podem usar os mesmos componentes
- Adicionar componentes de um agente: com busca e categorias
- Agente principal: restringe a coleção e permite excluir dependências
- Compartilhar coleção: leitor ou editor {rede: multiusuário}
- Exportar coleção: pacote .zip gerenciado
- Importar coleção: pelas configurações do agente

## Soluções, exportação e importação
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/authoring-solutions-overview
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/authoring-solutions-import-export
- Explorador de soluções: menu lateral ou opção View solution do agente
- Criar solução: nome, editor e versão
- Solução preferida: destino padrão de novos agentes
- Adicionar agente e objetos exigidos: Add existing e Add required objects
- Exportar solução: versão automática ou digitada, tipo gerenciado ou não gerenciado, em .zip
- Importar solução: com registro de erro para baixar
- Itens não exportados: comentários, ícone e detalhes de canal; autenticação precisa ser refeita
- Restrição de nome: tópico com ponto no nome impede exportar
- Variáveis de ambiente na solução: incluídas à parte
- Atualizar solução: por versão nova
- Remover camada não gerenciada: volta ao conteúdo do pacote
- Agente gerenciado só leitura: aparece com cadeado
- Pipelines entre ambientes: implantação automatizada {rede: vários ambientes hospedados}
- Exportar entre equipes do Teams: pelo aplicativo Power Apps {rede: Teams}

## Compartilhamento e colaboração
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/admin-share-bots
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/configure-sharing-agents-embedded-maker-credentials
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/admin-sharing-controls-limits
- Compartilhar para conversa com pessoas: usuários individuais {rede: multiusuário}
- Compartilhar com grupo de segurança: grupos Microsoft 365 só com segurança habilitada {rede: diretório corporativo}
- Compartilhar com toda a organização: papel User, ou None para retirar {rede: diretório corporativo}
- Pré-requisito do compartilhamento: autenticação Entra ID com login exigido {rede: identidade}
- Compartilhar para edição conjunta: papel Editor só para pessoas, não para grupos {rede: multiusuário}
- Aviso por e-mail ao compartilhar: opcional no menu do painel {rede: e-mail}
- Papel Analytics viewer: vê só a página de análises; sem editar, testar ou publicar {rede: multiusuário}
- Papel Agent viewer: vê e executa conjuntos de avaliação; renomeia, cancela e exclui avaliações {rede: multiusuário}
- Conflito de edição simultânea: descartar mudanças e recarregar ou salvar uma cópia do tópico {rede: multiusuário}
- Parar de compartilhar: remover pessoa, grupo ou organização {rede: multiusuário}
- Conceder papéis do ambiente ao compartilhar: Environment Maker e Bot Transcript Viewer {rede: Dataverse}
- Compartilhar fluxo usado pelo agente: adicionar editor na página do fluxo {rede: multiusuário}
- Regra de credenciais do criador embutidas: All sharing allowed (só avisa) ou Safe sharing enforced (bloqueia), por ambiente {rede: administração}
- Bloqueio de publicação insegura: publicar pode ser barrado se uma conexão não puder ser compartilhada {rede: administração}
- Limites de compartilhamento: permitir ou não Editor e Viewer, só pessoas, número máximo de leitores; até 1 h para valer {rede: administração}

## Extensão do VS Code
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/visual-studio-code-extension-overview
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/visual-studio-code-extension-install-configure
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/visual-studio-code-extension-clone-agent
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/visual-studio-code-extension-edit-agent-components
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/visual-studio-code-extension-synchronization
- Requisitos: VS Code 1.80 ou posterior, Windows x64 (10 1809+) ou macOS
- Instalar a extensão: pela aba de extensões ou pelo Marketplace {rede: loja de extensões}
- Entrar com conta Microsoft: lista ambientes e agentes acessíveis {rede: login}
- Clonar agente para pasta local: pelo painel Agents, paleta de comandos ou URL copiada {rede: baixa da nuvem}
- Editar o agente em YAML: destaque de sintaxe
- Autocompletar: Ctrl+Espaço conforme o nível do nó
- Buscar em todo o agente: Ctrl+F
- Painel de problemas: Ctrl+Shift+M; erros e avisos com salto ao local
- Editar componentes em arquivos: conhecimento, ferramentas, tópicos, gatilhos e habilidades
- Convenção de nomes de arquivo: kebab-case com sufixo .topic.yaml, .tool.yaml, .trigger.yaml
- Preview: mostra mudanças remotas sem aplicar {rede: sincronização}
- Get: baixa e aplica mudanças remotas nos arquivos {rede: sincronização}
- Apply: envia as mudanças locais e altera o agente na hora {rede: sincronização}
- Resolver conflitos: quando o mesmo componente mudou dos dois lados
- Reattach Agent: religa a pasta a outro agente ou ambiente {rede: sincronização}
- Controle de versão com Git: histórico e revisão por pull request

## Conversão de bot clássico
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/unified-authoring-conversion
- Copiar e converter bot clássico: Overview > Copy this chatbot > Copy and convert this bot
- Renomear o agente resultante: nome padrão editável antes de criar
- O que é copiado: tópicos do canvas, entidades, sinônimos e ligações com fluxos
- O que precisa ser refeito: autenticação, canais, segurança e habilidades
- Restrição de idioma: a cópia fica no idioma do bot de origem

## Habilidades do Azure Bot Service
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/configuration-add-skills
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/advanced-use-skills
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/advanced-use-pva-as-a-skill
- Registrar habilidade: Settings > Skills > Add a skill, informando a URL do manifesto {rede: serviço externo}
- Validação do manifesto: exige HTTPS, JSON válido e até 500 KB, com mensagens de erro específicas {rede: serviço externo}
- Limites: 100 habilidades por agente, 100 ações por habilidade, 25 entradas e 25 saídas por ação
- Chamar habilidade em tópico: Add node > Add a tool, ligando entradas e saídas a variáveis {rede: serviço externo}
- Usar bot clássico como habilidade: baixar manifesto de teste ou publicado {rede: Azure Bot Service}
- Lista de chamadores permitidos: Security > Allowlist com ID do aplicativo e nome opcional {rede: Azure Bot Service}

## Compreensão de linguagem (NLU, NLU+ e CLU)
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/nlu-overview
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/nlu-plus-configure
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/nlu-plus-confidence-threshold
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/advanced-clu-integration
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/advanced-clu-get-started
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/advanced-clu-entity-registration
- Escolher o motor na orquestração clássica: NLU padrão, NLU+ ou Azure CLU
- NLU padrão: modelo pronto, acionado por frases de gatilho
- NLU+: modelo treinado com os dados do agente; exige licença Dynamics 365 Contact Center {rede: licença e serviço}
- Anotar entidade em frase de gatilho: {Topic.Variavel/item} ou {Global.Variavel/item}
- Anotar amostras na entidade: {valor} ou {ENTIDADE/valor}; uma entidade por amostra
- Treinar o modelo NLU+: quantas vezes quiser, um treino por vez; vale o último concluído
- Limiar de confiança do agente: de 0 a 1, padrão 0,3, para troca de tópico
- Limiar por tópico: em Trigger > Advanced; prevalece sobre o do agente
- Variáveis da intenção reconhecida: System.Recognizer.LastIntent.Name e .ConfidenceScore
- Ligar o CLU: escolher conexão, nome do projeto e implantação {rede: Azure AI Language}
- Cópia antes de trocar para CLU: baixa ZIP e depois apaga as frases de gatilho existentes
- Mapear intenção a tópico: campo Intent name no gatilho
- Registrar entidade externa: nome, descrição e tipo inferido de JSON de exemplo
- Mapear em lote: assistente lê o arquivo do modelo, liga tópicos, cria os que faltam e registra entidades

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
- Inventário de agentes: nome, motor, dono, criação, ambiente e última publicação de todos os agentes {rede: administração}
- Identidade do agente: Entra Agent ID criado automaticamente; registros de aplicativo nos antigos {rede: Entra ID}
- Quarentena: consultar, colocar e retirar por API; quem cria ainda vê e testa o agente {rede: administração}
- Excluir agente por API: remoção definitiva junto com a identidade {rede: administração}
- Trocar dono de agente órfão: por API, com novo dono do mesmo locatário {rede: administração}
- Chave de criptografia do cliente: definição, versões publicadas, telemetria e conversas {rede: nuvem}
- Rede virtual: acesso privado a cofre de chaves, telemetria e conectores {rede: Azure}
- Firewall de IP: restringe quem cria e quem usa, com modo só auditoria {rede: nuvem}
- Política de dados: conectores em Business, Non-business ou Blocked, aplicada em tempo real {rede: administração}
- Exigir login por política: impede publicar agente sem autenticação {rede: administração}
- Bloquear conectores como ferramentas: também barra servidores MCP que dependem deles {rede: administração}
- Bloquear requisições HTTP: por conector ou filtro de endereços {rede: administração}
- Bloquear habilidades, canais e gatilhos de evento: por política {rede: administração}
- Movimentação de dados entre regiões: administrador libera IA generativa fora da região {rede: nuvem}
- Criar ambiente: nome, região, recursos antecipados, tipo, finalidade, Dataverse e pagamento por uso {rede: Power Platform}
- Bloquear autocadastro e compra individual: por PowerShell {rede: locatário}
- Bloqueio de imagens e links nas respostas: bloquear tudo, só os não confiáveis ou permitir tudo; link vira texto {rede: política do ambiente}
- Link de política de privacidade: mostrado no início da conversa, texto fixo {rede: política do ambiente}
- Dispensar cartão de consentimento de conector: por agente, via PowerShell {rede: administração}
- Controles de transcrição: permitir que criadores vejam e permitir gravação {rede: administração do ambiente}
- Pedidos de dados pessoais: descobrir, exportar e excluir {rede: administração}
- Controle de fontes de conhecimento: impedir envio local, SharePoint/OneDrive ou sites públicos, em separado ou juntos {rede: administração}

## Licenças, créditos e estimativa
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/requirements-licensing
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/requirements-messages-management
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/agent-usage-estimator
- Licença do locatário e licença por criador: usuários finais não precisam {rede: licenciamento}
- Tarifa de resposta clássica: 1 crédito {rede: cobrança}
- Tarifa de resposta generativa: 2 créditos {rede: cobrança}
- Tarifa de ação do agente: 5 créditos {rede: cobrança}
- Tarifa de busca no grafo do locatário: 10 créditos {rede: cobrança}
- Tarifa de fluxo de agente: 13 créditos por 100 ações {rede: cobrança}
- Tarifa de ferramentas de IA: básica 1 e padrão 15 créditos por 10 respostas; premium 10 créditos por 1.000 tokens {rede: cobrança}
- Tarifa de processamento de conteúdo: 8 créditos por página {rede: cobrança}
- Estimador de uso: soma créditos mensais de vários agentes e detalha por atividade
- Exportar estimativa: relatório em PDF

## Fluxos de agente: criação e designer
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/flows-overview
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/flow-designer
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/agent-node-workflow
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/prompt-node-workflow
- Criar fluxo no designer: um gatilho e pelo menos uma ação
- Tipos de gatilho: manual, agendado, por evento e chamado por agente
- Categorias de ação: IA, humano no processo, ferramentas internas e conectores
- Ferramentas internas: repetição, condição, operações de dados, data e hora, fluxos filhos
- Converter fluxo do Power Automate: troca o plano; sem volta {rede: Power Automate}
- Expandir ou recolher grupos: todos de uma vez
- Zoom e ajuste à tela: ampliar, reduzir e Fit view
- Minimapa: ir a um trecho de fluxo grande
- Buscar operação dentro do fluxo: ícone de busca na barra
- Adicionar ação: "+" entre cartões, com busca
- Excluir ação: menu do cartão, com confirmação
- Editar parâmetros: painel de configuração do cartão
- Histórico de versões: lista por gravação e abre versão no designer
- Verificar erros: em vermelho, com lista geral; impedem publicar
- Publicar fluxo: só sem erros
- Testar fluxo: manual ou automático, com resultado por ação; não consome créditos
- Nó de agente: chama agente publicado ou cria um novo, com mensagem própria da execução
- Pedir ajuda humana em caso de dúvida: opção do nó de agente {rede: e-mail}
- Nó de prompt: uma chamada de IA com instrução, conteúdo dinâmico e escolha de modelo
- Saída do nó de prompt: texto, JSON ou documento Word por modelo

## Fluxos de agente: aprovação, execução e controle
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/flows-advanced-approvals
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/flows-request-for-information
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/agent-flow-savings
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/flow-manage-monitor
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/flow-asynchronous-response
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/agent-flow-express-mode
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/flow-agent
- Aprovação em várias etapas: ação Run a multistage approval {rede: aprovadores}
- Etapa manual: tipo de aprovação, título, responsáveis e entradas {rede: aprovadores}
- Etapa de IA: instruções, entradas com "/", escolha de modelo e teste com justificativa
- Encaminhamento da decisão de IA: próxima etapa definida para aprovado e rejeitado
- Condição entre etapas: regras sobre entradas; sem ela, rejeição encerra
- Pedir informação a pessoas: pausa o fluxo e envia formulário; vale a primeira resposta {rede: Outlook}
- Tipos de campo do pedido: texto, sim/não, e-mail, número e data
- Opções do campo: escolha única ou múltipla, obrigatório ou não, texto de exemplo
- Usar respostas adiante: cada campo vira parâmetro
- Regra de economia de tempo: minutos manuais por execução
- Regra de economia de dinheiro: por hora ou valor fixo; arredonda ao inteiro
- Acompanhar economia: até 1 h de atraso; testes não contam
- Aba Overview do fluxo: editar nome, descrição e conexões, ligar, desligar e excluir
- Aba Activity do fluxo: histórico com situação e duração, abrindo cada execução
- Reenviar ou cancelar execuções: várias por vez
- Aba Analytics do fluxo: execuções, taxa de falha e tendências; até 30 min de atraso
- Resposta assíncrona: chave em Respond to the agent para passar de 2 min
- Resposta imediata: retirar a ação de resposta do fluxo
- Modo expresso: até 2 min, cerca de 100 ações, variável de 1.024 caracteres e 64 KB por mensagem; sem atraso nem webhook
- Requisitos para virar ferramenta: gatilho por agente, resposta síncrona, publicado e até 100 s
- Adicionar fluxo ao agente ou a um só tópico

## Workflows (motor Microsoft Copilot): designer
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/workflows-experience/flows-overview
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/workflows-experience/flow-designer
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/workflows-experience/flow-agent
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/workflows-experience/manage-connections-workflow
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/workflows-experience/flows-request-for-information
- Página Workflows: lista com créditos dos últimos 30 dias e coluna de ligado ou desligado
- Criar workflow: canvas com nó inicial para o gatilho
- Criar cópia: usa o último rascunho salvo; a cópia nasce desligada
- Zoom e ajuste à tela: ampliar, reduzir e Fit view
- Organizar automaticamente: Tidy up
- Disposição vertical: alterna a orientação
- Adicionar etapa: busca por ação ou conector
- Excluir etapa: ícone no canto do cartão
- Entradas do gatilho Power Apps: texto, sim/não, arquivo, e-mail, número ou data; descrição e obrigatoriedade
- Lista de erros: por ação e geral; bloqueiam a publicação
- Testar um nó isolado: aba Test com entradas, saída e reinício
- Simular entradas: valores digitados por campo, com tipo indicado
- Carregar valores de execução anterior: entre as 10 mais recentes
- Testar o workflow inteiro: salva e publica antes de executar
- Formulário de entradas do gatilho manual: controle conforme o tipo, inclusive arquivo e JSON
- Cancelar execução em andamento: botão na barra
- Histórico no painel Activity: situações Running, Waiting, Succeeded, Failed e Canceled, com filtro
- Conta por conexão: conta de cada usuário ou conta compartilhada {rede: contas de serviço}
- Pedir informação a revisor: mesmos cinco tipos de campo {rede: Outlook}
- Usar workflow como ferramenta de agente: publicado, com gatilho por agente e resposta em até 100 s

## Workflows (motor Microsoft Copilot): nós de IA e código
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/workflows-experience/agent-node-workflow
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/workflows-experience/agent-success-criteria
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/workflows-experience/microsoft-365-copilot-node-workflow
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/workflows-experience/classify-node-workflow
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/workflows-experience/extract-node-workflow
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/workflows-experience/code-node-workflow
- Nó de agente embutido: instruções, modelo, ferramentas e conhecimento só daquele workflow
- Nó de agente existente: chama agente publicado com mensagem própria
- Work IQ no nó: usa e-mail, agenda e arquivos do usuário {rede: Microsoft 365}
- Saída do agente: texto, estrutura com campos ou esquema JSON próprio
- Arquivos como saída do agente: DOCX, XLSX, PPTX, PDF ou CSV
- Pedir ajuda humana em caso de dúvida: por e-mail ao dono da conexão {rede: e-mail}
- Critérios de sucesso: lista de resultados esperados, verificada ao fim da execução
- Resultado do critério: passou, falhou ou não mensurável, com motivo
- Taxa de sucesso por agente: últimos 7, 14 ou 28 dias em Monitor
- Nó Copilot: conversa, agente específico (Researcher, Analyst) ou tarefa Cowork nova ou retomada {rede: Microsoft 365}
- Nó Classificar: categorias descritas em linguagem natural, um ramo para cada
- Categoria padrão: ramo Other criado automaticamente
- Exemplos de classificação: entrada de amostra por categoria
- Confiança da classificação: nota 0 a 1 e probabilidade por categoria, só no modelo Decision
- Nó Extrair: valores e tabelas de documentos
- Campos sugeridos por documento de amostra
- Modelos prontos de extração: por tipo de documento
- Campos manuais: nome, tipo, descrição e listas para itens repetidos
- Testar extração: documento enviado, entrada manual ou execução anterior
- Nó Código: Python 3.12 em main(inputs)
- Gerar ou alterar código com IA: descrição em linguagem natural
- Entradas do código: pares nome e valor; literais chegam como texto
- Saída do código: resposta padrão, estrutura ou esquema JSON
- Tempo limite do código: 1 a 300 s, padrão 60
- Ambiente isolado do código: sem rede, instalação de pacotes, terminal nem estado; bibliotecas de dados, gráficos, Office, PDF e OCR inclusas

## Criação por conversa e motores
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/harnesses-overview
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/create-automation-natural-language
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/agents-experience/switch-experiences
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/upgrade-to-microsoft-copilot-from-standard-harness
- Três motores: Microsoft Copilot, Customer Conversation e padrão, com recursos e cobrança próprios
- Descrever a solução na página inicial: gera workflow, agente ou os dois
- Perguntas de esclarecimento: feitas durante a construção
- Cartões dos artefatos gerados: abrir para ver ou ajustar
- Excluir artefato pela conversa: menu do cartão, com confirmação
- Retomar conversas anteriores: página Chat
- Abrir a experiência clássica: vale só para a sessão atual
- Atualizar agente do motor padrão: pedido na conversa; cria cópia e não leva Power Fx nem agentes filhos

## Motor Microsoft Copilot: lista e montagem do agente
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/agents-experience/agents-page
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/agents-experience/overview
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/agents-experience/build-new-agent
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/agents-experience/authoring-instructions
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/agents-experience/settings-overview
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/agents-experience/authoring-agent-status
- Lista de agentes: nome, situação, dono, última mudança, motor e créditos de 30 dias
- Buscar agente por nome
- Ordenar lista: clique no cabeçalho, com inversão
- Excluir agente: definitivo, com confirmação
- Abas do agente: montagem, teste, avaliação e monitoramento
- Dados fixados antes do primeiro salvamento: nome de esquema, solução e idioma principal
- Ícone: catálogo ou PNG de até 100 KB, com cor de fundo e de destaque
- Instruções em linguagem natural: campo na aba Build
- Importar instruções: um arquivo .md em UTF-8 de até 1 MB; substitui o texto atual
- Nível de moderação: Minimum, Low, Medium, High ou Maximum
- Permitir que outros agentes se conectem: chave em AI & behavior
- Autenticação: nenhuma ou conta Microsoft {rede: login}
- Segurança do canal web: dois segredos, copiar e regenerar {rede: Direct Line}
- Avaliação pelo usuário: liga ou desliga polegar em cada resposta
- Mensagem de saudação: editável; vazia volta ao texto padrão
- Prompts sugeridos: adicionar na aba Greeting & prompts
- Painel de revisão de problemas: ícone com contador; separa bloqueios e avisos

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
- Modelo automático: opção Auto escolhe o primeiro recomendado disponível
- Escolher modelo específico: lista no painel de componentes
- Arquivos como conhecimento: PDF, Word, Excel e PowerPoint
- Sites públicos como conhecimento {rede: internet}
- SharePoint e OneDrive como conhecimento {rede: Microsoft 365}
- ServiceNow, Confluence, Jira e Azure DevOps como conhecimento {rede: serviço externo}
- Bing Custom Search como conhecimento {rede: Bing}
- Dataverse e conectores Copilot como conhecimento {rede: nuvem}
- Sugestões de fontes: exibidas no diálogo de conhecimento
- Citações nas respostas: ligadas à fonte usada
- Catálogo de plugins: abas All, Connectors, Workflows e Skills, com busca
- Escolher ações de um conector: só as marcadas ficam disponíveis
- Criar workflow como ferramenta: a partir do diálogo
- Adicionar servidor MCP: existente ou novo {rede: servidor MCP}
- Ligar ou desligar ferramentas de um servidor MCP: chave por item
- Editar ferramenta: nome, descrição e entradas; saídas só leitura
- Remover ferramenta: não apaga o conector ou servidor
- Aplicativos MCP: interface interativa da ferramenta dentro da conversa, em linha ou tela cheia
- Cartão de conexão necessária: configurar, tentar de novo ou negar {rede: conta em serviço}
- Página de conexões do usuário: situação Connected, Not connected, Expired ou Stale {rede: conta em serviço}
- Work IQ: incluído por padrão, com escolha de cargas {rede: Microsoft 365}
- Foundry IQ: uma conexão por agente {rede: Azure}
- Fabric IQ: consulta a modelos de dados {rede: Fabric}
- Uso do computador: chave por agente; navegador hospedado e sites liberados pelo administrador {rede: nuvem}
- Buscar em todos os sites: chave ligada por padrão; impede adicionar site específico {rede: internet}
- Nome e descrição da fonte: obrigatórios em site; descrição gerada e editável
- Listas do SharePoint: consultas analíticas, até 10 listas e 120.000 linhas {rede: SharePoint}
- Tabelas e visões do Azure SQL como conhecimento {rede: banco na nuvem}
- Tabelas do Dataverse: até 15 por fonte {rede: Dataverse}
- Situação da indexação: selo Indexing, Ready ou Partially indexed na fonte
- Editar e remover fonte: remoção imediata, sem confirmação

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
- Habilidade: nome, descrição e instruções em Markdown, acionada pela descrição
- Habilidades internas: leitura de CSV, DOCX, HTML, MD, PDF, PPTX e XLSX
- Gerar habilidade com IA: perguntas, revisão, baixar ou adicionar
- Criar habilidade do zero: nome só com minúsculas, números e hífens
- Enviar habilidade: arquivo Markdown ou ZIP com SKILL.md
- Baixar habilidade: arquivo Markdown
- Substituir habilidade enviada: menu Replace
- Editar e excluir habilidade: com confirmação na exclusão
- Procurar habilidades compartilhadas: adiciona uma cópia ligada à original {rede: multiusuário}
- Compartilhar habilidade: só você, pessoas ou grupos {rede: multiusuário}
- Memória: chave que liga ou desliga; notas curtas separadas por usuário
- O que a memória guarda: papel, preferências, correções, trabalho em andamento, referências e registros
- Portal de memória: ver, buscar, excluir uma ou todas
- Gerir memória pela conversa: perguntar, corrigir ou mandar esquecer
- Retenção da memória: 28 dias sem uso
- Orientar a memória nas instruções: o que lembrar, quando perguntar e quando atualizar
- Agentes de tarefa: subtarefas com contexto próprio, em paralelo, guiadas pelas instruções
- Modelo diferente por tarefa: pedido nas instruções; padrão é o do agente principal
- Agentes conectados: Copilot Studio, Foundry, A2A ou Agents SDK; só um nível {rede: outros serviços}
- Editar ou remover agente conectado: nome e descrição

## Motor Microsoft Copilot: gatilhos, ganchos e conta
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/agents-experience/authoring-add-event-trigger
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/agents-experience/hooks-overview
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/agents-experience/authoring-agent-account
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/agents-experience/end-user-manage-shared-agent
- Adicionar gatilho: conexão, instruções extras, opções e parâmetros avançados
- Gatilho recorrente: por horário, sem conexão
- Gatilho por evento de serviço: Outlook, SharePoint e outros {rede: serviço externo}
- Gatilho de conversa: Chat with the agent substitui a página de canais {rede: canais}
- Execução em nova conversa ou na mesma sessão: opção Runs in
- Permitir edição pelo usuário: chave por opção do gatilho {rede: multiusuário}
- Ganchos: executam um workflow a cada evento do agente
- Gancho de início: devolve contexto adicional
- Gancho de mensagem do usuário: pode reescrever a mensagem ou ocultar a saída
- Gancho antes da ferramenta: pode negar, trocar parâmetros ou acrescentar contexto
- Gancho depois da ferramenta: pode trocar o resultado
- Gancho após falha de ferramenta: orienta o agente
- Gancho de erro: repetir, pular ou abortar, com mensagem ao usuário
- Limitar gancho a ferramentas específicas: campo Tools
- Modo de falha do gancho: continuar (padrão) ou parar
- Criar workflow inicial para o gancho: já com entradas e saídas certas
- Editar e remover gancho: menu da lista
- Conta própria do agente: caixa de e-mail e presença no Teams {rede: Microsoft 365}
- Página de gestão do agente compartilhado: ligar serviços, pausar gatilho e aplicar atualização {rede: multiusuário}

## Motor Microsoft Copilot: arquivos, teste e limites
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/agents-experience/troubleshooting-error-codes
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/agents-experience/attachments-overview
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/agents-experience/created-files-overview
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/agents-experience/preview-overview
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/agents-experience/authoring-activity-trace
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/agents-experience/authoring-test-bot
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/agents-experience/preview-history
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/agents-experience/runtime-limits
- Anexar arquivo à mensagem: Office, PDF, imagem, texto, CSV, HTML e MD; até 16 MiB cada
- Anexar por URL: baixada em até 30 s {rede: internet}
- Criar arquivos na conversa: documento, planilha, apresentação, PDF, gráfico ou código, até 10 MB
- Cartão de arquivo criado: nome, tipo, prévia e baixar
- Refazer arquivo criado: pedido na mensagem seguinte
- Retenção de anexos e arquivos: 28 dias após a última atividade
- Modo de depuração: alterna visão do criador e do usuário final
- Rastro de atividade: conhecimento, ferramenta, conector, fluxo, habilidade, tarefa, erro e conclusão
- Detalhar passo: entrada, saída, tempo e erro
- Ir do rastro ao componente: abre na aba Build
- Editar durante o teste: vale já na próxima mensagem
- Copiar resposta
- Avaliar resposta no teste: polegar e comentário
- Nova conversa de teste: a anterior vai ao histórico
- Histórico de testes: data, nome, situação, canal, último passo e créditos
- Filtrar histórico por situação e buscar por ID
- Reabrir conversa só para leitura
- Estimativa de créditos na conversa {rede: cobrança}
- Limite de turno: 90 min e 200 chamadas de ferramenta
- Tempo por chamada: ferramenta 120 s, workflow 300 s, agente conectado 600 s
- Janela de conversa: 100 mensagens; as antigas saem
- Código de erro na falha: aparece no teste, no histórico, no rastro e na avaliação

## Motor Microsoft Copilot: avaliação e monitoramento
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/agents-experience/analytics-agent-evaluation-results
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/agents-experience/analytics-agent-evaluation-create
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/agents-experience/analytics-agent-evaluation-overview
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/agents-experience/analytics-agent-evaluation-view
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/agents-experience/analytics-overview
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/agents-experience/authoring-review-activity
- Criar avaliação por CSV: até 5 MB, com modelo para baixar
- Gerar 10 conversas com IA: pela descrição e instruções
- Escrever conversas à mão: resposta esperada opcional
- Limites do conjunto: 20 conversas, 6 pares cada, 1.000 caracteres por pergunta ou resposta, nome com 50
- Métodos: qualidade geral, segurança de conteúdo, sentido, uso de recurso, palavra-chave, similaridade, exata e classificação; até cinco
- Segurança de conteúdo: violência, ódio, autolesão ou sexual, severidade de 0 a 7, padrão 3
- Resumo da avaliação: execuções, nota média, duração e créditos
- Detalhe do caso: resposta completa e resultado de cada método
- Comparar execuções: notas e datas lado a lado
- Exportar resultados: CSV
- Indicadores do Monitor: sessões, usuários, execuções autônomas, duração, sucesso e falha
- Comparação com o período anterior: em percentual
- Reações: totais, lista com filtro e conversa de origem
- Uso de ferramentas: quais foram chamadas
- Lista de sessões: 28 dias, com filtros e busca
- Baixar sessões: até 29 dias
- Executar de novo a avaliação: cada execução fica guardada em separado

## Motor Microsoft Copilot: publicação e compartilhamento
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/agents-experience/integrate-copilot-studio-web-native-apps
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/agents-experience/publication-publish-agent
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/agents-experience/publication-channels-overview
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/agents-experience/publication-channels-mcp-agent-to-agent
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/agents-experience/authoring-share-agent
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/agents-experience/copilot-studio-mcp
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/agents-experience/copilot-studio-mcp-configure
- Publicar: diálogo com pendências, canais e progresso {rede: publicação}
- Publicar mudanças: revisão antes de substituir a versão {rede: publicação}
- Tentar de novo após falha: botão Retry {rede: publicação}
- Ativar agente autônomo: só para si ou compartilhado {rede: contas de serviço}
- Canais disponíveis: Copilot, Teams, site de demonstração e aplicativo web {rede: canais}
- Expor agente como servidor MCP ou agente A2A {rede: clientes externos}
- Níveis de acesso: Can edit, Can use e Can view analytics {rede: multiusuário}
- Compartilhar com toda a organização {rede: multiusuário}
- Copilot Studio MCP: criar, testar, publicar e monitorar agentes a partir de outro cliente {rede: serviço em nuvem}
- Ligar aplicativo próprio ao agente: cliente em .NET, JavaScript ou Python {rede: agente publicado}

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
- Criar por descrição: gera nome, descrição e instruções do agente principal
- Descrição do agente: até 1.024 caracteres
- Instruções gerais, de voz e de chat: abas separadas no agente principal
- Referenciar recursos nas instruções: digitar "/"
- Subagente: nome até 42 caracteres, descrição até 1.024 e instruções até 20.000
- Recursos próprios do subagente: habilidades, ferramentas e conhecimento
- Variáveis de entrada e saída do subagente
- Habilidade generativa: nome até 64 caracteres, descrição até 200
- Habilidade de tópico: tópico existente ou novo no canvas
- Eventos padrão: início, fim, erro, login no site, reinício e silêncio
- Eventos biométricos: código por SMS, consentimento e coleta de fala {rede: serviço de voz}
- Ligar ou desligar evento: não pode ser removido
- Editar evento: abre como tópico
- Modo do modelo: otimizado para custo ou para latência

## Motor Customer Conversation: voz, ferramentas e memória
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/agents-experience/tools-add-rest-api-customer-conversation
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/agents-experience/speech-chat-overview-customer-conversation
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/agents-experience/speech-chat-configure-customer-conversation
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/agents-experience/tools-prebuilt-customer-conversation
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/agents-experience/tools-prebuilt-add-customer-conversation
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/agents-experience/add-tools-custom-agent-customer-conversation
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/agents-experience/knowledge-sources-overview-customer-conversation
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/agents-experience/memory-overview-customer-conversation
- Voz da fala: escolha, velocidade, tom e prévia no modo de custo
- Vozes do modo de latência: Alloy, Ash, Ballad, Coral, Echo, Sage, Shimmer, Verse, Marin e Cedar
- Teclas do telefone: ligar, 3.000 ms entre teclas e # para terminar {rede: telefonia}
- Sensibilidade da fala: controle deslizante no modo de custo
- Detecção de fala pelo servidor: limiar, trecho anterior e duração do silêncio
- Detecção semântica: rapidez Low, Medium ou High
- Fim da fala: espera padrão de 700 ms no modo de custo
- Tempo limite de silêncio: desligado por padrão; 7.000 ms quando ligado
- Mensagem de espera: texto ou áudio, atraso 500 ms e mínimo 5.000 ms {rede: telefonia}
- Escalar para Teams Phone: número, SIP ou fila {rede: telefonia}
- Escalar por e-mail: um ou mais destinatários {rede: e-mail}
- Escalar para atendimento ao cliente {rede: central de atendimento}
- Escalonamento padrão: marcar uma ferramenta para agentes sem configuração
- Autenticação por voz biométrica {rede: serviço de voz}
- Tipos de ferramenta: sistema, prompt, MCP, conector, workflow e REST
- Conhecimento por arquivos enviados
- Conhecimento por sites, Dynamics 365, SharePoint, Dataverse, Salesforce e ServiceNow {rede: serviços externos}
- Memória do cliente: nome, pendências e resumo das conversas anteriores
- Parâmetros próprios de memória: até 5, texto, número ou booleano, com até 10 valores permitidos
- Consolidação do parâmetro: manter só o mais novo ou acumular em lista
- Continuidade entre canais: identificador de contato comum {rede: vários canais}
- Importar API REST: OpenAPI em JSON ou YAML até 5 MB {rede: API externa}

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
- Testar por texto ou por voz: Web Chat e Voice Call com transcrição ao vivo
- Mapa de atividade ao lado do teste
- Avaliação: resposta única ou conversa; 10 perguntas rápidas ou até 100
- Avaliar rascunho ou versão publicada: escolha no conjunto
- Site de demonstração: mensagem de boas-vindas e sugestões de início {rede: hospedagem}
- Chat em site próprio: personalizar marca e copiar script {rede: site}
- Teams Phone, Dynamics 365, Genesys ou outra central {rede: telefonia e central}
- Monitoramento: sessões, engajamento, execuções com sucesso, reações e duração
- Resumo por IA das análises
- Resultados de conversa: abandonada, escalada, resolvida ou sem engajamento
- Satisfação e sentimento: painéis próprios
- Economia e métricas personalizadas: painéis próprios
- Respostas sem fonte: chave para usar conhecimento geral do modelo
- Uso de informação da web: chave {rede: Bing}
- Envio de arquivos: PDF, TXT, CSV, XLSX e imagens até 15 MB
- Ícone do agente: gerar, procurar ou enviar
- Idiomas principal e secundários
- Exportar e importar traduções: JSON ou ResX
- Motor de NLU dos tópicos: Copilot Studio ou Azure CLU
- Variáveis compartilhadas: abas Custom e System, com busca e criação
- Entidades compartilhadas: prontas, lista fechada e expressão regular
- Coleções de componentes: instaladas, disponíveis, criar e importar
- Transcrição detalhada, análise de sentimento e metadados: aba Advanced
- Telemetria: Application Insights e OpenTelemetry {rede: Azure}
- Exportar e importar agente: por solução

## Aplicativos
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/apps-experience/apps-overview
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/apps-experience/create-app
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/apps-experience/data-and-connections
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/apps-experience/publish-share-app
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/apps-experience/get-started
- Criar aplicativo por descrição: perguntas e geração de um app funcional
- Anexar arquivos como contexto: documento, planilha ou imagem
- Prévia interativa durante a criação
- Refinar por conversa: visual, campos, textos e ações
- Mandar captura de tela como contexto
- Anotar na tela do app: marcar a parte a mudar
- Alternar entre prévia e código
- Dados de exemplo gerados: podem reiniciar
- Dados no navegador: só naquele perfil
- Dados da organização: SharePoint, Dataverse e conexões {rede: fontes corporativas}
- Executar o app: botão de reprodução
- Publicar versão estável: com validação {rede: hospedagem}
- Compartilhar app: pessoas, grupos ou link {rede: multiusuário}

## Modelos de agente
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/template-fundamentals
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/template-m365-ext-benefits
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/template-it-helpdesk
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/template-safe-travels
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/template-sustainability-insights
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/template-weather
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/template-website-q-and-a
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/authoring-template-topics
- Criar a partir de modelo: nome, descrição, instruções, ícone, idioma, conexão e conhecimento
- Modelo Benefits: dúvidas sobre benefícios da empresa {rede: SAP SuccessFactors}
- Modelo IT Helpdesk: suporte de TI com base de conhecimento
- Modelo Safe Travels: orientações de viagem a funcionários
- Modelo Sustainability Insights: metas e progresso de sustentabilidade, com tópicos prontos
- Modelo Weather: tempo atual, hoje e amanhã {rede: previsão do tempo}
- Modelo Website Q&A: respostas a partir do site informado {rede: internet}
- Idioma dos modelos: só inglês
- Tópicos de lição do bot clássico: quatro exemplos, do simples à entidade própria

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
- User: perfil, gestor, subordinados e lista de pessoas {rede: Microsoft 365}
- Mail: criar, buscar, ler, responder, enviar, atualizar e excluir mensagens {rede: Microsoft 365}
- Calendar: criar, alterar, aceitar, recusar, cancelar eventos e achar horário {rede: Microsoft 365}
- Teams: conversas, mensagens, canais, equipes e membros {rede: Microsoft 365}
- Word: criar documento, ler, comentar e responder comentário {rede: Microsoft 365}
- OneDrive: ler, criar, renomear, mover, copiar, compartilhar e excluir {rede: Microsoft 365}
- SharePoint: sites, bibliotecas, arquivos, listas, itens e colunas {rede: Microsoft 365}
- Dataverse: listar e descrever tabelas, consultar, criar e atualizar registros {rede: Dataverse}
- Fabric IQ Ontology: listar entidades e consultar {rede: Fabric}
- Windows 365: mouse, teclado, tela, janelas, comandos e navegador em PC na nuvem {rede: nuvem}
- MCP Management: listar, detalhar e criar servidores MCP {rede: nuvem}
- Copilot: enviar mensagem, continuar conversa e anexar arquivos como base {rede: Microsoft 365}

## Atalhos de teclado e acessibilidade
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/authoring-search-within-agent
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/authoring-comments
Fonte: https://learn.microsoft.com/en-us/microsoft-copilot-studio/adaptive-card-accessibility-tips
- Ctrl+J ou Command+J: busca dentro do agente
- Setas e Enter na busca: percorrer resultados e abrir
- Ctrl+Enter: publicar comentário
- Rótulo nos campos do cartão: propriedade label lida por leitores de tela
- Mensagem de erro do campo do cartão: propriedade errorMessage
- Título semântico no cartão: TextBlock com style heading
- Dica do botão de mostrar ou ocultar: propriedade tooltip
- Posição do rótulo em lista de escolha: ao lado ou acima (padrão)
