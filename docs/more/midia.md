# Mídia (equivale ao Stream)

**137 funções do original: 129 existem, 0 em parte, 0 faltam, 0 são 2ª fase, 0 inviáveis e 8 de IA ficam para depois, por decisão do dono.** Das que cabem numa máquina só, 100% estão prontas.

Teste: `node tests/more/midia.mjs` · último resultado: **40/40 comandos, 2/2 partes**.

`[x]` existe, com teste do efeito · `[~]` em parte · `[ ]` falta · `2ª fase` só faz sentido em rede · `inviável` com motivo · `IA, depois` fora por decisão do dono
As provas no código e no teste estão em `auditoria/midia.tsv`.

## Página inicial
- [x] Enviar vídeo e áudio [1]
- [x] Arrastar arquivos do Windows para enviar [1]
- [x] Ver os vídeos em grade com miniatura [2]
- [x] Filtrar a lista de vídeos [2]
- [x] Continuar assistindo [3]
- [x] Vídeos recomendados [3]
- [x] Curtir vídeo e ver os curtidos [3]
- [x] Buscar vídeo pelo nome [2]
- [x] Baixar o vídeo [4]
- [x] Excluir vídeo [5]
- [x] Restaurar vídeo da lixeira [5]
- [x] Esvaziar a lixeira [5]

## Player
- [x] Tocar e pausar [6]
- [x] Voltar 10 segundos [6]
- [x] Avançar 10 segundos [6]
- [x] Barra do tempo [6]
- [x] Velocidade de reprodução [7]
- [x] Volume e mudo [6]
- [x] Tela cheia [6]
- [x] Retomar de onde parou [3]
- [x] Janela flutuante (picture-in-picture) [8]
- [x] Abrir o player em janela separada [6]
- [x] Escolher a qualidade da imagem [6]
- [x] Supressão de ruído [9]
- [x] Escolher faixa de áudio ou audiodescrição [10]
- [x] Adicionar faixa de áudio em outro idioma [10]
- [x] Relatar problema do player [6]
- [x] Abrir o vídeo no navegador [6]

## Atalhos
- [x] Espaço, Enter ou Alt+K: tocar e pausar [6]
- [x] Alt+J e Alt+L: voltar e avançar 10 s [6]
- [x] Alt+C: ligar legendas [6]
- [x] F ou Alt+Enter: tela cheia [11]
- [x] Setas para os lados: pular na linha do tempo [11]
- [x] Setas para cima e para baixo: volume [6]
- [x] M ou Alt+M: mudo [11]
- [x] 0 a 9: ir para uma porcentagem do vídeo [11]
- [x] Alt+X e Alt+Z: mudar a velocidade [6]
- [x] Alt+P: janela flutuante [8]
- [x] Alt+H: trocar a faixa de áudio [8]
- [x] Alt+A: supressão de ruído [8]
- [x] Alt+O: abrir no navegador [6]
- [x] Esc: fechar menus do player [6]

## Transcrição e legendas
- [x] Ligar e desligar legendas [6]
- [x] Mudar tamanho, cor e transparência das legendas [6]
- IA, depois Gerar legendas da fala: fora por decisão do dono em 22/12/2026: ele cuida da IA depois. BAIXAR: modelo de fala para texto (ex.: Whisper). O modelo local atual só lê texto [12]
- [x] Enviar legenda em arquivo [12]
- [x] Ter legendas em vários idiomas [12]
- [x] Escolher o idioma da legenda [12]
- IA, depois Traduzir a transcrição: tradução é IA: fora por decisão do dono [13]
- [x] Baixar a transcrição em VTT [12]
- [x] Baixar a transcrição em Word [14]
- [x] Excluir a transcrição [12]
- [x] Corrigir o texto da transcrição [12]
- [x] Clicar na fala e ir ao ponto do vídeo [12]
- [x] Transcrição acompanha o vídeo [6]
- [x] Buscar na transcrição [7]
- [x] Esconder legendas e transcrição dos espectadores [6]

## Capítulos
- [x] Criar capítulo [15]
- [x] Mudar título e tempo do capítulo [15]
- [x] Excluir capítulo [15]
- [x] Gerar capítulos com IA [15]
- [x] Marcas dos capítulos na linha do tempo [15]
- [x] Buscar nos capítulos [15]
- [x] Copiar a lista de capítulos [15]
- [x] Copiar link de um capítulo [15]

## Comentários
- [x] Comentar com o tempo do vídeo [16]
- [x] Mencionar pessoas [16]
- [x] Curtir comentário [16]

## Interatividade
- [x] Balão de texto sobre o vídeo [17]
- [x] Balão com link [17]
- [x] Arrastar o balão para o lugar [17]
- [x] Escolher início e fim do balão [17]
- [x] Usar o ponto atual do vídeo como tempo [17]
- [x] Mudar a cor do balão [17]
- [x] Marcas de interação na linha do tempo [17]
- [x] Ver a prévia da interação [17]
- [x] Editar e excluir interação [17]
- [x] Formulário num ponto do vídeo [17]
- [x] Deixar pular o formulário e continuar [17]
- [x] Ver respostas de quem assistiu [17]

## Listas de reprodução
- [x] Criar lista [18]
- [x] Adicionar vídeo à lista [18]
- [x] Tirar vídeo da lista [19]
- [x] Reordenar a lista [19]
- [x] Renomear a lista [19]
- [x] Excluir a lista [19]
- [x] Descrição da lista [18]
- [x] Mudar o título do vídeo dentro da lista [19]
- [x] Tocar os vídeos em sequência [18]
- [x] Buscar lista [20]
- [x] Favoritar lista [20]
- [x] Compartilhar lista [19]

## Configurações do vídeo
- [x] Mudar título e descrição [1]
- [x] Miniatura a partir de um quadro [21]
- [x] Miniatura a partir de uma imagem [21]
- [x] Mostrar ou esconder a miniatura [22]
- [x] Mostrar ou esconder a transcrição [22]
- [x] Mostrar ou esconder os capítulos [22]
- [x] Mostrar ou esconder a interatividade [22]
- [x] Mostrar ou esconder os comentários [22]
- [x] Mostrar ou esconder as análises [22]
- [x] Ligar ou desligar reações [22]
- [x] Deixar a supressão de ruído ligada por padrão [9]

## Cortar
- [x] Cortar início e fim [23]
- [x] Tirar um trecho do meio [23]
- [x] Ver a prévia do corte [23]
- [x] Desfazer cortes e voltar ao original [23]
- [x] Transcrição e capítulos se ajustam ao corte [23]

## Gravação
- [x] Gravar a tela [24]
- [x] Gravar a câmera [25]
- [x] Gravar tela e câmera juntas [24]
- [x] Gravar só áudio [24]
- [x] Pausar e retomar a gravação [24]
- [x] Escolher câmera e microfone [25]
- [x] Rever, refazer ou guardar a gravação [25]
- [x] Trocar a posição da câmera sobre a tela [2]
- IA, depois Desfocar ou trocar o fundo da câmera: fora por decisão do dono em 22/12/2026: ele cuida da IA depois. BAIXAR: modelo de recorte de pessoa. Sem ele não há como separar a pessoa do fundo [24]
- [x] Desenhar durante a gravação [24]
- [x] Texto na gravação [24]
- [x] Adesivos na gravação [24]
- [x] Filtros de cor na câmera [24]
- [x] Moldura na câmera [24]
- [x] Quadro branco na gravação [24]
- [x] Teleprompter [24]

## Estatísticas
- [x] Total de visualizações [26]
- [x] Visualizações por período [26]
- [x] Gráfico de retenção [26]
- [x] Número de espectadores [26]

## IA
- [x] Resumir o vídeo [27]
- IA, depois Perguntar sobre o vídeo: fora por decisão do dono em 22/12/2026: ele cuida da IA depois. O modelo local consegue, a partir da transcrição [27]
- IA, depois Listar os assuntos do vídeo: fora por decisão do dono em 22/12/2026: ele cuida da IA depois. O modelo local consegue, a partir da transcrição [27]
- IA, depois Apontar perguntas em aberto e tarefas: fora por decisão do dono em 22/12/2026: ele cuida da IA depois. O modelo local consegue, a partir da transcrição [27]
- IA, depois Resposta com link para o ponto do vídeo: fora por decisão do dono em 22/12/2026: ele cuida da IA depois [28]
- IA, depois Perguntas prontas para escolher: fora por decisão do dono em 22/12/2026: ele cuida da IA depois [27]

## Compartilhar
- [x] Compartilhar o vídeo [29]
- [x] Link para o tempo atual [29]
- [x] Código para incorporar em site [30]

## Fontes
1. https://support.microsoft.com/en-au/office/learn-more-about-stream-on-sharepoint-cf4c10c8-5ed3-4229-9e2a-60d31b31575d
2. https://techcommunity.microsoft.com/blog/microsoft-clipchamp-blog/microsoft-stream-the-future-of-video-in-microsoft-365/3969156
3. https://learn.microsoft.com/en-us/clipchamp/homepage
4. https://support.microsoft.com/en-us/onedrive/download-files-and-folders-from-onedrive-or-sharepoint
5. https://support.microsoft.com/en-us/onedrive/restore-your-onedrive-files
6. https://support.microsoft.com/en-gb/office/play-video-and-audio-files-across-microsoft-365-75b1a0e3-4121-4ecd-aa80-85a6b9931f6d
7. https://techcommunity.microsoft.com/blog/microsoft-clipchamp-blog/playlists-offline-viewing-and-more-in-stream-on-sharepoint/3768894
8. https://support.microsoft.com/en-US/accessibility/clipchamp/use-a-screen-reader-to-navigate-microsoft-clipchamp-s-homepage-and-video-player
9. https://support.microsoft.com/en-us/clipchamp/stream-pages/using-noise-suppression-in-the-clipchamp-video-player
10. https://support.microsoft.com/en-us/office/using-alternative-audio-tracks-in-a-video-5430adae-902f-4a4e-9ba7-03a847022967
11. https://support.microsoft.com/en-gb/office/keyboard-shortcuts-in-microsoft-stream-19ef65cc-3eb5-400f-b972-d31d44092a9a
12. https://support.microsoft.com/en-us/clipchamp/stream-pages/view-edit-and-manage-video-transcripts-and-captions
13. https://support.microsoft.com/en-gb/office/pay-as-you-go-transcript-translations-in-stream-for-sharepoint-2e34ad1b-e213-47ed-a806-5cc0d88751de
14. https://techcommunity.microsoft.com/blog/streamblog/video-in-the-flow-of-work/3575626
15. https://support.microsoft.com/en-us/office/using-manual-chapters-with-videos-on-stream-on-sharepoint-8bbf61eb-c00b-42b5-a514-cce2e45eb6ea
16. https://support.microsoft.com/en-us/clipchamp/stream-pages/add-comments-to-a-video
17. https://support.microsoft.com/en-gb/office/interactivity-in-microsoft-stream-engage-your-audience-with-callouts-and-forms-c4bbb59e-2e34-4cd9-b707-a921037030f3
18. https://learn.microsoft.com/en-us/clipchamp/video-playlists-new
19. https://learn.microsoft.com/en-us/clipchamp/video-playlists-new-management
20. https://learn.microsoft.com/en-us/clipchamp/video-playlists-new-search-and-discovery
21. https://support.microsoft.com/en-us/clipchamp/stream-pages/include-a-custom-thumbnail-for-your-video-or-audio-file-in-the-clipchamp-video-player
22. https://support.microsoft.com/en-us/clipchamp/stream-pages/where-to-find-the-clipchamp-player-s-video-and-audio-settings
23. https://support.microsoft.com/en-au/office/how-to-trim-videos-in-microsoft-stream-c41f21f5-e803-4dbf-99a6-65452003a1ee
24. https://support.microsoft.com/en-us/clipchamp/stream-pages/microsoft-clipchamp-screen-recorder
25. https://support.microsoft.com/en-us/clipchamp/how-to-record-a-webcam-video
26. https://learn.microsoft.com/en-us/clipchamp/video-analytics-viewership-retention
27. https://support.microsoft.com/en-us/clipchamp/stream-pages/ask-questions-get-summaries-of-any-video-with-microsoft-copilot-in-the-clipchamp-player
28. https://support.microsoft.com/en-us/clipchamp/frequently-asked-questions-about-copilot-in-the-clipchamp-video-player
29. https://support.microsoft.com/en-us/clipchamp/stream-pages/share-a-video-or-audio-file-across-microsoft-365
30. https://support.microsoft.com/en-us/clipchamp/stream-pages/embedding-a-clipchamp-video-or-audio-file-in-third-party-sites

## Autoavaliação: 10,0
Nota pela paridade medida: função pronta vale 1, em parte vale meio, sobre o que cabe numa máquina só. A nota de antes desta auditoria não media isso.
