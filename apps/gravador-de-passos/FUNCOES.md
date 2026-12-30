# Gravador de Passos: funções

Comparado com o Gravador de Passos do Windows (`psr.exe`). "Testado" quer dizer: por teste automático
ou no palco (área de trabalho escondida), sempre com cliques e imagens **inventados**. O gancho do
mouse, a foto da tela e as perguntas a outros programas ficam desligados em teste, de propósito.

| Função do original | Situação | Observação |
|---|---|---|
| Iniciar, pausar, continuar, parar | feito e testado | Só grava depois de Iniciar |
| Tempo e contagem de passos | feito e testado | O tempo pausado não conta |
| Um passo por clique: esquerdo, direito, meio, duplo | regra testada; gancho não testado de verdade | |
| Roda do mouse | regra testada; gancho não testado de verdade | Rolagens seguidas no mesmo sentido viram um passo só |
| Arrastar | regra testada; gancho não testado de verdade | A imagem é a do começo, com o caminho desenhado até o fim |
| Imagem da tela em cada passo | feito, não testado de verdade | Em teste, a imagem é inventada |
| Realce do que foi clicado e ponteiro | feito e testado | Gravados na própria imagem |
| Descrição do que foi clicado | palavras testadas; UI Automation não testada de verdade | Nome e tipo do controle, janela, programa e hora |
| Comentário durante a gravação, marcando uma área | feito e testado (com tela inventada) | Guarda só a parte marcada, não a tela toda. Marcar área pede mouse |
| Comentário em qualquer passo, depois | feito e testado | |
| Ligar e desligar as imagens | feito e testado | |
| Número de imagens (original: 25) | feito e testado | 25, 50, 100 ou 200 passos. Ao chegar, avisa e para de acompanhar; dá para aumentar e seguir. O original jogava fora as mais antigas |
| Escolher o arquivo de saída | feito, não testado de verdade | O diálogo do Windows não abre em teste |
| Rever os passos | feito e testado | Lista com miniaturas e imagem grande com zoom |
| Detalhes em texto no fim do relatório | feito e testado | Tabela com hora, programa, janela e ação |
| ZIP com o relatório | feito e testado | HTML e imagens JPEG, no lugar do `.mht` |
| Atalhos Alt+A, Alt+U, Alt+O e Alt+C | regra testada | Valem com a janela do app ativa, porque não há gancho de teclado |
| Enviar por e-mail | não feito | De propósito: nada sai do computador |
| Apresentação de slides | não feito | A imagem grande com as setas faz papel parecido |
| Opções de linha de comando (`/start`, `/gui 0`...) | não feito | Permitiam gravar sem a pessoa ver |
| Rodar como administrador para gravar programas elevados | não feito | O app nunca pede administrador |

## A mais que o original
| Função | Situação | Observação |
|---|---|---|
| Aviso sempre à vista | feito e testado no palco; ficar fora das fotos não testado de verdade | Sem fechar nem minimizar. Se não puder aparecer, a gravação não começa; se sumir, ela pausa |
| Escolher um monitor, só a janela ou todos | feito, não testado de verdade | Padrão: o monitor do clique. Mostra o contexto sem expor os outros monitores. "Só a janela" é ainda mais discreto |
| Sem imagem quando há senha, ou quando não dá para saber | regra testada; UI Automation não testada de verdade | O passo diz o motivo |
| Editar descrição, reordenar, apagar, desfazer e refazer | feito e testado | |
| Tapar com bloco cheio | feito e testado | Os pontos são trocados na imagem e ela é gravada de novo |
| Recortar | feito e testado | |
| HTML num arquivo só e PDF | feito e testado | O PDF só tem letras latinas; o resto sai como "?" |
| Recuperar gravação se o app cair | feito e testado | Pergunta ao abrir |
| Lembrar as opções | feito e testado | |

## O que é registrado e o que não é
- **Nunca:** teclado (não há gancho nem leitura de teclas) e conteúdo de campos (o valor nem é pedido ao
  programa). Em campo de texto fica só "campo de texto" e o rótulo ligado a ele, se houver.
- Textos soltos dentro de páginas e documentos também ficam sem nome, porque podem ser o que alguém
  escreveu. Botões, links, itens de lista, menus e guias têm o nome guardado: **esse nome pode ser
  particular** (o nome de um arquivo ou de um contato).
- **Senha:** antes de guardar a imagem, o app procura um campo de senha na janela clicada, na dona dela e
  na da frente. Achou, deu erro, ou demorou mais de 3 segundos: sem imagem. O clique seguinte ao de um
  campo de senha, na mesma janela, também fica sem imagem.
- **Limites disso:** só essas janelas são conferidas; outra janela à vista no mesmo monitor pode aparecer
  com o que tiver. Um programa que não informa os campos ao Windows (jogos, alguns programas antigos) não
  tem como ser conferido, e uma senha mostrada em texto comum não é reconhecida.
- **Não aparecem:** a área segura do Windows (o aviso de administrador, Ctrl+Alt+Del, a tela de bloqueio) e
  os cliques em programas abertos como administrador, que o Windows não entrega a um app comum. A janela
  deles, porém, pode sair na imagem se estiver à vista quando se clica em outra.
- Nome de usuário, nome do PC e pasta pessoal são trocados por `[usuário]`, `[PC]` e `%USERPROFILE%` nos textos
  automáticos. Do programa fica só o nome do arquivo. O que está escrito **dentro das imagens** e o nome
  completo da pessoa não são reconhecidos: por isso o aviso para conferir antes de salvar.
- Enquanto a gravação não é salva nem descartada, imagens e textos ficam em
  `%APPDATA%\AppsLimpos\gravador-de-passos\gravacoes`, sem criptografia, inclusive as versões de antes de tapar
  (é o que permite desfazer). São apagados ao sair, ao descartar ou ao começar outra; as versões antigas não
  vão para o arquivo salvo.

## Não provado
Só o uso real prova: o gancho do mouse e a saída dele, vários monitores com escalas diferentes, a resposta de
cada programa à UI Automation, o aviso fora das imagens, o tempo de cada clique num PC ocupado e o
diálogo de salvar.
