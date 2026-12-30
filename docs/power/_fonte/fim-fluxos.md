## Autoavaliação
Último teste: 20 de 20 partes de tela em 29/12/2026. Na rodada completa passaram 18; `desk` e `atalhos` falharam por um defeito real de clique duplo, corrigido, e passaram na repetição. O contador marcou 279 de 280 comandos: `dk_modulos` é acionado em `fluxos-modulos`, mas a contagem se perdia ao trocar de página (corrigido no teste; a rodada completa não foi refeita). Testes internos: 64 passaram e 1 falhou (`depurador`), corrigido e repetido sem falha.

**Nota: 6/10** pela régua da paridade. O designer de desktop, o depurador, o editor de nuvem, os conectores, a mineração, as filas e as soluções funcionam e têm teste. Falta cerca de um quinto das funções, e outra parte só existe em rede.

Pior que o original:
- Os gatilhos e as agendas só valem com o SuperOffice aberto.
- Mouse, teclado, janelas, SAP e Access foram construídos, mas nunca rodaram de verdade aqui: nos testes são simulados para não mexer na tela da pessoa.
- Criar fluxo por descrição e as ações de IA dependem do modelo local, que erra mais que o da nuvem.
- As fórmulas de uma planilha não são recalculadas pela ação de Excel; o valor muda quando a planilha é aberta.
- O leitor de texto em imagem usa o que já estiver instalado no Windows.

Diferenças propositais:
- Toda ação que mexe no computador ou sai para a rede pede autorização, e mudar o fluxo derruba a autorização.
- Os scripts e módulos rodam no .NET que já vem no Windows, com C# 5.
- Um campo que só tem `@{expressão}` mantém o tipo do valor; no original ele vira texto.

Escrito e ainda fora do programa (não conta como pronto): imagens e coleções, agenda de fluxos de desktop, vídeo da falha, ação generativa, próximas ações sugeridas, atividade respondida pela IA e levada ao BI, ações favoritas, ordem dos subfluxos e filtro de variáveis.

Bugs conhecidos: nenhum aberto que os testes tenham mostrado. Mouse, teclado e janelas de verdade não foram testados, então pode haver defeito ali.

Corrigidos nesta validação: clicar, usar o teclado e clicar de novo abria a ação como se fosse duplo clique; o duplo clique de verdade não abria a ação; faltava o botão Autorizar nos fluxos de desktop; o depurador e a fila da máquina não funcionavam entre dois programas; restaurar um fluxo excluído; a paginação do Excel era ignorada; laços paralelos aninhados embaralhavam a ordem; a tela recarregava sem parar depois de um gatilho; a ação "Formulário personalizado" não abria; "Executar daqui" falhava com variáveis de ações puladas; o comando de expressão aparecia no app Agentes, onde não funciona. Antes: a Central de automação contava dias errados; "Ajustar à tela" deixava parte do fluxo de fora; o depurador seguia dizendo "Em execução" ao parar duas vezes no mesmo ponto.
