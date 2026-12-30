# Segurança do Windows: funções do original e situação aqui

O motor antivírus continua sendo o Microsoft Defender do Windows. O original também é só um painel; este é outro painel sobre as mesmas APIs (WMI `MSFT_Mp*`, INetFwPolicy2, Central de Segurança, registro).

Legenda:
- **testado**: a leitura foi feita de verdade nesta máquina (só leitura) e a tela foi vista no palco.
- **não testado de verdade**: o código está escrito e os testes conferem validação e parâmetros, mas a mudança nunca foi executada, para não mexer na segurança do dono.
- **não dá**: fica de fora, com o motivo.

| Função do original | Situação | Observação |
|---|---|---|
| Início com o estado de cada área | testado | |
| Ameaças atuais | testado (leitura) | Nenhuma ameaça nesta máquina: a lista cheia só foi vista com dados de exemplo. Sem administrador o Windows pode esconder itens; há "Ler como administrador" |
| Quarentena / remover ameaça ativa | não testado de verdade | O Defender só aceita de outros programas "tratar todas as ativas"; o diálogo avisa |
| Permitir / deixar de permitir ameaça | não testado de verdade | `ThreatIDDefaultAction` |
| Ler como administrador (exclusões, apps permitidos, TPM) | não testado de verdade | Pede UAC; não foi aberto durante o trabalho |
| Remover item já em quarentena | não dá | O Defender não oferece isso a outros programas; o botão abre a tela original |
| Restaurar da quarentena | não testado de verdade | Pelo `MpCmdRun -Restore` (não existe no WMI) |
| Verificação rápida, completa, personalizada, offline | não testado de verdade | `MSFT_MpScan`, `MSFT_MpWDOScan` |
| Progresso | não testado de verdade | Mostra tempo decorrido. O Defender não entrega porcentagem pelo WMI, então não há porcentagem inventada |
| Cancelar verificação | não testado de verdade | `MpCmdRun -Scan -Cancel` |
| Última verificação | testado | |
| Histórico com filtros e detalhes | testado | Detecções do WMI + registro de eventos do Defender (300 mais novos) |
| Tempo real, nuvem, amostra, unidade de desenvolvimento | leitura testada; mudança não testada de verdade | Com a Proteção contra Adulteração ligada, desligar tempo real e nuvem é recusado e explicado |
| Proteção contra adulteração | leitura testada; mudar **não dá** | O Windows só deixa pela tela original (atalho) |
| Exclusões de pasta, tipo e processo | não testado de verdade | A lista só aparece para administrador. Arquivo único: pelo caminho da pasta |
| Atualizar inteligência de segurança | versão testada; atualização não testada de verdade | Quem baixa é o Defender |
| Acesso controlado a pastas, pastas protegidas, apps permitidos | leitura de estado e pastas testada; mudança não testada de verdade | A lista de apps permitidos só aparece para administrador nesta máquina, e essa leitura não foi testada |
| Recuperação de arquivos com OneDrive | não dá | Depende da nuvem |
| Windows Hello, bloqueio dinâmico | testado (leitura) | Mudar é nas Configurações (atalho) |
| Firewall: perfis, redes, bloquear entradas, avisos | leitura testada; mudança não testada de verdade | |
| Permitir app pelo firewall | leitura testada; mudança não testada de verdade | |
| Restaurar padrões do firewall | não testado de verdade | |
| Firewall avançado | feito | Abre o app `firewall` irmão, ou `wf.msc` se ele não estiver instalado |
| SmartScreen (apps, Edge, Store), apps indesejados | leitura testada; mudança não testada de verdade | |
| Controle inteligente de aplicativos | leitura testada; mudar **não dá** | Desligar não tem volta sem reinstalar o Windows; fica no original |
| Proteção contra phishing | não dá | Só atalho: não há leitura documentada do estado do usuário |
| Proteção contra exploração, sistema (7) | leitura testada; mudança não testada de verdade | |
| Proteção contra exploração, por programa (22 opções) | 16 com leitura testada; as outras 6 com leitura do XML testada; mudança não testada de verdade | EAF, IAF, StackPivot, CallerCheck, SimExec e processos filhos passam pelo comando oficial `Set-ProcessMitigation` |
| Modo de auditoria (só registrar), 12 opções | leitura do XML testada; mudança não testada de verdade | Mesmo comando oficial |
| Exportar e importar a configuração em XML | formato e recusa de arquivo errado testados; usar não testado de verdade | Mesmo formato do Windows. Exportar não pede administrador; importar pede e confirma antes |
| Módulos do EAF+, assinatura da Store, exportações suprimidas e outras subopções | não feito | Dá para trazer pelo XML |
| Isolamento de núcleo, integridade de memória, VBS, LSA, lista de drivers | leitura testada; mudança não testada de verdade | LSA só no original. A conferência de drivers incompatíveis só existe no original |
| Proteção de DMA do kernel, firmware (SMM) | feito: diz se o computador oferece | A leitura documentada (`Win32_DeviceGuard`) não diz se está em uso |
| Processador de segurança (TPM) | versão testada | Fabricante só com administrador. Limpar o TPM fica no original: pode bloquear dados |
| Inicialização Segura | testado | Muda no firmware |
| Desempenho e integridade | testado | Discos, bateria, falhas de apps em 7 dias, serviço de hora, drivers com erro |
| Reinstalar o Windows | feito | Atalho para Recuperação |
| Opções da família | feito | Atalho; o controle é no site da Microsoft |
| Notificações | leitura testada; mudança não testada de verdade | |
| Provedores de segurança | testado | |
| Copilot e recursos de nuvem | não dá | De propósito: sem IA e sem rede |

## Segurança do próprio app
- Uma única função faz mudanças (`acoes::executar`), com lista fechada de ações e parâmetros validados; em teste ela recusa tudo.
- Administrador só na hora: o próprio exe reabre com `runas`, faz uma ação e sai. Nada passa por shell, menos o módulo oficial de proteção contra exploração: o comando é fixo, os valores vão por variável de ambiente, e o PowerShell e o módulo vêm da pasta do sistema com o ambiente limpo.
- Toda ação que desliga proteção, cria exclusão, solta ameaça ou reinicia tem diálogo dizendo o que fica exposto.
- Depois de mudar, o estado é relido e o aviso diz se o Windows aplicou ou não.
- Valor que não pode ser lido aparece como "Não disponível sem administrador" ou com o erro.
