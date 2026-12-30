# Video (equivale ao Clipchamp)

Teste: `node tests/more/video.mjs` · último resultado: **40/40 comandos, 4/4 partes**.
`[x]` feito e testado · `[ ]` não feito · `2ª fase` depende de rede.

## Linha do tempo
- [x] Várias faixas, arrastar, aparar, dividir, duplicar, fechar espaços, encaixe · [x] desfazer e refazer
- [x] Separar o som · [x] fundo de cor · [x] textos com animação · [x] legendas .srt e .vtt

## Imagem e som
- [x] Transições, filtros, brilho, aparecer, movimento, encaixe, espelhar, canto da tela, volume
- [x] Gravar câmera, tela e voz: testado só com aparelhos simulados, nunca com câmera ou microfone de verdade
- [ ] Mudar a velocidade sem mudar o tom da voz · [ ] tirar ruído · [ ] fundo verde

## Exportar
- [x] .mp4 (H.264 com som), .wav, .png de um quadro, .srt e .json, tudo no navegador, por WebCodecs
- Não usa FFmpeg (não está na máquina e nada foi baixado). Formatos que o Edge não abre não entram, como certos .avi e .mkv
- As mídias passam pela memória: vídeo de muitos minutos ou 4K pode ficar lento ou não caber

## IA local
- [x] Roteiro em frases, postas como textos na linha do tempo. Voz sintética e legenda automática não existem

## Autoavaliação: 7
Serve para vídeos curtos.
Com a máquina sobrecarregada, a gravação às vezes sai vazia: o app avisa e pede para gravar de novo, e o teste repete até 4 vezes.
