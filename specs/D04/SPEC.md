# D04 · USB: xHCI, teclado, mouse e armazenamento

| Campo | Valor |
|---|---|
| Estado | rascunho; código em `kernel/comum/src/usb.rs`, `kernel/nucleo/src/xhci.rs` e `usb.rs` |
| Analista | sessão assistida por IA, 23/12/2026 |
| Revisor | pendente |
| Exceção da seção 4 usada? | não |
| Depende de | D01, K11 |

## Objetivo
Usar teclado, mouse e pendrive USB, inclusive atrás de hubs.

## Fora do escopo
Controladores anteriores ao xHCI; hubs de 5 Gb/s ou mais; som, câmera, impressora e outros aparelhos; tela de toque USB; discos com setores que não sejam de 512 bytes; UAS; mais de uma unidade por aparelho; tabela de partições GPT; economia de energia por aparelho.

## Fontes
eXtensible Host Controller Interface 1.2: registradores (5), anéis e mensagens (4.9 e 6.4), contextos (6.2), ligação de aparelhos (4.3) e recuperação de pontos parados (4.6.8 e 4.10.2). USB 2.0: pedidos de controle e descrições (9), hubs (11). Device Class Definition for HID 1.11 e HID Usage Tables. Mass Storage Bulk-Only Transport 1.0. SCSI: INQUIRY, TEST UNIT READY, REQUEST SENSE, READ CAPACITY, READ, WRITE e SYNCHRONIZE CACHE. **Escrita de conhecimento prévio; falta conferir na revisão.**

## Comportamento
- **R1** O kernel pede o controlador ao firmware, o reinicia e apresenta cada aparelho que achar. Um aparelho com defeito não atrapalha os outros: tenta-se três vezes e só de novo quando ele sair.
- **R2** Nada do que o aparelho diz é aceito sem conferir: descrição errada é recusada e nunca derruba o kernel.
- **R3** As teclas chegam aos programas iguais às do teclado antigo (D08), com repetição depois de meio segundo. Todos os teclados dividem o Shift e a trava de maiúsculas, e a luz dela acompanha. Teclado retirado solta as teclas.
- **R4** O mouse é entendido pela descrição dele: botões, roda, passos ou lugar na tela.
- **R5** Disco: só o tipo comum de pendrive, com setores de 512 bytes. O volume é o disco inteiro ou a primeira partição FAT32 ou exFAT da tabela antiga. Nada é gravado fora dele.
- **R6** Erro do disco volta a quem pediu, e o pedido seguinte funciona. Quando os dois lados se desencontram, a conversa recomeça.
- **R7** Hubs comuns, até cinco em sequência.
- **R8** Um disco USB nunca é usado para a troca de memória.

## Dúvidas abertas
- Ordem de tentativas para aparelhos de verdade que falham na primeira conversa: só se descobre com eles.

## Critérios de aceite
- [x] Só com USB: digitação, Shift, repetição, ponteiro e roda; teclado atrás de hub (caso `usb`).
- [x] Pendrive com partição: lê, grava, move e lista; o que está fora da partição não muda, e o volume passa no verificador separado (caso `usb`).
- [x] Outro modelo de controlador, erro de leitura e ponteiro que diz o lugar (caso `usb_ruim`).
- [x] Descrições, mensagens e lixo sorteado (`cargo test`, `usb`).
- [ ] Teclado e pendrive reais. **Nunca testado.**
- [ ] Fontes conferidas e spec revisada por uma pessoa.

## Revisão
- [ ] Sem código ou pseudocódigo de terceiros
- [ ] Sem nomes internos não documentados
- [ ] Toda afirmação tem fonte ou experimento
