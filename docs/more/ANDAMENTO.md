# Andamento do grupo more
**A auditoria de 22/12/2026 mostrou que nenhum app tem paridade com o original: veja `PARIDADE.md`.** Abaixo, "pronto" quer dizer só que o teste do que já existe passou. Para refazer as tabelas: `python docs/more/auditoria/gera.py`. Detalhe em `docs/more/<app>.md`.

| App | Testes | Comandos testados | Paridade | Falta | Em parte | 2ª fase |
|---|---|---|---|---|---|---|
| notas | 85/85 passou | 420/420 | 382/382 (100%) | 0 | 0 | 0 |
| tarefas | 21/21 passou | 114/114 | 107/107 (100%) | 0 | 0 | 0 |
| planos | 26/26 passou | 160/160 | 179/179 (100%) | 0 | 0 | 0 |
| agenda | 88/88 passou | 590/590 | 567/568 (99%) | 0 | 1 | 0 |
| listas | 25/25 passou | 176/176 | 293/293 (100%) | 0 | 0 | 0 |
| quadro | 30/30 passou | 168/168 | 160/160 (100%) | 0 | 0 | 0 |
| blocos | 19/19 passou | 191/191 | 168/168 (100%) | 0 | 0 | 0 |
| historias | 24/24 passou | 122/122 | 119/119 (100%) | 0 | 0 | 0 |
| estudio | 19/19 passou | 111/111 | 32/32 (100%) | 0 | 0 | 0 |
| video | 44/44 passou | 159/159 | 233/233 (100%) | 0 | 0 | 0 |
| midia | 17/17 passou | 126/126 | 129/129 (100%) | 0 | 0 | 0 |
| arquivos | 22/22 passou | 169/169 | 132/132 (100%) | 0 | 0 | 0 |
| assistente | 6/6 passou | 59/59 | 28/28 (100%) | 0 | 0 | 0 |

## Convenções do grupo
- Rust: `src/base.rs` tem banco JSON com trava, desfazer, campos validados, anexos, HTML saneado, exportação.
- Tela: `ui/comum/comum.js` (peças), `rico.js` (texto rico), `comum.css`. `/<app>/comum.js` cai em `ui/comum/`.
- Comandos entram em fila; `solto: true` só para IA. Um comando nunca espera `run()` de outro.
- Teste: `tests/more/util.mjs` divide em partes paralelas (um navegador invisível, 3 partes ao mesmo tempo); `node tests/more/<app>.mjs <parte>` roda uma só; `TEMPO=1` mostra passos lentos. A área de transferência é simulada.
- `C.leituras(principal)` antes de `C.sincronizar`: diz qual comando traz o que a tela mostra. A versão vem na resposta (`X-SO-Antes`, `X-SO-Rev`), então mudança de fora no meio de uma gravação não se perde.
- Rodar com `bash tests/more/roda.sh <app> [parte]`; compilar com `bash tests/more/build.sh`.
- UI em debug é lida do disco: mudar HTML ou JS não exige recompilar.

- Bateria inteira de um app: `bash tests/more/tudo.sh <app>`; no fim, `total` cobra partes que faltam, partes de antes da última mudança e comandos sem teste. Editar `ui/` ou recompilar invalida o que já rodou.

## Situação em 29/12/2026 (tarde)
**Publicado em 29/12 às 19:20:** os 13 apps, 426 de 426 partes e 84 testes internos. Entrou: .mpp no Planos, Alt+Q acha dentro dos menus, desfazer do Blocos, troca de ferramenta do Quadro com disco lento, miniatura do Arquivos depois de uma falha.

**Publicado às 15:38:** os 13 apps, com o correio da Agenda e a pasta da equipe (desligada de fábrica). 422 de 422 partes passaram antes da publicação.
**Depois da publicação:** 23 botões da Agenda só eram alcançados pelo motor; ganharam prova de clique em `tests/more/agenda/troca_botoes.mjs`. Agora 590 de 590.
**Bloco seguinte (publicado):** Planos lê .mpp do Project 2010 em diante (`src/planos_mpp.rs`), busca Alt+Q acha o que está dentro dos menus (`ui/comum/dentro.js`), sugestões do Blocos não repetem página.
Meta: 100% igual ao original. IA fica de fora por agora.

- Vídeo abre MP4, MOV, WEBM, AVI, DIVX, 3GP, WMV, VOB e MKV sem baixar nada (`video_mais.rs` usa o conversor do Windows; `video_ps.rs` troca a embalagem do VOB). `base::com_vivo` mantém os componentes do Windows vivos: sem isso a segunda conversão quebrava.
- Falham só com o computador carregado e passam sozinhos: `notas/r_menus`, `r_rapido`, `paginas`, `escrita`; `agenda/imprimir`, `teclas_email`.

**2ª fase, em andamento**
- `src/equipe.rs`: **pasta da equipe** (de rede ou de OneDrive/Drive já instalado). Compartilhar, permissões, link, editar junto, presença, conversa, menções, avisos, leituras. Cada pessoa escreve só os próprios arquivos; a junção é campo a campo. Vale para todo app que grava em `dados.json`. Tela em `ui/comum/equipe.js`; cada app liga com `C.equipe({ atual, abrir })`.
- **Correio da Agenda (publicado em 29/12):** `src/{correio,agenda_rede,agenda_troca,rede}.rs`, `ui/agenda/{correio,troca}.js`. Enviar, receber, convites, votos, reações, confirmações, regras que respondem, tarefas atribuídas, boletins, rótulos, feeds, calendário assinado e publicado, clima, LDAP. Testes em `tests/more/agenda/{rede,troca}.mjs`, sempre contra o servidor falso `servidor.mjs`. Nunca conta real.
- **Trava do MCP (`src/porteiro.rs`):** pedido do MCP que manda algo para fora vira "pendente" em `pedidos.json`; o cartão na tela (`ui/comum/equipe.js`) mostra o conteúdo e só o clique da pessoa executa. O MCP não pode responder. Comando novo que mande algo para fora: acrescentar em `guarda!` e em `NOMES`. Os outros testes dispensam a trava com `SO_MCP_DIRETO=1`, que só vale com cofre falso e pasta de dados temporária. Testes da trava: parte `pedidos` (todos os apps) e `agenda/troca_pedidos`.
- `tests/more/mcp.mjs`: cliente do MCP com cofre de senhas falso. Usar sempre este, nunca o do `harness.mjs`.
- `tests/more/memoria.sh N`: espera N GB livres. Várias sessões compilando ao mesmo tempo esgotam a memória e derrubam a compilação (código 143).

- **Mais da 2ª fase (código pronto):** `publicar.rs` (página publicada no lugar que a pessoa cadastrar, com QR), `nuvem.rs` (pastas de nuvem já instaladas), `fluxos.rs` (automação própria), `planos_pub.rs` + `ui/planos/publicacao.js` (publicar tarefas para equipes, com relatório), `ui/agenda/planos.js` (área Planos na Agenda), `notas_one.rs` (gravar `.one`), `notas_turma.rs`, `listas_mais.rs`, `blocos_fora.rs`, `smime.rs`, `por_email.rs`, `acervo.rs`, suplementos e macros da Agenda. Testes: `tests/more/extra/<app>.mjs`, `{web,nuvem,relatar,junto,acervo,fluxos,fora,publicador}.mjs`, `agenda/{troca,suplementos}.mjs`, `notas/email.mjs`.
- `tests/more/leone/`: conferidor do `.one` com dois leitores independentes; só para teste.
- Provas da 2ª fase em `docs/more/novo/provas_<app>.txt`; `tsv.py <app> --vale` grava. **Só gravar depois de a bateria do app passar.**

**Próximo passo, nesta ordem**
1. Compilar; unitários (`cargo test -p so-more --lib`).
2. Partes novas: `notas onenote`, `assistente da_equipe`, `planos publicar`, `planos aviso_email`, `agenda planos`; `pedidos` nos 13 apps.
3. Todas as baterias (`tudo.sh`), `tsv.py --vale`, `gera.py`, `andamento.py`.
4. `bash tools/estavel.sh more`.

**Fica fora, com motivo:** `.mpp` e `.rwz` (formatos fechados, sem especificação pública; entram e saem por `.xml` e `.json`), suplementos COM (carregam o modelo de objetos do Outlook; no lugar há suplementos web e macros próprias), idioma da interface (depende da suíte), conta Microsoft (decisão do dono), e tudo que é IA (pedido do dono).

**Nunca** rodar o exe com argumento diferente de `serve` ou `mcp`: qualquer outro abre janela.
