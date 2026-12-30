# Assistente (equivale ao Copilot)

Teste: `node tests/more/assistente.mjs` · último resultado: **31/31 comandos, 2/2 partes**.
`[x]` feito e testado · `[ ]` não feito · `2ª fase` depende de rede.

## Conversa
- [x] Perguntar, outra resposta, ajustar (curta, longa, formal, simples, em lista), editar a pergunta, avaliar, copiar
- [x] Histórico com busca, fixar, renomear, apagadas e restaurar · [x] tom e instruções por conversa
- [x] Exportar .md, .txt, .html e .json · [x] prompts prontos e salvos
- [ ] Resposta aparecendo aos poucos: o core só devolve o texto pronto
- [ ] Parar uma resposta no meio

## Arquivos
- [x] Texto, .docx, .xlsx, .pptx e .pdf com texto; ver o que foi lido · [x] juntar do app Arquivos
- [x] Resumir um arquivo e perguntar sobre ele; a resposta mostra os trechos que a IA recebeu
- Soltar arquivos do Windows na janela: existe, mas sem teste automático
- [ ] PDF escaneado, imagem e voz
- [ ] Agir nos outros apps: hoje isso é feito por quem usa o MCP

## Limites
Tudo roda no Ollama da máquina. A qualidade depende do modelo escolhido; os testes usam o menor (`gemma3:270m`) e conferem o caminho, não a qualidade do texto. A busca nos arquivos é por palavras, não por sentido.
- `2ª fase`: busca na web, e-mail e reuniões da empresa

## Autoavaliação: 7
Modelos pequenos às vezes devolvem resposta vazia. O app pede mais uma vez e, se vier vazia de novo, mostra o erro e guarda a pergunta.
