# R01 · Pilha TCP/IP

| Campo | Valor |
|---|---|
| Estado | rascunho; código em `kernel/comum/src/rede/`, `kernel/nucleo/src/{rede,e1000,virtio}.rs` |
| Analista | sessão assistida por IA, 24/12/2026 |
| Revisor | pendente |
| Exceção da seção 4 usada? | não |
| Depende de | D02, K06 |

## Objetivo
Os programas conversam por TCP, UDP e eco ("ping"), em IPv4 e IPv6, com outros computadores e entre si, mesmo quando a rede perde, repete ou troca a ordem dos pacotes.

## Fora do escopo
A interface Winsock (R02), TLS (S04), firewall (R06) e Wi-Fi (R07). Encaminhar pacotes de outros. Participar de grupos (multicast) a pedido de programas. Marcas de tempo do TCP, ECN, manter viva uma conexão parada e um soquete que atenda IPv4 e IPv6 juntos. Placas além da virtio e das Intel 82540EM, 82545EM e 82574L.

## Fontes
RFCs 826 e 5227 (ARP), 791, 792, 815 e 1191 (IPv4), 8200, 4443, 4861, 4862, 7217, 8201, 5722 e 3810 (IPv6), 768 (UDP), 9293, 5681, 6298, 6675, 2018, 7323 e 6528 (TCP). Virtual I/O Device 1.x, da OASIS. Manuais públicos da Intel para as famílias 8254x e 82574. Página "Windows Sockets Error Codes", da Microsoft, para os números de erro. **Escrito de conhecimento prévio dessas fontes; falta conferir seção por seção na revisão.**

## Comportamento
- **R1** O TCP entrega todos os bytes, em ordem e uma vez só, ou informa a falha.
- **R2** Ele repete o que se perdeu, pelo tempo medido ou por avisos repetidos, usa as confirmações seletivas quando o outro as aceita e diminui o ritmo quando há perda.
- **R3** Com quem recebe parado, quem manda para e volta sozinho, mesmo que o aviso de "há lugar" se perca.
- **R4** Fechar entrega o que já foi mandado. Fechar com dados sem ler derruba a conexão, e o outro lado recebe o erro 10054.
- **R5** UDP guarda os limites das mensagens. Uma maior que o pacote da rede vai dividida; uma maior que a memória de quem lê é cortada, com o erro 10040.
- **R6** Erros: 10061 porta sem ninguém, 10060 sem resposta, 10065 vizinho que não existe, 10051 sem caminho, 10048 porta em uso, 10049 endereço que não é daqui, 10013 mandar a todos sem pedir, 10057 sem ligação, 10056 já ligado, 10035 se não quis esperar. Um soquete UDP recebe 10054 quando a mensagem anterior bateu em porta fechada.
- **R7** O que vai para `127.0.0.1`, `::1` ou um endereço daqui nunca sai pela placa.
- **R8** Pacote com soma errada, malformado ou que imita nosso endereço é jogado fora, sem derrubar o kernel.
- **R9** Os números iniciais, as portas e os identificadores não podem ser adivinhados de fora.
- **R10** Soquetes de um programa que acaba são fechados.

## Dúvidas abertas
- Os erros de R4 a R6 vêm da documentação; **nenhum foi medido no Windows** com esta interface. A R02 deve medi-los.
- Sem o gerador do processador, a semente de R9 vem só do contador de ciclos, que é fraca.
- A Intel 82540EM não avisa por MSI: o kernel a consulta a cada pulso, e ela fica mais lenta.
- Com janelas de 256 KiB, um caminho longo e rápido não é usado por inteiro.

## Critérios de aceite
- [x] Computadores simulados conversam em TCP com até 35% de perda, repetição, atraso e bits trocados, sem perder nem trocar um byte (`cargo test -p basculante-comum --test rede`).
- [x] Contra o TCP/IP do Linux, com as placas virtio e Intel 82574L, sem perda e com 3% de perda: 1,5 MB de ida e volta em IPv4 e em IPv6, mensagens divididas, recusa de porta fechada e seis conversas abertas pelo Linux (`testar.py rede_linux`, 24/12/2026, com o processador de verdade).
- [x] As três placas baixam uma página no QEMU e avisam quando algo chega (`testar.py rede`, nos dois modos).
- [ ] Placa de rede de verdade, em um PC. **Nunca testado.**
- [ ] Fontes conferidas e spec revisada por uma pessoa.

## Revisão
- [ ] Sem código ou pseudocódigo de terceiros
- [ ] Sem nomes internos não documentados
- [ ] Toda afirmação tem fonte ou experimento
