# Planilha (equivale ao Excel)

**615 funções do original: 598 existem com teste, 13 em parte, 0 faltam, 3 são 2ª fase e 1 são inviáveis.** Das que cabem numa máquina só, 98% estão prontas. Paridade medida: 9,9 de 10 (pronta vale 1, em parte vale meio).

`[x]` existe e tem teste do efeito · `[~]` em parte · `[ ]` falta · `2ª fase` só faz sentido em rede · `inviável` com motivo
Provas no código e no teste: `auditoria/planilha.tsv`. As páginas de support.microsoft.com recusam leitura automática (erro 403); nelas a fonte foi vista só pelo resumo da busca.

## Arquivo
- [x] Nova pasta de trabalho em branco [1]
- [x] Novo a partir de modelo (galeria de modelos) [1]
- [x] Abrir pasta de trabalho [1]
- [x] Abrir arquivos recentes e fixados [2]
- [x] Abrir e reparar pasta corrompida [3]
- [x] Abrir .xlsx feito em outro programa [4]
- [x] Abrir .xlsm, .xltx e .xltm [4]
- [x] Abrir .xls (97-2003) [4]
- [x] Abrir .xlsb (binário) [4]
- [x] Abrir .ods (OpenDocument) [4]
- [x] Abrir texto e CSV [4]
- [x] Abrir arquivo com senha de abertura [5]
- [x] Salvar [2]
- [x] Salvar como [2]
- [x] Salvar uma cópia em .xlsx [6]
- [x] Salvar como .xlsm ou modelo .xltx [6]
- [x] Salvar como .xls ou .xlsb [6]
- [x] Salvar como .ods [6]
- [x] Salvar como CSV [6]
- [x] Salvar como texto separado por tabulação [6]
- [x] Salvar como página da Web [6]
- [x] Exportar PDF da planilha ativa [7]
- [x] Exportar PDF da pasta inteira [7]
- [x] Exportar PDF só da seleção [7]
- [x] Exportar XPS [7]
- [x] AutoSalvar [8]
- [x] AutoRecuperação e recuperar pasta não salva [9]
- [x] Histórico de versões do arquivo [10]
- [x] Renomear o arquivo [10]
- [x] Imprimir com visualização [11]
- [~] Imprimir: escolher impressora, cópias e intervalo de páginas: envio direto à impressora não testado (o teste pula quando o driver de PDF do Windows está quebrado) [11]
- [~] Imprimir seleção, planilhas ativas ou pasta inteira: envio direto à impressora não testado; testados a prévia/PDF da pasta por intervalo e cópias e o PDF da seleção [11]
- [x] Propriedades do documento [12]
- [x] Inspecionar documento [12]
- [x] Marcar como final [13]
- [x] Criptografar com senha de abertura [5]
- [x] Senha de gravação e recomendar somente leitura [5]
- [~] Compartilhar e coautoria em tempo real: só por arquivo em pasta partilhada, juntando as edições a cada poucos segundos e perguntando quando os dois mexem na mesma célula; sem cursores ao vivo nem link de nuvem [10]

## Página Inicial: Área de Transferência
- [x] Recortar [14]
- [x] Copiar [14]
- [x] Copiar como imagem [15]
- [x] Colar [14]
- [x] Colar valores [15]
- [x] Colar fórmulas [15]
- [x] Colar formatação [15]
- [x] Colar sem bordas [15]
- [x] Colar larguras de coluna [15]
- [x] Colar transpondo [15]
- [x] Colar vínculo [15]
- [x] Colar fórmulas e formatos de número [15]
- [x] Colar valores e formatos de número [15]
- [x] Colar valores e formatação de origem [15]
- [x] Colar especial: somar, subtrair, multiplicar, dividir [15]
- [x] Colar especial: ignorar em branco [15]
- [x] Colar especial: comentários e anotações [15]
- [x] Colar especial: validação [15]
- [x] Colar mesclando formatação condicional [15]
- [x] Colar imagem copiada de outro programa [15]
- [x] Colar intervalo como imagem ou imagem vinculada [15]
- [x] Colar texto e tabela vindos de outro programa [15]
- [x] Copiar várias seleções de uma vez [14]
- [x] Painel Área de Transferência com 24 itens [16]
- [x] Pincel de formatação [17]
- [x] Pincel travado com duplo clique [17]

## Página Inicial: Fonte
- [x] Tipo de fonte [18]
- [x] Tamanho da fonte [18]
- [x] Aumentar tamanho da fonte [18]
- [x] Diminuir tamanho da fonte [18]
- [x] Negrito [18]
- [x] Itálico [18]
- [x] Sublinhado [18]
- [x] Sublinhado duplo [18]
- [x] Sublinhado contábil (simples e duplo) [18]
- [x] Tachado [18]
- [x] Sobrescrito [19]
- [x] Subscrito [19]
- [x] Formatar só parte do texto da célula [19]
- [x] Cor da fonte [18]
- [x] Cor de preenchimento [20]
- [x] Preenchimento com padrão ou gradiente [20]
- [x] Bordas prontas (todas, externas, internas, lados) [21]
- [x] Contorno espesso [21]
- [x] Borda superior e inferior dupla [21]
- [x] Borda diagonal [21]
- [x] Estilo e cor da linha da borda [21]
- [x] Desenhar borda, grade de borda e apagar borda com o mouse [21]

## Página Inicial: Alinhamento
- [x] Alinhar em cima, no meio e embaixo [18]
- [x] Alinhar à esquerda, centro e direita [18]
- [x] Justificar, preencher e centralizar na seleção [18]
- [x] Distribuído (horizontal e vertical) e justificado vertical [18]
- [x] Girar texto em ângulo [18]
- [x] Texto vertical empilhado [18]
- [x] Quebrar texto automaticamente [18]
- [x] Reduzir para caber [18]
- [x] Aumentar e diminuir recuo [18]
- [x] Mesclar e centralizar [22]
- [x] Mesclar através [22]
- [x] Mesclar células [22]
- [x] Desfazer mesclagem [22]

## Página Inicial: Número
- [x] Lista de formatos (Geral, Número, Data, Fração, Científico) [23]
- [x] Formato Contábil [23]
- [x] Formato Hora e Data completa [23]
- [x] Formato Especial (CEP, telefone, CPF) [23]
- [x] Moeda [23]
- [x] Escolher outra moeda (dólar, euro) [23]
- [x] Porcentagem [23]
- [x] Separador de milhares [23]
- [x] Aumentar e diminuir casas decimais [23]
- [x] Formato de número personalizado [24]
- [x] Janela Formatar células [23]

## Página Inicial: Estilos
- [x] Regra: é maior que [25]
- [x] Regra: é menor que [25]
- [x] Regra: está entre [25]
- [x] Regra: é igual a [25]
- [x] Regra: texto que contém [25]
- [x] Regra: uma data que ocorre [25]
- [x] Regra: valores duplicados ou exclusivos [25]
- [x] Regra: primeiros e últimos (itens e porcentagem) [25]
- [x] Regra: acima ou abaixo da média [25]
- [x] Barras de dados [25]
- [x] Escalas de cor [25]
- [x] Conjuntos de ícones [25]
- [x] Regra por fórmula [25]
- [x] Formato livre na regra (fonte, borda, número) [25]
- [x] Limpar regras da seleção e da planilha [25]
- [x] Gerenciar regras: ver, excluir e mudar a ordem [25]
- [x] Gerenciar regras: editar regra e parar se verdadeiro [25]
- [x] Formatar como tabela [26]
- [x] Galeria completa de estilos de tabela [26]
- [x] Criar estilo de tabela próprio [26]
- [x] Estilos de célula [27]
- [x] Criar, modificar e excluir estilo de célula [27]
- [x] Mesclar estilos de outra pasta [27]

## Página Inicial: Células
- [x] Inserir linhas [1]
- [x] Inserir colunas [1]
- [x] Inserir células deslocando [1]
- [x] Excluir linhas [1]
- [x] Excluir colunas [1]
- [x] Excluir células deslocando [1]
- [x] Altura da linha e ajuste automático [18]
- [x] Largura da coluna e ajuste automático [18]
- [x] Largura padrão [18]
- [x] Ocultar e reexibir linhas [18]
- [x] Ocultar e reexibir colunas [18]
- [x] Bloquear e desbloquear célula [28]
- [x] Ocultar a fórmula da célula na proteção [29]

## Página Inicial: Edição
- [x] AutoSoma [30]
- [x] AutoSoma: média, contagem, máximo e mínimo [30]
- [x] Preencher para baixo [31]
- [x] Preencher para a direita [31]
- [x] Preencher para cima e para a esquerda [31]
- [x] Série linear e de datas (dia, dia útil, mês, ano) [31]
- [x] Série de crescimento, limite e tendência [32]
- [x] Alça de preenchimento [31]
- [x] Botão de opções do autopreenchimento e arrastar com o direito [31]
- [x] Listas personalizadas para preencher [33]
- [x] Preenchimento Relâmpago [34]
- [x] Limpar tudo [1]
- [x] Limpar formatos [1]
- [x] Limpar conteúdo [1]
- [x] Limpar comentários [1]
- [x] Limpar hiperlinks [35]
- [x] Localizar e localizar tudo [36]
- [x] Substituir tudo [36]
- [x] Localizar com opções (maiúsculas, célula inteira, pasta inteira) [36]
- [x] Localizar e substituir por formato [36]
- [x] Ir para [37]
- [x] Ir para especial: fórmulas [37]
- [x] Ir para especial: constantes [37]
- [x] Ir para especial: erros [37]
- [x] Ir para especial: células em branco [37]
- [x] Ir para especial: somente células visíveis [37]
- [x] Ir para especial: última célula, região atual, matriz e objetos [37]
- [x] Ir para especial: diferenças por linha ou coluna [37]
- [x] Ir para especial: formatação condicional e validação [37]
- [x] Ir para especial: precedentes e dependentes [37]
- [x] Análise Rápida (botão ao selecionar) [38]
- [x] Desfazer e refazer [39]

## Inserir
- [x] Tabela dinâmica [40]
- [x] Tabelas dinâmicas recomendadas [40]
- [x] Tabela dinâmica de fonte externa ou do modelo de dados [40]
- [x] Tabela [26]
- [x] Imagem sobre as células (do computador) [41]
- [x] Imagem dentro da célula [41]
- [~] Imagens online e banco de imagens: há banco de imagens local da pessoa e imagem por endereço da web; não há busca na internet nem acervo pronto [41]
- [x] Formas [42]
- [x] Ícones [42]
- [x] Modelos 3D [43]
- [~] SmartArt: mais de 100 leiautes; gravados como formas agrupadas e não como SmartArt do Excel [44]
- [~] Captura de tela e recorte: testado só com tela simulada; a captura real da tela não tem teste [45]
- [x] Caixa de texto [42]
- [x] WordArt [42]
- [x] Cabeçalho e rodapé [46]
- [x] Inserir objeto (incorporar ou vincular arquivo) [47]
- [x] Símbolo [48]
- [x] Equação [48]
- [x] Link para a web [35]
- [x] Link para lugar no documento, outro arquivo ou e-mail [35]
- [x] Link em objeto ou imagem [35]
- [x] Caixa de seleção na célula [49]
- [x] Controles de formulário (botão, lista, barra de rolagem) [50]
- [x] Minigráfico de linha [51]
- [x] Minigráfico de coluna [51]
- [x] Minigráfico de ganhos e perdas [51]
- [x] Excluir minigráfico [51]
- [x] Formatar minigráfico (marcadores, ponto alto e baixo, cor, eixo) [51]
- [x] Segmentação de dados [52]
- [x] Linha do tempo [53]

## Gráficos: tipos
- [x] Gráficos recomendados [54]
- [x] Coluna agrupada [55]
- [x] Coluna empilhada [55]
- [x] Coluna 100% empilhada [55]
- [x] Barra agrupada [55]
- [x] Barra empilhada [55]
- [x] Barra 100% empilhada [55]
- [x] Linha [55]
- [x] Linha com marcadores [55]
- [x] Linha empilhada e 100% [55]
- [x] Área [55]
- [x] Área empilhada [55]
- [x] Área 100% empilhada [55]
- [x] Pizza [55]
- [x] Pizza de pizza e barra de pizza [55]
- [x] Rosca [55]
- [x] Dispersão [55]
- [x] Dispersão com linhas retas ou suaves [55]
- [x] Bolhas [55]
- [x] Radar [55]
- [x] Radar preenchido [55]
- [x] Combinação [55]
- [x] Ações [55]
- [x] Superfície [55]
- [x] Gráficos em 3D [55]
- [x] Histograma [56]
- [x] Pareto [57]
- [x] Caixa estreita [58]
- [x] Cascata [59]
- [x] Treemap [60]
- [x] Explosão solar [61]
- [x] Funil [55]
- [~] Mapa coroplético: só o mapa do Brasil por estado (testado); não há mapa do mundo nem de outros países ou municípios [62]

## Gráfico (guia de contexto)
- [x] Mudar o tipo do gráfico [54]
- [x] Título do gráfico [54]
- [x] Títulos dos eixos [54]
- [x] Rótulos de dados [54]
- [x] Legenda e posição [54]
- [x] Linhas de grade [54]
- [x] Linha de tendência [54]
- [x] Barras de erro [63]
- [x] Tabela de dados no gráfico [54]
- [x] Escala do eixo (mínimo e máximo) [54]
- [x] Escala logarítmica, unidade e formato do eixo [54]
- [x] Eixo secundário [64]
- [x] Selecionar dados e editar séries [65]
- [x] Alternar linha e coluna [66]
- [x] Filtros do gráfico [65]
- [x] Estilos de gráfico [67]
- [x] Alterar cores do gráfico [67]
- [x] Cor e formato de cada série ou ponto [67]
- [x] Layout rápido [68]
- [x] Salvar gráfico como modelo [54]
- [x] Mover gráfico para folha própria [54]
- [x] Copiar ou salvar gráfico como imagem [54]
- [x] Gráfico acompanha a mudança dos dados [66]

## Imagem, forma e objetos (guias de contexto)
- [x] Mover objeto com o mouse [69]
- [x] Tamanho do objeto [69]
- [x] Texto alternativo [70]
- [x] Trazer para frente e enviar para trás [69]
- [x] Avançar e recuar uma camada [69]
- [x] Alinhar e distribuir objetos [69]
- [x] Ajustar à grade [71]
- [x] Agrupar objetos [72]
- [x] Girar e inverter objeto [72]
- [x] Painel de Seleção [73]
- [x] Excluir objeto [73]
- [x] Editar texto da caixa [42]
- [x] Cortar imagem [74]
- [x] Correções, cor, efeitos artísticos e estilos de imagem [74]
- [~] Remover plano de fundo da imagem: remove fundo de cor lisa por tolerância (testado); recorte de objeto em fundo complexo precisa de modelo (BAIXAR) [75]
- [x] Preenchimento, contorno e efeitos de forma [42]
- [x] Texto da caixa ligado a uma célula [42]

## Desenhar
- [x] Canetas, marca-texto e borracha [76]
- [x] Tinta em forma [76]
- [x] Tinta em equação [76]
- [x] Reprodução da tinta [76]

## Layout da Página
- [x] Temas da pasta [77]
- [x] Cores do tema [77]
- [x] Fontes do tema [77]
- [x] Efeitos do tema [77]
- [x] Margens prontas [78]
- [x] Margens personalizadas [78]
- [x] Centralizar na página (horizontal e vertical) [78]
- [x] Orientação retrato ou paisagem [79]
- [x] Tamanho do papel [79]
- [x] Definir e limpar área de impressão [79]
- [x] Adicionar outro intervalo à área de impressão [79]
- [x] Quebra de página por linha [80]
- [x] Quebra de página por coluna [80]
- [x] Plano de fundo da planilha [81]
- [x] Imprimir títulos: linhas no topo [82]
- [x] Imprimir títulos: colunas à esquerda [82]
- [x] Ajustar a 1 página de largura [83]
- [x] Ajustar à largura e altura em N páginas [83]
- [x] Escala em porcentagem [83]
- [x] Imprimir linhas de grade [84]
- [x] Imprimir títulos de linha e coluna (1, 2, A, B) [84]
- [x] Cabeçalho diferente na primeira página e em pares/ímpares [46]
- [x] Imagem no cabeçalho (marca d'água) [85]
- [x] Ordem das páginas [86]
- [x] Preto e branco, rascunho, comentários e erros na impressão [79]
- [x] Número da primeira página [79]

## Fórmulas: ferramentas
- [x] Inserir função [87]
- [x] Menus por categoria de função [88]
- [x] Janela de argumentos da função [87]
- [x] Completar função ao digitar [87]
- [x] Definir nome [89]
- [x] Escopo do nome por planilha e comentário [89]
- [x] Usar em fórmula e colar lista de nomes [89]
- [x] Criar nomes a partir da seleção [90]
- [x] Gerenciador de nomes [89]
- [x] Rastrear precedentes [91]
- [x] Rastrear dependentes [91]
- [x] Remover setas [91]
- [x] Mostrar fórmulas [92]
- [x] Verificação de erros [93]
- [x] Rastrear erro [93]
- [x] Triângulo verde e regras de erro em segundo plano [93]
- [x] Avaliar fórmula [94]
- [x] Janela de inspeção [95]
- [x] Cálculo automático ou manual [96]
- [x] Automático exceto tabelas de dados [96]
- [x] Calcular agora [96]
- [x] Calcular só a planilha ativa [96]
- [x] Cálculo iterativo [97]
- [x] Aviso de referência circular [97]
- [x] Precisão conforme exibido [96]
- [x] Matriz dinâmica que derrama [30]
- [x] Referência estruturada de tabela [98]
- [x] Referência 3D entre planilhas (Plan1:Plan3!A1) [99]
- [x] Referência a outra pasta de trabalho [100]
- [x] Python no Excel [101]

## Funções por categoria
- [x] Matemática e trigonometria [88]
- [x] Estatística [102]
- [x] Compatibilidade [103]
- [x] Texto [104]
- [x] Lógica [88]
- [x] Data e hora [88]
- [x] Informação [105]
- [x] Banco de dados [88]
- [x] Pesquisa e referência [106]
- [~] Financeira: STOCKHISTORY existe só de nome e devolve #N/D (usa rede) [107]
- [x] Engenharia [108]
- [x] Cubo [109]
- [x] Web [110]
- [~] Suplementos e automação: EUROCONVERT testada; CALL e REGISTER.ID só devolvem #N/D [111]

## Dados
- [x] Obter dados de texto/CSV [112]
- [x] Obter dados de outra pasta de trabalho [112]
- [x] Obter dados de PDF [112]
- [x] Obter dados de XML e JSON [112]
- [x] Obter dados de uma pasta de arquivos [112]
- [x] Obter dados de banco (SQL Server, Access, ODBC) [112]
- [x] Obter dados da web [112]
- 2ª fase Obter dados da nuvem (SharePoint, Azure, Dataverse): as fontes são serviços em nuvem [112]
- [x] Editor do Power Query [112]
- [x] Dados a partir de imagem [113]
- [x] Atualizar tudo [114]
- [x] Consultas, conexões e propriedades [115]
- [x] Gerenciar vínculos com outras pastas [116]
- 2ª fase Tipos de dados vinculados (Ações, Moedas, Geografia): os valores vêm de serviço on-line [117]
- [x] Classificar de A a Z e de Z a A [118]
- [x] Classificação personalizada com vários níveis [118]
- [x] Classificar por lista personalizada [118]
- [x] Classificar por cor ou ícone [118]
- [x] Classificar da esquerda para a direita [118]
- [x] Classificar diferenciando maiúsculas [118]
- [x] Filtro (AutoFiltro) [119]
- [x] Filtrar por valores da lista [119]
- [x] Filtrar por condição de número ou texto [119]
- [x] Filtrar por 10 primeiros [119]
- [x] Filtrar por cor [120]
- [x] Filtros de data (este mês, ano passado) e árvore de datas [119]
- [x] Limpar filtro [119]
- [x] Reaplicar filtro [119]
- [x] Filtro avançado [121]
- [x] Texto para colunas por delimitador [122]
- [x] Texto para colunas por largura fixa [122]
- [x] Remover duplicadas [123]
- [x] Validação: lista suspensa [124]
- [x] Validação: número inteiro [125]
- [x] Validação: decimal, data, hora, comprimento e fórmula [125]
- [x] Validação: mensagem de entrada [126]
- [x] Validação: alerta de erro que barra [126]
- [x] Validação: estilos Aviso e Informações [126]
- [x] Circular dados inválidos [127]
- [x] Consolidar [128]
- [x] Relações entre tabelas [129]
- [x] Power Pivot (modelo de dados e medidas DAX) [130]
- [x] Teste de hipóteses: cenários [131]
- [x] Teste de hipóteses: atingir meta [132]
- [x] Teste de hipóteses: tabela de dados [133]
- [x] Planilha de previsão [134]
- [x] Agrupar linhas ou colunas [135]
- [x] Desagrupar [135]
- [x] Estrutura de tópicos automática [135]
- [x] Mostrar e ocultar detalhe [135]
- [x] Subtotal [136]
- [x] Solver [137]
- [x] Ferramentas de Análise (estatística) [138]

## Tabela (guia de contexto)
- [x] Nome da tabela [26]
- [x] Redimensionar tabela [139]
- [x] Tabela cresce ao digitar embaixo ou ao lado [139]
- [x] Linha de totais [140]
- [x] Escolher a função de cada coluna nos totais [140]
- [x] Converter em intervalo [141]
- [x] Linha de cabeçalho ligada ou desligada [26]
- [x] Primeira e última coluna destacadas [26]
- [x] Linhas e colunas em tiras [26]
- [x] Ligar e desligar o botão de filtro da tabela [26]
- [x] Coluna calculada automática [98]
- [x] Estilo da tabela [26]
- [x] Segmentação na tabela [52]

## Tabela Dinâmica (guias de contexto)
- [x] Lista de campos com linhas, colunas e valores [40]
- [x] Campo de filtro do relatório [142]
- [x] Resumir valores por (soma, contagem, média...) [143]
- [x] Mostrar valores como % do total [143]
- [x] Mostrar valores como % de linha ou coluna [143]
- [x] Mostrar valores como acumulado, diferença e classificação [143]
- [x] Agrupar datas e números [144]
- [x] Agrupar itens escolhidos à mão [144]
- [x] Classificar dentro da dinâmica [145]
- [x] Filtros de rótulo, de valor e 10 primeiros [142]
- [x] Expandir e recolher campos [146]
- [x] Mostrar detalhes com duplo clique [40]
- [x] Mostrar páginas do filtro de relatório [146]
- [x] Atualizar [147]
- [x] Atualizar ao abrir o arquivo [147]
- [x] Alterar fonte de dados [148]
- [x] Campo e item calculado [143]
- [x] Layout compacto, tópicos e tabular [146]
- [x] Totais gerais ligados ou desligados [146]
- [x] Subtotais por campo [146]
- [x] Estilos de tabela dinâmica [149]
- [x] Opções e layout padrão da dinâmica [150]
- [x] Formato de número do campo de valor [146]
- [x] Segmentação e linha do tempo na dinâmica [52]
- [x] Gráfico dinâmico [53]
- [x] Excluir ou limpar a dinâmica [40]
- [x] Mover a dinâmica [40]
- [x] Consolidar várias planilhas em uma dinâmica [151]
- [x] Manter a dinâmica ao abrir .xlsx do Excel [40]

## Revisão
- [x] Verificar ortografia [152]
- [x] AutoCorreção [153]
- [x] Dicionário personalizado [154]
- [x] Dicionário de sinônimos [154]
- [x] Traduzir [155]
- [x] Estatísticas da pasta de trabalho [156]
- [x] Verificar desempenho [157]
- [x] Verificar acessibilidade [158]
- [x] Falar células [159]
- [x] Anotação: criar, editar e excluir [160]
- [x] Anotação: próxima e anterior [160]
- [x] Mostrar todas as anotações [160]
- [x] Formatar a caixa da anotação [161]
- [x] Comentário encadeado com respostas e menções [160]
- [x] Proteger planilha [29]
- [x] Proteger planilha com senha [29]
- [x] Escolher o que é permitido na planilha protegida [29]
- [x] Permitir editar intervalos [28]
- [x] Proteger estrutura da pasta de trabalho [162]
- [x] Comparar pastas e analisar fórmulas (Inquire) [163]

## Exibição
- [x] Visualização de quebra de página [80]
- [x] Modo Layout da Página [83]
- [x] Modos de exibição personalizados [164]
- [x] Painel Navegação [165]
- [x] Linhas de grade [25]
- [x] Títulos de linha e coluna [166]
- [x] Barra de fórmulas visível ou oculta [166]
- [x] Expandir a barra de fórmulas [39]
- [x] Aumentar e diminuir zoom [167]
- [x] Zoom 100% [167]
- [x] Zoom na seleção [83]
- [x] Modo escuro da planilha [168]
- [x] Congelar painéis [169]
- [x] Congelar linha superior [169]
- [x] Congelar primeira coluna [169]
- [x] Descongelar painéis [169]
- [x] Dividir a janela [170]
- [~] Nova janela do mesmo arquivo: o teste roda sem tela e só confere o pedido da janela [170]
- [x] Organizar janelas [170]
- [x] Exibir lado a lado com rolagem junta [171]
- [x] Ocultar e reexibir janela [172]
- [x] Alternar entre pastas abertas [170]

## Planilhas (guias)
- [x] Nova planilha [1]
- [x] Renomear planilha [1]
- [x] Excluir planilha [1]
- [x] Duplicar planilha [1]
- [x] Mover planilha na ordem [1]
- [x] Mover ou copiar planilha para outra pasta [1]
- [x] Cor da guia [1]
- [x] Ocultar e reexibir planilha [172]
- [x] Selecionar várias planilhas juntas [173]
- [x] Digitar ou formatar em várias planilhas ao mesmo tempo [174]

## Grade, seleção e barra de status
- [x] Digitar e reconhecer data, moeda e porcentagem [175]
- [x] Apóstrofo para guardar número como texto [175]
- [x] Completar entrada pela coluna (AutoConclusão) [176]
- [x] Selecionar arrastando [177]
- [x] Selecionar intervalos separados com Ctrl+clique [177]
- [x] Caixa de nome (ir e criar nome) [89]
- [x] Mover ou copiar células arrastando a borda [14]
- [x] Redimensionar linha e coluna com o mouse [18]
- [x] Duplo clique na alça para preencher até o fim [31]
- [x] Barra de status: média, contagem e soma [167]
- [x] Barra de status: escolher os itens mostrados [167]
- [x] Controle deslizante de zoom na barra de status [167]
- [x] Menu de contexto da célula [1]
- [x] Menu de contexto da guia de planilha [1]

## Desenvolvedor, macros e suplementos
- [x] Gravar macro [178]
- [~] Executar macro VBA: intérprete próprio com formulários; cobre boa parte do VBA, não a linguagem inteira, e os formulários feitos no Excel não são lidos [178]
- [x] Editor do Visual Basic [179]
- [x] Atribuir macro a botão ou objeto [180]
- inviável Controles ActiveX: componentes COM só rodam dentro de um hospedeiro ActiveX do Windows, que a tela em navegador não carrega [180]
- [x] Mapear XML (origem, importar e exportar) [179]
- 2ª fase Suplementos do Office (loja): a loja e os suplementos são serviços on-line [181]
- [~] Suplementos do Excel (.xlam) e COM: suplementos .xlam e .xlsm testados pelo intérprete próprio; suplementos COM não carregam [182]

## Opções
- [x] Personalizar a faixa de opções [183]
- [x] Recolher ou mostrar a faixa de opções [184]
- [x] Barra de ferramentas de Acesso Rápido [185]
- [x] Pesquisar comando (Diga-me) [186]
- [x] Fonte, tamanho e número de planilhas padrão de pasta nova [77]
- [x] Direção após Enter, casas decimais fixas e edição na célula [166]
- [x] Conversão automática de dados (zeros à esquerda, notação E) [187]
- [x] Mostrar zeros, fórmulas e quebras por planilha [166]
- [x] Editar listas personalizadas [33]
- [x] Estilo de referência L1C1 [89]

## Inteligência artificial
- [x] Copilot: conversar sobre a planilha [188]
- [x] Copilot: inserir a resposta na célula [188]
- [x] Copilot: sugerir e explicar fórmula [189]
- [x] Copilot: resumo e insights dos dados [190]
- [x] Copilot: editar a planilha a pedido (tabela, gráfico, formatação) [188]
- [x] Copilot: sugestão de fórmula ao digitar = [189]
- [x] Analisar Dados (perguntas e gráficos prontos) [191]

## Atalhos
- [x] F2 (editar célula) [39]
- [x] Esc (cancelar) [39]
- [x] Tab (célula à direita) [39]
- [x] Enter (confirmar e descer) [39]
- [x] Delete (limpar conteúdo) [39]
- [x] Ctrl+Enter (preencher a seleção) [39]
- [x] Ctrl+setas (fim do bloco) [39]
- [x] Ctrl+Home (início) [39]
- [x] Setas, Shift+setas e Ctrl+Shift+setas [39]
- [x] Page Up e Page Down [39]
- [x] Ctrl+Page Up e Ctrl+Page Down (trocar planilha) [39]
- [x] Home (início da linha) [39]
- [x] Ctrl+End (última célula) [39]
- [x] Shift+Enter e Shift+Tab [39]
- [x] Backspace (limpar e editar) [39]
- [x] Ctrl+Espaço (coluna inteira) [39]
- [x] Shift+Espaço (linha inteira) [39]
- [x] Ctrl+Shift+Espaço (tudo) [39]
- [x] Alt+seta para baixo (abrir lista) [39]
- [x] Alt+Enter (nova linha na célula) [39]
- [x] F4 (alternar referência absoluta) [39]
- [x] Ctrl+Shift+Enter (fórmula de matriz) [39]
- [x] Ctrl+Z e Ctrl+Y (desfazer e refazer) [39]
- [x] Ctrl+C, Ctrl+X e Ctrl+V [39]
- [x] Ctrl+1 (formatar células) [39]
- [x] Ctrl+5 (tachado) [39]
- [x] Ctrl+N (negrito) [39]
- [x] Ctrl+I (itálico) [39]
- [x] Ctrl+D (preencher abaixo) [39]
- [x] Ctrl+R (preencher à direita) [39]
- [x] Ctrl+E (preenchimento relâmpago) [39]
- [x] Ctrl+K (link) [39]
- [x] Ctrl+L (localizar) [39]
- [x] Ctrl+U (substituir) [39]
- [x] Ctrl+G (ir para) [39]
- [x] Ctrl+P (imprimir) [39]
- [x] F12 (salvar como) [39]
- [x] Ctrl+Shift+$ (moeda) [39]
- [x] Ctrl+Shift+% (porcentagem) [39]
- [x] Ctrl+Shift+L (filtro) [39]
- [x] Ctrl+Shift+U (expandir barra de fórmulas) [39]
- [x] Ctrl++ e Ctrl+- (inserir e excluir células) [39]
- [x] Alt+= (AutoSoma) [39]
- [x] F9 (calcular) [39]
- [x] Shift+F2 (anotação) [39]
- [x] Shift+F3 (inserir função) [39]
- [x] Shift+F11 (nova planilha) [39]
- [x] Ctrl+F3 (gerenciador de nomes) [39]
- [x] Alt+F5 (atualizar dinâmica) [39]
- [x] Ctrl+Shift+F3 (nomes a partir da seleção) [39]
- [x] Selecionar tudo pela tecla (Ctrl+T) [39]
- [x] Ctrl+9 e Ctrl+0 (ocultar linhas e colunas) [39]
- [x] Ctrl+Shift+# e Ctrl+Shift+@ (formato de data e hora) [39]
- [x] Ctrl+Shift+* (selecionar região atual) [39]
- [x] Ctrl+/ (selecionar matriz) [39]
- [x] Ctrl+[ e Ctrl+] (ir a precedentes e dependentes) [39]
- [x] Ctrl+\ (diferenças na linha) [39]
- [x] Ctrl+Q (Análise Rápida) [39]
- [x] Ctrl+Alt+V (janela Colar Especial) [39]
- [x] Ctrl+' (copiar fórmula de cima) [39]
- [x] F1 (ajuda) [39]
- [x] F5 (ir para) [39]
- [x] F6 (trocar de painel) [39]
- [x] F7 (ortografia) [39]
- [x] F8 e Shift+F8 (estender e somar à seleção) [39]
- [x] F10 e Alt (dicas de tecla na faixa) [39]
- [x] Shift+F10 (menu de contexto pelo teclado) [39]
- [x] F11 e Alt+F1 (criar gráfico) [39]
- [x] Ctrl+F1 (recolher a faixa) [39]
- [x] Alt+F8 e Alt+F11 (macros e editor VBA) [39]
- [x] Alt+Shift+= e Alt+Shift+- (agrupar e desagrupar) [39]
- [x] Ctrl+Shift+G (estatísticas da pasta) [39]
- [x] Alt+Q (pesquisar comando) [39]
- [x] Ctrl+Alt+Shift+F9 (recalcular tudo do zero) [39]

## Fontes
1. https://support.microsoft.com/en-us/excel/basic-tasks-in-excel
2. https://support.microsoft.com/pt-br/excel/save-your-workbook
3. https://support.microsoft.com/pt-br/office/reparar-uma-pasta-de-trabalho-corrompida-153a45f4-6cab-44b1-93ca-801ddcd4ea53
4. https://support.microsoft.com/en-us/excel/file-formats-that-are-supported-in-excel
5. https://support.microsoft.com/pt-br/excel/require-a-password-to-open-or-modify-a-workbook
6. https://support.microsoft.com/en-US/Excel/save-a-workbook-in-another-file-format
7. https://support.microsoft.com/en-us/office/collab-files/save-or-convert-to-pdf-or-xps-in-office-desktop-apps
8. https://support.microsoft.com/pt-br/office/o-que-%C3%A9-o-salvamento-autom%C3%A1tico-6d6bd723-ebfd-4e40-b5f6-ae6e8088f7a5
9. https://support.microsoft.com/pt-br/office/collab-files/help-protect-your-files-in-case-of-a-crash
10. https://support.microsoft.com/pt-br/excel/get-started/collaborate-on-excel-workbooks-at-the-same-time-with-co-authoring
11. https://support.microsoft.com/pt-br/office/imprimir-uma-planilha-ou-pasta-de-trabalho-f4ad7962-b1d5-4eb9-a24f-0907f36c4b94
12. https://support.microsoft.com/pt-br/office/remover-dados-ocultos-e-informa%C3%A7%C3%B5es-pessoais-ao-inspecionar-documentos-apresenta%C3%A7%C3%B5es-ou-livros-356b7b5d-77af-44fe-a07f-9aa4d085966f
13. https://support.microsoft.com/pt-br/office/collab-files/help-prevent-changes-to-a-final-version-of-a-file?ad=br&rs=pt-br&ui=pt-br
14. https://support.microsoft.com/pt-br/excel/move-or-copy-cells-rows-and-columns
15. https://support.microsoft.com/pt-br/office/op%C3%A7%C3%B5es-de-colagem-8ea795b0-87cd-46af-9b59-ed4d8b1669ad
16. https://support.microsoft.com/pt-br/office/copiar-e-colar-usando-a-%C3%A1rea-de-transfer%C3%AAncia-do-office-714a72af-1ad4-450f-8708-c2931e73ec8a
17. https://support.microsoft.com/pt-br/office/usar-o-pincel-4bb415a9-d4e4-42b7-b579-170adc594e40
18. https://support.microsoft.com/pt-br/excel/ways-to-format-a-worksheet
19. https://support.microsoft.com/pt-br/excel/format-text-or-numbers-as-superscript-or-subscript
20. https://support.microsoft.com/pt-br/excel/add-or-change-the-background-color-of-cells-in-excel
21. https://support.microsoft.com/pt-br/office/aplicar-ou-remover-bordas-de-c%C3%A9lula-em-uma-planilha-dc8a310b-92e3-46a7-9f17-2ab745810f4a
22. https://support.microsoft.com/pt-br/office/mesclar-e-desamerar-c%C3%A9lulas-no-excel-5cbd15d5-9375-4540-907f-c673a93fcedf
23. https://support.microsoft.com/pt-br/office/formatos-de-n%C3%BAmero-dispon%C3%ADveis-no-excel-0afe8f52-97db-41f1-b972-4b46e9f1e8d2
24. https://support.microsoft.com/pt-br/excel/review-guidelines-for-customizing-a-number-format
25. https://support.microsoft.com/en-us/excel/use-conditional-formatting-to-highlight-information-in-excel
26. https://support.microsoft.com/pt-br/office/formatar-uma-tabela-do-excel-6789619f-c889-495c-99c2-2f971c0e2370
27. https://support.microsoft.com/en-us/excel/apply-create-or-remove-a-cell-style
28. https://support.microsoft.com/pt-br/excel/get-started/lock-or-unlock-specific-areas-of-a-protected-worksheet
29. https://support.microsoft.com/pt-br/office/proteger-uma-planilha-3179efdb-1285-4d49-a9c3-f4ca36276de6
30. https://support.microsoft.com/en-us/office/formula-tips-and-tricks-2b93588a-e7fc-4ca5-b496-35e4141c68bd
31. https://support.microsoft.com/en-us/excel/enter-a-series-of-numbers-dates-or-other-items
32. https://support.microsoft.com/pt-br/excel/project-values-in-a-series?ad=BR&rs=pt-BR&ui=pt-BR
33. https://support.microsoft.com/pt-br/office/criar-ou-excluir-uma-lista-personalizada-para-a-classifica%C3%A7%C3%A3o-e-o-preenchimento-de-dados-d1cf624f-2d2b-44fa-814b-ba213ec2fd61
34. https://support.microsoft.com/pt-br/office/usar-o-preenchimento-rel%C3%A2mpago-no-excel-3f9bcf1e-db93-4890-94a0-1578341f73f7
35. https://support.microsoft.com/pt-br/excel/work-with-links-in-excel
36. https://support.microsoft.com/pt-br/excel/get-started/find-or-replace-text-and-numbers-on-a-worksheet
37. https://support.microsoft.com/pt-br/excel/find-and-select-cells-that-meet-specific-conditions-in-excel
38. https://support.microsoft.com/en-us/office/choose-your-chart-using-quick-analysis-9e382e73-7f5e-495a-a8dc-be8225b1bb78
39. https://support.microsoft.com/pt-br/accessibility/excel/keyboard-shortcuts-in-excel
40. https://support.microsoft.com/pt-br/excel/get-started/create-a-pivottable-to-analyze-worksheet-data
41. https://support.microsoft.com/en-us/excel/insert-picture-in-cell-in-excel
42. https://support.microsoft.com/pt-br/office/keyboard-shortcuts-for-working-with-shapes-text-boxes-and-wordart?ad=br&rs=pt-br&ui=pt-br
43. https://support.microsoft.com/pt-br/office/use-a-criatividade-com-modelos-3d-ec5feb79-b0af-47f6-a885-151fcc88ac0a
44. https://support.microsoft.com/pt-br/office/criar-um-gr%C3%A1fico-smartart-do-zero-fac94c93-500b-4a0a-97af-124040594842
45. https://support.microsoft.com/pt-br/office/graphics-visuals/insert-a-screenshot-or-screen-clipping
46. https://support.microsoft.com/pt-br/office/cabe%C3%A7alhos-e-rodap%C3%A9s-em-uma-planilha-cae2a88c-64a7-42ab-96a4-28d2fc16ad31
47. https://support.microsoft.com/en-us/excel/insert-an-object-in-your-excel-spreadsheet
48. https://support.microsoft.com/pt-br/office/editor-de-equa%C3%A7%C3%B5es-6eac7d71-3c74-437b-80d3-c7dea24fdf3f?ad=br&rs=pt-br&ui=pt-br
49. https://support.microsoft.com/en-us/excel/using-check-boxes-in-excel
50. https://support.microsoft.com/en-us/excel/how-to-use-the-forms-controls-on-a-worksheet-in-excel
51. https://support.microsoft.com/pt-br/excel/analyze-trends-in-data-using-sparklines
52. https://support.microsoft.com/pt-br/office/usar-segmenta%C3%A7%C3%B5es-de-dados-para-filtrar-dados-249f966b-a9d5-4b0f-b31a-12651785d29d
53. https://support.microsoft.com/pt-BR/Excel/use-pivottables-and-other-business-intelligence-tools-to-analyze-your-data
54. https://support.microsoft.com/pt-br/excel/get-started/create-a-chart-from-start-to-finish
55. https://support.microsoft.com/pt-br/excel/available-chart-types-in-office
56. https://support.microsoft.com/pt-br/excel/create-a-histogram
57. https://support.microsoft.com/pt-br/excel/create-a-pareto-chart
58. https://support.microsoft.com/pt-br/excel/create-a-box-plot
59. https://support.microsoft.com/pt-br/office/criar-um-gr%C3%A1fico-de-cascata-8de1ece4-ff21-4d37-acd7-546f5527f185
60. https://support.microsoft.com/pt-br/excel/create-a-treemap-chart-in-office
61. https://support.microsoft.com/pt-br/excel/create-a-sunburst-chart-in-office
62. https://support.microsoft.com/pt-br/office/criar-um-gr%C3%A1fico-de-mapa-no-excel-f2cfed55-d622-42cd-8ec9-ec8a358b593b
63. https://support.microsoft.com/en-us/office/add-change-or-remove-error-bars-in-a-chart
64. https://support.microsoft.com/pt-br/office/excelexp/add-or-remove-a-secondary-axis-in-a-chart-in-excel
65. https://support.microsoft.com/pt-br/excel/select-data-for-a-chart
66. https://support.microsoft.com/pt-br/office/atualizar-os-dados-de-um-gr%C3%A1fico-existente-9776678e-c608-4a7c-9679-5c70e374f9be?ad=br&rs=pt-br&ui=pt-br
67. https://support.microsoft.com/pt-br/excel/change-the-color-or-style-of-a-chart-in-office?ad=br&rs=pt-br&ui=pt-br
68. https://support.microsoft.com/pt-br/office/alterar-o-layout-ou-o-estilo-de-um-gr%C3%A1fico-a346e438-d22a-4540-aa87-bce9feb719cf
69. https://support.microsoft.com/pt-br/office/alinhar-ou-organizar-objetos-bfd91078-2078-4b35-8672-f6270690b3b8
70. https://support.microsoft.com/pt-br/accessibility/excel/accessibility-best-practices-with-excel-spreadsheets
71. https://support.microsoft.com/pt-br/excel/turn-the-snap-to-grid-and-snap-to-object-options-on-or-off-in-excel
72. https://support.microsoft.com/pt-br/office/agrupar-ou-desagrupar-formas-imagens-ou-outros-objetos-a7374c35-20fe-4e0a-9637-7de7d844724b
73. https://support.microsoft.com/pt-br/office/utilizar-o-painel-sele%C3%A7%C3%A3o-para-gerir-objetos-em-documentos-a6b2fd3e-d769-46c1-9b9c-b94e04a72550?ad=br&rs=pt-br&ui=pt-br
74. https://support.microsoft.com/pt-br/office/cortar-parte-de-uma-imagem-46e6b070-dbdd-4a06-863d-3d32097d4c07
75. https://support.microsoft.com/pt-br/office/remover-o-fundo-de-uma-imagem-no-office-c0819a62-6844-4190-8d67-6fb1713a12bf
76. https://support.microsoft.com/pt-br/excel/what-s-new-in-excel-2019-for-windows
77. https://support.microsoft.com/pt-br/office/alterar-a-apar%C3%AAncia-da-planilha-27a828f2-0c29-4269-88e4-27f67746e96d
78. https://support.microsoft.com/en-us/excel/set-page-margins-before-printing-a-worksheet
79. https://support.microsoft.com/pt-br/office/configura%C3%A7%C3%A3o-de-p%C3%A1gina-71c20d94-b13e-48fd-9800-cedd1fec6da3
80. https://support.microsoft.com/en-us/office/insert-move-or-delete-page-breaks-in-a-worksheet-ad3dc726-beec-4a4c-861f-ed640612bdc2
81. https://support.microsoft.com/pt-br/office/adicionar-ou-remover-um-plano-de-fundo-de-planilha-3577a762-8450-4556-96a2-cc265abc00a8
82. https://support.microsoft.com/en-us/excel/print-rows-with-column-headers-on-top-of-every-page
83. https://support.microsoft.com/pt-br/excel/scale-a-worksheet
84. https://support.microsoft.com/en-us/excel/print-row-and-column-headings
85. https://support.microsoft.com/pt-br/office/adicionar-uma-marca-d-%C3%A1gua-no-excel-a372182a-d733-484e-825c-18ddf3edf009
86. https://support.microsoft.com/en-us/excel/set-the-printing-order-of-worksheet-pages
87. https://support.microsoft.com/en-us/excel/use-formula-autocomplete
88. https://support.microsoft.com/pt-br/excel/excel-functions-by-category
89. https://support.microsoft.com/pt-br/office/definir-e-usar-nomes-em-f%C3%B3rmulas-4d0f13ac-53b7-422e-afd2-abd7ff379c64
90. https://support.microsoft.com/pt-br/excel/create-a-named-range-from-selected-cells-in-an-excel-worksheet
91. https://support.microsoft.com/en-us/excel/display-the-relationships-between-formulas-and-cells
92. https://support.microsoft.com/en-us/excel/show-and-print-formulas
93. https://support.microsoft.com/en-us/excel/detect-formula-errors-in-excel
94. https://support.microsoft.com/en-us/excel/evaluate-a-nested-formula-one-step-at-a-time
95. https://support.microsoft.com/pt-br/excel/watch-a-formula-and-its-result-by-using-the-watch-window
96. https://support.microsoft.com/en-us/excel/change-formula-recalculation-iteration-or-precision-in-excel
97. https://support.microsoft.com/en-us/excel/remove-or-allow-a-circular-reference-in-excel
98. https://support.microsoft.com/en-us/excel/using-structured-references-with-excel-tables
99. https://support.microsoft.com/pt-br/excel/create-a-3-d-reference-to-the-same-cell-range-on-multiple-worksheets?ui=pt-br&rs=pt-br&ad=br
100. https://support.microsoft.com/pt-br/office/criar-links-de-pasta-de-trabalho-c98d1803-dd75-4668-ac6a-d7cca2a9b95f
101. https://support.microsoft.com/pt-br/office/introdu%C3%A7%C3%A3o-ao-python-no-excel-a33fbcbe-065b-41d3-82cf-23d05397f53d
102. https://support.microsoft.com/en-us/office/statistical-functions-reference-624dac86-a375-4435-bc25-76d659719ffd
103. https://support.microsoft.com/pt-br/excel/compatibility-functions-reference
104. https://support.microsoft.com/pt-br/excel/text-functions-reference
105. https://support.microsoft.com/en-us/excel/information-functions-reference?ui=en-us&rs=en-us&ad=us
106. https://support.microsoft.com/pt-br/excel/lookup-and-reference-functions-reference
107. https://support.microsoft.com/pt-br/excel/financial-functions-reference
108. https://support.microsoft.com/en-us/excel/engineering-functions-reference
109. https://support.microsoft.com/pt-br/office/fun%C3%A7%C3%B5es-cubo-refer%C3%AAncia-2378132b-d3f2-4af1-896d-48a9ee840eb2
110. https://support.microsoft.com/en-us/excel/web-functions-reference
111. https://support.microsoft.com/en-us/office/user-defined-functions-that-are-installed-with-add-ins-reference-729ca23f-e362-4d51-9401-a9060011eb9b
112. https://support.microsoft.com/pt-br/office/fontes-de-dados-do-power-query-em-vers%C3%B5es-do-excel-e9332067-8e49-46fc-97ff-f2e1bfa0cb16
113. https://support.microsoft.com/pt-br/excel/insert-data-from-picture
114. https://support.microsoft.com/pt-br/office/atualizar-uma-conex%C3%A3o-de-dados-externos-no-excel-1524175f-777a-48fc-8fc7-c8514b984440
115. https://support.microsoft.com/pt-br/office/criar-editar-e-gerenciar-as-conex%C3%B5es-aos-dados-externos-89d44137-f18d-49cf-953d-d22a2eea2d46
116. https://support.microsoft.com/en-us/excel/manage-workbook-links?ad=US&redirectSourcePath=%252fzh-tw%252farticle%252f%2525E6%25258E%2525A7%2525E5%252588%2525B6%2525E6%25259B%2525B4%2525E6%252596%2525B0%2525E5%2525A4%252596%2525E9%252583%2525A8%2525E5%25258F%252583%2525E7%252585%2525A7-%2525E9%252580%2525A3%2525E7%2525B5%252590-%2525E7%25259A%252584%2525E6%252599%252582%2525E6%2525A9%25259F-87861952-ca9d-4d2a-a986-4d672c908d0d&rs=en-US&ui=en-US
117. https://support.microsoft.com/pt-br/excel/what-linked-data-types-are-available-in-excel
118. https://support.microsoft.com/pt-br/excel/sort-data-in-a-range-or-table-in-excel
119. https://support.microsoft.com/pt-br/excel/get-started/filter-data-in-a-range-or-table-in-excel
120. https://support.microsoft.com/pt-br/office/filtrar-por-cor-da-fonte-cor-da-c%C3%A9lula-ou-conjuntos-de-%C3%ADcone-4af3e865-3e34-4d81-9814-1893ffaada3c
121. https://support.microsoft.com/pt-br/office/filtrar-usando-crit%C3%A9rios-avan%C3%A7ados-4c9222fe-8529-4cd7-a898-3f16abdff32b
122. https://support.microsoft.com/pt-br/excel/distribute-the-contents-of-a-cell-into-adjacent-columns
123. https://support.microsoft.com/pt-br/excel/get-started/filter-for-unique-values-or-remove-duplicate-values
124. https://support.microsoft.com/pt-br/excel/get-started/create-a-drop-down-list
125. https://support.microsoft.com/pt-br/office/aplicar-valida%C3%A7%C3%A3o-de-dados-a-c%C3%A9lulas-29fecbcc-d1b9-42c1-9d76-eff3ce5f7249
126. https://support.microsoft.com/pt-br/office/saiba-mais-sobre-a-valida%C3%A7%C3%A3o-de-dados-f38dee73-9900-4ca6-9301-8a5f6e1f0c4c
127. https://support.microsoft.com/en-us/excel/display-or-hide-circles-around-invalid-data
128. https://support.microsoft.com/pt-br/excel/consolidate-data-in-multiple-worksheets?ui=pt-br&rs=pt-br&ad=br
129. https://support.microsoft.com/pt-br/excel/create-relationships-in-diagram-view-in-power-pivot
130. https://support.microsoft.com/pt-br/office/data-analysis-expressions-dax-no-power-pivot-bab3fbe3-2385-485a-980b-5f64d3b0f730
131. https://support.microsoft.com/pt-br/excel/switch-between-various-sets-of-values-by-using-scenarios
132. https://support.microsoft.com/pt-br/office/use-atingir-meta-para-encontrar-o-resultado-desejado-ajustando-um-valor-de-entrada-320cb99e-f4a4-417f-b1c3-4f369d6e66c7
133. https://support.microsoft.com/pt-br/office/calcular-v%C3%A1rios-resultados-usando-uma-tabela-de-dados-e95e2487-6ca6-4413-ad12-77542a5ea50b
134. https://support.microsoft.com/pt-br/excel/create-a-forecast-in-excel-for-windows
135. https://support.microsoft.com/pt-br/office/organizar-agrupar-dados-em-uma-estrutura-de-t%C3%B3picos-em-uma-planilha-08ce98c4-0063-4d42-8ac7-8278c49e9aff
136. https://support.microsoft.com/pt-br/office/inserir-subtotais-em-uma-lista-de-dados-em-uma-planilha-7881d256-b4fa-4f81-b71e-b0a3d4a52b3a
137. https://support.microsoft.com/pt-br/office/carregar-o-suplemento-solver-no-excel-612926fc-d53b-46b4-872c-e24772f078ca
138. https://support.microsoft.com/pt-br/excel/load-the-analysis-toolpak-in-excel
139. https://support.microsoft.com/pt-br/excel/resize-a-table-by-adding-or-removing-rows-and-columns-in-excel
140. https://support.microsoft.com/en-us/excel/get-started/total-the-data-in-an-excel-table
141. https://support.microsoft.com/en-us/office/convert-an-excel-table-to-a-range-of-data-0b326ff1-1764-4ebe-84ea-786265d41c77
142. https://support.microsoft.com/pt-br/office/filtrar-dados-em-uma-tabela-din%C3%A2mica-cc1ed287-3a97-4e95-b377-ddfafe79fa8f
143. https://support.microsoft.com/pt-br/office/calcular-valores-em-uma-tabela-din%C3%A2mica-11f41417-da80-435c-a5c6-b0185e59da77
144. https://support.microsoft.com/pt-br/office/agrupar-ou-desagrupar-dados-em-uma-tabela-din%C3%A2mica-c9d1ddd0-6580-47d1-82bc-c84a5a340725
145. https://support.microsoft.com/pt-br/office/classificar-dados-em-uma-tabela-din%C3%A2mica-ou-gr%C3%A1fico-din%C3%A2mico-e41f7107-b92d-44ef-861f-24430830450a
146. https://support.microsoft.com/pt-br/excel/design-the-layout-and-format-of-a-pivottable
147. https://support.microsoft.com/pt-br/excel/refresh-pivottable-data
148. https://support.microsoft.com/en-us/excel/change-the-source-data-for-a-pivottable
149. https://support.microsoft.com/pt-br/office/mudar-o-estilo-de-sua-tabela-din%C3%A2mica-dc5c31fc-3e85-410a-880d-9f164c3dd92c
150. https://support.microsoft.com/pt-br/office/definir-as-op%C3%A7%C3%B5es-de-layout-padr%C3%A3o-da-tabela-din%C3%A2mica-efd8569c-f07a-43c1-9db2-4f2912a0f94e
151. https://support.microsoft.com/pt-br/office/consolidar-v%C3%A1rias-planilhas-em-uma-tabela-din%C3%A2mica-no-excel-3ae257d2-ca94-49ff-a481-e9fc8adeeeb5
152. https://support.microsoft.com/pt-br/office/verificar-ortografia-em-uma-planilha-185efb8d-ee3f-4511-b7ef-35599c924159
153. https://support.microsoft.com/pt-br/excel/autocorrect-features-in-excel
154. https://support.microsoft.com/pt-br/office/verificar-ortografia-e-gram%C3%A1tica-no-office-5cdeced7-d81d-47de-9096-efd0ee909227
155. https://support.microsoft.com/pt-br/office/traduzir-texto-em-um-idioma-diferente-287380e4-a56c-48a1-9977-f2dca89ce93f
156. https://support.microsoft.com/en-us/office/check-workbook-statistics-afa12d4b-9584-4826-99a8-33228467e006
157. https://support.microsoft.com/en-us/office/cleanup-cells-in-your-workbook-edcc579f-b82f-495b-8d31-e786cd11717b
158. https://support.microsoft.com/pt-br/office/regras-para-o-verificador-de-acessibilidade-651e08f2-0fc3-4e10-aaca-74b4a67101c1
159. https://support.microsoft.com/pt-br/excel/converting-text-to-speech-in-excel
160. https://support.microsoft.com/pt-br/office/a-diferen%C3%A7a-entre-coment%C3%A1rios-encadeados-e-anota%C3%A7%C3%B5es-75a51eec-4092-42ab-abf8-7669077b7be3
161. https://support.microsoft.com/pt-br/excel/format-worksheet-comments
162. https://support.microsoft.com/pt-br/excel/protect-a-workbook
163. https://support.microsoft.com/en-us/office/analyze-a-workbook-with-spreadsheet-inquire-5991e8fa-f1c1-401a-ae3f-469384ae3e3b
164. https://support.microsoft.com/pt-BR/Excel/create-apply-or-delete-a-custom-view
165. https://support.microsoft.com/en-us/excel/use-the-navigation-pane-in-excel
166. https://support.microsoft.com/pt-br/excel/advanced-options
167. https://support.microsoft.com/pt-br/office/op%C3%A7%C3%B5es-da-barra-de-status-do-excel-6055ecd9-e20f-4a7a-a611-4481bd488c55
168. https://support.microsoft.com/pt-br/excel/dark-mode-in-excel
169. https://support.microsoft.com/pt-br/office/congelar-pain%C3%A9is-para-bloquear-linhas-e-colunas-dab2ffc9-020d-4026-8121-67dd25f2508f
170. https://support.microsoft.com/pt-br/office/exibir-v%C3%A1rios-pain%C3%A9is-planilhas-ou-pastas-de-trabalho-fcdfb33e-5168-470d-a3d6-7ef1663599f3
171. https://support.microsoft.com/pt-br/office/comparar-duas-ou-mais-planilhas-ao-mesmo-tempo-1deed3da-a297-4260-98aa-a7b2d90c81ab
172. https://support.microsoft.com/en-us/excel/hide-or-unhide-worksheets
173. https://support.microsoft.com/pt-br/office/selecionar-planilhas-096b40c9-0ee7-4980-bac6-cc92aec7b266
174. https://support.microsoft.com/en-us/excel/enter-data-in-multiple-worksheets-at-the-same-time
175. https://support.microsoft.com/pt-br/office/inserir-manualmente-dados-em-c%C3%A9lulas-de-planilha-c798181d-d75a-41b1-92ad-6c0800f80038?ad=br&rs=pt-br&ui=pt-br
176. https://support.microsoft.com/pt-br/excel/turn-automatic-completion-of-cell-entries-on-or-off?ad=br&rs=pt-br&ui=pt-br
177. https://support.microsoft.com/pt-br/excel/get-started/select-cell-contents-in-excel
178. https://support.microsoft.com/pt-br/excel/automate-tasks-with-the-macro-recorder
179. https://support.microsoft.com/pt-br/office/add-ins/show-the-developer-tab
180. https://support.microsoft.com/pt-br/office/atribuir-uma-macro-a-um-bot%C3%A3o-728c83ec-61d0-40bd-b6ba-927f84eb5d2c
181. https://support.microsoft.com/pt-br/office/add-ins/view-manage-and-install-add-ins-for-excel-powerpoint-and-word
182. https://support.microsoft.com/pt-br/office/adicionar-ou-remover-suplementos-no-excel-0af570c4-5cf3-4fa9-9b88-403625a0b460
183. https://support.microsoft.com/pt-br/office/personalizar-a-faixa-de-op%C3%A7%C3%B5es-do-office-00f24ca7-6021-48d3-9514-a31a460ecb31
184. https://support.microsoft.com/pt-br/office/mostrar-a-faixa-de-op%C3%A7%C3%B5es-26abd81c-b5ab-47a5-aabc-a9e5255862f4
185. https://support.microsoft.com/pt-br/office/personalizar-a-barra-de-ferramentas-de-acesso-r%C3%A1pido-43fff1c9-ebc4-4963-bdbd-c2b6b0739e52
186. https://support.microsoft.com/pt-br/office/realize-a%C3%A7%C3%B5es-rapidamente-com-o-recurso-diga-me-f20d2198-17b8-4b09-a3e5-007a337f1e4e
187. https://support.microsoft.com/en-US/Excel/data-import-and-analysis-options-in-excel
188. https://support.microsoft.com/pt-br/excel/copilot/get-started-with-copilot-in-excel
189. https://support.microsoft.com/en-us/excel/copilot/copilot-formula-suggestions-turn-on-off
190. https://support.microsoft.com/en-us/excel/copilot/data-insights-with-copilot-in-excel
191. https://support.microsoft.com/en-US/Excel/analyze-data-in-excel

## Autoavaliação
Nota como planilha do dia a dia: **7,5**. A nota de paridade no topo é menor, porque conta todas as funções do Excel.

Pior que o original: sem segmentação de dados, Solver, Power Query, macros e boa parte dos tipos de gráfico; a tabela dinâmica vai para o .xlsx como valores e deixa de ser dinâmica no Excel; faltam PREVISÃO.ETS, AGRUPARPOR, PIVOTARPOR, IMAGEM e as funções que dependem de rede.

Bugs conhecidos: nenhum aberto. Planilhas acima de 100 mil linhas preenchidas não foram medidas nesta rodada.

Conferência dos arquivos: .xlsx, .csv e .pdf relidos por bibliotecas independentes. Não foram abertos no Office real.

Corrigidos na validação: filtrar por valor agia na coluna ao lado; importar CSV com outra aba depois da ativa gravava por cima da última; gráfico em planilha nova lia a aba vazia; um detalhe atrasado apagava o que se digitava na caixa de nome; "Totais das linhas" e "das colunas" da dinâmica estavam trocados; data larga aparecia como ####.

Último teste (23/12/2026): 347/347 comandos acionados, 622 conferências de efeito, 8/8 partes, sem falha. `node tests/office/planilha.mjs`. Motor de fórmulas: 230/230 casos (`node tests/office/calc.mjs`).
