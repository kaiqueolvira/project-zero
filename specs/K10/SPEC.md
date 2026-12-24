# K10 · Comunicação local entre processos

| Campo | Valor |
|---|---|
| Estado | rascunho; código em `kernel/comum/src/estado/canais.rs` e `kernel/nucleo/src/canais.rs` |
| Analista | sessão assistida por IA, 23/12/2026 |
| Revisor | pendente |
| Exceção da seção 4 usada? | não |
| Depende de | K04, K09 |

## Objetivo
Dar aos serviços do sistema um jeito rápido e seguro de conversar com os programas. É a base do RPC local (C03).

## Fora do escopo
Pipes e mailslots, que são públicos e têm a própria parte (A09); rede; e o formato do que vai dentro das mensagens (C03).

## Fontes
Projeto próprio. O mecanismo equivalente do Windows é interno e não documentado, então **não há comparação direta com o Windows aqui, e nada foi investigado nele**. As ideias gerais (porta, ligação, agir como o cliente) são as públicas de "Impersonation Levels" e "Interprocess Communications", no Microsoft Learn. **Falta conferir as fontes na revisão.**

## Comportamento
- **R1** Uma porta tem nome. Um nome em uso é erro: ninguém atende no lugar de quem chegou antes.
- **R2** Ligar-se exige um direito dado pelo descritor da porta (K09). Conta como gravar, então quem tem integridade menor que a da porta não se liga.
- **R3** Cada ligação é um canal com duas pontas. As mensagens chegam inteiras e em ordem, e podem ser enviadas antes de a ligação ser atendida.
- **R4** Portas e canais podem ser esperados como os outros objetos, inclusive junto com eles.
- **R5** Quando um lado fecha ou morre, o outro acorda, ainda lê o que já tinha chegado e depois recebe o aviso de fim.
- **R6** Uma mensagem leva até 16 KiB e 8 handles. Cada handle vai com os mesmos direitos ou menos. Blocos grandes vão por uma seção (memória compartilhada) enviada como handle.
- **R7** Portas e canais não podem ir dentro de mensagens: poderiam formar um círculo que nunca seria liberado.
- **R8** Se a mensagem não cabe, se o endereço é ruim ou se não há lugar para os handles, ela continua à espera.
- **R9** Cada processo pode ter até 256 KiB em mensagens não recebidas. Quem inunda só enche a própria conta. Quem envia escolhe quanto esperar por espaço: nada, um prazo ou sem prazo. A espera acaba quando alguém recebe uma mensagem dele, quando o canal fecha ou no prazo.
- **R10** Quem se liga escolhe a confiança: anônimo, identificar ou representar. Só no último quem atende pode agir como ele, e a K09 confere se pode. Quem se liga sempre sabe que processo atende e nunca age como ele.
- **R11** Fechar um job que encerra seus processos não usa recursão. Antes, uma corrente de 64 processos gastava 60 KB de pilha, e a do kernel tem 32 KB.

## Interface
Chamadas 70 a 77, próprias e provisórias, descritas em `kernel/nucleo/src/canais.rs`.

## Experimentos
No QEMU, com 4 processadores virtuais: 5.000 idas e voltas de 8 bytes entre dois processos em 1,8 s, cerca de 0,36 ms cada. Não representa um PC real.

## Dúvidas abertas
- Dois processos que só enviam, sem receber, e esperam sem prazo ficam presos um no outro. O serviço deve usar prazo ou receber em outra thread.
- Falta medir e diminuir o tempo de ida e volta quando a C03 existir.

## Critérios de aceite
- [ ] C03 local funciona sobre ela. **A C03 ainda não existe.**
- [x] Clientes ao mesmo tempo trocam mensagens e memória sem mistura nem perda (caso `conversa`).
- [x] Um cliente com integridade baixa só alcança a porta aberta a ele, e o servidor agindo como ele perde os próprios direitos (caso `conversa`).
- [x] Endereços ruins, tamanhos absurdos, inundação e morte no meio não atrapalham os outros (caso `conversa`).
- [x] Quem envia mais do que cabe espera e nada se perde; o prazo vence e o fim do outro lado acorda (caso `conversa`, `cargo test`, `espera_por_espaco_na_conta`).
- [x] Operações sorteadas, com processos morrendo, não deixam nenhum objeto para trás (`cargo test`, `sorteio_nao_deixa_restos`).
- [ ] Spec revisada por uma pessoa.

## Revisão
- [ ] Sem código ou pseudocódigo de terceiros
- [ ] Sem nomes internos não documentados
- [ ] Toda afirmação tem fonte ou experimento
