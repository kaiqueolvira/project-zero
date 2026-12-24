# K01 · Plataforma: interrupções, relógio, ACPI e vários processadores

| Campo | Valor |
|---|---|
| Estado | rascunho; código em `kernel/nucleo/src/{interrupcoes,relogio,partida,trava}.rs` e `kernel/comum/src/{acpi,pulso}.rs` |
| Analista | sessão assistida por IA, 22/12/2026 |
| Revisor | pendente |
| Exceção da seção 4 usada? | não |
| Depende de | B01 |

## Objetivo
O kernel recebe falhas do processador e interrupções, conta o tempo e usa todos os processadores.

## Fora do escopo
Economia de energia do processador e computador real. A data e a hora estão na K04.

## Fontes
- Intel SDM, volume 3: interrupções, gerenciamento de tarefas, APIC e início de vários processadores.
- ACPI Specification 6.5: raiz (5.2.5), FADT (5.2.9), MADT (5.2.12) e relógio de energia (4.8.3.3).
- Folhas de dados do 8254, do 8259A e do 16550.
- Microsoft Learn: `timeBeginPeriod`, `timeEndPeriod` e `Sleep`. "Medido", no pulso ajustável, quer dizer observado no Windows 11 por `kernel/testes/pulso.py`, que só usa essas funções.
- Escrita de conhecimento prévio; **falta conferir com os documentos na revisão**.

## Comportamento
- **R1** Falha do processador dentro do kernel informa nome, código, processador, instrução e, na falha de página, o endereço. O kernel para, com resultado de erro.
- **R2** Falha dupla e NMI usam pilhas próprias em cada processador.
- **R3** Os controladores antigos ficam mascarados e fora dos números das exceções.
- **R4** Cada processador tem um relógio que dispara 64 vezes por segundo (15,625 ms, como medido no Windows), calibrado pelo 8254. Ele só acorda o processador: a hora vem do relógio da ACPI, então pulsos perdidos não atrasam o sistema. A hora nunca volta, em nenhum processador. Uma espera nunca encurta e acaba no primeiro pulso depois do prazo (medido).
- **R5** Tabela ACPI com tamanho impossível ou soma errada é ignorada. Item de tamanho zero não prende o leitor.
- **R6** Todos os processadores que a ACPI informa são ligados, até 16. Um que não responda fica de fora, sem impedir o início.
- **R7** Só um processador por vez roda código do kernel (trava única). Os programas rodam em todos ao mesmo tempo.
- **R8** Mudar a memória de um processo só termina quando todos os processadores que o rodam esqueceram a tradução antiga.
- **R9** O texto sai pela serial COM1 e pela tela, com letras desenhadas para o projeto. Porta serial com defeito não prende o kernel.
- **R10** O controlador de interrupções funciona nos dois modos. O x2APIC é usado quando o firmware já o ligou, quando algum processador tem número acima de 254 e em máquina virtual que o ofereça. Em computador real, fora desses casos, fica o modo comum, porque a Intel pede que o x2APIC venha com o remapeamento de interrupções, que não temos. As interrupções dos dispositivos vão para o primeiro processador; se o número dele passar de 254, o kernel para com mensagem.
- **R11** Um programa pode pedir um pulso mais curto, em milissegundos inteiros a partir de 1. O sistema usa o menor pedido em vigor; de 16 ms para cima, vale o pulso comum. O tempo é contado em partes de 1/1024 s, então 1 ms vira 0,977 ms.
- **R12** Pedidos contam por programa e por valor. Desistir de um valor que não está pedido é erro, assim como pedir zero (medido). Os pedidos acabam com o programa.
- **R13** Só as esperas de quem pediu ficam mais precisas (medido). As dos outros continuam no ritmo do pulso comum.
- **R14** Mudar o pulso não atrasa nem adianta a hora, não muda a fatia de tempo das threads e não deixa um programa prender o processador.

## Diferenças conhecidas para o Windows
Cada programa pode ter até 32 valores diferentes pedidos ao mesmo tempo; o Windows não documenta um limite. A hora em milissegundos do kernel fica mais fina com o pulso curto. No Windows, `GetTickCount` continua a andar de 16 em 16 ms mesmo com o pulso de 1 ms (medido); a camada que o implementar deve arredondar. Se a máquina ficar parada por mais de 4 s sem ler o relógio da ACPI, a parte que passar disso se perde.

## Critérios de aceite
- [x] Leitura da ACPI testada com tabelas boas e ruins.
- [x] 64 pulsos levam 1000 ms, com erro de até 1% (caso `inicio`, com o tempo do QEMU contado por instruções).
- [x] Falha proposital é informada e vira código de erro (caso `falha`).
- [x] Quatro processadores rodam programas ao mesmo tempo, e tirar o acesso de uma página vale em todos (caso `programas`).
- [x] Esperas de 1, 16, 20 e 50 ms na faixa medida no Windows (caso `programas`).
- [x] Relógio estável por 1 h, em 4 núcleos (caso `relogio`, no processador real, com o pulso de 15,625 ms): 3664,97 s no computador e 3665,00 s no kernel; pior diferença momentânea de 250 ms. Feita antes do pulso ajustável; falta repetir.
- [x] Pulso de 1 ms: esperas de 1, 5 e 20 ms atrasam menos de 2 ms, e outro programa segue no ritmo comum, com o processador imitado (caso `pulso`). Falta provar no processador real.
- [x] Modo x2APIC com quatro processadores, e com um de número 256 (caso `x2apic`).
- [ ] Fontes conferidas e spec revisada por uma pessoa.

## Revisão
- [ ] Sem código ou pseudocódigo de terceiros
- [ ] Sem nomes internos não documentados
- [ ] Toda afirmação tem fonte ou experimento
