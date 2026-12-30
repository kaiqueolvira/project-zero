import pathlib
f=pathlib.Path('docs/more/ANDAMENTO.md'); t=f.read_text(encoding='utf8'); i=t.index('## Situação em 23/12/2026')
t=t[:i]+'''## Situação em 24/12/2026, 00:40: PAUSADO a pedido do dono
Só retomar com aviso do dono ou da sessão principal. **Nada do more foi publicado ainda**: `bash tools/estavel.sh more` não rodou nenhuma vez.
Meta: 100% igual ao original nos 13 apps, com 2ª fase e inviáveis (achando alternativa). IA fica de fora por agora.
A tabela acima mostra testes e paridade de hoje. `crates/more` tem só o código que passou por esses testes (executável de teste das 22:41 do dia 23).

**Onde cada app parou**
- **Passaram inteiros:** agenda, arquivos, planos, tarefas, listas, midia, quadro, blocos (versão atual), historias, estudio, video. Teste inteiro não é paridade: midia, quadro, blocos, historias, estudio e video ainda têm muita função faltando.
- **notas, 53/55:** falta `p_menus` e `trocar`.
  - `p_menus`: a imagem posta pelo MCP não apareceu na página aberta. Causa provável, não confirmada: em `ui/comum/comum.js`, uma mudança de fora que chega durante uma gravação da tela é dada como já vista. Correção escrita em `docs/more/novo/comum.js`, não testada. Ela vale para os 13 apps, então pede rodar todas as baterias de novo.
  - `trocar`: o `target/more/debug/superoffice.exe` é velho e não abre (0xC0000135). A recompilação foi interrompida pela pausa. Refazer: `CARGO_TARGET_DIR=target/more cargo build -j 3 -p superoffice`.
- **assistente, 2/3:** falta `arquivos`; a IA local de teste (gemma3:270m) respondeu vazio duas vezes. Repetir a parte.

**Escrito e NÃO testado, guardado em `docs/more/novo/` (fora de `crates/more`)**
- **Blocos novo: nunca foi compilado nem aberto; não se sabe se abre.** Só a sintaxe do JavaScript foi conferida. Peças: `blocos.rs`, `blocos_tab.rs`, `blocos_mais.rs`; `blocos/index.html`, `tabela.js`, `extra.js`; testes em `blocos_teste.mjs`.
  - Para instalar: os `.rs` em `crates/more/src`; `mod blocos_tab; mod blocos_mais;` em `lib.rs`; a pasta `blocos/` em `crates/more/ui/blocos`; `mermaid.min.js` e a licença, tirados de `npm/mermaid-13.0.0.tgz`, na mesma pasta; `blocos_teste.mjs` em `tests/more/blocos.mjs`.
  - Falta: compilar, testar, atualizar `auditoria/blocos.tsv`, tirar a função `cola` sem uso de `tabela.js`, usar componente dentro do Notas e do Quadro.
- **Mídia nova: também nunca compilada nem aberta.** Peças: `midia.rs`, `midia_mais.rs`, pasta `midia/`, testes em `midia_teste.mjs`. Para instalar: `mod midia_mais;` em `lib.rs` e `docx` de `arquivos_ver.rs` como `pub(crate)`. Falta acertar os testes antigos (Escape não volta mais à biblioteca) e `auditoria/midia.tsv`.

**Próximo passo, nesta ordem**
1. `bash tools/estavel.sh more` com o código como está; responder à sessão principal com a tabela.
2. Repetir `assistente/arquivos`; recompilar o programa inteiro e rodar `notas/trocar`.
3. Pôr o `comum.js` corrigido, rodar as baterias, publicar.
4. Trocar cor escrita à mão por `var(--brand)` onde for a cor do app (a base mudou as cores de Arquivos, Notas, Listas, Quadro e Blocos).
5. Mídia nova, depois Blocos novo; testar e publicar a cada app. Depois quadro, video, historias, estudio, e então 2ª fase e inviáveis.

**Opcional, sempre desligado de início:** aviso da Agenda com o app fechado, atalho global, associar arquivos. Com menos de 2 GB livres, uma parte de teste por vez.
**A contar ao dono:** em 23/12, às 17:16, um teste do Notas escreveu "isto" na área de transferência verdadeira do Windows e leu dela. Os testes do more passaram a usar uma área simulada.
'''
f.write_text(t,encoding='utf8',newline='\n')
