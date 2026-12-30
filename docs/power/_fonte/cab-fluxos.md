# Fluxos (equivalente local do Power Automate)

Situação: **em construção, paridade pendente** (não está pronto pela regra de paridade 1 pra 1).

Fluxos de nuvem locais (gatilhos, condições, laços, variáveis, arquivos, dados, HTTP, conectores próprios, aprovações, soluções) e fluxos de desktop (designer de ações, subfluxos, depurador, gravador, navegador, Excel, terminal, módulos em C#, filas de trabalho).
Teste: `node tests/power/fluxos.mjs` e `cargo test -p so-power fluxos::`.

Fonte do inventário: learn.microsoft.com, com o link em cada área.
Estados: `[x]` existe e tem teste do efeito; `[~]` existe em parte ou sem teste próprio; `[ ]` falta; `2ª fase` só faz sentido em rede ou com várias pessoas.
Funções de IA que o original faz na nuvem usam a IA local.
Mouse, teclado, janelas e programas exigem autorização da pessoa. No teste eles são só simulados, por isso contam como `[~]`.
