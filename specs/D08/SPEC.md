# D08 · Entrada

| Campo | Valor |
|---|---|
| Estado | rascunho, etapa K2 implementada; código em `kernel/comum/src/entrada.rs` e `kernel/nucleo/src/entrada.rs` |
| Analista | sessão assistida por IA, 22/12/2026 |
| Revisor | pendente |
| Exceção da seção 4 usada? | não |
| Depende de | K01 |

## Objetivo
Entregar teclas, movimentos do mouse e toques aos programas.

## Fora do escopo da K2
USB (D04), gestos, letras de Control e disposições além da americana e da brasileira (ABNT2).

## Fontes
Documentação pública do controlador 8042 e dos protocolos PS/2 de teclado (conjunto 1) e mouse. ACPI 6.5, 5.2.12, para as linhas de interrupção. Virtual I/O Device (VIRTIO) 1.x, "Input Device", e o protocolo público de vários toques do Linux (tipo B, documentação do kernel) para a tela de toque. Microsoft Learn: `ToUnicodeEx`, usada para medir as duas disposições no Windows 11 (compilação 26300) com `kernel/diferencial`. **Escrita de conhecimento prévio; falta conferir na revisão.**

## Comportamento
- **R1** Cada tecla apertada ou solta vira um aviso com código e, se houver, letra na disposição escolhida, americana ou brasileira. Shift e trava de maiúsculas são respeitados.
- **R2** Pause, teclas estendidas e respostas do teclado não geram letras falsas.
- **R3** Cada aviso vai para um só programa, por ordem de chegada de quem espera. Cabem 256; os excedentes se perdem.
- **R4** O ponteiro começa em 0, 0 e nunca sai da tela.
- **R5** Pacote de mouse fora de passo é descartado até o próximo começo válido.
- **R6** Sem teclado, mouse ou tela de toque, o kernel segue.
- **R7** Se o mouse tem roda, os passos dela se somam. Para longe da pessoa é positivo.
- **R8** A tela de toque acompanha até 10 dedos. Cada um avisa que baixou, moveu ou subiu, com a posição em pixels e sempre dentro da tela. Os avisos só saem quando o aparelho completa o conjunto.
- **R9** Movimento ainda não lido do mesmo dedo é trocado pelo mais novo. Cabem 256 avisos; os últimos lugares são só para dedos que sobem. Sem lugar, um dedo novo se perde inteiro; quem viu um dedo baixar sempre o vê subir.
- **R10** Na brasileira, um acento espera a próxima letra e se junta a ela. Se não combinam, saem os dois; com espaço, só o acento (medido). Soltar teclas não o perde.
- **R11** Na brasileira, o Alt da direita (AltGr) dá os símbolos medidos, como ², ª e ₢. Na americana, ele não muda as letras.
- **R13** As travas de maiúsculas, numérica e de rolagem mudam a cada aperto, e a repetição da tecla não conta. Com a numérica ligada, o teclado numérico dá números; com Shift ou sem ela, dá setas e afins.
- **R14** As luzes de todos os teclados, PS/2 e USB, mostram as três travas. Teclado que não responde ao pedido de luz continua servindo.
- **R12** A disposição vale para todos os teclados. Trocá-la esquece o acento à espera.

## Critérios de aceite
- [x] R1, R2, R4, R5, R7 e R8 testados no computador comum.
- [x] Digitação, ponteiro e roda no QEMU (caso `duplas`).
- [x] Dois dedos ao mesmo tempo no QEMU, com tela virtio (caso `toque`). Nenhuma tela de verdade foi testada.
- [x] R9 a R12 testados no computador comum.
- [x] As duas disposições iguais às do Windows, com o teclado numérico (`diferencial`, modo `teclado`, 24/12/2026: 288 apertos na americana e 1.166 na brasileira).
- [x] Teclado brasileiro no QEMU (casos `teclas` e `toque`, em 24/12/2026).
- [ ] Travas e luzes do teclado no QEMU (caso `teclas`). Em 24/12/2026 a parte PS/2 passou; na USB, o teste digitou antes de o teclado estar pronto. Já corrigido. **Falta repetir**, e também o caso `toque`, porque a fila mudou.
- [ ] Fontes conferidas e spec revisada por uma pessoa.

## Revisão
- [ ] Sem código ou pseudocódigo de terceiros
- [ ] Sem nomes internos não documentados
- [ ] Toda afirmação tem fonte ou experimento
