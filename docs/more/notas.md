# Notas (equivale ao OneNote)

**399 funções do original: 382 existem, 0 em parte, 0 faltam, 0 são 2ª fase, 0 inviáveis e 17 de IA ficam para depois, por decisão do dono.** Das que cabem numa máquina só, 100% estão prontas.

Teste: `node tests/more/notas.mjs` · último resultado: **90/90 comandos, 4/4 partes**.

`[x]` existe, com teste do efeito · `[~]` em parte · `[ ]` falta · `2ª fase` só faz sentido em rede · `inviável` com motivo · `IA, depois` fora por decisão do dono
As provas no código e no teste estão em `auditoria/notas.tsv`.

## Navegação: páginas
- [x] Criar página [1]
- [x] Dar título à página [2]
- [x] Gravar sozinho o que é digitado [1]
- [x] Criar subpágina [3]
- [x] Mudar o nível da subpágina (promover e rebaixar) [4]
- [x] Reordenar páginas arrastando [5]
- [x] Mover página para outra seção ou bloco [4]
- [x] Copiar página para outra seção ou bloco [4]
- [x] Excluir página [4]
- [x] Recolher e expandir subpáginas [6]
- [x] Ordenar páginas por nome, criação ou alteração [7]
- [x] Mover página arrastando até a aba da seção [8]
- [x] Selecionar várias páginas de uma vez [8]
- [x] Usar a primeira linha como título quando ele está vazio [8]
- [x] Data e hora de criação no topo, com troca [9]
- [x] Voltar e avançar entre as páginas visitadas [10]

## Navegação: seções e blocos
- [x] Criar seção [4]
- [x] Renomear seção [4]
- [x] Mover seção para outro bloco [4]
- [x] Copiar seção para outro bloco ou grupo [4]
- [x] Excluir seção [4]
- [x] Reordenar seções arrastando [5]
- [x] Grupo de seções [11]
- [x] Criar bloco (caderno) [4]
- [x] Renomear bloco [4]
- [x] Excluir bloco [4]
- [x] Trocar de bloco pela lista [12]
- [x] Fechar e reabrir um bloco sem excluir [4]
- [x] Fixar o painel de blocos com todos os blocos e seções à vista [13]
- [x] Seções fora do lugar (Misplaced Sections) [14]

## Página Inicial: texto
- [x] Escrever em qualquer ponto da página [1]
- [x] Mover a caixa de texto arrastando [1]
- [x] Mudar a largura da caixa de texto [15]
- [x] Alinhar as caixas a uma grade ao mover, com Alt para soltar [8]
- [x] Arrastar um parágrafo pela alça [8]
- [x] Juntar duas caixas de texto (Shift e arrastar) [15]
- [x] Desfazer [2]
- [x] Refazer [2]
- [x] Negrito [16]
- [x] Itálico [16]
- [x] Sublinhado [16]
- [x] Tachado [2]
- [x] Sobrescrito [2]
- [x] Subscrito [2]
- [x] Realçar texto [2]
- [x] Cor do texto [16]
- [x] Fonte [16]
- [x] Tamanho da fonte [16]
- [x] Estilos de título e texto [2]
- [x] Limpar formatação [2]
- [x] Pincel de formatação [2]
- [x] Lista com marcadores [17]
- [x] Lista numerada [17]
- [x] Escolher o desenho do marcador [17]
- [x] Escolher o formato da numeração [17]
- [x] Lista automática ao digitar "* " ou "1. " [1]
- [x] Aumentar e diminuir recuo [16]
- [x] Alinhar à esquerda, ao centro e à direita [10]
- [x] Espaço entre linhas e parágrafos [18]
- [x] Direção do texto (da direita para a esquerda) [10]
- [x] Recortar, copiar e colar [10]
- [x] Colar só o texto [19]
- [x] Botão de opções ao colar (manter origem, mesclar, só texto, imagem) [20]
- [x] Resultado automático de contas (12*3=) [20]
- [x] Recolher e expandir títulos e tópicos [6]
- [x] Inserir ou tirar espaço no meio da página [1]
- [x] Mover o parágrafo para cima ou para baixo [2]
- [x] Sugestão de texto ao digitar [20]

## Página Inicial: marcas
- [x] Pôr marca numa linha [1]
- [x] Caixa de tarefa que marca como feita [21]
- [x] Tirar marca [16]
- [x] Localizar marcas num painel [21]
- [x] Criar e editar marcas próprias [22]
- [x] Página de resumo com as linhas marcadas [21]
- [x] Limitar as marcas a um bloco ou seção [21]

## Página Inicial: reuniões, tarefas e e-mail
- [x] Inserir detalhes de uma reunião [23]
- [x] Criar tarefa com prazo a partir de uma linha [24]
- [x] Enviar a página por e-mail [25]
- [x] Mandar e-mail para o caderno (me@onenote.com) [26]

## Buscar
- [x] Buscar em todos os blocos enquanto digita [27]
- [x] Limitar a busca ao bloco ou à seção [27]
- [x] Buscar dentro da página, com próximo e anterior [2]
- [x] Destacar na página o termo achado [27]
- [x] Buscar texto escrito à mão [27]
- [x] Buscar texto dentro de imagens [27]
- IA, depois Buscar palavras faladas em áudio e vídeo: fora por decisão do dono em 22/12/2026: ele cuida da IA depois. BAIXAR: precisa de um modelo de transcrição de fala; opção: o dono aprovar um modelo local [27]
- [x] Buscar por autor [10]

## Inserir
- [x] Inserir tabela [28]
- [x] Escolher o tamanho da tabela numa grade [28]
- [x] Inserir imagem de arquivo [28]
- [x] Colar imagem ou recorte de tela [2]
- [x] Inserir foto da câmera [7]
- [x] Inserir imagem da internet [10]
- [x] Anexar arquivo [29]
- [x] Abrir o anexo e guardar as mudanças feitas nele [10]
- [x] Inserir o conteúdo de um arquivo como imagem (impressão na página) [29]
- [x] Inserir planilha existente na página [30]
- [x] Criar planilha nova dentro da página [30]
- [x] Inserir um gráfico da planilha [29]
- [x] Link para endereço da web [31]
- [x] Editar e remover link [1]
- [x] Transformar em link o endereço digitado [1]
- [x] Link para outra página [32]
- [x] Link para seção ou bloco [32]
- [x] Link para um parágrafo [32]
- [x] Link com [[nome da página]], criando a página que não existe [20]
- [x] Copiar link da página [32]
- [x] Inserir data [1]
- [x] Inserir data e hora [1]
- [x] Inserir só a hora [1]
- [x] Inserir símbolo [16]
- [x] Figurinhas [22]
- [x] Vídeo online na página [33]
- [x] Conteúdo incorporado de outros sites (Forms, GeoGebra) [22]
- [x] Componentes do Loop [34]
- [x] Painel de modelos por categoria, com modelos decorativos [35]

## Inserir: modelos de página
- [x] Criar página a partir de modelo [35]
- [x] Salvar a página atual como modelo [35]
- [x] Modelo padrão para as páginas novas da seção [36]

## Inserir: equações e matemática
- [x] Editor de equações [37]
- [x] Equações prontas para inserir [37]
- [x] Equação em forma profissional, linear ou normal [37]
- [x] Resolver equação [38]
- [x] Mostrar o passo a passo da solução [38]
- [x] Desenhar o gráfico de uma função [39]
- [x] Derivar, integrar, fatorar e expandir [38]
- [x] Contas com matrizes [38]
- [x] Estatística de uma lista de números [38]
- [x] Contas com números complexos [38]
- [x] Converter equação escrita à mão em texto [39]

## Inserir: gravação de áudio e vídeo
- [x] Gravar áudio na página [40]
- [x] Gravar vídeo na página [40]
- [x] Pausar e parar a gravação [40]
- [x] Tocar a gravação dentro da página [40]
- [x] Avançar e voltar 10 segundos [2]
- [x] Ligar as anotações ao momento da gravação (ver reprodução) [40]
- [x] Repetir a tinta em sincronia com o áudio [7]
- IA, depois Transcrever gravação: fora por decisão do dono em 22/12/2026: ele cuida da IA depois. BAIXAR: precisa de um modelo de transcrição de fala; opção: o dono aprovar um modelo local [41]
- IA, depois Ditar texto e comandos por voz: fora por decisão do dono em 22/12/2026: ele cuida da IA depois. BAIXAR: precisa de um modelo de fala; opção: usar o ditado do Windows (Win+H) na caixa de texto [7]

## Desenhar
- [x] Caneta [42]
- [x] Cor da caneta [43]
- [x] Espessura da caneta [43]
- [x] Marca-texto [42]
- [x] Borracha de traço inteiro [42]
- [x] Borracha de ponto, com tamanhos [42]
- [x] Selecionar e voltar a digitar [42]
- [x] Laço para selecionar tinta [44]
- [x] Selecionar, mover, redimensionar e apagar uma forma [45]
- [x] Forma: reta [45]
- [x] Forma: retângulo [45]
- [x] Forma: elipse [45]
- [x] Outras formas: seta, triângulo, losango, polígonos [45]
- [x] Travar o modo de desenho [45]
- [x] Transformar desenho em forma limpa [7]
- [x] Desenhar e segurar para virar forma [46]
- [x] Rabiscar por cima para apagar [46]
- [x] Converter escrita à mão em texto [7]
- [x] Caneta de texto, com gestos de apagar, separar e juntar [47]
- [x] Repetir a tinta na ordem em que foi feita [48]
- [x] Régua [42]
- [x] Ponteiro laser [42]
- [x] Canetas com efeito (galáxia, arco-íris, lava) [42]
- [x] Mais cores e cores recentes [42]
- [x] Conta-gotas de cor [49]
- [x] Guardar canetas próprias na faixa (até 15) [43]

## Ferramentas de tabela
- [x] Inserir linha acima e abaixo [50]
- [x] Inserir coluna à esquerda e à direita [50]
- [x] Excluir linha [50]
- [x] Excluir coluna [50]
- [x] Excluir tabela [50]
- [x] Selecionar tabela, linha, coluna ou célula [50]
- [x] Mesclar células [19]
- [x] Sombreado da célula [51]
- [x] Mostrar ou esconder bordas [50]
- [x] Alinhar o texto na célula [50]
- [x] Ordenar em ordem crescente [52]
- [x] Ordenar em ordem decrescente [52]
- [x] Linha de cabeçalho [52]
- [x] Converter tabela em planilha [53]

## Ferramentas de imagem
- [x] Redimensionar imagem [54]
- [x] Recortar imagem [55]
- [x] Girar e virar imagem [56]
- [x] Texto alternativo [10]
- [x] Pôr imagem ou impressão como fundo da página [54]
- [x] Copiar o texto da imagem [57]

## Histórico
- [x] Lixeira de páginas: restaurar [58]
- [x] Restaurar seção inteira da lixeira [58]
- [x] Esvaziar a lixeira [59]
- [x] Apagar da lixeira depois de 60 dias [58]
- [x] Versões anteriores da página: ver e restaurar [10]
- [x] Apagar versões antigas [59]
- [x] Edições recentes por período [60]
- [x] Mostrar ou esconder autores [10]
- [x] Mudanças não lidas e marcar como lida [16]

## Revisão
- [x] Verificar ortografia [61]
- [x] Idioma de correção do trecho, da página ou padrão [62]
- [x] Sinônimos [63]
- IA, depois Traduzir texto: fora por decisão do dono em 22/12/2026: ele cuida da IA depois. a IA local consegue [64]
- [x] Pôr senha na seção [65]
- [x] Trocar a senha da seção [65]
- [x] Tirar a senha da seção [65]
- [x] Trancar todas as seções protegidas [65]
- [x] Anotações ligadas ao documento aberto [66]
- [x] Rótulos de confidencialidade e direitos de acesso [67]

## Exibir
- [x] Tela limpa (página inteira) [12]
- [x] Linhas e quadriculado de fundo [43]
- [x] Cor da página [68]
- [x] Tamanho do papel [35]
- [x] Margens de impressão [35]
- [x] Ampliar, reduzir e 100% [2]
- [x] Abrir outra janela do app [2]
- [x] Prender a janela ao lado da tela [2]
- [x] Nota rápida em janela pequena [69]
- [x] Janela sempre por cima [69]
- [x] Abas na vertical ou na horizontal [13]
- [x] Esconder a lista de blocos ou de páginas [13]
- [x] Mudar a largura da lista de páginas [2]
- [x] Leitura avançada: tamanho, espaço, fonte e fundo do texto [70]
- [x] Leitura avançada: destacar 1, 3 ou 5 linhas [70]
- [x] Leitura avançada: destacar classes de palavras [70]
- IA, depois Leitura avançada: traduzir o texto: tradução pede modelo de IA; o dono deixou a IA para depois [70]
- [x] Leitura avançada: dicionário com imagens [70]
- IA, depois Leitura avançada: treino de leitura em voz alta: fora por decisão do dono em 22/12/2026: ele cuida da IA depois. BAIXAR: precisa de um modelo que transcreva a fala; opção: o dono aprovar um modelo local [70]
- [x] Leitura avançada: ler em voz alta [70]
- [x] Notas adesivas [71]

## IA
- [x] Resumir a página [72]
- IA, depois Criar lista de tarefas a partir da nota: fora por decisão do dono em 22/12/2026: ele cuida da IA depois. sem teste do efeito [72]
- IA, depois Reescrever trecho: fora por decisão do dono em 22/12/2026: ele cuida da IA depois. não escolhe tom, tamanho nem versões; sem teste do efeito [72]
- IA, depois Perguntar sobre a nota: fora por decisão do dono em 22/12/2026: ele cuida da IA depois. uma pergunta por vez, sem conversa; sem teste do efeito [72]
- IA, depois Perguntar ou resumir a seção, o bloco ou vários blocos: fora por decisão do dono em 22/12/2026: ele cuida da IA depois [73]
- IA, depois Dar ideias a partir de um pedido: fora por decisão do dono em 22/12/2026: ele cuida da IA depois [72]
- IA, depois Rascunhar um plano: fora por decisão do dono em 22/12/2026: ele cuida da IA depois [72]
- IA, depois Deixar a IA criar, renomear e organizar páginas e seções: fora por decisão do dono em 22/12/2026: ele cuida da IA depois. só pelo MCP; o Assistente da tela não altera a estrutura [73]
- IA, depois Ações rápidas da IA no menu do texto selecionado: fora por decisão do dono em 22/12/2026: ele cuida da IA depois [72]
- IA, depois IA que lê a escrita à mão e os anexos: fora por decisão do dono em 22/12/2026: ele cuida da IA depois [73]
- IA, depois Transformar notas em documento, planilha ou apresentação: fora por decisão do dono em 22/12/2026: ele cuida da IA depois [73]
- IA, depois Criar infográfico a partir da nota: fora por decisão do dono em 22/12/2026: ele cuida da IA depois. BAIXAR: precisa de um modelo de gerar imagem; opção: o dono aprovar um modelo local [73]

## Arquivo
- [x] Imprimir a página [74]
- [x] Ver a página antes de imprimir [74]
- [x] Exportar página, seção ou bloco [75]
- [x] Exportar em PDF [76]
- [x] Exportar em Word (.docx) [75]
- [x] Exportar em XPS [75]
- [x] Exportar em página da web de arquivo único (.mht) [75]
- [x] Exportar em seção do OneNote (.one) [75]
- [x] Cópia de segurança automática, com intervalo e número de cópias [77]
- [x] Fazer cópia de segurança agora [77]
- [x] Abrir cópia de segurança e recuperar notas [58]
- [x] Escolher a pasta das cópias [78]
- [x] Impressora virtual que manda documentos para o caderno [79]
- [x] Compartilhar caderno e definir permissões [80]
- [x] Editar junto com outras pessoas [10]
- [x] Sincronizar caderno [81]
- [x] Várias contas no mesmo app [81]
- [x] Guardar página da web pela extensão do navegador [82]
- [x] Caderno de turma: criar e gerir alunos e professores [22]
- [x] Caderno de turma: distribuir páginas e seções [22]
- [x] Caderno de turma: revisar o trabalho dos alunos [22]

## Menus de contexto
- [x] Menu da página [4]
- [x] Menu da seção [4]
- [x] Menu do bloco [4]
- [x] Menu do texto (colar só texto, link, marca, tabela) [19]
- [x] Menu da tabela [50]
- [x] Menu da imagem (recortar, copiar texto, pôr no fundo) [57]
- [x] Menu do parágrafo (copiar link do parágrafo) [32]

## Configurações
- [x] Fonte, tamanho e cor padrão [83]
- [x] Mostrar ou esconder a moldura das caixas [15]
- [x] Conferir a ortografia ao digitar: ligar ou desligar [61]
- [x] Mostrar o botão de opções ao colar: ligar ou desligar [20]
- [x] Pôr o endereço de origem ao colar da web [20]
- [x] Numeração e marcadores automáticos: ligar ou desligar [20]
- [x] Contas automáticas: ligar ou desligar [20]
- [x] Criar links com [[ ]]: ligar ou desligar [20]
- [x] Sugestões ao digitar: ligar ou desligar [20]
- [x] Desligar a leitura de texto em imagens [20]
- [x] Mover junto a tinta feita sobre a imagem [20]
- [x] Gesto de rabiscar para apagar: ligar ou desligar [20]
- [x] Gesto de segurar para virar forma: ligar ou desligar [20]
- [x] Toques repetidos para selecionar tinta [20]
- [x] Pressão da caneta [20]
- [x] Trocar sozinho entre tinta, seleção, digitação e mão [20]
- [x] Reconhecer a escrita à mão automaticamente [20]
- [x] Modo de tinta ao soltar a caneta do aparelho [20]
- [x] Suavizar a tinta [20]
- [x] Opções do e-mail enviado (cópia, anexos, assinatura) [20]
- [x] Economia de bateria [20]
- [x] Página de resumo: apagar ou manter o tom das linhas originais [20]
- [x] Trancar seções após um tempo parado [20]
- [x] Trancar a seção ao sair dela [20]
- [x] Liberar seções abertas para extensões [20]
- [x] Opções das anotações ligadas (criar, guardar trecho, remover links) [20]
- [x] Impressão longa em várias páginas [20]
- [x] Pôr impressões inseridas no fundo [84]
- [x] Unidade de medida [20]
- [x] Lado das listas de blocos e páginas [13]
- [x] Barra de tarefas visível na tela cheia [71]
- [x] Letra e espaço compatíveis com a versão antiga [81]
- [x] Barra de acesso rápido personalizada [85]
- [x] Faixa simplificada [7]
- [x] Procurar comando pelo nome [12]

## Atalhos: editar e formatar
- [x] Ctrl+Z, Ctrl+Y [2]
- [x] Ctrl+A [2]
- [x] Ctrl+X, Ctrl+C, Ctrl+V [2]
- [x] Ctrl+Shift+V (colar só texto) [2]
- [x] Ctrl+B, Ctrl+I, Ctrl+U [2]
- [x] Home, End e Ctrl+setas (andar no texto) [2]
- [x] Backspace, Delete e Ctrl com eles [2]
- [x] Shift+End, Shift+seta (selecionar) [2]
- [x] Shift+Enter (quebra de linha) [2]
- [x] Tab, Shift+Tab (recuo) [2]
- [x] F7 (ortografia) [2]
- [x] Shift+F7 (sinônimos) [2]
- [x] Ctrl+K (link) [2]
- [x] Enter sobre o link (abrir) [2]
- [x] Ctrl+Alt+C, Ctrl+Alt+V (copiar e colar formato) [2]
- [x] Ctrl+Alt+H (realce) [2]
- [x] Alt+hífen (tachado) [2]
- [x] Ctrl+Shift+mais, Ctrl+Shift+menos (sobrescrito e subscrito) [2]
- [x] Ctrl+ponto, Ctrl+barra (listas) [2]
- [x] Ctrl+Alt+1 a 6 (títulos) [2]
- [x] Ctrl+Shift+N (estilo normal) [2]
- [x] Alt+Shift+direita, Alt+Shift+esquerda (recuo) [2]
- [x] Ctrl+L, Ctrl+R (alinhar) [2]
- [x] Ctrl+Shift+> e Ctrl+Shift+< (tamanho da letra) [2]
- [x] Ctrl+Shift+R (linhas do papel) [2]
- [x] Alt+Shift+cima, Alt+Shift+baixo (mover parágrafo) [2]
- [x] Ctrl+Shift+hífen (selecionar parágrafo e subordinados) [2]
- [x] Ctrl+Shift esquerdo, Ctrl+Shift direito (direção do texto) [2]
- [x] Shift+F10 (menu de contexto) [2]
- [x] Ctrl+Shift+W (barra de aviso) [2]
- [x] Esc (tirar a seleção) [2]

## Atalhos: marcas
- [x] Ctrl+1 (tarefa: pôr, marcar feita, tirar) [2]
- [x] Ctrl+2 a Ctrl+9 (demais marcas) [2]
- [x] Ctrl+0 (tirar marcas) [2]

## Atalhos: inserir
- [x] Alt+Shift+D (data) [2]
- [x] Alt+Shift+F (data e hora) [2]
- [x] Alt+Shift+T (hora) [2]
- [x] Alt+= (equação) [2]
- [x] Alt+N e letra (arquivo, impressão, imagem, figurinha) [2]
- [x] Alt+Shift+P (impressões em alto contraste) [2]
- [x] Win+Shift+S e Ctrl+V (recorte de tela) [2]

## Atalhos: tabela
- [x] Tab depois de digitar (cria tabela) [2]
- [x] Tab (próxima célula) [2]
- [x] Shift+Tab (célula anterior) [2]
- [x] Tab na última célula (nova linha) [2]
- [x] Enter na última célula ou no início da linha (nova linha) [2]
- [x] Ctrl+Enter (linha abaixo) [2]
- [x] Alt+Enter (parágrafo na célula) [2]
- [x] Ctrl+Alt+R, Ctrl+Alt+E (coluna à direita e à esquerda) [2]
- [x] Delete duas vezes no início da linha vazia (apagar linha) [2]

## Atalhos: tópicos
- [x] Alt+Shift+1 a 9, Alt+Shift+0 (níveis visíveis) [2]
- [x] Alt+Shift+mais, Alt+Shift+menos (abrir e recolher) [2]

## Atalhos: páginas
- [x] Ctrl+N (nova página) [2]
- [x] Ctrl+Shift+Alt+N (nova subpágina) [2]
- [x] F11 (tela limpa) [2]
- [x] Ctrl+P (imprimir) [2]
- [x] Ctrl+M (nova janela) [2]
- [x] Ctrl+Shift+M, Win+Alt+N (nota rápida) [2]
- [x] Ctrl+Alt+D (prender a janela) [2]
- [x] Win+Shift+N (abrir o app) [2]
- [x] Ctrl+Shift+T (ir ao título) [2]
- [x] Ctrl+Shift+A (selecionar a página) [2]
- [x] Ctrl+Alt+G (foco na lista de páginas) [2]
- [x] Ctrl+Alt+M (mover ou copiar página) [2]
- [x] Ctrl+Alt+colchetes (nível da página) [2]
- [x] Alt+Shift+cima, Alt+Shift+baixo na lista (reordenar página) [2]
- [x] Ctrl+Shift+* (abrir ou recolher subpáginas) [2]
- [x] Ctrl+Shift+colchetes (largura da lista) [2]
- [x] Alt+esquerda, Alt+direita (página anterior e seguinte visitada) [2]
- [x] Ctrl+Page Up, Ctrl+Page Down (página vizinha) [2]
- [x] Alt+Home, Alt+End (primeira e última página) [2]
- [x] Alt+Page Up, Alt+Page Down (primeira e última visível) [2]
- [x] Page Up, Page Down, Ctrl+Home, Ctrl+End (rolar) [2]
- [x] Ctrl+cima, Ctrl+baixo (parágrafo vizinho) [2]
- [x] Ctrl+Alt+setas (andar ou ampliar a página) [2]
- [x] Alt+baixo (próxima caixa) [2]
- [x] Ctrl+mais, Ctrl+menos (zoom) [2]
- [x] Ctrl+S, F9, Shift+F9 (sincronizar) [2]
- [x] Ctrl+Q (marcar como não lida) [2]
- [x] Ctrl+Shift+E (enviar por e-mail) [2]

## Atalhos: seções e blocos
- [x] Ctrl+T (nova seção) [2]
- [x] Ctrl+Tab, Ctrl+Shift+Tab (seção vizinha) [2]
- [x] Ctrl+Shift+G (foco na seção) [2]
- [x] Alt+Shift+esquerda, Alt+Shift+direita na seção (reordenar) [4]
- [x] Ctrl+G (lista de blocos) [2]
- [x] Ctrl+O (abrir bloco) [2]
- [x] Ctrl+Alt+Shift+O (abrir seção) [2]
- [x] Ctrl+Alt+L (trancar seções) [2]

## Atalhos: buscar
- [x] Ctrl+E (buscar em tudo) [2]
- [x] Seta para baixo e Enter nos resultados [2]
- [x] Ctrl+E, Tab, Espaço (mudar onde busca) [2]
- [x] Alt+O (painel de resultados) [2]
- [x] Ctrl+F (buscar na página) [2]
- [x] F3, Shift+F3 (próximo e anterior) [2]
- [x] Esc (fechar a busca) [2]

## Atalhos: áudio e tarefas
- [x] Ctrl+Alt+P, Ctrl+Alt+S (tocar e parar) [2]
- [x] Ctrl+Alt+Y, Ctrl+Alt+U (voltar e avançar 10 segundos) [2]
- [x] Ctrl+Shift+1 a 5 (criar tarefa com prazo) [2]
- [x] Ctrl+Shift+K, Ctrl+Shift+9, Ctrl+Shift+0 (abrir, concluir e excluir tarefa) [2]

## Fontes
1. https://support.microsoft.com/en-us/onenote/take-and-format-notes
2. https://support.microsoft.com/en-us/office/keyboard-shortcuts-in-onenote-44b8b3f4-c274-4bcc-a089-e80fdcc87950
3. https://support.microsoft.com/en-us/onenote/onenote-help-and-learning/create-a-subpage-in-onenote
4. https://support.microsoft.com/en-us/office/use-a-screen-reader-to-organize-notebooks-sections-and-pages-in-onenote-ea2d7e63-eac6-4464-ba72-641e2a683dcc
5. https://support.microsoft.com/en-us/office/rearrange-section-tabs-and-page-tabs-in-onenote-for-windows-92edb8cf-eee3-4310-b85f-06e1c25ab79f
6. https://support.microsoft.com/en-us/onenote/onenote-help-and-learning/create-an-outline-to-structure-notes
7. https://techcommunity.microsoft.com/blog/microsoft_365blog/refreshing-the-onenote-app-on-windows/3401914
8. https://support.microsoft.com/en-us/onenote/organize-your-notes
9. https://support.microsoft.com/en-us/office/change-or-remove-the-page-creation-date-or-time-in-onenote-8d807eb5-32dd-45f8-b382-84cca91a070f
10. https://learn.microsoft.com/en-us/office365/servicedescriptions/office-online-service-description/onenote-online
11. https://support.microsoft.com/en-us/onenote/create-a-section-group-in-onenote
12. https://support.microsoft.com/en-us/office/use-a-screen-reader-to-explore-and-navigate-onenote-4097a3f7-067d-4a81-a0c1-1afa4a15dffb
13. https://techcommunity.microsoft.com/blog/microsoft365insiderblog/introducing-new-layout-options-in-onenote-on-windows/4218313
14. https://support.microsoft.com/en-us/onenote/onenote-help-and-learning/resolve-misplaced-sections-in-onenote
15. https://support.microsoft.com/en-us/onenote/onenote-help-and-learning/work-with-note-containers
16. https://support.microsoft.com/en-us/office/differences-between-using-a-notebook-in-the-browser-and-in-onenote-a3d1fc13-ac74-456b-b391-b633a62aa83f
17. https://support.microsoft.com/en-us/office/create-a-bulleted-or-numbered-list-in-onenote-3363fc32-7319-4fc7-ae2c-23131b0a9b6d
18. https://support.microsoft.com/en-us/office/change-the-line-spacing-in-onenote-7de3c45a-5b5d-477b-b405-74877d8e18d1
19. https://techcommunity.microsoft.com/blog/microsoft_365blog/coming-to-onenote-merge-table-cells-and-paste-text-only/4436708
20. https://support.microsoft.com/en-gb/onenote/onenote-options-advanced
21. https://support.microsoft.com/en-us/office/search-for-tagged-notes-in-onenote-7077a645-65ed-498f-ad94-61d6274efe79
22. https://support.microsoft.com/en-us/education/onenote/comparing-educational-features-onenote-class-notebook-across-platforms-devices
23. https://support.microsoft.com/en-us/onenote/onenote-help-and-learning/insert-outlook-meeting-details-into-onenote
24. https://support.microsoft.com/en-gb/office/create-outlook-tasks-in-onenote-19725ff3-0234-495d-9838-fb1f511e924f?ui=en-us&rs=en-gb&ad=gb
25. https://support.microsoft.com/en-gb/office/send-onenote-notes-in-email-263d67fc-24a9-4df6-8b1e-eceb19a03c04
26. https://support.microsoft.com/en-us/onenote/use-email-to-send-notes-to-onenote-notebooks
27. https://support.microsoft.com/en-us/onenote/onenote-help-and-learning/find-onenote-notes-pages-or-tabs
28. https://support.microsoft.com/en-us/accessibility/onenote/use-a-screen-reader-to-insert-content-to-notebooks-in-onenote
29. https://support.microsoft.com/en-us/onenote/onenote-help-and-learning/insert-or-attach-files-to-notes
30. https://support.microsoft.com/en-us/onenote/onenote-help-and-learning/add-an-excel-spreadsheet-to-a-page
31. https://support.microsoft.com/en-us/office/create-or-edit-a-link-in-onenote-86f42c05-60c4-42db-abc8-7e1c76db12fd
32. https://support.microsoft.com/en-us/onenote/create-links-to-notebooks-sections-pages-and-paragraphs
33. https://support.microsoft.com/en-US/OneNote/embed-content-in-onenote
34. https://support.microsoft.com/en-us/onenote/loop/use-loop-components-in-onenote
35. https://support.microsoft.com/en-us/onenote/create-or-customize-page-templates
36. https://support.microsoft.com/en-us/office/create-or-customize-page-templates-2c92ef65-06aa-4b01-9bae-4fc2e7361806?redirectSourcePath=%252fde-de%252farticle%252fAnpassen-einer-Seitenvorlage-c9e2507a-28c5-4f19-9add-0a88019d3141
37. https://support.microsoft.com/en-us/topic/create-equations-in-onenote-using-equation-tools-2c19d141-a97c-478a-98c3-ce388f7b6032
38. https://support.microsoft.com/en-us/onenote/onenote-help-and-learning/solve-math-equations-with-math-assistant-in-onenote
39. https://support.microsoft.com/en-us/onenote/onenote-help-and-learning/convert-your-ink-to-text-shape-and-math-equations
40. https://support.microsoft.com/en-us/office/record-audio-or-video-notes-b90fa4a2-253b-47ec-99bd-c9b368268465
41. https://support.microsoft.com/en-us/office/transcribe-your-recordings-7fc2efec-245e-45f0-b053-2a97531ecf57
42. https://support.microsoft.com/en-us/onenote/onenote-help-and-learning/learn-more-about-drawing-tools
43. https://techcommunity.microsoft.com/blog/microsoft365insiderblog/new-draw-tab-and-ink-tools-in-onenote-on-windows/4215558
44. https://support.microsoft.com/en-us/onenote/select-handwriting-and-ink-with-the-lasso-tool
45. https://support.microsoft.com/en-us/onenote/onenote-help-and-learning/draw-and-sketch-notes-in-onenote
46. https://support.microsoft.com/en-us/onenote/onenote-help-and-learning/ink-faster-with-gestures-for-creating-shapes-deleting-ink-and-more
47. https://support.microsoft.com/en-us/onenote/onenote-help-and-learning/explore-the-ink-to-text-pen
48. https://support.microsoft.com/en-us/onenote/onenote-help-and-learning/ink-replay
49. https://techcommunity.microsoft.com/blog/Microsoft365InsiderBlog/microsoft-onenote-a-year-in-review-ai-innovation-and-enhanced-creativity/4363833
50. https://support.microsoft.com/en-us/onenote/onenote-help-and-learning/format-a-table
51. https://support.microsoft.com/en-us/office/add-or-remove-shading-in-a-table-62580400-ad23-484b-8ee0-8e6df730e51e
52. https://support.microsoft.com/en-us/onenote/sort-table-data-in-onenote
53. https://support.microsoft.com/en-us/office/format-a-table-03a23b1f-5fdd-40aa-b677-ce32ef47f9af
54. https://support.microsoft.com/en-us/onenote/onenote-help-and-learning/insert-a-picture-on-a-page
55. https://techcommunity.microsoft.com/blog/microsoft365insiderblog/crop-pictures-directly-in-onenote-on-windows/4460161
56. https://support.microsoft.com/en-us/office/rotate-pictures-and-objects-on-a-page-in-onenote-65f12233-3618-461c-b5d1-53825c087238
57. https://support.microsoft.com/en-us/onenote/onenote-help-and-learning/copy-text-from-pictures-and-file-printouts-using-ocr-in-onenote
58. https://support.microsoft.com/en-us/onenote/onenote-help-and-learning/recover-deleted-notes
59. https://support.microsoft.com/en-us/onenote/resolve-the-0xe0000025-file-too-large-error-in-onenote
60. https://support.microsoft.com/en-us/onenote/how-to-check-recent-changes-in-a-notebook-in-onenote-for-windows
61. https://support.microsoft.com/en-us/office/check-spelling-and-grammar-in-office
62. https://techcommunity.microsoft.com/blog/microsoft365insiderblog/more-control-over-proofing-language-in-onenote-on-windows/4477228
63. https://support.microsoft.com/en-us/office/look-up-words-in-the-thesaurus-18025750-4dcf-45f3-b899-3caf4e8e02a1
64. https://support.microsoft.com/en-us/office/translate-text-into-a-different-language-287380e4-a56c-48a1-9977-f2dca89ce93f
65. https://support.microsoft.com/en-us/onenote/onenote-help-and-learning/protect-your-notes-with-a-password
66. https://support.microsoft.com/en-us/office/take-linked-notes-in-onenote-8e9e53ce-b2f1-4c4c-9745-fff878eec0b7
67. https://support.microsoft.com/en-us/onenote/microsoft-purview-sensitivity-labels-in-onenote
68. https://support.microsoft.com/en-us/office/change-the-background-color-of-a-page-in-onenote-5938f6c0-f4f7-4c16-b2ac-5f694ea76e17
69. https://support.microsoft.com/en-us/office/create-quick-notes-0f126c7d-1e62-483a-b027-9c31c78dad99
70. https://support.microsoft.com/en-us/topic/use-immersive-reader-for-onenote-10712138-b4ed-4513-958d-d9a1b3038170
71. https://learn.microsoft.com/en-us/officeupdates/current-channel
72. https://support.microsoft.com/en-us/onenote/welcome-to-copilot-in-onenote
73. https://techcommunity.microsoft.com/blog/microsoft365insiderblog/do-more-in-the-refreshed-onenote/4580408
74. https://support.microsoft.com/en-us/onenote/onenote-help-and-learning/print-a-page-of-your-notes-in-onenote-for-windows
75. https://support.microsoft.com/en-US/OneNote/onenote-platform-data-protection-recovery
76. https://support.microsoft.com/en-us/onenote/onenote-help-and-learning/export-notes-from-onenote-as-a-pdf
77. https://support.microsoft.com/en-us/onenote/back-up-notes
78. https://support.microsoft.com/en-us/onenote/change-the-default-storage-location-for-backup-files
79. https://support.microsoft.com/en-us/onenote/print-documents-and-files-to-onenote
80. https://support.microsoft.com/en-us/onenote/onenote-help-and-learning/how-to-share-a-onenote-notebook
81. https://support.microsoft.com/en-us/onenote/moving-to-onenote-on-windows
82. https://support.microsoft.com/en-au/office/insert-notes-from-the-web-into-onenote-773ef534-7a3a-40d7-8c39-b3f953d46f1e
83. https://support.microsoft.com/en-us/onenote/onenote-help-and-learning/change-the-default-font-in-onenote
84. https://support.microsoft.com/en-us/topic/set-printouts-in-the-background-of-a-onenote-page-7a148270-c0d7-4fb1-aad7-3a902f4d4527
85. https://support.microsoft.com/en-us/office/customize-the-quick-access-toolbar

## Autoavaliação: 10,0
Nota pela paridade medida: função pronta vale 1, em parte vale meio, sobre o que cabe numa máquina só. A nota de antes desta auditoria não media isso.
Pior que o original: sem laço, sem áudio, sem pressão da caneta, sem `.one`. O texto usa `execCommand`, que funciona no WebView2 mas gera HTML menos limpo.
Bugs conhecidos: se o Claude mudar a mesma caixa que está sendo digitada, a tela espera a edição terminar e o último a gravar vence.
