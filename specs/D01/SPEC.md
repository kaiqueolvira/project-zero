# D01 · PCI/PCIe

| Campo | Valor |
|---|---|
| Estado | rascunho, etapa K2 implementada; código em `kernel/comum/src/pci.rs` e `kernel/nucleo/src/pci.rs` |
| Analista | sessão assistida por IA, 22/12/2026 |
| Revisor | pendente |
| Exceção da seção 4 usada? | não |
| Depende de | K01 |

## Objetivo
Achar os dispositivos do barramento e deixá-los prontos para uso.

## Fora do escopo
Escolha de endereços (usamos os do firmware), mais de uma mensagem por dispositivo e conexão a quente.

## Fontes
PCI Local Bus Specification 3.0: área de configuração, capacidades, MSI, MSI-X; PCI-to-PCI Bridge Architecture 1.2; PCI Express Base Specification: configuração estendida; PCI Firmware Specification 3.x: tabela MCFG. **Escrita de conhecimento prévio; falta conferir na revisão.**

## Comportamento
- **R1** Todas as funções são listadas, inclusive atrás de pontes. As funções 1 a 7 só são consultadas se a função 0 avisar que existem.
- **R2** Ponte ou lista de capacidades em círculo não prende o leitor.
- **R3** Região de memória de 32 ou 64 bits é reconhecida; de portas ou sem endereço, é ignorada.
- **R4** MSI-X: a entrada 0 da tabela manda a interrupção pedida a este processador.
- **R6** A tabela MCFG do firmware diz onde a configuração de 4 KiB de cada função aparece na memória. Sem ela, ou com ela errada, valem as portas antigas e só os primeiros 256 bytes.
- **R7** Capacidades estendidas são lidas a partir do byte 256; lista em círculo ou fora do lugar não prende o leitor.
- **R8** A busca parte do barramento 0 e de cada outro que não esteja atrás de uma ponte já vista, até o último que a tabela descreve.
- **R5** MSI simples: uma mensagem só, para este processador. É usado quando o dispositivo não tem MSI-X (SATA, USB).

## Critérios de aceite
- [x] R1 a R3 testados no computador comum com barramento simulado.
- [ ] R6 a R8 testados no computador comum (feito, `k2.rs`) e no QEMU, com uma segunda raiz e o número de série de uma placa (caso `dispositivos`). **O caso novo ainda não rodou.**
- [ ] Lista igual à do QEMU, com ponte (caso `dispositivos`). Passava antes de R6 a R8; **falta repetir**.
- [ ] Interrupção MSI-X recebida do disco (caso `dispositivos`). **Falta repetir.**
- [ ] Fontes conferidas e spec revisada por uma pessoa.

## Revisão
- [ ] Sem código ou pseudocódigo de terceiros
- [ ] Sem nomes internos não documentados
- [ ] Toda afirmação tem fonte ou experimento
