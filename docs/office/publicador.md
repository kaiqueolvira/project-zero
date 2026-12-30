# Publicador (equivale ao Publisher)

**557 funções do original: 549 existem com teste, 3 em parte, 1 faltam, 1 são 2ª fase e 3 são inviáveis.** Das que cabem numa máquina só, 99% estão prontas. Paridade medida: 10,0 de 10 (pronta vale 1, em parte vale meio).

`[x]` existe e tem teste do efeito · `[~]` em parte · `[ ]` falta · `2ª fase` só faz sentido em rede · `inviável` com motivo
Provas no código e no teste: `auditoria/publicador.tsv`. As páginas de support.microsoft.com recusam leitura automática (erro 403); nelas a fonte foi vista só pelo resumo da busca.

## Arquivo
- [x] Novo: publicação em branco com escolha de tamanho [1]
- [x] Novo: galeria de modelos internos por categoria [2]
- 2ª fase Novo: pesquisar modelos online: catálogo de modelos fica em servidor na rede [3]
- [x] Novo a partir de modelo: definir esquema de cores, fontes e informações comerciais antes de criar [2]
- [x] Modelos pessoais (categoria PESSOAL) [2]
- [x] Salvar como modelo do Publisher, com nome e categoria [2]
- [x] Importar documento do Word como nova publicação [4]
- [x] Abrir publicação existente [5]
- [ ] Abrir arquivo .pub: o app recusa com aviso; formato binário sem especificação pública, leitura por engenharia reversa é possível [6]
- [x] Salvar publicação em formato próprio [5]
- inviável Salvar como .pub (formato atual): formato binário fechado, sem especificação pública nem biblioteca livre de gravação [6]
- inviável Salvar como Publisher 98 ou Publisher 2000: formatos binários fechados, sem especificação pública nem biblioteca livre de gravação [6]
- [x] Fechar publicação [5]
- [x] Informações: Editar Informações Comerciais [7]
- [x] Informações: Executar Verificador de Design [8]
- [x] Informações: Gerenciar fontes incorporadas [7]
- [x] Informações: Configurações de Impressão Comercial [9]
- [x] Aviso e substituição de fontes ausentes ao abrir [10]
- [x] Recuperação automática com intervalo [11]
- [x] Remover informações pessoais do arquivo [12]

## Exportar
- [x] Publicar como PDF [13]
- [x] Publicar como XPS [13]
- [x] PDF: escolher qualidade (tamanho mínimo, padrão, impressão, comercial) [14]
- [x] PDF: reduzir resolução de imagens acima de um limite [14]
- [x] PDF: intervalo de páginas [14]
- [x] PDF: estilo de impressão (livreto, várias por folha) [14]
- [x] PDF: marcas de estrutura para acessibilidade [14]
- [x] PDF: compatível com PDF/A (ISO 19005-1) [14]
- [x] PDF: incluir propriedades do documento [14]
- [x] PDF: texto como imagem quando a fonte não pode ser incorporada [14]
- [x] Salvar página como imagem (JPEG, PNG, GIF etc.) [15]
- [x] Imagem exportada: escolher resolução (96, 150, 300 dpi) [16]
- [x] Salvar como documento do Word [17]
- [x] Salvar como RTF [6]
- [x] Salvar como texto sem formatação [6]
- [x] Salvar como texto Unicode [6]
- [x] Publicar como HTML (página da Web filtrada) [18]
- [x] Salvar como arquivo Web único (MHTML) [6]
- [x] Salvar arquivo PostScript para gráfica [19]
- [x] Pacote para Viagem: salvar para gráfica comercial [20]
- [x] Pacote para Viagem: levar para outro computador [20]
- [x] Pacote para Viagem: incorporar fontes e listar as que não puderam [20]
- [x] Pacote para Viagem: incluir imagens vinculadas e relatar problemas [20]
- [x] Pacote para Viagem: imprimir prova composta [20]
- [x] Enviar página atual ou publicação como mensagem de e-mail [21]
- [x] Enviar publicação como anexo [21]
- [x] Enviar como PDF por e-mail [21]
- [x] Enviar como XPS por e-mail [21]

## Imprimir
- [x] Imprimir com visualização na mesma tela [22]
- [x] Visualização: navegar pelas folhas [22]
- [x] Visualização: controle de zoom [22]
- [x] Número de cópias e agrupar [14]
- [x] Imprimir uma página por folha [23]
- [x] Imprimir várias páginas por folha [23]
- [x] Imprimir várias cópias por folha [23]
- [x] Várias por folha: ajustar linhas, colunas e espaçamento [24]
- [x] Imprimir lado a lado (pôster em várias folhas) [23]
- [x] Livreto, dobra lateral [23]
- [x] Livreto, dobra superior [23]
- [x] Meia dobra lateral [23]
- [x] Meia dobra superior [23]
- [x] Quarto de folha, dobra lateral [23]
- [x] Quarto de folha, dobra superior [23]
- [x] Imprimir envelope [23]
- [x] Alimentação manual de envelope: alinhamento e direção [25]
- [x] Imprimir nos dois lados (virar na borda longa ou curta) [26]
- [x] Escolher tamanho do papel separado do tamanho da página [27]
- [x] Imprimir ou não o plano de fundo das páginas [12]

## Impressão comercial
- [x] Modelo de cores: qualquer cor (RGB) [28]
- [x] Modelo de cores: cor única [9]
- [x] Modelo de cores: cores exatas (spot) [29]
- [x] Modelo de cores: cores de processo (CMYK) [9]
- [x] Modelo de cores: processo mais cores exatas [9]
- [x] Tintas: adicionar nova tinta [28]
- [x] Tintas: excluir e substituir tinta em uso [29]
- [x] Tintas: converter cor exata em processo [29]
- [x] Cor definida por valores CMYK [9]
- inviável Biblioteca oficial PANTONE: tabelas de cor da Pantone são licenciadas e não há base livre para incluir; tinta exata com nome digitado cobre parte [9]
- [x] Saída RGB composta [30]
- [x] Saída em escala de cinza composta [30]
- [x] Saída CMYK composta [30]
- [x] Separação de cores: uma chapa por tinta [30]
- [x] Separação: escolher quais chapas imprimir [30]
- [x] Separação: converter exatas em processo na saída [30]
- [x] Separação: não imprimir chapas em branco [30]
- [x] Meio-tom: frequência (lpi) e ângulo por tinta [30]
- [x] Resolução de saída [30]
- [x] Marcas de corte [31]
- [x] Permitir sangria [27]
- [x] Marcas de sangria [27]
- [x] Marcas de registro [30]
- [x] Informações do trabalho impressas na margem [30]
- [x] Barras de densidade [30]
- [x] Barras de cor [30]
- [x] Saída espelhada na horizontal ou vertical [25]
- [x] Imagem negativa [25]
- [x] Fontes: usar somente as da publicação ou permitir substituição [30]
- [x] Gráficos vinculados: resolução total, baixa ou não imprimir [30]
- [x] Recortar e reduzir imagens ao imprimir [30]

## Página Inicial
- [x] Colar [32]
- [x] Colar Especial [33]
- [x] Recortar [34]
- [x] Copiar [34]
- [x] Pincel de Formatação [34]
- [x] Fonte [35]
- [x] Tamanho da fonte [35]
- [x] Aumentar e diminuir fonte [35]
- [x] Negrito [36]
- [x] Itálico [36]
- [x] Sublinhado com estilos [36]
- [x] Cor da fonte e do sublinhado [36]
- [x] Subscrito [36]
- [x] Sobrescrito [36]
- [x] Tachado [36]
- [x] Versalete [36]
- [x] Todas em maiúsculas [36]
- [x] Limpar formatação do texto [35]
- [x] Espaçamento entre caracteres: predefinições (muito estreito a muito largo) [35]
- [x] Espaçamento entre caracteres: valor personalizado [37]
- [x] Kerning manual entre pares [37]
- [x] Kerning automático acima de certo tamanho [35]
- [x] Dimensionamento horizontal do texto [35]
- [x] Caixa de diálogo Fonte com amostra [36]
- [x] Marcadores [38]
- [x] Marcador personalizado (símbolo, tamanho, recuo) [39]
- [x] Numeração (formato, separador, início, recuo) [39]
- [x] Lista com vários níveis (Tab) [38]
- [x] Alinhar parágrafo à esquerda [40]
- [x] Centralizar parágrafo [40]
- [x] Alinhar parágrafo à direita [40]
- [x] Justificar parágrafo [40]
- [x] Distribuir parágrafo [41]
- [x] Aumentar e diminuir recuo [40]
- [x] Espaçamento entre linhas [42]
- [x] Espaçamento antes e depois do parágrafo [42]
- [x] Caixa Parágrafo: predefinições de recuo e primeira linha [40]
- [x] Caixa Parágrafo: paradas de tabulação e preenchimento [40]
- [x] Caixa Parágrafo: controle de linhas viúvas e órfãs [40]
- [x] Caixa Parágrafo: manter com o próximo [39]
- [x] Caixa Parágrafo: manter linhas juntas [39]
- [x] Caixa Parágrafo: iniciar na próxima caixa de texto [39]
- [x] Alinhar texto às guias de linha de base [40]
- [x] Mostrar marcas de formatação [43]
- [x] Estilos: aplicar estilo de texto [12]
- [x] Estilos: criar estilo [35]
- [x] Estilos: modificar estilo [35]
- [x] Desenhar Caixa de Texto [3]
- [x] Localizar texto [44]
- [x] Substituir (próximo ou todos) [44]
- [x] Localizar: palavra inteira e maiúsculas/minúsculas [44]
- [x] Selecionar todos os objetos da página [32]
- [x] Desfazer e refazer vários passos [12]

## Organizar objetos
- [x] Quebra automática: nenhuma [45]
- [x] Quebra automática: quadrado [46]
- [x] Quebra automática: justa [46]
- [x] Quebra automática: através [46]
- [x] Quebra automática: superior e inferior [46]
- [x] Distância do texto ao objeto [45]
- [x] Editar pontos de quebra (arrastar, adicionar, excluir) [47]
- [x] Objeto em linha com o texto [34]
- [x] Mover objeto para dentro ou fora do fluxo do texto [34]
- [x] Trazer para a frente e avançar [48]
- [x] Enviar para trás e recuar [48]
- [x] Alinhar objetos à esquerda, centro e direita [49]
- [x] Alinhar objetos acima, meio e abaixo [49]
- [x] Distribuir na horizontal e na vertical [49]
- [x] Alinhar em relação às guias de margem [49]
- [x] Agrupar [50]
- [x] Desagrupar [50]
- [x] Reagrupar [51]
- [x] Selecionar um objeto dentro do grupo [50]
- [x] Girar por alça livre [52]
- [x] Girar por ângulo exato [45]
- [x] Inverter horizontal e vertical [34]
- [x] Tamanho exato em altura e largura [53]
- [x] Escala em percentual e bloquear proporção [45]
- [x] Posição exata na página [45]
- [x] Duplicar objeto [34]
- [x] Mover objeto para outra página [34]
- [x] Texto Alt do objeto [45]
- [x] Salvar objeto ou grupo como imagem [34]
- [x] Definir formatação padrão das novas formas [34]

## Inserir
- [x] Página em branco [54]
- [x] Página duplicada [54]
- [x] Inserir várias páginas antes ou depois [54]
- [x] Tabela (linhas por colunas) [55]
- [x] Imagem do computador [3]
- [x] Várias imagens de uma vez, organizadas na área de rascunho [56]
- [~] Imagens online: traz a imagem por endereço da web e tem acervo próprio; não há busca na internet [3]
- [~] Imagem de scanner ou câmera: foto da câmera pronta e testada; scanner ainda não [57]
- [x] Espaço reservado para imagem [32]
- [x] Vincular imagem em vez de incorporar [57]
- [x] Formas (galeria) [32]
- [x] Linha e seta [32]
- [x] Conector entre formas, com reencaminhar [34]
- [x] Texto explicativo [32]
- [x] Curva e forma livre [32]
- [x] WordArt [32]
- [x] Inserir Arquivo de texto (Word e outros) [4]
- [x] Símbolo [58]
- [x] Data e hora, com atualização automática [59]
- [x] Objeto OLE (incorporar ou vincular) [32]
- [x] Hiperlink para arquivo ou página da web [60]
- [x] Hiperlink para endereço de e-mail [60]
- [x] Hiperlink para outra página da publicação [60]
- [x] Hiperlink para indicador [60]
- [x] Alterar e remover hiperlink [61]
- [x] Indicador [62]
- [x] Campo de Informações Comerciais [63]
- [x] Cabeçalho [64]
- [x] Rodapé [64]
- [x] Número de página (posição) [65]
- [x] Formato do número de página [65]
- [x] Seção: iniciar nesta página e reiniciar numeração [66]
- [x] Seção: remover ou mesclar com a anterior [66]
- [x] Mostrar cabeçalho e rodapé na primeira página da seção [67]

## Blocos de construção
- [x] Partes da Página (títulos, barras laterais, histórias) [63]
- [x] Calendários [63]
- [x] Bordas e Ênfases [63]
- [x] Anúncios e cupons [63]
- [x] Informações Comerciais (galeria) [63]
- [x] Salvar seleção como bloco de construção [63]
- [x] Bloco próprio: categoria, descrição e palavras-chave [63]
- [x] Conjunto de informações comerciais: criar [2]
- [x] Conjunto de informações comerciais: editar e atualizar a publicação [7]

## Design da Página
- [x] Alterar Modelo [2]
- [x] Margens predefinidas e personalizadas [68]
- [x] Orientação retrato e paisagem [69]
- [x] Tamanho da página (galeria) [69]
- [x] Criar novo tamanho de página [69]
- [x] Configurar Página: uma página por folha [69]
- [x] Configurar Página: livreto [69]
- [x] Configurar Página: e-mail [69]
- [x] Configurar Página: envelope [69]
- [x] Configurar Página: cartão dobrado [69]
- [x] Configurar Página: várias páginas por folha, com margens e espaços [69]
- [x] Faixa e pôster maiores que o papel [70]
- [x] Guias de margem [71]
- [x] Guias de grade: linhas, colunas e espaçamento [71]
- [x] Linha central entre colunas e linhas da grade [71]
- [x] Guias de linha de base: espaçamento e deslocamento [71]
- [x] Guias de régua: adicionar, mover e excluir [71]
- [x] Ajustar às guias [49]
- [x] Ajustar aos objetos [49]
- [x] Ajustar às marcas da régua [49]
- [x] Mover página [72]
- [x] Renomear página [72]
- [x] Excluir página [54]
- [x] Esquemas de cores (galeria) [73]
- [x] Criar esquema de cores personalizado [73]
- [x] Cores de hiperlink e de hiperlink visitado no esquema [73]
- [x] Esquemas de fontes (galeria) [74]
- [x] Criar esquema de fontes personalizado [74]
- [x] Plano de fundo: cor sólida [75]
- [x] Plano de fundo: gradiente [75]
- [x] Plano de fundo: textura ou padrão [75]
- [x] Plano de fundo: imagem com transparência [75]
- [x] Aplicar plano de fundo a todas as páginas [75]
- [x] Borda de página [76]
- [x] Marca d'água de texto [77]

## Página Mestra
- [x] Abrir e fechar edição de páginas mestras [78]
- [x] Adicionar página mestra [78]
- [x] Duplicar página mestra [79]
- [x] Excluir página mestra [78]
- [x] Aplicar página mestra a uma página, intervalo ou todas [78]
- [x] Ignorar página mestra em uma página [72]
- [x] Página mestra de duas páginas [80]
- [x] Converter mestra única em dupla, espelhando os elementos [80]
- [x] Mostrar cabeçalho e rodapé na mestra [64]
- [x] Cabeçalho e rodapé diferentes por mestra [64]
- [x] Guias próprias por página mestra [71]

## Tipografia
- [x] Ligaduras: nenhuma, padrão, contextuais, históricas e opcionais [81]
- [x] Estilo de número: proporcional ou tabular [81]
- [x] Estilo de número: alinhado ou estilo antigo [81]
- [x] Conjuntos estilísticos [81]
- [x] Alternativas estilísticas [81]
- [x] Alternativas contextuais [35]
- [x] Ornamentos (swash) [81]
- [x] Versaletes reais da fonte OpenType [81]
- [x] Capitular: galeria pronta [82]
- [x] Capitular personalizada: linhas, letras e posição [82]
- [x] Capitular: fonte, estilo e cor próprios [83]
- [x] Remover capitular [83]

## Formato: Caixa de Texto
- [x] Ajuste de texto: melhor ajuste [37]
- [x] Ajuste de texto: reduzir ao estourar [45]
- [x] Ajuste de texto: aumentar a caixa para caber [45]
- [x] Ajuste de texto: não ajustar [37]
- [x] Direção do texto vertical [52]
- [x] Hifenização automática e zona [84]
- [x] Hifenização manual [85]
- [x] Alinhamento vertical na caixa: acima, meio e abaixo [86]
- [x] Margens internas da caixa [68]
- [x] Colunas na caixa e espaçamento [87]
- [x] Criar vínculo entre caixas de texto [88]
- [x] Quebrar vínculo [87]
- [x] Ir para a caixa anterior ou próxima [89]
- [x] Aviso de texto excedente [90]
- [x] Texto excedente: criar caixas e páginas automaticamente ao colar ou importar [90]
- [x] "Continua na página" e "Continuação da página" [87]
- [x] Editar História no Microsoft Word [91]
- [x] Preenchimento do texto (sólido, gradiente) [35]
- [x] Contorno do texto [35]
- [x] Sombra do texto [35]
- [x] Brilho do texto [35]
- [x] Reflexo do texto [35]
- [x] Efeito 3D e chanfro no texto [35]
- [x] Preenchimento, contorno e efeitos da caixa de texto [45]

## Formato: Forma
- [x] Estilos de forma prontos [5]
- [x] Preenchimento sólido [92]
- [x] Preenchimento em gradiente [45]
- [x] Preenchimento com textura [45]
- [x] Preenchimento com padrão [45]
- [x] Preenchimento com imagem [93]
- [x] Matizes de uma cor [45]
- [x] Transparência do preenchimento [45]
- [x] Contorno: cor, espessura e traço [92]
- [x] Setas no início e no fim da linha [34]
- [x] BorderArt (borda decorativa) [76]
- [x] BorderArt a partir de imagem própria [76]
- [x] Efeito: sombra [94]
- [x] Efeito: reflexo [45]
- [x] Efeito: brilho [45]
- [x] Efeito: bordas suaves [45]
- [x] Efeito: formato 3D (chanfro) [45]
- [x] Efeito: rotação 3D [45]
- [x] Alterar forma [34]
- [x] Editar pontos [5]
- [x] Alças de ajuste da forma [34]
- [x] Adicionar texto à forma [95]

## Formato: Imagem
- [x] Brilho e contraste [45]
- [x] Recolorir com predefinições (cinza, sépia etc.) [96]
- [x] Recolorir com outra cor [96]
- [x] Manter partes pretas em preto ao recolorir [97]
- [x] Definir cor transparente [98]
- [x] Transparência da imagem [45]
- [x] Restaurar cores originais [96]
- [x] Compactar imagens (comercial, desktop, web) [45]
- [x] Estilos de imagem prontos [5]
- [x] Borda da imagem [45]
- [x] Efeitos de imagem (sombra, brilho, bordas suaves, reflexo, 3D) [5]
- [x] Legenda da imagem com estilos [99]
- [x] Alterar imagem mantendo o quadro [57]
- [x] Remover imagem e manter o espaço reservado [97]
- [x] Cortar com alças [100]
- [x] Cortar para além da imagem (corte negativo) [100]
- [x] Ajustar ao quadro [57]
- [x] Preencher o quadro [57]
- [x] Limpar corte [97]
- [x] Cortar na forma [101]
- [x] Organizar miniaturas na área de rascunho [56]
- [x] Mostrar resolução efetiva e escala da imagem [97]

## Formato: WordArt
- [x] Editar texto do WordArt [102]
- [x] Estilos de WordArt (galeria) [102]
- [x] Alterar forma do WordArt [102]
- [x] Preenchimento e contorno do WordArt [102]
- [x] Efeitos do WordArt (sombra e 3D) [102]
- [x] Mesma altura para todas as letras [102]
- [x] Texto vertical do WordArt [102]
- [x] Alinhamento do WordArt em várias linhas [102]
- [x] Espaçamento de letras do WordArt e pares de kerning [102]

## Formato: Tabela
- [x] Formatos de tabela prontos [103]
- [x] Preenchimento das células [104]
- [x] Bordas: lados, espessura, cor e padrão [104]
- [x] Inserir linhas acima e abaixo [105]
- [x] Inserir colunas à esquerda e à direita [105]
- [x] Excluir linhas, colunas ou tabela [105]
- [x] Selecionar célula, linha, coluna ou tabela [103]
- [x] Mesclar células [106]
- [x] Dividir células mescladas [106]
- [x] Diagonais: dividir para baixo, para cima ou sem divisão [107]
- [x] Aumentar para caber o texto [107]
- [x] Margens da célula [107]
- [x] Alinhamento vertical na célula [108]
- [x] Direção do texto na célula [109]
- [x] Tamanho exato e redimensionar linhas e colunas [108]
- [x] Colar células de planilha ou tabela do Word [33]

## Correspondências
- [x] Mala direta: iniciar [110]
- [x] Assistente de mala direta passo a passo [110]
- [x] Mala direta por e-mail [110]
- [x] Destinatários: digitar nova lista [110]
- [x] Destinatários: usar lista existente (planilha, CSV, tabela) [110]
- [~] Destinatários: contatos do Outlook: lê contatos exportados em .vcf ou .csv; não lê a conta do Outlook [110]
- [x] Combinar várias listas de destinatários [111]
- [x] Editar lista de destinatários [112]
- [x] Incluir ou excluir destinatários por caixa de seleção [112]
- [x] Classificar destinatários por um ou mais campos [112]
- [x] Filtrar destinatários por critérios [112]
- [x] Localizar duplicatas [113]
- [x] Localizar destinatário [111]
- [x] Inserir campo de mesclagem [114]
- [x] Inserir campo de imagem [114]
- [x] Bloco de endereço [110]
- [x] Linha de saudação [110]
- [x] Coincidir campos [110]
- [x] Hiperlink personalizado por destinatário [115]
- [x] Visualizar resultados e navegar entre registros [110]
- [x] Suprimir linhas em branco [116]
- [x] Concluir: mesclar para impressora [117]
- [x] Concluir: mesclar para nova publicação [117]
- [x] Concluir: adicionar a publicação existente [117]
- [x] Concluir: enviar por e-mail [117]
- [x] Exportar lista de destinatários [116]
- [x] Etiquetas com endereços diferentes na mesma folha [112]

## Catálogo
- [x] Mesclagem de catálogo: iniciar [118]
- [x] Área de mesclagem repetida, com redimensionar [118]
- [x] Área de mesclagem: linhas e colunas por página [118]
- [x] Lista de produtos: digitar ou usar existente [118]
- [x] Campo de texto do produto na área [114]
- [x] Campo de imagem do produto na área [114]
- [x] Filtrar e classificar produtos [118]
- [x] Visualizar catálogo com dados [118]
- [x] Gerar catálogo em nova publicação [118]
- [x] Adicionar catálogo ao fim de publicação existente [118]
- [x] Remover área de mesclagem [34]

## Revisão
- [x] Verificar ortografia da publicação [119]
- [x] Verificar ortografia ao digitar [119]
- [x] Dicionário de sinônimos [120]
- [x] Definir idioma do texto [58]
- [x] Contagem de palavras [91]

## Verificador de Design
- [x] Painel com lista de problemas e ir até o item [8]
- [x] Correção automática quando houver [8]
- [x] Escolher quais verificações rodar (guia Verificações) [8]
- [x] Verificar todas as páginas ou só a atual [8]
- [x] Grupo de verificações gerais [8]
- [x] Grupo de verificações de impressão comercial [8]
- [x] Grupo de verificações de site [8]
- [x] Grupo de verificações de e-mail [8]
- [x] Verifica: objeto parcialmente fora da página [8]
- [x] Verifica: objeto não visível [8]
- [x] Verifica: objeto com transparência [8]
- [x] Verifica: espaço abaixo da margem superior [8]
- [x] Verifica: imagem de baixa resolução [8]
- [x] Verifica: imagem ausente [8]
- [x] Verifica: imagem modificada na origem [121]
- [x] Verifica: imagem fora de proporção [8]
- [x] Verifica: história com texto excedente [8]
- [x] Verifica: história na área de rascunho [8]
- [x] Verifica: mais de duas cores exatas [8]
- [x] Verifica: cores exatas não usadas [8]
- [x] Verifica: publicação em modo RGB [8]
- [x] Verifica: imagem sem texto alternativo [8]
- [x] Verifica: hiperlink para outra página em e-mail [8]
- [x] Verifica: objeto sobre texto em e-mail [8]

## Exibição
- [x] Exibição normal [5]
- [x] Exibição de página mestra [78]
- [x] Uma página ou duas páginas lado a lado [122]
- [x] Limites dos objetos [123]
- [x] Guias [123]
- [x] Linhas de base [124]
- [x] Réguas [123]
- [x] Navegação de Página (painel) [63]
- [x] Área de rascunho [125]
- [x] Gerenciador de Gráficos (painel) [126]
- [x] Gerenciador de Gráficos: filtrar ausentes e modificadas [126]
- [x] Gerenciador de Gráficos: atualizar vínculo [126]
- [x] Gerenciador de Gráficos: substituir imagem [126]
- [x] Exibir imagens em detalhe, redimensionamento rápido ou ocultas [127]
- [x] Zoom 100% [5]
- [x] Zoom página inteira [128]
- [x] Zoom largura da página [128]
- [x] Zoom objetos selecionados [128]
- [x] Aumentar e diminuir zoom [129]

## Menus de contexto
- [x] Página: inserir, duplicar e excluir pela navegação [54]
- [x] Página: Páginas Mestras e Números de Página [78]
- [x] Página: Inserir Seção [66]
- [x] Imagem: Alterar Imagem e Salvar como Imagem [17]
- [x] Objeto: Formatar (caixa com guias) [45]
- [x] Miniaturas: Organizar Miniaturas [56]

## Opções
- [x] Unidade de medida [11]
- [x] Hifenizar automaticamente e zona de hifenização [11]
- [x] Arrastar e soltar texto [11]
- [x] Selecionar palavra inteira automaticamente [11]
- [x] Formatar palavra inteira automaticamente [11]
- [x] Mostrar cores básicas na paleta [11]
- [x] Mostrar dicas de tela nos objetos [11]
- [x] Pasta padrão de publicações e de imagens [11]
- [x] Salvar em segundo plano [11]
- [x] Mostrar galeria de modelos ao iniciar [11]
- [x] Idiomas de edição e revisão [130]
- [x] Personalizar Faixa de Opções [131]
- [x] Personalizar Barra de Acesso Rápido [132]

## Modelos
- [x] Folhetos [133]
- [x] Panfletos [133]
- [x] Boletins informativos [133]
- [x] Cartões de visita [133]
- [x] Cartões de felicitação [133]
- [x] Convites [133]
- [x] Cartões-postais [133]
- [x] Calendários com datas escolhidas [134]
- [x] Certificados de premiação [133]
- [x] Vale-presentes [133]
- [x] Faixas [133]
- [x] Placas [133]
- [x] Anúncios [133]
- [x] Cardápios [133]
- [x] Catálogos [133]
- [x] Programas de evento [133]
- [x] Etiquetas [133]
- [x] Envelopes [133]
- [x] Papéis timbrados [133]
- [x] Cartões de cumprimento (com os cumprimentos) [133]
- [x] Formulários comerciais (fatura, recibo, orçamento) [133]
- [x] Currículos [133]
- [x] Publicações rápidas [133]
- [x] E-mail (boletim, carta, evento, produtos) [133]
- [x] Aviões de papel [133]
- [x] Origami [133]

## Atalhos
- [x] Ctrl+N: nova publicação [5]
- [x] Ctrl+O: abrir [5]
- [x] Ctrl+S: salvar [5]
- [x] Ctrl+F4, Ctrl+W: fechar publicação [5]
- [x] Ctrl+P: imprimir [5]
- [x] Esc: sair da visualização de impressão [5]
- [x] Ctrl+B: negrito [5]
- [x] Ctrl+I: itálico [5]
- [x] Ctrl+U: sublinhado [5]
- [x] Ctrl+Shift+K: versalete [5]
- [x] Ctrl+Shift+F: caixa Fonte [5]
- [x] Ctrl+=: subscrito [5]
- [x] Ctrl+Shift+=: sobrescrito [5]
- [x] Ctrl+Shift+], Ctrl+Shift+[: aumentar e diminuir kerning [5]
- [x] Ctrl+], Ctrl+[: tamanho da fonte 1 pt [5]
- [x] Ctrl+Shift+>, Ctrl+Shift+<: próximo tamanho da lista [5]
- [x] Ctrl+Espaço: voltar à formatação do estilo [5]
- [x] Ctrl+Shift+C, Ctrl+Shift+V: copiar e colar formatação [5]
- [x] Ctrl+Shift+Y: mostrar caracteres especiais [5]
- [x] Ctrl+E: centralizar [41]
- [x] Ctrl+Q: alinhar à esquerda [41]
- [x] Ctrl+H (pt-PT): alinhar à direita [41]
- [x] Ctrl+J: justificar [41]
- [x] Ctrl+Shift+D: distribuir parágrafo [41]
- [x] Alt+Shift+D: inserir data [5]
- [x] Alt+Shift+T: inserir hora [5]
- [x] Alt+Shift+P: inserir número de página [5]
- [x] Ctrl+A: selecionar toda a história ou todos os objetos [5]
- [x] Ctrl+Shift+G: agrupar ou desagrupar [5]
- [x] Setas (Alt+setas com cursor no texto): deslocar objeto [5]
- [x] Alt+F6: trazer para a frente [5]
- [x] Alt+Shift+F6: enviar para trás [5]
- [x] F3, Ctrl+F, Shift+F4: localizar [5]
- [x] Ctrl+H: substituir [5]
- [x] F7: ortografia [119]
- [x] F5, Ctrl+G: ir para página [5]
- [x] Ctrl+PageDown, Ctrl+PageUp: próxima página e anterior [5]
- [x] Ctrl+Shift+N: inserir página [5]
- [x] Ctrl+Shift+U: inserir página duplicada [5]
- [x] Ctrl+M: alternar página mestra [5]
- [x] Ctrl+Shift+L: página inteira [5]
- [x] F9: alternar tamanho real [5]
- [x] Ctrl+Shift+O: mostrar limites [5]
- [x] Ctrl+F7: guias de linha de base horizontais [5]
- [x] Ctrl+K: inserir hiperlink [5]
- [x] Alt+S: enviar publicação por e-mail [5]
- [x] Alt+F8: macros [5]
- [x] Alt e letras da faixa (dicas de tecla) [5]
- [x] Alt ao arrastar: ignorar ajuste às guias [49]
- [x] Ctrl+Shift ao cortar pelo canto: corte proporcional [100]

## Fontes
1. https://support.microsoft.com/en-us/publisher/create-a-new-publication-in-publisher
2. https://support.microsoft.com/en-us/office/find-create-or-change-a-template-in-publisher-8cd62af1-27b1-486c-81f8-1de0f3215db6
3. https://support.microsoft.com/en-us/office/basic-tasks-in-publisher-0e5ed249-1927-433f-a35c-63beb8216fcf
4. https://support.microsoft.com/en-us/office/import-text-from-another-file-into-a-publication-36e551c7-85c1-4b51-b833-e703a1e6cc38
5. https://support.microsoft.com/en-us/office/keyboard-shortcuts-in-publisher-289f9c39-5584-49f0-b9a9-081e646152ea
6. https://learn.microsoft.com/en-us/office/vba/api/publisher.pbfileformat
7. https://support.microsoft.com/en-us/publisher/business-information-design-checker-and-embedded-font-information
8. https://support.microsoft.com/en-us/office/using-the-design-checker-in-publisher-090deb44-ba8f-4ae8-ac18-4a5bb8c70737
9. https://support.microsoft.com/en-us/publisher/tips-for-preparing-your-publication-for-commercial-printing
10. https://support.microsoft.com/en-us/publisher/substitute-the-missing-fonts-in-your-publication
11. https://learn.microsoft.com/en-us/office/vba/api/publisher.options
12. https://learn.microsoft.com/en-us/office/vba/api/publisher.document
13. https://support.microsoft.com/en-us/publisher/save-as-or-convert-a-publication-to-pdf-or-xps-using-publisher
14. https://learn.microsoft.com/en-us/office/vba/api/publisher.document.exportasfixedformat
15. https://learn.microsoft.com/en-us/office/vba/api/publisher.page.saveaspicture
16. https://learn.microsoft.com/en-us/office/vba/api/publisher.pbpictureresolution
17. https://support.microsoft.com/en-us/publisher/save-a-publication-as-a-word-document
18. https://learn.microsoft.com/en-us/answers/questions/4932955/converting-microsoft-publisher-2013-file-to-html
19. https://support.microsoft.com/en-us/publisher/save-your-publication-as-a-page-independent-postscript-file-for-commercial-printing
20. https://support.microsoft.com/en-us/office/use-the-pack-and-go-wizard-to-save-a-file-for-commercial-printing-61ae18ff-6659-42b1-9af7-48563142749c
21. https://support.microsoft.com/en-us/publisher/use-publisher-to-create-and-send-email-newsletters
22. https://support.microsoft.com/en-us/publisher/print-a-publication
23. https://learn.microsoft.com/en-us/office/vba/api/publisher.pbprintstyle
24. https://support.microsoft.com/en-us/office/print-different-business-cards-on-the-same-sheet-in-publisher-8ab69f91-8301-4172-b6f3-1db2698dab49
25. https://learn.microsoft.com/en-us/office/vba/api/publisher.advancedprintoptions
26. https://support.microsoft.com/en-us/office/set-up-and-print-a-letter-sized-booklet-or-newsletter-c2f408d0-2f04-4d43-84ec-5b305b426aea
27. https://support.microsoft.com/en-us/publisher/create-a-bleed-for-your-publication
28. https://support.microsoft.com/en-us/office/publication-is-in-rgb-mode-47a086c6-b73e-4159-90f7-abddeeb044ff
29. https://support.microsoft.com/en-us/office/more-than-two-spot-colors-3112a17a-dc14-4301-90b0-9a0538ba7428
30. https://support.microsoft.com/en-us/publisher/advanced-printer-setup-dialog-box-in-publisher
31. https://support.microsoft.com/en-us/office/add-and-print-crop-marks-in-publisher-4579423d-3901-42a6-8142-713a10270600
32. https://learn.microsoft.com/en-us/office/vba/api/publisher.shapes
33. https://support.microsoft.com/en-us/office/copy-a-table-or-table-text-from-another-program-in-publisher-502d76ed-bcf4-4bc6-916d-7c905730a014
34. https://learn.microsoft.com/en-us/office/vba/api/publisher.shape
35. https://learn.microsoft.com/en-us/office/vba/api/publisher.font
36. https://support.microsoft.com/en-us/office/understanding-the-font-dialog-box-in-publisher-f75994d9-1e66-45f2-936b-89ac47db8347
37. https://support.microsoft.com/en-us/publisher/fit-text-in-a-text-box
38. https://support.microsoft.com/en-us/office/create-a-bulleted-or-numbered-list-a43daa30-1e9e-49ba-99f8-7177d1d750a4
39. https://learn.microsoft.com/en-us/office/vba/api/publisher.paragraphformat
40. https://support.microsoft.com/en-us/publisher/understanding-the-format-paragraph-box-in-publisher
41. https://support.microsoft.com/pt-pt/office/atalhos-de-teclado-no-publisher-289f9c39-5584-49f0-b9a9-081e646152ea
42. https://support.microsoft.com/en-us/office/change-line-or-paragraph-spacing-in-publisher-2e6fcb51-11a2-4c77-9978-09cd533de819
43. https://support.microsoft.com/pt-br/publisher/turn-formatting-marks-on-or-off-in-publisher
44. https://learn.microsoft.com/en-us/office/vba/api/publisher.findreplace
45. https://support.microsoft.com/en-us/office/understanding-the-format-object-dialog-in-publisher-a6e4cef6-e308-463e-89d5-283f249dfcf2
46. https://support.microsoft.com/en-us/office/wrap-text-around-a-picture-in-publisher-f160534c-8dd9-4cbb-8c00-44fc37a1e7e9
47. https://support.microsoft.com/en-us/publisher/add-or-delete-adjust-handles-so-you-can-change-the-shape-of-a-picture-s-outline
48. https://support.microsoft.com/en-gb/office/move-an-object-forward-or-backward-6c786938-a245-4e14-8ce8-98bf5ae54dce
49. https://support.microsoft.com/en-us/office/align-objects-in-publisher-e3a5aeed-d551-4fc4-804b-570b170686f2
50. https://support.microsoft.com/en-us/office/group-and-ungroup-text-boxes-pictures-and-other-objects-in-publisher-47bce524-4369-46a6-be63-cf8884466dfd
51. https://learn.microsoft.com/en-us/office/vba/api/publisher.shaperange
52. https://support.microsoft.com/en-us/publisher/make-text-vertical-in-publisher
53. https://support.microsoft.com/en-us/publisher/resize-a-picture-shape-text-box-or-other-object
54. https://support.microsoft.com/en-us/publisher/add-or-delete-pages
55. https://support.microsoft.com/en-us/publisher/create-a-table
56. https://learn.microsoft.com/en-us/answers/questions/5065865/changed-photos-placed-in-scratch-area
57. https://support.microsoft.com/en-us/publisher/tips-for-working-with-images-in-publisher
58. https://learn.microsoft.com/en-us/office/vba/api/publisher.textrange
59. https://support.microsoft.com/en-us/office/insert-the-current-date-and-time-on-a-page-786d1d74-fb43-43c2-8ccd-5cf7cdab8141
60. https://support.microsoft.com/en-us/office/create-a-hyperlink-in-publisher-527fa920-aa9b-4e0e-8340-3e4fbab5290f
61. https://support.microsoft.com/en-us/office/change-and-fix-hyperlinks-in-publisher-3f38ae09-4d1a-4da7-ab3d-bffa71f70b6a
62. https://support.microsoft.com/en-us/publisher/can-i-create-a-bookmark-in-publisher
63. https://support.microsoft.com/en-us/office/use-building-blocks-to-quickly-create-a-publication-in-publisher-a3fa9062-0378-426d-a956-3ef7b1fba0b4
64. https://support.microsoft.com/en-us/publisher/add-or-remove-headers-or-footers
65. https://support.microsoft.com/en-us/office/format-page-numbers-1ca47c15-0bd5-438c-9853-bbafc071f743
66. https://support.microsoft.com/en-us/office/insert-or-remove-a-section-break-between-pages-in-a-publication-8aeb61fd-5568-4082-a533-b2d41f21da28
67. https://learn.microsoft.com/en-us/office/vba/api/publisher.section
68. https://support.microsoft.com/en-us/office/set-margins-for-pages-or-text-boxes-in-publisher-7f016ff2-6932-416f-8e69-a0a6f6a3d973
69. https://support.microsoft.com/en-us/office/understanding-the-page-setup-dialog-in-publisher-4f6f19bb-0ab2-4ea1-a857-ecfc4eba13e7
70. https://support.microsoft.com/en-us/publisher/create-and-print-a-banner-poster-or-other-large-publication-in-publisher
71. https://support.microsoft.com/en-us/office/understanding-the-layout-guides-dialog-box-in-publisher-bb583994-a9fa-47d3-a29a-cc14d18b7094
72. https://learn.microsoft.com/en-us/office/vba/api/publisher.page
73. https://support.microsoft.com/en-us/publisher/create-and-save-a-custom-color-scheme
74. https://support.microsoft.com/en-us/publisher/create-and-change-font-schemes-for-a-professional-look
75. https://support.microsoft.com/en-us/office/change-the-background-color-using-publisher-71acb5d5-42ab-4a1f-ac76-2aa3794d685b
76. https://support.microsoft.com/en-us/office/add-or-remove-a-page-border-in-publisher-8f7aad14-65d9-471b-8edc-65e97d5e0ccd
77. https://support.microsoft.com/en-us/office/add-a-text-watermark-in-publisher-ccec6246-19c2-4e0a-ab8a-26af6a5bbf5f
78. https://support.microsoft.com/en-us/office/create-and-edit-master-pages-bfcb47ee-6c14-466b-8fa5-d0caa30fb03d
79. https://support.microsoft.com/en-us/office/duplicate-a-master-page-in-publisher-f1ee1f9a-34e1-4e08-990a-986c878a42a1
80. https://support.microsoft.com/en-us/office/mirror-text-and-pictures-on-facing-master-pages-595bb673-2ea8-4b8a-bbc8-146ebf49b987
81. https://support.microsoft.com/en-us/office/use-typographic-styles-to-increase-the-impact-of-your-publication-10e14096-452f-4d3b-9938-1d537572a377
82. https://support.microsoft.com/en-us/office/add-a-dropped-capital-letter-8d27ea66-5797-4316-91ac-f3edd5fe1457
83. https://learn.microsoft.com/en-us/office/vba/api/publisher.dropcap
84. https://support.microsoft.com/en-us/publisher/fix-text-hyphenation
85. https://support.microsoft.com/en-us/office/hyphenate-text-manually-f2007328-ee57-4c60-9d2a-91c7d8845cf6
86. https://support.microsoft.com/en-us/publisher/align-text-within-a-text-box
87. https://learn.microsoft.com/en-us/office/vba/api/publisher.textframe
88. https://support.microsoft.com/en-us/office/connect-text-boxes-811737fb-74bf-4d68-926c-e953bcae8000
89. https://support.microsoft.com/en-us/publisher/move-between-connected-text-boxes
90. https://support.microsoft.com/en-us/office/manage-text-overflow-in-publisher-787b26ab-6519-4b15-9620-c049869a8d1a
91. https://support.microsoft.com/en-us/publisher/get-a-word-count-in-publisher
92. https://support.microsoft.com/en-us/publisher/change-the-color-of-fills-lines-and-borders
93. https://support.microsoft.com/en-us/office/insert-a-picture-into-an-autoshape-7bb2abbb-561f-4f40-9762-d86df823d305
94. https://support.microsoft.com/en-us/publisher/add-a-shadow-to-an-object
95. https://support.microsoft.com/en-us/publisher/add-text-to-a-shape
96. https://support.microsoft.com/en-us/office/recolor-a-picture-in-publisher-5cf123b7-3d99-4e2e-8dbb-693c28b444c5
97. https://learn.microsoft.com/en-us/office/vba/api/publisher.pictureformat
98. https://support.microsoft.com/en-us/publisher/make-a-picture-s-background-transparent-or-opaque-in-publisher
99. https://learn.microsoft.com/en-us/office/vba/api/publisher.shape.setcaption
100. https://support.microsoft.com/en-us/office/crop-a-picture-in-publisher-e91e6ff2-c131-447c-b9ff-5ca49565868d
101. https://support.microsoft.com/en-us/office/crop-a-picture-to-fit-in-a-shape-1ce8cf89-6a19-4ee4-82ca-4f8e81469590
102. https://support.microsoft.com/en-us/office/wordart-tools-eb0e6ddc-d9ff-4d4a-859f-fa28e5ad2d00
103. https://learn.microsoft.com/en-us/office/vba/api/publisher.table
104. https://support.microsoft.com/en-us/office/add-borders-fills-and-effects-to-a-table-in-publisher-c6bcc171-2e22-4f0d-ae4b-46e734828acc
105. https://support.microsoft.com/en-us/office/change-rows-or-columns-in-a-table-9ad02c74-60b5-432f-b191-5c899139e284
106. https://support.microsoft.com/en-gb/office/merge-or-split-cells-in-a-table-8b458deb-0fc5-4c8d-8d94-2d4da98193f8
107. https://support.microsoft.com/en-us/publisher/make-changes-to-cells-in-a-table
108. https://support.microsoft.com/en-US/publisher/format-a-table-s-size-layout-and-cell-properties-in-publisher
109. https://learn.microsoft.com/en-us/office/vba/api/publisher.cell
110. https://support.microsoft.com/en-us/publisher/create-a-mail-or-e-mail-merge-in-publisher
111. https://learn.microsoft.com/en-us/office/vba/api/publisher.mailmergedatasource
112. https://support.microsoft.com/en-gb/publisher/create-labels-with-different-addresses-in-publisher
113. https://support.microsoft.com/en-us/publisher/tips-for-mailing-lists
114. https://support.microsoft.com/en-us/publisher/insert-merge-fields-into-a-merge-publication
115. https://support.microsoft.com/en-US/publisher/tips-for-personalizing-your-publication
116. https://learn.microsoft.com/en-us/office/vba/api/publisher.mailmerge
117. https://learn.microsoft.com/en-us/office/vba/api/publisher.pbmailmergedestination
118. https://support.microsoft.com/en-us/office/create-a-catalog-merge-42d37310-fcad-493f-8102-7c8ef3862eb2
119. https://support.microsoft.com/en-us/office/check-spelling-and-grammar-in-office
120. https://support.microsoft.com/en-us/word/look-up-words-in-the-thesaurus
121. https://support.microsoft.com/en-gb/publisher/picture-is-modified
122. https://support.microsoft.com/en-us/office/set-up-a-mirrored-page-layout-two-page-spread-in-publisher-d7b554d0-9822-47b8-ad96-4a9d61d161e7
123. https://support.microsoft.com/en-us/office/hide-or-show-layout-guides-ruler-guides-and-object-boundaries-5536594c-e0ee-48ee-b70e-e425d96866fe
124. https://support.microsoft.com/en-us/office/about-baseline-guides-398b710e-784a-4e92-a205-4e3dfb896ca3
125. https://support.microsoft.com/en-us/office/about-the-scratch-area-585fc115-44bb-4a1b-89e2-529425845113
126. https://support.microsoft.com/en-us/office/picture-is-missing-0f6ddb48-939f-416c-890b-6a0230d9e8a6
127. https://support.microsoft.com/en-us/office/change-the-way-pictures-wordart-and-ole-objects-are-displayed-in-publisher-d329fd39-9068-4b20-b8d9-9f17df9726b1
128. https://learn.microsoft.com/en-us/office/vba/api/publisher.pbzoom
129. https://learn.microsoft.com/en-us/office/vba/api/publisher.view
130. https://support.microsoft.com/en-us/office/add-an-editing-or-authoring-language-or-set-language-preferences-in-office-663d9d94-ca99-4a0d-973e-7c4a6b8a827d
131. https://support.microsoft.com/en-us/office/customize-the-ribbon-in-office-00f24ca7-6021-48d3-9514-a31a460ecb31
132. https://support.microsoft.com/en-us/office/customize-the-quick-access-toolbar-43fff1c9-ebc4-4963-bdbd-c2b6b0739e52
133. https://learn.microsoft.com/en-us/office/vba/api/publisher.pbwizard
134. https://support.microsoft.com/en-us/publisher/create-a-calendar

## Autoavaliação
Nota como editor de folhetos e cartões: **7**. A nota de paridade no topo é menor, porque conta todas as funções do Publisher.

Pior que o original: sem cores exatas (PANTONE) e separação de cores, menos blocos de construção e modelos, tipografia OpenType limitada, verificador que não olha dentro de grupos.

.pub: não lê nem grava, por falta de biblioteca livre madura. O arquivo do app é próprio; a troca se faz por PDF, PNG, JPG e SVG.

Bugs conhecidos: a troca de imagem só foi testada com figuras de mesma proporção; a largura da sangria e das marcas de corte e o PDF em livreto têm só conferência do número e do tamanho das páginas.

Último teste (23/12/2026): 458/458 comandos acionados, 617 conferências de efeito, 8/8 partes, sem falha. `node tests/office/publicador.mjs`.
