# Scanner — funções

Junta o que faz o "Scanner do Windows" (Windows Scan) com a parte de digitalizar do "Fax e Scanner".
Fala com o aparelho pelo WIA 2.0 do próprio Windows. Sem rede, sem telemetria, sem IA.

**Leia antes:** nenhum scanner de verdade foi usado para testar este app. Tudo que está como "feito e
testado" foi provado com um aparelho inventado (`SCANNER_TESTE`) e com testes automáticos. O que só um
aparelho real pode provar está marcado assim.

## Aparelho

| Função | Situação | Observação |
|---|---|---|
| Listar scanners, atualizar (F5), avisar quando não há nenhum | tela testada; busca pelo WIA **não testada de verdade** | Só procura com o app aberto ou quando você pede. Câmeras ficam de fora |
| Origem: mesa, alimentador, automática | tela testada; WIA **não testado de verdade** | Só aparecem as que o aparelho informa |
| Frente e verso | tela testada; WIA **não testado de verdade** | Só aparece se o aparelho disser que tem |
| Cor, tons de cinza, preto e branco | tela testada; WIA **não testado de verdade** | Só os valores que o aparelho aceita |
| Resolução | idem | Lista do aparelho; se ele aceita uma faixa, as resoluções de costume dentro dela |
| Brilho e contraste | idem | Só se o aparelho tiver |
| Tamanho do papel no alimentador | idem | Os que o aparelho informa; sem lista dele, A4, Carta, Ofício e A5 que couberem |
| Erros: sem papel, papel preso, tampa aberta, ocupado, desligado e outros | textos testados; códigos vindos do aparelho **não testados de verdade** | O que já tinha saído fica guardado |

## Digitalizar

| Função | Situação | Observação |
|---|---|---|
| Prévia da mesa em baixa resolução | feito e testado com o aparelho inventado | |
| Área com alças, desenhar arrastando, mover, teclado, área inteira | feito e testado com o aparelho inventado | Setas movem 5 mm (com Ctrl, 1 mm); Shift muda o tamanho |
| Digitalizar com progresso e cancelar | feito e testado com o aparelho inventado; WIA **não testado de verdade** | O objeto que recebe as folhas do WIA foi testado chamando-o direto, sem o serviço |
| Várias folhas pelo alimentador, até acabar | idem | |
| Imagem do aparelho: BMP de 1, 4, 8, 24 e 32 bits, de baixo para cima ou de cima para baixo, altura desconhecida | feito e testado | Medidas conferidas; arquivo cortado ou estragado vira aviso. Página de até 500 MB na memória |

## Páginas

| Função | Situação | Observação |
|---|---|---|
| Miniaturas, abrir, passar de página | feito e testado | Setas, PageUp/PageDown, Home, End |
| Zoom | feito e testado | Botões, Ctrl+roda, Ctrl+mais/menos/zero, clique duplo. A imagem grande tem até 2400 pontos no lado maior |
| Girar 90° | feito e testado | Ctrl+R, Ctrl+Shift+R |
| Recortar e voltar à folha toda | feito e testado | Ctrl+E; não perde a imagem original |
| Mudar a ordem: arrastar, botões, Ctrl+setas | feito e testado | |
| Apagar, desfazer, refazer | feito e testado | Del, Ctrl+Z, Ctrl+Y. Desfazer nunca some com folha recém-digitalizada |
| Adicionar mais páginas | feito e testado | Digitalizar de novo acrescenta no fim |
| Digitalizar de novo uma página | feito e testado com o aparelho inventado | No alimentador pede só uma folha |
| Páginas em arquivos, voltam se o app cair | feito e testado | Em `%APPDATA%\AppsLimpos\scanner\paginas` |

## Salvar

| Função | Situação | Observação |
|---|---|---|
| PDF com todas as páginas, no tamanho real da folha | feito e testado | Conferido com outro leitor. Qualidade 100 = sem perda; preto e branco com 1 bit por ponto |
| TIFF de várias páginas | feito e testado | Gravador próprio (LZW), conferido com outro leitor. Até 4 GB |
| PNG e JPEG, um por página, numerados | feito e testado | Com a resolução escrita no arquivo |
| Não passar por cima sem perguntar | feito e testado | Oferece substituir ou outro nome livre |
| Pasta escolhida, lembrada | feito; o seletor do Windows **não testado de verdade** | Sugestão: Imagens\Digitalizações, criada só ao salvar |
| Mostrar na pasta depois de salvar | feito, **não testado de verdade** | Abriria o Explorador na tela |
| Cancelar o salvamento | feito e testado | Nenhum arquivo fica pela metade |
| Avisar ao fechar com páginas não salvas | feito e testado | Salvar, guardar para depois ou descartar |
| Lembrar as últimas escolhas de cada aparelho | feito e testado | |

## Fora

| Função | Motivo |
|---|---|
| Fax | Fora do pedido |
| Imprimir | O original (Scanner do Windows) também não tem. Salve em PDF e imprima de lá |
| Salvar em BMP | PNG guarda o mesmo, sem perda, bem menor |
| Encaminhar por e-mail ou para pasta de rede (Fax e Scanner) | Mandaria dados para fora do computador |
| Botão "digitalizar" do aparelho abrir o app | Exigiria registrar o app no Windows |
| Digitalizar fotos separadas da mesa em arquivos separados | Não feito |
| Slides e negativos | Não feito: o app só usa mesa, alimentador e automática |

## Para testar sem aparelho

Com o app aberto pelo `palco`, `SCANNER_TESTE` = `mesa`, `alimentador`, `simples`, `vazio`, `erro`,
`erro:papel`, `erro:tampa`, `erro:ocupado` ou `erro:desligado`. `SCANNER_TESTE_FOLHAS` diz quantas
folhas há no alimentador. Fora do teste o aparelho inventado não existe.
