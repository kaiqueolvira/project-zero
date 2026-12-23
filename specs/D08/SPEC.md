# D08 · Entrada

| Campo | Valor |
|---|---|
| Estado | rascunho, etapa K2 implementada; código em `kernel/comum/src/entrada.rs` e `kernel/nucleo/src/entrada.rs` |
| Analista | sessão assistida por IA, 22/12/2026 |
| Revisor | pendente |
| Exceção da seção 4 usada? | não |
| Depende de | K01 |

## Objetivo
Entregar teclas e movimentos do mouse aos programas.

## Fora do escopo da K2
Toque, USB (D04), roda do mouse, luzes do teclado, teclado brasileiro e outras disposições.

## Fontes
Documentação pública do controlador 8042 e dos protocolos PS/2 de teclado (conjunto 1) e mouse. ACPI 6.5, 5.2.12, para as linhas de interrupção. **Escrita de conhecimento prévio; falta conferir na revisão.**

## Comportamento
- **R1** Cada tecla apertada ou solta vira um aviso com código e, se houver, letra na disposição americana. Shift e trava de maiúsculas são respeitados.
- **R2** Pause, teclas estendidas e respostas do teclado não geram letras falsas.
- **R3** Cada aviso vai para um só programa, por ordem de chegada de quem espera. Cabem 256; os excedentes se perdem.
- **R4** O ponteiro começa em 0, 0 e nunca sai da tela.
- **R5** Pacote de mouse fora de passo é descartado até o próximo começo válido.
- **R6** Sem teclado ou mouse, o kernel segue.

## Critérios de aceite
- [x] R1, R2, R4 e R5 testados no computador comum.
- [x] Digitação e ponteiro no QEMU (caso `duplas`).
- [ ] Toque.
- [ ] Fontes conferidas e spec revisada por uma pessoa.

## Revisão
- [ ] Sem código ou pseudocódigo de terceiros
- [ ] Sem nomes internos não documentados
- [ ] Toda afirmação tem fonte ou experimento
