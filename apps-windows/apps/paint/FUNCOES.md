# Paint: funções do original (Windows 11 24H2/25H2) e o que há aqui

Marcas: **feito e testado** (teste automático do motor ou uso real na área de trabalho escondida),
**feito, não testado de verdade** (com o motivo) e **não dá** (com o motivo).

## Arquivo
| Função | Situação |
|---|---|
| Novo, com aviso de não salvo | feito e testado |
| Abrir PNG, JPEG, BMP, GIF, TIFF, WebP, ICO | feito e testado (GIF animado abre só o primeiro quadro, como no original) |
| Janela "Abrir" e "Salvar" do Windows | feito, não testado de verdade: no teste o caminho vem pronto, sem abrir a janela do Windows |
| Salvar e Salvar como PNG, JPEG, BMP (24 bits, 256, 16 e 2 cores), GIF, TIFF | feito e testado |
| Projeto com camadas (`.mkpaint`, formato próprio; não abre o `.paint` da Microsoft) | feito e testado |
| Aviso quando o formato perde camadas ou transparência | feito e testado (camadas na tela; transparência só pelo código) |
| Abrir recente | feito e testado (lista e diálogo; clicar num item da lista não foi exercitado) |
| Importar/Colar de arquivo | feito e testado |
| Arrastar arquivo do Explorer para a janela | feito, não testado de verdade: depende do Explorer |
| Imprimir (margens, orientação, escala, centralizar, prévia) | conta e prévia testadas; o envio à impressora não foi testado, porque nada pode ser impresso no teste |
| Definir como papel de parede (preencher, lado a lado, centralizar) | feito, não testado de verdade: o teste não pode trocar o papel de parede |
| Propriedades (tamanho, unidades, DPI, preto e branco, dados do arquivo) | feito e testado (contas e tela; DPI não é gravado em GIF, que não tem esse campo) |
| Importar de scanner ou câmera (janela do próprio Windows, só por clique) | feito, não testado de verdade: não houve aparelho; no teste entra uma imagem sintética, que chega como seleção flutuante |
| Compartilhar pelo painel do Windows (vai uma cópia em PNG) | feito, não testado de verdade: o painel não pode abrir no teste; menu e aviso conferidos na tela |
| Enviar por e-mail | pelo mesmo painel, se houver um programa de e-mail; não há item à parte |
| Salvar como projeto | feito e testado |
| HEIC, AVIF e JPEG XR, pelo codec do Windows | JPEG XR feito e testado; HEIC e AVIF feitos, não testados com foto de celular (rotação incluída). Sem o codec, a mensagem diz o que falta |
| Abrir o `.paint` da Microsoft | não dá: o formato não é documentado e não havia arquivo de exemplo; o app reconhece a extensão e avisa |

## Área de transferência e seleção
| Função | Situação |
|---|---|
| Copiar, recortar e colar | feito e testado com área de transferência interna; a do Windows não foi testada, para não mexer na do dono |
| Seleção retangular, forma livre, tudo, inverter, excluir | feito e testado |
| Seleção transparente | feito e testado |
| Mover, redimensionar pelas alças, girar pela alça, copiar arrastando com Ctrl, setas | feito e testado |

## Imagem
| Função | Situação |
|---|---|
| Cortar | feito e testado |
| Redimensionar (%, px, proporção) e inclinar; girar em ângulo livre | feito e testado (motor e contas) |
| Girar 90°/180°, espelhar | feito e testado |
| Inverter cores, limpar camada | feito e testado |
| Mudar o tamanho do papel pelas alças | feito e testado |
| Remover fundo por cor (tolerância, só o ligado à borda, contorno suave, prévia) | feito e testado. Não usa IA: serve para fundo liso, e o rótulo diz isso |
| Menu do botão direito na tela, Shift+F10 e tecla Menu (com as ferramentas de seleção) | feito e testado |

## Ferramentas
| Função | Situação |
|---|---|
| Lápis, balde com tolerância, borracha, conta-gotas | feito e testado |
| Borracha com o botão direito (troca a cor 1 pela 2) | feito e testado |
| Lupa (clique amplia, botão direito reduz) | feito e testado |
| Texto: fonte, tamanho, negrito, itálico, sublinhado, tachado, alinhamento, fundo, editável até confirmar | feito e testado; acento e Shift não foram testados com teclado de verdade, porque a ferramenta de teste não os envia (perde as mesmas letras num campo comum) |
| Texto com teclado de composição (chinês, japonês, coreano) e painel de emojis | feito, não testado de verdade: um campo escondido recebe o texto pronto (testado, junto com acento e Shift simulados), mas nenhum teclado desses foi usado |
| Pincel, 2 de caligrafia, spray, óleo, giz, marcador, lápis natural, aquarela | feito e testado (o visual é próprio, não cópia pixel a pixel) |
| Espessura (1 a 200 px) e opacidade | feito e testado |
| 23 formas do original, com 7 estilos de contorno e preenchimento | feito e testado |
| Shift para proporção, ajuste antes de confirmar | feito e testado |

## Cores
| Função | Situação |
|---|---|
| Cor 1 e 2, paleta, botão direito usa a cor 2 | feito e testado |
| Editar cores (HSV, RGB, hex) e 10 personalizadas | feito e testado |

## Camadas
| Função | Situação |
|---|---|
| Criar, apagar, duplicar, mesclar, mostrar/ocultar, reordenar, opacidade, miniatura, fundo | feito e testado (criar, duplicar e reordenar também na tela) |
| Reordenar arrastando | feito, não testado de verdade: só a troca de ordem do motor foi testada |

## Exibir
| Função | Situação |
|---|---|
| Zoom de 10 a 800%, Ctrl+roda, réguas, barra de status | feito e testado (Ctrl+roda não foi exercitado na tela) |
| Linhas de grade (a partir de 400%, onde cada pixel aparece) | feito e testado |
| Tela cheia | feito e testado |
| Mover a vista com o botão do meio, roda e barras | feito, não testado de verdade: só a conta de limites tem teste |
| Miniatura flutuante (arrastável, clique vai até o ponto) | feito e testado (abrir e acompanhar o desenho na tela; arrastar não foi exercitado) |
| Esconder a barra de ferramentas sozinha | ficou fora; a tela cheia (F11) cumpre o papel |

## Geral
| Função | Situação |
|---|---|
| Desfazer e refazer sem limite prático (só os blocos mudados; o excesso vai para um arquivo temporário) | feito e testado |
| Atalhos do original | feito; testados Ctrl+A, C, X, V, Z, Y, N, S, W, E, P, R, G, PgUp, F11, F12, setas, Enter e Esc |
| Tela Tema | feito e testado |

## Fora de propósito (IA ou nuvem)
Cocriador, Image Creator, apagar generativo, preenchimento generativo, adesivos por IA, remover
fundo por modelo e entrada com conta Microsoft.
