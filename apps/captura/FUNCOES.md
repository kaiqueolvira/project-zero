# Ferramenta de Captura: funções do original (Windows 11 24H2/25H2) e o que há aqui

Marcas: **feito e testado** (teste automático ou uso na área de trabalho escondida, sempre com tela, texto e
vídeo inventados), **feito, não testado de verdade** (com o motivo) e **não dá** (com o motivo).

Nos testes nada captura a tela real, grava som, prende teclas, imprime ou mexe na área de transferência.

## Captura
| Função | Situação | Observação |
|---|---|---|
| Retângulo, janela, tela inteira | feito, não testado de verdade | seleção e recorte testados com uma tela inventada; a leitura da tela real não é exercitada |
| Forma livre | feito e testado | fora do traço fica transparente; traço desenhado pelo próprio teste, não à mão |
| Atraso de 3, 5 e 10 segundos | feito, não testado de verdade | já existia; não foi repetido nesta rodada |
| Ajustar a seleção antes de confirmar | feito e testado | alças, Enter e tamanho na tela; "ajustar ao conteúdo" só pela conta |
| Contorno na captura (cor e espessura) | feito e testado | acompanha também a forma livre |
| Seletor de cor (HEX, RGB, HSL, lupa, copiar) | feito e testado | |
| Extrair texto direto da tela | feito e testado | leitura feita no computador |
| Win+Shift+S, Win+Shift+R e PrtSc | feito, não testado de verdade | a decisão de cada tecla e a abertura direto na seleção foram testadas; o gancho de teclado do Windows não foi ligado |
| Esperar escondido e iniciar com o Windows | feito, não testado de verdade | desligado por padrão; o teste não pode gravar no registro |
| Captura perfeita com IA | não dá | sem IA generativa; no lugar, "ajustar ao conteúdo" encolhe a seleção até o que não é fundo |

## Edição
| Função | Situação | Observação |
|---|---|---|
| Caneta, marca-texto, borracha, cortar, desfazer e refazer | feito e testado | refazer só foi visto habilitar |
| Seta, linha, retângulo e elipse, com contorno, preenchimento e opacidade | feito e testado | |
| Emojis | feito e testado | 48 emojis coloridos da fonte do Windows |
| Texto | feito e testado | |
| Mover, redimensionar e apagar uma anotação | feito e testado | |
| Régua e transferidor | feito e testado | giram pela roda; a caneta corre pela beirada |
| Zoom e ajustar à janela | feito, não testado de verdade | já existia; os botões + e - somem abaixo de 1130 px e ficam Ctrl+= e Ctrl+- |
| Editar no Paint | feito, não testado de verdade | abre o Paint irmão ou, sem ele, o do Windows; o teste não abre programas |

## Texto na imagem
| Função | Situação | Observação |
|---|---|---|
| Ler o texto e escolher um trecho | feito e testado | usa os idiomas de leitura instalados no Windows |
| Copiar tudo, trecho ou tabela | feito e testado | colar no Excel não foi testado |
| Tampar e-mails e telefones | feito e testado | tarja preta gravada nos pontos da imagem; confira sempre, porque a leitura pode deixar passar algum |
| Tampar o trecho escolhido | feito, não testado de verdade | usa a mesma tarja; o botão não foi clicado |

## Gravação de tela
| Função | Situação | Observação |
|---|---|---|
| Gravar uma área, em MP4 | feito e testado | com quadros inventados; a tela real não foi gravada |
| Gravar uma janela, que é seguida quando se move | feito e testado | o modo comum (a janela se desenha) foi testado com uma janela inventada em movimento. Antes dele o app tenta a captura por janela do Windows, que pega também o que sai da placa de vídeo; essa parte NÃO foi provada, porque o Windows a recusa na área de trabalho escondida dos testes. Se ela falhar, volta ao modo comum |
| Som do computador, microfone e pausa | feito, não testado de verdade | já existia; o teste não grava som |
| Incluir ou não o ponteiro | feito, não testado de verdade | depende da tela real |
| Aparar | feito e testado | sem recodificar quando só o fim é cortado; senão recodifica para cortar no ponto exato |
| Exportar GIF, até 30 s, com fps e qualidade | feito e testado | |
| Editar no Clipchamp | não dá | serviço em nuvem da Microsoft |

## Arquivo
| Função | Situação | Observação |
|---|---|---|
| Abrir imagem (Ctrl+O) | feito, não testado de verdade | abrir por argumento foi testado; a janela "Abrir" do Windows não aparece no teste |
| Arrastar um arquivo do Explorer | feito, não testado de verdade | depende do Explorer |
| Salvar como PNG ou JPEG | feito e testado | a janela "Salvar" do Windows não aparece no teste |
| Copiar | feito, não testado de verdade | no teste a cópia vai para um arquivo |
| Imprimir | feito, não testado de verdade | só a conta de encaixe na página foi testada |
| Compartilhar e "Abrir com" | feito, não testado de verdade | são painéis do Windows |
| Busca visual e envio à nuvem | não dá | sem rede |

## Configurações
| Função | Situação | Observação |
|---|---|---|
| Copiar automaticamente | feito e testado | |
| Salvar capturas e gravações automaticamente | feito e testado | |
| Escolher a pasta de destino | feito, não testado de verdade | a janela do Windows não aparece no teste |
| Perguntar antes de descartar, com "Salvar antes" | feito e testado | |
| Várias janelas | feito e testado | |
| Tema | feito, não testado de verdade | já existia; os prints foram vistos no Mocha e no Latte |
