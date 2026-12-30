# Paridade 1 pra 1 do grupo more

Feito a partir da documentação oficial, função por função. "Pronto" conta só as funções que cabem numa máquina só.

| App | Original | Total | Existe | Parcial | Falta | 2ª fase | Inviável | IA, depois | Pronto | Nota |
|---|---|---|---|---|---|---|---|---|---|---|
| Agenda | Outlook | 584 | 567 | 1 | 0 | 0 | 2 | 14 | 99% | 9,9 |
| Arquivos | OneDrive | 149 | 132 | 0 | 0 | 0 | 0 | 17 | 100% | 10,0 |
| Notas | OneNote | 399 | 382 | 0 | 0 | 0 | 0 | 17 | 100% | 10,0 |
| Tarefas | To Do | 107 | 107 | 0 | 0 | 0 | 0 | 0 | 100% | 10,0 |
| Planos | Planner | 185 | 179 | 0 | 0 | 0 | 0 | 6 | 100% | 10,0 |
| Assistente | Copilot | 135 | 28 | 0 | 0 | 0 | 0 | 107 | 100% | 10,0 |
| Listas | Lists | 294 | 293 | 0 | 0 | 0 | 0 | 1 | 100% | 10,0 |
| Quadro | Whiteboard | 164 | 160 | 0 | 0 | 0 | 0 | 4 | 100% | 10,0 |
| Vídeo | Clipchamp | 245 | 233 | 0 | 0 | 0 | 0 | 12 | 100% | 10,0 |
| Mídia | Stream | 137 | 129 | 0 | 0 | 0 | 0 | 8 | 100% | 10,0 |
| Blocos | Loop | 173 | 168 | 0 | 0 | 0 | 0 | 5 | 100% | 10,0 |
| Estúdio | Designer | 58 | 32 | 0 | 0 | 0 | 1 | 25 | 100% | 10,0 |
| Histórias | Sway | 119 | 119 | 0 | 0 | 0 | 0 | 0 | 100% | 10,0 |
| **Total** | | **2749** | **2529** | **1** | **0** | **0** | **3** | **216** | **99%** | |

A ordem da tabela é a ordem de construção: do mais usado para o menos usado.

## Limites desta auditoria
- O support.microsoft.com passou a recusar a leitura (erro 403) no meio do trabalho. Parte das fontes foi vista só no resumo da busca. Confira a página antes de construir algo que dependa de detalhe fino.
- Não há página oficial que liste a faixa de cada app botão por botão: pode faltar alguma função pequena.
- Estúdio está subcontado: a ajuda oficial quase não descreve o editor atual do Designer. Para fechar, alguém precisa olhar o original com uma conta.
- O verificador garante que cada prova existe no código e no teste; se ela prova mesmo a função, só foi olhado por amostra.

## Para o dono decidir

- Decidido em 22/12/2026: Tarefas cobre o To Do de hoje e a nova visão "Minhas tarefas" do Planner; a IA fica para depois; o alvo é 100%, sem falta nem parcial.
- **Aviso da Agenda com o app fechado:** só falta autorizar que o app rode em segundo plano junto com o Windows.
- **Idioma da interface:** a Agenda tem inglês (30/12). Os outros apps seguem só em português; cada um precisa do seu dicionário em `crates/core/ui/shared/idiomas/`.
- **Funções abaixo:** aceitar a opção indicada, baixar o que falta ou deixar de fora.

| App | Função | Motivo e opção |
|---|---|---|
| Agenda | Importar e exportar regras no arquivo .rwz | o .rwz só abre no Outlook clássico e não há especificação pública; no lugar, as regras saem e entram por arquivo .json próprio (pronto e testado) |
| Agenda | Suplementos COM | carregam o modelo de objetos do Outlook, que só existe com o Office instalado; opção para o dono: ferramentas pelo MCP |
| Estúdio | Entrar com conta Microsoft | sem contas por decisão do dono; o nome da pessoa e o que é compartilhado vêm da pasta da equipe |
