# Defeitos prováveis achados na auditoria de 22/12/2026
Vistos na leitura do código, **não reproduzidos**. Reproduza com um teste antes de corrigir; entram na fila junto com o app.

## Agenda
Nenhum conhecido em 23/12/2026. Os dez que estavam aqui foram corrigidos; `provas_fim.mjs` (`defeitos`), as outras partes da Agenda e os testes unitários cobrem as correções.

## Notas
- Papel, Estilo, Fonte e Tamanho nunca mostram o valor atual; numa página quadriculada, escolher "Liso" não faz nada.
- Cor do texto e realce têm uma cor só.
- Ctrl+1 pela segunda vez tira a marca em vez de concluir; Ctrl+4 e Ctrl+6 põem marcas diferentes do original; só uma marca por linha.
- Mover ou excluir página não leva as subpáginas.
- Excluir seção manda as páginas soltas para a lixeira; a seção não volta.
- Ctrl+Z no texto usa o histórico do navegador; o botão usa o do app.
- Conhecido: se o MCP mudar a caixa que está sendo digitada, vale o último a gravar.

## Tarefas
- Arrastar uma lista para outro grupo muda a ordem, mas não o grupo.
- O teste arrasta uma tarefa e não confere a nova ordem; "Importante" e quatro das cinco ordenações não têm teste.
- Conhecido: digitar em "A cada" durante o redesenho junta os números.

## Planos
- Gráficos ignoram o filtro ligado.
- Com filtro por pessoa, a lista de pessoas mostra só quem está nos cartões já filtrados.
- Tirar o vencimento de um cartão que se repete não encerra a repetição.
- Cartões não recebem foco pelo teclado.

## Listas
- "Cores por valor" pode ser configurada em tipos onde a tela nunca aplica a cor.
- "Novo item" deixa de fora colunas obrigatórias de imagem e de múltipla escolha: a criação deve falhar.
- Mínimo e máximo de número só pelo MCP.

## Quadro
- `.svg` e `.png` exportados não desenham as reações.
- A cor da linha muda também a cor do texto.
- Objetos não recebem foco pelo teclado. Ctrl+V só cola o que foi copiado no próprio quadro.

## Blocos
- Duplicar página mantém os componentes ligados: editar a cópia muda o original.
- O teste de versões passa sem conferir nada se a janela não abrir.
- Numeração exportada junta itens de níveis diferentes; o `.html` traz só o nome dos anexos.
- Votação: cada clique soma um voto e não dá para retirar.

## Histórias
- No modo vertical, Espaço, PageDown, PageUp e setas laterais ficam bloqueados, inclusive no `.html` exportado.
- Texto alternativo de imagem de grupo só pelo MCP.

## Estúdio
- Com camadas copiadas no app e uma imagem na área de transferência, Ctrl+V pode colar as duas.

## Vídeo
- Mudar a velocidade muda o tom da voz. "Separar o som" perde o fade.
- Não há copiar e colar nem Esc; itens da linha do tempo não recebem foco.

## Mídia
- A barra do tempo responde só ao clique, não ao arrastar.

## Arquivos
- Aceita pasta inteira, mas não há botão para escolher uma. PDF e Office só baixam ao abrir. Não há Refazer.

## Assistente
- O teste do pedido sugerido usa `.catch()` e pode esconder falha; o de copiar resposta não confere a área de transferência.

## Comum
- `ui/comum/comum.js` ignora quase todo atalho enquanto se digita, o que trava boa parte dos atalhos que faltam.
