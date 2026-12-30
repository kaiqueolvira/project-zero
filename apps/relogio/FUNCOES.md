# Relógio: funções do original e situação aqui

- **testado**: coberto por teste automático com dados inventados, ou usado na área de trabalho escondida.
- **feito, não testado de verdade**: está escrito, mas o teste não pode exercitar, com o motivo.
- **não dá** / **não feito**: fica de fora, com o motivo.

| Função do original | Situação | Observação |
|---|---|---|
| Alarmes: hora, nome, dias, som, ligar e desligar | contas testadas | |
| Soneca por alarme (5 a 60 min, ou sem) | testado | |
| Dois avisos ao mesmo tempo | testado | Tocam um depois do outro |
| Notificação do Windows com Soneca e Ignorar | texto testado; aviso não testado de verdade | O teste não mostra avisos no PC do dono |
| Sons do Windows, ouvir antes de escolher | ordem testada; som não testado de verdade | O teste não toca som |
| Alarme com a janela fechada | feito, não testado de verdade nesta versão | O app fica na bandeja. Com o PC desligado ou suspenso, nada toca |
| Temporizadores: vários, editar, repetir, miniatura, tela cheia | contas testadas; manter à frente não testado de verdade | |
| Cronômetro: voltas, mais rápida e mais lenta, copiar | testado; copiar não testado de verdade | |
| Contagens que continuam depois de fechar o app | testado | O original perde o temporizador |
| Foco: sessão com intervalos, pular, encerrar antes | testado | |
| Foco: meta, sequência, ontem, semana | testado | Inclui a virada da meia-noite |
| Foco: tarefas | testado | Lista local; o original usa o Microsoft To Do, que precisa de conta e internet |
| Foco: Spotify | não dá | Precisa de conta e internet |
| Relógio mundial: cidades, mapa com dia e noite, comparar horários | testado | |
| Nascer e pôr do sol | testado contra horários conhecidos | Calculado aqui, sem internet; erro de poucos minutos |
| Dados do Relógio anterior | testado | Formato antigo abre. Arquivo estragado vira cópia, em vez de sumir |
| Iniciar com o Windows | feito, não testado de verdade | O teste não muda o registro |
| Entrar com conta e sincronizar | não dá | Sem internet, de propósito |
