# 04 · Plano por parte

Uma linha por parte do [mapa](01-mapa-do-sistema.md). Quando a parte começa, as tarefas viram requisitos numerados na spec dela.

**Estados:** *a fazer*; *parcial* = funciona e foi comparada, mas ainda há critério de aceite aberto na spec; *pronta* = todos os critérios cumpridos e spec revisada por uma pessoa.

"Depende de" indica o que precisa existir, ao menos em versão mínima, antes de começar. Na trilha principal, o kernel é substituído pela camada de plataforma no Linux.

## Fase 1 · Formatos

| ID | Parte | Depende de | Tarefas | Prova | Estado |
|---|---|---|---|---|---|
| F01 | Atalho `.lnk` | — | Destino de rede; destino pela lista de IDs | Mesmo destino que o Windows em atalhos locais e de rede | parcial |
| F02 | Executável PE/COFF | — | Conferir relocações e encaminhadas; tolerâncias | Mesmas tabelas que o carregador real | parcial |
| F03 | Recursos (ícones, diálogos, versão, strings) | F02 | Árvore; textos; versão; ícones; diálogos e menus | Mesmos bytes que a API de recursos | parcial |
| F04 | Texto do registro `.reg` | — | Outras páginas de código; gravação | Importar dá o mesmo registro | parcial |
| F06 | Composto OLE (CFB) | — | Leitura; depois gravação | Mesma árvore e bytes que a API de armazenamento | parcial |

## Fase 2 · Primeiro `.exe`

| ID | Parte | Depende de | Tarefas | Prova | Estado |
|---|---|---|---|---|---|
| F05 | Hive binário do registro | F04 | Recuperação por log | Hive gerado pelo Windows lido igual à API | parcial |
| F10 | Tabelas NLS e regras Unicode | — | Maiúsculas; ordenação; páginas de código | Comparação de textos igual em todo o Unicode básico | a fazer |
| N01 | Carregador PE: relocação, importações, TLS | F02 | Mapear; relocar; ligar importações; TLS | Executa "olá mundo" sem CRT | parcial |
| N02 | Ordem de busca de DLL e redirecionamento de API sets | N01 | Outros api sets; manifestos | Mesma DLL escolhida que o Windows | parcial |
| N03 | Heap | N01, N04 | Heaps executáveis; resumo do heap | Testes de estresse em várias threads | parcial |
| N04 | Exceções estruturadas (x64) | N01 | Tabelas criadas em tempo de execução; ponteiro ruim nas nossas funções | Exceções C e C++ capturadas igual | parcial |
| N05 | Sincronização em modo usuário | N01 | Nomes e handles entre processos | Teste de concorrência sem travar | parcial |
| A01 | Arquivos, diretórios e caminhos | N01 | Trava de trechos; datas; versões `A`; partilha entre processos | Mesmos retornos e códigos de erro | parcial |
| A02 | Processos, threads e ambiente | N01 | Herdar eventos e mutex; pipes com nome; suspender thread em execução | Um programa inicia outro e lê sua saída | parcial |
| A03 | Memória e módulos | N01 | Memória de outro processo; Toolhelp; `.mui` | Mesmos retornos e códigos de erro | parcial |
| A04 | Console e pseudoconsole | A02 | Pseudoconsole; console partilhado entre processos | Programa interativo de console funciona | parcial |
| A05 | Registro (API) | F04, F05, N01 | Segurança das chaves; salvar e restaurar; transações; visão de 32 bits | Mesmos retornos que a API real | parcial |
| A06 | Texto, locale e conversões | F10, N01 | Conversões; comparação; formatos regionais | Mesmo resultado para lista ampla de idiomas | a fazer |
| A07 | Biblioteca C universal | A01, A02, A03, A06 | Memória; texto; arquivos; matemática; início | Programa C comum roda sem mudança | parcial |
| A08 | Tempo e fusos horários | N01 | Funções de fuso da `advapi32` | Datas iguais de 1601 a 2100 | parcial |
| U02 | Interpretador de comandos compatível com `.bat` | A01, A02, A04 | Análise; variáveis; laços; redirecionamento | Mesma saída em scripts de teste | a fazer |
| U06 | Utilitários de linha de comando | A01, A02 | Arquivos; processos; rede, só depois de R02 | Mesmos resultados nos casos de teste | a fazer |

## Fase 3 · Serviços e comunicação

| ID | Parte | Depende de | Tarefas | Prova | Estado |
|---|---|---|---|---|---|
| N06 | Pool de threads | N05 | Tarefas; temporizadores; esperas | Mesma ordem de garantias documentada | a fazer |
| A09 | Pipes, mailslots e E/S assíncrona | A01, N05 | Pipes; E/S sobreposta; portas de conclusão | Servidor de eco com mil conexões | a fazer |
| C01 | COM no mesmo processo | A03, A05, N05 | Fábricas; apartamentos; ativação | Um componente COM próprio é criado e usado | a fazer |
| C02 | Automação (BSTR, VARIANT, typelib) | C01, F06 | BSTR; VARIANT; typelib; despacho | Mesmas conversões que a API real | a fazer |
| C03 | RPC local e remoto | A09, K10 | NDR; transporte local; TCP | Conversa com um servidor RPC do Windows | a fazer |
| C05 | Gerenciador de serviços | A02, A05, C03 | Instalar; iniciar; parar; dependências | Serviço de exemplo cumpre o ciclo todo | a fazer |
| R02 | Winsock | A09 | Soquetes; seleção; sobreposto; nomes | Mesmos retornos e códigos de erro | a fazer |
| S01 | SIDs, descritores e SDDL | N01 | SID; ACL; SDDL; verificação | Mesmos bytes e decisões que a API real | a fazer |
| S02 | Criptografia (API CNG) | A03 | Hash; simétrica; assimétrica, com biblioteca auditada | Vetores oficiais do NIST | a fazer |

## Fase 4 · Janelas

| ID | Parte | Depende de | Tarefas | Prova | Estado |
|---|---|---|---|---|---|
| G01 | Janelas, mensagens e entrada | A02, K05 | Classes; mensagens; entrada; pintura | Mesma sequência de mensagens que o Windows | a fazer |
| G02 | Desenho 2D | G01 | Linhas; regiões; bitmaps; textos | Pixels iguais nos casos sem suavização | a fazer |
| G03 | Controles comuns e diálogos | F03, G01, G02 | Botões; listas; edição; diálogos | Programa com diálogo funciona inteiro | a fazer |
| G04 | Tema visual **original** | G03 | Tema original; claro e escuro; escala | Controles legíveis de 100% a 300% | a fazer |
| G09 | Área de transferência e arrastar-e-soltar | C01, G01 | Formatos; atraso; arrastar | Copiar entre dois programas | a fazer |
| U01 | API do shell | C01, A01, F01 | Pastas conhecidas; associações; itens | Abrir arquivo aciona o programa certo | a fazer |

## Fase 5 · Sistema usável

| ID | Parte | Depende de | Tarefas | Prova | Estado |
|---|---|---|---|---|---|
| F07 | Metarquivos WMF/EMF | G02 | Leitor de registros; reprodução em G02 | Imagem igual, com tolerância definida | a fazer |
| C04 | COM entre processos | C01, C03 | Empacotamento; ativação remota | Objeto usado entre dois processos | a fazer |
| G05 | Composição de janelas | G01, D02 | Superfícies; transparência; quadros | 60 quadros por segundo sem rasgo | a fazer |
| G06 | Texto e fontes (OpenType) | F10, G02 | OpenType; moldagem; bidirecional | Mesmas quebras e medidas em textos de teste | a fazer |
| M01 | Saída e captura de áudio | C01, A09 | Saída; captura; mistura | Tom contínuo sem falhas por 1 h | a fazer |
| M02 | API antiga de multimídia | M01 | Ondas; temporizador; MIDI | Programa antigo toca som | a fazer |
| R04 | HTTP cliente | R02, S04 | HTTP/1.1 e 2; proxy; cookies | Baixa arquivos de servidores comuns | a fazer |
| S03 | Certificados | S02, A05 | Análise; cadeia; repositório próprio | Mesma decisão em cadeias válidas e inválidas | a fazer |
| S04 | TLS | R02, S03 | TLS 1.2 e 1.3, com biblioteca auditada | Interopera com servidores comuns | a fazer |
| S07 | Elevação de privilégio | K09, G03 | Pedido; tela isolada; token reduzido | Programa comum não obtém privilégio sozinho | a fazer |
| U03 | Desktop e barra, com **desenho próprio** | G04, G05, U01 | Iniciar; trocar janelas; avisos | Sessão completa só com ele | a fazer |
| U04 | Gerenciador de arquivos próprio | G03, U01 | Navegar; copiar; buscar | Copia 10 mil arquivos sem perda | a fazer |
| U05 | Configurações próprias | G04, A05 | Vídeo; rede; contas | Cada opção muda o sistema de fato | a fazer |
| U07 | Apps básicos próprios | G03, G04 | Editor; terminal; monitor | Uso diário por uma semana | a fazer |
| U08 | Instalador e atualização | B02, D05 | Instalar; atualizar; reverter | Atualização interrompida volta sozinha | a fazer |
| U09 | Acessibilidade | C04, G03 | Árvore de acessibilidade; leitor; contraste | Leitor de tela percorre todos os apps próprios | a fazer |

## Fase 6 · Compatibilidade ampla

| ID | Parte | Depende de | Tarefas | Prova | Estado |
|---|---|---|---|---|---|
| F08 | Log de eventos `.evtx` | F03 | Leitor de blocos; textos das mensagens | Mesmos eventos que a API de log | a fazer |
| F09 | Cabinet `.cab` | — | Leitura; LZX, MSZIP; gravação | Extrai igual ao `expand` | a fazer |
| N07 | Programas de 32 bits (WOW64) | N01, A01 | DLLs de 32 bits; troca de modo | Um programa de console de 32 bits roda | a fazer |
| C06 | Windows Runtime (WinRT) | C01 | Ativação; metadados; assíncrono | Um componente WinRT simples funciona | a fazer |
| C07 | Log de eventos, agendador e WMI | C04, C05, F08 | Log; agendador; WMI básico | Tarefa agendada roda e fica registrada | a fazer |
| G07 | Direct2D | G06, G08 | Formas; pincéis; camadas | Imagem igual, com tolerância definida | a fazer |
| G08 | Direct3D 9 a 12 e DXGI | G05 | Tradução para Vulkan; sombreadores; D3D9 a 12 | Exemplos públicos desenham corretamente | a fazer |
| M03 | Codecs e pipeline | C01, M01 | Grafo; codecs livres; vídeo | Toca um vídeo em formato livre | a fazer |
| M04 | Impressão | C05, G02 | Fila; formato; impressora de rede | Página de teste em impressora IPP | a fazer |
| R05 | Compartilhamento SMB | R02, S06 | SMB 2 e 3; cliente; servidor | Copia arquivos com um Windows | a fazer |
| R06 | Firewall e filtragem | R01 | Regras; perfis; filtragem | Bloqueio confirmado por varredura | a fazer |
| R08 | Área de trabalho remota | G05, R02, S04 | Servidor; vídeo; entrada | Cliente comum controla a sessão | a fazer |
| S06 | NTLM, Kerberos e domínio | S02, R03 | NTLM; Kerberos; domínio | Entra em um domínio de teste | a fazer |

## Fase K1 · Boot

| ID | Parte | Depende de | Tarefas | Prova | Estado |
|---|---|---|---|---|---|
| B01 | Aplicativo de boot UEFI | — | Aplicativo UEFI; mapa de memória; carregar kernel | QEMU mostra texto do nosso kernel | a fazer |
| B02 | Configuração de boot (formato próprio) | B01 | Formato de configuração; menu | Escolhe entre dois kernels | a fazer |
| K01 | HAL e plataforma | B01 | Interrupções; relógio; ACPI; vários núcleos | Relógio estável por 1 h, em 4 núcleos | a fazer |
| K03 | Memória virtual | K01 | Páginas; isolamento; mapeamento; paginação em disco | Processo inválido morre sem derrubar o sistema | a fazer |

## Fase K2 · Processos

| ID | Parte | Depende de | Tarefas | Prova | Estado |
|---|---|---|---|---|---|
| K02 | Escalonador | K01, K03 | Troca de contexto; prioridades; espera | Teste de carga sem fome nem travamento | a fazer |
| K04 | Gerenciador de objetos | K02 | Handles; nomes; eventos, mutex, semáforos | Testes de N05 passam no kernel próprio | a fazer |
| K05 | Processos e threads | K02, K03, K04 | Criar e encerrar; modo usuário; jobs | Dois processos isolados alternando | a fazer |
| D01 | PCI/PCIe | K01 | Enumerar; configurar; MSI | Lista igual à do QEMU | a fazer |
| D02 | virtio (bloco, rede, vídeo) para máquina virtual | D01 | Bloco; rede; vídeo | Lê disco, envia pacote e desenha | a fazer |
| D08 | Entrada: teclado, mouse, toque | K01 | Teclado; mouse; toque | Digitação e ponteiro no QEMU | a fazer |

## Fase K3 · Arquivos e registro

| ID | Parte | Depende de | Tarefas | Prova | Estado |
|---|---|---|---|---|---|
| K06 | Gerenciador de E/S | K04, K05 | Requisições; assíncrono; cancelamento | Leitura assíncrona cancelada sem vazamento | a fazer |
| K07 | Cache de arquivos | K03, K06 | Leitura antecipada; escrita adiada | Dados íntegros após desligamento forçado | a fazer |
| K08 | Registro (motor) | F05, K04 | Chaves; notificação; transações | Testes de A05 passam no kernel próprio | a fazer |
| K09 | Segurança do kernel | K04, S01 | Tokens; verificação de acesso; auditoria | Mesma decisão de acesso que o Windows | a fazer |
| K10 | Comunicação local entre processos | K04 | Mensagens; memória compartilhada | C03 local funciona sobre ela | a fazer |
| D05 | Sistema de arquivos FAT32/exFAT | D02, K06 | FAT32; exFAT; gravação | Disco gravado passa no `chkdsk` | a fazer |

## Fase K4 · PC real

| ID | Parte | Depende de | Tarefas | Prova | Estado |
|---|---|---|---|---|---|
| K11 | Plug and Play e energia | K01, K06, D01 | Enumeração; conectar e remover; suspensão | USB conectado a quente; suspende e volta | a fazer |
| D03 | NVMe e AHCI | D01, K06 | NVMe; depois AHCI | Lê e grava disco virtual e real | a fazer |
| D04 | USB (xHCI, HID, armazenamento) | D01, K11 | xHCI; HID; armazenamento | Teclado e pendrive reais | a fazer |
| D06 | NTFS leitura | K06 | Metadados; arquivos; compressão | Mesmos arquivos e somas que o Windows | a fazer |
| R01 | Pilha TCP/IP | D02, K06 | IPv4 e IPv6; TCP; UDP | Interopera com Linux sob perda de pacotes | a fazer |
| R03 | DNS, DHCP e configuração | R01 | DHCP; DNS; interfaces | Navega após ligar o cabo, sem configurar | a fazer |
| S05 | Contas locais e logon | K09, S02 | Contas; senhas; sessão | Dois usuários isolados | a fazer |

## Fase K5 · Hardware e proteção

| ID | Parte | Depende de | Tarefas | Prova | Estado |
|---|---|---|---|---|---|
| B03 | Boot seguro e assinatura | B01, S03 | Assinar; medir no TPM | Inicia com Secure Boot usando chave própria | a fazer |
| K12 | Rastreamento e diagnóstico | K02 | Eventos; despejo de falha | Falha proposital gera despejo legível | a fazer |
| K13 | Virtualização e isolamento | K03 | Hipervisor básico; isolamento | Inicia uma máquina virtual mínima | a fazer |
| D07 | NTFS escrita segura | D06, K07 | Diário; alocação; recuperação | `chkdsk` limpo após cortes de energia simulados | a fazer |
| D09 | Compatibilidade com drivers binários (WDM/WDF) | K06, K11 | Interface de drivers; carregar binário | Um driver de exemplo público funciona | a fazer |
| D10 | GPU real (WDDM) | D09, G05 | Memória de vídeo; filas; modos | Área de trabalho acelerada em uma GPU real | a fazer |
| R07 | Wi-Fi e Bluetooth | D04, D09 | Um chip de Wi-Fi; Bluetooth HID | Conecta em WPA3 e pareia um teclado | a fazer |
