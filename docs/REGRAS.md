# SuperOffice: regras comuns

Suíte de escritório local e offline em Rust, com interface Fluent inspirada nos originais. Tudo em português do Brasil.

## Decisões do dono
- Tudo roda na máquina, sem internet. Sem CDN, telemetria, conta ou nuvem.
- Funções de IA (Copilot etc.) usam IA local: `ctx.ai()` (Ollama).
- O que só faz sentido em rede (Forms, coautoria, envio de e-mail, publicar) fica para a 2ª fase. Liste como "2ª fase"; não crie botão morto.
- Todo app funciona por MCP com o Claude Code.
- Um app de cada vez: inventário, construção, validação botão por botão, autoavaliação. Só então o próximo.
- Nada pode aparecer na tela dele durante os testes.

## Paridade 1 pra 1 (decisão do dono)
- O alvo é ter todas as funções do original, não uma amostra. "Pronto" exige paridade conferida, não só teste passando.
- O inventário sai da documentação oficial atual do original (menus, abas, painéis, menus de contexto, atalhos, configurações), com o link da fonte. Nunca só da memória nem do que já foi construído.
- Cada função recebe um estado: `[x]` existe e tem teste do efeito; `[~]` existe em parte (diga o que falta); `[ ]` falta; `2ª fase` só faz sentido em rede; `inviável` com o motivo técnico concreto. "Dá trabalho" não é motivo.
- No topo do .md: total de funções e quantas em cada estado. Tudo que for `[~]` ou `[ ]` entra na fila de construção.
- `inviável` e o que exigir baixar programa ou modelo vão para o dono decidir; não baixe por conta própria.

## Arquitetura
- `crates/core`: servidor 127.0.0.1, janela, MCP, IA e `ui/shared` (`so.js`, `fluent.css`, 2.880 ícones em `icons/`). É compartilhado: NÃO edite; se faltar algo, resolva no seu grupo e relate no final.
- `crates/<grupo>`: seu. Um módulo `src/<app>.rs` (ou pasta) e `ui/<app>/index.html` por app, registrado em `apps()`. Modelo: `crates/demo`.
- Cada `Cmd` é endpoint da tela e ferramenta MCP. A lógica e os arquivos ficam no Rust; o MCP precisa conseguir criar, ler, editar, listar e exportar de verdade, com descrições e schemas claros. Valide entradas.
- Serviços da base (exemplo em `crates/demo`, teste em `tests/demo/base.mjs`): IA aos poucos com Parar (`so.callIA`), IA com imagem (`ctx.ai_com`), comando de outro app (`so_core::outro_app`), abrir arquivo no app certo (`so.abrirArquivo`, `so.arquivoInicial`), outra janela (`so.novaJanela`), preferências (`so.config`, `preferencias` no `shell`), teclas com contexto (`keys`). Achar comando, teclas Alt, faixa compacta, acesso rápido, tema e modelo de IA já vêm no `shell`.
- Comando que roda em outra thread leva a tarefa junto (`tarefa_atual` e `com_tarefa`), senão o texto aos poucos e o Parar não funcionam.
- Comando que abre menu declara `itens: [ids]` (ou função que devolve a lista): é assim que a busca Alt+Q acha o que está dentro dele. Não ponha ali comando de botão direito que dependa de algo clicado.
- Todo botão nasce de `so.register` (`data-cmd`), para o teste cobrar. Use `so.onExternalChange` para refletir o que o Claude muda, sem perder edição não salva.
- Seletor de arquivo: `<input type=file>`/download na tela, ou caminho por parâmetro no MCP. Nunca diálogo nativo em `ctx.headless`.
- Conteúdo de arquivo aberto é não confiável: nunca `innerHTML` sem sanear, nada de `eval`. Fórmulas e expressões têm interpretador próprio.
- Formatos reais quando existirem (docx, xlsx, pptx, csv...). Reuse crates e bibliotecas maduras com licença permissiva; biblioteca JS vai copiada para `ui/`, com a licença junto.
- Copie funções e disposição, não a marca: nome próprio, sem logotipos nem ícones da Microsoft (os ícones Fluent MIT podem).

## Por app
1. `docs/<grupo>/<app>.md`: inventário de tudo que o original faz, página por página e aba por aba, como checklist: `[x]` feito e testado, `[ ]` não feito (com motivo), `2ª fase`. Consulte a documentação oficial se tiver dúvida.
2. Construa por importância. Melhor função completa que muitos botões rasos.
3. `tests/<grupo>/<app>.mjs` com `tests/harness.mjs`: aciona cada botão e confere o EFEITO (não só o clique), diálogos, salvar/reabrir, formato exportado relido, e o MCP. `skip` só com motivo real. Olhe os prints em `saida/` e corrija o visual.
4. Autoavaliação no fim do .md: nota de 0 a 10, o que ficou pior que o original, bugs conhecidos. Honesta: `[x]` sem teste é proibido.

## Máquina
- 16 GB de RAM, 3 agentes juntos. `CARGO_TARGET_DIR=target/<grupo>` e `cargo build -j 5 -p so-<grupo>`. Só build debug.
- Proibido abrir janela: nada de rodar o exe sem `serve`/`mcp`, `start`, navegador visível ou painel Browser. Só o harness.
- Comandos demorados: divida em partes independentes e rode em paralelo na mesma chamada (no máximo 3 navegadores). Cada script de teste fecha em cerca de 1 minuto; app grande vira vários arquivos. Não pule teste para ganhar tempo.
- IA em teste: uma chamada curta por app, com `gemma3:270m` (padrão do harness).
- Encerre só processos que você abriu. Não mexa fora da pasta do projeto, não apague o que não criou, não faça commit.
