# Media Player: funções do original e situação aqui

Comparado com o Media Player do Windows 11 (24H2/25H2).

- **feito e testado**: testes automáticos e/ou conferido na tela, sempre com mídias inventadas.
- **feito, não testado de verdade**: pronto, mas falta provar no aparelho; o motivo está ao lado.
- **não dá** / **fora de propósito**: não existe aqui, com o motivo.

Nos testes nenhum som sai e nenhum dispositivo é aberto: as amostras são conferidas em memória e o relógio do som é simulado. O que depende de ouvir (estalos, atraso do dispositivo, qualidade percebida) ainda precisa de uma conferida de ouvido.

| Função do original | Situação | Observação |
|---|---|---|
| Biblioteca de músicas, álbuns, artistas e vídeos | feito e testado | |
| Tocar MP3, FLAC, WAV, M4A/AAC | feito e testado | FLAC e WAV conferidos amostra por amostra; MP3 e AAC, pela frequência e pela duração |
| Tocar WMA e ALAC | feito e testado | Pelo Media Foundation do Windows |
| Tocar OGG e Opus | feito, não testado de verdade | Dependem do que o Windows sabe abrir; não há como criar um arquivo desses aqui |
| Saída de som real | feito, não testado de verdade | A regra dos testes proíbe abrir o dispositivo |
| Escolher o dispositivo de saída; seguir o padrão do Windows | feito, não testado de verdade | Mesmo motivo |
| Velocidade de 0,25x a 2x sem mudar o tom, em música e vídeo | feito e testado | Medido pela frequência do som e pelos quadros mostrados |
| Equalizador de 10 faixas, predefinidos e pré-ganho | feito e testado | Ganho de cada faixa medido; folga automática e limitador para não estourar. Os números dos predefinidos são nossos: a Microsoft não publica os dela |
| Reprodução sem intervalo entre faixas | feito e testado | Entre músicas. Vídeo não emenda |
| Fila, embaralhar, repetir | feito e testado | |
| Reordenar fila e playlist | feito e testado | Arrastar pela alça, Alt+↑/↓ ou menu |
| Playlists: criar, renomear, excluir (com confirmação) | feito e testado | |
| Importar .m3u, .m3u8, .wpl, .zpl; exportar .m3u8 e .m3u | feito e testado | Endereços de internet dentro da lista são ignorados e avisados |
| Legendas .srt, .vtt, .ass, .ssa | feito e testado | A de mesmo nome abre sozinha; do ASS vale o texto e se fica em cima ou embaixo, não os efeitos |
| Legendas embutidas em MKV e MP4 | feito, testado com arquivos inventados | Só as de texto. As de imagem (PGS, VobSub) ficam de fora |
| Estilo da legenda (tamanho, cor, fundo) e ajuste de tempo | feito e testado | |
| Escolher a faixa de áudio do vídeo | feito e testado | Nos MP4 começa pela primeira faixa do arquivo (o Windows escolheria a última). MKV com várias faixas não foi testado |
| Proporção, zoom com arraste, girar, salvar imagem | feito e testado | Vídeo de celular gravado de lado já abre em pé |
| Continuar o vídeo de onde parou | feito e testado | Dá para desligar em Configurações |
| Lembrar volume e mudo | feito e testado | |
| Miniplayer sempre à frente | feito e testado | O "sempre à frente" só tem efeito numa área de trabalho com outras janelas |
| Pular 10 s para trás e 30 s para a frente | feito e testado | |
| Atalhos | feito e testado em parte | Espaço, Ctrl+P/F/B/H/T/O, setas, M, F8 a F11, Ctrl+Shift+, . N M C J K, Ctrl+E/R/S |
| Tela inteira | feito e testado | |
| Teclas de mídia e painel do Windows | feito, não testado de novo | Já existia; nos testes fica desligado |
| Editar título, artista, álbum, gênero, ano, faixa e capa | feito e testado | Grava numa cópia, confere e só então troca. WMA não: a biblioteca usada não escreve nele |
| Propriedades do arquivo | feito e testado | |
| Ordenar e filtrar (título, artista, álbum, adição, gênero, duração) | feito e testado | |
| Mostrar na pasta | feito, não testado de verdade | Abriria o Explorador no computador do dono |
| Tirar da biblioteca e trazer de volta | feito, testado em parte | O arquivo nunca é apagado |
| CD de áudio: listar, tocar e copiar (AAC, FLAC, ALAC, WMA, WAV) | feito, não testado de verdade | Este computador não tem leitor. Leitura do índice, som e cópia testados com um disco inventado |
| Nomes das faixas do CD pela internet | fora de propósito | O dono quis zero rede; álbum e artista são digitados |
| Transmitir para aparelho | feito, não testado de verdade | Usa o seletor do próprio Windows e só age no clique. Fala com a rede da casa; precisa de um aparelho para provar. Velocidade, equalizador e legendas não vão junto |
| Abrir endereço (URL) | fora de propósito | O dono quis zero rede |
| Baixar capas e informações da internet | fora de propósito | Mesmo motivo |
| Vídeos protegidos (DRM) | não dá | O Windows só libera a apps autorizados |
