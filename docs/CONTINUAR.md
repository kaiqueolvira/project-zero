# Onde o SuperOffice está (retomado em 24/12/2026, 03:00)

Para retomar: na conversa principal, "continua o SuperOffice". Ela avisa as três conversas. O ponto exato de cada grupo está em `docs/<grupo>/ANDAMENTO.md`; esta seção vale sobre o que está mais abaixo.

## Situação
- Prévia em uso: `pronto/superoffice.exe` (30/12, compilada 10:34), 24 de 24 apps abrem, 2105 ferramentas, nada sai para a internet sozinho; power de 29/12 18:01, office de 29/12 23:09, more de 29/12 19:17, core com a Agenda em inglês. A de 29/12 22:26 ficou em `pronto/superoffice-anterior.exe`. Situação por app: `python tools/situacao.py`. Antes de cada troca: `tests/superoffice/tudo.mjs` (24 apps + MCP), `rede.mjs` (nada sai para a internet sozinho), `faixa.mjs` (altura da faixa) e `idioma.mjs` (Agenda em inglês). Defeito raro aberto na Agenda: `abrir_evento` abre editor vazio se o evento saiu da tela (com o so-more).
- Ícones em `assets/icones`, já no programa e no executável.
- Versão estável (`target/estavel`): power 29/12 18:01, office 29/12 23:09, more 29/12 19:17 (datas atuais em `target/estavel/*.txt`). Biblioteca acadrust (DWG no Diagramas): esperando o sim do dono; não usar antes.
- Paridade local em 24/12: Arquivos e Tarefas 100%; Agenda, Planos e Listas 99%; Notas 87%; Planilha 55%; Estúdio 55%; Slides 49%; Banco 45%; Publicador 44%; Dados 38%; Histórias 37%; Blocos 36%; Mídia 33%; Diagramas 28%; Texto 27% (contagem antiga); Quadro 22%; Vídeo 15%; Aplicativos 13%; Fluxos 11%; Agentes 7%; BI 6%. Assistente: quase tudo é IA.

## Ao retomar, nesta ordem
1. `bash tools/junta.sh PASTA_DA_COPIA` e `node tests/superoffice/tudo.mjs`; se os 24 passarem, conferir o ícone do exe e trocar o de `pronto/`, guardando o anterior.
2. Office: congelado para função nova até publicar com `tools/estavel.sh`. More: publicar antes do Blocos novo. Um app por vez.
3. Cores antigas escritas à mão: listas (`gerir.js`, `listas*.rs`, `listas_coleta.html`), notas (`notas.rs`, `notas_sai.rs`), quadro, blocos, banco, publicador (`mod.rs`, `.css`), `texto.css`.
4. Ver janela real: fechar gravando o pendente, abrir arquivo, nova janela.

## Decisões do dono
- Fazer tudo até 1 pra 1, inclusive parcial, 2ª fase e inviável (achar equivalente). Baixar, criar conta ou enviar dados para fora: pedir caso a caso.
- Sem o REA: só documentação oficial. IA do more fica para depois.
- Sem resposta ainda: incluir o Project; aviso da Agenda com o app fechado (iniciar com o Windows).

## Cuidados
- **Não apagar `target/`**: `target/more/novo/` guarda o código novo de Blocos e Mídia (não testado), que só existe lá, e `target/estavel/` as versões publicadas.
- BI: 52% (1.271 de 2.422 locais) em 24/12; o 6% acima é contagem antiga.
- Máquina com 16 GB e compilações de outros projetos: uma compilação ou parte de teste por vez. Disco C: com 72 GB livres em 24/12 (125 na véspera).

# Notas anteriores


Para retomar: na conversa principal, "continua o SuperOffice". Ela avisa as três conversas. O ponto exato de cada grupo está em `docs/<grupo>/ANDAMENTO.md`.

| Grupo | Situação |
|---|---|
| power | BI 200/200 e Dados 84/84 numa rodada, os dois a repetir (o código mudou depois). Aplicativos 3 de 5 partes; correções feitas, falta repetir. Fluxos e Agentes nunca passaram inteiros. |
| office | Texto 224/224. Planilha sem número anotado. Slides construído, falta fechar. Banco construído, 3 partes a repetir. Publicador só com a parte em Rust, sem tela. Diagramas só com inventário. |
| more | 13 apps construídos. Paridade 25% (603 de 2.749 prontas): `docs/more/PARIDADE.md`. A Agenda está no meio de uma reescrita e **não abre direito agora**; os outros 12 não foram mexidos nessa etapa. |

## Decisões do dono
- 1 pra 1 com os originais, tudo até 100%.
- Tarefas cobre o To Do e o novo "Minhas tarefas". A parte de IA do grupo more fica fora por enquanto.

## Base: fazer primeiro ao retomar
- [x] `so.js`: comando desligado não captura mais tecla de edição (teste em `tests/demo/base.mjs`). O grupo power tira o contorno dele.
- [ ] Rodar `node --check crates/core/ui/shared/so.js` depois de qualquer mudança: a tela é lida do disco e afeta todos na hora.
- [ ] Ver `so.novaJanela` e `so.abrirArquivo` numa janela real (só foram testados sem tela).
- [ ] Rodar na base nova os 7 apps do more que faltaram: assistente, agenda, planos, blocos, historias, estudio, video.
- [ ] Juntar os três grupos em `crates/superoffice` e ligar o MCP no Claude Code.

## Esperando o dono autorizar
- Iniciar com o Windows (lembrete com o app fechado), atalho global, associar arquivos no Windows, baixar modelos de fala e imagem.
