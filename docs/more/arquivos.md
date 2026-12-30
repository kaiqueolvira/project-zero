# Arquivos (equivale ao OneDrive)

**149 funções do original: 132 existem, 0 em parte, 0 faltam, 0 são 2ª fase, 0 inviáveis e 17 de IA ficam para depois, por decisão do dono.** Das que cabem numa máquina só, 100% estão prontas.

Teste: `node tests/more/arquivos.mjs` · último resultado: **33/33 comandos, 2/2 partes**.

`[x]` existe, com teste do efeito · `[~]` em parte · `[ ]` falta · `2ª fase` só faz sentido em rede · `inviável` com motivo · `IA, depois` fora por decisão do dono
As provas no código e no teste estão em `auditoria/arquivos.tsv`.

## Navegação
- [x] Meus arquivos com pastas [1]
- [x] Início com arquivos recentes [1]
- [x] Favoritos [2]
- [x] Sugestões Para você [1]
- [x] Arquivos por reunião [1]
- [x] Arquivos por pessoa [1]
- [x] Compartilhados comigo [3]
- [x] Bibliotecas da equipe [4]
- [x] Atalho para pasta compartilhada [5]
- [x] Visão Mídia (só fotos, vídeos e áudios) [6]

## Novo e enviar
- [x] Nova pasta [7]
- [x] Novo documento Word [7]
- [x] Nova planilha Excel [7]
- [x] Nova apresentação PowerPoint [7]
- [x] Criar a partir de modelo [6]
- [x] Enviar arquivos [8]
- [x] Enviar pasta inteira [8]
- [x] Arrastar do Windows para enviar [8]
- [x] Arquivo repetido: substituir [9]
- [x] Arquivo repetido: ficar com os dois [9]
- [x] Pedir arquivos a outras pessoas [10]

## Visões
- [x] Visão em lista [11]
- [x] Visão em blocos com miniatura [11]
- [x] Lista compacta [11]
- [x] Ordenar por nome, data e tamanho [11]
- [x] Reorganizar em ordem manual [11]

## Busca e filtros
- [x] Buscar pelo nome e pelo conteúdo [12]
- [x] Filtrar por tipo de arquivo [12]
- [x] Filtrar por data [12]
- [x] Escolher onde buscar (tudo ou pasta atual) [12]
- [x] Ver a pasta de cada resultado [12]
- [x] Filtrar por quem criou ou mudou [12]

## Organizar
- [x] Renomear [13]
- [x] Mover para [13]
- [x] Copiar para [14]
- [x] Marcar como favorito [2]
- [x] Cor da pasta [1]
- [x] Marcar vários itens [15]
- [x] Menu do botão direito [15]

## Baixar e abrir
- [x] Baixar arquivo [16]
- [x] Baixar vários ou uma pasta em zip [16]
- [x] Abrir no aplicativo [1]

## Detalhes
- [x] Painel de detalhes [17]
- [x] Prévia do arquivo no painel [17]
- [x] Atividade do arquivo [17]
- [x] Quem tem acesso [17]
- [x] Comentários no arquivo [17]

## Versões
- [x] Ver o histórico de versões [18]
- [x] Restaurar uma versão [18]
- [x] Excluir uma versão [19]

## Lixeira
- [x] Excluir para a lixeira [20]
- [x] Restaurar da lixeira [20]
- [x] Excluir de vez [21]
- [x] Esvaziar a lixeira [21]
- [x] Limpeza automática depois de 30 dias [20]
- [x] Voltar tudo a uma data anterior [22]

## Visualizadores
- [x] Ver imagem [23]
- [x] Tocar vídeo e áudio [23]
- [x] Ver PDF [23]
- [x] Ver Word, Excel e PowerPoint [23]
- [x] Editar arquivo Markdown com prévia [4]
- [x] Editar arquivo HTML com prévia [4]
- [x] Favoritar dentro do visualizador [23]

## PDF
- [x] Desenhar à caneta [24]
- [x] Realçar texto [24]
- [x] Colocar formas [24]
- [x] Colocar notas [24]
- [x] Mudar cor, espessura e transparência da tinta [24]
- [x] Mostrar ou esconder anotações [23]
- [x] Girar páginas [24]
- [x] Remover páginas [23]
- [x] Extrair páginas [24]
- [x] Juntar PDFs [24]
- [x] Navegar pelo sumário [24]
- [x] Pedir assinatura eletrônica [23]

## Fotos
- [x] Linha do tempo por mês e ano [25]
- [x] Escolher a pasta mostrada em Fotos [25]
- [x] Criar álbum [26]
- [x] Favoritar fotos [27]
- [x] Apresentação de slides [27]
- [x] Embaralhar fotos [28]
- [x] Neste dia [29]
- [x] Momentos [28]
- [x] Fotos no mapa [4]
- [x] Etiquetas escritas à mão nas fotos [26]
- IA, depois Etiquetas automáticas nas fotos: fora por decisão do dono em 22/12/2026: ele cuida da IA depois. o modelo qwen3.5:4b, já instalado, entende imagem; depende de o core aceitar imagem em ctx.ai [26]
- IA, depois Agrupar fotos por pessoa: fora por decisão do dono em 22/12/2026: ele cuida da IA depois. BAIXAR: modelo de reconhecimento de rosto [30]
- IA, depois Buscar foto descrevendo a cena: fora por decisão do dono em 22/12/2026: ele cuida da IA depois. o modelo qwen3.5:4b, já instalado, entende imagem; depende de o core aceitar imagem em ctx.ai [4]
- [x] Ver informações da foto [31]

## Editar foto
- [x] Recortar livre ou em proporção [25]
- [x] Girar [25]
- [x] Virar [25]
- [x] Endireitar [25]
- [x] Ajustar luz e cor [25]
- [x] Filtros prontos [32]
- [x] Desenhar e escrever na foto [32]
- [x] Comparar com a original [25]
- [x] Salvar por cima ou como cópia [25]
- IA, depois Editar com IA: fora por decisão do dono em 22/12/2026: ele cuida da IA depois. BAIXAR: modelo de gerar imagem [4]
- [x] Criar colagem [4]
- [x] Criar cartão [4]

## Cofre Pessoal
- [x] Pasta protegida com segunda senha [33]
- [x] Trancar sozinho depois de 20 minutos [33]
- [x] Trancar na hora [33]
- [x] Mover arquivos para o cofre [33]

## Atalhos
- [x] F2: renomear [15]
- [x] Delete: excluir [15]
- [x] Ctrl+A: marcar tudo [15]
- [x] Enter ou Ctrl+O: abrir [15]
- [x] Setas: andar pelos itens [15]
- [x] Esc ou Ctrl+D: desmarcar tudo [15]
- [x] Espaço: marcar o item [15]
- [x] Ctrl+S: baixar [15]
- [x] I: mostrar detalhes [15]
- [x] V: trocar entre lista e blocos [15]
- [x] F5: atualizar [15]
- [x] F6: ir para a próxima área [15]
- [x] Shift+F10: abrir o menu do item [15]
- [x] ?: mostrar os atalhos [15]
- [x] S: compartilhar [15]

## Compartilhar
- [x] Compartilhar por link ou com pessoas [34]
- [x] Validade do link [35]
- [x] Incorporar arquivo em site [36]

## Sincronização
- [x] Sincronizar com o computador [37]
- [x] Escolher as pastas que sincronizam [37]
- [x] Pausar por 2, 8 ou 24 horas [38]
- [x] Arquivos sob demanda [39]
- [x] Deixar sempre neste computador [39]
- [x] Ícones de situação da sincronização [40]
- [x] Backup da Área de Trabalho, Documentos e Imagens [41]
- [x] Usar sem internet no navegador [6]

## Configurações
- [x] Limitar a velocidade de envio e recebimento [42]
- [x] Pausar em economia de bateria ou rede limitada [43]
- [x] Abrir junto com o Windows [43]
- [x] Espaço usado [21]
- [x] Ver os maiores arquivos [21]

## IA
- IA, depois Resumir arquivo: fora por decisão do dono em 22/12/2026: ele cuida da IA depois. O modelo local consegue [44]
- IA, depois Resumir até 5 arquivos juntos: fora por decisão do dono em 22/12/2026: ele cuida da IA depois. O modelo local consegue [44]
- IA, depois Perguntar sobre o arquivo: fora por decisão do dono em 22/12/2026: ele cuida da IA depois. O modelo local consegue [45]
- IA, depois Comparar até 5 arquivos: fora por decisão do dono em 22/12/2026: ele cuida da IA depois. O modelo local consegue [45]
- IA, depois Comparar versões do arquivo: fora por decisão do dono em 22/12/2026: ele cuida da IA depois. O modelo local consegue [28]
- IA, depois Criar perguntas frequentes do arquivo: fora por decisão do dono em 22/12/2026: ele cuida da IA depois. O modelo local consegue [45]
- IA, depois Analisar planilha com gráfico: fora por decisão do dono em 22/12/2026: ele cuida da IA depois [4]
- IA, depois Organizar pastas com IA: fora por decisão do dono em 22/12/2026: ele cuida da IA depois. O modelo local pode sugerir pelos nomes e textos [4]
- IA, depois Criar documento novo a partir dos arquivos: fora por decisão do dono em 22/12/2026: ele cuida da IA depois [4]
- IA, depois Habilidades próprias: fora por decisão do dono em 22/12/2026: ele cuida da IA depois [4]
- IA, depois Pedidos prontos: fora por decisão do dono em 22/12/2026: ele cuida da IA depois [4]
- IA, depois Resumo em áudio: fora por decisão do dono em 22/12/2026: ele cuida da IA depois. o Windows já tem as vozes Maria e Daniel em português; dá sem baixar [46]
- IA, depois Criar agente com até 20 arquivos: fora por decisão do dono em 22/12/2026: ele cuida da IA depois [47]

## Fontes
1. https://techcommunity.microsoft.com/blog/onedriveblog/unveiling-the-next-generation-of-onedrive/3935612
2. https://techcommunity.microsoft.com/t5/microsoft-onedrive-blog/feature-deep-dive-favorites-and-shortcuts-in-onedrive/ba-p/3960478
3. https://support.microsoft.com/en-us/onedrive/see-files-shared-with-you-in-onedrive
4. https://techcommunity.microsoft.com/blog/onedriveblog/onedrive-just-got-a-major-upgrade-new-copilot-capabilities-simpler-sharing-and-s/4565995
5. https://support.microsoft.com/en-us/onedrive/add-shortcuts-to-shared-folders-in-onedrive
6. https://techcommunity.microsoft.com/t5/microsoft-onedrive-blog/unveiling-the-newest-onedrive-capabilities/ba-p/4122898
7. https://support.microsoft.com/en-gb/office/upload-files-and-folders-in-onedrive-work-or-school-5bd927ad-d186-495c-93e8-7ca116fe7b83
8. https://support.microsoft.com/en-us/sharepoint/documents-and-library/upload-files-and-folders-to-a-library
9. https://support.microsoft.com/en-us/onedrive/fix-problems-uploading-files-on-the-onedrive-website
10. https://support.microsoft.com/en-us/onedrive/create-a-file-request
11. https://support.microsoft.com/en-us/onedrive/change-views-on-the-onedrive-website
12. https://techcommunity.microsoft.com/blog/onedriveblog/enhanced-onedrive-search-experience-new-features-to-boost-productivity/4260347
13. https://support.microsoft.com/en-us/onedrive/sort-rename-or-move-photos-and-files-in-onedrive
14. https://support.microsoft.com/en-us/sharepoint/libraries/move-or-copy-files-in-sharepoint
15. https://support.microsoft.com/en-us/accessibility/onedrive/keyboard-shortcuts-for-onedrive-for-work-or-school
16. https://support.microsoft.com/en-us/onedrive/download-files-and-folders-from-onedrive-or-sharepoint
17. https://support.microsoft.com/en-us/onedrive/see-comments-and-activity-on-your-onedrive-files
18. https://support.microsoft.com/en-us/onedrive/restore-a-previous-version-of-a-file-stored-in-onedrive
19. https://support.microsoft.com/en-us/office/view-the-version-history-of-an-item-or-file-in-a-list-or-library-53262060-5092-424d-a50b-c798b0ec32b1
20. https://support.microsoft.com/en-us/onedrive/restore-your-onedrive-files
21. https://support.microsoft.com/en-us/onedrive/manage-your-onedrive-for-work-or-school-storage
22. https://support.microsoft.com/en-us/onedrive/restore-your-onedrive
23. https://techcommunity.microsoft.com/t5/microsoft-onedrive-blog/introducing-new-capabilities-for-file-viewer-in-microsoft-365/ba-p/4089244
24. https://learn.microsoft.com/en-us/sharepoint/onedrive-pdf-features
25. https://techcommunity.microsoft.com/blog/onedriveblog/onedrive%E2%80%99s-new-photo-editing-features-and-more/2235721
26. https://support.microsoft.com/en-us/onedrive/organize-and-find-photos-in-onedrive
27. https://learn.microsoft.com/en-us/windows-insider/release-notes/apps/photos
28. https://techcommunity.microsoft.com/blog/onedriveblog/copilot--onedrive-intelligence-in-every-click-inspiration-in-every-memory/4458882
29. https://support.microsoft.com/en-us/onedrive/how-to-turn-off-onedrive-memories
30. https://support.microsoft.com/en-gb/office/group-photos-by-people-21065f48-c746-48ad-a98a-cbe4631631bc
31. https://support.microsoft.com/en-us/onedrive/seeing-pictures-that-are-not-my-photos-in-onedrive
32. https://techcommunity.microsoft.com/blog/onedriveblog/now-it%E2%80%99s-easier-than-ever-to-edit-photos-in-onedrive/3022076
33. https://support.microsoft.com/en-us/onedrive/protect-your-onedrive-files-in-personal-vault
34. https://support.microsoft.com/en-us/onedrive/share-files-and-photos-with-family-or-outlook-groups
35. https://techcommunity.microsoft.com/blog/microsoft365insiderblog/get-the-most-out-of-onedrive-with-these-little-known-features/4435197
36. https://support.microsoft.com/en-us/office/how-to-add-an-embedded-document-or-picture-into-a-webpage-ed07dd52-8bdb-431d-96a5-cbe8a80b7418
37. https://support.microsoft.com/en-us/onedrive/choose-which-onedrive-folders-you-want-to-sync-on-windows-or-macos
38. https://support.microsoft.com/en-us/onedrive/how-to-cancel-or-stop-sync-in-onedrive
39. https://support.microsoft.com/en-us/onedrive/save-disk-space-with-onedrive-files-on-demand-for-windows
40. https://support.microsoft.com/en-us/onedrive/what-do-the-onedrive-icons-mean
41. https://support.microsoft.com/en-us/office/back-up-your-documents-pictures-and-desktop-folders-with-onedrive-d61a7930-a6fb-4b95-b28a-6552e77c3057
42. https://support.microsoft.com/en-us/office/change-the-onedrive-sync-app-upload-or-download-rate-71cc69da-2371-4981-8cc8-b4558bdda56e
43. https://support.microsoft.com/en-us/onedrive/how-to-access-onedrive-settings
44. https://support.microsoft.com/en-us/onedrive/summarize-your-files-with-copilot
45. https://techcommunity.microsoft.com/blog/onedriveblog/copilot-can-now-help-microsoft-365-subscribers-get-more-out-of-their-onedrive-fi/4450630
46. https://support.microsoft.com/en-us/onedrive/get-started-with-copilot-in-onedrive
47. https://support.microsoft.com/en-us/onedrive/copilot/create-and-use-an-agent-in-onedrive

## Autoavaliação: 10,0
Nota pela paridade medida: função pronta vale 1, em parte vale meio, sobre o que cabe numa máquina só. A nota de antes desta auditoria não media isso.
