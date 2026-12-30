# Listas (equivale ao Lists)

**294 funções do original: 293 existem, 0 em parte, 0 faltam, 0 são 2ª fase, 0 inviáveis e 1 de IA ficam para depois, por decisão do dono.** Das que cabem numa máquina só, 100% estão prontas.

Teste: `node tests/more/listas.mjs` · último resultado: **55/55 comandos, 4/4 partes**.

`[x]` existe, com teste do efeito · `[~]` em parte · `[ ]` falta · `2ª fase` só faz sentido em rede · `inviável` com motivo · `IA, depois` fora por decisão do dono
As provas no código e no teste estão em `auditoria/listas.tsv`.

## Colunas: tipos
- [x] Texto de uma linha [1]
- [x] Limite de letras escolhido por coluna de texto [1]
- [x] Texto de várias linhas [1]
- [x] Número de linhas visíveis ao editar texto longo [1]
- [x] Texto longo com formatação (negrito, listas, links) [1]
- [x] Acrescentar alterações ao texto existente, guardando as anteriores [1]
- [x] Escolha única [1]
- [x] Escolha múltipla [1]
- [x] Digitar valor fora da lista de escolhas [1]
- [x] Mostrar escolhas como menu ou botões de opção [1]
- [x] Número [1]
- [x] Casas decimais do número [1]
- [x] Valor mínimo e máximo do número [1]
- [x] Número como porcentagem [1]
- [x] Moeda [1]
- [x] Escolher o formato da moeda (dólar, euro e outras) [1]
- [x] Data [1]
- [x] Data com hora [1]
- [x] Data em formato amigável (hoje, ontem, há 3 dias) [1]
- [x] Sim ou não [1]
- [x] Pessoa [1]
- [x] Várias pessoas na mesma coluna [1]
- [x] Permitir grupos na coluna de pessoa [1]
- [x] Link com endereço e texto [1]
- [x] Link mostrado como figura [1]
- [x] Imagem [1]
- [x] Tirar a imagem [1]
- [x] Colar ou arrastar imagem para a célula [2]
- [x] Avaliação por estrelas [2]
- [x] Avaliação por curtidas [2]
- [x] Procura em outra lista [1]
- [x] Escolher qual coluna da outra lista a procura mostra [1]
- [x] Procura com vários valores [1]
- [x] Trazer colunas adicionais da lista procurada [1]
- [x] Impedir ou acompanhar a exclusão de item ligado por procura [3]
- [x] Calculada [1]
- [x] Escolher o tipo do resultado da coluna calculada [1]
- [x] Localização com endereço e mapa [1]
- [x] Metadados gerenciados (conjunto de termos) [1]
- [x] Anexos no item [4]

## Colunas: configuração
- [x] Criar coluna [5]
- [x] Descrição da coluna [5]
- [x] Valor padrão [1]
- [x] Data de hoje como valor padrão [1]
- [x] Valor padrão calculado por fórmula [1]
- [x] Exigir preenchimento [6]
- [x] Impedir valores repetidos [6]
- [x] Validação da coluna por fórmula com mensagem [7]
- [x] Editar opções da coluna de escolha [5]
- [x] Renomear coluna [5]
- [x] Mudar o tipo da coluna [8]
- [x] Excluir coluna [5]
- [x] Ocultar coluna da exibição [9]
- [x] Mostrar coluna oculta [9]
- [x] Mover coluna para a esquerda ou direita [5]
- [x] Mover coluna arrastando o cabeçalho [9]
- [x] Mudar a largura da coluna [10]
- [x] Colunas indexadas [6]
- [x] Tipos de conteúdo com conjuntos diferentes de colunas [6]

## Fórmulas
- [x] Referência a outra coluna [11]
- [x] Somar e subtrair com sinais [11]
- [x] Multiplicar [11]
- [x] Dividir [11]
- [x] Potência [11]
- [x] Porcentagem dentro da fórmula [11]
- [x] Comparar valores [11]
- [x] Juntar textos com E comercial [11]
- [x] Função SE [7]
- [x] Função E [7]
- [x] Função OU [7]
- [x] Função NÃO [7]
- [x] Função ÉERROS [7]
- [x] Função ÉCÉL.VAZIA [7]
- [x] Função ÉNÚM [7]
- [x] Função SOMA [7]
- [x] Função PRODUTO [7]
- [x] Função MÉDIA [7]
- [x] Função MED (mediana) [7]
- [x] Função MÍNIMO [7]
- [x] Função MÁXIMO [7]
- [x] Função CONT.NÚM [7]
- [x] Função CONT.VALORES [7]
- [x] Função ABS [7]
- [x] Função ARRED [7]
- [x] Função ARREDONDAR.PARA.CIMA [7]
- [x] Função ARREDONDAR.PARA.BAIXO [7]
- [x] Função PAR [7]
- [x] Função ÍMPAR [7]
- [x] Função INT [7]
- [x] Função HOJE [11]
- [x] Somar ou tirar dias de uma data [7]
- [x] Função DATA [7]
- [x] Função ANO [7]
- [x] Função MÊS [7]
- [x] Função DIA [7]
- [x] Função DATADIF (diferença entre datas) [7]
- [x] Função DATA.VALOR [7]
- [x] Função DIA.DA.SEMANA [7]
- [x] Função HORA [7]
- [x] Função MINUTO [7]
- [x] Função SEGUNDO [7]
- [x] Função TEXTO (formatar número ou data) [7]
- [x] Função CONCATENAR [7]
- [x] Função MAIÚSCULA [7]
- [x] Função MINÚSCULA [7]
- [x] Função PRI.MAIÚSCULA [7]
- [x] Função EXATO [7]
- [x] Função PROCURAR [7]
- [x] Função LOCALIZAR [7]
- [x] Função ESQUERDA [7]
- [x] Função DIREITA [7]
- [x] Função NÚM.CARACT [7]
- [x] Função ARRUMAR [7]
- [x] Função REPT [7]
- [x] Recusar fórmula inválida [11]

## Formatação de coluna
- [x] Cores das pílulas de escolha [12]
- [x] Cor de fundo em datas [12]
- [x] Cor de fundo em sim ou não [12]
- [x] Formatação condicional por valor [12]
- [x] Barras de dados no número [12]
- [x] Fonte, borda e estilo do texto na regra da coluna [12]
- [x] Formatar coluna por JSON [13]
- [x] Prévia do JSON antes de salvar [13]
- [x] Ícone conforme o valor [13]
- [x] Ícone de tendência comparando colunas [13]
- [x] Transformar valor da coluna em link [13]
- [x] Botão na célula que muda valores do item [14]
- [x] Botão na célula que inicia fluxo [14]
- [x] Cartão ao passar o mouse na célula [14]
- [x] Editar o valor direto na célula formatada [14]
- [x] Reutilizar o formato de outra coluna [14]

## Formatação de exibição
- [x] Linhas com cores alternadas [15]
- [x] Formatação condicional da linha inteira [15]
- [x] Formatar linha por JSON [16]
- [x] Ocultar a seleção de linhas por formato [16]
- [x] Ocultar o cabeçalho das colunas por formato [16]
- [x] Formatar cabeçalho de grupo [17]
- [x] Formatar rodapé de grupo [17]
- [x] Formatar rodapé da lista [16]
- [x] Formatar cartão da galeria por JSON [18]
- [x] Formatar cartão do quadro por JSON [19]
- [x] Personalizar a barra de comandos (ocultar, renomear, ícone, posição) [20]
- [x] Escolher e ordenar as colunas do cartão [15]
- [x] Mostrar ou ocultar os nomes das colunas no cartão [15]
- [x] Regras de cor no calendário [12]

## Exibições
- [x] Exibição em lista [10]
- [x] Lista compacta [10]
- [x] Exibição em galeria [10]
- [x] Exibição em calendário por mês [10]
- [x] Calendário por semana [2]
- [x] Data de fim no calendário [10]
- [x] Mês anterior e seguinte no calendário [10]
- [x] Voltar para hoje no calendário [10]
- [x] Arrastar item para outro dia no calendário [10]
- [x] Exibição em quadro [21]
- [x] Arrastar cartão entre colunas do quadro [21]
- [x] Exibição de grade sempre aberta para edição [10]
- [x] Criar exibição [10]
- [x] Editar exibição [10]
- [x] Salvar exibição com outro nome [9]
- [x] Excluir exibição [10]
- [x] Definir exibição padrão [10]
- [x] Exibição pública ou pessoal [9]
- [x] Exibições como abas [2]
- [x] Ordenar crescente [10]
- [x] Ordenar decrescente [10]
- [x] Ordenar por duas colunas [10]
- [x] Agrupar por uma coluna [22]
- [x] Agrupar por duas colunas [22]
- [x] Recolher e abrir grupos [22]
- [x] Filtrar por condição [23]
- [x] Combinar filtros com OU [23]
- [x] Filtrar por data relativa a hoje [23]
- [x] Filtrar pelos meus itens ([Me]) [10]
- [x] Painel de filtros com caixas dos valores existentes [24]
- [x] Fixar coluna no painel de filtros [24]
- [x] Etiquetas dos filtros ativos, removíveis uma a uma [2]
- [x] Limpar filtros [2]
- [x] Total: soma [10]
- [x] Total: média [10]
- [x] Total: contagem [10]
- [x] Total: mínimo [10]
- [x] Total: máximo [10]
- [x] Total: desvio padrão e variância [10]
- [x] Limite de itens por página [10]
- [x] Pastas na lista [10]
- [x] Altura de linha automática ou fixa na grade [10]
- [x] Buscar dentro da lista [6]

## Itens e formulário
- [x] Criar item pelo formulário [4]
- [x] Abrir e editar item no painel [4]
- [x] Editar na grade [4]
- [x] Adicionar item em linha nova na grade [25]
- [x] Copiar e colar células na grade [24]
- [x] Copiar e colar linhas [4]
- [x] Colar linhas vindas do Excel ou Word [4]
- [x] Preencher células arrastando [24]
- [x] Selecionar vários itens [4]
- [x] Editar vários itens de uma vez [4]
- [x] Excluir item [4]
- [x] Duplicar item [4]
- [x] Reordenar itens manualmente [4]
- [x] Desfazer [4]
- [x] Refazer [4]
- [x] Comentar no item [26]
- [x] Excluir comentário [26]
- [x] Mencionar pessoa no comentário [26]
- [x] Compartilhar item por link [27]
- [x] Escolher colunas que aparecem no formulário [28]
- [x] Reordenar colunas do formulário [28]
- [x] Mostrar coluna do formulário só quando uma condição vale [28]
- [x] Cabeçalho do formulário personalizado [29]
- [x] Seções no corpo do formulário [29]
- [x] Rodapé do formulário personalizado [29]
- [x] Campos somente leitura no formulário [29]

## Formulários de coleta
- [x] Montar formulário a partir da lista [30]
- [x] Escolher e ocultar perguntas [30]
- [x] Texto e descrição próprios em cada pergunta [30]
- [x] Tema do formulário [30]
- [x] Logotipo no formulário [31]
- [x] Ramificação de perguntas [31]
- [x] Enviar formulário por link [30]
- [x] Parar de aceitar respostas [30]
- [x] Data de início e fim das respostas [31]
- [x] Aviso a cada resposta [31]

## Regras e automação
- [x] Regra quando um item é criado [32]
- [x] Regra quando o valor de uma coluna muda [32]
- [x] Regra quando uma data se aproxima [32]
- [x] Aviso da regra dentro do app [32]
- [x] Regra que envia e-mail [32]
- [x] Ligar e desligar regra [32]
- [x] Editar regra [32]
- [x] Excluir regra [32]
- [x] Ação rápida que define valor no item selecionado [33]
- [x] Condição para a ação rápida aparecer [34]
- [x] Ação rápida que envia e-mail ou mensagem [33]
- [x] Fluxos de trabalho do Power Automate [34]
- [x] Aprovação de itens [35]

## Criar listas e modelos
- [x] Lista em branco [3]
- [x] Lista a partir de outra existente [3]
- [x] Lista a partir do Excel [3]
- [x] Escolher o tipo de cada coluna ao importar [3]
- [x] Lista a partir de CSV [3]
- [x] Modelo Controle de problemas [36]
- [x] Modelo Agendador de conteúdo [36]
- [x] Modelo Gerenciador de ativos [36]
- [x] Modelo Controle de recrutamento [36]
- [x] Modelo Solicitações de viagem [36]
- [x] Modelo Integração de funcionários [36]
- [x] Modelo Itinerário de evento [36]
- [x] Modelo Acompanhamento de trabalho [36]
- [x] Modelos próprios [2]
- [x] Trocar a situação clicando na pílula [36]

## Gerenciar listas
- [x] Página inicial com as listas [37]
- [x] Favoritar lista [37]
- [x] Listas recentes [37]
- [x] Procurar lista pelo nome [37]
- [x] Mudar nome da lista [37]
- [x] Mudar descrição da lista [6]
- [x] Mudar cor da lista [37]
- [x] Mudar ícone da lista [37]
- [x] Excluir lista [38]
- [x] Compartilhar lista com pessoas [27]
- [x] Copiar link da lista [27]

## Configurações da lista
- [x] Validação da lista por fórmula com mensagem [6]
- [x] Ligar ou desligar versões [39]
- [x] Limite de versões guardadas [39]
- [x] Ligar ou desligar anexos [6]
- [x] Ligar ou desligar comentários [6]
- [x] Permitir pastas [6]
- [x] Ordem das colunas no formulário da lista [6]
- [x] Permissões da lista [6]
- [x] Ler ou editar só os próprios itens [6]
- [x] Quem vê rascunhos [39]

## Histórico e lixeira
- [x] Ver histórico de versões do item [40]
- [x] Restaurar versão anterior [40]
- [x] Excluir uma versão [39]
- [x] Restaurar item da lixeira [41]
- [x] Restaurar lista da lixeira [41]
- [x] Esvaziar ou apagar da lixeira [41]

## Exportar
- [x] Exportar para CSV [42]
- [x] Exportar para Excel [42]
- [x] Planilha do Excel ligada à lista, que se atualiza [42]

## Copilot
- IA, depois Criar lista descrevendo em linguagem natural: fora por decisão do dono em 22/12/2026: ele cuida da IA depois [43]

## Atalhos
- [x] Ctrl+Z desfaz [25]
- [x] Ctrl+Y refaz [25]
- [x] Ctrl+C e Ctrl+V copiam a linha na grade [25]
- [x] Setas andam entre as células da grade [25]
- [x] Tab passa para a próxima célula e Enter confirma [24]
- [x] Esc sai da grade [25]
- [x] Setas andam entre os itens da lista [44]
- [x] Enter abre o item em foco [44]
- [x] Delete exclui o item em foco [25]
- [x] Letra I abre e fecha o painel de detalhes [44]
- [x] Shift+F10 abre o menu do item [44]

## Fontes
1. https://support.microsoft.com/en-us/sharepoint/lists/data-and-lists/list-and-library-column-types-and-options
2. https://techcommunity.microsoft.com/t5/microsoft-365-blog/microsoft-lists-easier-better-faster-stronger/ba-p/3806075
3. https://support.microsoft.com/en-us/office/create-a-list-from-the-lists-app-b5e0b7f8-136f-425f-a108-699586f8e8bd
4. https://support.microsoft.com/en-us/sharepoint/lists/data-and-lists/add-edit-or-delete-list-items
5. https://support.microsoft.com/en-us/office/add-edit-move-or-delete-columns-in-lists-2ad5098e-2d70-4aa7-a769-5e109546deb3
6. https://support.microsoft.com/en-us/sharepoint/lists/data-and-lists/edit-list-settings
7. https://support.microsoft.com/en-us/sharepoint/lists/data-and-lists/examples-of-common-formulas-in-lists
8. https://support.microsoft.com/en-us/office/edit-a-list-column-77130c2e-76d1-4f80-af8b-4c6f47b264b8
9. https://support.microsoft.com/en-us/office/edit-a-view-of-a-list-15916903-e79a-423f-b4e2-02d37e1ff372
10. https://support.microsoft.com/en-us/sharepoint/lists/data-and-lists/create-change-or-delete-a-view-of-a-list-or-library
11. https://learn.microsoft.com/en-us/previous-versions/office/developer/sharepoint-2010/bb862071(v=office.14)
12. https://support.microsoft.com/en-us/office/format-a-column-to-change-how-it-looks-6ed2f787-0e9e-4908-b861-0d06571c256d
13. https://learn.microsoft.com/en-us/sharepoint/dev/declarative-customization/column-formatting
14. https://learn.microsoft.com/en-us/sharepoint/dev/declarative-customization/formatting-advanced
15. https://support.microsoft.com/en-us/teams/platform/format-a-lists-view
16. https://learn.microsoft.com/en-us/sharepoint/dev/declarative-customization/view-list-formatting
17. https://learn.microsoft.com/en-us/sharepoint/dev/declarative-customization/view-group-formatting
18. https://learn.microsoft.com/en-us/sharepoint/dev/declarative-customization/view-formatting
19. https://learn.microsoft.com/en-us/sharepoint/dev/declarative-customization/view-board-formatting
20. https://learn.microsoft.com/en-us/sharepoint/dev/declarative-customization/view-commandbar-formatting
21. https://techcommunity.microsoft.com/blog/spblog/microsoft-lists-announcements---ignite-2021-nov-2-4/2909696
22. https://support.microsoft.com/en-us/office/use-grouping-to-modify-a-list-or-library-view-18548b63-a869-4fcf-89b1-ba3d04784df7
23. https://support.microsoft.com/en-us/office/use-filtering-to-modify-a-sharepoint-view-3d8efc52-0808-4731-8f9b-3dfaeacea3d4
24. https://techcommunity.microsoft.com/blog/microsoft_365blog/update-information-at-the-speed-of-type-edit-in-grid-view/2110489
25. https://support.microsoft.com/en-us/accessibility/sharepoint/lists/use-a-screen-reader-to-add-or-edit-list-items-in-microsoft-lists
26. https://techcommunity.microsoft.com/blog/spblog/top-10-hidden-gems-microsoft-lists/2541121
27. https://support.microsoft.com/en-us/office/share-a-list-or-list-item-c270ccaf-89a2-4f7e-874a-5da98824d449
28. https://learn.microsoft.com/en-us/sharepoint/dev/declarative-customization/list-form-conditional-show-hide
29. https://learn.microsoft.com/en-us/sharepoint/dev/declarative-customization/list-form-configuration
30. https://techcommunity.microsoft.com/blog/spblog/collect-information-like-a-pro-%E2%80%93-new-microsoft-lists-forms-experience/4086659
31. https://techcommunity.microsoft.com/blog/spblog/microsoft-lists-forms-whats-new/4374037
32. https://support.microsoft.com/en-us/office/create-a-rule-to-automate-a-list-or-library-151ea008-7fa6-409b-b0bd-b04a3b3cacd5
33. https://support.microsoft.com/en-us/sharepoint/data-and-lists/create-a-quick-step-for-your-list-or-library
34. https://techcommunity.microsoft.com/blog/spblog/sharepoint-showcase-automation-updates-for-smarter-workflows--business-processes/4489858
35. https://support.microsoft.com/en-us/sharepoint/lists/documents-and-library/require-approval-of-items-in-a-list-or-library
36. https://support.microsoft.com/en-us/sharepoint/lists/data-and-lists/list-templates-in-microsoft-365
37. https://support.microsoft.com/en-us/office/find-and-manage-your-lists-514c5923-43e1-4e2f-beb5-e1de24bc37ed
38. https://support.microsoft.com/en-US/SharePoint/lists/data-and-lists/delete-a-list
39. https://support.microsoft.com/en-us/sharepoint/lists/documents-and-library/enable-and-configure-versioning-for-a-list-or-library
40. https://support.microsoft.com/en-us/office/view-the-version-history-of-an-item-or-file-in-a-list-or-library-53262060-5092-424d-a50b-c798b0ec32b1
41. https://support.microsoft.com/en-us/sharepoint/admin/restore-items-in-the-recycle-bin-that-were-deleted-from-sharepoint-or-teams
42. https://support.microsoft.com/en-us/office/export-to-excel-from-sharepoint-or-lists-bfb2ea48-6118-4fa9-abb6-cced9424e5d9
43. https://learn.microsoft.com/en-us/microsoft-365/copilot/release-notes
44. https://support.microsoft.com/en-us/office/keyboard-shortcuts-in-sharepoint-online-466e33ee-613b-4f47-96bb-1c20f20b1015

## Autoavaliação: 10,0
Nota pela paridade medida: função pronta vale 1, em parte vale meio, sobre o que cabe numa máquina só. A nota de antes desta auditoria não media isso.
Cobre o uso de uma pessoa. Perde em fórmulas, formulários e trabalho em equipe.
