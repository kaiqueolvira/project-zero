## Autoavaliação
Último teste na tela, em 24/12/2026: 21 de 21 partes na rodada completa (243,6 s), com 276 de 280 comandos acionados. Os 4 restantes foram cobertos em seguida, repetindo sozinhas as partes `cartoes` e `uso`, que passaram: 280 de 280. Testes internos dos agentes: 71 de 71.

**Nota: 6/10** pela régua da paridade. Dá para montar um agente com tópicos, orquestração, ferramentas, agentes filhos, servidores MCP, conhecimento, prompts, memória, ganchos, voz, idiomas e pacotes, testar com rastro, avaliar e acompanhar o uso.

Pior que o original:
- A IA local é menor que a da nuvem: escolher tópico, planejar e responder com fontes erra mais. Os testes conferem o caminho com respostas de mentira, não a qualidade do modelo.
- Voz: a fala do agente usa as vozes do Windows. A pessoa digita ou usa o ditado do Windows (Win+H); o reconhecimento do navegador manda o áudio para a nuvem, por isso ficou de fora.
- O modelo treinado de intenções compara palavras; é mais simples que o do original e não vai junto no arquivo exportado.
- A análise de planilhas usa um cálculo próprio, não Python. A previsão é uma reta, sem estação do ano.
- Falta o uso do computador (mouse e teclado) e os canais de publicação.

Limitações conhecidas:
- Perguntas das entradas do tópico, opções de campos de formulário e textos de voz não entram na tradução.
- Duas teclas iguais em ouvintes diferentes não geram aviso.
- Importar instruções de um arquivo respeita o limite de 8.000 letras.
- Limpar as variáveis globais deixa vazio, não volta ao valor inicial.
- Economia e uso do mês são projeções.
- "Abrir" num fluxo criado por conversa abre o app Fluxos, não o fluxo.
- Um erro repetido na janela do cartão aparece duas vezes.

Corrigidos nesta rodada: o desenho cobria o título ao seguir o teste; a tecla curta disparava antes da combinação maior; o aviso de treino ficava na tela depois de treinar; a caixa de criar conversando cortava embaixo.
