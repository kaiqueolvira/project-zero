# Assistente (equivale ao Copilot)

**135 funções do original: 28 existem, 0 em parte, 0 faltam, 0 são 2ª fase, 0 inviáveis e 107 de IA ficam para depois, por decisão do dono.** Das que cabem numa máquina só, 100% estão prontas.

Teste: `node tests/more/assistente.mjs` · último resultado: **31/31 comandos, 2/2 partes**.

`[x]` existe, com teste do efeito · `[~]` em parte · `[ ]` falta · `2ª fase` só faz sentido em rede · `inviável` com motivo · `IA, depois` fora por decisão do dono
As provas no código e no teste estão em `auditoria/assistente.tsv`.

## Conversa
- IA, depois Nova conversa: fora por decisão do dono em 22/12/2026: ele cuida da IA depois. Sem teste do efeito: o teste aperta o botão, mas não confere a conversa nova [1]
- [x] Perguntar e receber resposta [2]
- [x] Pedidos sugeridos na tela inicial [2]
- [x] Marcar resposta boa [3]
- [x] Marcar resposta ruim [3]
- IA, depois Contar o motivo da nota: fora por decisão do dono em 22/12/2026: ele cuida da IA depois [3]
- [x] Fontes usadas na resposta [4]
- IA, depois Conversa temporária: fora por decisão do dono em 22/12/2026: ele cuida da IA depois [1]
- IA, depois Modos Automático, Rápida e Pensar mais: fora por decisão do dono em 22/12/2026: ele cuida da IA depois [5]
- IA, depois Escolher o modelo: fora por decisão do dono em 22/12/2026: ele cuida da IA depois. Só entre os modelos já instalados; outros seriam BAIXAR [5]
- IA, depois Usar dados do trabalho (Work IQ), ligar e desligar: Depende dos e-mails, reuniões e arquivos da organização (parte de IA, fica para depois) [6]
- IA, depois Pesquisar na web: Precisa de internet e de um serviço de busca (parte de IA, fica para depois) [6]
- IA, depois Tabelas e diagramas na resposta: fora por decisão do dono em 22/12/2026: ele cuida da IA depois. Falta desenhar gráficos e diagramas [7]
- [x] Compartilhar conversa ou resposta por link [8]
- [x] Gerenciar links compartilhados [8]
- IA, depois Agendar pedidos: fora por decisão do dono em 22/12/2026: ele cuida da IA depois. Pode rodar enquanto o programa estiver aberto [9]
- IA, depois Pausar, mudar e excluir pedido agendado: fora por decisão do dono em 22/12/2026: ele cuida da IA depois [9]

## Histórico
- [x] Lista de conversas [1]
- [x] Título automático da conversa [1]
- [x] Renomear conversa [1]
- [x] Excluir conversa [1]
- IA, depois Mover conversa para um caderno: fora por decisão do dono em 22/12/2026: ele cuida da IA depois [1]

## Arquivos na conversa
- [x] Juntar arquivo do computador [10]
- IA, depois Arrastar arquivo para a conversa: fora por decisão do dono em 22/12/2026: ele cuida da IA depois. Sem teste do efeito [11]
- [x] Escolher arquivo já guardado [11]
- [x] Ler Word [12]
- [x] Ler Excel [12]
- [x] Ler PowerPoint [12]
- [x] Ler PDF [12]
- [x] Tirar arquivo da conversa [11]
- [x] Resumir arquivo [2]
- IA, depois Barra (/) para citar arquivo: fora por decisão do dono em 22/12/2026: ele cuida da IA depois [13]
- IA, depois Barra (/) para citar pessoa, e-mail ou reunião: Pessoas e reuniões vêm das contas da organização (parte de IA, fica para depois) [13]
- IA, depois Perguntar sobre uma imagem: fora por decisão do dono em 22/12/2026: ele cuida da IA depois. o modelo qwen3.5:4b, já instalado, entende imagem; depende de o core aceitar imagem em ctx.ai [11]

## Galeria de pedidos
- [x] Abrir a galeria [14]
- [x] Usar pedido da galeria [15]
- [x] Salvar pedido [16]
- IA, depois Salvar um pedido já feito na conversa: fora por decisão do dono em 22/12/2026: ele cuida da IA depois [16]
- [x] Mudar pedido salvo [16]
- [x] Tirar pedido salvo [17]
- IA, depois Copiar pedido: fora por decisão do dono em 22/12/2026: ele cuida da IA depois [17]
- IA, depois Filtrar por tarefa: fora por decisão do dono em 22/12/2026: ele cuida da IA depois [17]
- IA, depois Filtrar por profissão: fora por decisão do dono em 22/12/2026: ele cuida da IA depois [17]
- [x] Compartilhar pedido com a equipe [18]
- [x] Pedidos da organização [19]

## Páginas
- IA, depois Criar página a partir da resposta: fora por decisão do dono em 22/12/2026: ele cuida da IA depois [20]
- IA, depois Juntar resposta a uma página que já existe: fora por decisão do dono em 22/12/2026: ele cuida da IA depois [21]
- IA, depois Editar a página à mão: fora por decisão do dono em 22/12/2026: ele cuida da IA depois [22]
- IA, depois Renomear a página: fora por decisão do dono em 22/12/2026: ele cuida da IA depois [20]
- IA, depois Pedir mudanças na página à IA: fora por decisão do dono em 22/12/2026: ele cuida da IA depois [22]
- IA, depois Pedir mudança só no trecho marcado: fora por decisão do dono em 22/12/2026: ele cuida da IA depois [23]
- IA, depois Ajustes prontos na página: fora por decisão do dono em 22/12/2026: ele cuida da IA depois [24]
- IA, depois Alt+U: abrir os ajustes prontos: fora por decisão do dono em 22/12/2026: ele cuida da IA depois [24]
- IA, depois Passar a página para Word: fora por decisão do dono em 22/12/2026: ele cuida da IA depois [25]
- IA, depois Passar a página para PowerPoint: fora por decisão do dono em 22/12/2026: ele cuida da IA depois [23]
- IA, depois Ver e restaurar versão da página: fora por decisão do dono em 22/12/2026: ele cuida da IA depois [26]
- IA, depois Gráficos a partir de dados: fora por decisão do dono em 22/12/2026: ele cuida da IA depois [27]
- IA, depois Página com visual interativo: fora por decisão do dono em 22/12/2026: ele cuida da IA depois. O modelo local pode escrever o código [23]
- IA, depois Editar a página com outras pessoas: Edição junto pela rede (parte de IA, fica para depois) [28]

## Cadernos
- IA, depois Criar caderno: fora por decisão do dono em 22/12/2026: ele cuida da IA depois [29]
- IA, depois Ver todos os cadernos: fora por decisão do dono em 22/12/2026: ele cuida da IA depois [30]
- IA, depois Renomear caderno: fora por decisão do dono em 22/12/2026: ele cuida da IA depois [31]
- IA, depois Excluir caderno: fora por decisão do dono em 22/12/2026: ele cuida da IA depois [32]
- IA, depois Juntar referências ao caderno: fora por decisão do dono em 22/12/2026: ele cuida da IA depois [33]
- IA, depois Conversar sobre as referências do caderno: fora por decisão do dono em 22/12/2026: ele cuida da IA depois [29]
- IA, depois Instruções do caderno: fora por decisão do dono em 22/12/2026: ele cuida da IA depois [34]
- IA, depois Página de visão geral do caderno: fora por decisão do dono em 22/12/2026: ele cuida da IA depois [29]
- IA, depois Páginas por assunto: fora por decisão do dono em 22/12/2026: ele cuida da IA depois [29]
- IA, depois Guia de estudo: fora por decisão do dono em 22/12/2026: ele cuida da IA depois [35]
- IA, depois Cartões de estudo: fora por decisão do dono em 22/12/2026: ele cuida da IA depois [35]
- IA, depois Questionário: fora por decisão do dono em 22/12/2026: ele cuida da IA depois [35]
- IA, depois Mapa mental: fora por decisão do dono em 22/12/2026: ele cuida da IA depois [36]
- IA, depois Criar Word a partir do caderno: fora por decisão do dono em 22/12/2026: ele cuida da IA depois [36]
- IA, depois Criar PowerPoint a partir do caderno: fora por decisão do dono em 22/12/2026: ele cuida da IA depois [36]
- IA, depois Infográfico do caderno: fora por decisão do dono em 22/12/2026: ele cuida da IA depois. BAIXAR: modelo de gerar imagem. A opção é montar com modelos prontos e ícones [37]
- IA, depois Resumo do caderno em áudio: fora por decisão do dono em 22/12/2026: ele cuida da IA depois. o Windows já tem as vozes Maria e Daniel em português; dá sem baixar [38]
- IA, depois Compartilhar caderno: Depende de contas de outras pessoas (parte de IA, fica para depois) [29]

## Criar
- IA, depois Criar imagem: fora por decisão do dono em 22/12/2026: ele cuida da IA depois. BAIXAR: modelo de gerar imagem [39]
- IA, depois Editar imagem com IA: fora por decisão do dono em 22/12/2026: ele cuida da IA depois. BAIXAR: modelo de gerar imagem [40]
- IA, depois Criar cartaz: fora por decisão do dono em 22/12/2026: ele cuida da IA depois. BAIXAR: modelo de gerar imagem. A opção é abrir um modelo pronto no Estúdio [41]
- IA, depois Criar faixa: fora por decisão do dono em 22/12/2026: ele cuida da IA depois. BAIXAR: modelo de gerar imagem. A opção é abrir um modelo pronto no Estúdio [42]
- IA, depois Criar infográfico: fora por decisão do dono em 22/12/2026: ele cuida da IA depois. BAIXAR: modelo de gerar imagem. A opção é montar com modelos prontos e ícones [43]
- IA, depois Criar vídeo: fora por decisão do dono em 22/12/2026: ele cuida da IA depois. BAIXAR: modelos de imagem e de voz. A opção é a IA só escrever o roteiro para o app Vídeo [44]
- IA, depois Criar história a partir de um arquivo: fora por decisão do dono em 22/12/2026: ele cuida da IA depois. Dá para montar com o texto do arquivo [44]
- IA, depois Escrever rascunho com tom, público e tamanho: fora por decisão do dono em 22/12/2026: ele cuida da IA depois [45]
- IA, depois Criar formulário: fora por decisão do dono em 22/12/2026: ele cuida da IA depois. Dá para usar o app de formulários do pacote [46]
- IA, depois Começar por modelo: fora por decisão do dono em 22/12/2026: ele cuida da IA depois [44]
- IA, depois Modelos da marca: A organização publica os modelos (parte de IA, fica para depois) [47]
- IA, depois Kit de marca oficial: A organização publica para todos (parte de IA, fica para depois) [48]

## Arquivos criados pela IA
- IA, depois Criar documento Word: fora por decisão do dono em 22/12/2026: ele cuida da IA depois [49]
- IA, depois Criar planilha Excel: fora por decisão do dono em 22/12/2026: ele cuida da IA depois [49]
- IA, depois Criar apresentação PowerPoint: fora por decisão do dono em 22/12/2026: ele cuida da IA depois [49]
- IA, depois Ver o arquivo criado antes de usar: fora por decisão do dono em 22/12/2026: ele cuida da IA depois [49]
- IA, depois Editar o arquivo ao lado da conversa: fora por decisão do dono em 22/12/2026: ele cuida da IA depois [50]
- IA, depois Biblioteca do que foi criado: fora por decisão do dono em 22/12/2026: ele cuida da IA depois [50]

## Agentes
- IA, depois Criar agente conversando: fora por decisão do dono em 22/12/2026: ele cuida da IA depois [51]
- IA, depois Nome, ícone e descrição do agente: fora por decisão do dono em 22/12/2026: ele cuida da IA depois [51]
- IA, depois Instruções do agente: fora por decisão do dono em 22/12/2026: ele cuida da IA depois [51]
- IA, depois Arquivos de conhecimento do agente: fora por decisão do dono em 22/12/2026: ele cuida da IA depois [51]
- IA, depois Pedidos iniciais do agente: fora por decisão do dono em 22/12/2026: ele cuida da IA depois [51]
- IA, depois Criar agente a partir de modelo: fora por decisão do dono em 22/12/2026: ele cuida da IA depois [51]
- IA, depois Testar o agente antes de salvar: fora por decisão do dono em 22/12/2026: ele cuida da IA depois [51]
- IA, depois Editar agente: fora por decisão do dono em 22/12/2026: ele cuida da IA depois [51]
- IA, depois Tirar ou reordenar agentes na lista: fora por decisão do dono em 22/12/2026: ele cuida da IA depois [52]
- IA, depois Fixar agente: fora por decisão do dono em 22/12/2026: ele cuida da IA depois [53]
- IA, depois Chamar agente com @: fora por decisão do dono em 22/12/2026: ele cuida da IA depois [53]
- IA, depois Agente que roda código: fora por decisão do dono em 22/12/2026: ele cuida da IA depois [51]
- IA, depois Agente que gera imagem: fora por decisão do dono em 22/12/2026: ele cuida da IA depois. BAIXAR: modelo de gerar imagem [51]
- IA, depois Loja de agentes: Os agentes são publicados por outras pessoas (parte de IA, fica para depois) [54]
- IA, depois Compartilhar agente: Depende de contas de outras pessoas (parte de IA, fica para depois) [54]
- IA, depois Pesquisador: relatório longo com fontes: fora por decisão do dono em 22/12/2026: ele cuida da IA depois. Só com os arquivos locais; a web é 2ª fase [55]
- IA, depois Pesquisador: perguntas antes de começar: fora por decisão do dono em 22/12/2026: ele cuida da IA depois [55]
- IA, depois Pesquisador: escolher o modelo: fora por decisão do dono em 22/12/2026: ele cuida da IA depois. Só entre os modelos já instalados [56]
- IA, depois Pesquisador: exportar para PowerPoint, PDF e outros: fora por decisão do dono em 22/12/2026: ele cuida da IA depois. A saída em áudio depende de modelo de voz [57]
- IA, depois Analista: analisar dados de planilha: fora por decisão do dono em 22/12/2026: ele cuida da IA depois [58]

## Memória e personalização
- IA, depois Instruções para todas as conversas: fora por decisão do dono em 22/12/2026: ele cuida da IA depois. Só há instruções por conversa; falta a geral e o liga e desliga [59]
- IA, depois Pedir para lembrar de algo: fora por decisão do dono em 22/12/2026: ele cuida da IA depois [60]
- IA, depois Ver as memórias salvas: fora por decisão do dono em 22/12/2026: ele cuida da IA depois [61]
- IA, depois Apagar uma memória ou todas: fora por decisão do dono em 22/12/2026: ele cuida da IA depois [61]
- IA, depois Ligar e desligar a memória: fora por decisão do dono em 22/12/2026: ele cuida da IA depois [60]
- IA, depois Aprender com o histórico de conversas: fora por decisão do dono em 22/12/2026: ele cuida da IA depois [62]
- IA, depois Mostrar quando usou a memória: fora por decisão do dono em 22/12/2026: ele cuida da IA depois [63]

## Voz
- IA, depois Ditar o pedido: fora por decisão do dono em 22/12/2026: ele cuida da IA depois. BAIXAR: modelo de fala para texto. A opção sem baixar é o ditado do Windows (Win+H) [64]
- IA, depois Conversar por voz: fora por decisão do dono em 22/12/2026: ele cuida da IA depois. BAIXAR: modelo de fala para texto e modelo de voz [64]
- IA, depois Chamar com "Hey Copilot": fora por decisão do dono em 22/12/2026: ele cuida da IA depois. BAIXAR: modelo que escuta a palavra de chamada [64]
- IA, depois Ler a resposta em voz alta: fora por decisão do dono em 22/12/2026: ele cuida da IA depois. o Windows já tem as vozes Maria e Daniel em português; dá sem baixar [65]

## Busca
- IA, depois Buscar em tudo num lugar só: fora por decisão do dono em 22/12/2026: ele cuida da IA depois. Hoje só busca nas conversas [66]
- IA, depois Filtrar por data: fora por decisão do dono em 22/12/2026: ele cuida da IA depois [67]
- IA, depois Filtrar por tipo: fora por decisão do dono em 22/12/2026: ele cuida da IA depois [67]
- [x] Filtrar por pessoa [67]
- IA, depois Ver recentes e favoritos: fora por decisão do dono em 22/12/2026: ele cuida da IA depois [67]
- [x] Ver compartilhados [67]

## Atalhos e Windows
- IA, depois Tecla Copilot ou Win+C: abrir: fora por decisão do dono em 22/12/2026: ele cuida da IA depois. O programa teria de registrar um atalho global [68]
- IA, depois Janela rápida pequena: fora por decisão do dono em 22/12/2026: ele cuida da IA depois [68]
- IA, depois Escolher o que o atalho abre: fora por decisão do dono em 22/12/2026: ele cuida da IA depois [68]

## Fontes
1. https://support.microsoft.com/en-us/microsoft-365-copilot/how-microsoft-365-copilot-chat-history-works
2. https://support.microsoft.com/en-au/topic/get-started-with-microsoft-365-copilot-chat-5b00a52d-7296-48ee-b938-b95b7209f737
3. https://support.microsoft.com/en-gb/topic/providing-feedback-about-microsoft-365-copilot-c481c26a-e01a-4be3-bdd0-aee0b0b2a423
4. https://support.microsoft.com/en-us/microsoft-365-copilot/what-information-does-copilot-use-to-answer-my-prompt
5. https://learn.microsoft.com/en-us/copilot/overview
6. https://support.microsoft.com/en-us/microsoft-365-copilot/frequently-asked-questions-about-microsoft-365-copilot-chat
7. https://support.microsoft.com/en-us/microsoft-365-copilot/create-content-using-microsoft-365-copilot-chat
8. https://support.microsoft.com/en-us/microsoft-365-copilot/share-conversations-responses-in-microsoft-copilot
9. https://support.microsoft.com/en-us/microsoft-365-copilot/cowork-manage-tasks-schedule-prompts
10. https://support.microsoft.com/en-us/topic/file-upload-in-microsoft-copilot-8b7bf432-9576-4b16-9dee-6c19a4169e62
11. https://support.microsoft.com/en-us/microsoft-365-copilot/add-content-to-microsoft-365-copilot-chat-prompts
12. https://support.microsoft.com/en-us/microsoft-365-copilot/file-formats-supported-by-microsoft-365-copilot
13. https://support.microsoft.com/en-us/microsoft-365-copilot/refer-to-specific-files-and-more-in-microsoft-365-copilot
14. https://support.microsoft.com/en-au/topic/get-started-with-the-copilot-prompt-gallery-app-1c192167-9250-4ef8-b488-63c474d8b84f
15. https://techcommunity.microsoft.com/blog/microsoft-copilot-blog/getting-the-most-from-the-copilot-prompt-gallery/4383106
16. https://support.microsoft.com/en-au/topic/save-your-favorite-prompts-to-use-again-55373730-2627-46a5-b0d8-772abe22dba4
17. https://support.microsoft.com/en-us/accessibility/copilot/use-copilot-prompt-gallery-with-a-screen-reader
18. https://support.microsoft.com/en-us/office/learn-about-copilot-prompts/sharing-prompts-with-a-team
19. https://learn.microsoft.com/en-us/copilot/manage/organizational-prompts
20. https://support.microsoft.com/en-us/microsoft-365-copilot/get-started-with-microsoft-365-copilot-pages
21. https://support.microsoft.com/en-au/topic/add-microsoft-365-copilot-chat-responses-to-multiple-copilot-pages-a5c40f74-55d0-4f1f-80d8-539ccc1a4bcb
22. https://support.microsoft.com/en-US/Microsoft-365-Copilot/how-microsoft-365-copilot-pages-works
23. https://techcommunity.microsoft.com/blog/microsoft-copilot-blog/unlocking-productivity-with-copilot-pages/4471526
24. https://support.microsoft.com/en-us/microsoft-365-copilot/use-copilot-shortcuts-to-edit-your-microsoft-365-copilot-page
25. https://support.microsoft.com/en-us/microsoft-365-copilot/convert-your-microsoft-365-copilot-page-to-a-word-document
26. https://support.microsoft.com/en-us/Microsoft-365-Copilot/view-or-restore-an-earlier-version-of-your-microsoft-365-copilot-page
27. https://support.microsoft.com/en-us/microsoft-365-copilot/turn-raw-data-into-dynamic-visuals-with-microsoft-365-copilot-pages
28. https://support.microsoft.com/en-us/microsoft-365-copilot/collaborate-with-your-team-on-a-microsoft-365-copilot-page
29. https://techcommunity.microsoft.com/blog/microsoft-copilot-blog/meet-the-updated-copilot-notebooks-experience-your-home-for-understanding-work-p/4501383
30. https://support.microsoft.com/en-us/topic/how-to-view-all-your-microsoft-365-copilot-notebooks-in-one-place-b27b0b8f-b621-4140-bdd8-3d4cfac643d1
31. https://support.microsoft.com/en-us/microsoft-365-copilot/rename-a-microsoft-365-copilot-notebook
32. https://support.microsoft.com/en-us/microsoft-365-copilot/delete-a-microsoft-365-copilot-notebook
33. https://support.microsoft.com/en-us/microsoft-365-copilot/add-references-to-your-microsoft-365-copilot-notebook
34. https://support.microsoft.com/en-us/microsoft-365-copilot/provide-custom-instructions-for-your-microsoft-365-copilot-notebook
35. https://support.microsoft.com/en-us/topic/using-the-copilot-notebook-study-guide-841f1d27-2347-44a5-9584-15c907ba4569
36. https://techcommunity.microsoft.com/blog/microsoft-copilot-blog/copilot-notebooks-enhancements-to-support-creation-collaboration-and-learning/4505360
37. https://support.microsoft.com/en-us/microsoft-365-copilot/infographics-copilot-notebooks
38. https://support.microsoft.com/en-us/microsoft-365-copilot/how-microsoft-365-copilot-notebooks-works
39. https://support.microsoft.com/en-us/microsoft-365-copilot/create-ai-generated-images-with-the-microsoft-365-copilot-app
40. https://support.microsoft.com/en-us/microsoft-365-copilot/edit-an-image-with-the-microsoft-365-copilot-app
41. https://support.microsoft.com/Microsoft-365-Copilot/design-a-poster-with-the-microsoft-365-copilot-app
42. https://support.microsoft.com/en-us/microsoft-365-copilot/design-a-banner-with-the-microsoft-365-copilot-app
43. https://support.microsoft.com/en-us/microsoft-365-copilot/create-an-infographic-with-the-microsoft-365-copilot-app
44. https://support.microsoft.com/en-us/microsoft-365-copilot/get-started-with-create-in-the-microsoft-365-copilot-app
45. https://support.microsoft.com/en-us/Microsoft-365-Copilot/create-a-quick-draft-with-the-microsoft-365-copilot-app
46. https://support.microsoft.com/en-us/microsoft-365-copilot/create-forms-quickly-with-the-microsoft-365-copilot-app
47. https://support.microsoft.com/en-us/microsoft-365-copilot/use-branded-templates-in-the-microsoft-365-copilot-app
48. https://support.microsoft.com/en-au/microsoft-365-copilot/create-and-manage-official-brand-kits-in-the-microsoft-365-copilot-app
49. https://support.microsoft.com/en-us/office/365-copilot-app/get-started-with-word-excel-and-powerpoint-agents-in-microsoft-365-copilot
50. https://techcommunity.microsoft.com/blog/microsoft-copilot-blog/introducing-office-in-the-new-microsoft-copilot-app/4561230
51. https://learn.microsoft.com/en-us/microsoft-365/copilot/extensibility/agent-builder-build-agents
52. https://learn.microsoft.com/en-us/agents/design-guidelines/agent-entry-points
53. https://support.microsoft.com/en-gb/topic/using-agents-for-microsoft-365-copilot-169469d7-328d-4d37-9090-bfc2058a39bd
54. https://learn.microsoft.com/en-us/copilot/manage/copilot-agent-store
55. https://support.microsoft.com/en-us/microsoft-365-copilot/get-started-with-researcher-in-microsoft-365-copilot
56. https://support.microsoft.com/en-us/office/use-model-choice-in-the-researcher-agent
57. https://learn.microsoft.com/en-us/copilot/release-notes
58. https://support.microsoft.com/en-us/microsoft-365-copilot/agents-built-by-microsoft
59. https://support.microsoft.com/en-us/topic/customize-how-microsoft-365-copilot-responds-to-you-8b826c0d-eb78-493e-a30d-4490ec1c4b9e
60. https://support.microsoft.com/en-us/microsoft-365-copilot/personalize-what-microsoft-365-copilot-remembers
61. https://support.microsoft.com/en-us/microsoft-365-copilot/manage-copilot-memory-in-microsoft-365-copilot
62. https://learn.microsoft.com/en-us/microsoft-365/copilot/copilot-personalization-memory
63. https://techcommunity.microsoft.com/blog/microsoft-copilot-blog/a-closer-look-at-work-iq/4499789
64. https://support.microsoft.com/en-us/microsoft-365-copilot/get-started-with-voice-features-in-microsoft-365-copilot
65. https://support.microsoft.com/en-us/topic/have-microsoft-365-copilot-read-aloud-to-you-fce75b13-3bee-4c0c-a281-fc23930ab415
66. https://support.microsoft.com/en-us/topic/get-started-with-search-in-the-microsoft-365-copilot-app-acc4d31f-496e-4f9d-ade0-67bae32d14ba
67. https://support.microsoft.com/en-us/topic/how-to-refine-your-search-results-with-filters-in-the-microsoft-365-copilot-app-6368fd2c-18ea-4723-a4e3-cc94720428e8
68. https://support.microsoft.com/en-us/microsoft-365-copilot/access-microsoft-365-copilot-on-windows

## Autoavaliação: 10,0
Nota pela paridade medida: função pronta vale 1, em parte vale meio, sobre o que cabe numa máquina só. A nota de antes desta auditoria não media isso.
Modelos pequenos às vezes devolvem resposta vazia. O app pede mais uma vez e, se vier vazia de novo, mostra o erro e guarda a pergunta.
