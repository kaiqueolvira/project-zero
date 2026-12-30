# Executar: funções do Win+R original

"Testado" aqui quer dizer: visto no app compilado, numa área de trabalho escondida e em modo de
teste, ou coberto por teste automático (quando for só isso, está escrito). Em modo de teste nenhum
programa é aberto: a barra mostra o que seria aberto.

## Feito e testado
- Janela pequena no canto de baixo, à esquerda, com "Abrir", OK, Cancelar e Procurar.
- Último comando já escrito e selecionado ao abrir.
- Lista do histórico (F4 ou seta do campo), setas para escolher, X para tirar um item, até 26 itens.
- Sugestões ao digitar: histórico, comandos do PATH, variáveis e pastas; Tab completa.
- Comandos do PATH e variáveis `%VAR%`: o aviso "encontrado / não encontrado" aparece enquanto se digita.
- Erro de "não pode encontrar" com o texto do Windows; o comando continua no campo.
- Ctrl+Shift+Enter chega ao pedido como administrador (o UAC em si está na lista de baixo).
- Aspas e argumentos, endereços da internet, `shell:` e `ms-settings:` (só teste automático da leitura da linha).
- Desligar o histórico e limpar; as escolhas ficam gravadas.
- Tela de Tema.

## Feito, não testado de verdade
- Abrir programas, pastas, documentos e endereços (`ShellExecuteExW`): abriria coisas no PC do dono.
- Comandos registrados em App Paths: o código lê o registro, mas não conferi um que só exista lá.
- Pergunta de administrador (UAC): não pode ser disparada no teste.
- Procurar: a janela de arquivos do Windows não foi aberta.
- "Usar Win+R para abrir este Executar", modo residente e início com o Windows: o gancho de teclado
  e o registro são travados em teste. A regra (só Win+R, sem abrir o Iniciar) tem teste automático.
- Importar do Windows: em teste usa dados inventados. A leitura do histórico real nunca rodou.
  O histórico do Windows só é lido, e só quando a pessoa pede.

## Não dá, ou ficou de fora
- "Executar em espaço de memória separado": só existia para programas de 16 bits.
- Sugestões em pastas de rede (`\\servidor`): de propósito, porque consultar enquanto se digita
  mandaria o login do Windows para o servidor. O caminho ainda pode ser executado com Enter.
