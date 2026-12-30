# Firewall: funções do original e situação aqui

Equivale ao "Firewall do Windows com Segurança Avançada" (`wf.msc`). O firewall continua sendo o do Windows: este app lê e escreve pela mesma API (`INetFwPolicy2`) e, para regras de conexão e arquivos de política, pelo WMI e pelo `netsh` do Windows.

- **testado (leitura)**: lido de verdade neste PC, sem mudar nada.
- **feito, não testado de verdade**: escrito, com validação e parâmetros testados, mas nunca executado, para não mexer no firewall do dono.
- **não dá**: fica de fora, com o motivo.
- **não feito**: daria para fazer, mas ficou de fora desta versão.

| Função do original | Situação | Observação |
|---|---|---|
| Estado dos três perfis e qual está em uso | testado (leitura) | |
| Propriedades do perfil: ligado, entrada, saída, avisos, difusão, registro, placas de fora | leitura testada; mudar não testado de verdade | |
| Regras de entrada e de saída | testado (leitura) | |
| Filtros por perfil, estado, ação e grupo; busca; ordem | feito e testado | |
| Salvar a lista em texto | feito, não testado de verdade | Abre a janela de arquivo do Windows |
| Assistente de regra: programa, porta, predefinida, personalizada | passos e validação testados; criar não testado de verdade | |
| Propriedades da regra: geral, programa e serviço, protocolo, portas, ICMP, endereços, perfis, interfaces, borda, usuários e computadores | conversão testada, inclusive no componente do Windows só em memória; salvar não testado de verdade | O que não tem campo na tela é mantido como estava |
| Ativar, desativar, duplicar, excluir, em lote | feito, não testado de verdade | Excluir confirma antes |
| Permitir só se for segura (IPsec) | feito, não testado de verdade | |
| Regras de segurança de conexão: ver, criar, ligar, excluir | feito, não testado de verdade | O Windows só mostra a administradores |
| Isolamento, isenção, servidor a servidor, túnel | parâmetros testados; criar não testado de verdade | |
| Chave pré-compartilhada e certificado nessas regras | não dá | A chave teria de passar na linha de comando, onde outros programas podem ver |
| Editar uma regra de conexão existente | comparação e parâmetros testados; salvar não testado de verdade | Só o que mudou é enviado. Portas, certificados e criptografia não aparecem e ficam como estão. Regras com nome repetido não são editadas |
| Monitoramento: regras em vigor, registro, associações IPsec | regras testadas (leitura); associações não testadas de verdade | As associações pedem administrador |
| Exportar, importar e restaurar a política | feito, não testado de verdade | Importar e restaurar confirmam antes |
| Outro computador, política de grupo, coluna de ações do MMC | não dá | Recurso do console de administração, não do firewall |

## Segurança do próprio app
- Só `acoes::executar` muda alguma coisa: lista fechada de ações, tudo validado, e em teste recusa sempre.
- Administrador só na hora: o próprio exe reabre com `runas`, faz uma ação e sai. A janela nunca roda elevada.
- Nada passa por shell; o `netsh` é chamado pelo caminho completo e com argumentos separados.
- Toda mudança que abre o computador ou apaga regras diz o que acontece antes de confirmar.
