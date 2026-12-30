# 03 · Roadmap por partes

Uma fase termina quando a **prova** funciona, não quando o código "parece pronto". Os IDs vêm do [mapa](01-mapa-do-sistema.md), e as tarefas, dependências e provas de cada um estão no [plano por parte](04-partes.md).

## Ciclo de cada parte

1. Escolha o ID e confira se as dependências estão prontas.
2. Copie [`specs/_MODELO.md`](../specs/_MODELO.md) para `specs/<ID>/SPEC.md`.
3. Leia as fontes liberadas e escreva os requisitos com suas palavras.
4. Tire dúvidas com experimentos caixa-preta e registre os resultados.
5. Passe a spec pela revisão das [regras](00-regras-clean-room.md).
6. Escreva os testes e veja falharem.
7. Implemente até passarem.
8. Rode o teste diferencial e o fuzzing, quando se aplicarem.
9. Faça o PR com o checklist e atualize o estado abaixo.

## Trilha principal

### Fase 0 · Fundação
- [x] Regras, mapa, arquitetura, roadmap e modelo de spec
- [x] Licença e linguagem definidas
- [x] Repositório git e workspace Rust
- [ ] Integração contínua no Windows e no Linux
- [ ] Nome definitivo, com busca de marca

**Prova:** um PR vazio passa por testes no Windows e no Linux.

### Fase 1 · Formatos
Ordem: **F01** → **F04** → **F02** → **F03** → **F06**

| Parte | Estado | Comparação com o Windows |
|---|---|---|
| F01 `.lnk` | Leitor pronto, com destino de rede e lista de IDs | 211 atalhos reais e 4.400 montados, 0 divergências |
| F04 `.reg` | Leitura e gravação prontas | Leitura: 37.000 casos hostis e 5.246 itens reais. Gravação: 38.156 itens iguais byte a byte. 0 divergências |
| F02 `.exe`/`.dll` | Leitor pronto, com o mapa da memória | 432.957 buscas de função, 30,7 milhões de relocações, 7.329 arquivos aceitos ou recusados igual, 0 divergências |
| F03 recursos | Leitor pronto, com ícones, menus, diálogos e teclas | 45.097 recursos, 28.184 imagens, 5.096 diálogos e 524 menus, 0 divergências |
| F06 composto OLE | Leitura e gravação prontas | Leitura: 7.084 itens. Gravação: 12.488 itens reais. 0 divergências. Arquivos estragados: 15.771 comparados, 0 diferenças; duas exceções explicadas na spec |

As cinco specs ainda aguardam revisão humana e a prova de 24 h. O [executor de fuzzing](05-fuzzing.md) está pronto; a rodada de teste fez 1,9 milhão de casos em 18 minutos, sem falha.

**Prova:** uma ferramenta de linha de comando lê `.lnk`, `.reg`, `.exe` e arquivos compostos reais, sem travar em 24 h de fuzzing.

### Fase 2 · Primeiro `.exe`
1. Camada de plataforma no Linux
2. **N01** (etapas 1 e 2 prontas: [spec](../specs/N01/SPEC.md)), **N03** (primeira etapa pronta: [spec](../specs/N03/SPEC.md)), **A03** (primeira etapa pronta: [spec](../specs/A03/SPEC.md)): carregar um executável sem importações externas
3. **A04** (primeira etapa pronta: [spec](../specs/A04/SPEC.md)): console completo no terminal, sem o pseudoconsole
4. **A01** (primeira etapa pronta: [spec](../specs/A01/SPEC.md)), **A02** (threads, processos e pipes prontos: [spec](../specs/A02/SPEC.md)), **A08** (primeira etapa pronta: [spec](../specs/A08/SPEC.md)), **N05** (primeira etapa pronta: [spec](../specs/N05/SPEC.md))
5. **A07** (três etapas prontas; a segunda e a terceira, tudo o que `setlocale` muda: [spec](../specs/A07/SPEC.md)), **N02** (primeira etapa pronta: [spec](../specs/N02/SPEC.md)), **N04** (primeira etapa pronta: [spec](../specs/N04/SPEC.md))
6. **F05** (primeira etapa pronta: [spec](../specs/F05/SPEC.md)), **A05** (primeira etapa pronta: [spec](../specs/A05/SPEC.md)), **F10** (etapas prontas, falta a revisão: [spec](../specs/F10/SPEC.md)), **A06** (três etapas prontas: [spec](../specs/A06/SPEC.md))
7. **U06** (seis etapas prontas: [spec](../specs/U06/SPEC.md)) e **U02**

**Provas, em ordem:** "olá mundo" sem CRT (cumprida em 22/12/2026) → "olá mundo" em C (cumprida em 22/12/2026, com a biblioteca C embutida) → um utilitário open source de console rodando sem alteração.

### Fase 3 · Serviços e comunicação
**S01** → **A09** → **N06** → **R02** → **S02** → **C01** → **C02** → **C03** → **C05**

**Prova:** um servidor HTTP open source compilado para Windows roda como serviço e responde.

### Fase 4 · Janelas
**G01** mínimo → **G02** → **G09** → **G03** → **G04** → **U01**

**Provas:** janela vazia que move e fecha → editor de texto simples → aplicativo open source com menus e diálogos.

### Fase 5 · Sistema usável
**G05**, **G06**, **F07**, **M01**, **M02**, **R04**, **S03**, **S04**, **S07**, **C04**, **U03** a **U05**, **U07** a **U09**

**Prova:** uma sessão completa de trabalho: abrir, editar, salvar, navegar em pastas e tocar som.

### Fase 6 · Compatibilidade ampla
**N07**, **F09** → **F08**, **C07**, **C06** → **G08** → **G07** → **M03**, **M04** → **R06**, **S06** → **R05**, **R08**

**Prova:** uma lista pública de 50 programas open source para Windows, com pelo menos 45 funcionando sem alteração.

## Trilha K · Kernel

| Fase | Partes | Prova no QEMU |
|---|---|---|
| K1 | B01, B02, K01 básico, K03 básico | Boot UEFI, texto na tela, interrupção de relógio |
| K2 | K02, K04, K05, D01, D02, D08 | Dois processos em modo usuário alternando e lendo o teclado |
| K3 | K03 completo, K06 a K10, D05 | Lê e grava FAT32 e roda o `.exe` da prova da fase 2 |
| K4 | K11, D03, D04, D06, R01, R03, S05 | Boot em um PC real, com disco, USB e rede |
| K5 | B03, K12, K13, D07, D09, D10, R07 | Boot seguro, NTFS com gravação e vídeo acelerado em um PC real |

**Estado em 24/12/2026:** as provas da K1 e da K2 passam no QEMU, com teste automático ([como rodar](../kernel/README.md)). As dez partes continuam *parciais*: faltam a revisão humana das specs e, na K04, os testes da N05, que ainda não existe. Da K3, K06, K07 e D05 já funcionam no QEMU, com FAT32 e exFAT e o disco gravado passa no `chkdsk`; a K09 decide os acessos como o Windows em casos sorteados, mas auditoria e privilégios altos ainda não foram comparados; a K10 troca mensagens e memória entre processos, mas a C03, que a provaria, ainda não existe; a K08 guarda o registro com as respostas do Windows, mas a A05 e a F05, que a provariam, ainda não existem. Falta a revisão humana das specs. Da K4 e da K5, a D03 lê e grava discos NVMe e SATA virtuais a D04 usa teclado, mouse e discos USB virtuais, a K11 aceita USB com tudo rodando, desliga, reinicia e suspende, a D06 lê volumes NTFS feitos pelo `ntfs-3g`, a R01 e a R03 ganham endereço sozinhas e trocam dados com um Linux mesmo com 3% dos pacotes perdidos, a S05 confere senhas e separa dois usuários, mas ainda sem serviço de entrada nem proteção de arquivos, a D07 cria, grava e apaga em NTFS na lógica, ainda sem ligação com o kernel, e a K12 guarda um relatório legível quando o kernel cai.

**Encontro das trilhas:** K3 depende da fase 2. K1 e K2 podem andar em paralelo com ela.

## Próximas cinco tarefas

| # | Tarefa | Pronto quando |
|---|---|---|
| 1 | Revisão humana das specs [F01](../specs/F01/SPEC.md), [F04](../specs/F04/SPEC.md), [F02](../specs/F02/SPEC.md), [F03](../specs/F03/SPEC.md), [F06](../specs/F06/SPEC.md), [N01](../specs/N01/SPEC.md), [N02](../specs/N02/SPEC.md), [N03](../specs/N03/SPEC.md), [N04](../specs/N04/SPEC.md), [A01](../specs/A01/SPEC.md), [A02](../specs/A02/SPEC.md), [A03](../specs/A03/SPEC.md), [A04](../specs/A04/SPEC.md), [A07](../specs/A07/SPEC.md), [A08](../specs/A08/SPEC.md), [N05](../specs/N05/SPEC.md), [F05](../specs/F05/SPEC.md), [A05](../specs/A05/SPEC.md), [F10](../specs/F10/SPEC.md), [A06](../specs/A06/SPEC.md) e [U06](../specs/U06/SPEC.md) | Estado "aprovada" |
| 2 | Integração contínua | Testes passam no Windows e no Linux |
| 3 | Fase 1: prova de 24 h de [fuzzing](05-fuzzing.md) | Nenhuma falha nos cinco formatos |
| 4 | Fase 2: U06, sétima etapa (`tasklist` e `taskkill`) | Mesmas respostas do Windows |
| 5 | F06: arquivos estragados que só um dos dois aceita | Feito: as 139 corrigidas |

## O que esperar

As fases 0 e 1 são viáveis para uma pessoa. A fase 2 já é um projeto grande. Da fase 4 e da K3 em diante é preciso comunidade. Cada fase entrega algo útil sozinha, então parar no meio não joga o trabalho fora.

## Ferramentas

Já presentes na máquina usada em 22/12/2026: git, Rust, clang, gcc, nasm, cmake, Python e o comando `wsl` com a distribuição Ubuntu-24.04, usada só para executar os testes. Para a trilha K foram instalados depois o QEMU 11.2.0 (Scoop) e os alvos `x86_64-unknown-uefi` e `x86_64-unknown-none` do Rust.
