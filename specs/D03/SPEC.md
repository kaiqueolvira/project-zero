# D03 · NVMe e AHCI

| Campo | Valor |
|---|---|
| Estado | rascunho; código em `kernel/comum/src/discos.rs`, `kernel/nucleo/src/disco.rs`, `nvme.rs` e `ahci.rs` |
| Analista | sessão assistida por IA, 23/12/2026 |
| Revisor | pendente |
| Exceção da seção 4 usada? | não |
| Depende de | D01, K06 |

## Objetivo
Usar os discos que os computadores têm hoje: NVMe e SATA.

## Fora do escopo
Partições; setores de 4096 bytes; vários pedidos ao mesmo tempo; ligar e desligar com o computador ligado (K11); leitores de CD; multiplicadores de porta; economia de energia; discos com senha.

## Fontes
NVM Express Base Specification 1.4: registradores (3.1), filas (4), comandos do controlador (5) e identificação (5.15); NVM Command Set: leitura, gravação e guardar. Serial ATA AHCI 1.3.1: registradores (3), memória da porta (4), início e erros (6 e 10). ATA/ATAPI Command Set: IDENTIFY DEVICE, READ/WRITE DMA EXT e FLUSH CACHE EXT. **Escrita de conhecimento prévio; falta conferir na revisão.**

## Comportamento
- **R1** O resto do kernel vê todos os discos do mesmo jeito: ler, gravar e guardar, em setores de 512 bytes.
- **R2** Um disco só recebe gravações se começar com uma marca nossa, ou se for inteiro um volume FAT32 ou exFAT, sem partições. Qualquer outro é só lido, e só o primeiro setor.
- **R3** Pedido fora do disco é recusado antes de chegar a ele.
- **R4** "Guardar" só termina com tudo o que foi gravado a salvo. Se o disco diz que não adia gravações, nada é pedido.
- **R5** Erro do disco volta a quem pediu, e o pedido seguinte funciona. No AHCI, a porta é religada.
- **R6** Um disco que passa do limite sem responder não é mais usado, porque ainda pode mexer na memória do pedido.
- **R7** NVMe: usa o primeiro espaço ativo com setores de 512 bytes, entre os 16 primeiros. Sem nenhum, o disco é recusado e o resto segue.
- **R8** AHCI: pede o controlador ao firmware, usa todas as portas com disco e ignora as outras.

## Critérios de aceite
- [x] Lê e grava disco virtual NVMe e SATA, conferido no arquivo pelo lado de fora (casos `nvme` e `sata`).
- [x] Nos dois: arquivos com as respostas do Windows, quedas no meio de gravações, troca de memória e erro de leitura que só derruba um programa.
- [x] Montagem dos comandos e leitura das descrições (`cargo test`, `discos`).
- [ ] Lê e grava disco real. **Nunca testado.**
- [ ] Fontes conferidas e spec revisada por uma pessoa.

## Revisão
- [ ] Sem código ou pseudocódigo de terceiros
- [ ] Sem nomes internos não documentados
- [ ] Toda afirmação tem fonte ou experimento
