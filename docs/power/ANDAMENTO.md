# Andamento do grupo power

**Em andamento.** Retomado em 29/12/2026.

**Meta do dono (23/12/2026): "quero todos em 100%".** Os cinco apps vão até zerar `[ ]` e `[~]`. Depois da validação, seguir direto para a paridade, sem parar na tabela. Continuam valendo as regras: `2ª fase` é o que só existe em rede; `inviável` e downloads vão para o dono decidir; `[x]` só com teste do efeito.

**Decisão do dono (23/12/2026, depois da tabela), nas palavras dele: "pode fazer tudo que falta parcial faltal inviaveis se vira 2 fase ate esta 1 pra 1".** Entram na construção os parciais, os que faltam, a 2ª fase e os 13 que estavam como inviáveis. Para os inviáveis, achar um caminho que funcione num computador comum e dizer no .md qual é a diferença. Baixar programa ou modelo, criar conta e enviar dados para fora continuam pedindo o sim dele, caso a caso.

Ordem combinada: validar Aplicativos, Fluxos e Agentes; encerrar com a tabela dos cinco apps; depois construir a paridade (Dados, BI, Aplicativos, Fluxos, Agentes, resto do Dados).

| App | Último teste (24/12/2026) | Situação |
|---|---|---|
| Dados | 203/203; 21/22 partes na rodada (1413,1 s) e a que faltava (`dados-esquema`, tempo da IA local) passou sozinha | publicado, paridade pendente |
| BI | 685/685; 36/37 partes na rodada (3001,8 s) e a que faltava (`bi-fontes-rede`) passou sozinha | publicado, paridade em construção |
| Aplicativos | 109/109, 5/5 partes, 140,6 s | publicado, paridade pendente |
| Fluxos | 279/280 no contador, 20/20 partes (`desk` e `atalhos` na repetição) | 1156 prontas, 221 em parte, 125 faltam, 226 na 2ª fase |
| Agentes | 280/280; 21/21 partes, 243,6 s (4 comandos cobertos na repetição de `cartoes` e `uso`) | publicado: 534 prontas, 316 em parte, 119 faltam, 313 na 2ª fase |

Cópia estável publicada em 24/12, à noite, com o BI até a fatia 4f e os Agentes novos.

## Onde parou (30/12/2026)
Ordem do bloco atual: Fluxos, Dados, Agentes e BI até 1 pra 1. O Aplicativos passou para o so-more em 29/12 (nota `more-aplicativos.md`; fontes em `_fonte/aplicativos/`); quem publica o power continua sendo esta conversa.
- Já no programa: processos de negócio, soluções, fluxos clássicos, scripts, atividades, tarefas, funções e plug-ins do Dados; imagens e extras do Fluxos; pacotes e ícones dos Agentes; temas, celular, painéis, metas e caminhos de relação do BI.
- BI escrito e ainda fora do programa. Ligar nesta ordem, cada um com `--faz`: `_fonte/p12.py` (calendários, objetos do modelo, telas de modelagem), `p10.py` (achados, teclas, editor), `p13.py` (medidas rápidas, atualização incremental), `p14.py` (idiomas e unidades dos números). Depois: ajustar a linha 18 de `tests/power/partes/bi-modelo.mjs` e pôr modelagem, achados, teclas, editor e rapidas em `tests/power/bi.mjs`.
- Em seguida no BI: modo direto e dual, agregações, diagramas do modelo, exportar e o resto da lista.
- Faltas de cada app com o número do item: `faltas.py <app>` gera `agora-<app>.txt`.

## BI, por fatia
1. Editor de consultas, linguagem M, fontes e dobra para o banco.
2. Funções DAX, consultas com DEFINE, funções do usuário, grupos de cálculo, papéis, parâmetros, hierarquias, grupos, pastas (`bi-dax`, `bi-objetos`).
3. Cálculos visuais, modelo como código TMDL, Ctrl+Espaço nas fórmulas dos cinco apps (`bi-visual`, `bi-codigo`).
4. Visuais, formatação e formatação condicional, fatias 4a a 4f. Publicado.

Máquina disputada: rodar com `SO_FILAS=1`. Parte que falha por tempo de espera precisa ser repetida sozinha antes de virar defeito.

4a fechada em 24/12 (eixos, moldura, fx, zoom, pincel, dica): partes `bi-eixos` e `bi-moldura` passam; `cargo test` 46/46.
4b fechada: detalhes de pizza e treemap, reprodução, linhas de referência, erros, previsão, anomalias, múltiplos pequenos e cor por regra (`bi-formas`, `bi-analise`).
4c fechada: tabela, matriz, minigráficos e formatação condicional (`bi-tabela-v`, `bi-matriz`).
4d fechada: cartões, cartão clássico, várias linhas, visual de imagem com estados e efeitos, imagens da web com permissão (`bi-cartao`).
4e e 4f fechadas: Gantt, mapas, visuais de IA, scripts, texto, botões e perguntas.

## Agentes, por fatia
Ordem nova (24/12): Agentes, Fluxos e Aplicativos antes do resto do BI e do Dados.
- A: editor, cartões, autoria, orquestração. B: conhecimento, ferramentas, prompts, servidores MCP, agentes ligados. C: avaliação, análise, atividades e gatilhos. D1: idiomas. D2: voz. E: habilidades, memória e ganchos. F: coleções e pacotes. G: arquivos na conversa. H: conversão, economia e estimativa. I: pasta de projeto. J: treino, intenções e criação por conversa. Fechadas e testadas.
- Falta: uso do computador, limites por turno, catálogo de ferramentas, detalhes de cartões, e o que depende dos Fluxos e dos Aplicativos.

## Paridade do Dados, por fatia
1. Filtros em árvore, datas relativas, ano fiscal, hierarquia, agregações (`dados-filtros`).
2. Propriedades de coluna (`dados-colunas`).
3. Grade: colunas, ordens, grupos, totais, letras, filtro por tabela relacionada (`dados-grade`).
4. Exibições, opções da grade, teclado, lista, linhas ligadas, FetchXML (`dados-exibicoes`).
5. Pesquisa em todas as tabelas (`dados-pesquisa`).
6. Razões de status, transições, mapeamento, lista ligada (`dados-status`).
7. Fórmulas: todas as funções do original e as das colunas calculadas (`dados-formulas`).
8. Duplicidade: regras, aviso ao salvar, busca de repetidos e mesclagem (`dados-duplicados`).
9. Formatos de coluna e aparência da tabela (`dados-aparencia`).
10. Desenhador de formulários, componentes e controles (`dados-formularios`, `dados-formularios2`).
11. Gráficos salvos e painéis, com clique, detalhamento, XML e painéis interativos (`dados-graficos`, `dados-paineis`).
12. Regras de negócio: desenhador, ramos encadeados, escopos, validação, recomendação (`dados-regras`).
13. Desenho visual das tabelas (`dados-tabelas`).
14. Moedas e câmbio (`dados-moedas`).

15. Datas: comportamento por coluna, UTC e fuso da pessoa (`dados-fusos`).
16. Colunas cumulativas.

## Depois do BI
1. Regenerar `docs/power/dados.md`, que não tem as fatias 15 e 16.
2. Resto do Dados: componentes e eventos de formulário (523 a 552), fluxos de dados (664 a 672), soluções (753 em diante), atalhos e configurações pessoais.
3. Paridade do BI, Aplicativos, Fluxos e Agentes, nessa ordem.
4. Um app só por vez em teste ou compilação: `SO_FILAS=1` e `CARGO_TARGET_DIR=target/power`.

Para refazer um .md: `gera-md.py <app>` e depois `node tests/power/totais.mjs <app>`.

Inventários e scripts: `C:\Users\Kaiqu\AppData\Roaming\Claude\side-session-notes\local_fef15c40-4f37-406e-b43a-8b5bee6fe4c9\power-inventarios`. Os scripts usam caminhos relativos: rodar de dentro dessa pasta.
