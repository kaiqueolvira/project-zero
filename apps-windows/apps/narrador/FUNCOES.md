# Narrador: funções do original e situação aqui

Lê os programas pelo UI Automation do Windows e fala com as vozes locais. Os comandos seguem o layout padrão do Windows 11.

- **testado**: coberto por teste automático com uma tela inventada, sem ler programas do dono.
- **feito, não testado de verdade**: escrito, mas nunca ligado neste PC, porque falaria e prenderia o teclado do dono.
- **não dá**: fica de fora, com o motivo.
- **não feito**: daria para fazer, mas ficou de fora desta versão.

| Função do original | Situação | Observação |
|---|---|---|
| Ligar e desligar (Win Ctrl Enter, Narrador Esc) | feito, não testado de verdade | Com este app aberto, o atalho é dele; fechado, abre o da Microsoft |
| Todos os comandos de teclado da lista do app | decisão de cada tecla testada; gancho não testado de verdade | Página Comandos, com busca |
| Tecla Narrador: Caps Lock, Insert, travar, dois toques, passar a próxima tecla | feito, não testado de verdade | |
| Aprender as teclas | testado; gancho não testado de verdade | |
| Navegar por item, títulos, links, marcos, tabelas, campos e texto | testado com a tela inventada | |
| Ler em programas de verdade | caminho testado só em uma janela própria, fora da tela | Cada programa expõe o que quer; navegadores e Office não foram testados |
| Texto por letra, palavra, linha, frase, parágrafo e página; formatação; seleção | testado; programas não testados de verdade | |
| Leitura contínua | testado; som não testado de verdade | |
| Tabelas: células, cabeçalhos, linha, coluna, posição | testado com a tela inventada | |
| Varredura: letras, setas, liga sozinha na web e sai em campo de texto | testado; páginas não testadas de verdade | |
| Listas de links, títulos e marcos; localizar | testado; ir ao item em programas não testado de verdade | |
| Nível de detalhe de 1 a 5, pontuação, maiúsculas, contexto | testado | |
| Voz, velocidade, tom e volume | feito; som não testado de verdade | |
| Dizer o que é digitado | testado; teclado não testado de verdade | Em campo de senha diz só "asterisco" |
| Contorno no item, ler sob o mouse, cortina | feito, não testado de verdade | |
| Guiar a Lupa | formato do aviso testado; uso não testado de verdade | Só com a Lupa destes apps |
| Anunciar avisos dos programas | canal novo testado com uma janela própria; programas não testados de verdade | Regiões vivas, alertas e notificações do UI Automation |
| Histórico, repetir e copiar a última fala | testado; copiar não testado de verdade | |
| Resumo da página | testado | Só contagens |
| Braille na tela | testado | Seis pontos, português grau 1. Sinal sem tradução aparece como célula cheia |
| Linha braille ligada ao computador | texto, cortes e botões testados com um aparelho inventado; aparelho não testado de verdade | Só o padrão HID, sem driver. Mostra a última fala; os botões rolam, andam e acionam. Escrever pelas teclas braille: não feito |
| Abrir depois de entrar no Windows | feito, não testado de verdade | |
| Vozes naturais | não dá | O Windows só as entrega ao Narrador dele |
| Baixar o volume de outros programas ao falar | não dá | Mudaria a mistura de som do dono sem um jeito seguro de desfazer |
| Descrever imagens, enviar comentários | não dá | Usam a internet e IA |
| Gestos de toque, telas seguras, janelas de administrador | não dá | O Windows só libera para programa assinado com UIAccess: ver `UIACCESS.md` |
| Layout antigo do teclado | decisão de cada tecla testada; gancho não testado de verdade | Fica de fora "ir para a célula número" |
| Colunas na lista do Outlook | testado com a tela inventada; Outlook não testado de verdade | |
| Ir para a anotação ou o comentário; dizer comentário, revisão e erro de ortografia na formatação | testado com a tela inventada; Office não testado de verdade | Depende do que o programa conta |
| Modo de desenvolvedor | desenho testado em uma imagem; tela não testada de verdade | Itens sem nome aparecem em vermelho |

O texto de campos de senha não é pedido ao programa, nem falado, nem guardado. O histórico fica só na memória.
