# Tela sem Fio: o que faz

Situações: **feito e testado** (teste automático ou visto no palco, com um aparelho de mentira) · **feito, não testado de verdade** · **não dá**.

**Receber a tela de um aparelho de verdade ainda não foi provado.** O Windows deixou este tipo de programa criar a sessão
de recepção, mas ligar a recepção (`Start`) só acontece no clique da pessoa e nunca foi feito em teste. O Windows pode
negar nessa hora; se negar, o app mostra o motivo e continua desligado.

| Função | Situação | Observação |
|---|---|---|
| Dizer se o PC suporta | feito, não testado de verdade | A leitura do Windows foi provada à parte neste PC: suporta Miracast |
| Ligar e desligar a recepção | feito, não testado de verdade | Abre sempre desligado; só liga no clique; fechar a janela desliga |
| PIN em toda conexão | feito, não testado de verdade | Até de aparelho que já conectou. Se o Windows não aceitar a exigência, a recepção não liga |
| Recusar conexão sem PIN | feito, não testado de verdade | A regra do PIN tem teste automático |
| Mostrar a imagem recebida | feito, não testado de verdade | Até 1920 × 1080 |
| Som, com volume | feito, não testado de verdade | |
| Tela cheia | feito, não testado de verdade | F11 ou dois cliques; Esc sai |
| Um aparelho por vez | feito, não testado de verdade | Um segundo aparelho é recusado |
| Mandar teclado e mouse para o aparelho | não feito | Só mostra a tela |
| Vídeo protegido (DRM) | não dá | Serviços de filme bloqueiam a transmissão ou mandam tela preta |
| iPhone e iPad | não dá | Usam AirPlay, que não é Miracast |

## O que muda no Windows
Só enquanto a recepção está ligada: o receptor do Windows passa a exigir PIN sempre. Ao desligar ou fechar, os ajustes
de antes voltam. Se o programa for encerrado à força, a exigência de PIN pode ficar valendo. O app não mexe em rede,
firewall nem recursos opcionais do Windows; se o firewall perguntar algo, quem responde é você.

Nada é gravado: nem imagem, nem som, nem nome de aparelho.
