# O que depende de baixar ou instalar algo

Nada desta lista foi baixado. Cada item só entra depois de o dono autorizar. Tamanho e licença exatos precisam ser conferidos na página oficial antes de baixar; os valores abaixo não foram verificados quando não há número.

| O que | Para que serve | De onde | Como está hoje sem isso |
|---|---|---|---|
| Pacote de fala do Windows em português: recurso `Language.Speech~~~pt-BR~0.0.1.0` (pede também o básico e o de voz do mesmo idioma). Tamanho não publicado pela Microsoft; licença do próprio Windows | Ditar, transcrever, gerar legendas e o treinador em português, no Texto e no Slides | Windows Update, em Configurações, Hora e idioma, Fala | Funciona e está testado, mas só reconhece inglês |
| Modelo de recorte de fundo: `model.onnx` do MediaPipe Selfie Segmentation, 462 kB, Apache-2.0. Serve para pessoas. Outra opção, para objetos: `u2netp.onnx`, 4.574.861 bytes, Apache-2.0, cópia publicada por terceiro | Remover fundo complexo, no Texto, na Planilha e no Slides | https://huggingface.co/onnx-community/mediapipe_selfie_segmentation/tree/main/onnx e https://huggingface.co/JSCreatorPro/u2netp-segmentation-lite | Remove fundo liso por cor, com marcação à mão |
| Modelo local de geração de imagem | Criar imagem por descrição, no Slides | A escolher; costuma ter vários GB e pedir placa de vídeo | Não existe |
| Mapa-múndi Natural Earth 1:110m, `ne_110m_admin_0_countries.zip`, versão 5.1.1, 210,08 KB, domínio público | Vir pronto o mapa com países, na Planilha e no Slides | https://www.naturalearthdata.com/downloads/110m-cultural-vectors/110m-admin-0-countries/ | O Brasil vem pronto; outros lugares, com um arquivo de mapa que a pessoa escolher (GeoJSON, TopoJSON ou shapefile .zip) |

## Não resolve com download
- Biblioteca de cores PANTONE: os dados são licenciados. A cor exata pode ser digitada com o nome.
- Formato `.pub`: não há especificação publicada. O app traz o texto e as figuras; posição, cores e fontes não vêm.
- Busca de imagens, SharePoint, Dataverse, Salesforce, Teams e lojas de suplementos: dependem de serviço e conta na nuvem, contra a regra de funcionar local e offline.
