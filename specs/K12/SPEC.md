# K12 · Rastreamento e diagnóstico

| Campo | Valor |
|---|---|
| Estado | rascunho; código em `kernel/comum/src/rastro.rs`, `kernel/comum/src/despejo.rs`, `kernel/nucleo/src/rastro.rs` e `despejo.rs` |
| Analista | sessão assistida por IA, 23/12/2026 |
| Revisor | pendente |
| Exceção da seção 4 usada? | não |
| Depende de | K02 |

## Objetivo
Saber o que o kernel fez e por que ele caiu, mesmo depois de religar.

## Fora do escopo
Interface de rastreamento dos programas (ETW); relatório de falha de programas comuns; despejo da memória inteira; depurador ao vivo; relatório sem disco de troca.

## Fontes
Página pública da Microsoft sobre `minidumpapiset.h`: `MINIDUMP_HEADER`, `MINIDUMP_DIRECTORY`, `MINIDUMP_STREAM_TYPE` e as estruturas de threads, módulos, memória, exceção e sistema; `CONTEXT` de x64 em `winnt.h`; códigos de exceção públicos. **Escrita de conhecimento prévio; falta conferir na revisão.** O formato foi conferido por fora com `MiniDumpReadDumpStream`.

## Comportamento
- **R1** O kernel guarda os 1024 acontecimentos mais novos: processos e threads que nascem e acabam, falhas de programa, do kernel e de disco, e notas dos programas. Troca de thread e chamadas só entram se alguém pedir.
- **R2** Ler ou escolher o que é anotado exige o privilégio de medir o sistema (11). Anotar uma nota é livre.
- **R3** Quem lê recebe os acontecimentos em ordem e numerados; se algum foi esquecido, o número mostra a falta.
- **R4** Quando o kernel falha, ele mostra por onde passou e grava um relatório com motivo, registradores, pilha, últimas mensagens e últimos acontecimentos. Não pede memória nem espera interrupção.
- **R5** O relatório vai para 65 páginas do disco de troca que ninguém mais usa. A cabeça é gravada por último: relatório pela metade não vale.
- **R6** Na partida seguinte ele vira `\despejo.dmp`, no lugar do anterior. Só sai do disco de troca depois de guardado no volume.
- **R7** Uma falha durante o relatório para o computador, sem repetir.
- **R8** O arquivo é um minidump: a biblioteca de depuração do Windows o abre. Os acontecimentos ficam em uma parte só nossa, de número 0x10001.
- **R9** Provocar uma falha só é possível com a opção de teste.

## Dúvidas abertas
- O relatório diz que o sistema é a versão 0.1. Um depurador completo aceita? Só foi testada a biblioteca.
- Se o disco de troca está em uso na hora da falha, o relatório se perde; só a tela o mostra.

## Critérios de aceite
- [x] Cinco falhas propositais (parada, endereço ruim, pilha estourada, parada com o estado em uso e instrução inválida) geram relatório legível, com o nome das funções, em virtio, NVMe e SATA (caso `despejo`).
- [x] A `dbghelp` do Windows acha todas as partes e o código certo (caso `despejo`, no Windows).
- [x] Acontecimentos em ordem, com o dono certo, e recusa sem privilégio (caso `eventos`).
- [x] Formato, cabeça e anel (`cargo test`, `despejo`).
- [ ] Falha em um PC real. **Nunca testado.**
- [ ] Fontes conferidas e spec revisada por uma pessoa.

## Revisão
- [ ] Sem código ou pseudocódigo de terceiros
- [ ] Sem nomes internos não documentados
- [ ] Toda afirmação tem fonte ou experimento
