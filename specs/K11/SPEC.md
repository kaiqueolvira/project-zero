# K11 · Plug and Play e energia

| Campo | Valor |
|---|---|
| Estado | rascunho; código em `kernel/nucleo/src/dispositivos.rs`, `usb.rs`, `arquivos.rs` e `energia.rs`; tabelas em `kernel/comum/src/acpi.rs` |
| Analista | sessão assistida por IA, 23/12/2026 |
| Revisor | pendente |
| Exceção da seção 4 usada? | não |
| Depende de | K01, K06, D01 |

## Objetivo
Achar os dispositivos, aceitar que cheguem e saiam com tudo rodando, e desligar, reiniciar e suspender sem perder dados.

## Fora do escopo
Suspensão que corta a energia da placa (S3) e hibernação; interpretador da ACPI, e com ele bateria, tampa e temperatura; economia por dispositivo; troca a quente de placas PCIe; placas sem os registradores fixos de energia.

## Fontes
ACPI 6.5: tabela fixa (5.2.9), registradores de energia (4.8.3), estado desligado `_S5` (7.4) e formato do código (20.2). Documentação da Microsoft de `ExitWindowsEx`, `InitiateSystemShutdownEx`, `SetSuspendState` e `CM_Request_Device_Eject`. **Escrita de conhecimento prévio; falta conferir na revisão.**

## Comportamento
- **R1** Um disco que chega ganha a primeira letra livre a partir de D:. Quando sai, a letra some.
- **R2** Retirado sem aviso: arquivos abertos dele dão erro 1167, mesmo que o disco volte. Os outros discos não são afetados.
- **R3** Retirado com segurança: tudo é gravado antes. Com arquivo aberto, a retirada é recusada (32).
- **R4** Pedir para desligar, reiniciar ou suspender exige o privilégio de desligar ligado na ficha. Antes de qualquer um dos três, o que falta vai para os discos.
- **R5** Desligar usa o estado S5 da ACPI. Reiniciar usa o registrador da tabela fixa e, se ele falhar, o controlador de teclado.
- **R6** O botão de energia desliga, a menos que um programa tenha pedido para decidir. Se esse programa acaba, o botão volta a desligar.
- **R7** Suspenso: nenhuma thread de programa roda e a tela fica preta. Uma tecla ou o botão acorda, a tela volta como estava e a tecla não chega a nenhum programa. Esperas que venceram acabam logo depois.

## Dúvidas abertas
- O código 1167 em R2 foi escolhido sem medir no Windows.
- O `_S5` é procurado pelos bytes, sem interpretar o código da ACPI; uma placa que o calcule não será desligada.
- Uma suspensão mais econômica depende de cada placa.

## Critérios de aceite
- [x] Disco USB ligado e retirado várias vezes, com e sem aviso, sem perder dados nem memória (caso `usb`).
- [x] Desligar, reiniciar, botão e três suspensões (caso `botao`).
- [x] Tabelas de energia boas, ruins e cortadas (`cargo test`, `acpi_energia`).
- [ ] PC real. **Nunca testado.**
- [ ] Fontes conferidas e spec revisada por uma pessoa.

## Revisão
- [ ] Sem código ou pseudocódigo de terceiros
- [ ] Sem nomes internos não documentados
- [ ] Toda afirmação tem fonte ou experimento
