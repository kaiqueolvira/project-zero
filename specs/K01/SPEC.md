# K01 · Plataforma: interrupções, relógio e ACPI

| Campo | Valor |
|---|---|
| Estado | rascunho, etapa K1 implementada; código em `kernel/nucleo` |
| Analista | sessão assistida por IA, 22/12/2026 |
| Revisor | pendente |
| Exceção da seção 4 usada? | não |
| Depende de | B01 |

## Objetivo
O kernel recebe falhas do processador e interrupções, e conta o tempo.

## Fora do escopo da K1
Uso de mais de um processador, x2APIC, economia de energia, data e hora.

## Fontes
- Intel SDM, volume 3: capítulos de interrupções, gerenciamento de tarefas e APIC.
- ACPI Specification 6.5: raiz (5.2.5), FADT (5.2.9), MADT (5.2.12) e relógio de energia (4.8.3.3).
- Folhas de dados do 8254, do 8259A e do 16550.
- Escrita de conhecimento prévio; **falta conferir com os documentos na revisão**.

## Comportamento
- **R1** Falha do processador dentro do kernel informa nome, código, instrução e, na falha de página, o endereço. O kernel para, com resultado de erro.
- **R2** Falha dupla e NMI usam pilhas próprias, para informar mesmo com a pilha normal estragada.
- **R3** Os controladores antigos ficam mascarados e fora dos números das exceções.
- **R4** O relógio dispara 100 vezes por segundo, calibrado pelo temporizador 8254: a menor de 8 medidas de 10 ms, porque atrasos só aumentam a contagem. O tempo do sistema é a soma dos pulsos: se a máquina virtual for pausada, ele se atrasa, porque os pulsos perdidos não são recuperados. Em tempo real, com o computador ocupado, 100 pulsos já levaram 3147 ms; com o tempo do QEMU contado por instruções, levam 1000 ms. Corrigir isso com um relógio de referência fica para a prova de 1 h.
- **R5** Tabela ACPI com tamanho impossível ou soma errada é ignorada. Item de tamanho zero não prende o leitor.
- **R6** O kernel informa quantos processadores existem, mas usa um.
- **R7** O texto sai pela serial COM1 (115200, 8 bits, sem paridade) e pela tela, com letras desenhadas para o projeto. Porta serial com defeito não prende o kernel.
- **R8** Controlador em modo x2APIC é recusado com mensagem.

## Dúvidas abertas
- Estabilidade por 1 h e com 4 núcleos: a prova completa da parte fica para depois da K2.

## Critérios de aceite
- [x] Leitura da ACPI testada com tabelas boas e ruins.
- [x] 100 pulsos levam 1000 ms, com erro de até 1% e sem intervalo acima de 10,1 ms, com o tempo do QEMU contado por instruções, medidos pelo relógio da ACPI, que não participa da calibração (caso `inicio`).
- [x] Falha proposital é informada e vira código de erro (caso `falha`).
- [ ] Relógio estável por 1 h, em 4 núcleos.
- [ ] Fontes conferidas e spec revisada por uma pessoa.

## Revisão
- [ ] Sem código ou pseudocódigo de terceiros
- [ ] Sem nomes internos não documentados
- [ ] Toda afirmação tem fonte ou experimento
