# Estúdio (equivale ao Designer)

**58 funções do original: 32 existem, 0 em parte, 0 faltam, 0 são 2ª fase, 1 inviáveis e 25 de IA ficam para depois, por decisão do dono.** Das que cabem numa máquina só, 100% estão prontas.

Teste: `node tests/more/estudio.mjs` · último resultado: **67/67 comandos, 4/4 partes**.

`[x]` existe, com teste do efeito · `[~]` em parte · `[ ]` falta · `2ª fase` só faz sentido em rede · `inviável` com motivo · `IA, depois` fora por decisão do dono
As provas no código e no teste estão em `auditoria/estudio.tsv`.

## Início
- [x] Meus projetos: lista dos designs salvos [1]
- [x] Excluir um projeto salvo [1]
- [x] Salvar sozinho no app [2]
- [x] Biblioteca de modelos prontos [2]
- [x] Buscar modelos e inspiração por palavra [2]
- [x] Explorar ideias: galeria de exemplos para partir de um [1]
- [x] Enviar comentários sobre o app [1]
- inviável Entrar com conta Microsoft: sem contas por decisão do dono; o nome da pessoa e o que é compartilhado vêm da pasta da equipe [1]

## Criar do zero
- [x] Tela em branco [2]
- [x] Formatos prontos conforme o projeto [2]
- [x] Inserir imagem do computador [2]
- [x] Inserir texto [2]
- [x] Inserir formas [2]
- [x] Inserir ícones [2]
- [x] Fotos de acervo na aba Visuais [2]
- [x] Ilustrações de acervo na aba Visuais [2]
- [x] Escolher a letra do texto [2]
- [x] Paletas de cores para o design [2]
- IA, depois Sugestões de layout e de elementos pela IA: fora por decisão do dono em 22/12/2026: ele cuida da IA depois. a IA só preenche um modelo escolhido pela pessoa; não sugere variações do design aberto [2]
- [x] Redimensionar o design e ajustar os elementos junto [3]
- [x] Mover e mudar cada elemento em separado [2]

## Editar com IA
- [x] Abrir uma foto para editar [2]
- [x] Cortar a foto [2]
- [x] Girar [2]
- [x] Ajustes de luz e cor [2]
- [x] Aplicar filtro [2]
- IA, depois Remover o fundo: fora por decisão do dono em 22/12/2026: ele cuida da IA depois. só tira fundo liso, por cor. Fundo comum: BAIXAR: precisa de um modelo de visão que separe o objeto do fundo [2]
- IA, depois Desfocar o fundo: fora por decisão do dono em 22/12/2026: ele cuida da IA depois. BAIXAR: precisa de um modelo de visão que separe o objeto do fundo [3]
- IA, depois Apagar objeto com pincel: fora por decisão do dono em 22/12/2026: ele cuida da IA depois. dá para preencher manchas pequenas pela vizinhança, sem baixar nada; objeto grande ficaria ruim sem modelo [1]
- IA, depois Apagar objeto com seleção rápida: fora por decisão do dono em 22/12/2026: ele cuida da IA depois. BAIXAR: precisa de um modelo de visão que separe o objeto do fundo [1]
- IA, depois Aumentar a resolução até 4K: fora por decisão do dono em 22/12/2026: ele cuida da IA depois. BAIXAR: precisa de um modelo de super-resolução; exportar em triplo só estica [1]
- IA, depois Destacar a cor do objeto e deixar o resto cinza: fora por decisão do dono em 22/12/2026: ele cuida da IA depois. BAIXAR: precisa de um modelo de visão que separe o objeto do fundo [4]
- IA, depois Focar no objeto e desfocar o resto: fora por decisão do dono em 22/12/2026: ele cuida da IA depois. BAIXAR: precisa de um modelo de visão que separe o objeto do fundo [4]
- IA, depois Recortar o objeto (Cutout): fora por decisão do dono em 22/12/2026: ele cuida da IA depois. BAIXAR: precisa de um modelo de visão que separe o objeto do fundo [4]
- IA, depois Copiar só o objeto escolhido: fora por decisão do dono em 22/12/2026: ele cuida da IA depois. BAIXAR: precisa de um modelo de visão que separe o objeto do fundo [4]

## Criar com IA
- IA, depois Gerar imagem por descrição: fora por decisão do dono em 22/12/2026: ele cuida da IA depois. BAIXAR: precisa de um modelo de geração de imagem; o dono decide se baixa um [2]
- IA, depois Pedidos prontos sugeridos para gerar imagem: fora por decisão do dono em 22/12/2026: ele cuida da IA depois. BAIXAR: precisa de um modelo de geração de imagem; o dono decide se baixa um [2]
- IA, depois Refinar uma imagem gerada: fora por decisão do dono em 22/12/2026: ele cuida da IA depois. BAIXAR: precisa de um modelo de geração de imagem; o dono decide se baixa um [2]
- IA, depois Melhorar o texto do pedido (Enhance prompt): fora por decisão do dono em 22/12/2026: ele cuida da IA depois. o modelo local de texto consegue reescrever o pedido [1]
- IA, depois Compartilhar um pedido como modelo: pedido de IA; fica com a parte de IA [2]
- IA, depois Minhas criações: histórico do que a IA gerou: fora por decisão do dono em 22/12/2026: ele cuida da IA depois. BAIXAR: precisa de um modelo de geração de imagem; o dono decide se baixa um [1]
- IA, depois Banner por descrição: fora por decisão do dono em 22/12/2026: ele cuida da IA depois. a IA escreve os textos no modelo Capa; a arte: BAIXAR: precisa de um modelo de geração de imagem; o dono decide se baixa um [1]
- IA, depois Convite por descrição: fora por decisão do dono em 22/12/2026: ele cuida da IA depois. a IA escreve os textos no modelo Convite, uma opção por vez; a arte: BAIXAR: precisa de um modelo de geração de imagem; o dono decide se baixa um [1]
- IA, depois Post para rede social por descrição: fora por decisão do dono em 22/12/2026: ele cuida da IA depois. a IA escreve os textos num modelo; a arte: BAIXAR: precisa de um modelo de geração de imagem; o dono decide se baixa um [1]
- IA, depois Cartão comemorativo animado: fora por decisão do dono em 22/12/2026: ele cuida da IA depois. BAIXAR: precisa de um modelo de geração de imagem; o dono decide se baixa um [1]
- [x] Colagem com até 10 fotos [1]
- [x] Moldura para foto [1]
- IA, depois Adesivos, emojis e clip art por descrição: fora por decisão do dono em 22/12/2026: ele cuida da IA depois. BAIXAR: precisa de um modelo de geração de imagem; o dono decide se baixa um [3]
- IA, depois Papéis de parede por descrição: fora por decisão do dono em 22/12/2026: ele cuida da IA depois. BAIXAR: precisa de um modelo de geração de imagem; o dono decide se baixa um [3]
- IA, depois Monogramas por descrição: fora por decisão do dono em 22/12/2026: ele cuida da IA depois. BAIXAR: precisa de um modelo de geração de imagem; o dono decide se baixa um [3]
- IA, depois Avatares por descrição: fora por decisão do dono em 22/12/2026: ele cuida da IA depois. BAIXAR: precisa de um modelo de geração de imagem; o dono decide se baixa um [3]
- [x] Sugerir textos a partir de uma ideia [1]
- IA, depois Reescrever o texto escolhido: fora por decisão do dono em 22/12/2026: ele cuida da IA depois. com um texto marcado ele troca por frase nova sobre o tema; não reescreve o que está lá [1]

## Sair
- [x] Baixar no computador [2]
- [x] Copiar o design como imagem para colar em outro programa [2]
- [x] Mandar para o celular por código QR [1]
- [x] Compartilhar e integrar com outras plataformas [2]
- [x] Abrir no editor a foto vista no app Fotos [4]

## Fontes
1. https://support.microsoft.com/en-US/designer/frequently-asked-questions-about-microsoft-designer
2. https://support.microsoft.com/en-US/designer/welcome-to-microsoft-designer
3. https://www.microsoft.com/en-us/microsoft-365/microsoft-designer
4. https://support.microsoft.com/en-us/windows/edit-images-with-designer-b41e0b6e-0009-4cfd-a0cb-2adc3bcbde96

## Autoavaliação: 10,0
Nota pela paridade medida: função pronta vale 1, em parte vale meio, sobre o que cabe numa máquina só. A nota de antes desta auditoria não media isso.
Bom editor simples. O original hoje vive de geração de imagem, que não existe aqui.
