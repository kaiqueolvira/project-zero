# Diagramas (equivale ao Visio)

**630 funções do original: 609 existem com teste, 5 em parte, 4 faltam, 9 são 2ª fase e 3 são inviáveis.** Das que cabem numa máquina só, 99% estão prontas. Paridade medida: 9,9 de 10 (pronta vale 1, em parte vale meio).

`[x]` existe e tem teste do efeito · `[~]` em parte · `[ ]` falta · `2ª fase` só faz sentido em rede · `inviável` com motivo
Provas no código e no teste: `auditoria/diagramas.tsv`. As páginas de support.microsoft.com recusam leitura automática (erro 403); nelas a fonte foi vista só pelo resumo da busca.

## Arquivo
- [x] Novo desenho em branco [1]
- [x] Novo a partir de modelo, com busca e categorias [2]
- [x] Novo a partir de desenho existente [1]
- [x] Abrir desenho [1]
- [x] Arquivos recentes [1]
- [x] Salvar [1]
- [x] Salvar como [1]
- [x] Recuperação automática [1]
- [x] Fechar [1]
- [x] Propriedades do documento [1]
- [x] Remover informações pessoais e ocultas [3]
- [x] Reduzir o tamanho do arquivo [4]
- [x] Verificador de compatibilidade [1]
- [x] Somente leitura e proteção do documento [5]
- 2ª fase Compartilhar e coautoria: depende de contas e servidor [6]
- 2ª fase Publicar no SharePoint: depende de servidor [1]
- 2ª fase Enviar por e-mail: anexar cópia; depende do programa de e-mail ou de conta [1]

## Imprimir
- [x] Imprimir com visualização [1]
- [x] Imprimir desenho grande em várias folhas [7]
- [x] Ajustar a N folhas na largura e na altura [7]
- [x] Reduzir ou ampliar a impressão por porcentagem [7]
- [x] Centralizar na horizontal e na vertical [1]
- [x] Imprimir linhas de grade [8]
- [x] Cabeçalho e rodapé [9]
- [x] Formatar cabeçalho e rodapé [10]
- [x] Papel da impressora separado do tamanho da página [11]

## Exportar
- [x] Desenho do Visio (.vsdx) [12]
- [x] Modelo (.vstx) [12]
- [x] Estêncil (.vssx) [12]
- [x] Arquivo com macros (.vsdm, .vssm, .vstm) [12]
- inviável Desenho do Visio 2003-2010 (.vsd): formato binário fechado, sem especificação publicada: gravar às cegas geraria arquivo que o Visio pode recusar. Abrir .vsd funciona, e para o Visio 2003 a 2010 dá para salvar em .vdx, que ele abre [1]
- [x] PDF [13]
- [x] XPS [14]
- [x] PNG [13]
- [x] JPG [13]
- [x] SVG [13]
- [x] EMF [13]
- [x] TIFF [14]
- [x] GIF [14]
- [x] BMP [14]
- [x] Opções de saída de imagem [15]
- [x] Página da Web (.htm) [16]
- [ ] AutoCAD (.dwg): depende do sim do dono para usar a biblioteca de DWG [17]
- [x] AutoCAD Interchange (.dxf) [17]
- [x] Processo para Word [18]
- [x] Trechos de slide para PowerPoint [19]
- [x] Dados da forma para banco de dados [20]

## Importar
- [x] .vsdx, .vssx e .vstx [12]
- [x] .vsd, .vss e .vst (binário antigo) [12]
- [x] .vdx, .vsx e .vtx (XML antigo) [12]
- [x] SVG como formas [21]
- [x] EMF e WMF [21]
- [~] Desenho DWG ou DXF como objeto na página: DXF entra como objeto ou como formas, com escala e camadas; sem DWG [17]
- [x] Converter objetos CAD em formas [17]
- [ ] Converter vários arquivos DWG de uma vez: com DXF funciona; DWG depende do sim do dono para usar a biblioteca de DWG [22]
- [x] Mostrar ou ocultar camadas do desenho CAD [23]

## Página Inicial: Área de Transferência
- [x] Recortar, copiar e colar [1]
- [x] Colar especial [1]
- [x] Duplicar [1]
- [x] Colar no local clicado [1]
- [x] Pincel de formatação [24]
- [x] Desfazer e refazer vários passos [1]
- [x] Repetir a última ação [1]

## Página Inicial: Fonte
- [x] Fonte e tamanho [25]
- [x] Aumentar e diminuir o tamanho [1]
- [x] Negrito [25]
- [x] Itálico [25]
- [x] Sublinhado e sublinhado duplo [1]
- [x] Tachado e tachado duplo [1]
- [x] Cor do texto [25]
- [x] Subscrito e sobrescrito [1]
- [x] Maiúsculas e versalete [1]
- [x] Caixa Texto: escala, espaçamento e transparência de caracteres [25]

## Página Inicial: Parágrafo
- [x] Alinhar à esquerda, centro, direita e justificar [1]
- [x] Alinhar ao topo, meio e base do bloco [1]
- [x] Marcadores [1]
- [x] Aumentar e diminuir recuo [1]
- [x] Espaçamento entre parágrafos e linhas [1]
- [x] Tabulações [1]
- [x] Margens e fundo do bloco de texto [1]
- [x] Girar texto 90 graus [1]
- [x] Texto vertical [26]

## Página Inicial: Ferramentas
- [x] Ponteiro [1]
- [x] Conector [27]
- [x] Texto [1]
- [x] Bloco de texto: mover, girar e dimensionar o texto [28]
- [x] Ponto de conexão [27]
- [x] Retângulo [29]
- [x] Elipse [29]
- [x] Linha [29]
- [x] Forma livre [29]
- [x] Arco [29]
- [x] Lápis [29]
- [x] Fechar forma aberta para receber preenchimento [29]
- [x] Adicionar, mover e apagar vértices [29]

## Página Inicial: Estilos de Forma
- [x] Estilos rápidos [30]
- [x] Preenchimento sólido [30]
- [x] Preenchimento em gradiente [30]
- [x] Preenchimento com padrão [30]
- [x] Transparência do preenchimento e da linha [30]
- [x] Linha: cor, espessura e tracejado [30]
- [x] Pontas de linha e setas [27]
- [x] Arredondar cantos [1]
- [x] Sombra [30]
- [x] Reflexo [30]
- [x] Brilho [30]
- [x] Efeito 3D [30]
- [x] Painel Formatar Forma [30]
- [x] Estilos nomeados de texto, linha e preenchimento [1]

## Página Inicial: Organizar
- [x] Alinhar à esquerda, centro e direita [31]
- [x] Alinhar acima, no meio e abaixo [31]
- [x] Distribuir na horizontal e na vertical [31]
- [x] Distribuir criando guias [31]
- [x] Alinhar e espaçar automaticamente [31]
- [x] Alinhar automaticamente [1]
- [x] Espaçar automaticamente [1]
- [x] Opções de espaçamento [31]
- [x] Evitar quebras de página ao organizar [1]
- [x] Girar 90 graus à direita e à esquerda [32]
- [x] Girar pela alça, com ângulo livre [32]
- [x] Inverter na horizontal e na vertical [33]
- [x] Girar ou inverter o diagrama inteiro [1]
- [x] Trazer para frente e avançar [1]
- [x] Enviar para trás e recuar [1]
- [x] Agrupar e desagrupar [34]
- [x] Adicionar ao grupo e remover do grupo [1]
- [x] Selecionar forma dentro do grupo [34]
- [x] Converter objeto em grupo [1]

## Página Inicial: Edição
- [x] Localizar [35]
- [x] Substituir texto [35]
- [x] Alterar forma [36]
- [x] Selecionar tudo [37]
- [x] Seleção por área [37]
- [x] Seleção por laço [37]
- [x] Selecionar por tipo [1]

## Camadas
- [x] Criar, renomear e excluir camada [38]
- [x] Atribuir formas a uma ou mais camadas [39]
- [x] Visível [39]
- [x] Imprimir [39]
- [x] Ativa [39]
- [x] Bloquear [40]
- [x] Ajustar e colar [39]
- [x] Cor da camada [39]
- [x] Remover camadas sem uso [39]

## Inserir
- [x] Nova página em branco [41]
- [x] Nova página de plano de fundo [1]
- [x] Duplicar página [41]
- [x] Imagem do computador [42]
- 2ª fase Imagens online: depende de serviço de busca na internet [42]
- [x] Ícones [42]
- 2ª fase Banco de imagens, pessoas recortadas e adesivos: acervo é um serviço on-line [42]
- [~] Desenho CAD: DXF entra com escala e camadas; DWG depende do sim do dono para usar a biblioteca de DWG [17]
- [x] Contêiner [43]
- [x] Texto explicativo ligado à forma [44]
- [x] Conector [45]
- [x] Hiperlink para página ou forma deste arquivo [46]
- [x] Hiperlink para outro arquivo [46]
- [x] Hiperlink para site ou e-mail [46]
- [x] Vários hiperlinks na mesma forma [46]
- [x] Caixa de texto horizontal e vertical [1]
- [x] Campo [47]
- [x] Símbolo [1]
- [x] Fórmula matemática [1]
- [x] Objeto incorporado de outro programa (OLE) [1]

## Imagem (contexto)
- [x] Cortar [48]
- [x] Compactar e apagar áreas cortadas [48]
- [x] Brilho e contraste [48]
- [x] Balanceamento automático [48]
- [x] Transparência e desfoque [48]

## Design
- [x] Orientação da página [49]
- [x] Tamanho da página [49]
- [x] Ajustar ao desenho [49]
- [x] Dimensionamento automático da página [49]
- [x] Escala do desenho [50]
- [x] Propriedades da página [51]
- [x] Temas [52]
- [x] Variantes do tema [52]
- [x] Cores do tema e cores novas [52]
- [x] Efeitos do tema [52]
- [x] Aplicar tema a formas novas [52]
- [x] Impedir tema numa forma [52]
- [x] Planos de fundo prontos [51]
- [x] Marca-d'água [51]
- [x] Bordas e títulos [53]
- [x] Refazer layout da página [54]
- [x] Estilo dos conectores: ângulo reto, reto e curvo [54]
- [x] Mostrar saltos de linha [1]

## Layout automático
- [x] Fluxograma [54]
- [x] Hierarquia [54]
- [x] Árvore compacta [54]
- [x] Radial [54]
- [x] Circular [54]
- [x] Configurar layout [31]

## Páginas
- [x] Guias de página e troca de página [55]
- [x] Renomear página [55]
- [x] Reordenar arrastando ou pela caixa [55]
- [x] Excluir página [55]
- [x] Copiar página para outro desenho [56]
- [x] Atribuir plano de fundo à página [51]
- [x] Editar a página de plano de fundo [1]
- [x] Ir para a página [1]

## Conectores
- [x] Colar na forma inteira (dinâmica) [57]
- [x] Colar no ponto (estática) [57]
- [x] Descolar conector [57]
- [x] Desvio automático de formas [27]
- [x] Mover trecho do conector [27]
- [x] Mudar o tipo pelo botão direito [27]
- [x] Refazer rota: livre, se preciso, nunca ou ao cruzar [1]
- [x] Texto do conector e posição do texto [58]
- [x] Saltos de linha: quais linhas saltam [59]
- [x] Saltos de linha: estilo e tamanho [59]
- [x] Dividir o conector ao soltar uma forma em cima [15]
- [x] Excluir conectores ao excluir a forma [15]
- [x] Conectar formas selecionadas na ordem [1]
- [x] Trocar as pontas do conector [1]
- [x] Ligar um conector a outro [45]

## Pontos de conexão
- [x] Adicionar ponto [27]
- [x] Mover ponto [27]
- [x] Excluir ponto [27]
- [x] Mostrar ou ocultar pontos [27]
- [x] Tipo do ponto: para dentro, para fora ou ambos [27]

## AutoConectar
- [x] Setas azuis ao passar o mouse [45]
- [x] Minibarra com formas rápidas [45]
- [x] Soltar forma na seta de outra [45]
- [x] Ligar ou desligar na aba Exibição [45]

## Janela Formas e estênceis
- [x] Arrastar mestre para a página [60]
- [x] Soltar várias formas de uma vez [61]
- [x] Abrir estêncil pelo menu Mais Formas [62]
- [x] Pesquisar formas [62]
- [x] Formas rápidas [61]
- [x] Estêncil do documento [62]
- [x] Novo estêncil [63]
- [x] Salvar estêncil em Minhas Formas [63]
- [x] Favoritos [62]
- [x] Adicionar a Minhas Formas [63]
- [x] Copiar forma entre estênceis [64]
- [x] Ativar edição do estêncil [1]
- [x] Criar mestre arrastando desenho para o estêncil [65]
- [x] Editar mestre e atualizar todas as cópias [1]
- [x] Propriedades do mestre [1]
- [x] Editar imagem do ícone do mestre [1]
- [x] Reordenar mestres no estêncil [1]
- [x] Modos de exibição [1]
- [x] Fechar estêncil [1]
- [x] Recolher a janela Formas [1]

## Dados
- [x] Importação rápida do Excel [66]
- [x] Importação personalizada: Excel [66]
- [x] Importação personalizada: Access [67]
- 2ª fase Importação personalizada: SQL Server, OLE DB e ODBC: servidor de banco na rede [67]
- 2ª fase Importação personalizada: lista do SharePoint: depende de servidor e conta [67]
- [x] Importação por conexão já criada [67]
- [x] Janela Dados Externos [66]
- [x] Vincular linha a forma arrastando [66]
- [x] Criar forma já vinculada arrastando a linha [1]
- [x] Vincular automaticamente [66]
- [x] Desvincular linha ou forma [1]
- [x] Configurar colunas [1]
- [x] Atualizar tudo [68]
- [x] Atualização periódica [68]
- [x] Resolver conflitos de atualização [68]
- [x] Alterar origem ou chave da conexão [1]
- [x] Mostrar vínculos na página [1]

## Gráficos de dados
- [x] Galeria e aplicação à seleção [69]
- [x] Texto explicativo de dados [70]
- [x] Barra de dados e medidores [71]
- [x] Conjunto de ícones [69]
- [x] Cor por valor [72]
- [x] Criar e editar gráfico de dados com vários itens [73]
- [x] Posição padrão e ajuste manual por forma [74]
- [x] Ocultar o texto da forma [73]
- [x] Remover gráfico de dados [1]
- [x] Aplicar sozinho após vincular [1]
- [x] Painel Campos de Gráficos de Dados [71]
- [x] Inserir legenda horizontal ou vertical [75]

## Dados da forma
- [x] Janela Dados da Forma [76]
- [x] Definir campos [76]
- [x] Conjuntos de dados da forma [77]
- [x] Excluir campo [76]
- [x] Mostrar dado no texto da forma [47]

## Relatório de formas
- [x] Executar relatório pronto [78]
- [x] Criar ou modificar definição [78]
- [x] Saída em planilha [78]
- [x] Saída em HTML [78]
- [x] Saída em XML [78]
- [x] Saída como forma no desenho [78]

## Processo
- [x] Criar subprocesso novo [79]
- [x] Criar subprocesso da seleção [79]
- [x] Vincular subprocesso a página ou arquivo existente [79]
- [x] Verificar diagrama [80]
- [x] Regras a verificar: fluxograma, funcional cruzado e BPMN [80]
- [x] Janela Problemas [80]
- [x] Ordenar problemas por regra, categoria ou página [1]
- [x] Ignorar este problema [80]
- [x] Ignorar a regra [80]
- [x] Mostrar problemas ignorados e voltar a verificar [1]
- [x] Importar regras de outro desenho [80]
- [x] Regras próprias de validação [19]

## BPMN
- [x] Atividade: tarefa, tipo, laço e instâncias [81]
- [x] Evento: tipo, gatilho ou resultado [81]
- [x] Gateway: tipo [81]
- [x] Subprocesso recolhido e expandido [81]
- [x] Estêncil com os elementos do BPMN 2.0 [81]
- [x] Fluxo de sequência, mensagem e associação [81]

## Visualizador de Dados
- [x] Fluxograma a partir de tabela do Excel [82]
- [x] Fluxograma funcional cruzado a partir de tabela [82]
- [x] Assistente Criar Diagrama a partir de Dados [83]
- [x] Usar qualquer estêncil no mapeamento [84]
- [x] Atualizar diagrama com aviso de conflito [82]
- [x] Atualizar os dados de origem a partir do desenho [85]
- [x] Revincular origem dos dados [84]
- [x] Exportar pela aba Design das Ferramentas de Dados [82]
- 2ª fase Suplemento Visualizador de Dados dentro do Excel: depende de suplemento conectado ao serviço do Visio [85]

## Revisão
- [x] Verificar ortografia [86]
- [x] Verificar ortografia ao digitar [86]
- [x] Ignorar todas e adicionar ao dicionário [86]
- [ ] Dicionário de sinônimos: IA local: fora por decisão do dono [1]
- [ ] Traduzir texto: IA local: fora por decisão do dono [1]
- [x] Idioma de revisão [1]
- [x] Verificar acessibilidade [87]
- [x] Texto alternativo da forma, página e mestre [87]
- [x] Novo comentário em forma ou página [88]
- [x] Editar, responder e excluir comentário [88]
- [x] Painel Comentários [88]
- [x] Comentário anterior e próximo [1]
- [x] Mostrar ou ocultar comentários [1]
- [x] Tinta: caneta, marcador e borracha [1]

## Exibição
- [x] Modo de apresentação [89]
- [x] Régua [90]
- [x] Grade [91]
- [x] Espaçamento e origem da grade e da régua [91]
- [x] Guias e pontos de guia [1]
- [x] Quebras de página [49]
- [x] Grade dinâmica [1]
- [x] Pontos de conexão visíveis [27]
- [x] Ajustar a: régua, grade, guias, geometria [91]
- [x] Colar a: geometria, guias, alças, vértices e pontos [1]
- [x] Força do ajuste [15]
- [x] Extensões de forma [15]
- [x] Zoom por porcentagem e controle deslizante [92]
- [x] Ajustar à janela [61]
- [x] Largura da página [1]
- [x] Painel Panorâmica e Zoom [92]
- [x] Painel Tamanho e Posição [32]
- [x] Painel Navegação do diagrama [87]
- [x] Nova janela do mesmo desenho [1]
- [x] Organizar lado a lado e em cascata [1]
- [x] Alternar janelas [61]
- [x] Barra de status [1]
- [x] Unidade de medida [93]

## Suplementos (Extras do Visio)
- [x] Matriz de formas [94]
- [x] Área e perímetro da forma [95]
- [x] Ferramenta de medida [96]
- [x] Cotas [95]

## Forma (contexto e Operações)
- [x] União [97]
- [x] Combinar [97]
- [x] Fragmentar [97]
- [x] Interseção [97]
- [x] Subtrair [97]
- [x] Aparar [98]
- [x] Unir linhas [1]
- [x] Deslocar (paralelas) [1]
- [x] Ajustar curva [1]
- [x] Inverter pontas [1]
- [x] Mover, dimensionar e manter proporção [32]

## Contêiner (contexto)
- [x] Pôr e tirar formas [43]
- [x] Adicionar seleção a contêiner novo [1]
- [x] Margens [99]
- [x] Ajustar ao conteúdo [43]
- [x] Redimensionar sozinho [100]
- [x] Estilo do contêiner [99]
- [x] Estilo do título e sem título [99]
- [x] Bloquear [43]
- [x] Selecionar conteúdo [43]
- [x] Desfazer contêiner [43]
- [x] Listas: ordem e inserir antes ou depois [1]

## Organograma
- [x] Assistente a partir de planilha ou texto [101]
- [x] Assistente digitando os dados [101]
- 2ª fase Assistente a partir do Exchange: depende de servidor e conta [101]
- [x] Soltar subordinado sobre o superior [102]
- [x] Tipos de cargo: executivo, gerente, assistente, consultor, vaga etc. [103]
- [x] Mudar o tipo de cargo [104]
- [x] Layout: horizontal, vertical, lado a lado e híbrido [105]
- [x] Organizar subordinados [105]
- [x] Refazer layout [105]
- [x] Mover para a esquerda ou acima, direita ou abaixo [105]
- [x] Mostrar ou ocultar subordinados [104]
- [x] Espaçamento e tamanho das formas [105]
- [x] Estilos de forma do organograma [103]
- [x] Inserir, trocar, mostrar e apagar imagem [103]
- [x] Inserir várias imagens de uma pasta [103]
- [x] Opções de exibição [106]
- [x] Dividir em várias páginas [107]
- [x] Sincronizar cópias entre páginas [107]
- [x] Quadro de equipe [103]
- [x] Relação pontilhada [103]
- [x] Importar dados [103]
- [x] Exportar dados para planilha ou texto [103]
- [x] Comparar duas versões [103]

## Planta
- [x] Paredes que se unem nos cantos [108]
- [x] Forma de sala [108]
- [x] Portas e janelas que giram e colam na parede [108]
- [x] Plano de espaço: espaços e recursos [109]
- [x] Importar dados de espaços e recursos [109]
- [x] Janela Explorador com itens não posicionados [109]
- [x] Opções de exibição dos espaços [109]
- [x] Escala e unidade próprias da planta [50]

## Funcional Cruzado
- [x] Orientação horizontal ou vertical [110]
- [x] Inserir raia antes ou depois [110]
- [x] Reordenar raia arrastando [110]
- [x] Redimensionar raia [110]
- [x] Excluir raia com as formas [110]
- [x] Inserir separador de fase [110]
- [x] Mover separador empurra as formas [110]
- [x] Barra de título e nome das raias [110]
- [x] Mostrar ou ocultar título e separadores [111]

## Linha do Tempo
- [x] Linha do tempo em bloco, linha e cilindro [112]
- [x] Configurar período, escala e formato de data [112]
- [x] Marco [112]
- [x] Intervalo [112]
- [x] Linha do tempo expandida [112]
- [x] Importar do Project [113]
- [x] Exportar para o Project [113]

## Gantt, PERT e Calendário
- [x] Gráfico de Gantt com opções de data e unidade [114]
- [x] Tarefas com início, fim e duração [114]
- [x] Vincular tarefas dependentes [114]
- [x] Dias e horas úteis [114]
- [x] Importar tarefas de planilha ou texto [115]
- [x] Rede PERT [116]
- [x] Calendário de dia, semana, mês e ano [117]
- [~] Importar compromissos do Outlook: lê o .ics exportado pelo Outlook; sem ligar à conta [118]

## Debate (mapa mental)
- [x] Tópico principal, subtópico e mesmo nível [119]
- [x] Janela Estrutura de Tópicos [119]

## Diagrama Dinâmico
- [x] Criar a partir de planilha [120]
- [x] Adicionar categoria (dividir nó) [120]
- [x] Totais: soma, média, mínimo, máximo e contagem [120]
- [x] Classificar e filtrar [120]

## Engenharia de Processo
- [x] Tubulação que se divide ao inserir válvula [121]
- [x] Etiqueta automática do componente [121]
- [x] Renumerar componentes [121]
- [x] Listas de equipamentos, tubos, válvulas e instrumentos [121]

## Banco de dados
- [x] Entidade com atributos e chaves [122]
- [x] Relação com cardinalidade [122]
- [x] Engenharia reversa de banco existente [123]
- [x] Notação relacional, IDEF1X ou pé de galinha [124]
- [x] Mostrar verbo, cardinalidade e ação referencial [125]

## ShapeSheet
- [x] Abrir para forma, página e documento [126]
- [x] Ver fórmulas ou valores [1]
- [x] Editar célula com fórmula [1]
- [x] Mostrar e inserir seções [1]
- [x] Inserir, excluir e mudar tipo de linha [1]
- [x] Inserir função ou nome [1]
- [x] Completar fórmula ao digitar [15]
- [x] Janela de rastreamento [1]
- [x] Geometria [127]
- [x] Alças de controle [127]
- [x] Pontos de conexão [127]
- [x] Células do usuário e rascunho [127]
- [x] Dados da forma [127]
- [x] Hiperlinks [127]
- [x] Campos de texto, caracteres, parágrafo e tabulação [127]
- [x] Camadas da página [127]
- [x] Paradas de gradiente [127]
- [x] Ações no menu da forma [128]

## Desenvolvedor
- [x] Mostrar a aba Desenvolvedor [129]
- [x] Explorador de Desenho [130]
- [x] Nome da forma [46]
- [x] Comportamento: tipo de interação, seleção e grupo [1]
- [x] Comportamento: duplo clique [131]
- [x] Proteção da forma [130]
- [x] Gravar macro [132]
- [x] Editor e execução de VBA [1]
- inviável Suplementos COM e .vsl: são binários que chamam o processo do Visio por COM; não carregam em outro programa [1]
- inviável Controles ActiveX: exigem hospedeiro ActiveX nativo; a tela em HTML não o oferece [1]

## Opções
- [x] AutoConectar [15]
- [x] Grade dinâmica e auxílios de desenho [15]
- [x] Dividir conectores [15]
- [x] Mostrar mais alças ao passar o mouse [15]
- [x] Centralizar seleção ao dar zoom [15]
- [x] Zoom com a roda do mouse [15]
- [x] Enter confirma o texto [15]
- [x] Precisão e suavização da forma livre [15]
- [x] Níveis de desfazer [15]
- [x] Transições suaves [15]
- [x] Quantidade de arquivos recentes [15]
- [x] Mostrar pesquisa de formas [15]
- [x] Nome e iniciais do usuário [15]
- [x] Formato padrão de salvamento [15]
- [x] Avisos ao abrir e salvar [15]
- [x] Cores da página, do fundo e do estêncil [15]
- [x] Letras e linhas por mestre no estêncil [15]
- [x] Modo desenvolvedor [15]
- [x] Pastas de Minhas Formas, desenhos, modelos e estênceis [133]
- [x] AutoCorreção [1]

## Faixa e janela
- [x] Recolher a faixa [1]
- [x] Pesquisar comando na barra de título [134]
- [x] Minibarra de formatação no botão direito [45]
- [x] Painéis flutuantes e encaixados [61]

## IA
- [~] Criar e alterar diagrama por texto: criar pela IA local testado; alterar por texto só pelo MCP [14]
- [~] Resumir diagrama em lista ou tabela: botão Resumir da IA local; sem teste do efeito [14]
- [x] Validar layout: sobreposição, texto vazando, fora da página e contraste [14]

## Modelos: Geral
- [x] Diagrama básico [2]
- [x] Diagrama de blocos [2]
- [x] Matriz de negócios [2]
- [x] Pirâmide [2]
- [x] Ciclo [2]
- [x] Diagrama de Venn [135]
- [x] Diagrama de árvore [136]
- [x] Desenho isométrico [137]

## Modelos: Fluxograma
- [x] Fluxograma básico [138]
- [x] Fluxograma funcional cruzado [110]
- [x] Diagrama BPMN [81]
- [x] Fluxo de trabalho [19]
- [x] IDEF0 [139]
- [x] SDL [19]
- [x] Fluxo de trabalho do SharePoint (só o estêncil) [19]
- [x] Seis Sigma [140]

## Modelos: Negócios
- [x] Organograma [103]
- [x] Análise de árvore de falhas [141]
- [x] Cadeia de processos EPC [142]
- [x] Mapa de fluxo de valor [143]
- [x] TQM [19]
- [x] Causa e efeito [19]
- [x] Auditoria [19]
- [x] Gráficos e tabelas de marketing [19]
- [x] ITIL [19]
- [x] Debate [119]
- [x] Diagrama dinâmico [120]
- [x] Casa da qualidade [140]

## Modelos: Rede
- [x] Rede básica [19]
- [x] Rede detalhada [144]
- [x] Diagrama de rack [145]
- [x] Active Directory [19]
- [x] Diretório LDAP [19]
- [x] Azure [146]
- [x] AWS [147]

## Modelos: Plantas e mapas
- [x] Planta baixa [108]
- [x] Layout de escritório [148]
- [x] Planta residencial [19]
- [x] Plano de espaço [109]
- [x] Planta de fábrica [149]
- [x] Planta do terreno [150]
- [x] Elétrica e telecomunicações [151]
- [x] HVAC [152]
- [x] Encanamento e tubulação [153]
- [x] Segurança e acesso [154]
- [x] Teto refletido [155]
- [x] Mapa de direções [156]
- [x] Mapa de direções 3D [156]

## Modelos: Software e banco de dados
- [x] UML classe [157]
- [x] UML sequência [158]
- [x] UML caso de uso [157]
- [x] UML atividade [157]
- [x] UML estado [157]
- [x] UML componente [157]
- [x] UML comunicação [157]
- [x] UML implantação [157]
- [x] Notação pé de galinha [122]
- [x] Notação de Chen [19]
- [x] Modelo de banco de dados [123]
- [x] Diagrama de fluxo de dados [159]
- [x] Wireframe de site e celular [19]
- [x] Mapa de site [19]
- [x] Aplicativo empresarial [19]
- [x] Estrutura do programa [19]

## Modelos: Engenharia
- [x] Elétrica básica [160]
- [x] Circuitos e lógica [160]
- [x] Sistemas de controle industrial [160]
- [x] Sistemas [19]
- [x] Potência hidráulica e pneumática [19]
- [x] Peças e montagem [161]
- [x] Tubulação e instrumentação (P&ID) [121]
- [x] Fluxo de processo (PFD) [121]

## Modelos: Agenda
- [x] Linha do tempo [112]
- [x] Gráfico de Gantt [114]
- [x] Gráfico PERT [116]
- [x] Calendário [117]

## Menu de contexto
- [x] Forma: recortar, copiar, colar, agrupar, ordem, alterar, dados, link e comentário [6]
- [x] Conector: tipo de linha, texto e formato [27]
- [x] Página: inserir, duplicar, renomear, excluir, reordenar e configurar [55]
- [x] Mestre: adicionar a Minhas Formas, editar e propriedades [63]
- [x] Raia: inserir antes ou depois [110]

## Atalhos
- [x] Ctrl+N, Ctrl+I, Ctrl+S: negrito, itálico, sublinhado [61]
- [x] Ctrl+Shift+> e Ctrl+Shift+<: aumentar e diminuir a fonte [61]
- [x] Ctrl+= e Ctrl+Shift+=: subscrito e sobrescrito [61]
- [x] Ctrl+Shift+K: versalete [61]
- [x] F11: caixa Texto [61]
- [x] F3: painel Formatar Forma [61]
- [x] Ctrl+X, Ctrl+C, Ctrl+V: recortar, copiar, colar [61]
- [x] Ctrl+Z: desfazer [54]
- [x] Ctrl+A: selecionar tudo no texto [61]
- [x] Ctrl+Shift+H: inserir campo de altura [61]
- [x] Enter ou Espaço: editar o texto da forma [61]
- [x] F2: alternar entre texto e seleção [61]
- [x] Esc: sair do texto ou da ferramenta [61]
- [x] Ctrl+Shift+P: pincel de formatação [61]
- [x] Ctrl+Shift+C e Ctrl+Shift+V: copiar e colar formatação [61]
- [x] Ctrl+G ou Ctrl+Shift+G: agrupar [61]
- [x] Ctrl+Shift+U: desagrupar [61]
- [x] Ctrl+Shift+F: trazer para a frente [61]
- [x] Ctrl+Shift+B: enviar para trás [61]
- [x] Ctrl+Q (Ctrl+L em inglês) e Ctrl+R: girar à esquerda e à direita [61]
- [x] Ctrl+H e Ctrl+J: inverter na horizontal e na vertical [61]
- [x] F8: alinhar formas [61]
- [x] Alt+F9: Ajustar e Colar [61]
- [x] Ctrl+1: Ponteiro [61]
- [x] Ctrl+2: Texto [61]
- [x] Ctrl+3: Conector [61]
- [x] Ctrl+4: Lápis [61]
- [x] Ctrl+5: Forma livre [61]
- [x] Ctrl+6: Linha [61]
- [x] Ctrl+7: Arco [61]
- [x] Ctrl+8: Retângulo [61]
- [x] Ctrl+9: Elipse [61]
- [x] Ctrl+Shift+1: Ponto de conexão [61]
- [x] Ctrl+Shift+4: Bloco de texto [61]
- [x] Ctrl+setas: sugestões do AutoConectar [61]
- [x] Tab e Shift+Tab: próxima forma e anterior [61]
- [x] Setas: mover a forma, ou a página se nada selecionado [61]
- [x] Shift+setas: mover um pixel [61]
- [x] Alt+F6 e Alt+Shift+F6: ampliar e reduzir [61]
- [x] Ctrl+Shift+W: ajustar à janela [61]
- [x] F5: apresentação [61]
- [x] Ctrl+Page Down e Ctrl+Page Up: trocar de página [61]
- [x] Ctrl+Tab ou Ctrl+F6: trocar de desenho aberto [61]
- [x] F6: passar entre painéis [61]
- [x] Ctrl+K: hiperlink [46]
- [x] Estêncil: setas, Home, End e Page Up/Down para andar [61]
- [x] Estêncil: Ctrl+Enter insere os mestres escolhidos [61]
- [x] Estêncil: Ctrl+A seleciona todos os mestres [61]
- [x] Estêncil em edição: Delete, Ctrl+X, Ctrl+V e F2 [61]

## Fontes
1. https://learn.microsoft.com/en-us/office/vba/api/visio.visuicmds
2. https://support.microsoft.com/en-us/visio/featured-visio-templates-and-diagrams
3. https://support.microsoft.com/fr-fr/office/collab-files/remove-hidden-data-and-personal-information-by-inspecting-documents-presentations-or-workbooks?ad=fr&correlationid=58a53e7b-1a17-4905-abc2-4432f9ab853c&ocmsassetid=ha010037593&rs=fr-fr&ui=fr-fr
4. https://support.microsoft.com/en-us/office/reduce-the-size-of-a-visio-file-5f7af540-4fb8-4ec7-80a2-92bd7749e714
5. https://support.microsoft.com/en-us/visio/prevent-changes-to-a-visio-file
6. https://support.microsoft.com/en-us/office/work-together-on-visio-drawings-413c0b5a-0d52-4ace-af85-8b9bf115bbbf
7. https://support.microsoft.com/en-us/office/reduce-or-enlarge-a-drawing-when-you-print-it-5adf808d-4c0c-494c-bf89-13930bb4274e
8. https://support.microsoft.com/en-US/Visio/print-gridlines
9. https://support.microsoft.com/en-US/Visio/add-a-header-or-footer-in-visio
10. https://support.microsoft.com/en-us/visio/format-footers-and-headers-in-visio
11. https://support.microsoft.com/en-us/visio/change-the-drawing-page-or-printer-paper-size
12. https://learn.microsoft.com/en-us/office/client-developer/visio/introduction-to-the-visio-file-formatvsdx
13. https://support.microsoft.com/en-us/visio/save-a-visio-diagram-as-a-graphic-or-image-file
14. https://support.microsoft.com/en-us/visio/visio-desktop-mcp/visio-desktop-mcp-tools-and-capabilities
15. https://learn.microsoft.com/en-us/office/vba/api/visio.applicationsettings
16. https://support.microsoft.com/en-US/Visio/save-a-drawing-as-a-web-page-htm-file
17. https://support.microsoft.com/en-us/visio/open-insert-convert-and-save-dwg-and-dxf-autocad-drawings
18. https://support.microsoft.com/en-us/office/document-visio-process-diagrams-in-word-48073f4f-c6d4-4cc0-b9ae-3cb65e2ee158
19. https://support.microsoft.com/en-us/visio/compare-visio-versions-and-features
20. https://support.microsoft.com/en-gb/office/export-shape-data-to-a-database-be4ab198-4f2f-43d0-8ed1-62985e2fedc1
21. https://support.microsoft.com/en-us/visio/import-or-insert-graphics-into-visio-drawings?ui=en-us&rs=en-us&ad=us
22. https://support.microsoft.com/en-us/visio/convert-multiple-autocad-drawings
23. https://support.microsoft.com/en-US/Visio/hide-or-show-layers-in-an-autocad-drawing
24. https://support.microsoft.com/en-US/Visio/copy-the-fill-and-formatting-from-one-shape-to-another
25. https://support.microsoft.com/en-us/office/format-text-in-a-visio-drawing-0f6befc2-feb2-4ee3-bf2a-ac8b3d293763
26. https://support.microsoft.com/en-us/visio/format-existing-text-as-vertical-text
27. https://support.microsoft.com/en-us/visio/edit-connector-lines-arrows-or-points
28. https://support.microsoft.com/en-au/office/add-edit-move-or-rotate-text-in-visio-11027d0c-c576-4112-8b09-f55b1c32928f
29. https://support.microsoft.com/en-US/Visio/draw-a-shape-in-visio
30. https://support.microsoft.com/en-us/visio/format-a-shape-in-visio
31. https://support.microsoft.com/en-us/visio/align-and-position-shapes-in-a-diagram
32. https://support.microsoft.com/en-us/visio/select-move-resize-and-rotate-shapes
33. https://support.microsoft.com/pt-br/topic/virar-ou-inverter-uma-forma-eb6e6348-f1e1-4229-b711-09a42ad8e02c
34. https://support.microsoft.com/en-us/visio/group-or-ungroup-shapes-in-visio
35. https://support.microsoft.com/en-us/visio/find-and-replace-text-in-visio
36. https://support.microsoft.com/en-us/visio/replace-one-shape-with-another
37. https://support.microsoft.com/pt-br/topic/ferramentas-de-sele%C3%A7%C3%A3o-de-formas-812c8f5a-e7c4-40ed-82f0-c796916878b3
38. https://support.microsoft.com/en-us/office/add-a-layer-adcb61d3-5e8b-431e-bb9d-4a35eae28e48
39. https://support.microsoft.com/en-us/office/use-layers-to-set-properties-for-multiple-shapes-e61f432b-998c-461a-b99c-c6fbcc5c62e5
40. https://support.microsoft.com/en-us/visio/lock-or-unlock-a-layer
41. https://support.microsoft.com/en-us/office/add-a-new-page-in-visio-46ac5427-ebfd-4082-9755-fdf9968069d3
42. https://support.microsoft.com/en-us/visio/insert-pictures-into-a-visio-diagram?redirectSourcePath=%252fen-ie%252farticle%252fadd-and-modify-a-picture-in-visio-online-2b658fd9-57ea-4824-a459-21d4eac74d0e&ui=en-US&rs=en-US&ad=US
43. https://support.microsoft.com/en-us/visio/clarify-the-structure-of-diagrams-by-using-containers-and-lists
44. https://support.microsoft.com/en-us/visio/annotate-a-diagram-by-using-callouts
45. https://support.microsoft.com/en-us/visio/add-connectors-between-visio-shapes
46. https://support.microsoft.com/en-us/office/add-or-remove-a-hyperlink-in-a-visio-drawing-271fb2a8-4081-47db-a333-487315c05085
47. https://support.microsoft.com/en-us/office/insert-a-text-field-into-a-shape-0225c22e-3e5e-4ea7-9ca0-1ec91386cb1e
48. https://support.microsoft.com/en-us/visio/crop-and-modify-pictures-by-using-the-picture-tools
49. https://support.microsoft.com/en-us/visio/change-the-page-setup-by-using-auto-size-or-selecting-size-and-orientation
50. https://support.microsoft.com/en-gb/office/change-the-drawing-scale-on-a-page-in-visio-05c24456-67bf-47f7-b5dc-d5caa9974f19
51. https://support.microsoft.com/en-us/visio/add-a-background-or-watermark-in-visio
52. https://support.microsoft.com/en-us/office/apply-a-professional-look-to-your-drawings-with-themes-fa448a47-88ef-49e3-a7ff-407bb694cb1c?redirectsourcepath=%252fen-us%252farticle%252fadd-shape-formats-and-themes-in-visio-for-the-web-11b978a8-a313-4d42-94a3-36b979ba9e60
53. https://support.microsoft.com/en-us/visio/add-a-page-border-or-title
54. https://support.microsoft.com/en-us/office/re-layout-a-diagram-in-visio-abfd3fbd-c2a8-4c11-bc4c-789466e6aedb
55. https://support.microsoft.com/en-us/visio/reorder-and-rename-pages
56. https://support.microsoft.com/en-us/office/copy-pages-and-shapes-in-a-visio-drawing-bf5c5262-0688-4306-a1ac-748e406b0e4f
57. https://support.microsoft.com/en-us/office/glue-or-unglue-connectors-c55370ae-a3c3-4468-9232-b32604f7252f
58. https://support.microsoft.com/pt-br/visio/add-and-edit-connector-text?ad=br&rs=pt-br&ui=pt-br
59. https://support.microsoft.com/en-us/visio/add-or-remove-connector-line-jumps
60. https://support.microsoft.com/en-US/Visio/use-the-shapes-window-to-organize-and-find-shapes
61. https://support.microsoft.com/pt-br/accessibility/visio/keyboard-shortcuts-for-visio
62. https://support.microsoft.com/en-us/office/find-more-shapes-and-stencils-0475ddea-2a0a-4dec-ab8c-7dda9e63bca9
63. https://support.microsoft.com/en-us/visio/create-save-and-share-custom-stencils
64. https://support.microsoft.com/en-us/office/copy-a-shape-from-one-stencil-to-another-95cd5577-1377-4767-a307-bf1ef8440df5
65. https://support.microsoft.com/en-us/visio/create-a-shape
66. https://support.microsoft.com/en-us/office/import-data-to-shapes-in-your-drawing-d174b3fd-3079-42fd-81e8-2dbf8d38bb03
67. https://support.microsoft.com/en-us/visio/data-selector-wizard
68. https://support.microsoft.com/en-us/office/refresh-imported-data-ab3668a1-873d-4109-8fa2-532670bc01e2
69. https://support.microsoft.com/en-us/office/enhance-your-data-with-data-graphics-5aac3853-4fc2-453d-8a82-776f91423f46
70. https://support.microsoft.com/en-us/visio/how-to-use-text-callout-data-graphics
71. https://support.microsoft.com/en-us/visio/how-to-use-data-bars
72. https://support.microsoft.com/en-us/office/color-shapes-according-to-their-data-fa42a92f-019d-4baa-940e-e477b9b9dfeb
73. https://learn.microsoft.com/en-us/office/vba/visio/concepts/about-displaying-data-graphically-visio
74. https://support.microsoft.com/en-us/office/move-data-graphics-85868c7d-44da-4cbe-a696-34fe9389c5b7?ui=en-us&rs=en-us&ad=us
75. https://support.microsoft.com/en-us/office/add-a-legend-to-data-graphics-38c5fe02-d785-4b37-9604-f80d11eae2b0
76. https://support.microsoft.com/en-us/office/add-data-to-visio-shapes-09272394-5243-4e1b-bcfa-425a8b4d1ce2
77. https://support.microsoft.com/en-us/office/add-data-sets-to-shapes-05264f86-4948-4132-8b4a-91636e6c9a7e
78. https://support.microsoft.com/en-us/visio/create-a-report-of-shape-data
79. https://support.microsoft.com/en-us/office/create-subprocesses-and-reuse-them-in-a-process-diagram-fdc231b7-2c47-4565-8716-8e94227caac6
80. https://support.microsoft.com/en-us/office/validate-a-structured-diagram-c98ecf8e-17d9-48df-9414-d482a90bbbb2
81. https://support.microsoft.com/en-us/visio/create-bpmn-compliant-processes
82. https://support.microsoft.com/en-us/visio/create-a-data-visualizer-diagram
83. https://support.microsoft.com/en-us/visio/use-the-create-diagram-from-data-wizard
84. https://support.microsoft.com/en-US/Visio/data-visualizer-frequently-asked-questions
85. https://support.microsoft.com/en-us/visio/create-a-diagram-in-excel-with-the-visio-data-visualizer-add-in
86. https://support.microsoft.com/en-au/visio/check-spelling-and-grammar-in-visio
87. https://support.microsoft.com/en-us/office/make-your-visio-diagram-accessible-to-people-with-disabilities-e2c847a9-f010-4fef-af65-16e252829d44
88. https://support.microsoft.com/en-US/Visio/review-and-add-comments-to-visio-diagrams
89. https://support.microsoft.com/en-us/visio/present-a-detailed-diagram-to-an-audience
90. https://support.microsoft.com/en-us/office/show-or-hide-rulers-in-visio-dc386513-5869-4d19-9071-1777d0451f89
91. https://support.microsoft.com/en-us/office/show-hide-or-change-the-grid-in-visio-8774ff39-c24d-4c03-a6ff-934a9e770cb9
92. https://support.microsoft.com/en-us/office/zoom-and-pan-in-a-diagram-f9ee5535-7402-4e97-8b93-127e3ecbf027
93. https://support.microsoft.com/en-us/visio/change-the-ruler-measurement-units-in-visio
94. https://learn.microsoft.com/en-us/answers/questions/4786790/how-do-i-create-a-2-d-array-of-shapes
95. https://support.microsoft.com/en-us/office/show-size-or-dimensions-of-shapes-in-visio-98fb5a5a-baab-41f6-b838-67c031ffa656?ad=us&redirectsourcepath=%252fpt-br%252farticle%252fmedir-formas-no-visio-6fdc79a7-ccf7-4105-90c5-db0a1f819299&rs=en-us&ui=en-us
96. https://support.microsoft.com/en-us/office/measure-the-distance-between-two-points-3f260f1e-d68b-4d98-b0d3-dcabca9d0dd2
97. https://support.microsoft.com/en-us/office/draw-a-picture-by-combining-and-merging-shapes-2c9ce121-7b28-46ed-aec9-eae20cdddb15
98. https://support.microsoft.com/en-us/office/trim-lines-and-shapes-in-visio-drawings-327ca90d-d4f4-4da5-af6d-7a8b1b689648
99. https://support.microsoft.com/en-us/visio/video-organize-shapes-in-containers
100. https://learn.microsoft.com/en-us/office/vba/api/visio.containerproperties.resizeasneeded
101. https://support.microsoft.com/en-us/visio/create-an-organization-chart-automatically-from-employee-data
102. https://support.microsoft.com/en-US/Visio/create-an-organization-chart-without-external-data
103. https://support.microsoft.com/en-us/visio/create-an-organization-chart-in-visio
104. https://support.microsoft.com/en-us/topic/how-to-create-flexible-organization-charts-in-visio-d2cf9960-24a1-4790-e626-ac4005be6308
105. https://support.microsoft.com/en-us/visio/lay-out-the-shapes-in-your-organization-chart?ui=en-us&rs=en-us&ad=us
106. https://support.microsoft.com/en-us/office/show-or-hide-information-in-a-visio-organization-chart-86a164a1-69bc-4e84-8c5c-2debe092f4dd
107. https://support.microsoft.com/en-US/Visio/about-breaking-your-organization-chart-across-multiple-pages
108. https://support.microsoft.com/en-ie/office/create-a-floor-plan-ec17da08-64aa-4ead-9b9b-35e821645791?ui=en-us&rs=en-ie&ad=ie
109. https://support.microsoft.com/en-us/office/create-a-space-plan-8cafd876-5d83-434c-bcdc-6892bea74736
110. https://support.microsoft.com/en-us/visio/create-a-cross-functional-flowchart
111. https://learn.microsoft.com/en-us/answers/questions/6023880/my-visio-suddently-showing-the-word-phase-between
112. https://support.microsoft.com/en-us/office/create-a-timeline-in-visio-49902c25-587d-4b81-98f3-124485bf8083
113. https://support.microsoft.com/en-us/office/import-and-export-timeline-data-between-visio-and-project-bc09becb-8c77-49b1-8e47-af3cf8cb7242
114. https://support.microsoft.com/en-us/visio/share-schedule-and-task-details-with-a-visio-gantt-chart
115. https://support.microsoft.com/en-us/office/import-data-from-project-into-a-visio-gantt-chart-28ba5c52-3f41-4fb5-b044-0281c71a9b58
116. https://support.microsoft.com/en-us/office/create-visio-pert-charts-to-plan-projects-and-analyze-dependencies-fe81f477-963e-4977-8e5b-7be634030deb
117. https://support.microsoft.com/en-gb/office/create-a-calendar-in-visio-7e109f41-d8f3-4de4-ba88-ea47d46dafa3
118. https://support.microsoft.com/en-us/topic/397ce3f8-9762-4d67-b9e8-266f96d9c0ad
119. https://support.microsoft.com/en-us/visio/create-a-mind-map-in-visio
120. https://support.microsoft.com/en-US/Visio/create-a-pivotdiagram-in-visio
121. https://support.microsoft.com/en-us/visio/create-a-p-id-or-pfd
122. https://support.microsoft.com/en-us/visio/create-a-diagram-with-crow-s-foot-database-notation
123. https://support.microsoft.com/en-us/visio/create-a-database-model-also-known-as-entity-relationship-diagram-in-visio
124. https://support.microsoft.com/en-us/office/show-crow-s-foot-notation-in-a-database-model-diagram-2b199d79-c75f-4936-9bbe-808713f6bda3
125. https://support.microsoft.com/en-us/visio/define-a-relationship-in-a-database-model-diagram
126. https://learn.microsoft.com/en-us/office/client-developer/visio/open-the-shapesheet-for-a-shape-page-or-document
127. https://learn.microsoft.com/en-us/office/vba/api/visio.vissectionindices
128. https://learn.microsoft.com/en-us/office/vba/visio/How-to/add-macros-or-add-ons-to-a-shape-s-shortcut-menu
129. https://learn.microsoft.com/en-us/office/vba/visio/how-to/run-visio-in-developer-mode
130. https://support.microsoft.com/en-us/office/prevent-or-allow-changes-to-shapes-e65decf4-0eed-4fd6-a7d9-b286abcbc7eb
131. https://learn.microsoft.com/en-us/office/vba/visio/How-to/associate-macros-or-add-ons-with-the-double-click-behavior-of-shapes
132. https://support.microsoft.com/en-gb/office/record-macros-in-visio-05c29ac5-922d-4fd4-8d60-8e2ccd3ecc5a
133. https://learn.microsoft.com/en-us/office/client-developer/visio/run-in-developer-mode-display-the-developer-tab
134. https://support.microsoft.com/en-us/visio/what-s-new-in-visio-2024
135. https://support.microsoft.com/en-us/office/create-a-venn-diagram-in-visio-447d65f4-79a3-411d-811d-bfdea7f83e2d
136. https://support.microsoft.com/en-us/visio/create-a-tree-diagram
137. https://support.microsoft.com/en-us/visio/isometric-drawings
138. https://support.microsoft.com/en-us/visio/create-a-basic-flowchart-in-visio
139. https://support.microsoft.com/en-us/office/create-idef0-diagrams-ea7a9289-96e0-4df8-bb26-a62ea86417fc
140. https://support.microsoft.com/en-us/visio/create-a-six-sigma-flowchart-or-house-of-quality-diagram
141. https://support.microsoft.com/en-us/visio/create-a-fault-tree-analysis-diagram
142. https://support.microsoft.com/en-us/visio/create-an-event-driven-process-chain-epc-diagram
143. https://support.microsoft.com/en-us/visio/process-diagrams-in-visio
144. https://support.microsoft.com/en-us/visio/create-a-detailed-network-diagram-in-visio-linked-to-external-data
145. https://support.microsoft.com/en-us/visio/create-a-rack-diagram
146. https://support.microsoft.com/en-us/visio/create-azure-diagrams-in-visio
147. https://support.microsoft.com/en-us/visio/create-aws-diagrams-in-visio
148. https://support.microsoft.com/en-au/visio/create-an-office-layout-diagram
149. https://support.microsoft.com/en-US/Visio/create-a-plant-layout
150. https://support.microsoft.com/en-gb/office/create-a-site-plan-d6d55b55-4e35-49b9-9d96-705485d9e2dd
151. https://support.microsoft.com/en-us/office/create-an-electrical-and-telecom-plan-5430cb52-551e-483b-b777-30ba2f772f91
152. https://support.microsoft.com/en-us/visio/create-an-hvac-plan-in-visio?ui=en-us&rs=en-us&ad=us
153. https://support.microsoft.com/en-us/visio/create-a-plumbing-and-piping-plan
154. https://support.microsoft.com/en-US/Visio/create-a-security-and-access-plan
155. https://support.microsoft.com/en-US/Visio/create-a-reflected-ceiling-plan
156. https://support.microsoft.com/en-us/visio/create-a-map-in-visio
157. https://support.microsoft.com/en-us/visio/uml-diagrams-in-visio
158. https://support.microsoft.com/en-us/visio/create-a-uml-sequence-diagram
159. https://support.microsoft.com/en-us/visio/create-a-data-flow-diagram-in-visio
160. https://support.microsoft.com/en-us/visio/create-an-electrical-engineering-diagram
161. https://support.microsoft.com/en-us/visio/create-part-and-assembly-drawings-in-visio

## Autoavaliação
Nota como editor de diagramas: **9**.

Pior que o original: sem DWG (a biblioteca depende do sim do dono; DXF entra e sai); compromissos do Outlook só pelo arquivo .ics, sem ligar à conta; o que usa IA ficou de fora por decisão do dono. Macros, objetos incorporados, saltos de 2 a 7 lados e força do ajuste entraram em 29/12. Teste em 29/12, na árvore real: 36 de 36 partes.

.vsdx: lê e grava, relido por leitor independente do pacote. **Não foi aberto no Visio real**, que não existe neste computador.

Lado a lado e alternar janelas: no teste nenhuma janela abre; confere-se o pedido da tela e a divisão calculada, não a janela indo para a frente.

TIFF: as 6 compressões foram relidas por outro programa (Pillow), ponto a ponto.
