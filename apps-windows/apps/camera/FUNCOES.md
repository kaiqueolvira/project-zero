# Câmera: funções do original (Windows 11 24H2/25H2) e o que há aqui

Marcas: **feito e testado** (teste automático ou uso na área de trabalho escondida),
**feito, não testado de verdade** (com o motivo) e **não dá** (com o motivo).

Todos os testes usam uma câmera e um microfone **de mentira** (quadros, vídeo e som inventados).
Em teste (`APPS_TESTE` ou `cargo test`) o app não lista nem abre aparelho de verdade; há um teste
só para essa trava. Por isso, tudo que depende do aparelho real está marcado assim.

## Foto
| Função | Situação | Observação |
|---|---|---|
| Tirar foto (botão, Espaço, Enter) | feito e testado | JPEG, com clarão e miniatura |
| Fotos em sequência (segurar o botão ou o Espaço) | feito e testado | até 8 por segundo, no máximo 100 |
| Temporizador 2, 5 e 10 s | feito e testado | contagem na tela |
| Temporizador que repete | feito e testado | para ao apertar o disparo de novo |
| HDR | feito e testado com câmera de mentira | funde três exposições, alinhadas, com uma só curva de tons para a foto toda (sem halo em volta de borda forte), e trata o que se mexeu entre elas (pode sobrar uma marca leve dentro do objeto); se a câmera não deixa mudar a exposição, as configurações dizem o motivo |
| Qualidade da foto | feito, não testado de verdade | tamanhos que a câmera informa; a montagem da lista tem teste, a troca não foi exercitada |
| Tamanho por proporção (da câmera, 16:9, 4:3, 3:2, 1:1) | feito e testado | corte no centro |
| Panorama | feito e testado com cena de mentira | alinhamento por correlação, sem IA; com câmera na mão, paralaxe e gente andando podem deixar emendas |

## Vídeo
| Função | Situação | Observação |
|---|---|---|
| Gravar MP4 (H.264 e AAC) | feito e testado | |
| Pausar e continuar | feito e testado | a pausa sai do arquivo; os tempos de imagem e som são conferidos no MP4 pronto |
| Foto durante a gravação | feito e testado | |
| Lapso de tempo (1 s a 5 min) | feito e testado | vídeo a 30 quadros por segundo, sem som |
| Qualidade do vídeo | feito, não testado de verdade | igual à da foto |
| Escolher o microfone, ou gravar sem som | feito, não testado de verdade | nenhum microfone real foi aberto |
| Estabilização digital | feito e testado (conta) | só compensa o balanço para os lados e para cima e baixo; corta 6% das bordas |
| Câmera lenta | não dá | depende de sensor de alta velocidade, que a webcam comum não informa |

## Câmera e modo profissional
| Função | Situação | Observação |
|---|---|---|
| Trocar de câmera | feito e testado com duas câmeras de mentira | |
| Zoom de 1× a 5× | digital: feito e testado; do aparelho: feito, não testado de verdade | vale também na foto e no vídeo |
| Exposição, ISO, foco, balanço de branco, brilho, contraste, saturação, nitidez e outros | feito, não testado de verdade no aparelho | só aparece o que a câmera informa, com a faixa dela; tela, limites e memória testados com a câmera de mentira |
| Automático por ajuste e voltar ao padrão | idem | o que foi mudado é devolvido ao fechar a câmera |
| Redução de cintilação (50/60 Hz) | feito, não testado de verdade no aparelho | se a câmera não informa, as configurações dizem isso |
| Espelhar a prévia | feito e testado | o arquivo nunca sai espelhado |
| Grade: terços, proporção áurea, mira, quadrado | feito e testado | |
| Soltar a câmera ao minimizar | feito e testado (parte da captura); o gesto de minimizar não foi exercitado | uma gravação em andamento não é cortada |
| Avisos: sem câmera, em uso, bloqueada, falha | feito e testado com situações simuladas | |

## Documento, quadro e códigos
| Função | Situação | Observação |
|---|---|---|
| Achar as bordas do papel ou do quadro | feito e testado com folha desenhada | visão clássica, sem IA; fundo claro ou muito carregado pode exigir o ajuste à mão |
| Ajustar os quatro cantos | feito e testado | arrastando ou com as setas |
| Corrigir a perspectiva, girar, filtros (original, cor, preto, quadro) | feito e testado | |
| PDF de várias páginas | feito e testado | aberto também pelo pdftoppm, um leitor de fora; páginas não salvas viram PDF ao sair |
| QR | feito e testado | links só abrem com clique |
| Código de barras: EAN-13, EAN-8, UPC-A, Code 128 | feito e testado | em códigos desenhados, vários tamanhos e sentidos |

## Rolo e ajustes
| Função | Situação | Observação |
|---|---|---|
| Rolo da Câmera (foto, vídeo e PDF, tira de miniaturas) | feito e testado | vídeo mostra o primeiro quadro e toca no app padrão |
| Apagar para a Lixeira | feito, não testado de verdade | em teste o arquivo só vai para uma pasta de teste, para não mexer na Lixeira do dono |
| Abrir no app padrão, mostrar na pasta | feito, não testado de verdade | o teste não pode abrir outros programas |
| Escolher a pasta de destino, voltar à padrão | troca de pasta: feito e testado; a janela de escolha do Windows não foi aberta em teste | |
| Ao abrir: manter os últimos ajustes ou começar do padrão | feito e testado | ajustes da versão antiga continuam abrindo |

## Fora
| Função | Situação |
|---|---|
| Efeitos de estúdio (desfocar fundo, contato visual, enquadramento automático) | não dá: usam IA, fora do propósito deste app |

## Atalhos
Espaço ou Enter dispara (segurar faz a sequência); 1 a 7 trocam o modo (foto, vídeo, códigos,
documento, quadro, panorama, lapso); `+`, `-` e `0` cuidam do zoom; `G` liga a grade; `P` pausa o
vídeo; no rolo, setas, Enter, Delete e Esc.
