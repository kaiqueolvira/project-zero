# Frentes da paridade (23/12/2026)

O dono pediu, nas palavras dele: "pode fazer tudo que falta parcial faltal inviaveis se vira 2 fase ate esta 1 pra 1". Vale para os seis apps: tudo que não está `existe` no inventário é para construir, incluindo `2fase` e `inviavel` (achar equivalente local honesto).

| Frente | Apps | Arquivos que pode editar |
|---|---|---|
| Texto | texto | `src/texto`, `ui/texto`, `tests/office/texto*` |
| Banco | banco | `src/banco`, `ui/banco`, `tests/office/banco*` |
| Planilha | planilha | `src/planilha`, `ui/planilha`, `tests/office/planilha*`, `calc.mjs` |
| Cena | diagramas, publicador, slides | `src/{diagramas,publicador,slides,cena}`, `ui/{diagramas,publicador,slides}`, `ui/comum/cena*`, `tests/office/{diagramas,publicador,slides,cena}*` |

Cada frente também edita o próprio `docs/office/auditoria/<app>.tsv`. Compartilhados (`src/comum.rs`, `src/lib.rs`, `ui/comum/comum.js`, `ui/comum/comum.css`, `tests/office/util.mjs`): só acrescentar algo novo, sem mudar o que existe, com edição pequena e conferida na hora. `crates/core`, `crates/power`, `crates/more`, `Cargo.toml` da raiz e `tests/harness.mjs`: nunca.

## Método
1. Ler `docs/REGRAS.md` (o trecho que manda pular 2ª fase e inviável foi revogado pelo pedido acima), `docs/office/<app>.md` e listar do `.tsv` o que tem a coluna 3 diferente de `existe`. Colunas: aba, nome, estado, nota, fonte, prova código, prova teste.
2. Construir em lotes de 25 a 60 itens afins. Função completa de verdade: tela + arquivo real gravado e relido + exportação/PDF quando muda o desenho + desfazer. MCP: tudo que muda o documento precisa ser alcançável por comando MCP (editar o modelo já serve quando o comando genérico cobre e descreve o campo novo).
3. Teste do EFEITO de cada item (não só o clique), em arquivo novo `tests/office/<app>.<parte>.mjs` de cerca de 1 minuto, incluído na lista de `<app>.mjs`. Arquivos gravados são conferidos por biblioteca independente em Python (`python()` de `util.mjs`).
4. Marcar no `.tsv` com `auditoria/marca.py` (provas = trecho literal de 6+ caracteres do código e do teste), conferir com `confere.py <app>`. `existe` sem teste é proibido; o que ficou pela metade continua `parcial` com a nota do que falta.
5. No fim: app inteiro verde, prints olhados, `gera.py`, Autoavaliação honesta no `.md`.

## Regras de máquina
- Uma compilação ou uma parte de teste por vez entre TODAS as frentes. Use só `bash tests/office/vez.sh compila | testa <app.parte>… | app <app>`, sempre com `run_in_background` (espera a vez sozinho; você é avisado ao terminar; não fique consultando). Nunca chame `cargo` nem `node <teste>` por fora.
- Não deixe Rust quebrado: outra frente usa a mesma compilação. Escreva o módulo, compile logo e conserte. Se o erro for em arquivo de outra frente, espere um minuto e tente de novo.
- A tela é lida do disco (não recompila), então não edite a tela do app enquanto o teste dele roda.
- Sem dependência nova (nada de baixar). Declarar em `crates/office/Cargo.toml` uma crate que já está no `Cargo.lock`, na mesma versão, pode (ex.: `rustybuzz`, que já vinha com o `usvg`). Se um item só sai com download (modelo, programa, dados), faça a melhor alternativa sem download: algoritmo próprio, recursos que o Windows já traz (fala, OCR e tinta por WinRT/SAPI via PowerShell oculto), IA local já instalada. O que sobrar vai para `docs/office/DOWNLOADS.md` com nome, fonte e tamanho, para o dono decidir.
- Nada na tela do dono: nunca abrir o Office, janela, navegador visível ou diálogo nativo; impressão só gera PDF; nenhum som nos testes.
- Não encerrar processo que não abriu, não apagar o que não criou, sem commit.
- Copiar função e disposição, não a marca; dados licenciados (PANTONE) não.
- Código compacto no estilo do que já existe, comentários e textos em português do Brasil.
