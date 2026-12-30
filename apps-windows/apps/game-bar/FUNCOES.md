# Game Bar: funções

Uma barra por cima do jogo com foto, gravação, som, desempenho e programas, sem conta, amigos, chat, loja, telemetria, rede ou IA.

"Testado" quer dizer: teste automático ou uso de verdade no palco (área de trabalho escondida), sempre com dados inventados. **Nenhum teste usou um jogo, a tela real, o microfone, o som ou os atalhos do computador.**

## O que o app nunca faz
Nada é injetado no jogo, a memória de outro programa nunca é lida e não há gancho dentro do jogo. Outro processo só é aberto com permissão de consulta básica (nome e ícone) e, no encerrar confirmado, com a de encerrar. O gancho de teclado do Win+G roda dentro da própria Game Bar e só existe com o atalho ligado. Regras de jogos on-line variam: confira as do seu.

## Barra e widgets
| Função | Situação | Observação |
|---|---|---|
| Barra no topo com relógio e botões | feito e testado | janela comum sempre visível; curta em telas estreitas |
| Abrir e fechar cada widget, estado lembrado | feito e testado | |
| Arrastar pelo título, posição lembrada, encaixe na tela | feito e testado | com um monitor; vários monitores e escalas só na conta |
| Fixar: continua na tela com a barra fechada | feito e testado | depois de reiniciar, volta quando a barra abrir |
| Clarear (30 a 100%) e deixar o clique passar | feito, não testado de verdade | a escolha e o estilo da janela foram testados; o efeito visual e o clique chegando ao jogo não aparecem no palco |
| Esc fecha a barra | feito e testado | |
| Escurecer a tela atrás; clicar no escuro fecha | feito, não testado de verdade | não é ligado em teste |
| Foco volta para o jogo ao fechar | feito, não testado de verdade | |
| Por cima de jogo em janela ou tela cheia sem bordas | feito, não testado de verdade | nenhum jogo foi aberto |
| Por cima de tela cheia exclusiva | não dá | exigiria entrar no jogo |

## Captura
| Função | Situação | Observação |
|---|---|---|
| Foto da janela do jogo ou da tela, em PNG | feito, não testado de verdade | nome, gravação e galeria testados com imagem desenhada; a captura do Windows (Windows.Graphics.Capture) não foi ligada |
| Gravar e parar, com tempo, em MP4 | feito e testado | com jogo inventado: arquivo, duração, cores e faixa de som conferidos; a janela real não foi gravada |
| Som do computador | feito, não testado de verdade | |
| Microfone, liga e desliga no meio | feito, não testado de verdade | começa sempre desligado e desliga sozinho no fim de cada gravação |
| 30 ou 60 quadros/s, qualidade, limite de tempo, ponteiro, pasta | feito, não testado de verdade | o limite de tempo e a conta da qualidade foram testados; a janela de escolher pasta não abre em teste |
| Indicador enquanto grava | feito e testado | não sai na foto nem no vídeo (isso não foi testado) |
| Guardar os últimos 30 s | feito e testado | com jogo inventado. Desligado por padrão; no máximo 40 s, em pedaços de 5 s no disco e o som na memória; salva entre 30 e 35 s |
| Gravar e guardar os 30 s ao mesmo tempo | ficou de fora | começar a gravar desliga a reserva, para não codificar duas vezes |
| Vídeo que muda de tamanho junto com a janela | não dá | o MP4 fica com o tamanho do começo; o que sobra é cortado |
| HDR | ficou de fora | a imagem sai em cores comuns |

## Som
| Função | Situação | Observação |
|---|---|---|
| Volume geral e mudo | feito, não testado de verdade | a tela foi testada com três programas inventados; o volume do computador não foi lido nem mudado |
| Volume e mudo por programa, com nome e ícone | feito, não testado de verdade | idem; sons do mesmo programa viram uma linha só |
| Mostrar a saída padrão | feito, não testado de verdade | |
| Trocar a saída padrão | não dá | o Windows não tem um jeito documentado; o botão abre a tela de som do Windows |

## Desempenho
| Função | Situação | Observação |
|---|---|---|
| CPU, GPU, VRAM e memória | feito e testado | contadores lidos deste computador; os números não foram comparados com os do Gerenciador de Tarefas |
| Gráfico dos últimos 60 s, com média e máximo | feito e testado | |
| FPS | feito, não testado de verdade | desligado até clicar em Medir. Conta os quadros que o Windows entrega da janela: é aproximado, não passa da taxa do monitor e cai se a imagem do jogo ficar parada |
| FPS interno do jogo, 1% mais baixo, latência | não dá | só entrando no jogo ou com rastreamento de administrador |

## Recursos
| Função | Situação | Observação |
|---|---|---|
| Programas por CPU, memória, GPU e disco | feito e testado | a lista vem pronta do Windows, sem abrir nenhum programa. "Disco" é tudo o que ele lê e grava, inclusive rede |
| Encerrar, só com confirmação | feito, não testado de verdade | a pergunta foi testada; nenhum programa foi encerrado. Peças do Windows e programas de outra sessão não têm o botão |

## Galeria
| Função | Situação | Observação |
|---|---|---|
| Fotos e vídeos com miniatura | feito e testado | os 60 mais novos |
| Abrir, mostrar na pasta | feito, não testado de verdade | nada é aberto em teste |
| Apagar, com confirmação | feito, não testado de verdade | vai para a Lixeira; em teste vai para uma pasta ao lado |

## Atalhos e início
| Função | Situação | Observação |
|---|---|---|
| Win+G abre e fecha a barra | feito, não testado de verdade | desligado por padrão; a decisão das teclas foi testada, o gancho nunca foi ligado |
| Win+Alt+PrtSc, R, M e G | feito, não testado de verdade | desligados por padrão |
| Iniciar com o Windows, escondida | feito, não testado de verdade | desligado por padrão; só com algum atalho ligado |
| Comando do controle (botão Xbox) | ficou de fora | |

## O que a original tem e esta não
Conta, amigos, chat, Procurar Grupo, conquistas, loja de widgets, Spotify e transmissão: pedem conta ou rede.
