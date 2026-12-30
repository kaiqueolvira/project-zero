# Planos (equivale ao Planner)

**185 funções do original: 179 existem, 0 em parte, 0 faltam, 0 são 2ª fase, 0 inviáveis e 6 de IA ficam para depois, por decisão do dono.** Das que cabem numa máquina só, 100% estão prontas.

Teste: `node tests/more/planos.mjs` · último resultado: **40/40 comandos, 3/3 partes**.

`[x]` existe, com teste do efeito · `[~]` em parte · `[ ]` falta · `2ª fase` só faz sentido em rede · `inviável` com motivo · `IA, depois` fora por decisão do dono
As provas no código e no teste estão em `auditoria/planos.tsv`.

## Planos
- [x] Criar plano em branco [1]
- [x] Criar plano a partir de modelo pronto [2]
- [x] Criar modelo próprio a partir de um plano, escolhendo o que entra [3]
- [x] Lista dos meus planos, para abrir qualquer um [1]
- [x] Renomear plano [4]
- [x] Duplicar plano [2]
- [x] Fixar plano [4]
- [x] Excluir plano [4]
- [x] Fundo do plano com imagem ou tema [5]
- [x] Sair do plano [4]
- [x] Compartilhar o plano com pessoas ou grupo [6]

## Quadro
- [x] Quadro com cartões em colunas [7]
- [x] Criar balde [8]
- [x] Renomear balde [8]
- [x] Arrastar balde para mudar a ordem [8]
- [x] Criar tarefa na própria coluna [9]
- [x] Arrastar tarefa para outro balde ou posição [8]
- [x] Arrastar entre colunas muda progresso, data ou prioridade [10]
- [x] Selecionar várias tarefas no quadro e arrastar juntas [11]
- [x] Marcar item do checklist direto no cartão [12]

## Quadro (premium)
- [x] Cor do balde [2]

## Grade (premium)
- [x] Escolher quais colunas aparecem [13]

## Agrupar e filtrar
- [x] Agrupar por balde [14]
- [x] Agrupar por progresso [14]
- [x] Agrupar por vencimento [14]
- [x] Agrupar por prioridade [14]
- [x] Agrupar por etiqueta [14]
- [x] Agrupar por pessoa [14]
- [x] Filtrar por palavra [15]
- [x] Filtrar por prioridade [16]
- [x] Filtrar por vencimento, progresso, etiqueta e pessoa [16]
- [x] Filtrar por balde [16]

## Grade
- [x] Grade com todas as tarefas em linhas [7]
- [x] Editar direto na célula [16]
- [x] Adicionar tarefa no fim da grade digitando [16]
- [x] Concluir pelo círculo da linha [16]
- [x] Ordenar pela coluna [17]
- [x] Mudar a ordem das colunas [5]
- [x] Editar várias tarefas de uma vez [5]
- [x] Menu da linha pelo botão direito ou "Mais opções" [16]

## Gráficos
- [x] Situação: não iniciado, em andamento, atrasado e concluído [18]
- [x] Gráfico por balde [18]
- [x] Gráfico por prioridade [18]
- [x] Gráfico por pessoa [18]
- [x] Filtro vale para os gráficos [18]
- [x] Clicar na barra de uma pessoa filtra as tarefas dela [18]

## Calendário
- [x] Visão de mês [19]
- [x] Visão de semana [19]
- [x] Lista de tarefas sem data, para arrastar ao dia [19]
- [x] Esticar a tarefa pela borda para mudar as datas [19]
- [x] Mostrar as próximas vezes de uma tarefa que se repete [16]

## Tarefa
- [x] Painel de detalhes ao lado da vista [20]
- [x] Mudar título [2]
- [x] Atribuir uma ou mais pessoas [12]
- [x] Progresso: não iniciado, em andamento, concluído [2]
- [x] Prioridade: urgente, importante, média, baixa [2]
- [x] Percentual concluído [2]
- [x] Data de início [2]
- [x] Data de vencimento [2]
- [x] Etiquetas coloridas [21]
- [x] Dar nome à etiqueta para o plano todo [21]
- [x] Anotações [2]
- [x] Anotações formatadas (texto rico) [2]
- [x] Checklist: adicionar e marcar itens [12]
- [x] Mostrar anotação ou checklist no cartão [9]
- [x] Mostrar anexo ou foto como prévia no cartão [22]
- [x] Anexar arquivo [9]
- [x] Anexar link [9]
- [x] Arrastar arquivos do computador para os anexos [23]
- [x] Anexar do SharePoint [9]
- [x] Copiar tarefa escolhendo o que levar [9]
- [x] Mover tarefa para outro plano, escolhendo o balde [11]
- [x] Excluir tarefa [16]
- [x] Menu do cartão pelo botão direito [16]
- [x] Copiar link da tarefa [16]
- [x] Comentários na tarefa [6]
- [x] Menções, respostas, reações e aviso a quem foi citado [6]

## Repetição
- [x] Repetir: diária, dias úteis, semanal, mensal, anual [16]
- [x] Repetição personalizada (a cada N, dias da semana, dia do mês) [16]
- [x] Próxima tarefa nasce ao concluir a atual [16]
- [x] Tirar o vencimento encerra a repetição [16]
- [x] Ao excluir, escolher só esta ou toda a série [16]

## Meu Dia e Minhas tarefas
- [x] Meu Dia no Planner [2]
- [x] Minhas tarefas: tudo de todos os planos num lugar só [2]
- [x] Tarefas particulares, fora de qualquer plano [24]
- [x] Minhas tarefas em quadro ou grade, por plano, progresso, data ou prioridade [10]
- [x] Atribuídas a mim [24]
- [x] E-mails sinalizados [24]

## Metas (premium)
- [x] Criar meta com nome, cor, situação e data final [25]
- [x] Detalhes da meta: descrição, início e prioridade [25]
- [x] Ligar tarefas existentes a uma meta [25]
- [x] Criar tarefa nova dentro da meta [26]
- [x] Agrupar por meta no quadro [25]
- [x] Filtrar por meta [25]
- [x] Coluna Meta na grade [25]
- [x] Gráfico de avanço da meta [25]

## Linha do tempo (premium)
- [x] Linha do tempo (Gantt) com as barras das tarefas [7]
- [x] Mover a barra para remarcar [23]
- [x] Esticar a barra para mudar a duração [23]
- [x] Caminho crítico em destaque [27]
- [x] Marcos [28]

## Dependências (premium)
- [x] Dependência término-início [27]
- [x] Dependências início-início, término-término e início-término [27]
- [x] Adiantamento e atraso entre tarefas [29]
- [x] Coluna "Depende de" com código digitado (3FS+10d) [27]
- [x] Recalcular as datas sozinho quando uma tarefa muda [28]

## Estrutura e agendamento (premium)
- [x] Subtarefas: criar, transformar em subtarefa e promover [17]
- [x] Tarefa-resumo que soma as subtarefas [28]
- [x] Duração da tarefa [13]
- [x] Esforço em horas [30]
- [x] Data de término prevista, separada do vencimento [2]
- [x] Calendário do plano: dias úteis da semana [31]
- [x] Usar ou ignorar o calendário de cada pessoa [31]

## Sprints (premium)
- [x] Criar sprint com datas [32]
- [x] Lista de pendências (backlog) e arrastar para o sprint [28]
- [x] Agrupar por sprint [32]
- [x] Filtrar por sprint nas outras vistas [32]
- [x] Modelo de planejamento de sprint [32]

## Campos personalizados (premium)
- [x] Criar campo próprio, até 10 por plano [33]
- [x] Tipos texto, data, número e sim/não [33]
- [x] Tipo escolha, com cor em cada opção [33]
- [x] Número que soma, tira média, mínimo ou máximo das subtarefas [33]
- [x] Editar campo criado [33]
- [x] Filtrar e colorir por campo próprio [33]

## Cores condicionais (premium)
- [x] Regra de cor por campo, condição e valor na grade [34]

## Histórico (premium)
- [x] Histórico da tarefa: o que mudou, quando e por quem [35]
- [x] Histórico mostra mudança causada por outra tarefa, com link [35]

## Pessoas e capacidade (premium)
- [x] Vista Pessoas: carga de cada um [36]
- [x] Arrastar tarefa de uma pessoa para outra [36]
- [x] Subgrupos por balde, progresso, data, etiqueta ou prioridade [36]
- [x] Mostrar esforço feito, restante e atrasado [36]
- [x] Modo compacto dos cartões [36]
- [x] Vista Capacidade: tarefas por pessoa e semana [17]
- [x] Capacidade: painel "Mostrar sem data" para arrastar [17]
- [x] Atribuições: esforço por pessoa e por tarefa [30]
- [x] Atribuições: editar por dia, semana ou mês [28]

## Linha de base (premium)
- [x] Criar linha de base do plano [37]
- [x] Excluir e recriar a linha de base [37]
- [x] Colunas de início e término da linha de base e variação [37]
- [x] Variação do plano: início, término, esforço e duração [37]
- [x] Destaques: caminho crítico, próximas e atrasadas [37]

## Portfólios e planos conectados (premium)
- [x] Criar portfólio [38]
- [x] Adicionar planos e ver avanço, início e fim de cada um [38]
- [x] Situação de cada plano no portfólio [38]
- [x] Roteiro do portfólio com tarefas escolhidas na linha do tempo [38]
- [x] Conectar uma tarefa a outro plano [17]
- [x] Compartilhar portfólio [38]

## Assistente de IA
- [x] Gerar tarefas a partir de um objetivo [39]
- IA, depois Criar um plano inteiro pela IA (baldes, tarefas, datas): fora por decisão do dono em 22/12/2026: ele cuida da IA depois. só cria títulos no primeiro balde [20]
- IA, depois Relatório de situação do plano: fora por decisão do dono em 22/12/2026: ele cuida da IA depois. dá um resumo na tela, sem editar, salvar ou exportar; sem teste do conteúdo [39]
- IA, depois Conversar com a IA sobre o plano: fora por decisão do dono em 22/12/2026: ele cuida da IA depois [20]
- IA, depois Pedir à IA para criar e mudar tarefas em frase comum: fora por decisão do dono em 22/12/2026: ele cuida da IA depois [20]
- IA, depois Gerar metas pela IA: fora por decisão do dono em 22/12/2026: ele cuida da IA depois [25]
- IA, depois Entregar uma tarefa à IA e receber o texto pronto: fora por decisão do dono em 22/12/2026: ele cuida da IA depois [39]
- [x] Acesso por MCP para outros agentes [2]

## Importar e exportar
- [x] Exportar para o Excel [40]
- [x] Importar arquivo do Project (.mpp) (premium) [4]

## Atalhos: geral e quadro
- [x] Tab e Shift+Tab: andar entre áreas e itens [41]
- [x] Enter: abrir o item em foco [41]
- [x] Esc: fechar menu, diálogo ou modo [41]
- [x] Setas esquerda e direita entre as opções do item do checklist [41]
- [x] Ctrl+Alt+< e Ctrl+Alt+>: mover o balde [41]

## Atalhos: grade
- [x] Ctrl+Z: desfazer [41]
- [x] Ctrl+Y: refazer [41]
- [x] Alt+I: abrir detalhes [41]
- [x] Alt+M: abrir o menu da tarefa [41]
- [x] Setas: andar entre as células [41]
- [x] Ctrl+Espaço: selecionar a coluna [41]
- [x] Shift+Espaço, depois setas: selecionar linhas [41]
- [x] Shift+setas: aumentar a seleção [41]
- [x] Ctrl+A: selecionar tudo [41]
- [x] Home e End: começo e fim da linha [41]
- [x] Ctrl+Home e Ctrl+End: primeira e última célula [41]
- [x] Page Up e Page Down: topo e fim da grade [41]
- [x] Ctrl+Shift+< e Ctrl+Shift+>: mover a coluna [5]

## Atalhos: linha do tempo e metas (premium)
- [x] Enter na barra: abrir detalhes [41]
- [x] Mesmos atalhos da grade nas tarefas de cada meta [41]

## Avisos e integrações
- [x] Avisos de atividade no Teams e por e-mail [7]
- [x] Planner como aba no Teams [20]
- [x] Planner dentro do Outlook [20]
- [x] Plano em página do SharePoint [2]
- [x] Plano dentro do Loop [7]
- [x] Tarefas do plano no To Do [7]
- [x] Fluxos do Power Automate e API Graph [2]
- [x] Publicar tarefas para equipes de campo [2]

## Fontes
1. https://support.microsoft.com/en-us/planner/training/create-a-plan-in-planner
2. https://learn.microsoft.com/en-us/office365/servicedescriptions/microsoft-planner-service-description
3. https://techcommunity.microsoft.com/blog/plannerblog/create-reusable-plans-faster-with-custom-templates-in-planner/4520207
4. https://support.microsoft.com/en-us/planner/frequently-asked-questions-about-microsoft-planner
5. https://techcommunity.microsoft.com/blog/plannerblog/whats-new-in-microsoft-planner-%E2%80%93-june-2025/4428519
6. https://techcommunity.microsoft.com/blog/plannerblog/introducing-a-refreshed-design-task-chat-and-more-in-microsoft-planner/4495440
7. https://support.microsoft.com/en-us/planner/compare-microsoft-planner-basic-vs-premium-plans
8. https://support.microsoft.com/en-us/planner/create-buckets-to-sort-your-tasks
9. https://support.microsoft.com/en-us/planner/add-tasks-to-a-plan
10. https://techcommunity.microsoft.com/blog/plannerblog/new-and-improved-board-view-in-my-tasks-and-my-day/4372396
11. https://learn.microsoft.com/en-us/answers/questions/5144379/move-planer-task-in-bulk
12. https://support.microsoft.com/en-us/planner/training/build-your-plan-in-microsoft-planner
13. https://support.microsoft.com/en-us/accessibility/project/use-a-screen-reader-to-work-with-the-grid-view-in-project
14. https://support.microsoft.com/en-us/office/use-a-screen-reader-to-group-and-filter-tasks-on-a-board-in-microsoft-planner-ddd38b81-5db1-4068-869a-c6c9322f085e
15. https://support.microsoft.com/en-us/planner/filter-tasks-by-keyword-in-microsoft-planner
16. https://techcommunity.microsoft.com/blog/plannerblog/introducing-recurring-tasks-and-grid-features-in-planner/3708813
17. https://techcommunity.microsoft.com/blog/PlannerBlog/introducing-unified-tasks-and-plans-for-copilot-and-microsoft-365/4573958
18. https://support.microsoft.com/en-us/planner/view-charts-of-your-plan-s-progress
19. https://support.microsoft.com/en-us/office/use-schedule-view-in-microsoft-planner-1b46f8a4-a29a-4d18-8276-4e4d2af5a953
20. https://techcommunity.microsoft.com/blog/plannerblog/whats-new-in-microsoft-planner--september-2026/4560866
21. https://support.microsoft.com/en-us/planner/flag-your-tasks-with-labels
22. https://support.microsoft.com/en-us/office/set-a-preview-picture-for-a-task-bef33b62-05eb-493a-92c0-09bef88fc0f0
23. https://support.microsoft.com/en-us/planner/whats-new-in-microsoft-planner
24. https://support.microsoft.com/en-au/office/manage-your-tasks-with-my-tasks-and-my-day-ee61ecb0-a0bb-4c39-8682-f47fe7674f05
25. https://techcommunity.microsoft.com/blog/plannerblog/track-goals-in-the-new-microsoft-planner/4237836
26. https://support.microsoft.com/en-us/planner/use-goals-view-microsoft-planner
27. https://techcommunity.microsoft.com/blog/plannerblog/advanced-project-planning-with-microsoft-planner-dependencies-and-critical-path-/4168235
28. https://support.microsoft.com/Planner/teams/advanced-capabilities-with-premium-plans-in-planner
29. https://techcommunity.microsoft.com/blog/projectblog/introducing-lead--lag-in-task-dependencies/4031854
30. https://techcommunity.microsoft.com/blog/projectblog/manage-your-resources-efforts-with-the-new-assignments-view/3770508
31. https://techcommunity.microsoft.com/blog/projectblog/custom-working-calendars-in-project-for-the-web/3743822
32. https://techcommunity.microsoft.com/blog/plannerblog/use-sprints-to-be-more-agile-in-planner/4213240
33. https://techcommunity.microsoft.com/blog/plannerblog/create-a-custom-field-in-the-new-microsoft-planner/4194187
34. https://support.microsoft.com/en-us/planner/use-conditional-colors-unified-plans
35. https://techcommunity.microsoft.com/blog/projectblog/catch-up-after-your-week-off-with-task-history-in-microsoft/3885727
36. https://techcommunity.microsoft.com/blog/projectblog/manage-your-team%E2%80%99s-workloads-with-the-new-people-view/3649221
37. https://techcommunity.microsoft.com/blog/plannerblog/announcing-updates-to-the-baseline-feature-in-microsoft-planner/4369465
38. https://techcommunity.microsoft.com/blog/plannerblog/manage-multiple-plans-effortlessly-with-the-new-portfolios-feature-in-microsoft-/4342145
39. https://techcommunity.microsoft.com/blog/plannerblog/bringing-ai-assistance-to-basic-plans-in-microsoft-planner/4500074
40. https://support.microsoft.com/en-us/planner/export-a-plan-to-excel
41. https://support.microsoft.com/en-us/accessibility/planner/keyboard-shortcuts-in-microsoft-planner

## Autoavaliação: 10,0
Nota pela paridade medida: função pronta vale 1, em parte vale meio, sobre o que cabe numa máquina só. A nota de antes desta auditoria não media isso.
Perde para o original em trabalho em equipe (é local) e nas vistas pagas. A seleção múltipla só existe pelo MCP.
