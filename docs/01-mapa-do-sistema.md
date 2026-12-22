# 01 · Mapa do sistema

Mapa por **subsistema**, não arquivo por arquivo. As peças citadas servem para localizar a função no sistema de referência; não são uma lista de arquivos a reproduzir.

**Tamanho da referência** (Windows 11 Pro 10.0.26300, medido só por metadados):
3.753 DLLs e 661 executáveis no nível raiz de `System32`, 469 drivers em disco (218 rodando) e 335 serviços (159 rodando). As contagens de serviços e drivers incluem itens de terceiros instalados na máquina.

**Colunas**
- **Teste:** quanto dá para descobrir por caixa-preta. A = alto, M = médio, B = baixo.
- **Dif.:** dificuldade de 1 (dias) a 5 (anos, com equipe).
- **Fase:** ver o [roadmap](03-roadmap.md) e o [plano por parte](04-partes.md).

## Visão em camadas

```text
 Apps e ferramentas        L10  editor, terminal, monitor de processos
 Shell e desktop           L9   gerenciador de arquivos, barra, sessão
 Mídia / Rede / Segurança  L6 L7 L8
 Gráficos e janelas        L5   USER, GDI, composição, Direct3D
 COM, RPC e serviços       L4
 APIs base Win32 e CRT     L3   arquivos, processos, registro, console
 Carregador e API nativa   L2   PE, DLLs, threads, heap
 ------------------------- limite usuário / kernel ---------------------
 Executivo do kernel       L1   objetos, memória, processos, E/S
 Drivers e sist. arquivos  L1D  disco, USB, NTFS, vídeo, rede
 Boot e firmware           L0   UEFI, carregador
 Formatos (transversal)    F    PE, registro, lnk, recursos...
```

## F · Formatos de arquivo

| ID | Parte | Fonte pública principal | Teste | Dif. | Fase |
|---|---|---|---|---|---|
| F01 | Atalho `.lnk` | [MS-SHLLINK] | A | 1 | 1 |
| F02 | Executável PE/COFF | "PE Format" no Microsoft Learn | A | 2 | 1 |
| F03 | Recursos (ícones, diálogos, versão, strings) | Microsoft Learn | A | 2 | 1 |
| F04 | Texto do registro `.reg` | Microsoft Learn | A | 1 | 1 |
| F05 | Hive binário do registro | Sem spec oficial; pesquisa pública | M | 3 | 2 |
| F06 | Composto OLE (CFB) | [MS-CFB] | A | 2 | 1 |
| F07 | Metarquivos WMF/EMF | [MS-WMF], [MS-EMF] | A | 3 | 5 |
| F08 | Log de eventos `.evtx` | Parcial em [MS-EVEN6] | M | 3 | 6 |
| F09 | Cabinet `.cab` | [MS-CAB] | A | 2 | 6 |
| F10 | Tabelas NLS e regras Unicode | Unicode, [MS-UCODEREF] | A | 3 | 2 |

## L0 · Boot

| ID | Parte | Referência | Fonte | Teste | Dif. | Fase |
|---|---|---|---|---|---|---|
| B01 | Aplicativo de boot UEFI | `winload.efi` | UEFI Spec | B | 2 | K1 |
| B02 | Configuração de boot (formato próprio) | `bcdedit` | Projeto nosso | — | 1 | K1 |
| B03 | Boot seguro e assinatura | Secure Boot, TPM | UEFI, TCG | B | 4 | K5 |

## L1 · Kernel

| ID | Parte | Função | Fonte | Teste | Dif. | Fase |
|---|---|---|---|---|---|---|
| K01 | HAL e plataforma | Interrupções, relógio, SMP, ACPI | ACPI, manuais Intel/AMD | B | 4 | K1 |
| K02 | Escalonador | Threads, prioridades, espera | Microsoft Learn | M | 4 | K2 |
| K03 | Memória virtual | Páginas, seções, mapeamento, paginação | Microsoft Learn | M | 5 | K1–K3 |
| K04 | Gerenciador de objetos | Handles, nomes, eventos, mutex | Microsoft Learn | A | 3 | K2 |
| K05 | Processos e threads | Criação, término, jobs | Microsoft Learn | A | 4 | K2 |
| K06 | Gerenciador de E/S | Requisições, dispositivos, cancelamento | Documentação de drivers | M | 5 | K3 |
| K07 | Cache de arquivos | Leitura antecipada, escrita adiada | Documentação de drivers | M | 5 | K3 |
| K08 | Registro (motor) | Chaves, transações, notificação | Microsoft Learn | A | 3 | K3 |
| K09 | Segurança do kernel | Tokens, ACLs, auditoria | [MS-DTYP] | A | 4 | K3 |
| K10 | Comunicação local entre processos | Mensagens cliente/servidor | Projeto próprio por dentro | B | 3 | K3 |
| K11 | Plug and Play e energia | Enumeração, suspensão | Docs de drivers, ACPI | M | 5 | K4 |
| K12 | Rastreamento e diagnóstico | Eventos, despejo de falha | Microsoft Learn | M | 3 | K5 |
| K13 | Virtualização e isolamento | Hyper-V, VBS | TLFS (spec pública) | B | 5 | K5 |

## L1D · Drivers e sistemas de arquivos

| ID | Parte | Fonte | Teste | Dif. | Fase |
|---|---|---|---|---|---|
| D01 | PCI/PCIe | PCI-SIG | M | 2 | K2 |
| D02 | virtio (bloco, rede, vídeo) para máquina virtual | OASIS virtio | A | 2 | K2 |
| D03 | NVMe e AHCI | Specs NVMe e AHCI | A | 3 | K4 |
| D04 | USB (xHCI, HID, armazenamento) | USB-IF, Intel xHCI | A | 4 | K4 |
| D05 | Sistema de arquivos FAT32/exFAT | Specs publicadas pela Microsoft | A | 2 | K3 |
| D06 | NTFS leitura | Pesquisa pública, [MS-FSCC], [MS-FSA] | M | 4 | K4 |
| D07 | NTFS escrita segura | Idem | M | 5 | K5 |
| D08 | Entrada: teclado, mouse, toque | USB HID | A | 2 | K2 |
| D09 | Compatibilidade com drivers binários (WDM/WDF) | Docs de drivers | B | 5 | K5 |
| D10 | GPU real (WDDM) | Docs de drivers | B | 5 | K5 |

## L2 · Carregador e API nativa

| ID | Parte | Referência | Teste | Dif. | Fase |
|---|---|---|---|---|---|
| N01 | Carregador PE: relocação, importações, TLS | `ntdll` | A | 3 | 2 |
| N02 | Ordem de busca de DLL e redirecionamento de API sets | `ntdll` | A | 3 | 2 |
| N03 | Heap | `ntdll` | A | 2 | 2 |
| N04 | Exceções estruturadas (x64) | `ntdll`, ABI x64 | A | 4 | 2 |
| N05 | Sincronização em modo usuário | `ntdll`, `kernelbase` | A | 3 | 2 |
| N06 | Pool de threads | `ntdll` | A | 3 | 3 |
| N07 | Programas de 32 bits (WOW64) | `wow64*` | M | 5 | 6 |

Só implementamos as funções nativas documentadas ou comprovadamente necessárias a um programa-alvo. Números de chamada de sistema são nossos: programas compatíveis entram pelas DLLs.

## L3 · APIs base

| ID | Parte | Referência | Teste | Dif. | Fase |
|---|---|---|---|---|---|
| A01 | Arquivos, diretórios e caminhos | `kernelbase` | A | 3 | 2 |
| A02 | Processos, threads e ambiente | `kernelbase` | A | 3 | 2 |
| A03 | Memória e módulos | `kernelbase` | A | 2 | 2 |
| A04 | Console e pseudoconsole | `conhost` | A | 3 | 2 |
| A05 | Registro (API) | `advapi32` | A | 2 | 2 |
| A06 | Texto, locale e conversões | `kernelbase` | A | 4 | 2 |
| A07 | Biblioteca C universal | `ucrtbase` | A | 3 | 2 |
| A08 | Tempo e fusos horários | `kernelbase` | A | 2 | 2 |
| A09 | Pipes, mailslots e E/S assíncrona | `kernelbase` | A | 4 | 3 |

## L4 · COM, RPC e serviços

| ID | Parte | Referência | Fonte | Teste | Dif. | Fase |
|---|---|---|---|---|---|---|
| C01 | COM no mesmo processo | `combase`, `ole32` | Microsoft Learn | A | 3 | 3 |
| C02 | Automação (BSTR, VARIANT, typelib) | `oleaut32` | [MS-OAUT] | A | 4 | 3 |
| C03 | RPC local e remoto | `rpcrt4` | [MS-RPCE] | A | 5 | 3 |
| C04 | COM entre processos | `combase` | [MS-DCOM] | M | 5 | 5 |
| C05 | Gerenciador de serviços | `services`, `svchost` | [MS-SCMR] | A | 3 | 3 |
| C06 | Windows Runtime (WinRT) | `combase` | Microsoft Learn | M | 5 | 6 |
| C07 | Log de eventos, agendador e WMI | vários | [MS-TSCH], [MS-WMI] | M | 4 | 6 |

## L5 · Gráficos e janelas

| ID | Parte | Referência | Teste | Dif. | Fase |
|---|---|---|---|---|---|
| G01 | Janelas, mensagens e entrada | `user32`, `win32k` | A | 5 | 4 |
| G02 | Desenho 2D | `gdi32` | A | 4 | 4 |
| G03 | Controles comuns e diálogos | `comctl32`, `comdlg32` | A | 4 | 4 |
| G04 | Tema visual **original** | `uxtheme` | A | 3 | 4 |
| G05 | Composição de janelas | `dwm` | M | 4 | 5 |
| G06 | Texto e fontes (OpenType) | `dwrite` | A | 5 | 5 |
| G07 | Direct2D | `d2d1` | A | 4 | 6 |
| G08 | Direct3D 9 a 12 e DXGI | `d3d*`, `dxgi` | A | 5 | 6 |
| G09 | Área de transferência e arrastar-e-soltar | `user32`, `ole32` | A | 3 | 4 |

## L6 · Áudio, mídia e impressão

| ID | Parte | Referência | Teste | Dif. | Fase |
|---|---|---|---|---|---|
| M01 | Saída e captura de áudio | `mmdevapi`, `audioses` | A | 4 | 5 |
| M02 | API antiga de multimídia | `winmm` | A | 2 | 5 |
| M03 | Codecs e pipeline | Media Foundation | M | 5 | 6 |
| M04 | Impressão | `winspool` | M | 4 | 6 |

## L7 · Rede

| ID | Parte | Fonte | Teste | Dif. | Fase |
|---|---|---|---|---|---|
| R01 | Pilha TCP/IP | RFCs | A | 5 | K4 |
| R02 | Winsock | Microsoft Learn | A | 3 | 3 |
| R03 | DNS, DHCP e configuração | RFCs | A | 3 | K4 |
| R04 | HTTP cliente | RFCs, Microsoft Learn | A | 3 | 5 |
| R05 | Compartilhamento SMB | [MS-SMB2] | A | 5 | 6 |
| R06 | Firewall e filtragem | Microsoft Learn | M | 4 | 6 |
| R07 | Wi-Fi e Bluetooth | IEEE, Bluetooth SIG | B | 5 | K5 |
| R08 | Área de trabalho remota | [MS-RDPBCGR] | A | 5 | 6 |

## L8 · Segurança e identidade

| ID | Parte | Fonte | Teste | Dif. | Fase |
|---|---|---|---|---|---|
| S01 | SIDs, descritores e SDDL | [MS-DTYP] | A | 2 | 3 |
| S02 | Criptografia (API CNG) | NIST, Microsoft Learn | A | 3 | 3 |
| S03 | Certificados | RFC 5280 | A | 4 | 5 |
| S04 | TLS | RFC 8446 | A | 4 | 5 |
| S05 | Contas locais e logon | Projeto próprio | M | 4 | K4 |
| S06 | NTLM, Kerberos e domínio | [MS-NLMP], [MS-KILE] | A | 5 | 6 |
| S07 | Elevação de privilégio | Projeto próprio | M | 3 | 5 |

Criptografia: usar biblioteca auditada por trás da API. Não escrever algoritmos próprios.

## L9 e L10 · Shell, desktop e apps

| ID | Parte | O que é | Teste | Dif. | Fase |
|---|---|---|---|---|---|
| U01 | API do shell | Pastas conhecidas, associações, itens | A | 4 | 4 |
| U02 | Interpretador de comandos compatível com `.bat` | Sintaxe e comandos internos | A | 3 | 2 |
| U03 | Desktop e barra, com **desenho próprio** | Iniciar apps, trocar janelas | — | 3 | 5 |
| U04 | Gerenciador de arquivos próprio | Navegar, copiar, buscar | — | 3 | 5 |
| U05 | Configurações próprias | Vídeo, rede, contas | — | 3 | 5 |
| U06 | Utilitários de linha de comando | Copiar, listar, rede, processos | A | 2 | 2 |
| U07 | Apps básicos próprios | Editor, terminal, monitor | — | 2 | 5 |
| U08 | Instalador e atualização | Instalar, atualizar, reverter | — | 4 | 5 |
| U09 | Acessibilidade | Leitor de tela, UI Automation | M | 4 | 5 |

## Fora do projeto

Ativação e licenciamento, DRM, telemetria, loja, contas e nuvem da Microsoft, Defender, Edge, Copilot, jogos, e qualquer fonte, ícone, som ou imagem do Windows.
