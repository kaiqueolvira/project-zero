# K07 · Cache de arquivos

| Campo | Valor |
|---|---|
| Estado | rascunho; código em `kernel/comum/src/{cache,volume}.rs` e `kernel/nucleo/src/arquivos.rs` |
| Analista | sessão assistida por IA, 23/12/2026 |
| Revisor | pendente |
| Exceção da seção 4 usada? | não |
| Depende de | K03, K06 |

## Objetivo
Ler e gravar arquivos com poucos pedidos ao disco, sem perder nem estragar nada do que já estava guardado se a energia acabar.

## Fora do escopo
Arquivos mapeados em memória, abertura sem cache, gravação direta por arquivo e cache que cresce com a memória livre.

## Fontes
Microsoft Learn: "File Caching", "File Buffering", `FlushFileBuffers`. VIRTIO 1.2, dispositivo de bloco: pedido de descarga (`VIRTIO_BLK_F_FLUSH`). **Falta conferir as fontes na revisão.**

## Comportamento
- **R1** O cache guarda blocos de 4 KiB, até 1/32 da memória livre ao ligar, com máximo de 8 MiB. Sai primeiro o usado há mais tempo.
- **R2** Vizinhos vão e vêm juntos, em pedidos de até 64 KiB.
- **R3** Quem lê em ordem tem os 256 KiB seguintes trazidos antes de pedir, se não há outro pedido na fila.
- **R4** Uma gravação termina quando está no cache. Ela vai ao disco em cerca de 1 segundo, quando metade do cache espera, ao descarregar o arquivo ou o volume e no desligamento.
- **R5** As mudanças vão em três grupos: conteúdo, mapa de uso, e nomes e tamanhos. Cada grupo só vai depois de o disco confirmar que guardou o anterior. Assim um nome nunca aponta para um conteúdo que não chegou.
- **R6** Um espaço só é reusado depois que o disco guardou que ele não é de mais ninguém.
- **R7** Quando descarregar volta sem erro, tudo o que foi feito antes sobrevive a uma queda.
- **R8** Trocar um arquivo por outro mudando o nome deixa, depois de uma queda, o antigo ou o novo inteiro. Durante a troca, o nome de origem fica marcado, e o conserto sabe qual dos dois apagar. Antes disso ele podia ficar com o nome temporário e apagar o definitivo.
- **R9** Antes da primeira mudança o volume é marcado como em uso; a marca só sai com tudo guardado. Um volume marcado é consertado ao ligar.
- **R10** Se o disco recusa uma gravação, as mudanças continuam à espera e quem pediu para descarregar recebe o erro.

Uma queda pode perder o que não foi descarregado, no máximo cerca de 1 segundo de mudanças. Vale para o Windows também.

## Critérios de aceite
- [x] A máquina é morta em momentos sorteados e religada, várias vezes: nenhum passo guardado some (caso `desligar`).
- [x] O registro de tudo o que o kernel gravou é cortado em pontos sorteados, com uma mistura sorteada do que ainda não estava confirmado: todo passo guardado está inteiro, e o conserto deixa o volume sem defeito (caso `energia`).
- [x] Operações sorteadas com queda em qualquer gravação, sem QEMU (`cargo test`, `queda_de_energia` e `troca_de_nome_nunca_perde`).
- [x] Um arquivo lido em ordem usa poucos pedidos (`cargo test`, `leitura_e_escrita_em_poucos_pedidos`).
- [ ] Desligamento de um computador real no meio de gravações.
- [ ] Fontes conferidas e spec revisada por uma pessoa.

## Revisão
- [ ] Sem código ou pseudocódigo de terceiros
- [ ] Sem nomes internos não documentados
- [ ] Toda afirmação tem fonte ou experimento
