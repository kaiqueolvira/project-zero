# Fluxos (equivalente local do Power Automate)

Situação: **em construção, paridade pendente** (não está pronto pela regra de paridade 1 pra 1).

Fluxos de nuvem locais (gatilhos, condições, laços, variáveis, arquivos, dados, HTTP, conectores próprios, aprovações, soluções) e fluxos de desktop (designer de ações, subfluxos, depurador, gravador, navegador, Excel, terminal, módulos em C#, filas de trabalho).
Teste: `node tests/power/fluxos.mjs` e `cargo test -p so-power fluxos::`.

Fonte do inventário: learn.microsoft.com, com o link em cada área.
Estados: `[x]` existe e tem teste do efeito; `[~]` existe em parte ou sem teste próprio; `[ ]` falta; `2ª fase` só faz sentido em rede ou com várias pessoas.
Funções de IA que o original faz na nuvem usam a IA local.
Mouse, teclado, janelas e programas exigem autorização da pessoa. No teste eles são só simulados, por isso contam como `[~]`.

<!--totais-->
**1728 funções: 1395 prontas e testadas · 122 parciais · 5 faltam · 206 2ª fase · 0 inviáveis**

| Área | [x] | [~] | [ ] | 2ª fase | inviável |
|---|--:|--:|--:|--:|--:|
| Lacunas |  |  |  |  |  |
| Página inicial e navegação | 14 | 1 |  | 8 |  |
| Criação, modelos e gestão de fluxos | 21 | 2 |  |  |  |
| Designer de fluxos de nuvem (novo) | 45 |  | 1 | 1 |  |
| Designer clássico e coautoria | 12 |  |  | 4 |  |
| Editor de expressões e conteúdo dinâmico | 12 |  |  |  |  |
| Rascunhos e histórico de versões | 8 |  | 1 |  |  |
| Gatilhos | 18 | 1 |  | 7 |  |
| Controles | 24 |  |  |  |  |
| Operações de dados | 9 |  |  |  |  |
| Variáveis | 9 |  |  |  |  |
| Data e hora | 6 |  |  |  |  |
| HTTP e resposta |  |  |  | 10 |  |
| Aprovações | 22 |  |  | 5 |  |
| Arquivos | 15 |  |  | 16 |  |
| Tabelas do Excel | 18 |  |  | 1 |  |
| Tabelas do Dataverse | 21 |  |  | 5 |  |
| Listas e bibliotecas do SharePoint |  |  |  | 42 |  |
| E-mail, calendário e contatos do Outlook |  |  |  | 31 |  |
| Teams |  |  |  | 17 |  |
| Configurações de ação e tratamento de erros | 16 |  |  | 1 |  |
| Teste e verificação | 10 |  |  |  |  |
| Histórico, reenvio e cancelamento | 11 |  | 1 | 2 |  |
| Notificações | 3 |  |  | 3 |  |
| Análise, monitoramento e economia | 17 |  |  | 6 |  |
| Compartilhamento e propriedade | 1 |  |  | 10 |  |
| Soluções e variáveis de ambiente | 11 |  |  | 4 |  |
| Conexões e gateways | 2 |  |  | 6 |  |
| Conectores personalizados | 10 |  |  | 6 |  |
| Fluxos filhos | 6 | 1 |  |  |  |
| Fluxos do processo empresarial | 14 |  |  | 1 |  |
| Copilot, ações generativas e AI Builder | 10 | 1 |  | 2 |  |
| Mineração de processos e de tarefas | 13 |  |  | 2 |  |
| Celular |  |  |  | 3 |  |
| Atalhos do designer de nuvem | 3 |  |  |  |  |
| Funções de expressão: texto | 20 |  |  |  |  |
| Funções de expressão: coleções | 12 |  |  |  |  |
| Funções de expressão: lógica | 10 |  |  |  |  |
| Funções de expressão: conversão | 26 |  |  |  |  |
| Funções de expressão: matemática | 10 |  |  |  |  |
| Funções de expressão: data e hora | 23 |  |  |  |  |
| Funções de expressão: fluxo, gatilho e ações | 19 |  |  | 1 |  |
| Funções de expressão: URI | 6 |  |  |  |  |
| Funções de expressão: JSON e XML | 10 |  |  |  |  |
| Desktop: console | 11 | 1 |  | 2 |  |
| Desktop: propriedades do fluxo | 8 |  | 1 | 1 |  |
| Desktop: configurações | 4 | 3 |  | 3 |  |
| Desktop: painéis do designer | 21 |  |  |  |  |
| Desktop: modo fluxograma | 18 |  |  |  |  |
| Desktop: subfluxos | 8 |  |  |  |  |
| Desktop: variáveis e tipos de dados | 31 | 1 |  |  |  |
| Desktop: propriedades de variáveis | 15 | 2 |  |  |  |
| Desktop: expressões com % | 17 |  |  |  |  |
| Desktop: tratamento de erros | 17 |  |  |  |  |
| Desktop: execução e depuração | 9 | 1 |  |  |  |
| Desktop: verificador de fluxo | 17 |  |  | 1 |  |
| Desktop: gravador | 8 | 6 |  |  |  |
| Desktop: elementos de interface e seletores | 16 | 3 |  |  |  |
| Desktop: imagens | 8 |  |  |  |  |
| Desktop: navegadores e áreas de trabalho virtuais |  | 3 |  | 1 |  |
| Desktop: formulário personalizado | 10 |  |  |  |  |
| Desktop: Power Fx | 8 |  |  |  |  |
| Desktop: Funções do Power Fx | 130 |  |  |  |  |
| Ações do desktop: Variáveis | 36 |  |  |  |  |
| Ações do desktop: Condicionais | 7 |  |  |  |  |
| Ações do desktop: Loops | 5 |  |  |  |  |
| Ações do desktop: Controle de fluxo | 14 |  |  |  |  |
| Ações do desktop: Executar fluxo | 2 |  |  |  |  |
| Ações do desktop: Sistema | 5 | 3 |  |  |  |
| Ações do desktop: Estação de trabalho | 1 | 12 |  |  |  |
| Ações do desktop: Script | 7 |  |  |  |  |
| Ações do desktop: Arquivo | 16 |  |  |  |  |
| Ações do desktop: Pasta | 10 |  |  |  |  |
| Ações do desktop: Compactação | 2 |  |  |  |  |
| Ações do desktop: Automação da interface do usuário | 1 | 32 |  |  |  |
| Ações do desktop: HTTP | 3 |  |  |  |  |
| Ações do desktop: Automação do navegador | 24 | 1 |  |  |  |
| Ações do desktop: Excel | 40 | 1 |  |  |  |
| Ações do desktop: Word | 6 | 2 |  |  |  |
| Ações do desktop: AI Builder (prévia) | 6 | 1 |  |  |  |
| Ações do desktop: Banco de dados | 3 | 1 |  |  |  |
| Ações do desktop: Access | 4 | 1 |  |  |  |
| Ações do desktop: E-mail | 3 |  |  |  |  |
| Ações do desktop: Exchange Server | 4 |  |  |  |  |
| Ações do desktop: Outlook | 7 |  |  |  |  |
| Ações do desktop: Caixas de mensagem | 7 |  |  |  |  |
| Ações do desktop: Mouse e teclado |  | 13 |  |  |  |
| Ações do desktop: Área de transferência |  | 3 |  |  |  |
| Ações do desktop: Texto | 19 |  |  |  |  |
| Ações do desktop: Data e hora | 3 |  |  |  |  |
| Ações do desktop: PDF | 5 |  |  |  |  |
| Ações do desktop: Sessão CMD | 5 |  |  |  |  |
| Ações do desktop: Emulação de terminal | 7 | 1 |  |  |  |
| Ações do desktop: OCR | 2 | 3 |  |  |  |
| Ações do desktop: Criptografia | 8 |  |  |  |  |
| Ações do desktop: PGP | 2 |  |  |  |  |
| Ações do desktop: Serviços do Windows | 1 | 5 |  |  |  |
| Ações do desktop: XML | 10 |  |  |  |  |
| Ações do desktop: FTP | 15 |  |  |  |  |
| Ações do desktop: CyberArk | 1 |  |  |  |  |
| Ações do desktop: Active Directory | 15 |  |  |  |  |
| Ações do desktop: AWS | 15 |  |  |  |  |
| Ações do desktop: Azure | 20 |  |  |  |  |
| Ações do desktop: Google Cognitive | 9 |  |  |  |  |
| Ações do desktop: IBM Cognitive | 5 |  |  |  |  |
| Ações do desktop: Microsoft Cognitive | 8 |  |  |  |  |
| Ações do desktop: Registro em log | 1 |  |  |  |  |
| Ações do desktop: Gatilhos | 2 |  |  |  |  |
| Ações do desktop: Filas de trabalho | 7 |  |  |  |  |
| Ações do desktop: Conectores de nuvem | 2 | 1 |  | 2 |  |
| Ações do desktop: SAP |  | 11 |  |  |  |
| Ações do desktop: Teste | 3 |  |  |  |  |
| Ações do desktop: Ambiente do Power Automate | 4 |  |  |  |  |
| Ações do desktop: Variáveis secretas | 1 |  |  |  |  |
| Ações do desktop: Power Platform | 1 |  |  |  |  |
| Desktop: exceções das ações | 24 |  |  |  |  |
| Desktop: formas de executar | 15 |  |  |  |  |
| Desktop: notificações de execução | 3 |  |  |  |  |
| Desktop: logs e histórico | 10 | 4 |  | 1 |  |
| Desktop: versões, modelos e recuperação | 12 |  |  | 1 |  |
| Desktop: casos de teste | 5 |  |  |  |  |
| Desktop: ações personalizadas | 10 | 1 |  |  |  |
| Desktop: Copilot | 5 |  | 1 |  |  |
| Desktop: máquinas, filas e conexões | 18 |  |  |  |  |
| Desktop: compartilhamento | 5 |  |  |  |  |
| Desktop: solução de problemas | 9 |  |  |  |  |
| Desktop: atalhos de teclado | 22 |  |  |  |  |
<!--/totais-->

## Lacunas da pesquisa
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

<!--inventario-->
## Lacunas


## Página inicial e navegação

Fonte: https://learn.microsoft.com/en-us/power-automate/getting-started
- [x] Início (Home): painel esquerdo leva à página inicial do produto
- [x] Criar (Create): cria a partir de modelo ou do zero
- [x] Modelos (Templates): navegar e pesquisar modelos
- [x] Aprender (Learn): atalho para a documentação
- [x] Meus fluxos (My flows): ver e editar fluxos próprios e compartilhados
- [x] Páginas mais usadas: Aprovações, Soluções, Mineração de processos, Modelos de IA e Atividade de fluxo da área de trabalho no menu por padrão
- [x] Mais (More): lista de páginas extras para fixar (Tabelas, Atividade de fluxos de nuvem, Conexões etc.)
- [x] Fixar item no menu: botão de alfinete dentro de Mais
- [x] Desafixar item: botão de alfinete ou reticências > Desafixar
- [x] Mover para cima / Mover para baixo: reordena itens fixados pelas reticências
- [x] Descobrir tudo (Discover all): página com todos os recursos, também fixável
- 2ª fase Links do Power Platform: centro de administração, Power BI, Power Apps (serviços na nuvem)
- [x] Pesquisa no topo: campo usado para criar fluxos
- 2ª fase Seletor de ambiente: grupos "Criar fluxos" e "Outros ambientes" (ambientes do locatário)
- 2ª fase Filtro de ambientes: por função (administrador, criador com acesso a dados, criador sem acesso total, só execução), plataforma de dados e tipo (produção, sandbox) (multiusuário)
- 2ª fase Detalhes do ambiente: aparecem ao passar o mouse na lista (ambientes do locatário)
- [~] Configurações (engrenagem): idioma, hora, notificações e diretórios — só o que a base traz
- [x] Definir solução preferencial: link em Configurações
- 2ª fase Ver minhas licenças: lista de licenças do usuário (licenciamento)
- [x] Temas: escolha de tema na lista
- 2ª fase Senha e preferências de contato: abre alteração de dados da conta (conta online)
- 2ª fase Ajuda (ponto de interrogação): documentação, treinamento, comunidade, novidades do blog (conteúdo online)
- 2ª fase Seções de aprendizado na página inicial: aprendizado por nível, mais para explorar, novidades (conteúdo online)

## Criação, modelos e gestão de fluxos

Fontes: https://learn.microsoft.com/en-us/power-automate/overview-cloud , https://learn.microsoft.com/en-us/power-automate/create-cloud-flow-without-copilot , https://learn.microsoft.com/en-us/power-automate/get-started-logic-template , https://learn.microsoft.com/en-us/power-automate/get-started-logic-flow , https://learn.microsoft.com/en-us/power-automate/overview-manage-cloud-flows , https://learn.microsoft.com/en-us/power-automate/find-saved-cloud-flow , https://learn.microsoft.com/en-us/power-automate/export-import-flow-non-solution , https://learn.microsoft.com/en-us/power-automate/how-tos-restore-deleted-flow , https://learn.microsoft.com/en-us/power-automate/limits-and-config
- [~] Fluxo automatizado: criado a partir de um gatilho de evento — dois eventos: registro e arquivo
- [x] Fluxo instantâneo: iniciado por botão
- [x] Fluxo agendado: diálogo pede nome, início e "repetir a cada" (número e unidade)
- [x] Criar do zero (Create from blank): abre o designer com um cartão "Adicionar gatilho"
- [x] Nome automático: gerado quando o usuário não informa um
- [x] Criar por modelo: pesquisar ou navegar por categoria, confirmar conexões e Continuar
- [x] Personalizar modelo: adicionar, editar ou remover gatilhos e ações
- [~] Abas de Meus fluxos: Fluxos de nuvem, Fluxos da área de trabalho, Ações generativas (prévia), Compartilhados comigo — Fluxos e Área de trabalho
- [x] Pesquisar na lista: filtra só os fluxos já carregados na página
- [x] Carregar mais: traz mais fluxos à lista
- [x] Página de detalhes do fluxo: nome, descrição, proprietário, data de criação, tipo e conexões usadas
- [x] Editar fluxo: comando na barra ou ícone na linha
- [x] Ligar ou desligar fluxo: ao desligar, não inicia novas execuções e as em andamento terminam
- [x] Excluir fluxo: cancela execuções em andamento e pendentes
- [x] Restaurar fluxo excluído: até 21 dias; volta desativado; via conector de gerenciamento ou PowerShell
- [x] Exportar pacote (.zip): nome, descrição e recursos dependentes de um fluxo; só dono ou codono
- [x] Configurar recurso do pacote: "Atualizar" (padrão) ou "Criar como novo"
- [x] Comentário por recurso no pacote exportado: texto livre
- [x] Importar pacote (.zip): cria novo ou atualiza existente
- [x] Limite de fluxos por usuário: 600 em Meus fluxos
- [x] Expiração por erros: fluxo que falha continuamente é desligado após 14 dias
- [x] Expiração por inatividade: sem disparo por 90 dias pode ser desligado
- [x] Desligamento por limitação: limitado continuamente por 14 dias

## Designer de fluxos de nuvem (novo)

Fontes: https://learn.microsoft.com/en-us/power-automate/flows-designer , https://learn.microsoft.com/en-us/power-automate/classic-vs-modern-designer , https://learn.microsoft.com/en-us/power-automate/work-with-triggers-actions , https://learn.microsoft.com/en-us/power-automate/actions-introduction
- [x] Voltar: seta à esquerda retorna à página anterior
- [x] Renomear fluxo: editar o nome no topo e salvar
- [x] Desfazer: reverte a última modificação do fluxo
- [x] Refazer: repõe o que foi desfeito
- 2ª fase Enviar comentários: formulário com três perguntas (envio à Microsoft)
- [x] Verificador de fluxo: botão que lista erros e avisos
- [x] Salvar: mensagem verde no sucesso; X vermelho e descrição do erro na falha
- [x] Bloqueios de salvamento: parâmetro obrigatório vazio, erro de sintaxe em expressão, conexão sem autenticação
- [x] Erro no cartão: a ação com problema mostra a mensagem
- [x] Testar: botão liberado depois de salvar
- [x] Alternador Novo designer: troca entre designer novo e clássico sem mudar a definição
- [x] Tela (canvas): arrastar para navegar
- [x] Layout vertical: cartões de cima para baixo, com "+" entre eles
- [x] Inserir ação pelo "+": abre o painel Adicionar uma ação no ponto escolhido
- [x] Painel Adicionar ação, Favoritos: conectores e ações marcados com estrela
- [x] Painel Adicionar ação, Recursos de IA: seção própria
- [x] Painel Adicionar ação, Ferramentas internas: variáveis, laços, condição, data, número, dados
- [x] Painel Adicionar ação, Por conector: lista completa, com os 20 mais usados primeiro
- [x] Favoritar com estrela: aparece ao passar o mouse na ação ou no conector
- [x] Pesquisar ação ou conector: campo com opção "Ver mais"
- [x] Painel de configuração: abre à esquerda ao selecionar um cartão
- [x] Recolher ou expandir o painel de configuração: botões << e >>
- [x] Aba Parâmetros: campos da ação
- [x] Parâmetros avançados: opções extras exibidas sob demanda
- [x] Aba Configurações: grupos Geral, Rede, Executar após, Segurança e Rastreamento
- [x] Aba Exibição de código (Code View): JSON da ação; reflete o que é editado nos parâmetros
- [x] Aba Testes: liga resultado estático
- [x] Renomear ação: clicar no título do cartão
- [x] Adicionar nota: texto associado à ação ou gatilho; símbolo no canto do cartão e leitura ao passar o mouse
- [x] Fixar ação (Pin action): mantém um painel e abre outro ao lado para comparar
- [x] Desafixar ação: menu de contexto ou ícone de alfinete
- [x] Excluir ação ou gatilho: menu com confirmação
- [x] Substituir gatilho: excluir o atual e escolher outro no cartão "Adicionar gatilho"
- [x] Copiar ação: botão direito > Copiar ação ou Ctrl+C; vale para ações simples e contêineres
- [x] Colar ação: botão direito no "+" > Colar uma ação ou Ctrl+V; no mesmo fluxo ou em outro; nome recebe "-copy"
- [x] Arrastar e soltar ações: zonas de destino com tracejado azul
- [x] Expandir ou recolher tudo: abre ou fecha todos os grupos de ações
- [x] Mais zoom / Menos zoom: botões no canto inferior esquerdo
- [x] Ajustar à tela (Fit view): enquadra o fluxo inteiro
- [x] Minimapa: vai a uma parte de um fluxo grande
- [x] Pesquisar no fluxo: localiza uma operação na tela
- [x] Layout em painel ou em linha: propriedades no painel lateral ou dentro do cartão
- [x] Painel de teste embutido: dispara e mostra o resultado sem sair do designer
- [x] Salvar cópia local em falha: cópia do fluxo guardada no navegador, mesmo com erros
- [x] Recuperar fluxo (Recover flow): carrega a cópia local não salva
- [x] Aviso ao sair com alterações: pergunta se quer salvar
- [ ] Compatibilidade: fluxos com gatilho Power Apps V1, comentários, grupo de changeset ou ações não OpenAPI abrem só no clássico

## Designer clássico e coautoria

Fontes: https://learn.microsoft.com/en-us/power-automate/multi-step-logic-flow , https://learn.microsoft.com/en-us/power-automate/classic-vs-modern-designer , https://learn.microsoft.com/en-us/power-automate/work-with-triggers-actions
- [x] Layout do clássico: cartões grandes que expandem com a configuração dentro
- [x] Nova etapa (New step): botão no fim do fluxo
- [x] Inserir no meio: "+" na seta entre dois cartões
- [x] Copiar para minha área de transferência: pelas reticências da ação
- [x] Aba Minha área de transferência: lista as ações copiadas para colar
- [x] Copiar entre abas do navegador: suportado no clássico
- [x] Reordenar por arraste da barra de título: bloqueado se a ação usa saída da etapa ultrapassada
- [x] Bloqueio de exclusão: não exclui ação cuja saída é usada em outra
- [x] Mostrar ou ocultar opções avançadas: alternador no rodapé do cartão
- [x] Espiar código (Peek code): JSON da ação
- [x] Comentários em conversa: criar, responder, editar, resolver e excluir em ações e gatilhos
- 2ª fase Menção com @: avisa a pessoa por e-mail; "Compartilhar e notificar" se ela não for codona (multiusuário)
- 2ª fase Contador de comentários no cartão: não aparece em condição, opção e escopo (coautoria)
- 2ª fase Copresença: lista quem está editando ao mesmo tempo (multiusuário)
- 2ª fase Conflito de edição: atualizar a definição ou salvar uma cópia (multiusuário)
- [x] Editor de expressão experimental: caixa grande, conteúdo dinâmico sem trocar de aba, guarda expressão com erro

## Editor de expressões e conteúdo dinâmico

Fontes: https://learn.microsoft.com/en-us/power-automate/flows-designer , https://learn.microsoft.com/en-us/power-automate/classic-vs-modern-designer , https://learn.microsoft.com/en-us/power-automate/customize-triggers
- [x] Inserir conteúdo dinâmico: botão de raio ao lado do campo
- [x] Inserir expressão: botão fx ao lado do campo
- [x] Barra "/": abre a escolha entre conteúdo dinâmico e expressão
- [x] Pesquisar conteúdo dinâmico e funções: caixa de busca nas duas vistas
- [x] Ver mais (See more): mostra saídas ocultas da lista
- [x] Editor multilinha: aceita expressões longas
- [x] Alça de redimensionar: aumenta a caixa em 1 ou 2 linhas
- [x] Tela cheia do editor: amplia o pop-up para a página
- [x] Autocompletar função e dicas de parâmetro: só no designer novo
- [x] Inserir conteúdo dinâmico dentro da expressão: posicionar o cursor na função e escolher o item
- [x] Gerar expressão pelo Filtrar matriz: montar a condição, "Editar no modo avançado" e copiar
- [x] Limite de expressão: 8.192 caracteres; resultado avaliado até 131.072

## Rascunhos e histórico de versões

Fonte: https://learn.microsoft.com/en-us/power-automate/drafts-versioning
- [x] Salvar rascunho: guarda mesmo com erros; só fluxos em solução
- [x] Publicar: coloca a versão em execução
- [x] Indicador de estado: "Rascunho" ou "Publicado" ao lado do título
- [x] Histórico de versões: painel agrupado por dia com selos Última versão, Publicada e Publicada anteriormente
- [x] Ver versão anterior: abre a versão escolhida para revisão
- [x] Restaurar versão: vira o novo rascunho após confirmação
- [x] Retenção: rascunhos 6 meses, publicadas 12 meses
- [ ] Limites: sem notas ou títulos por versão, sem filtro, sem comparação lado a lado, rascunho não é testável
- [x] Exportação: leva só a última versão publicada

## Gatilhos

Fontes: https://learn.microsoft.com/en-us/power-automate/triggers-introduction , https://learn.microsoft.com/en-us/power-automate/run-scheduled-tasks , https://learn.microsoft.com/en-us/power-automate/customize-triggers , https://learn.microsoft.com/en-us/power-automate/date-time-values , https://learn.microsoft.com/en-us/power-automate/approval-attachments , https://learn.microsoft.com/en-us/power-automate/oauth-authentication , https://learn.microsoft.com/en-us/power-automate/limits-and-config , https://learn.microsoft.com/en-us/azure/logic-apps/logic-apps-workflow-actions-triggers , https://learn.microsoft.com/en-us/power-automate/guidance/coding-guidelines/optimize-power-automate-triggers
- [x] Disparar um fluxo manualmente: gatilho de botão
- [~] Adicionar entrada ao gatilho manual: campos pedidos na execução; tipos confirmados: data e arquivo (demais em Lacunas) — texto, número, sim ou não e data
- [x] Recorrência, intervalo e frequência: segundo, minuto, hora, dia, semana ou mês
- [x] Recorrência, fuso horário: lista de fusos
- [x] Recorrência, hora de início: formato YYYY-MM-DDTHH:MM:SSZ
- [x] Recorrência diária: "nestas horas" e "nestes minutos"
- [x] Recorrência semanal: "nestes dias", horas e minutos (0 a 59, separados por vírgula)
- [x] Recorrência mensal: roda na mesma data de cada mês
- [x] Limites da recorrência: mínimo 60 segundos, máximo 500 dias
- 2ª fase Gatilho automatizado por sondagem: consulta o serviço em intervalos; ao religar, processa os pendentes (serviço externo)
- 2ª fase Gatilho automatizado por webhook: recebe evento na hora; não vê eventos enquanto desligado (serviço externo)
- 2ª fase Quando uma solicitação HTTP é recebida: cria URL de chamada (endpoint público)
- [x] Esquema JSON do corpo HTTP: digitado ou gerado por "Usar carga de exemplo"
- [x] Método aceito no gatilho HTTP: GET, PUT, POST, PATCH ou DELETE
- [x] Caminho relativo no gatilho HTTP: parâmetros na URL
- 2ª fase Quem pode disparar o HTTP: qualquer usuário do locatário, usuários específicos ou qualquer pessoa (identidade corporativa)
- 2ª fase Regenerar chave SAS da URL HTTP: invalida a assinatura antiga (serviço)
- 2ª fase Gatilho HTTP de sondagem: chama endpoint na recorrência e avalia a resposta (chamada externa)
- 2ª fase Gatilho HTTP Webhook: URLs de assinatura e cancelamento (chamada externa)
- [x] Condições de gatilho: uma ou mais expressões iniciadas por @; todas precisam ser verdadeiras
- [x] Condição OU no gatilho: usar @or(...)
- [x] Sem registro quando a condição falha: não cria execução no histórico
- [x] Controle de simultaneidade do gatilho: desligado = sem limite; ligado = 1 a 100, padrão 25
- [x] Execuções em espera: 10 mais o grau de paralelismo quando o controle está ligado
- [x] Dividir em (Split on): uma execução por item da matriz; até 100.000 itens (5.000 no perfil baixo; 100 com simultaneidade)
- [x] Instância única: opção que só dispara depois do fim da execução anterior

## Controles

Fontes: https://learn.microsoft.com/en-us/power-automate/add-condition , https://learn.microsoft.com/en-us/power-automate/use-expressions-in-conditions , https://learn.microsoft.com/en-us/power-automate/apply-to-each , https://learn.microsoft.com/en-us/power-automate/scopes , https://learn.microsoft.com/en-us/power-automate/parallel-modern-approvals , https://learn.microsoft.com/en-us/power-automate/guidance/coding-guidelines/implement-parallel-execution , https://learn.microsoft.com/en-us/azure/logic-apps/logic-apps-control-flow-switch-statement , https://learn.microsoft.com/en-us/azure/logic-apps/logic-apps-control-flow-loops , https://learn.microsoft.com/en-us/azure/logic-apps/logic-apps-control-flow-branches , https://learn.microsoft.com/en-us/azure/logic-apps/logic-apps-workflow-actions-triggers , https://learn.microsoft.com/en-us/power-automate/limits-and-config
- [x] Condição: compara dois valores e segue por Verdadeiro ou Falso
- [x] Operadores de condição citados: é igual a, contém, é maior ou igual a
- [x] Condição em modo avançado: edição por expressão (and, or, empty, greater, less)
- [x] Condição dentro de condição: permitida, respeitando o aninhamento
- [x] Opção (Switch): compara por igualdade com casos de valor único e estático
- [x] Caso padrão da Opção: roda quando nenhum caso corresponde
- [x] Limite da Opção: 25 casos
- [x] Aplicar a cada: percorre uma matriz; seleciona a saída de etapa anterior
- [x] Simultaneidade do Aplicar a cada: padrão 1; ajustável de 1 a 50
- [x] Aninhamento do Aplicar a cada: os laços internos sempre rodam em sequência
- [x] Itens do Aplicar a cada: até 100.000 (5.000 no perfil baixo)
- [x] Fazer até (Do until): executa e testa a condição no fim de cada volta
- [x] Fazer até, contagem: padrão 60, máximo 5.000 voltas
- [x] Fazer até, tempo limite: padrão PT1H (ISO 8601)
- [x] Escopo: agrupa ações em um bloco que recolhe e expande
- [x] Status do escopo: Êxito, Falha, Ignorado etc. para o conjunto
- [x] Terminar (Terminate): encerra com status Com falha, Cancelado ou Com êxito; cancela em andamento e pula o resto
- [x] Terminar com falha: código e mensagem de erro
- [x] Adicionar ramificação paralela: pelo "+" entre etapas
- [x] Unir ramificações: a etapa seguinte espera todas
- [x] Executar após: êxito, falha, ignorado ou tempo limite, por ação anterior
- [x] Aninhamento máximo: 8 níveis; acima disso não salva
- [x] Ações por fluxo: máximo 500
- [x] Nome de ação ou gatilho: até 80 caracteres; descrição até 256

## Operações de dados

Fontes: https://learn.microsoft.com/en-us/power-automate/data-operations , https://learn.microsoft.com/en-us/azure/logic-apps/logic-apps-workflow-actions-triggers
- [x] Compor (Compose): junta entradas em uma saída única, de qualquer tipo
- [x] Unir (Join): transforma matriz em texto com separador escolhido
- [x] Selecionar (Select): remodela cada objeto por mapa chave/valor; mantém a quantidade
- [x] Filtrar matriz (Filter array): reduz itens por condição, diferencia maiúsculas; resultado pode ser vazio
- [x] Filtrar matriz em modo avançado: condição como expressão
- [x] Criar tabela CSV: colunas automáticas ou personalizadas (cabeçalho e valor)
- [x] Criar tabela HTML: colunas automáticas ou personalizadas
- [x] Analisar JSON (Parse JSON): cria campos utilizáveis a partir de conteúdo e esquema
- [x] Gerar esquema por exemplo: colar carga de amostra

## Variáveis

Fontes: https://learn.microsoft.com/en-us/power-automate/create-variable-store-values , https://learn.microsoft.com/en-us/power-automate/limits-and-config
- [x] Inicializar variável: nome, tipo e valor inicial opcional; só no nível global, uma por ação
- [x] Tipos de variável: inteiro, flutuante, booliano, texto, matriz e objeto
- [x] Definir variável: troca o valor pelo mesmo tipo
- [x] Incrementar variável: inteiro ou flutuante; padrão 1
- [x] Decrementar variável: inteiro ou flutuante; padrão 1
- [x] Acrescentar à variável de texto: valor obrigatório ao final
- [x] Acrescentar à variável de matriz: valor vira o último item
- [x] Obter valor: função variables() ou conteúdo dinâmico com o nome da variável
- [x] Limite: 250 variáveis por fluxo

## Data e hora

Fontes: https://learn.microsoft.com/en-us/power-automate/convert-time-zone , https://learn.microsoft.com/en-us/power-automate/date-time-values , https://learn.microsoft.com/en-us/azure/connectors/connectors-native-delay , https://learn.microsoft.com/en-us/power-automate/limits-and-config
- [x] Converter fuso horário: hora base, fuso de origem, fuso de destino e formato opcional
- [x] Atraso (Delay): quantidade e unidade (segundo, minuto, hora, dia, semana, mês)
- [x] Atrasar até (Delay until): carimbo YYYY-MM-DDThh:mm:ssZ
- [x] Atraso mínimo: 1 segundo (5 no perfil baixo)
- [x] Formatos padrão de um caractere: por exemplo g (geral curto) e D (data longa)
- [x] Formatos personalizados: por exemplo dd/MM/yyyy HH:mm e hh:mm tt

## HTTP e resposta

Fontes: https://learn.microsoft.com/en-us/azure/logic-apps/logic-apps-workflow-actions-triggers , https://learn.microsoft.com/en-us/azure/connectors/connectors-native-http , https://learn.microsoft.com/en-us/power-automate/limits-and-config , https://learn.microsoft.com/en-us/power-automate/guidance/coding-guidelines/asychronous-flow-pattern
- 2ª fase HTTP: GET, PUT, POST, PATCH ou DELETE com URI (chamada externa)
- 2ª fase Cabeçalhos HTTP: pares chave/valor (chamada externa)
- 2ª fase Parâmetros de consulta HTTP: pares chave/valor (chamada externa)
- 2ª fase Corpo HTTP: JSON, texto, multipart/form-data ou x-www-form-urlencoded (chamada externa)
- 2ª fase Autenticação HTTP: tipo escolhido no campo Autenticação (chamada externa)
- 2ª fase Padrão assíncrono: acompanha resposta 202 até concluir; pode ser desligado (chamada externa)
- 2ª fase Resposta (Response): código 2xx, 4xx ou 5xx, cabeçalhos e corpo; só com gatilho HTTP, fora de laços e ramos paralelos (servidor de entrada)
- 2ª fase Resposta assíncrona: devolve 202 imediatamente (servidor de entrada)
- 2ª fase Tempo de solicitação síncrona: 120 segundos, entrada e saída (chamada externa)
- 2ª fase Tamanho de mensagem: 100 MB; 1 GB com divisão em partes (chamada externa)

## Aprovações

Fontes: https://learn.microsoft.com/en-us/power-automate/get-started-approvals , https://learn.microsoft.com/en-us/connectors/approvals/ , https://learn.microsoft.com/en-us/power-automate/approve-reject-requests , https://learn.microsoft.com/en-us/power-automate/approvals-howto , https://learn.microsoft.com/en-us/power-automate/modern-approvals , https://learn.microsoft.com/en-us/power-automate/approval-attachments , https://learn.microsoft.com/en-us/power-automate/create-approval-response-options , https://learn.microsoft.com/en-us/power-automate/group-approvals , https://learn.microsoft.com/en-us/power-automate/approvals-markdown-support , https://learn.microsoft.com/en-us/power-automate/approvals-known-issues , https://learn.microsoft.com/en-us/power-automate/teams/manage-approvals-app
- [x] Iniciar e aguardar uma aprovação: pausa o fluxo até a resposta
- [x] Criar uma aprovação: envia sem esperar
- [x] Aguardar uma aprovação: espera pelo ID criado antes
- [x] Iniciar e aguardar aprovação de texto: aprovador aceita ou altera texto sugerido
- [x] Tipo Aprovar/Rejeitar, todos devem aprovar: uma rejeição encerra
- [x] Tipo Aprovar/Rejeitar, primeiro a responder
- [x] Tipo Respostas personalizadas, aguardar todas
- [x] Tipo Respostas personalizadas, aguardar uma
- [x] Opções de resposta personalizadas: lista livre; e-mail do Outlook mostra até 5
- [x] Campos da solicitação: título, atribuído a, detalhes, link do item, descrição do link e solicitante
- [x] Anexos na aprovação: nome com extensão e conteúdo binário
- [x] Markdown nos detalhes: títulos, listas, tabelas, links e ênfase; imagens não
- 2ª fase Habilitar notificações: liga ou desliga avisos (e-mail e Teams)
- [x] Habilitar reatribuição: permite passar a outra pessoa
- [x] Saídas da aprovação: resultado, comentários, respondente e datas
- [x] Central de aprovações, Recebidas: lista de pendências
- [x] Central de aprovações, Enviadas: lista das criadas
- [x] Aprovar ou rejeitar com comentário: na central ou no e-mail
- [x] Reatribuir aprovação: menu do item
- [x] Cancelar aprovação enviada: aba Enviadas
- [x] Aprovação sequencial: uma etapa após a outra
- [x] Aprovação paralela: ramos independentes
- 2ª fase Aprovação para grupo: resposta de um membro vale pelo grupo (diretório)
- 2ª fase Aprovação para convidado externo (diretório)
- [x] Aprovação longa: dois fluxos (criar e reagir à resposta) acima de 30 dias
- 2ª fase Idioma da aprovação: segue o idioma do destinatário (conta online)
- 2ª fase Criar, aprovar e cancelar pelo aplicativo Aprovações do Teams (Teams)

## Arquivos

Fontes: https://learn.microsoft.com/en-us/connectors/filesystem/ , https://learn.microsoft.com/en-us/connectors/onedriveforbusiness/
- [x] Sistema de Arquivos, Acrescentar ao arquivo
- [x] Sistema de Arquivos, Copiar arquivo
- [x] Sistema de Arquivos, Criar arquivo: substitui se já existir
- [x] Sistema de Arquivos, Excluir arquivo
- [x] Sistema de Arquivos, Extrair arquivo compactado para pasta: por exemplo .zip
- [x] Sistema de Arquivos, Obter conteúdo do arquivo: por identificador
- [x] Sistema de Arquivos, Obter conteúdo usando caminho
- [x] Sistema de Arquivos, Obter metadados do arquivo: por identificador
- [x] Sistema de Arquivos, Obter metadados usando caminho
- [x] Sistema de Arquivos, Listar arquivos na pasta: arquivos e subpastas
- [x] Sistema de Arquivos, Listar arquivos na pasta raiz
- [x] Sistema de Arquivos, Renomear arquivo
- [x] Sistema de Arquivos, Atualizar arquivo
- [x] Gatilho do Sistema de Arquivos, quando um arquivo é criado (só propriedades): ignora subpastas
- [x] Gatilho do Sistema de Arquivos, quando um arquivo é adicionado ou modificado (só propriedades): ignora subpastas
- 2ª fase OneDrive, Converter arquivo: por identificador ou por caminho (OneDrive)
- 2ª fase OneDrive, Copiar arquivo: por identificador ou por caminho (OneDrive)
- 2ª fase OneDrive, Criar arquivo (OneDrive)
- 2ª fase OneDrive, Criar link de compartilhamento: por identificador ou por caminho (OneDrive)
- 2ª fase OneDrive, Excluir arquivo (OneDrive)
- 2ª fase OneDrive, Extrair arquivo compactado para pasta: até 50 MB e 100 arquivos (OneDrive)
- 2ª fase OneDrive, Localizar arquivos na pasta: pesquisa ou padrão de nome; também por caminho (OneDrive)
- 2ª fase OneDrive, Obter conteúdo do arquivo: por identificador ou caminho (OneDrive)
- 2ª fase OneDrive, Obter metadados do arquivo: por identificador ou caminho (OneDrive)
- 2ª fase OneDrive, Obter miniatura: válida por 6 horas (OneDrive)
- 2ª fase OneDrive, Listar arquivos na pasta ou na raiz (OneDrive)
- 2ª fase OneDrive, Mover ou renomear arquivo: por identificador ou caminho (OneDrive)
- 2ª fase OneDrive, Atualizar arquivo (OneDrive)
- 2ª fase OneDrive, Carregar arquivo de URL (OneDrive)
- 2ª fase Gatilho OneDrive, quando um arquivo é criado: com conteúdo (até 50 MB) ou só propriedades (OneDrive)
- 2ª fase Gatilho OneDrive, quando um arquivo é modificado: com conteúdo (até 50 MB) ou só propriedades (OneDrive)

## Tabelas do Excel

Fonte: https://learn.microsoft.com/en-us/connectors/excelonlinebusiness/
- [x] Adicionar uma coluna de chave a uma tabela: entra à direita
- [x] Adicionar uma linha a uma tabela
- [x] Criar tabela
- [x] Criar planilha
- [x] Excluir uma linha: por coluna-chave; só a primeira correspondência
- [x] Obter uma linha: por coluna-chave
- [x] Atualizar uma linha: campos em branco ficam como estão; só a primeira correspondência
- [x] Obter tabelas
- [x] Obter planilhas
- [x] Listar linhas presentes em uma tabela: 256 por padrão; paginação para mais
- [x] Listar linhas, filtro: eq, ne, contains, startswith, endswith; um por coluna
- [x] Listar linhas, ordenar: uma coluna
- [x] Listar linhas, quantidade superior e ignorar
- [x] Listar linhas, selecionar colunas: até 500
- [x] Listar linhas, formato de data e hora
- [x] Listar comentários da pasta de trabalho
- [x] Obter um comentário da pasta de trabalho
- [x] Responder a comentário da pasta de trabalho
- 2ª fase Executar script do Office: ações listadas como preteridas; 3 chamadas por 10 s e 1.600 por dia (Excel Online)

## Tabelas do Dataverse

Fontes: https://learn.microsoft.com/en-us/connectors/commondataserviceforapps/ , https://learn.microsoft.com/en-us/power-automate/dataverse/list-rows , https://learn.microsoft.com/en-us/power-automate/dataverse/create-update-delete-trigger
- [x] Adicionar uma nova linha
- [x] Atualizar uma linha
- [x] Upsert de linha: atualiza ou cria
- [x] Excluir uma linha
- [x] Obter uma linha por ID
- [x] Listar linhas: até 5.000 por página; paginação até 100.000
- [x] Listar linhas, selecionar colunas
- [x] Listar linhas, filtrar linhas (OData)
- [x] Listar linhas, ordenar por: asc ou desc
- [x] Listar linhas, expandir consulta: traz tabelas relacionadas
- [x] Listar linhas, contagem de linhas
- [x] Listar linhas, consulta FetchXML
- [x] Listar linhas, token de salto
- [x] Pesquisar linhas (prévia)
- [x] Relacionar linhas
- [x] Desfazer relação de linhas
- [x] Baixar arquivo ou imagem
- [x] Carregar arquivo ou imagem
- [x] Executar ação associada
- 2ª fase Executar ação não associada (Dataverse)
- [x] Executar solicitação de changeset: grupo tudo ou nada
- 2ª fase Executar operação em segundo plano (prévia) (Dataverse)
- 2ª fase Modelos semânticos: criar, listar, excluir e perguntar em linguagem natural (Dataverse)
- 2ª fase Variantes "do ambiente selecionado" das ações de linha (Dataverse)
- [x] Gatilho, quando uma linha é adicionada, modificada ou excluída: tipo de alteração, tabela e escopo
- 2ª fase Gatilho, quando uma ação é executada (Dataverse)

## Listas e bibliotecas do SharePoint

Fonte: https://learn.microsoft.com/en-us/connectors/sharepointonline/
- 2ª fase Criar item (SharePoint)
- 2ª fase Obter item (SharePoint)
- 2ª fase Obter itens (SharePoint)
- 2ª fase Atualizar item (SharePoint)
- 2ª fase Excluir item (SharePoint)
- 2ª fase Adicionar anexo (SharePoint)
- 2ª fase Obter anexos (SharePoint)
- 2ª fase Obter conteúdo do anexo (SharePoint)
- 2ª fase Excluir anexo (SharePoint)
- 2ª fase Obter listas, bibliotecas e exibições (SharePoint)
- 2ª fase Obter alterações de item ou arquivo: exige controle de versão (SharePoint)
- 2ª fase Criar, atualizar e excluir arquivo (SharePoint)
- 2ª fase Obter conteúdo, metadados, propriedades e miniatura de arquivo (SharePoint)
- 2ª fase Obter arquivos (só propriedades) (SharePoint)
- 2ª fase Atualizar propriedades do arquivo (SharePoint)
- 2ª fase Copiar ou mover arquivo (SharePoint)
- 2ª fase Copiar ou mover pasta (SharePoint)
- 2ª fase Criar nova pasta (SharePoint)
- 2ª fase Listar pasta e pasta raiz (SharePoint)
- 2ª fase Extrair pasta: de arquivo .zip (SharePoint)
- 2ª fase Obter metadados da pasta (SharePoint)
- 2ª fase Fazer check-out, check-in ou descartar check-out (SharePoint)
- 2ª fase Criar conjunto de documentos (SharePoint)
- 2ª fase Criar link de compartilhamento (SharePoint)
- 2ª fase Conceder acesso ou parar de compartilhar (SharePoint)
- 2ª fase Definir status de aprovação de conteúdo (SharePoint)
- 2ª fase Criar solicitação de aprovação para item ou arquivo (SharePoint)
- 2ª fase Resolver pessoa (SharePoint)
- 2ª fase Enviar solicitação HTTP ao SharePoint (SharePoint)
- 2ª fase Sites hub: ingressar, aprovar, cancelar ou marcar pendente (SharePoint)
- 2ª fase Gerar documento a partir de modelo ou formulário (SharePoint)
- 2ª fase Obter metadados de formulário (SharePoint)
- 2ª fase Gatilho, item criado (SharePoint)
- 2ª fase Gatilho, item criado ou modificado (SharePoint)
- 2ª fase Gatilho, item ou arquivo modificado (SharePoint)
- 2ª fase Gatilho, item excluído (SharePoint)
- 2ª fase Gatilho, arquivo criado (só propriedades) (SharePoint)
- 2ª fase Gatilho, arquivo criado ou modificado (só propriedades) (SharePoint)
- 2ª fase Gatilho, arquivo excluído (SharePoint)
- 2ª fase Gatilho, arquivo classificado por modelo (SharePoint)
- 2ª fase Gatilho, formulário enviado (SharePoint)
- 2ª fase Gatilho, resumo recorrente de atualizações (prévia) (SharePoint)

## E-mail, calendário e contatos do Outlook

Fonte: https://learn.microsoft.com/en-us/connectors/office365/
- 2ª fase Enviar e-mail (V2) (e-mail)
- 2ª fase Enviar e-mail de caixa compartilhada (V2) (e-mail)
- 2ª fase Enviar e-mail com opções: aguarda a escolha do destinatário (e-mail)
- 2ª fase Enviar e-mail de aprovação: aguarda resposta (e-mail)
- 2ª fase Criar, atualizar e enviar rascunho (e-mail)
- 2ª fase Responder e-mail (V3) (e-mail)
- 2ª fase Encaminhar e-mail (V2) (e-mail)
- 2ª fase Obter e-mail (V2) e e-mails (V3) (e-mail)
- 2ª fase Obter anexo (V2) (e-mail)
- 2ª fase Exportar e-mail (V2): formato EML (e-mail)
- 2ª fase Mover e-mail (V2) (e-mail)
- 2ª fase Excluir e-mail (V2) (e-mail)
- 2ª fase Marcar como lido ou não lido (V3) (e-mail)
- 2ª fase Sinalizar e-mail (V2) (e-mail)
- 2ª fase Atribuir categoria: a um ou vários e-mails (e-mail)
- 2ª fase Respostas automáticas (V2) e dicas de correio (e-mail)
- 2ª fase Criar evento (V4) (calendário)
- 2ª fase Obter evento (V3), eventos (V4) e exibição de calendário (V3) (calendário)
- 2ª fase Atualizar evento (V4) (calendário)
- 2ª fase Excluir evento (V2) (calendário)
- 2ª fase Responder a convite (V2) (calendário)
- 2ª fase Encontrar horários de reunião (V2) (calendário)
- 2ª fase Obter calendários, salas e listas de salas (V2) (calendário)
- 2ª fase Contatos: criar, obter, listar, atualizar, excluir e trocar foto (menos de 4 MB) (contatos)
- 2ª fase Enviar solicitação HTTP ao Microsoft Graph (e-mail)
- 2ª fase Gatilho, novo e-mail (V3): filtros por pasta, para, cc, de, importância, anexos e assunto (e-mail)
- 2ª fase Gatilho, novo e-mail em caixa compartilhada (V2) (e-mail)
- 2ª fase Gatilho, novo e-mail que me menciona (V3) (e-mail)
- 2ª fase Gatilho, e-mail sinalizado (V3) (e-mail)
- 2ª fase Gatilho, evento criado, modificado ou adicionado/atualizado/excluído (V3) (calendário)
- 2ª fase Gatilho, evento prestes a começar (V3) (calendário)

## Teams

Fontes: https://learn.microsoft.com/en-us/connectors/teams/ , https://learn.microsoft.com/en-us/power-automate/teams/teams-app-create
- 2ª fase Postar mensagem em chat ou canal (Teams)
- 2ª fase Postar mensagem para mim (Teams)
- 2ª fase Responder com mensagem em canal (Teams)
- 2ª fase Postar cartão em chat ou canal (Teams)
- 2ª fase Postar cartão adaptável e aguardar resposta (Teams)
- 2ª fase Responder com cartão adaptável ou atualizar cartão (Teams)
- 2ª fase Postar escolha de opções a um usuário e esperar (Teams)
- 2ª fase Postar notificação no feed (Teams)
- 2ª fase Equipes, canais, chats, marcas e seções: criar, listar, alterar e gerenciar membros (Teams)
- 2ª fase Reuniões e chamadas: criar reunião, obter dados, gravações, transcrições e insights (Teams)
- 2ª fase Obter mensagens e tokens de menção (Teams)
- 2ª fase Enviar solicitação HTTP do Microsoft Graph (Teams)
- 2ª fase Gatilho, solicitação de webhook do Teams recebida (Teams)
- 2ª fase Gatilhos de mensagem: nova em canal, em chat, com menção, com palavra-chave ou reação (Teams)
- 2ª fase Gatilhos de equipe e chamada: membro entra ou sai, participante, gravação e transcrição disponíveis (Teams)
- 2ª fase Criar fluxo por modelo no aplicativo Fluxos de Trabalho (Teams)
- 2ª fase Criar fluxo pelo menu de uma mensagem (Teams)

## Configurações de ação e tratamento de erros

Fontes: https://learn.microsoft.com/en-us/power-automate/flows-designer , https://learn.microsoft.com/en-us/power-automate/limits-and-config , https://learn.microsoft.com/en-us/azure/logic-apps/error-exception-handling , https://learn.microsoft.com/en-us/azure/logic-apps/logic-apps-workflow-actions-triggers , https://learn.microsoft.com/en-us/power-automate/guidance/coding-guidelines/error-handling , https://learn.microsoft.com/en-us/power-automate/how-tos-use-sensitive-input , https://learn.microsoft.com/en-us/power-automate/dataverse/list-rows
- [x] Tempo limite da ação: duração máxima para novas tentativas e resposta assíncrona
- [x] Nova tentativa, Padrão: exponencial; 2 tentativas no perfil baixo, até 12 no médio e alto
- [x] Nova tentativa, Nenhuma: não reenvia
- [x] Nova tentativa, Intervalo exponencial: intervalo aleatório crescente, com mínimo e máximo
- [x] Nova tentativa, Intervalo fixo: espera constante
- [x] Limites de nova tentativa: até 90 vezes, de 5 segundos a 1 dia
- [x] Erros que disparam nova tentativa: 408, 429, 5xx e falha de conexão
- [x] Entradas seguras: esconde entradas no histórico; mostra cadeado na ação
- [x] Saídas seguras: esconde saídas no histórico
- [x] Paginação: limite configurável de itens, até 100.000
- [x] Propriedades rastreadas: pares chave/valor, até 16.000 caracteres
- 2ª fase Transferência em partes: envia conteúdo grande dividido (conector externo)
- [x] Padrão Try/Catch/Finally: escopos ligados por Executar após
- [x] Obter erro do escopo: função result() com Filtrar matriz
- [x] Dados da execução atual: função workflow()
- [x] Link da execução: montado com Compor para usar em aviso ou registro
- [x] Falha em cascata: ação dependente é marcada como falha sem rodar

## Teste e verificação

Fontes: https://learn.microsoft.com/en-us/power-automate/error-checker , https://learn.microsoft.com/en-us/power-automate/guidance/coding-guidelines/test-cloud-flows , https://learn.microsoft.com/en-us/power-automate/see-a-flow-run , https://learn.microsoft.com/en-us/power-automate/flows-designer
- [x] Verificador de fluxo: painel com seções de erros e avisos por ação
- [x] Ponto vermelho no verificador: indica problema (clássico)
- [x] Ir à ação com erro: clicar no item do painel
- [x] Abertura automática ao salvar com problemas
- [x] Testar manualmente: executar a ação que dispara
- [x] Testar automaticamente: repetir com dados de uma execução recente; exige um teste manual anterior
- [x] Resultado por etapa: marca de êxito e segundos gastos
- [x] Resultado estático: ação devolve dados simulados sem rodar; ícone de béquer
- [x] Configurar resultado estático: status, código, cabeçalhos e corpo; modo JSON no clássico
- [x] Mostrar saídas brutas: copia o corpo de uma execução

## Histórico, reenvio e cancelamento

Fontes: https://learn.microsoft.com/en-us/power-automate/fix-flow-failures , https://learn.microsoft.com/en-us/power-automate/how-tos-bulk-resubmit , https://learn.microsoft.com/en-us/power-automate/see-a-flow-run , https://learn.microsoft.com/en-us/power-automate/limits-and-config , https://learn.microsoft.com/en-us/power-automate/dataverse/cloud-flow-run-metadata
- [x] Histórico de 28 dias: início, duração e status na página do fluxo
- [x] Todas as execuções: lista completa em página própria
- [x] Editar colunas do histórico: mostra saídas do gatilho
- [x] Abrir execução: status, entradas, saídas e duração de cada etapa
- [x] Detalhe do erro: etapa com ícone vermelho e painel com a correção
- [x] Reenviar execução: repete com os mesmos dados do gatilho
- [x] Reenviar em lote: até 20 por vez
- 2ª fase Reenvio de gatilho instantâneo por outros usuários: configuração do administrador (administração)
- [x] Cancelar execução: uma ou até 20 selecionadas
- [x] Cancelar todas as execuções: em segundo plano, até 24 horas, com opção de desligar o fluxo
- [x] Estados: Em execução, Aguardando, Cancelando, Cancelado, Êxito e Falha
- [ ] Duração máxima da execução: 30 dias
- [x] Retenção do histórico: 30 dias no armazenamento
- 2ª fase Histórico no Dataverse: tabela FlowRun com retenção padrão de 28 dias, 14, 7 ou desativada (Dataverse)

## Notificações

Fontes: https://learn.microsoft.com/en-us/power-automate/understand-flow-failure-notifications , https://learn.microsoft.com/en-us/power-automate/fix-flow-failures , https://learn.microsoft.com/en-us/connectors/flowpush/
- [x] Alerta por falha de execução: só com correção conhecida; pausa de 28 dias por fluxo
- [x] Resumo semanal de falhas
- 2ª fase E-mail com dicas de reparo: hora, o que houve, como corrigir e quantidade de falhas (e-mail)
- [x] Desligar dicas de reparo: menu de propriedades do fluxo
- 2ª fase Enviar notificação por celular: ação preterida com o fim do aplicativo em 31/08/2026 (push)
- 2ª fase Enviar notificação por e-mail do conector Notificações: ação preterida (e-mail)

## Análise, monitoramento e economia

Fontes: https://learn.microsoft.com/en-us/power-automate/guidance/coding-guidelines/monitoring-and-alerting , https://learn.microsoft.com/en-us/power-automate/automation-center-overview , https://learn.microsoft.com/en-us/power-automate/automation-center-recommendations , https://learn.microsoft.com/en-us/power-automate/automation-center-process-map , https://learn.microsoft.com/en-us/power-automate/savings , https://learn.microsoft.com/en-us/power-automate/operator-role
- [x] Análise do fluxo: execuções, sucesso e falha, na página de detalhes; atualiza a cada 24 horas
- [x] Gráfico de ações: uso diário de ações do fluxo
- 2ª fase Análise por ambiente: execuções, uso, erros, conectores e compartilhamento (administração)
- 2ª fase Application Insights: telemetria de execuções, gatilhos e ações (Azure)
- [x] Centro de automação, Visão geral: fluxos de nível superior, total de execuções e taxa de erro
- [x] Centro de automação, Histórico de execuções: lista hierárquica com fluxos filhos
- [x] Centro de automação, Execuções atuais da área de trabalho: em execução e na fila, com atualização automática
- [x] Centro de automação, Filas de trabalho: distribuição, SLA e itens
- 2ª fase Centro de automação, Máquinas: status e avisos (máquinas registradas)
- [x] Centro de automação, Erros: mais comuns nos últimos 7 dias, com outro período opcional
- 2ª fase Centro de automação, Atividade do AI Builder (nuvem)
- 2ª fase Centro de automação, Utilização de capacidade (licenças)
- [x] Recomendações: cartões por tipo (erro, aviso, informação) e categoria, com histórico
- [x] Mapa do processo, criar: a partir de uma execução ou da aba própria
- [x] Mapa do processo, exibição Execuções: caminho e status de uma execução
- [x] Mapa do processo, exibição Visão geral: todos os caminhos
- [x] Mapa do processo, Insights (prévia): execuções, falhas, duração média e MTBF
- [x] Mapa do processo, renomear ou excluir
- [x] Mostrar ou ocultar colunas da lista de execuções
- [x] Regra de economia de tempo: tempo manual por execução com êxito
- [x] Regra de economia de dinheiro: por hora ou valor por execução
- [x] Tendência de economia: cartão na página do fluxo
- 2ª fase Função Operador: vê execuções e exporta logs sem editar fluxos (multiusuário)

## Compartilhamento e propriedade

Fontes: https://learn.microsoft.com/en-us/power-automate/create-team-flows , https://learn.microsoft.com/en-us/power-automate/change-cloud-flow-owner , https://learn.microsoft.com/en-us/power-automate/flow-groups , https://learn.microsoft.com/en-us/power-automate/associate-flow-to-app
- 2ª fase Adicionar proprietário: pessoa ou grupo com edição total (multiusuário)
- 2ª fase Adicionar lista do SharePoint como coproprietária (SharePoint)
- 2ª fase Remover proprietário (multiusuário)
- 2ª fase Permissão só execução: para fluxos instantâneos (multiusuário)
- 2ª fase Conexão fornecida por quem executa ou incorporada no fluxo (multiusuário)
- 2ª fase Enviar uma cópia: destinatário recebe como modelo independente (multiusuário)
- 2ª fase Trocar proprietário principal: fluxo em solução (multiusuário)
- 2ª fase Proprietário por entidade de serviço (diretório)
- [x] Conexões incorporadas e outras: lista na página do fluxo
- 2ª fase Grupo de fluxos: até 25 fluxos dividem 250.000 ações por dia (licenças)
- 2ª fase Associar fluxo a aplicativos: adicionar e remover associação (Power Apps)

## Soluções e variáveis de ambiente

Fontes: https://learn.microsoft.com/en-us/power-automate/overview-solution-flows , https://learn.microsoft.com/en-us/power-automate/create-flow-solution , https://learn.microsoft.com/en-us/power-automate/edit-solution-aware-flow , https://learn.microsoft.com/en-us/power-automate/export-flow-solution , https://learn.microsoft.com/en-us/power-automate/import-flow-solution , https://learn.microsoft.com/en-us/power-automate/environment-variables
- [x] Criar solução: nome de exibição, nome, fornecedor e versão
- 2ª fase Criar fornecedor (Dataverse)
- [x] Criar fluxo dentro da solução: automatizado, instantâneo ou agendado
- [x] Adicionar fluxo existente: do Dataverse ou de fora
- 2ª fase Adicionar fluxos em massa por PowerShell (administração)
- [x] Editar ou desligar fluxo pela solução
- [x] Cartão Soluções no fluxo: lista onde ele é usado
- [x] Salvar como: duplica o fluxo com outro nome
- [x] Exportar solução não gerenciada
- [x] Importar solução: restaura o estado ligado ou desligado de origem
- 2ª fase Referências de conexão: separam a conexão do fluxo (Dataverse)
- [x] Criar variável de ambiente: valor reutilizável entre fluxos
- [x] Usar variável de ambiente: pelo conteúdo dinâmico
- [x] Trocar valor da variável na importação
- 2ª fase Verificador de soluções: análise com resultado por solução (serviço)

## Conexões e gateways

Fontes: https://learn.microsoft.com/en-us/power-automate/add-manage-connections , https://learn.microsoft.com/en-us/power-automate/gateway-manage , https://learn.microsoft.com/en-us/power-automate/fix-flow-failures
- 2ª fase Nova conexão: lista com pesquisa e credenciais (serviço externo)
- 2ª fase Corrigir conexão: refaz a autenticação (serviço externo)
- 2ª fase Excluir conexão (serviço externo)
- [x] Detalhes da conexão: status e data de criação
- [x] Fluxos que usam a conexão
- 2ª fase Aplicativos que usam a conexão (Power Apps)
- 2ª fase Conexão por gateway local (gateway)
- 2ª fase Cluster de gateways: alta disponibilidade e distribuição de carga (gateway)

## Conectores personalizados

Fontes: https://learn.microsoft.com/en-us/connectors/custom-connectors/define-blank , https://learn.microsoft.com/en-us/connectors/custom-connectors/define-openapi-definition , https://learn.microsoft.com/en-us/connectors/custom-connectors/write-code , https://learn.microsoft.com/en-us/connectors/custom-connectors/test-connection , https://learn.microsoft.com/en-us/connectors/custom-connectors/create-polling-trigger , https://learn.microsoft.com/en-us/connectors/custom-connectors/create-webhook-trigger , https://learn.microsoft.com/en-us/connectors/custom-connectors/share , https://learn.microsoft.com/en-us/connectors/custom-connectors/validate-custom-connector , https://learn.microsoft.com/en-us/power-automate/limits-and-config
- [x] Criar do zero: assistente em etapas
- [x] Importar arquivo OpenAPI
- [x] Importar coleção do Postman
- [x] Geral: ícone PNG ou JPG menor que 1 MB, cor, descrição, esquema, host e URL base
- [x] Segurança: chave de API, autenticação básica ou OAuth, por exemplo
- [x] Definição, ações: solicitação, parâmetros e resposta
- 2ª fase Definição, gatilho por sondagem (API externa)
- 2ª fase Definição, gatilho por webhook (API externa)
- [x] Definição, referências reutilizáveis
- [x] Código personalizado: classe Script em C# com ExecuteAsync, .NET Standard 2.0
- 2ª fase Testar: criar conexão e chamar a operação (API externa)
- 2ª fase Testar conexão: operação que valida as credenciais (API externa)
- [x] Baixar definição OpenAPI
- 2ª fase Compartilhar conector (multiusuário)
- 2ª fase Validar pelo verificador de soluções (serviço)
- [x] Limites: 50 conectores por usuário e 500 solicitações por minuto por conexão

## Fluxos filhos

Fonte: https://learn.microsoft.com/en-us/power-automate/create-child-flows
- [x] Executar um fluxo filho: ação que lista fluxos da solução com gatilho manual
- [x] Entradas do fluxo filho: definidas no gatilho manual
- [x] Responder a um aplicativo ou fluxo: devolve saídas nomeadas
- [x] Resposta HTTP como retorno alternativo
- [x] Conexões incorporadas obrigatórias no filho
- [~] Pai espera o filho: até 30 dias, ou 1 ano só com ações internas e Dataverse — sem teste de espera longa
- [x] Vínculo mantido ao exportar pai e filho juntos

## Fluxos do processo empresarial

Fontes: https://learn.microsoft.com/en-us/power-automate/business-process-flows-overview , https://learn.microsoft.com/en-us/power-automate/create-business-process-flow , https://learn.microsoft.com/en-us/power-automate/enhance-business-process-flows-branching , https://learn.microsoft.com/en-us/power-automate/create-instant-flows , https://learn.microsoft.com/en-us/power-automate/bpf-add-on-demand-workflow
- [x] Criar processo: nome, nome lógico e tabela, dentro de uma solução
- [x] Estágios: nome, tabela e categoria; até 30 por processo
- [x] Etapas: colunas a preencher; até 30 por estágio
- [x] Várias tabelas no processo: até 5
- [x] Ramificação por condição: regra com E ou OU, não os dois juntos
- [x] Profundidade de ramos: uma página diz 10 níveis e outra diz 5
- [x] Próximo estágio, Estágio anterior e Definir estágio ativo
- [x] Etapa de ação: botão que chama ação ou fluxo sob demanda
- [x] Etapa de fluxo: executa fluxo instantâneo no estágio (prévia)
- [x] Fluxo de trabalho por estágio: na entrada ou na saída
- [x] Ordem dos processos: define qual vale para novas linhas
- 2ª fase Funções de segurança por processo (multiusuário)
- [x] Ativar processo: até 10 ativos por tabela
- [x] Processos simultâneos na mesma linha: alternar entre eles
- [x] Uso offline: em aplicativo habilitado e com uma tabela

## Copilot, ações generativas e AI Builder

Fontes: https://learn.microsoft.com/en-us/power-automate/copilot-overview , https://learn.microsoft.com/en-us/power-automate/expressions-copilot , https://learn.microsoft.com/en-us/power-automate/generative-actions-overview , https://learn.microsoft.com/en-us/power-automate/call-copilot-studio-agent , https://learn.microsoft.com/en-us/power-automate/power-automate-plugin-external-tools , https://learn.microsoft.com/en-us/power-automate/use-ai-builder , https://learn.microsoft.com/en-us/power-platform/important-changes-coming
- 2ª fase Painel Copilot no designer: retirado em 30/11/2026 (IA na nuvem)
- [~] Descrever para criar fluxo: retirado em 30/11/2026 — IA local; o teste aceita resultado ou erro claro
- [x] Criar expressão por linguagem natural (prévia)
- [x] Atualizar expressão existente por pedido (prévia)
- [x] Corrigir expressão inválida por botão (prévia)
- [x] Ação generativa (prévia): descreve a intenção e a IA escolhe as ações
- [x] Ação generativa, sugestões: aceitar ou rejeitar entradas, saídas e conectores
- [x] Ação generativa, referências: até 3 documentos do Word com menos de 10 MB
- [x] Ação generativa, limite de entrada: 2.500 caracteres
- [x] Chamar agente do Copilot Studio: Executar agente e aguardar
- [x] Plugin para assistentes de IA: cria e edita fluxos em linguagem natural
- 2ª fase Copilot do centro de automação: perguntas sobre execuções e filas (IA na nuvem)
- [x] AI Builder: criar e usar modelos de IA pelo menu

## Mineração de processos e de tarefas

Fontes: https://learn.microsoft.com/en-us/power-automate/process-mining-overview , https://learn.microsoft.com/en-us/power-automate/process-mining-visualize , https://learn.microsoft.com/en-us/power-automate/process-mining-studio-overview , https://learn.microsoft.com/en-us/power-automate/process-mining-studio-tiles-overview , https://learn.microsoft.com/en-us/power-automate/process-mining-studio-filtering-overview , https://learn.microsoft.com/en-us/power-automate/task-mining-overview
- [x] Criar processo a partir de registro de eventos
- [x] Transformar e mapear dados
- [x] Editar e atualizar processo
- 2ª fase Compartilhar processo (multiusuário)
- [x] Mapa do processo: camadas de frequência, desempenho e retrabalho
- [x] Indicadores: duração mediana e média, laços, retrabalho e recursos
- [x] Análise de variantes: aba própria do painel
- [x] Abas de painel: criar e gerenciar
- [x] Editar layout: adicionar, mover, redimensionar e personalizar cartões
- [x] Cartões: indicador, rosca, mapa, barras verticais, barras horizontais, linhas, grade estatística e DNA de variantes
- [x] Filtros persistentes: definidos no painel
- [x] Filtros temporários: período, atributo, variante e conexão
- [x] Atualizar dados: botão com data da última atualização
- 2ª fase Usar espaço de trabalho próprio do Power BI ou do Fabric (prévia) (serviço)
- [x] Mineração de tarefas: grava passos do usuário na área de trabalho e gera mapa

## Celular

Fonte: https://learn.microsoft.com/en-us/power-platform/important-changes-coming
- 2ª fase Aplicativo Power Automate para iOS e Android: preterido em 31/08/2026 e removido das lojas (aplicativo móvel)
- 2ª fase Widget de execução na tela inicial: sem substituto direto (aplicativo móvel)
- 2ª fase Notificação push em falha: substituir por ação de Teams ou e-mail com Executar após (push)

## Atalhos do designer de nuvem

Fonte: https://learn.microsoft.com/en-us/power-automate/flows-designer
- [x] Ctrl+C: copia a ação selecionada
- [x] Ctrl+V: cola a ação
- [x] "/" em um campo: abre conteúdo dinâmico e expressões

## Funções de expressão: texto

Fonte: https://learn.microsoft.com/en-us/azure/logic-apps/workflow-definition-language-functions-reference
- [x] chunk(texto ou matriz, tamanho): parte em pedaços iguais
- [x] concat(t1, t2, ...): junta textos
- [x] endsWith(texto, busca): testa o final
- [x] formatNumber(número, formato, localidade?): número em texto formatado
- [x] guid(): gera identificador único
- [x] indexOf(texto, busca): posição da primeira ocorrência, sem diferenciar maiúsculas
- [x] isFloat(texto, localidade?): testa se é número decimal
- [x] isInt(texto): testa se é inteiro
- [x] lastIndexOf(texto, busca): posição da última ocorrência
- [x] length(texto ou matriz): quantidade de itens ou caracteres
- [x] nthIndexOf(texto, busca, ocorrência): posição da enésima ocorrência
- [x] replace(texto, antigo, novo): troca trecho, diferenciando maiúsculas
- [x] slice(texto, início, fim?): trecho por posições inicial e final
- [x] split(texto, delimitador): texto em matriz
- [x] startsWith(texto, busca): testa o começo
- [x] substring(texto, início, comprimento): trecho por posição e tamanho
- [x] toLower(texto): minúsculas
- [x] toUpper(texto): maiúsculas
- [x] trim(texto): tira espaços das pontas
- [x] trimByteOrderMark(conteúdo): tira a marca BOM do início

## Funções de expressão: coleções

Fonte: https://learn.microsoft.com/en-us/azure/logic-apps/workflow-definition-language-functions-reference
- [x] contains(coleção, valor): testa se o item existe
- [x] empty(coleção): testa se está vazia
- [x] first(coleção): primeiro item
- [x] intersection(c1, c2, ...): itens em comum
- [x] item(): item atual dentro de ação repetida sobre matriz
- [x] join(coleção, delimitador): matriz em texto
- [x] last(coleção): último item
- [x] reverse(coleção): inverte a ordem
- [x] skip(coleção, n): descarta os n primeiros
- [x] sort(coleção, chave?): ordena
- [x] take(coleção, n): pega os n primeiros
- [x] union(c1, c2, ...): reúne todos os itens

## Funções de expressão: lógica

Fonte: https://learn.microsoft.com/en-us/azure/logic-apps/workflow-definition-language-functions-reference
- [x] and(e1, e2, ...): verdadeiro se todas forem
- [x] equals(a, b): testa equivalência
- [x] greater(a, b): a maior que b
- [x] greaterOrEquals(a, b): a maior ou igual a b
- [x] if(expressão, seVerdadeiro, seFalso): escolhe um valor
- [x] less(a, b): a menor que b
- [x] lessOrEquals(a, b): a menor ou igual a b
- [x] not(expressão): inverte
- [x] or(e1, e2, ...): verdadeiro se alguma for
- [x] strongEquals(v1, v2, ...): igualdade entre valores do mesmo tipo

## Funções de expressão: conversão

Fonte: https://learn.microsoft.com/en-us/azure/logic-apps/workflow-definition-language-functions-reference
- [x] array(valor): matriz com um item
- [x] base64(valor): codifica em base64
- [x] base64ToBinary(valor): base64 em binário
- [x] base64ToJson(valor): base64 em JSON
- [x] base64ToString(valor): base64 em texto
- [x] binary(valor): texto em binário base64
- [x] bool(valor): em booliano
- [x] createArray(o1, o2, ...): matriz com vários itens
- [x] dataUri(valor): texto em URI de dados
- [x] dataUriToBinary(valor): URI de dados em binário
- [x] dataUriToString(valor): URI de dados em texto
- [x] decimal(valor): texto em número decimal
- [x] decodeBase64(valor): obsoleta; usar base64ToString
- [x] decodeDataUri(valor): URI de dados em binário; preferir dataUriToBinary
- [x] decodeUriComponent(valor): desfaz caracteres de escape de URI
- [x] encodeBase64(valor): sinônimo de base64
- [x] encodeUriComponent(valor): codifica para URI; preferir uriComponent
- [x] float(valor, localidade?): texto em número flutuante
- [x] int(valor): texto em inteiro
- [x] json(valor): texto ou XML em JSON
- [x] parse(valor): obsoleta; usar json
- [x] string(valor): em texto
- [x] uriComponent(valor): codifica para URI
- [x] uriComponentToBinary(valor): componente de URI em binário
- [x] uriComponentToString(valor): componente de URI em texto
- [x] xml(valor): JSON em XML

## Funções de expressão: matemática

Fonte: https://learn.microsoft.com/en-us/azure/logic-apps/workflow-definition-language-functions-reference
- [x] add(a, b): soma
- [x] div(a, b): divisão
- [x] max(n1, n2, ... ou matriz): maior valor
- [x] min(n1, n2, ... ou matriz): menor valor
- [x] mod(a, b): resto da divisão
- [x] mul(a, b): multiplicação
- [x] pow(base, expoente): potência
- [x] rand(mínimo, máximo): inteiro aleatório; o máximo fica de fora
- [x] range(início, quantidade): matriz de inteiros em sequência
- [x] sub(a, b): subtração

## Funções de expressão: data e hora

Fonte: https://learn.microsoft.com/en-us/azure/logic-apps/workflow-definition-language-functions-reference
- [x] addDays(data, dias, formato?): soma dias
- [x] addHours(data, horas, formato?): soma horas
- [x] addMinutes(data, minutos, formato?): soma minutos
- [x] addSeconds(data, segundos, formato?): soma segundos
- [x] addToTime(data, intervalo, unidade, formato?): soma na unidade escolhida
- [x] convertFromUtc(data, fuso, formato?): de UTC para um fuso
- [x] convertTimeZone(data, origem, destino, formato?): entre fusos
- [x] convertToUtc(data, origem, formato?): de um fuso para UTC
- [x] dateDifference(início, fim): diferença como intervalo
- [x] dayOfMonth(data): dia do mês
- [x] dayOfWeek(data): dia da semana
- [x] dayOfYear(data): dia do ano
- [x] formatDateTime(data, formato?, localidade?): aplica formato
- [x] formatTimeSpan(intervalo, formato, localidade?): formata duração
- [x] getFutureTime(intervalo, unidade, formato?): agora mais um período
- [x] getPastTime(intervalo, unidade, formato?): agora menos um período
- [x] parseDateTime(texto, localidade?, formato?): texto em data
- [x] startOfDay(data, formato?): começo do dia
- [x] startOfHour(data, formato?): começo da hora
- [x] startOfMonth(data, formato?): começo do mês
- [x] subtractFromTime(data, intervalo, unidade, formato?): subtrai período
- [x] ticks(data): quantidade de tiques de 100 nanossegundos
- [x] utcNow(formato?): data e hora atuais em UTC

## Funções de expressão: fluxo, gatilho e ações

Fonte: https://learn.microsoft.com/en-us/azure/logic-apps/workflow-definition-language-functions-reference
- [x] action(): saída da ação atual
- [x] actions(nome): saída de outra ação
- [x] body(ação): corpo da saída da ação
- [x] formDataMultiValues(ação, chave): vários valores de formulário na saída
- [x] formDataValue(ação, chave): um valor de formulário na saída
- [x] items(laço): item atual do laço indicado
- [x] iterationIndexes(laço): número da volta em Fazer até
- 2ª fase listCallbackUrl(): URL de chamada do gatilho ou ação (endpoint público)
- [x] multipartBody(ação, índice): parte de saída multiparte
- [x] outputs(ação): saídas da ação
- [x] parameters(nome): valor de parâmetro da definição
- [x] result(escopo): resultados das ações de topo do escopo ou laço
- [x] trigger(): saída do gatilho
- [x] triggerBody(): corpo do gatilho
- [x] triggerFormDataMultiValues(chave): vários valores de formulário do gatilho
- [x] triggerFormDataValue(chave): um valor de formulário do gatilho
- [x] triggerMultipartBody(índice): parte do corpo multiparte do gatilho
- [x] triggerOutputs(): saídas do gatilho
- [x] variables(nome): valor da variável
- [x] workflow(): dados do fluxo e da execução

## Funções de expressão: URI

Fonte: https://learn.microsoft.com/en-us/azure/logic-apps/workflow-definition-language-functions-reference
- [x] uriHost(uri): servidor
- [x] uriPath(uri): caminho
- [x] uriPathAndQuery(uri): caminho e consulta
- [x] uriPort(uri): porta
- [x] uriQuery(uri): consulta
- [x] uriScheme(uri): esquema

## Funções de expressão: JSON e XML

Fonte: https://learn.microsoft.com/en-us/azure/logic-apps/workflow-definition-language-functions-reference
- [x] addProperty(objeto, propriedade, valor): acrescenta propriedade
- [x] coalesce(o1, o2, ...): primeiro valor não nulo
- [x] decodeXmlName(nome): decodifica nome de elemento XML
- [x] decodeXmlValue(valor): decodifica valor XML
- [x] encodeXmlName(nome): codifica nome de elemento XML
- [x] encodeXmlValue(valor): codifica valor XML
- [x] mergeObjects(o1, o2): mescla dois objetos, inclusive aninhados
- [x] removeProperty(objeto, propriedade): retira propriedade
- [x] setProperty(objeto, propriedade, valor): define propriedade
- [x] xpath(xml, expressão): busca nós ou valores no XML
# PARTE 2: POWER AUTOMATE PARA DESKTOP

## Desktop: console

Fontes: https://learn.microsoft.com/en-us/power-automate/desktop-flows/console , https://learn.microsoft.com/en-us/power-automate/desktop-flows/create-flow , https://learn.microsoft.com/en-us/power-automate/desktop-flows/tags
- [x] Quatro abas: início, meus fluxos, compartilhados e exemplos
- [x] Barra de comandos: ações disponíveis para o fluxo selecionado
- [x] Pesquisar fluxos: por texto, também pelo nome da etiqueta
- [x] Novo fluxo: nome, modo do designer e opções
- [x] Iniciar fluxo: botão ao lado do fluxo ou na barra
- [x] Pedir variáveis de entrada ao iniciar: caixa de diálogo
- [~] Coluna Status: situação atual de cada fluxo — sem teste
- [x] Editar fluxo: abre o designer
- [x] Copiar exemplo: "Criar uma cópia" leva para meus fluxos
- 2ª fase Trocar ambiente: lista na barra (ambientes)
- 2ª fase Trocar organização: menu do usuário (locatários)
- [x] Etiquetas: criar e aplicar a um ou vários fluxos
- [x] Filtrar por etiquetas: modo Ou / modo E, com botão Limpar
- [x] Etiqueta não renomeia: só excluir e criar outra

## Desktop: propriedades do fluxo

Fontes: https://learn.microsoft.com/en-us/power-automate/desktop-flows/console , https://learn.microsoft.com/en-us/power-automate/desktop-flows/run-desktop-flows-via-keyboard-shortcuts
- [x] Nome e descrição: editáveis na guia Geral
- [x] Descrição gerada pelo Copilot
- [x] Etiquetas do fluxo
- [x] Atalho de teclado do fluxo: tecla de função ou modificador mais tecla; por usuário e por máquina
- [x] Captura de tela nos logs: imagem quando a execução falha
- [x] Tempo limite do fluxo: desligado por padrão; define duração máxima
- [x] Detalhes: proprietário, criação, modificação, ID e versão do esquema
- [x] URL de execução: pronta para copiar
- 2ª fase Resolução para execução autônoma: liga e escolhe a tela (execução pela nuvem)
- [ ] Sempre executar em picture-in-picture: propriedade do fluxo

## Desktop: configurações

Fontes: https://learn.microsoft.com/en-us/power-automate/desktop-flows/console , https://learn.microsoft.com/en-us/power-automate/desktop-flows/runtime-notifications , https://learn.microsoft.com/en-us/power-automate/desktop-flows/how-to/ui-automation-change-timeout-configuration , https://learn.microsoft.com/en-us/power-automate/desktop-flows/how-to/run-power-automate-elevated-rights
- [~] Aparência: claro, escuro ou padrão do sistema — existe, sem teste próprio
- [~] Monitoramento/Notificações: Windows, janela de monitoramento ou nenhuma — existe, sem teste próprio
- [x] Tecla para pausar ou retomar fluxo
- [x] Tecla para parar fluxo na hora
- [x] Confirmação ao iniciar por URL ou atalho: ligada por padrão
- 2ª fase Verificar atualizações: manual, com aviso adiável (download)
- 2ª fase Mostrar avisos de atualização: liga ou desliga (aviso de versão nova vem do serviço)
- 2ª fase Coleta de dados de diagnóstico: só administrador muda (telemetria)
- [~] Executar como administrador: necessário para mexer em aplicativos elevados — só avisa quando falta
- [x] Tempo limite da automação de interface: arquivo UIAutomationTimeOut.config

## Desktop: painéis do designer

Fontes: https://learn.microsoft.com/en-us/power-automate/desktop-flows/flow-designer , https://learn.microsoft.com/en-us/power-automate/desktop-flows/designer-workspace , https://learn.microsoft.com/en-us/power-automate/desktop-flows/actions-pane , https://learn.microsoft.com/en-us/power-automate/desktop-flows/debugging-flow
- [x] Painel de ações: todas as ações agrupadas, à esquerda
- [x] Pesquisar ação: a partir de dois caracteres, com resultado parcial
- [x] Favoritar ação: estrela; vale para todos os fluxos da máquina
- [x] Ações sugeridas: próximas ações propostas por IA
- [x] Adicionar ação: duplo clique ou arrastar
- [x] Janela da ação: parâmetros de entrada, variáveis produzidas e tratamento de erro
- [x] Seletor de variável: ícone no campo
- [x] Campo de senha: digitação direta criptografada por máquina ou variável
- [x] Desligar variável produzida: desmarcar a caixa
- [x] Reordenar ações: arrastar
- [x] Habilitar ou desabilitar ação: menu de contexto; desabilitada é pulada
- [x] Seleção múltipla: Ctrl ou Shift
- [x] Copiar e colar ações: entre subfluxos e janelas; leva imagens e elementos de interface
- [x] Compartilhar fluxo como texto: colar as ações copiadas em arquivo ou mensagem
- [x] Pesquisar no fluxo: texto, ação ou variável, com painel de resultados
- [x] Ir para linha: menu Editar
- [x] Salvar e Salvar como: menu Arquivo
- [x] Barra de status: situação, ações selecionadas, totais, erros e resultados de busca
- [x] Atraso de execução: milissegundos entre ações no designer
- [x] Painel de variáveis, de elementos de interface e de imagens
- [x] Biblioteca de ativos: ações personalizadas, coleções de elementos e conectores

## Desktop: modo fluxograma

Fonte: https://learn.microsoft.com/en-us/power-automate/desktop-flows/flowchart-flow-designer
- [x] Criar em modo fluxograma: opção em prévia no novo fluxo
- [x] Alternar sequência e fluxograma: menu Exibir; exige fluxo sem erros
- [x] Inserir ação: botão "+" na linha ou arrastar
- [x] Se em janela única: condições Senão se e ramo Senão
- [x] Alternar (Switch) em janela única: casos e ramo padrão
- [x] Mover ou remover condições e casos: Mais opções
- [x] Nó de laço: linha de retorno para o corpo do laço
- [x] Barra do nó: ponto de interrupção, editar, mais opções, erro, análise e tratamento
- [x] Mover nó: muda só a posição visual
- [x] Reordenar nó: muda a ordem de execução
- [x] Selecionar vários nós: Ctrl
- [x] Mostrar ou ocultar índice nos nós
- [x] Arrastar área vazia: desloca a tela
- [x] Zoom: Ctrl e roda do mouse, botões e redefinir
- [x] Redefinir layout: reorganiza os nós
- [x] Minimapa: aparece ao interagir com a tela
- [x] Indicadores de execução: rodando, êxito, erro
- [x] Ir para o nó: a partir do painel de erros

## Desktop: subfluxos

Fontes: https://learn.microsoft.com/en-us/power-automate/desktop-flows/designer-workspace , https://learn.microsoft.com/en-us/power-automate/desktop-flows/scoped-variables
- [x] Subfluxo Main: começa o fluxo e fica sempre no topo
- [x] Novo subfluxo: "+" na guia de subfluxos, com nome
- [x] Abas de subfluxos: uma por subfluxo aberto
- [x] Ordenar subfluxos: criação, nome ou ordem manual
- [x] Escopo global ou local: definido na criação, sem troca depois
- [x] Entradas e saídas de subfluxo local: passadas por Executar subfluxo
- [x] Prefixo global.: identifica variável global dentro de subfluxo local
- [x] Chamar subfluxo por nome dinâmico: expressão em Executar subfluxo

## Desktop: variáveis e tipos de dados

Fontes: https://learn.microsoft.com/en-us/power-automate/desktop-flows/manage-variables , https://learn.microsoft.com/en-us/power-automate/desktop-flows/variable-data-types , https://learn.microsoft.com/en-us/power-automate/desktop-flows/reserved-keywords
- [x] Painel de variáveis: entrada/saída e do fluxo
- [x] Pesquisar variável
- [x] Renomear variável: atualiza os usos; nome repetido pede para mesclar
- [x] Localizar usos
- [x] Fixar variável
- [x] Filtrar por tipo
- [x] Limpar valores: ícone de borracha
- [x] Visualizador de valor: duplo clique, com detalhes aninhados
- [x] Valor e tipo padrão da variável do fluxo
- [x] Alterar valor durante a depuração: com o fluxo pausado
- [x] Marcar como confidencial: mascara o valor e não grava no histórico
- [x] Variável de entrada: nome, tipo, padrão, nome externo, descrição, confidencial e opcional
- [x] Variável de saída: nome, tipo, nome externo, descrição e confidencial
- [x] Tipos de entrada: texto, número, booliano, objeto personalizado, lista, tabela, instância e sessão
- [x] Subtipos de instância e sessão: navegador, Excel, Word, Outlook, Access e terminal
- [x] Entrada opcional: aceita Blank
- [x] Editor visual e JSON: para objeto, lista e tabela
- [x] Tipo texto
- [x] Tipo numérico
- [x] Tipo booliano: True ou False
- [x] Tipo data e hora
- [x] Tipo lista: índice começa em 0
- [x] Tipo tabela de dados: linhas e colunas, com cabeçalho
- [x] Tipo linha de dados: por número ou nome da coluna
- [x] Tipo objeto personalizado: pares propriedade/valor
- [~] Tipo objeto de conector: resposta de conector — chega como objeto comum
- [x] Tipo lista de tabelas de PDF: tabela, página inicial, página final e ordem
- [x] Tipos de instância: navegador, janela, Excel, Outlook
- [x] Tipos de conexão: SQL, Exchange e FTP
- [x] Tipos arquivo, pasta e objeto do sistema de arquivos
- [x] Tipos credencial, erro e nó XML
- [x] Palavras reservadas: não servem para variável, subfluxo, rótulo ou bloco de erro

## Desktop: propriedades de variáveis

Fonte: https://learn.microsoft.com/en-us/power-automate/desktop-flows/datatype-properties
- [x] Texto: Length, isEmpty, ToUpper, ToLower, Trimmed
- [x] Data: Year, Month, Day, DayOfWeek, DayOfYear, Hour, Minute, Second
- [x] Lista: Count
- [x] Arquivo: FullName, RootPath, Directory, Name, NameWithoutExtension, Extension, Size, CreationTime, LastAccessed, LastModified, IsHidden, IsSystem e outras
- [x] Pasta: FullName, RootPath, Parent, Name, CreationTime, LastModified, IsHidden, Exists, isEmpty, FilesCount, FoldersCount
- [x] Mensagem de e-mail: MailFolder, Uid, From, To, Cc, Date, Subject, Body, BodyText, Attachments
- [x] Mensagem do Outlook: acrescenta EntryId e Bcc
- [x] Tabela de dados: RowsCount, Columns, IsEmpty, ColumnHeadersRow
- [x] Linha de dados: ColumnsCount, ColumnsNames
- [~] Navegador: Handle, HtmlDialogs, IsAlive, DisplayRectangleX, DisplayRectangleY e outras — Handle não existe sem a janela
- [~] Janela e Excel: Handle — Handle só da janela
- [x] Conexão SQL: ConnectionString, IsClosed
- [x] Tabela de PDF: DataTable, TableStartingPage, TableEndingPage, TableOrderInPage
- [x] Sessão CMD: IsAlive, ProcessId
- [x] Credencial: Username, Password
- [x] Nó XML: Children, InnerText, InnerXML, Name, OuterXML, Parent, Value
- [x] Erro: ActionIndex, ActionName, ErrorDetails, Location, Message, SubflowName

## Desktop: expressões com %

Fonte: https://learn.microsoft.com/en-us/power-automate/desktop-flows/variable-manipulation
- [x] Notação %nome%: usa variável ou expressão; %% escreve o sinal
- [x] Texto fixo na expressão: entre aspas
- [x] Aritmética: + - * /; + também junta textos
- [x] Comparação: =, <>, <, <=, >, >=
- [x] Lógica: AND, OR, NOT
- [x] Parênteses: mudam a prioridade
- [x] Acesso a item: %Lista[0]%, trecho %Lista[2:4]% e %Linha['Coluna']%
- [x] Acesso a propriedade: %Variavel.Propriedade%
- [x] StartsWith(texto, busca, ignorarCaixa): testa o começo
- [x] NotStartsWith(texto, busca, ignorarCaixa): nega o começo
- [x] EndsWith(texto, busca, ignorarCaixa): testa o fim
- [x] NotEndsWith(texto, busca, ignorarCaixa): nega o fim
- [x] Contains(texto, busca, ignorarCaixa): testa se contém
- [x] NotContains(texto, busca, ignorarCaixa): testa se não contém
- [x] IsEmpty(texto): testa vazio
- [x] IsNotEmpty(texto): testa preenchido
- [x] Valor Blank: variável nula, também em propriedades

## Desktop: tratamento de erros

Fontes: https://learn.microsoft.com/en-us/power-automate/desktop-flows/errors , https://learn.microsoft.com/en-us/power-automate/desktop-flows/actions-reference/flowcontrol , https://learn.microsoft.com/en-us/power-automate/desktop-flows/self-healing
- [x] Erro de tempo de design: impede rodar, por exemplo campo obrigatório vazio
- [x] Erro de tempo de execução: exceção que para o fluxo
- [x] Avisos: não impedem a execução
- [x] Painel de erros: tipo, descrição, subfluxo e linha, com filtros
- [x] Detalhe do erro: duplo clique mostra local e mensagem
- [x] Repetir ação em caso de erro: quantidade e intervalo em segundos; padrão uma vez
- [x] Continuar execução: ir para a próxima ação, repetir a ação ou ir para rótulo
- [x] Regra Definir variável
- [x] Regra Executar subfluxo
- [x] Avançado: regra separada para cada exceção da ação
- [x] Bloco de erro: mesmo tratamento para várias ações; a repetição recomeça do início do bloco
- [x] Política de repetição do bloco: nenhuma, fixa ou exponencial
- [x] Capturar erros de lógica no bloco: por exemplo índice fora da lista
- [x] Tratar erros que encerram o fluxo: opção do bloco
- [x] Erro personalizado no bloco: regra por nome, avaliada de cima para baixo
- [x] Obter último erro: com opção de limpar
- [x] Autorreparo (prévia): IA acha elemento não encontrado; ligado por ação

## Desktop: execução e depuração

Fontes: https://learn.microsoft.com/en-us/power-automate/desktop-flows/debugging-flow , https://learn.microsoft.com/en-us/power-automate/desktop-flows/designer-workspace , https://learn.microsoft.com/en-us/power-automate/desktop-flows/safe-stop
- [x] Executar, pausar e parar no designer
- [x] Ponto de interrupção: clique à esquerda do número da linha
- [x] Executar próxima ação: uma por vez
- [x] Modo de passos: liga no menu Depurar
- [x] Passar por cima (Step over): roda o subfluxo inteiro e pausa
- [x] Sair (Step out): termina o subfluxo e pausa na chamada
- [x] Executar a partir daqui: ignora ações anteriores; não vale dentro de laço, condição ou bloco de erro
- [x] Executar a partir daqui com valores padrão das variáveis
- [x] Parada segura: pelo console, designer ou portal; espera a ação que verifica o pedido
- [~] Depurar em picture-in-picture: menu Depurar — sem picture-in-picture

## Desktop: verificador de fluxo

Fonte: https://learn.microsoft.com/en-us/power-automate/desktop-flows/static-analysis
- [x] Análise contínua: roda a cada mudança no designer
- [x] Nota percentual: proporção de regras cumpridas
- [x] Relatório: regra e quantidade de ações ou variáveis que a violam
- [x] Configurar regras: ligar, desligar, gravidade e limites
- 2ª fase Executar, ver e baixar resultados por solução (portal)
- [x] Regra: senha tratada sem segurança
- [x] Regra: recursão entre dois subfluxos
- [x] Regra: nome de variável acima de 40 caracteres
- [x] Regra: entradas e saídas sem valor padrão
- [x] Regra: mais de 25 variáveis de entrada e saída
- [x] Regra: bloco de erro vazio
- [x] Regra: mais de cinco níveis de Se aninhado
- [x] Regra: Se incompleto
- [x] Regra: laço infinito
- [x] Regra: uso indevido de ações de espera
- [x] Regra: espera fixa acima de 600 segundos
- [x] Regra: ações nunca alcançadas
- [x] Regra: subfluxo desnecessário

## Desktop: gravador

Fonte: https://learn.microsoft.com/en-us/power-automate/desktop-flows/recording-flow , https://learn.microsoft.com/en-us/power-automate/desktop-flows/designer-workspace
- [x] Gravar, pausar e concluir: converte os passos em ações
- [x] Comentar durante a gravação
- [x] Excluir ação gravada ou redefinir tudo
- [~] Destaque do elemento sob o mouse, com aviso de espera — no navegador; no computador sem teste real
- [~] Modo de captura: UI Automation ou MSAA — UI Automation, sem MSAA
- [x] Abrir navegador pelo gravador: Edge, Chrome, Firefox e outros
- [~] Detectar navegador já aberto — só o navegador que o gravador abriu
- [x] Tela própria para lista suspensa: um ou mais valores
- [x] Tela própria para data e hora em página web
- [x] Tela própria para cor: código hexadecimal
- [x] Digitar por IME: menu Preencher campo de texto
- [~] Gravação por imagem: usa imagem e OCR — por imagem só à mão
- [~] Extrair texto de imagem: área do texto e âncora fixa — pela ação de OCR
- [~] Janelas: gera ações de mover e redimensionar — no computador sem teste real

## Desktop: elementos de interface e seletores

Fontes: https://learn.microsoft.com/en-us/power-automate/desktop-flows/ui-elements , https://learn.microsoft.com/en-us/power-automate/desktop-flows/inspect-ui-elements , https://learn.microsoft.com/en-us/power-automate/desktop-flows/build-custom-selectors , https://learn.microsoft.com/en-us/power-automate/desktop-flows/test-selectors , https://learn.microsoft.com/en-us/power-automate/desktop-flows/repair-selector , https://learn.microsoft.com/en-us/power-automate/desktop-flows/ui-elements-fallback-mechanism , https://learn.microsoft.com/en-us/power-automate/desktop-flows/use-update-ui-elements-collections , https://learn.microsoft.com/en-us/power-automate/desktop-flows/ai-assisted-ui-automation-repair
- [~] Adicionar elemento: Ctrl e clique esquerdo sobre o alvo — na Web com teste; no computador sem teste real
- [x] Elementos de área de trabalho e de web: ícones diferentes no painel
- [~] Tecnologias de seletor: UIA, UIA3 Raw e MSAA — UI Automation, sem MSAA
- [x] Vários seletores por elemento: tenta o próximo quando um falha
- [x] Construtor de seletores: editor visual e de texto
- [x] Renomear seletor
- [x] Desabilitar seletor
- [x] Operadores: igual, diferente, contém, começa com, termina com e expressão regular
- [x] Variável no seletor: entre %; no editor visual só com "igual a"
- [x] Seletor por texto: menu Capturar com base no texto
- [x] Testar seletor: êxito com destaque, vários encontrados ou falha
- [x] Testar todos os seletores: pula os desabilitados
- [x] Reparar seletor: recapturar e combinar com o antigo
- [x] Imagem como alternativa: usada quando os seletores falham
- [x] Remover elementos não usados
- [x] Inspecionar elementos: árvore com atributos e valores
- [x] Coleção de elementos: importar, remover, publicar, editar e copiar
- [x] Compartilhar coleção: usuário, usuário com compartilhamento ou coproprietário
- [~] Reparo assistido por IA (prévia) — por semelhança; a IA local só desempata

## Desktop: imagens

Fonte: https://learn.microsoft.com/en-us/power-automate/desktop-flows/images
- [x] Capturar imagem: selecionar área com lupa
- [x] Captura com temporizador: tempos prontos ou personalizado
- [x] Pastas de imagens
- [x] Renomear, excluir e visualizar
- [x] Localizar usos
- [x] Remover imagens não usadas
- [x] Algoritmo de comparação: básico (melhor abaixo de 200x200 pixels) ou avançado
- [x] Tolerância: diferença aceita

## Desktop: navegadores e áreas de trabalho virtuais

Fontes: https://learn.microsoft.com/en-us/power-automate/desktop-flows/install-browser-extensions , https://learn.microsoft.com/en-us/power-automate/desktop-flows/automation-web , https://learn.microsoft.com/en-us/power-automate/desktop-flows/virtual-desktops
- [~] Extensões para Edge, Chrome e Firefox: instaladas por Ferramentas — dispensa extensão: usa o protocolo do próprio navegador
- [~] WebDriver: alternativa à extensão, na pasta própria e x64 — dispensa WebDriver
- [~] Navegador de automação embutido: baseado no Internet Explorer, com aviso de retirada — abre no Edge
- 2ª fase Agente para áreas de trabalho virtuais: Citrix e RDP (máquina remota)

## Desktop: formulário personalizado

Fonte: https://learn.microsoft.com/en-us/power-automate/desktop-flows/custom-forms
- [x] Designer de formulário: com pré-visualização
- [x] Entrada de texto: várias linhas, estilo, tamanho máximo e padrão de validação
- [x] Entrada de número: mínimo e máximo
- [x] Entrada de data: mínimo e máximo
- [x] Entrada de hora: mínimo e máximo
- [x] Alternância: valor ligado e desligado
- [x] Conjunto de opções: única ou múltipla
- [x] Entrada de arquivo
- [x] Validação: obrigatório e mensagem de erro
- [x] Aparência: espaçamento, separador, altura, cor, fonte e imagem de fundo

## Desktop: Power Fx

Fontes: https://learn.microsoft.com/en-us/power-automate/desktop-flows/power-fx , https://learn.microsoft.com/en-us/power-automate/desktop-flows/natural-language-powerfx , https://learn.microsoft.com/en-us/power-automate/desktop-flows/scoped-variables
- [x] Ligar Power Fx: só na criação do fluxo
- [x] Expressão começa com "="
- [x] Índice começa em 1
- [x] Nomes de variáveis diferenciam maiúsculas
- [x] Variável precisa ser inicializada antes do uso
- [x] Ação Se aceita uma única expressão condicional
- [x] Subfluxo local e variável com escopo: não disponíveis com Power Fx
- [x] Gerar fórmula por linguagem natural (prévia)

## Desktop: Funções do Power Fx

Fonte: https://learn.microsoft.com/en-us/power-platform/power-fx/formula-reference-desktop-flows
- [x] Abs: valor absoluto
- [x] Acos: arco cosseno
- [x] Acot: arco cotangente
- [x] AddColumns: acrescenta colunas à tabela
- [x] And: E lógico
- [x] Asin: arco seno
- [x] Atan: arco tangente
- [x] Atan2: arco tangente por coordenada
- [x] Average: média
- [x] Blank: valor nulo
- [x] Boolean: converte em booliano
- [x] Char: código em caractere
- [x] Clear: esvazia coleção
- [x] ClearCollect: esvazia e recarrega coleção
- [x] Coalesce: primeiro valor não vazio
- [x] Collect: cria ou alimenta coleção
- [x] Concat: junta textos de uma tabela
- [x] Concatenate: junta textos
- [x] Cos: cosseno
- [x] Cot: cotangente
- [x] Count: conta registros numéricos
- [x] CountA: conta não vazios
- [x] CountIf: conta por condição
- [x] CountRows: conta registros
- [x] Date: data por ano, mês e dia
- [x] DateAdd: soma período à data
- [x] DateDiff: diferença entre datas
- [x] DateTime: data e hora por partes
- [x] DateTimeValue: texto em data e hora
- [x] DateValue: texto em data
- [x] Day: dia
- [x] Dec2Hex: número em hexadecimal
- [x] Decimal: texto em decimal
- [x] Degrees: radianos em graus
- [x] Distinct: remove repetidos
- [x] DropColumns: retira colunas
- [x] EDate: soma meses mantendo o dia
- [x] EncodeHTML: escapa para HTML
- [x] EncodeUrl: escapa para URL
- [x] EndsWith: testa o fim do texto
- [x] EOMonth: último dia do mês deslocado
- [x] Error: cria ou repassa erro
- [x] Exp: exponencial de e
- [x] Filter: filtra tabela
- [x] Find: posição de um texto em outro
- [x] First: primeiro registro
- [x] FirstN: primeiros N registros
- [x] Float: texto em flutuante
- [x] ForAll: repete para cada registro
- [x] GUID: cria ou converte GUID
- [x] Hex2Dec: hexadecimal em número
- [x] Hour: hora
- [x] If: escolhe por condição
- [x] IfError: alternativa em caso de erro
- [x] Index: registro por posição
- [x] Int: arredonda para baixo
- [x] IsBlank: testa nulo
- [x] IsBlankOrError: testa nulo ou erro
- [x] IsEmpty: testa tabela vazia
- [x] IsError: testa erro
- [x] IsNumeric: testa número
- [x] IsToday: testa se é hoje
- [x] Language: idioma do usuário
- [x] Last: último registro
- [x] LastN: últimos N registros
- [x] Left: começo do texto
- [x] Len: tamanho do texto
- [x] Ln: logaritmo natural
- [x] Log: logaritmo em qualquer base
- [x] LookUp: busca um registro
- [x] Lower: minúsculas
- [x] Max: maior valor
- [x] Mid: meio do texto
- [x] Min: menor valor
- [x] Minute: minuto
- [x] Mod: resto
- [x] Month: mês
- [x] Not: inverte
- [x] Now: data e hora atuais
- [x] Or: OU lógico
- [x] Patch: altera ou cria registro
- [x] Pi: número pi
- [x] PlainText: tira marcas HTML e XML
- [x] Power: potência
- [x] Proper: iniciais maiúsculas
- [x] Radians: graus em radianos
- [x] Rand: aleatório de 0 a 1
- [x] RandBetween: aleatório entre dois números
- [x] Remove: exclui registros
- [x] RenameColumns: renomeia colunas
- [x] Replace: troca por posição
- [x] Right: fim do texto
- [x] Round: arredonda
- [x] RoundDown: arredonda para baixo
- [x] RoundUp: arredonda para cima
- [x] Search: busca texto em colunas
- [x] Second: segundo
- [x] Sequence: gera números em sequência
- [x] Set: define variável
- [x] ShowColumns: mantém só certas colunas
- [x] Shuffle: embaralha
- [x] Sin: seno
- [x] Sort: ordena por fórmula
- [x] SortByColumns: ordena por colunas
- [x] Split: divide texto em tabela
- [x] Sqrt: raiz quadrada
- [x] StartsWith: testa o começo do texto
- [x] StdevP: desvio padrão
- [x] Substitute: troca por correspondência
- [x] Sum: soma
- [x] Summarize: agrupa e resume
- [x] Switch: escolhe por valor
- [x] Table: cria tabela temporária
- [x] Tan: tangente
- [x] Text: formata em texto
- [x] Time: hora por partes
- [x] TimeValue: texto em hora
- [x] TimeZoneOffset: diferença para UTC em minutos
- [x] Today: data atual
- [x] Trim: tira espaços extras
- [x] TrimEnds: tira espaços só das pontas
- [x] Trunc: corta decimais
- [x] UniChar: código Unicode em caractere
- [x] Upper: maiúsculas
- [x] Value: texto em número
- [x] VarP: variância
- [x] Weekday: dia da semana
- [x] WeekNum: número da semana
- [x] With: calcula sobre um registro
- [x] Year: ano

## Ações do desktop: Variáveis

Fonte: https://learn.microsoft.com/en-us/power-automate/desktop-flows/actions-reference/variables
- [x] Criar nova tabela de dados: editor visual
- [x] Inserir linha na tabela de dados: no fim ou antes de um índice
- [x] Excluir linha da tabela de dados: por índice
- [x] Atualizar item da tabela de dados: coluna, linha e novo valor
- [x] Localizar ou substituir na tabela de dados: tudo ou não, regex, maiúsculas, célula inteira; tudo ou por coluna
- [x] Inserir coluna na tabela de dados: no fim ou antes de um índice
- [x] Excluir coluna da tabela de dados: por índice ou nome
- [x] Excluir linhas vazias da tabela de dados
- [x] Excluir linhas duplicadas da tabela de dados
- [x] Limpar tabela de dados: mantém cabeçalhos
- [x] Classificar tabela de dados: coluna e ordem crescente ou decrescente
- [x] Filtrar tabela de dados: regras e diferenciação de maiúsculas
- [x] Mesclar tabelas de dados: colunas extras adicionadas, ignoradas ou com erro
- [x] Unir tabelas de dados (join): interna, à esquerda ou completa, com regras
- [x] Ler de variável de texto CSV: separador, cabeçalho, aparar campos ou larguras fixas
- [x] Converter tabela de dados em texto: CSV com ou sem cabeçalho e separador
- [x] Truncar número: parte inteira, parte decimal ou arredondar
- [x] Gerar número aleatório: mínimo, máximo, vários números e repetição
- [x] Limpar lista
- [x] Remover item da lista: por índice ou valor, todas as ocorrências
- [x] Classificar lista: até três propriedades
- [x] Embaralhar lista
- [x] Mesclar listas
- [x] Inverter lista
- [x] Remover itens duplicados da lista: opção de ignorar maiúsculas
- [x] Localizar itens comuns das listas
- [x] Subtrair listas: itens da primeira ausentes na segunda
- [x] Recuperar coluna da tabela de dados em lista
- [x] Converter JSON em objeto personalizado
- [x] Converter objeto personalizado em JSON
- [x] Adicionar item à lista
- [x] Criar nova lista
- [x] Aumentar variável: valor a somar
- [x] Diminuir variável: valor a subtrair
- [x] Executar expressão Power Fx
- [x] Definir variável: cria ou sobrescreve

## Ações do desktop: Condicionais

Fonte: https://learn.microsoft.com/en-us/power-automate/desktop-flows/actions-reference/conditionals
- [x] Se: dois operandos e operador
- [x] Senão se: condição adicional
- [x] Senão: ramo restante
- [x] Alternar (Switch): valor a verificar
- [x] Caso: operador e valor
- [x] Caso padrão: quando nenhum caso serve
- [x] Operadores: igual, diferente, maior, maior ou igual, menor, menor ou igual, contém, vazio, começa com, termina com e negativas

## Ações do desktop: Loops

Fonte: https://learn.microsoft.com/en-us/power-automate/desktop-flows/actions-reference/loops
- [x] Loop: início, fim e incremento
- [x] Condição de loop: repete enquanto for verdadeira
- [x] Para cada: lista, tabela ou linha de dados
- [x] Próximo loop: pula para a volta seguinte
- [x] Sair do loop: encerra o laço

## Ações do desktop: Controle de fluxo

Fonte: https://learn.microsoft.com/en-us/power-automate/desktop-flows/actions-reference/flowcontrol
- [x] Se parada segura solicitada: bloco de limpeza; opção de parar o fluxo
- [x] Comentário
- [x] Fim: fecha um bloco
- [x] Região: agrupa ações com nome
- [x] Fim da região
- [x] Executar subfluxo: por nome ou expressão, com argumentos
- [x] Sair do subfluxo
- [x] Rótulo: destino nomeado
- [x] Ir para: desvia para um rótulo
- [x] Obter último erro: com opção de limpar
- [x] Lançar erro personalizado: nome e mensagem
- [x] Em erro do bloco: nome, repetição, regras e erros que encerram o fluxo
- [x] Parar fluxo: com êxito ou com mensagem de erro
- [x] Esperar: segundos

## Ações do desktop: Executar fluxo

Fonte: https://learn.microsoft.com/en-us/power-automate/desktop-flows/actions-reference/runflow
- [x] Executar fluxo da área de trabalho: escolhe fluxo, passa entradas e recebe saídas
- [x] Esperar o fluxo concluir: opção; exceção própria para falha e tempo esgotado

## Ações do desktop: Sistema

Fonte: https://learn.microsoft.com/en-us/power-automate/desktop-flows/actions-reference/system
- [x] Se processo: em execução ou não; usuário opcional
- [x] Aguardar processo: iniciar ou parar, com erro de tempo limite
- [~] Executar aplicativo: caminho, argumentos, pasta, estilo da janela e espera (continuar, carregar ou concluir) — no teste só é simulado
- [x] Encerrar processo: por ID ou nome
- [x] Ping: servidor e tempo limite
- [~] Definir variável de ambiente do Windows: usuário ou sistema — no teste só é simulado
- [x] Obter variável de ambiente do Windows: com escopo opcional
- [~] Excluir variável de ambiente do Windows: usuário ou sistema — no teste só é simulado

## Ações do desktop: Estação de trabalho

Fonte: https://learn.microsoft.com/en-us/power-automate/desktop-flows/actions-reference/workstation
- [~] Imprimir documento: impressora padrão — feito; no teste só é simulado, para não mexer na tela
- [~] Obter impressora padrão — feito; no teste só é simulado, para não mexer na tela
- [~] Definir impressora padrão — feito; no teste só é simulado, para não mexer na tela
- [~] Mostrar área de trabalho: minimizar tudo ou restaurar — feito; no teste só é simulado, para não mexer na tela
- [~] Bloquear estação de trabalho — feito; no teste só é simulado, para não mexer na tela
- [~] Reproduzir som: do sistema (5 sons) ou arquivo WAV — feito; no teste só é simulado, para não mexer na tela
- [~] Esvaziar lixeira — feito; no teste só é simulado, para não mexer na tela
- [~] Fazer captura de tela: todas, principal, escolhida ou janela em primeiro plano; área de transferência ou arquivo (BMP, EMF, EXIF, GIF, JPG, PNG, TIFF, WMF) — feito; no teste só é simulado, para não mexer na tela
- [~] Controlar protetor de tela: habilitar, desabilitar, iniciar ou parar — feito; no teste só é simulado, para não mexer na tela
- [x] Obter resolução da tela: largura, altura, bits e frequência
- [~] Definir resolução da tela: por monitor — feito; no teste só é simulado, para não mexer na tela
- [~] Fazer logoff do usuário: opção forçar — feito; no teste só é simulado, para não mexer na tela
- [~] Desligar computador: desligar, reiniciar, suspender ou hibernar; opção forçar — feito; no teste só é simulado, para não mexer na tela

## Ações do desktop: Script

Fonte: https://learn.microsoft.com/en-us/power-automate/desktop-flows/actions-reference/scripting
- [x] Executar comando DOS: pasta, tempo limite, página de código e saída
- [x] Executar VBScript: tempo limite e saída
- [x] Executar JavaScript: tempo limite e saída
- [x] Executar script do PowerShell: tempo limite e saída
- [x] Executar script Python: versão e pastas de módulos
- [x] Executar script .NET: C# ou VB.NET, importações, referências e parâmetros
- [x] Gerar script por linguagem natural (prévia)

## Ações do desktop: Arquivo

Fonte: https://learn.microsoft.com/en-us/power-automate/desktop-flows/actions-reference/file
- [x] Se o arquivo existir: existe ou não
- [x] Aguardar arquivo: criado ou excluído
- [x] Copiar arquivo(s): não fazer nada ou sobrescrever
- [x] Mover arquivo(s): não fazer nada ou sobrescrever
- [x] Excluir arquivo(s)
- [x] Renomear arquivo(s): novo nome, somar, remover ou trocar texto, extensão, data ou sequência
- [x] Ler texto do arquivo: texto único ou lista de linhas, com codificação
- [x] Gravar texto no arquivo: sobrescrever ou acrescentar, nova linha e codificação
- [x] Ler do arquivo CSV: codificação, cabeçalho, aparar e separador ou larguras fixas
- [x] Gravar no arquivo CSV: tabela, linha ou lista; cabeçalho e separador
- [x] Obter parte do caminho do arquivo: raiz, pasta, nome, nome sem extensão ou extensão
- [x] Obter arquivo temporário: cria vazio com nome único
- [x] Converter arquivo em Base64
- [x] Converter Base64 em arquivo
- [x] Converter arquivo em dados binários
- [x] Converter dados binários em arquivo

## Ações do desktop: Pasta

Fonte: https://learn.microsoft.com/en-us/power-automate/desktop-flows/actions-reference/folder
- [x] Se a pasta existir: existe ou não
- [x] Obter arquivos na pasta: filtro, subpastas, falha por acesso negado e ordenação em três níveis
- [x] Obter subpastas na pasta: filtro, subpastas e ordenação em três níveis
- [x] Criar pasta
- [x] Excluir pasta: com conteúdo
- [x] Esvaziar pasta: mantém a pasta
- [x] Copiar pasta: não fazer nada ou sobrescrever
- [x] Mover pasta
- [x] Renomear pasta
- [x] Obter pasta especial: por exemplo Área de Trabalho, Favoritos e Inicializar

## Ações do desktop: Compactação

Fonte: https://learn.microsoft.com/en-us/power-automate/desktop-flows/actions-reference/compression
- [x] Compactar arquivos (ZIP): nível nenhum, mais rápido, equilibrado ou melhor; senha e comentário
- [x] Descompactar arquivos: senha, máscara de inclusão e de exclusão

## Ações do desktop: Automação da interface do usuário

Fonte: https://learn.microsoft.com/en-us/power-automate/desktop-flows/actions-reference/uiautomation
- [~] Obter detalhes da janela: título, texto, posição e tamanho ou processo — feito; no teste só é simulado, para não mexer na tela
- [~] Obter detalhes de elemento da janela: valor de um atributo — feito; no teste só é simulado, para não mexer na tela
- [~] Obter caixas de seleção marcadas na janela: nomes ou estado — feito; no teste só é simulado, para não mexer na tela
- [~] Obter botão de opção selecionado na janela: nome ou estado — feito; no teste só é simulado, para não mexer na tela
- [~] Extrair dados da janela: valor, lista ou tabela; para Excel ou variável — feito; no teste só é simulado, para não mexer na tela
- [~] Extrair dados da tabela: em tabela de dados — feito; no teste só é simulado, para não mexer na tela
- [~] Fazer captura de tela de elemento: área de transferência ou arquivo — feito; no teste só é simulado, para não mexer na tela
- [~] Focar campo de texto na janela — feito; no teste só é simulado, para não mexer na tela
- [~] Preencher campo de texto na janela: substituir ou acrescentar; simular ação — feito; no teste só é simulado, para não mexer na tela
- [~] Pressionar botão na janela: também simulado — feito; no teste só é simulado, para não mexer na tela
- [~] Selecionar botão de opção na janela — feito; no teste só é simulado, para não mexer na tela
- [~] Definir estado da caixa de seleção na janela — feito; no teste só é simulado, para não mexer na tela
- [~] Definir valor da lista suspensa na janela: limpar, por nome (com regex) ou por índice — feito; no teste só é simulado, para não mexer na tela
- [~] Obter janela: específica ou em primeiro plano — feito; no teste só é simulado, para não mexer na tela
- [~] Focalizar janela: por elemento, instância ou título/classe — feito; no teste só é simulado, para não mexer na tela
- [~] Definir estado da janela: restaurada, maximizada ou minimizada — feito; no teste só é simulado, para não mexer na tela
- [~] Definir visibilidade da janela: mostrar ou ocultar — feito; no teste só é simulado, para não mexer na tela
- [~] Mover janela: posição X e Y — feito; no teste só é simulado, para não mexer na tela
- [~] Redimensionar janela: largura e altura — feito; no teste só é simulado, para não mexer na tela
- [~] Fechar janela — feito; no teste só é simulado, para não mexer na tela
- [~] Se a janela contiver: elemento ou texto, com estado — feito; no teste só é simulado, para não mexer na tela
- [~] Aguardar conteúdo da janela: aparecer ou sumir elemento ou texto — feito; no teste só é simulado, para não mexer na tela
- [~] Se imagem: encontrada ou não na tela ou janela; região e tolerância — feito; no teste só é simulado, para não mexer na tela
- [~] Aguardar imagem: aparecer ou sumir, com tempo limite — feito; no teste só é simulado, para não mexer na tela
- [~] Usar área de trabalho: clicar em ícones e barra de tarefas — feito; no teste só é simulado, para não mexer na tela
- [~] Selecionar guia na janela — feito; no teste só é simulado, para não mexer na tela
- [~] Passar o mouse sobre elemento na janela — feito; no teste só é simulado, para não mexer na tela
- [~] Clicar em elemento na janela: esquerdo, direito, duplo, meio, pressionar ou soltar; posição e deslocamento — feito; no teste só é simulado, para não mexer na tela
- [~] Selecionar opção de menu na janela — feito; no teste só é simulado, para não mexer na tela
- [~] Arrastar e soltar elemento na janela: com deslocamentos — feito; no teste só é simulado, para não mexer na tela
- [~] Expandir ou recolher nó da árvore na janela — feito; no teste só é simulado, para não mexer na tela
- [x] Se janela: aberta ou não, em foco ou não
- [~] Aguardar janela: abrir, fechar, ganhar ou perder foco — feito; no teste só é simulado, para não mexer na tela

## Ações do desktop: HTTP

Fonte: https://learn.microsoft.com/en-us/power-automate/desktop-flows/actions-reference/web
- [x] Baixar da Web: GET ou POST, em variável ou arquivo, com tempo limite, agente e credenciais
- [x] Invocar serviço Web SOAP: endpoint, cabeçalhos e corpo
- [x] Invocar serviço Web: GET, POST, CONNECT, HEAD, PUT, DELETE, OPTIONS, TRACE ou PATCH; anexos e autenticação

## Ações do desktop: Automação do navegador

Fonte: https://learn.microsoft.com/en-us/power-automate/desktop-flows/actions-reference/webautomation
- [~] Iniciar novo Internet Explorer: nova ou existente; navegador de automação em retirada — abre no Edge
- [x] Iniciar novo Firefox: nova instância ou anexar por título, URL ou primeiro plano
- [x] Iniciar novo Chrome: nova instância ou anexar por título, URL ou primeiro plano
- [x] Iniciar novo Microsoft Edge: nova instância ou anexar por título, URL ou primeiro plano
- [x] Opções de início: janela normal, maximizada ou minimizada; limpar cache e cookies; pasta de dados; extensão ou WebDriver
- [x] Criar nova guia
- [x] Ir para a página da Web: URL, voltar, avançar ou recarregar
- [x] Clicar em link na página da Web: tipo de clique e clique físico
- [x] Clicar em link de download na página: pasta de destino
- [x] Executar função JavaScript na página
- [x] Passar o mouse sobre elemento na página
- [x] Fechar navegador
- [x] Extrair dados da página: valores, listas, linhas ou tabelas, com paginação
- [x] Obter detalhes da página: descrição, palavras-chave, título, texto, código-fonte ou URL
- [x] Obter detalhes de elemento da página: valor de atributo
- [x] Fazer captura de tela da página: página ou elemento
- [x] Focar campo de texto na página
- [x] Preencher campo de texto na página: emular digitação ou teclas físicas
- [x] Definir estado da caixa de seleção na página
- [x] Selecionar botão de opção na página
- [x] Definir valor da lista suspensa na página: limpar, por nome ou índice
- [x] Pressionar botão na página
- [x] Se a página da Web contiver: elemento ou texto
- [x] Aguardar conteúdo da página: elemento ou texto aparecer ou sumir
- [x] Diálogo pop-up: fechar, pressionar botão ou nada

## Ações do desktop: Excel

Fonte: https://learn.microsoft.com/en-us/power-automate/desktop-flows/actions-reference/excel
- [~] Iniciar Excel: em branco ou documento; visível, senha, só leitura, suplementos e macros — trabalha no arquivo, sem abrir o Excel; suplementos e macros não rodam
- [x] Anexar ao Excel em execução
- [x] Ler da planilha: célula, intervalo, seleção ou tudo; como texto e com cabeçalho
- [x] Gravar na planilha: célula específica ou ativa
- [x] Obter célula ativa
- [x] Salvar Excel: salvar ou salvar como, com formato
- [x] Fechar Excel: não salvar, salvar ou salvar como
- [x] Definir planilha ativa: por índice ou nome
- [x] Adicionar nova planilha: primeira ou última
- [x] Obter primeira coluna ou linha livre
- [x] Obter nome da coluna: a partir do número
- [x] Limpar células
- [x] Classificar células: tabela, intervalo ou planilha
- [x] Filtrar células: tabela, intervalo ou planilha, com regras
- [x] Limpar filtros: tudo ou uma coluna
- [x] Obter célula vazia: primeira, na coluna, na linha ou todas
- [x] Redimensionar colunas ou linhas: ajuste automático ou medida
- [x] Executar macro do Excel
- [x] Obter planilha ativa
- [x] Obter todas as planilhas
- [x] Excluir planilha: por índice ou nome
- [x] Renomear planilha: por índice ou nome
- [x] Copiar planilha: para a mesma ou outra instância; primeira ou última
- [x] Ativar célula: absoluta ou relativa
- [x] Selecionar células: absoluta, relativa ou nomeada
- [x] Obter intervalo selecionado
- [x] Copiar células: célula, intervalo ou seleção
- [x] Colar células: célula específica ou ativa
- [x] Excluir da planilha: célula ou intervalo, deslocando à esquerda ou acima
- [x] Inserir linha: acima da indicada
- [x] Excluir linha
- [x] Inserir coluna: à esquerda da indicada
- [x] Excluir coluna
- [x] Localizar e substituir células: por linhas ou colunas, com filtros de texto
- [x] Obter primeira linha livre na coluna
- [x] Ler fórmula: de célula ou célula nomeada
- [x] Obter intervalo da tabela: também tabela dinâmica
- [x] Preencher células automaticamente
- [x] Acrescentar células: planilha ativa ou células nomeadas
- [x] Procurar intervalo (LOOKUP)
- [x] Definir cor das células: nome ou hexadecimal

## Ações do desktop: Word

Fonte: https://learn.microsoft.com/en-us/power-automate/desktop-flows/actions-reference/word
- [~] Iniciar Word: em branco ou documento; visível, só leitura e senhas — trabalha no arquivo, sem abrir o Word
- [~] Anexar ao Word em execução — pega um documento já aberto pelo fluxo
- [x] Salvar Word: salvar ou salvar como
- [x] Fechar Word: não salvar, salvar ou salvar como
- [x] Ler do documento do Word: tudo, páginas ou indicador
- [x] Gravar no documento do Word: começo, fim, antes ou depois de indicador
- [x] Inserir imagem no documento: de arquivo ou área de transferência; começo, fim, junto a indicador ou texto
- [x] Localizar e substituir palavras: curingas, maiúsculas e palavra inteira

## Ações do desktop: AI Builder (prévia)

Fonte: https://learn.microsoft.com/en-us/power-automate/desktop-flows/actions-reference/aibuilder
- [x] Criar texto com GPT
- [x] Analisar sentimento do texto
- [x] Detectar idioma do texto
- [x] Extrair entidades padrão
- [~] Processar documentos: com modelo treinado — sem modelo treinado
- [x] Reconhecer texto em imagem ou documento
- [x] Traduzir texto

## Ações do desktop: Banco de dados

Fonte: https://learn.microsoft.com/en-us/power-automate/desktop-flows/actions-reference/database
- [~] Abrir conexão SQL: OLE DB/ODBC, SQL Server ou Oracle; cadeia digitada ou montada por assistente — testado com SQLite e Access; outros pelos drivers ODBC instalados
- [x] Executar instrução SQL: por conexão ou cadeia, com tempo limite; resultado em tabela
- [x] Fechar conexão SQL
- [x] Gerar SQL com Copilot

## Ações do desktop: Access

Fonte: https://learn.microsoft.com/en-us/power-automate/desktop-flows/actions-reference/access
- [x] Iniciar Access: caminho, visível, senha e exclusivo
- [x] Ler tabela do Access
- [x] Executar consulta do Access: seleção ou ação, com parâmetros
- [~] Executar macro do Access: macro ou VBA, com parâmetros — precisa do Access instalado; sem teste real
- [x] Fechar Access: salvar ou não

## Ações do desktop: E-mail

Fonte: https://learn.microsoft.com/en-us/power-automate/desktop-flows/actions-reference/email
- [x] Recuperar mensagens de e-mail: IMAP, todas, lidas ou não lidas, filtros e anexos
- [x] Processar mensagens de e-mail: excluir, mover, marcar não lida ou as duas
- [x] Enviar e-mail: SMTP, CC, CCO, HTML e anexos

## Ações do desktop: Exchange Server

Fonte: https://learn.microsoft.com/en-us/power-automate/desktop-flows/actions-reference/exchange
- [x] Conectar ao servidor Exchange
- [x] Recuperar mensagens do Exchange: caixa própria ou compartilhada e filtros
- [x] Enviar mensagem do Exchange
- [x] Processar mensagens do Exchange: mover, excluir ou marcar não lida

## Ações do desktop: Outlook

Fonte: https://learn.microsoft.com/en-us/power-automate/desktop-flows/actions-reference/outlook
- [x] Iniciar Outlook
- [x] Recuperar mensagens do Outlook: todas, lidas ou não lidas, filtros e anexos
- [x] Enviar e-mail pelo Outlook: conta ou caixa compartilhada
- [x] Processar mensagens no Outlook: excluir, mover ou marcar não lida
- [x] Salvar mensagens do Outlook: TXT, OFT, MSG, MSG Unicode, HTML ou MHT
- [x] Responder a mensagem do Outlook: responder, responder a todos ou encaminhar
- [x] Fechar Outlook

## Ações do desktop: Caixas de mensagem

Fonte: https://learn.microsoft.com/en-us/power-automate/desktop-flows/actions-reference/display
- [x] Exibir mensagem: 5 ícones, 6 conjuntos de botões, botão padrão, sempre no topo e fechamento automático
- [x] Exibir caixa de entrada: linha única, senha ou várias linhas
- [x] Exibir seleção de data: data única ou intervalo, com ou sem hora
- [x] Exibir seleção em lista: única, múltipla, limitada à lista e pré-seleção com +
- [x] Exibir seleção de arquivo: filtro, múltipla e verificação de existência
- [x] Exibir seleção de pasta
- [x] Exibir formulário personalizado

## Ações do desktop: Mouse e teclado

Fonte: https://learn.microsoft.com/en-us/power-automate/desktop-flows/actions-reference/mouseandkeyboard
- [~] Bloquear entrada: mouse e teclado do usuário — feito; no teste só é simulado, para não mexer na tela
- [~] Obter posição do mouse: relativa à tela ou janela — feito; no teste só é simulado, para não mexer na tela
- [~] Mover mouse: tela, janela ou posição atual; instantâneo ou animado em três velocidades — feito; no teste só é simulado, para não mexer na tela
- [~] Mover mouse para imagem: ocorrência, posição relativa, clique e tolerância — feito; no teste só é simulado, para não mexer na tela
- [~] Mover mouse para texto na tela (OCR): regex, ocorrência e clique — feito; no teste só é simulado, para não mexer na tela
- [~] Enviar clique do mouse: oito tipos, espera e posição — feito; no teste só é simulado, para não mexer na tela
- [~] Enviar teclas: janela em primeiro plano, elemento, instância ou título; atraso e teclas de hardware — feito; no teste só é simulado, para não mexer na tela
- [~] Pressionar ou soltar tecla: Alt, Ctrl, Shift e Win — feito; no teste só é simulado, para não mexer na tela
- [~] Definir estado da tecla: Caps Lock, Num Lock ou Scroll Lock — feito; no teste só é simulado, para não mexer na tela
- [~] Aguardar mouse: ponteiro virar ou deixar de ser uma forma — feito; no teste só é simulado, para não mexer na tela
- [~] Obter identificador do teclado — feito; no teste só é simulado, para não mexer na tela
- [~] Aguardar tecla de atalho: com tempo limite opcional — feito; no teste só é simulado, para não mexer na tela
- [~] Definir identificador do teclado — feito; no teste só é simulado, para não mexer na tela

## Ações do desktop: Área de transferência

Fonte: https://learn.microsoft.com/en-us/power-automate/desktop-flows/actions-reference/clipboard
- [~] Obter texto da área de transferência — feito; no teste só é simulado, para não mexer na tela
- [~] Definir texto da área de transferência — feito; no teste só é simulado, para não mexer na tela
- [~] Limpar conteúdo da área de transferência — feito; no teste só é simulado, para não mexer na tela

## Ações do desktop: Texto

Fonte: https://learn.microsoft.com/en-us/power-automate/desktop-flows/actions-reference/text
- [x] Acrescentar linha ao texto
- [x] Obter subtexto: do início ou posição, até o fim ou quantidade
- [x] Cortar texto: antes, depois ou entre marcas
- [x] Preencher texto (pad): à esquerda ou à direita
- [x] Aparar texto: início, fim ou ambos
- [x] Inverter texto
- [x] Alterar maiúsculas/minúsculas: maiúsculas, minúsculas, título ou frase
- [x] Converter texto em número
- [x] Converter número em texto: casas decimais e separador de milhar
- [x] Converter texto em data e hora: formato personalizado opcional
- [x] Converter data e hora em texto: nove formatos padrão ou personalizado
- [x] Criar texto aleatório: tipos de caracteres e tamanho
- [x] Unir texto: sem delimitador, padrão (espaço, tab, linha) ou personalizado
- [x] Dividir texto: delimitador padrão, personalizado ou regex
- [x] Analisar texto: primeira ou todas as ocorrências, regex; devolve -1 se não achar
- [x] Substituir texto: regex, maiúsculas e sequências de escape
- [x] Escapar texto para expressão regular
- [x] Reconhecer entidades no texto: 16 tipos e 14 idiomas
- [x] Criar conteúdo HTML: editor de texto rico

## Ações do desktop: Data e hora

Fonte: https://learn.microsoft.com/en-us/power-automate/desktop-flows/actions-reference/datetime
- [x] Adicionar à data e hora: segundos a anos; aceita negativo
- [x] Subtrair datas: em segundos, minutos, horas ou dias
- [x] Obter data e hora atuais: data ou data e hora, com fuso

## Ações do desktop: PDF

Fonte: https://learn.microsoft.com/en-us/power-automate/desktop-flows/actions-reference/pdf
- [x] Extrair texto do PDF: todas, uma página ou intervalo; opção para dados estruturados
- [x] Extrair tabelas do PDF: unir tabelas entre páginas e usar cabeçalho
- [x] Extrair imagens do PDF: nome e pasta
- [x] Extrair páginas para novo PDF: seleção de páginas
- [x] Mesclar arquivos PDF: senhas por arquivo

## Ações do desktop: Sessão CMD

Fonte: https://learn.microsoft.com/en-us/power-automate/desktop-flows/actions-reference/cmd
- [x] Abrir sessão CMD: pasta e página de código
- [x] Ler da sessão CMD: separar saída de erro
- [x] Gravar na sessão CMD: com Enter opcional
- [x] Aguardar texto na sessão CMD: regex e tempo limite
- [x] Fechar sessão CMD

## Ações do desktop: Emulação de terminal

Fonte: https://learn.microsoft.com/en-us/power-automate/desktop-flows/actions-reference/terminalemulation
- [~] Abrir sessão de terminal: Micro Focus Reflection ou HLLAPI; IBM 3270 ou 5250 — fala 3270 e 5250 direto; sem Reflection nem HLLAPI
- [x] Fechar sessão de terminal
- [x] Mover cursor na sessão de terminal
- [x] Obter texto da sessão de terminal: campo, tela, cursor ou posição
- [x] Definir texto na sessão de terminal: cursor ou campo
- [x] Enviar tecla à sessão de terminal
- [x] Aguardar texto na sessão de terminal: tela ou campo
- [x] Procurar texto na sessão de terminal

## Ações do desktop: OCR

Fonte: https://learn.microsoft.com/en-us/power-automate/desktop-flows/actions-reference/ocr
- [~] Se texto na tela (OCR): existe ou não; regex e região — feito; no teste só é simulado, para não mexer na tela
- [~] Aguardar texto na tela (OCR): aparecer ou sumir — feito; no teste só é simulado, para não mexer na tela
- [x] Extrair texto com OCR: tela, janela ou arquivo de imagem
- [x] Mecanismo OCR do Windows: padrão, com idioma instalado
- [~] Mecanismo Tesseract: inglês, alemão, espanhol, francês, italiano ou outro com arquivos próprios — usa o Tesseract se já estiver instalado; sem teste real

## Ações do desktop: Criptografia

Fonte: https://learn.microsoft.com/en-us/power-automate/desktop-flows/actions-reference/cryptography
- [x] Criptografar texto com AES: chave de 128, 192 ou 256 bits, 5 preenchimentos, sal e vetor
- [x] Descriptografar texto com AES
- [x] Criptografar do arquivo com AES
- [x] Descriptografar para arquivo com AES
- [x] Gerar hash do texto: SHA256, SHA384 ou SHA512
- [x] Gerar hash do arquivo: SHA256, SHA384 ou SHA512
- [x] Gerar hash do texto com chave: HMAC SHA256, SHA384 ou SHA512
- [x] Gerar hash do arquivo com chave: HMAC SHA256, SHA384 ou SHA512

## Ações do desktop: PGP

Fonte: https://learn.microsoft.com/en-us/power-automate/desktop-flows/actions-reference/pgp
- [x] Criptografar arquivo com PGP: AES-128, 192, 256, Triple DES ou CAST5; compactação e ASCII
- [x] Descriptografar arquivo com PGP: chave privada e senha

## Ações do desktop: Serviços do Windows

Fonte: https://learn.microsoft.com/en-us/power-automate/desktop-flows/actions-reference/services
- [x] Se serviço: em execução, pausado, parado, instalado ou não instalado
- [~] Aguardar serviço: em execução, pausado ou parado — feito; no teste só é simulado, para não mexer na tela
- [~] Iniciar serviço — feito; no teste só é simulado, para não mexer na tela
- [~] Parar serviço — feito; no teste só é simulado, para não mexer na tela
- [~] Pausar serviço — feito; no teste só é simulado, para não mexer na tela
- [~] Retomar serviço — feito; no teste só é simulado, para não mexer na tela

## Ações do desktop: XML

Fonte: https://learn.microsoft.com/en-us/power-automate/desktop-flows/actions-reference/xml
- [x] Ler XML do arquivo
- [x] Gravar XML em arquivo: formatação e recuo
- [x] Executar expressão XPath: todos ou só o primeiro valor
- [x] Obter atributo do elemento XML: tipo de retorno
- [x] Definir atributo do elemento XML
- [x] Remover atributo do elemento XML
- [x] Obter valor do elemento XML: tipo de retorno
- [x] Definir valor do elemento XML
- [x] Inserir elemento XML
- [x] Remover elemento XML

## Ações do desktop: FTP

Fonte: https://learn.microsoft.com/en-us/power-automate/desktop-flows/actions-reference/ftp
- [x] Abrir conexão FTP: servidor, porta e modo ativo
- [x] Abrir conexão FTP segura: SFTP, FTPS explícito ou implícito
- [x] Listar diretório FTP
- [x] Fechar conexão
- [x] Mudar diretório de trabalho
- [x] Baixar arquivos: automático, binário ou ASCII
- [x] Baixar pastas
- [x] Carregar arquivos
- [x] Carregar pastas
- [x] Excluir arquivo FTP
- [x] Renomear arquivo FTP
- [x] Criar diretório FTP
- [x] Excluir diretório FTP
- [x] Invocar comando FTP
- [x] Sincronizar diretórios: baixar ou enviar

## Ações do desktop: CyberArk

Fonte: https://learn.microsoft.com/en-us/power-automate/desktop-flows/actions-reference/cyberark
- [x] Obter senha do CyberArk

## Ações do desktop: Active Directory

Fonte: https://learn.microsoft.com/en-us/power-automate/desktop-flows/actions-reference/activedirectory
- [x] Conectar ao servidor
- [x] Fechar conexão
- [x] Criar grupo
- [x] Obter informações do grupo
- [x] Obter membros do grupo
- [x] Modificar grupo
- [x] Criar objeto
- [x] Excluir objeto
- [x] Mover objeto
- [x] Renomear objeto
- [x] Criar usuário
- [x] Obter informações do usuário
- [x] Modificar usuário
- [x] Desbloquear usuário
- [x] Atualizar informações do usuário

## Ações do desktop: AWS

Fonte: https://learn.microsoft.com/en-us/power-automate/desktop-flows/actions-reference/aws
- [x] Criar sessão EC2
- [x] Encerrar sessão EC2
- [x] Iniciar instância EC2
- [x] Parar instância EC2
- [x] Reiniciar instância EC2
- [x] Obter instâncias EC2 disponíveis
- [x] Descrever instâncias
- [x] Criar instantâneo
- [x] Descrever instantâneos
- [x] Excluir instantâneo
- [x] Criar volume
- [x] Anexar volume
- [x] Desanexar volume
- [x] Descrever volumes
- [x] Excluir volume

## Ações do desktop: Azure

Fonte: https://learn.microsoft.com/en-us/power-automate/desktop-flows/actions-reference/azure
- [x] Criar sessão
- [x] Encerrar sessão
- [x] Obter assinaturas
- [x] Obter grupos de recursos
- [x] Criar grupo de recursos
- [x] Excluir grupo de recursos
- [x] Obter discos
- [x] Anexar disco
- [x] Desanexar disco
- [x] Criar disco gerenciado
- [x] Excluir disco
- [x] Obter instantâneos
- [x] Criar instantâneo
- [x] Excluir instantâneo
- [x] Obter máquinas virtuais
- [x] Descrever máquina virtual
- [x] Iniciar máquina virtual
- [x] Parar máquina virtual
- [x] Desligar máquina virtual
- [x] Reiniciar máquina virtual

## Ações do desktop: Google Cognitive

Fonte: https://learn.microsoft.com/en-us/power-automate/desktop-flows/actions-reference/googlecognitive
- [x] Analisar sentimento
- [x] Analisar entidades
- [x] Analisar sintaxe
- [x] Detecção de rótulos
- [x] Detecção de pontos de referência
- [x] Detecção de texto
- [x] Detecção de logotipo
- [x] Detecção de propriedades da imagem
- [x] Detecção de pesquisa segura

## Ações do desktop: IBM Cognitive

Fonte: https://learn.microsoft.com/en-us/power-automate/desktop-flows/actions-reference/ibmcognitive
- [x] Converter documento
- [x] Traduzir
- [x] Identificar idioma
- [x] Analisar tom
- [x] Classificar imagem

## Ações do desktop: Microsoft Cognitive

Fonte: https://learn.microsoft.com/en-us/power-automate/desktop-flows/actions-reference/microsoftcognitive
- [x] Verificação ortográfica
- [x] Analisar imagem
- [x] Descrever imagem
- [x] OCR
- [x] Marcar imagem
- [x] Detectar idioma
- [x] Frases-chave
- [x] Sentimento

## Ações do desktop: Registro em log

Fonte: https://learn.microsoft.com/en-us/power-automate/desktop-flows/actions-reference/logging
- [x] Registrar mensagem: nível informação, aviso ou erro

## Ações do desktop: Gatilhos

Fonte: https://learn.microsoft.com/en-us/power-automate/desktop-flows/actions-reference/triggers
- [x] Gatilho de evento de elemento: clique ou teclado, com modificadores, botão, tecla, pressionar ou soltar
- [x] Modo de agendamento do gatilho: uma vez ou sequencial, com tempo limite

## Ações do desktop: Filas de trabalho

Fonte: https://learn.microsoft.com/en-us/power-automate/desktop-flows/actions-reference/workqueues
- [x] Processar itens da fila: filtro FetchXML e repetição automática
- [x] Atualizar item da fila: processado ou exceção, com notas
- [x] Adicionar item à fila: prioridade alta, normal ou baixa, entrada, expiração e referência única
- [x] Adicionar vários itens à fila: a partir de tabela
- [x] Recolocar item com atraso
- [x] Atualizar notas de processamento: ou limpar
- [x] Obter itens da fila por filtro

## Ações do desktop: Conectores de nuvem

Fonte: https://learn.microsoft.com/en-us/power-automate/desktop-flows/actions-reference/cloudconnectors
- [~] Conectores já incluídos: Dataverse, SharePoint, Excel Online, Forms, Teams, Outlook, OneDrive (dois), OneNote, RSS e Word Online — os conectores do SuperOffice
- [x] Adicionar outros conectores: pela biblioteca de ativos
- 2ª fase Incorporar referência de conexão (multiusuário)
- 2ª fase Usar conexão própria no console (multiusuário)
- [x] Enviar arquivo a conector: converter antes para binário

## Ações do desktop: SAP

Fonte: https://learn.microsoft.com/en-us/power-automate/desktop-flows/actions-reference/sap
- [~] Iniciar SAP — pelo SAP instalado; sem SAP aqui para testar
- [~] Anexar ao SAP em execução — pelo SAP instalado; sem SAP aqui para testar
- [~] Criar nova sessão SAP — pelo SAP instalado; sem SAP aqui para testar
- [~] Selecionar item de navegação SAP — pelo SAP instalado; sem SAP aqui para testar
- [~] Selecionar item de menu SAP — pelo SAP instalado; sem SAP aqui para testar
- [~] Fechar conexão SAP — pelo SAP instalado; sem SAP aqui para testar
- [~] Iniciar transação SAP — pelo SAP instalado; sem SAP aqui para testar
- [~] Encerrar transação SAP — pelo SAP instalado; sem SAP aqui para testar
- [~] Clicar em elemento SAP — pelo SAP instalado; sem SAP aqui para testar
- [~] Obter detalhes de elemento SAP — pelo SAP instalado; sem SAP aqui para testar
- [~] Preencher campo de texto SAP — pelo SAP instalado; sem SAP aqui para testar

## Ações do desktop: Teste

Fonte: https://learn.microsoft.com/en-us/power-automate/desktop-flows/actions-reference/testing
- [x] Testar um fluxo da área de trabalho: entradas e saídas
- [x] Testar um subfluxo: só subfluxos locais
- [x] Validar (Assert): expressão e mensagem de falha

## Ações do desktop: Ambiente do Power Automate

Fonte: https://learn.microsoft.com/en-us/power-automate/desktop-flows/actions-reference/powerautomateenvironment
- [x] Obter metadados do ambiente
- [x] Obter metadados do fluxo: por exemplo nome, ID e subfluxo atual
- [x] Recuperar variável de ambiente
- [x] Recuperar variáveis de ambiente: aceita resultado parcial

## Ações do desktop: Variáveis secretas

Fonte: https://learn.microsoft.com/en-us/power-automate/desktop-flows/actions-reference/powerautomatesecretvariables
- [x] Obter credencial

## Ações do desktop: Power Platform

Fonte: https://learn.microsoft.com/en-us/power-automate/desktop-flows/actions-reference/power-platform
- [x] Executar Power App: abre aplicativo, passa entradas, recebe saídas e chama subfluxos locais

## Desktop: exceções das ações

Fonte: https://learn.microsoft.com/en-us/power-automate/desktop-flows/actions-reference (seção "Exceptions" de cada grupo; nomes resumidos, não é a lista integral)
- [x] Variáveis: índice fora do intervalo, tipo incompatível, coluna inexistente, falha ao ler CSV, JSON ou objeto
- [x] Script: falha do script, tempo esgotado, pasta não encontrada
- [x] Sistema: aplicativo ou arquivo não encontrado, acesso negado, processo inexistente, tempo esgotado
- [x] Estação de trabalho: impressora, captura, resolução, som e modo não interativo
- [x] Arquivo: origem, destino ou arquivo inexistente; falha ao ler, gravar, mover ou converter
- [x] Pasta: pasta inexistente; falha ao listar, criar, copiar, mover ou renomear
- [x] Compactação: arquivo ZIP inválido ou não encontrado; falha ao compactar
- [x] Interface: janela ou elemento não encontrado; clique, escrita, captura ou extração com falha
- [x] Navegador: URL inválida, falha ao abrir, elemento não encontrado, JavaScript com falha
- [x] Excel: documento, planilha, linha ou coluna não encontrados; macro ou gravação com falha
- [x] Word: aplicativo não instalado, documento ausente ou só leitura
- [x] Banco de dados: conexão inválida, provedor ausente, erro no SQL
- [x] E-mail e Outlook: autenticação, pasta ou anexo inexistente, falha no envio
- [x] Caixas de mensagem: não abrem em modo não interativo
- [x] Mouse e teclado: imagem ou texto não encontrado, teclas inválidas, fora da tela
- [x] Texto: posição fora do intervalo, conversão ou regex inválida
- [x] PDF: arquivo ausente, senha inválida, página fora do intervalo
- [x] CMD: sessão fechada, pasta inexistente, tempo esgotado
- [x] OCR: mecanismo não criado, idioma não instalado, tempo esgotado
- [x] Criptografia: falha ao criptografar, descriptografar ou gerar hash
- [x] Serviços: serviço não encontrado, já em execução ou parado
- [x] XML: documento ou XPath inválido, atributo inexistente
- [x] FTP: login, conexão, permissão e transferência
- [x] Executar fluxo: fluxo filho falhou ou esgotou o tempo

## Desktop: formas de executar

Fontes: https://learn.microsoft.com/en-us/power-automate/desktop-flows/trigger-desktop-flows , https://learn.microsoft.com/en-us/power-automate/desktop-flows/run-desktop-flows-url-shortcuts , https://learn.microsoft.com/en-us/power-automate/desktop-flows/run-desktop-flows-via-keyboard-shortcuts , https://learn.microsoft.com/en-us/power-automate/desktop-flows/run-unattended-desktop-flows , https://learn.microsoft.com/en-us/power-automate/desktop-flows/run-desktop-flows-sequentially , https://learn.microsoft.com/en-us/power-automate/desktop-flows/run-desktop-flows-concurrently , https://learn.microsoft.com/en-us/power-automate/desktop-flows/run-desktop-flows-pip , https://learn.microsoft.com/en-us/power-automate/schedule-desktop-flows
- [x] Assistida local: pelo console
- [x] Por atalho na área de trabalho: criado no menu do fluxo
- [x] Por URL: navegador, Executar, prompt ou Agendador de Tarefas; usa ID ou nome
- [x] Por atalho de teclado do fluxo
- [x] Por fluxo de nuvem: ação Executar um fluxo criado com o desktop, até 70 execuções por minuto por conexão
- [x] Autônoma: entra na máquina, roda e sai
- [x] Reutilizar sessão do Windows: ligado na máquina
- [x] Vídeo da falha: últimos 60 segundos em execução autônoma, salvo na máquina
- [x] Fila por máquina: ordem por prioridade e hora
- [x] Simultânea no Windows Server: usuários diferentes
- [x] Picture-in-picture, sessão filha: janela própria, com só visualização e sempre no topo
- [x] Picture-in-picture, área de trabalho virtual (prévia): isolada, sem mouse, teclado ou imagem
- [x] Gatilho agendado (prévia): minuto, hora, dia, semana ou mês, com fuso
- [x] Habilitar, desabilitar, editar e excluir gatilho agendado
- [x] Execução perdida do agendamento: não é recuperada

## Desktop: notificações de execução

Fonte: https://learn.microsoft.com/en-us/power-automate/desktop-flows/runtime-notifications
- [x] Notificação do Windows: em execução, pausado, parado, êxito ou erro
- [x] Janela de monitoramento: todos os fluxos, com subfluxo e ação atuais
- [x] Sem notificações

## Desktop: logs e histórico

Fontes: https://learn.microsoft.com/en-us/power-automate/desktop-flows/configure-desktop-flow-logs , https://learn.microsoft.com/en-us/power-automate/desktop-flows/monitor-run-details , https://learn.microsoft.com/en-us/power-automate/desktop-flows/monitor-desktop-flow-runs , https://learn.microsoft.com/en-us/power-automate/desktop-flows/desktop-flow-activity , https://learn.microsoft.com/en-us/power-automate/desktop-flows/how-to/delete-desktop-flow-run-history , https://learn.microsoft.com/en-us/power-automate/desktop-flows/flowchart-flow-designer
- [x] Lista de execuções: data, fluxo, status e modo
- 2ª fase Atualização automática: até 50 execuções (portal)
- [x] Ver todas as execuções do mesmo fluxo pai
- [x] Detalhes da execução: pais, início e linha do tempo do status
- [x] Detalhes por ação: início, subfluxo, índice, nome e duração
- [~] Log progressivo: acompanha durante a execução, na versão 2 — na tela e no arquivo de registro
- [~] Versão do log: V1, V2 ou ambas — uma versão só
- [x] Nível do log: completo, depuração ou personalizado
- [x] Desativar log de uma ação: menu do nó
- [~] Desligar logs de ação: configuração do ambiente — por fluxo
- [x] Eventos da fila: guardados por 7 dias, ajustável
- [~] Atividade: abas de execuções, erros, máquinas e execuções atuais, com filtros — execuções, erros, atuais
- [x] Modelo do Power BI para a atividade
- [x] Copilot para analisar a atividade (prévia)
- [x] Excluir histórico em massa: tarefa no Dataverse

## Desktop: versões, modelos e recuperação

Fontes: https://learn.microsoft.com/en-us/power-automate/desktop-flows/version-control , https://learn.microsoft.com/en-us/power-automate/desktop-flows/create-desktop-flow-templates , https://learn.microsoft.com/en-us/power-automate/desktop-flows/how-to/restore-deleted-desktop-flow , https://learn.microsoft.com/en-us/power-automate/desktop-flows/how-to/share-export-desktop-flows , https://learn.microsoft.com/en-us/power-automate/desktop-flows/alm/alm-diff
- [x] Salvar rascunho: não altera a versão publicada
- [x] Publicar: versão usada pelo console e pela nuvem
- [x] Histórico de versões: data, usuário e marca (mais recente, publicada, antes publicada)
- [x] Ver versão: só leitura
- [x] Restaurar versão: vira o rascunho mais recente
- [x] Comparar duas versões: ações, subfluxos, variáveis, elementos e imagens
- [x] Criar modelo: Salvar como, tipo Modelo
- [x] Publicar modelo: exigido para criar fluxos a partir dele
- [x] Criar fluxo a partir de modelo: cópia independente
- [x] Gerenciar modelo: editar, renomear, excluir, copiar, etiquetas e propriedades
- 2ª fase Compartilhar modelo (multiusuário)
- [x] Recuperar fluxo excluído: por solução ou cópia do ambiente
- [x] Recuperar ações pelos dados locais: arquivo script.robin da pasta do console

## Desktop: casos de teste

Fonte: https://learn.microsoft.com/en-us/power-automate/desktop-flows/test-desktop-flows
- [x] Novo caso de teste: nome e fluxo a testar
- [x] Aba Testes no console
- [x] Executar teste: pelo console ou designer
- [x] Resultado: Aprovado ou Reprovado, com mensagem da validação
- [x] Várias validações por teste

## Desktop: ações personalizadas

Fontes: https://learn.microsoft.com/en-us/power-automate/desktop-flows/create-custom-actions , https://learn.microsoft.com/en-us/power-automate/desktop-flows/upload-custom-actions , https://learn.microsoft.com/en-us/power-automate/desktop-flows/use-custom-actions , https://learn.microsoft.com/en-us/power-automate/desktop-flows/custom-actions
- [x] Criar módulo: biblioteca de classes .NET Framework 4.7.2
- [x] Descrições e nome amigável: arquivo Resources.resx, com traduções
- [x] Exceções próprias da ação
- [x] Categorias, subcategorias e ordem
- [x] Ação condicional: devolve verdadeiro ou falso
- [x] Seletores: variações de uma mesma ação
- [x] Assinar DLLs e empacotar em .cab
- [x] Enviar ao ambiente: até 30 MB
- [x] Editar, atualizar e excluir grupo
- [~] Compartilhar: usuário, usuário com compartilhamento ou coproprietário — só nesta máquina
- [x] Incluir no fluxo: pela biblioteca de ativos

## Desktop: Copilot

Fontes: https://learn.microsoft.com/en-us/power-automate/desktop-flows/copilot-in-power-automate-for-desktop , https://learn.microsoft.com/en-us/power-automate/desktop-flows/create-flow-using-ai-recorder , https://learn.microsoft.com/en-us/power-automate/desktop-flows/repair-at-runtime
- [x] Criar fluxo por linguagem natural (prévia)
- [x] Acrescentar ações a fluxo existente (prévia)
- [x] Tirar dúvidas do produto
- [x] Resumir ações e subfluxos
- [ ] Gravar com Copilot: descontinuado
- [x] Reparo durante a execução: aplicar sempre, uma vez, manual ou cancelar; será substituído pelo autorreparo

## Desktop: máquinas, filas e conexões

Fontes: https://learn.microsoft.com/en-us/power-automate/desktop-flows/manage-machines , https://learn.microsoft.com/en-us/power-automate/desktop-flows/manage-machine-groups , https://learn.microsoft.com/en-us/power-automate/desktop-flows/hosted-machines , https://learn.microsoft.com/en-us/power-automate/desktop-flows/hosted-machine-groups , https://learn.microsoft.com/en-us/power-automate/desktop-flows/monitor-desktop-flow-queues , https://learn.microsoft.com/en-us/power-automate/desktop-flows/work-queues-manage , https://learn.microsoft.com/en-us/power-automate/desktop-flows/work-queues-bulk-import , https://learn.microsoft.com/en-us/power-automate/desktop-flows/desktop-flow-connections
- [x] Registrar máquina no ambiente
- [x] Modo de manutenção: para as execuções da máquina ou grupo
- [x] Compartilhar ou excluir máquina
- [x] Grupo de máquinas: criar, entrar com senha e trocar
- [x] Máquina hospedada
- [x] Grupo hospedado: ajusta a quantidade de robôs à carga
- [x] Fila de execuções: Em execução, Na fila e Próxima
- [x] Prioridade da execução: Alta ou Normal
- [x] Mover para o topo
- [x] Cancelar execução do fluxo pai
- [x] Criar fila de trabalho: nome, descrição, chave e SLA
- [x] Editar, compartilhar ou excluir fila
- [x] Criar ou editar item da fila
- [x] Status do item: na fila, processando, processado, em espera e exceções
- [x] SLA da fila: tempo de vida e limite de risco
- [x] Importar itens em massa: CSV, Excel ou fluxo de nuvem
- [x] Conexão com usuário e senha ou credencial
- [x] Conexão por entrada na conta: só execuções assistidas

## Desktop: compartilhamento

Fontes: https://learn.microsoft.com/en-us/power-automate/desktop-flows/manage , https://learn.microsoft.com/en-us/power-automate/desktop-flows/run-only-user-role
- [x] Compartilhar fluxo: com permissões por pessoa
- [x] Alterar ou remover acesso
- [x] Só execução: usuário roda sem editar
- [x] Reatribuir proprietário
- [x] Duplicar fluxo: Salvar como, no portal

## Desktop: solução de problemas

Fonte: https://learn.microsoft.com/en-us/power-automate/desktop-flows/troubleshooter
- [x] Diagnóstico de conectividade
- [x] Diagnóstico de entrada na conta
- [x] Diagnóstico do Dataverse
- [x] Diagnóstico de automação de interface e web
- [x] Diagnóstico de picture-in-picture
- [x] Diagnóstico de instalação: tipo, .NET, WebView2 e Windows Update
- [x] Diagnóstico de conectividade para execução pela nuvem
- [x] Log detalhado: liga e desliga, com aviso no console
- [x] Exportar logs: arquivo .zip

## Desktop: atalhos de teclado

Fontes: https://learn.microsoft.com/en-us/power-automate/desktop-flows/debugging-flow , https://learn.microsoft.com/en-us/power-automate/desktop-flows/designer-workspace , https://learn.microsoft.com/en-us/power-automate/desktop-flows/flowchart-flow-designer , https://learn.microsoft.com/en-us/power-automate/desktop-flows/ui-elements
- [x] F5: executar
- [x] Ctrl+Pause: pausar
- [x] F11: passar por cima, no modo de passos
- [x] Shift+F11: sair do subfluxo, no modo de passos
- [x] Ctrl+S: salvar
- [x] Ctrl+F: pesquisar no fluxo
- [x] Ctrl+clique esquerdo: capturar elemento de interface
- [x] F2: renomear elemento de coleção
- [x] Tab e Shift+Tab: próximo e anterior no fluxograma
- [x] Setas: navegar entre nós
- [x] Enter: abrir propriedades do nó
- [x] Shift+F10 ou tecla de aplicativos: menu do nó
- [x] Delete: excluir nós
- [x] Ctrl+X: recortar nós
- [x] Ctrl+C: copiar nós
- [x] Ctrl+V: colar nós
- [x] Ctrl+Z: desfazer
- [x] Ctrl+Y: refazer
- [x] Ctrl+B: abrir subfluxo ou fluxo chamado
- [x] Alt+F5: executar a partir do nó
- [x] Ctrl+Shift+setas: mover nó na tela
- [x] Shift+Alt+setas: mudar ordem de execução
<!--/inventario-->

## Autoavaliação
Último teste: 20 de 20 partes de tela em 29/12/2026. Na rodada completa passaram 18; `desk` e `atalhos` falharam por um defeito real de clique duplo, corrigido, e passaram na repetição. O contador marcou 279 de 280 comandos: `dk_modulos` é acionado em `fluxos-modulos`, mas a contagem se perdia ao trocar de página (corrigido no teste; a rodada completa não foi refeita). Testes internos: 64 passaram e 1 falhou (`depurador`), corrigido e repetido sem falha.

**Nota: 6/10** pela régua da paridade. O designer de desktop, o depurador, o editor de nuvem, os conectores, a mineração, as filas e as soluções funcionam e têm teste. Falta cerca de um quinto das funções, e outra parte só existe em rede.

Pior que o original:
- Os gatilhos e as agendas só valem com o SuperOffice aberto.
- Mouse, teclado, janelas, SAP e Access foram construídos, mas nunca rodaram de verdade aqui: nos testes são simulados para não mexer na tela da pessoa.
- Criar fluxo por descrição e as ações de IA dependem do modelo local, que erra mais que o da nuvem.
- As fórmulas de uma planilha não são recalculadas pela ação de Excel; o valor muda quando a planilha é aberta.
- O leitor de texto em imagem usa o que já estiver instalado no Windows.

Diferenças propositais:
- Toda ação que mexe no computador ou sai para a rede pede autorização, e mudar o fluxo derruba a autorização.
- Os scripts e módulos rodam no .NET que já vem no Windows, com C# 5.
- Um campo que só tem `@{expressão}` mantém o tipo do valor; no original ele vira texto.

Escrito e ainda fora do programa (não conta como pronto): imagens e coleções, agenda de fluxos de desktop, vídeo da falha, ação generativa, próximas ações sugeridas, atividade respondida pela IA e levada ao BI, ações favoritas, ordem dos subfluxos e filtro de variáveis.

Bugs conhecidos: nenhum aberto que os testes tenham mostrado. Mouse, teclado e janelas de verdade não foram testados, então pode haver defeito ali.

Corrigidos nesta validação: clicar, usar o teclado e clicar de novo abria a ação como se fosse duplo clique; o duplo clique de verdade não abria a ação; faltava o botão Autorizar nos fluxos de desktop; o depurador e a fila da máquina não funcionavam entre dois programas; restaurar um fluxo excluído; a paginação do Excel era ignorada; laços paralelos aninhados embaralhavam a ordem; a tela recarregava sem parar depois de um gatilho; a ação "Formulário personalizado" não abria; "Executar daqui" falhava com variáveis de ações puladas; o comando de expressão aparecia no app Agentes, onde não funciona. Antes: a Central de automação contava dias errados; "Ajustar à tela" deixava parte do fluxo de fora; o depurador seguia dizendo "Em execução" ao parar duas vezes no mesmo ponto.
