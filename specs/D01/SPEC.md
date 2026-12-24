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

## Fora do escopo da K2
Área de configuração estendida do PCIe, escolha de endereços (usamos os do firmware), mais de uma mensagem por dispositivo, conexão a quente e barramentos que não partem do 0.

## Fontes
PCI Local Bus Specification 3.0: área de configuração, capacidades, MSI, MSI-X; PCI-to-PCI Bridge Architecture 1.2. **Escrita de conhecimento prévio; falta conferir na revisão.**

## Comportamento
- **R1** Todas as funções são listadas, inclusive atrás de pontes. As funções 1 a 7 só são consultadas se a função 0 avisar que existem.
- **R2** Ponte ou lista de capacidades em círculo não prende o leitor.
- **R3** Região de memória de 32 ou 64 bits é reconhecida; de portas ou sem endereço, é ignorada.
- **R4** MSI-X: a entrada 0 da tabela manda a interrupção pedida a este processador.
- **R5** MSI simples: uma mensagem só, para este processador. É usado quando o dispositivo não tem MSI-X (SATA, USB).

## Critérios de aceite
- [x] R1 a R3 testados no computador comum com barramento simulado.
- [x] Lista igual à do QEMU, com ponte (caso `dispositivos`).
- [x] Interrupção MSI-X recebida do disco (caso `dispositivos`).
- [ ] Fontes conferidas e spec revisada por uma pessoa.

## Revisão
- [ ] Sem código ou pseudocódigo de terceiros
- [ ] Sem nomes internos não documentados
- [ ] Toda afirmação tem fonte ou experimento
