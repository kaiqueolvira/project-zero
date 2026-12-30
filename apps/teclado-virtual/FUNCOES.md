# Teclado Virtual: funções do osk.exe

"Testado" aqui quer dizer: visto no app compilado, numa área de trabalho escondida e em modo de
teste, ou coberto por teste automático (quando for só isso, está escrito). Em modo de teste nenhuma
tecla é enviada: a barra mostra os códigos que seriam enviados.

## Feito e testado
- Desenho ANSI e ABNT2 (com ç, AltGr e teclas mortas), com os nomes vindos do layout do Windows.
  ISO: só teste automático do desenho.
- Shift, Ctrl, Alt, AltGr e Win grudam até a próxima tecla (Ctrl, AltGr e Win só em teste automático).
- Fn vira F1 a F12.
- Teclado numérico opcional.
- Painel Nav.
- Mover para cima e para baixo.
- Encaixar: a janela ocupa a largura toda e volta ao normal.
- Passar o mouse: escolhe a tecla depois da espera, com barra de progresso. No teste o aviso de
  "mouse saiu" é ignorado, então cancelar ao sair não foi visto.
- Varredura por linha e depois por tecla, disparada com a barra de espaço na própria janela.
- Previsão: dicionário pequeno em português mais palavras escritas neste teclado. Guarda só em
  campo de texto comum; em senha ou na dúvida, nada é sugerido nem gravado. Dá para desligar
  e apagar.
- Painel de emojis com busca em português, e teclados de toque, de uma mão e dividido (os desenhos
  têm teste automático; os emojis foram vistos na tela).
- Opções e tela de Tema. Legível em 720 px, com e sem o numérico.

## Feito, não testado de verdade
- Digitar em outros programas (`SendInput`), inclusive aceitar uma sugestão, e não roubar o foco deles.
- Reconhecer campo de senha em programas reais (UI Automation): em teste a resposta é simulada.
- Acompanhar o layout da janela da frente, as luzes de Caps/Num/Scroll e o teclado físico.
- Repetição ao segurar a tecla: os tempos têm teste; segurar de verdade, não.
- Reserva do espaço ao encaixar (AppBar) e transparência do Esmaecer: o botão muda, o efeito não foi visto.
- Som ao clicar: travado em teste.
- Tecla de disparo da varredura com outro programa na frente (gancho global): travado em teste.
- Abrir com o Windows e reabrir como administrador: mexem no registro e no UAC.
- Varredura por controle de jogo (XInput), com botão à escolha: a leitura dos botões tem teste; nenhum controle de verdade foi usado.

## Não dá, ou ficou de fora
- Tela de bloqueio e janela do UAC: o Windows exige programa assinado, instalado em pasta protegida
  e com `uiAccess`.
- Digitar em programas abertos como administrador sem também abrir o teclado como administrador.
