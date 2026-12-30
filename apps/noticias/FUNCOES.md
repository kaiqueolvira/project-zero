# Notícias: o que faz

Situações: **feito e testado** (teste automático ou visto no palco, com feeds inventados) · **feito, não testado de verdade** · **não dá**.

| Função | Situação | Observação |
|---|---|---|
| Ler RSS, RDF e Atom | feito e testado | Qualquer codificação que o arquivo declare (a Folha e o UOL usam ISO-8859-1) |
| 31 sites brasileiros sugeridos | feito e testado | Todos responderam em 24/12/2026. Oito já vêm ligados |
| Categorias, um site só, todas e salvas | feito e testado | Com a conta das não lidas |
| Busca | feito e testado | Título, resumo e nome do site, sem acento |
| Lida e não lida, marcar todas | feito e testado | |
| Salvar notícia | feito e testado | As salvas não vencem |
| Adicionar, ligar e tirar sites | feito e testado | O endereço é conferido antes de entrar |
| Importar e exportar OPML | feito e testado | O seletor de arquivo do Windows não foi testado |
| Ler sem internet | feito e testado | Até 200 notícias por site, por 30 dias |
| Ler no site | feito, não testado de verdade | Abre o navegador padrão, só com clique; no teste nada é aberto |
| Tamanho da letra | feito e testado | Ctrl +, Ctrl − e Ctrl 0 |
| Texto completo e imagens dentro do app | fora de propósito | O feed só traz o resumo, e as imagens viriam de outros servidores |
| Feed personalizado pela Microsoft, anúncios, conta, comentários | fora de propósito | |

## Internet
Nada é baixado até você mandar a primeira vez. Depois, com o app aberto, ele busca ao abrir e a cada meia hora, só nos
sites ligados, por HTTPS, sem cookies nem identificador. Cada feed tem limite de 8 MB e 20 segundos. O que chega não é confiável: XML com DTD
é recusado, HTML vira texto puro e só entram endereços http/https.

Atalhos: setas ou J/K (andar), Enter (abrir no site), M (lida), Ctrl+S (salvar), Ctrl+F (procurar), F5 (atualizar), Esc.

Dados: `%APPDATA%\AppsLimpos\noticias` (`sites.json` e `acervo.json`).
