# Bloco de Notas: funções do original e situação aqui

- **testado**: coberto por teste automático com dados inventados, ou usado na área de trabalho escondida.
- **feito, não testado de verdade**: está escrito, mas o teste não pode exercitar, com o motivo.
- **não dá** / **não feito**: fica de fora, com o motivo.

| Função do original | Situação | Observação |
|---|---|---|
| Digitar, selecionar, desfazer e refazer | testado | Editor próprio; um teste com milhares de trocas confere o texto |
| Teclado com composição (japonês, chinês) | feito, não testado de verdade | Nenhum teclado desses está instalado |
| Arquivo grande | testado | Só abre como texto simples, sem formatação |
| Guias: nova, fechar, mover, reabrir a sessão | testado | |
| Texto não salvo volta ao reabrir | testado | Se o arquivo da sessão não puder ser lido, ele nunca é trocado |
| Abrir e salvar em ANSI, UTF-8, UTF-8 com BOM, UTF-16 LE e BE | testado | Mantém a codificação de origem e avisa antes de perder letra |
| Fim de linha Windows, Unix e Macintosh | testado | |
| Reabrir com outra codificação | testado | |
| Arquivo mudado ou apagado por outro programa | feito e avisado na tela | |
| Localizar e substituir; ir para a linha | testado | |
| Fonte, zoom, quebra de linha, barra de status, contagem | testado | |
| Formatação (.md): títulos, negrito, itálico, tachado, listas, tarefas, citação, links, tabelas | testado | Alterna com a visão da sintaxe |
| Ortografia e correção automática em português e inglês | testado com o verificador do Windows | |
| Da direita para a esquerda | testado | |
| Configurar página | testado | |
| Imprimir | paginação testada; impressora não testada de verdade | O teste não imprime |
| Arrastar arquivo para a janela | feito, não testado de verdade | A área escondida não recebe arquivos do Explorer |
| Abrir guia em outra janela | feito, não testado de verdade | |
| Escrever, reescrever e resumir com IA | não dá | Usa IA e internet |
