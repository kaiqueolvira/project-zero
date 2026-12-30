# Andamento do grupo office

## Onde está (29/12, 23:09)
- Última publicação: ver `target/estavel/office.txt`.
- Inventário (só função com código e teste aprovado): Texto 619/634, Planilha 598/615, Slides 514/529, Banco 875/903, Publicador 549/557, Diagramas 609/630. O que não está pronto aparece em cada `docs/office/<app>.md` com o motivo.
- Bateria completa contra a versão das 23:09, terminada em 30/12 às 09:23: 225 de 225 partes (Texto 44, Planilha 38, Slides 39, Banco 37, Publicador 30, Diagramas 37). O computador suspendeu no meio; as partes atingidas foram repetidas e passaram.
- Altura da faixa: `<app>.faixa.mjs` confere todas as guias em três larguras.
- Diagramas é da conversa so-more: não editar aqui.
- Nada foi aberto no Office de verdade; os arquivos são relidos por bibliotecas independentes.

## Como continuar
- Estado função por função: `docs/office/<app>.md`. Resumo e lista de decisões do dono: `PARIDADE.md`.
- Compilar, testar e publicar sempre por `tests/office/vez.sh`: `compila`, `testa <app.parte>`, `junto <n> <partes>`, `unidade`, `publica`. Uma compilação por vez.
- Inventário: editar `auditoria/<app>.tsv`, depois `confere.py`, `gera.py` e `python tools/situacao.py`.
- Parte que falha em `junto` com a máquina cheia roda de novo sozinha antes de ser tratada como defeito.

## Não testado ou com limite
- Envio direto a uma impressora (o driver "Microsoft Print to PDF" deste Windows está quebrado), área de transferência real, captura real da tela, segundo monitor, microfone real, mover e ocultar janelas reais.
- Fala: este Windows só reconhece inglês.
- SmartArt é gravado e lido como SmartArt do Office; girado ou dentro de grupo continua como grupo de formas. Dinâmica do modelo de dados vai para o .xlsx só com os valores.
- O controle de navegador do Banco mostra o endereço e abre no navegador da pessoa; a página não aparece dentro do formulário.

## O que resta
- Quase tudo o que falta depende de nuvem, conta, licença, componente COM ou download. A lista com o motivo de cada linha está em `docs/office/<app>.md`.
- Depende de o dono autorizar download: `DOWNLOADS.md`.
- Pequeno defeito visual conhecido: no gráfico de superfície visto de cima, um rótulo encosta na legenda.
- Scanner, captura de tela e janela nova só têm teste simulado: aqui não há scanner e nada pode aparecer na tela do dono.
- COM, DLL, DDE, OLE e programas de fora (`src/fora.rs`, `ui/comum/fora.js`) só rodam com o sim da pessoa na tela; pelo MCP são sempre recusados.
- Importação do Access, formulários do Excel e `.pub`: lógica própria, testada com arquivos montados aqui, sem banco nem publicação reais de terceiros.
- Utilitários em `target/office/`: `.m5.py` e `.m6.py` marcam o inventário só com teste aprovado, `.m4.py` mostra linhas, `.pat.py` aplica troca segura, `.fo.py` monta folha de prints.

## Decisão do dono (23/12/2026)
Fazer tudo até 1 pra 1: parcial, falta, inviável (achar equivalente) e 2ª fase.

### Limite conhecido
Duas janelas que salvam o mesmo arquivo juntam as edições (Texto, Slides, Publicador e Planilha) e perguntam quando as duas mexem na mesma coisa. Juntar limpa a lista de desfazer. Testado no mesmo computador. Numa pasta de rede, dois computadores salvando no mesmo instante ainda podem se atropelar.
