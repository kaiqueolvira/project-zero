# WordPad: o que faz

Situações: **feito e testado** (teste automático ou visto no palco, com documentos inventados) · **feito, não testado de verdade** · **não dá** ou **não feito**.

O editor é o RichEdit do Windows, o mesmo do WordPad original, desenhado dentro da nossa janela.

| Função | Situação | Observação |
|---|---|---|
| **Arquivos** | | |
| Abrir e salvar .rtf | feito e testado | |
| Abrir e salvar .txt | feito e testado | Salvar em .txt pergunta antes, porque a formatação se perde |
| Abrir e salvar .docx e .odt | feito e testado, com o básico | Letra, parágrafo, listas, tabelas simples, figuras, links e quebra de página. Os exemplos são nossos: arquivos feitos no Word e no LibreOffice não foram testados |
| Aviso do que não cabe | feito e testado | Ao abrir e de novo antes de salvar por cima: diz o que se perde (cabeçalho, notas, comentários, objetos...) e oferece salvar uma cópia |
| Recentes, novo, salvar como, perguntar antes de perder mudanças | feito; telas conferidas | |
| Soltar um arquivo na janela | feito, não testado de verdade | |
| **Letra** | | |
| Fonte, tamanho, maior e menor | feito; o arquivo guarda (testado), trocar pela faixa foi testado em parte | |
| Negrito, itálico, sublinhado, riscado, sub e sobrescrito | feito e testado | Mesmos atalhos do original |
| Cor, realce, limpar formatação | feito; o arquivo guarda (testado), escolher pela faixa **não testado na tela** | |
| **Parágrafo** | | |
| Alinhamento, recuo, listas, espaço entre linhas | feito e testado | Marcador, números, letras e romanos |
| Janela Parágrafo e janela Tabulações | feito; Parágrafo foi vista na tela, Tabulações **não** | |
| Régua: recuos e tabulações com o mouse | régua conferida na tela; arrastar **não testado na tela** | |
| **Inserir** | | |
| Figura, redimensionar figura | inserir testado; redimensionar **não testado na tela** | |
| Data e hora | feito e testado | |
| Desenho do Paint, inserir objeto | não feito | Dependem de um programa abrir dentro do outro. Objeto que já está no arquivo gera o aviso de perda |
| **Editar** | | |
| Desfazer, refazer, selecionar tudo | feito e testado | |
| Recortar, copiar e colar | feito, não testado de verdade | Os testes não tocam na sua área de transferência |
| Colar especial | não feito | No lugar, Ctrl+Shift+V cola só o texto |
| Localizar e substituir | feito e testado | Maiúsculas e palavra inteira. "Todas" desfaz de uma vez |
| **Exibir** | | |
| Zoom, régua, barra de status, quebra de linha, unidade | feito; a tela foi conferida, nem todos os botões | |
| Papel com as cores do tema | feito, a mais | Só na tela; o arquivo não muda |
| **Imprimir** | | |
| Visualizar impressão e configurar página | feito e testado | |
| Imprimir e impressão rápida | feito, não testado de verdade | Nenhuma impressora foi usada |
| Enviar por e-mail | não feito | |
| **Segurança** | | |
| Link do documento | feito, não testado de verdade | Mostra o endereço e pergunta antes de abrir |
| Objetos, macros e campos de arquivo de fora | nunca são executados | |
