# B01 · Aplicativo de boot UEFI

| Campo | Valor |
|---|---|
| Estado | rascunho, etapa K1 implementada; código em `kernel/boot` |
| Analista | sessão assistida por IA, 22/12/2026 |
| Revisor | pendente |
| Exceção da seção 4 usada? | não |
| Depende de | — |

## Objetivo
O firmware UEFI abre o nosso aplicativo, que carrega o nosso kernel e entrega a ele a máquina.

## Fora do escopo
Boot por BIOS antigo, Secure Boot (B03), boot pela rede e mais de 512 GiB de memória.

## Fontes
- UEFI Specification 2.10: seções 4.3 (tabela do sistema), 7.2 e 7.4 (memória e fim dos serviços de boot), 9.1 (imagem carregada), 12.3, 12.4 e 12.9 (teclado, texto e vídeo), 13.4 e 13.5 (arquivos).
- "System V ABI, AMD64" e "Tool Interface Standard ELF", para o formato do kernel.
- Escrita de conhecimento prévio; **falta conferir com os documentos na revisão**. As posições dos campos são verificadas na compilação.

O boot e o kernel são nossos dos dois lados, então nada aqui imita o Windows.

## Comportamento
- **R1** O arquivo fica em `\EFI\BOOT\BOOTX64.EFI`, o caminho padrão de mídia. Configuração e kernels vêm da mesma partição.
- **R2** O kernel é um ELF64 executável de endereço fixo, para x86-64, com todos os trechos a partir de `0xffffffff80000000`. É recusado, antes de executar qualquer instrução, se estiver cortado ou tiver trecho desalinhado, sobreposto, fora da faixa ou ao mesmo tempo gravável e executável, ou entrada fora de trecho executável.
- **R3** Cada trecho recebe só as permissões que declara, e o que não está no arquivo fica zerado.
- **R4** Toda a memória física usável (no mínimo 4 GiB, e a tela) aparece também a partir de `0xffff800000000000`, sem permissão de executar.
- **R5** O kernel começa com interrupções desligadas, pilha de 64 KiB alinhada e, no primeiro argumento, o endereço da entrega: marca, versão, opções, tela, raiz da ACPI, programas e mapa de memória. Outra marca ou versão faz o kernel parar.
- **R6** O mapa tem três tipos: livre, reservado e "do boot" (kernel, tabelas, pilha e entrega). Trecho que não couber na lista fica de fora e não é usado.
- **R7** Só são aceitas telas de 32 bits com memória direta. Sem isso, o kernel segue só pela porta serial.
- **R10** Uma entrada pode pedir o tamanho da tela. Vale o modo exato ou, sem ele, o maior que caiba no pedido nas duas medidas. Se nenhum couber ou o firmware recusar, há uma mensagem e a tela fica como estava.
- **R8** Se o mapa mudar antes de o firmware liberar a máquina, é lido de novo, até 5 vezes.
- **R9** Qualquer erro mostra uma mensagem, espera 5 s e volta ao firmware.

## Dúvidas abertas
- Comportamento em firmware de PC real: só na K4.

## Critérios de aceite
- [x] Arquivos ELF hostis recusados sem pânico (`kernel/comum/tests/k1.rs`).
- [x] O QEMU mostra texto do nosso kernel, na tela e na serial (casos `inicio` e `tela`).
- [ ] A tela muda para o tamanho pedido ou para o maior que cabe nele (caso `modo_de_tela`).
- [x] Kernel inválido gera mensagem e não executa (caso `disco_ruim`).
- [ ] Fontes conferidas e spec revisada por uma pessoa.

## Revisão
- [ ] Sem código ou pseudocódigo de terceiros
- [ ] Sem nomes internos não documentados
- [ ] Toda afirmação tem fonte ou experimento
