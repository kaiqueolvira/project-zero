# Mapa de Caracteres: o que faz

Situações: **feito e testado** (teste automático ou visto no palco) · **feito, não testado de verdade** · **não dá**.

| Função do original | Situação | Observação |
|---|---|---|
| Todas as fontes instaladas | feito e testado | Lista com filtro. Fontes antigas de mapa de bits (Fixedsys, Terminal) ficam fora: só as de contorno |
| Grade só com o que a fonte tem | feito e testado | Lê a tabela da própria fonte. Símbolos antigos (Wingdings) ficam na área de uso privado, como no original |
| Ampliar o caractere | feito e testado | Sempre grande ao lado |
| Selecionar vários e copiar | feito e testado | O campo de cópia foi testado; a área de transferência real, não |
| Nome do caractere em português | feito e testado | Mesma tabela do original (`getuname.dll`), no idioma do Windows. Acima de U+FFFF só os emojis do nosso Teclado Virtual têm nome |
| Ir para um código Unicode | feito e testado | `U+00E7`, `0xE7`, `&#231;`, `00E7` ou a própria letra |
| Procurar pelo nome | feito e testado | Sem acento e em qualquer ordem |
| Conjuntos de caracteres do Windows e do DOS | feito e testado | 8 do Windows, 3 do DOS e Unicode. Os conjuntos asiáticos ficaram fora |
| Agrupar por subintervalo Unicode | feito e testado | Cerca de 120 blocos, com nome em português |
| Tecla Alt+0 número | feito e testado | Também mostra HTML, UTF-8 e UTF-16; clique copia |
| Favoritos e recentes | feito e testado | Não existe no original |
| Arrastar o caractere para outro programa | não dá | A interface (Slint) não oferece arrastar para fora da janela; use copiar |
| Copiar com a fonte (RTF) | não dá por enquanto | Copia só o texto; escolha a fonte no outro programa |

Emojis aparecem em cor única: o desenho colorido depende da interface.

Atalhos: setas, Page Up/Down, Home/End, Enter ou espaço (selecionar), Ctrl+F (procurar), Ctrl+D (favoritar), Ctrl+Shift+C (copiar só este), Esc.

Sem internet. Dados: `%APPDATA%\AppsLimpos\mapa-caracteres\dados.json`.
