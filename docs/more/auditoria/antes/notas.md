# Notas (equivale ao OneNote)

Teste: `node tests/more/notas.mjs` · último resultado: **90/90 comandos, 4/4 partes**.
`[x]` = feito e com teste do efeito · `[ ]` = não feito (motivo) · `2ª fase` = depende de rede.

## Navegação
- [x] Blocos: criar, renomear, cor, trocar, excluir (páginas vão para a lixeira)
- [x] Seções: criar, renomear, cor, grupo de seções (um nível), mover de bloco, excluir
- [x] Páginas e subpáginas (3 níveis), promover e rebaixar, reordenar arrastando, mover, duplicar, fixar
- [x] Lixeira: restaurar e esvaziar
- [ ] Reordenar seções arrastando: existe na tela e no comando `mover`, mas só o arraste de páginas tem teste
- [ ] Grupos de seções aninhados: só um nível
- [ ] Senha na seção: exige criptografia de verdade; não simulei
- [ ] Versões da página: há 40 passos de desfazer por app, não um histórico por página

## Página Inicial
- [x] Desfazer e refazer (valem também para o que o MCP mudou)
- [x] Estilo, fonte, tamanho, negrito, itálico, sublinhado, tachado, sobrescrito, subscrito, realce, cor, limpar
- [x] Marcadores, numeração, recuo, alinhamento
- [x] 12 marcas, Ctrl+1 a 9, caixa de tarefa clicável, localizar marcas com filtro
- [x] Buscar sem acento e sem caixa, por bloco ou seção (Ctrl+E)
- [ ] Pincel de formatação; marcas personalizadas

## Inserir
- [x] Tabela: linhas, colunas, excluir, ordenar, Tab cria linha
- [x] Imagem, arquivo anexo e download · [x] link web e link entre páginas · [x] data, hora, símbolo, linha
- [x] Conta no texto (`12*3=` + espaço)
- [x] Modelos de página (5)
- [ ] Colar imagem e soltar arquivo na página: existem na tela, sem teste automático
- [ ] Gravação de áudio e vídeo: não feita (o teste não tem microfone)
- [ ] Equação, impressão de arquivo na página, planilha embutida
- `2ª fase`: vídeo online, reunião do Outlook

## Desenhar
- [x] Caneta, marca-texto, borracha de traço, cor, espessura, reta, retângulo, elipse, apagar tudo
- [ ] Laço para mover tinta, tinta em texto, tinta em matemática, régua, pressão da caneta

## Página, Exibir e Arquivo
- [x] Papel liso, pautado, quadriculado e pontilhado; cor da página; copiar link
- [x] Zoom e tela limpa (F11)
- [x] Importar .txt, .md e .html; exportar página, seção ou bloco em .html (arquivo único), .md e .txt; imprimir
- [ ] Ler ou gravar `.one`/`.onepkg`: formato fechado, sem biblioteca permissiva madura
- [ ] Várias janelas, leitura imersiva, tradução, verificação ortográfica própria (usa a do navegador)
- `2ª fase`: compartilhar, coautoria, sincronizar

## IA local e MCP
- [x] Resumir, extrair tarefas, reescrever trecho e perguntar à página; inserir a resposta (só "resumir" tem teste)
- [x] 21 ferramentas MCP: árvore, criar, ler, editar, mover, tinta, busca, marcas, importar, exportar, anexos, desfazer

## Autoavaliação: 7,5
Pior que o original: sem laço, sem áudio, sem pressão da caneta, sem `.one`. O texto usa `execCommand`, que funciona no WebView2 mas gera HTML menos limpo.
Bugs conhecidos: se o Claude mudar a mesma caixa que está sendo digitada, a tela espera a edição terminar e o último a gravar vence.
