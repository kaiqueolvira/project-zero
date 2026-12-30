## Autoavaliação
Último teste: 203 de 203 comandos acionados, 22 de 22 partes, numa rodada só, repetida em 29/12/2026.

**Nota: 5/10** pela régua da paridade. O que existe funciona e tem teste, mas ainda cobre menos da metade das funções, contando as parciais.

Pior que o original:
- Sem fluxos de processo de negócio, variáveis de ambiente e tabelas de atividade.
- Formulários: sem scripts, sem formulário incorporado, sem calendário e sem controles de terceiros.
- Linha do tempo só tem notas simples e auditoria.
- Solução usa formato próprio (`.sodados`), sem versão nem camadas.
- Regras de negócio: sem tradução das mensagens de erro.
- Gráficos rápidos e resumos em moeda usam sempre R$; o câmbio por registro só aparece no texto do registro.

Diferenças propositais:
- Salvar já vale na hora; não existe a etapa de publicar.
- A moeda do registro é uma escolha do cadastro, não uma pesquisa em outra tabela.
- O desenho das tabelas não apaga nada ao tirar um cartão; excluir a tabela é outro comando, com confirmação.
- O desenho aceita os tipos de coluna e de relação que o original recusa ali.

Bugs conhecidos: nenhum aberto entre os que os testes cobrem.
