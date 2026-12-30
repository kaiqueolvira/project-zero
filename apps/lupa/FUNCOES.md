# Lupa: funções do original e situação aqui

Usa a Magnification API do Windows (a mesma família do original), UI Automation para foco e cursor, e as vozes instaladas.

- **feito e testado**: coberto por teste automático ou visto na tela escondida.
- **feito, não testado de verdade**: está escrito, mas nunca foi executado neste PC, para não ampliar a tela, tocar som nem prender o teclado do dono.
- **não dá**: fica de fora, com o motivo.

| Função do original | Situação | Observação |
|---|---|---|
| Tela cheia, lente e encaixada | feito, não testado de verdade | As contas de posição, borda e tamanho são testadas; a ampliação nunca foi ligada |
| Zoom de 100% a 1600%, incremento de 5% a 400% | contas testadas; ampliar não testado de verdade | |
| Win +, Win -, Win Esc, Ctrl Alt roda, Ctrl Alt setas, Ctrl Alt F/D/L/M/I/Espaço, Ctrl Alt - | decisão testada; gancho não testado de verdade | |
| Lente: largura e altura, Shift Alt setas, Ctrl Alt R | idem | |
| Encaixada: borda e tamanho, arrastar a divisa | feito, não testado de verdade | Só no monitor principal |
| Inverter cores | feito, não testado de verdade | |
| Suavizar bordas | feito, não testado de verdade | Usa uma função do Windows sem documentação; se ela sumir, a Lupa segue sem suavizar |
| Seguir mouse, foco, cursor de texto (na borda ou no centro) | contas testadas; seguir não testado de verdade | |
| Seguir o cursor do Narrador | feito, não testado de verdade | Com o Narrador destes apps. O da Microsoft não avisa outros programas |
| Ler, pausar, frase anterior e próxima, ler do ponteiro | divisão do texto testada; som não testado de verdade | Vozes locais |
| Contorno na palavra lida | feito, não testado de verdade | |
| Voz, velocidade, tecla modificadora | feito e testado (opções) | |
| Barra da Lupa | vista na tela escondida; botões não testados de verdade | |
| Abrir depois de entrar no Windows | feito, não testado de verdade | Escreve em HKCU, só quando a pessoa liga |
| Iniciar antes de entrar no Windows | não dá | Pede registro de tecnologia assistiva, assinatura e administrador |
| Ampliar telas seguras (UAC, bloqueio) e toque ou caneta na área ampliada | não dá | O Windows só libera para programa assinado com UIAccess: ver `UIACCESS.md` |
| Atalhos com uma janela de administrador na frente | não dá | Mesmo motivo |
| Gestos de toque | não dá | Mesmo motivo |

Ao fechar, a tela volta ao normal antes de o programa sair.
