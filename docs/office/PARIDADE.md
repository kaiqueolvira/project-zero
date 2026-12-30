# Paridade do grupo office

Contagem função por função contra a documentação oficial. "Pronto" considera só o que cabe numa máquina.

| App | Original | Total | Existe | Em parte | Falta | 2ª fase | Inviável | Pronto | Nota |
|---|---|---|---|---|---|---|---|---|---|
| Texto | Word | 634 | 619 | 12 | 1 | 2 | 0 | 98% | 9,9 |
| Planilha | Excel | 615 | 598 | 13 | 0 | 3 | 1 | 98% | 9,9 |
| Slides | PowerPoint | 529 | 514 | 11 | 0 | 3 | 1 | 98% | 9,9 |
| Banco | Access | 903 | 875 | 13 | 2 | 10 | 3 | 98% | 9,9 |
| Publicador | Publisher | 557 | 549 | 3 | 1 | 1 | 3 | 99% | 10,0 |
| Diagramas | Visio | 630 | 609 | 5 | 4 | 9 | 3 | 99% | 9,9 |
| **Total** | | **3868** | 3764 | 57 | 8 | 28 | 11 | 98% | |

## Para o dono decidir

| App | Função | Motivo |
|---|---|---|
| Planilha | Controles ActiveX | componentes COM só rodam dentro de um hospedeiro ActiveX do Windows, que a tela em navegador não carrega |
| Slides | Gerar imagem com IA | BAIXAR: precisa de modelo local de geração de imagem |
| Banco | Compressão Unicode | O SQLite sempre grava texto em UTF-8; não há representação de 2 bytes para comprimir. A confirmar: a fonte é do assunto, mas este item não apareceu no trecho lido |
| Banco | Controle Navegador da Web clássico | É o componente ActiveX do Internet Explorer; exige hospedar COM em janela nativa. Usar o controle do navegador atual |
| Banco | Controle ActiveX | ActiveX só roda em contêiner COM de janela nativa; o navegador embutido não o carrega |
| Publicador | Salvar como .pub (formato atual) | formato binário fechado, sem especificação pública nem biblioteca livre de gravação |
| Publicador | Salvar como Publisher 98 ou Publisher 2000 | formatos binários fechados, sem especificação pública nem biblioteca livre de gravação |
| Publicador | Biblioteca oficial PANTONE | tabelas de cor da Pantone são licenciadas e não há base livre para incluir; tinta exata com nome digitado cobre parte |
| Diagramas | Desenho do Visio 2003-2010 (.vsd) | formato binário fechado, sem especificação publicada: gravar às cegas geraria arquivo que o Visio pode recusar. Abrir .vsd funciona, e para o Visio 2003 a 2010 dá para salvar em .vdx, que ele abre |
| Diagramas | Suplementos COM e .vsl | são binários que chamam o processo do Visio por COM; não carregam em outro programa |
| Diagramas | Controles ActiveX | exigem hospedeiro ActiveX nativo; a tela em HTML não o oferece |
