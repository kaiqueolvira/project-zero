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
Programas executáveis mapeados como imagem (a partir do carregador, F02).

## Fontes
Microsoft Learn: "File Caching", "File Buffering", `FlushFileBuffers`, `CreateFileMapping`, `MapViewOfFile`, `FlushViewOfFile`. Caixa-preta no Windows 11 26300, em pasta temporária (`basculante-diferencial 1 1 mapas`). VIRTIO 1.2, dispositivo de bloco: pedido de descarga (`VIRTIO_BLK_F_FLUSH`). **Falta conferir as fontes na revisão.**

## Comportamento
- **R1** O cache guarda blocos de 4 KiB, até 1/32 da memória que estaria livre sem ele, e o limite acompanha essa memória. Quando os programas ficam sem memória, ele é reduzido ao mínimo antes de outras páginas irem ao disco. Até 4 MiB podem esperar para ser gravados. Sai primeiro o usado há mais tempo.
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

### Sem cache e gravação direta
- **R11** Aberto sem cache (`FILE_FLAG_NO_BUFFERING`), a posição e o tamanho de cada leitura ou gravação são múltiplos de 512, senão o erro é 87. Junto com o direito de só acrescentar, abrir já é 87.
- **R12** Com gravação direta (`FILE_FLAG_WRITE_THROUGH`), ou sem cache, uma gravação só responde depois de estar no disco.

### Arquivos na memória
As demais regras estão na K03 (R12 a R15). Medido no Windows com `basculante-diferencial 1 1 mapas`:
- **R13** Enquanto existe uma visão que grava, ou uma seção gravável com handle aberto, abrir o arquivo para ler, gravar ou excluir sem deixar que outros gravem é 32. Abrir só para atributos não disputa.
- **R14** As páginas vêm do disco quando o programa toca nelas; por isso cabe um arquivo maior que a memória. Se o disco não as entrega, o programa recebe a exceção `EXCEPTION_IN_PAGE_ERROR` (0xC0000006, documentada). Em uma chamada ao kernel que usa essa página, o erro é 999 (`ERROR_SWAPERROR`; escolha nossa, não medida).
- **R15** Gravar pela memória não avisa tamanho nem gravação a quem acompanha a pasta: nem em 8 segundos, com a visão viva ou solta, nem ao fechar o arquivo (`basculante-diferencial 0 1 avisos`).

## Critérios de aceite
- [x] A máquina é morta em momentos sorteados e religada, várias vezes: nenhum passo guardado some (caso `desligar`).
- [x] O registro de tudo o que o kernel gravou é cortado em pontos sorteados, com uma mistura sorteada do que ainda não estava confirmado: todo passo guardado está inteiro, e o conserto deixa o volume sem defeito (caso `energia`).
- [x] Operações sorteadas com queda em qualquer gravação, sem QEMU (`cargo test`, `queda_de_energia` e `troca_de_nome_nunca_perde`).
- [x] Um arquivo lido em ordem usa poucos pedidos (`cargo test`, `leitura_e_escrita_em_poucos_pedidos`).
- [ ] Desligamento de um computador real no meio de gravações.
- [x] O cache muda de tamanho com o volume em uso sem perder nada (`cargo test`, `cache_que_muda_de_tamanho`).
- [x] Dentro do kernel, o cache encolhe quando um programa ocupa a memória e volta a crescer quando ela é liberada (caso `cancelar`).
- [ ] Abrir com divisão que uma visão ou seção não permite, e pasta sem aviso do que se gravou pela memória (`cargo test` e caso `mapas`).
- [ ] Páginas trazidas só quando usadas, e a exceção quando o disco falha (caso `demanda`).
- [ ] Fontes conferidas e spec revisada por uma pessoa.

## Revisão
- [ ] Sem código ou pseudocódigo de terceiros
- [ ] Sem nomes internos não documentados
- [ ] Toda afirmação tem fonte ou experimento
