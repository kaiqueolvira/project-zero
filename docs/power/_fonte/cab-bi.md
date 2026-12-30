# BI (equivalente local do Power BI Desktop)

Situação: **validado, paridade pendente** (não está pronto pela regra de paridade 1 pra 1).

Relatórios interativos com importação de arquivos, editor de consultas por etapas com linguagem M, fontes de arquivo, web e banco, modelo com relações, medidas DAX, 40 tipos de visual, filtros nos três níveis, exportação e IA local. Os dados ficam nesta máquina.
Teste: `node tests/power/bi.mjs` e `cargo test -p so-power`.

Fonte do inventário: learn.microsoft.com, páginas lidas em 23/12/2026, com o link em cada área.
Estados: `[x]` existe e tem teste do efeito; `[~]` existe em parte ou falta teste; `[ ]` falta; `2ª fase` só faz sentido em rede, com várias pessoas ou no celular; `inviável` com motivo.
Funções DAX: `[x]` só quando a função aparece num teste que confere o resultado. A lista vem do comando `funcoes_dax`.
As etapas do editor de consultas geram código M, rodado por um interpretador próprio (`crates/power/src/bi/m`). Uma função M é `[x]` só quando aparece num caso com resultado conferido (`casos.txt` e `testes.rs`).
Bancos usam os drivers ODBC do Windows. Access e texto foram testados de verdade; os outros servidores não, e por isso contam como `[~]`.
Funções de IA que o original faz na nuvem contam como `[ ]`, porque dá para fazer com a IA local.
Bancos locais, relatórios paginados, painéis, alertas e métricas contam como construção, e não 2ª fase, porque funcionam numa máquina só.
Os 40 tipos de visual são desenhados no teste, mas nem todos têm o valor mostrado conferido. Uma opção de formatação só conta como `[x]` quando o teste confere o efeito no desenho; as outras contam como `[~]`.
