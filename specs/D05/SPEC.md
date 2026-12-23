# D05 · Sistema de arquivos FAT32/exFAT

| Campo | Valor |
|---|---|
| Estado | rascunho; código em `kernel/comum/src/{volume,formatar}.rs` |
| Analista | sessão assistida por IA, 23/12/2026 |
| Revisor | pendente |
| Exceção da seção 4 usada? | não |
| Depende de | D02, K06, K07 |

## Objetivo
Ler e gravar discos FAT32 e exFAT que o Windows e outros sistemas também leem e gravam.

## Fora do escopo
FAT12 e FAT16 (só o boot os lê), partições (o volume ocupa o disco inteiro), setores diferentes de 512 bytes, TexFAT, rótulo do volume, horário universal no exFAT e as permissões opcionais do exFAT.

## Fontes
"Microsoft Extensible Firmware Initiative FAT32 File System Specification", versão 1.03. "exFAT file system specification", Microsoft Learn. **Falta conferir as fontes na revisão.**

## Comportamento
- **R1** O volume só é aceito se as medidas do setor de boot forem possíveis e couberem no disco. Medidas absurdas dão erro, nunca travamento.
- **R2** FAT32: arquivos até 4 GiB menos 1 byte, duas cópias da tabela sempre iguais ao desligar, os quatro bits altos de cada valor preservados.
- **R3** Nomes têm até 255 letras, guardam maiúsculas e minúsculas como foram escritos e são comparados sem diferenciá-las. No FAT32, nome que não cabe em 8.3 ganha também um curto, como `NOMECO~1.DAD`; nome que só difere de 8.3 por estar em minúsculas usa os dois bits que o Windows usa.
- **R4** exFAT: a comparação usa a tabela de maiúsculas do próprio volume. Arquivos com partes seguidas dispensam a tabela; a parte ainda não escrita de um arquivo é lida como zeros.
- **R5** Itens principais do exFAT de tipos que não conhecemos não são apagados. O espaço e os itens secundários que eles tenham ainda não são reconhecidos: um conserto os trataria como restos.
- **R6** Pasta com conteúdo não é removida. Uma pasta não pode ir para dentro dela mesma.
- **R7** O conserto, ao ligar um volume que não foi desligado direito, solta espaço sem dono, corta sequências quebradas, tira descrições pela metade e nomes repetidos, limpa o que sobrou depois do fim das pastas e iguala as cópias da tabela.
- **R8** Formatar cria um volume vazio; é usado só nos testes, em arquivo.

## Critérios de aceite
- [x] Operações sorteadas comparadas com um modelo em memória, com a estrutura inteira conferida depois (`cargo test`, `igual_ao_modelo`).
- [x] Volumes com bytes estragados ao acaso nunca derrubam o código (`cargo test`, `volumes_estragados`).
- [x] Imagens gravadas pelo kernel passam em `testes/volume.py`, um verificador rigoroso feito só pelas especificações, sem código em comum com o kernel (casos `arquivos`, `cancelar`, `desligar` e `energia`).
- [x] O kernel lê volumes criados por esse outro programa (mesmos casos).
- [x] FAT32 trocado com o Linux (`vfat`, no WSL, sobre cópias das imagens): ele leu 28 arquivos do kernel com as mesmas somas SHA-256; mudou o volume, e o kernel continuou nele com os 60 arquivos do Linux intactos. O 7-Zip também leu a imagem sem erro. Prova feita à mão em 23/12/2026; não está no teste automático.
- [x] Imagens gravadas pelo kernel passam sem nenhum defeito em `fsck.fat -n` (dosfstools 4.2) e `fsck.exfat -n` (exfatprogs 1.2.2): 16 imagens, 12 delas de energia cortada e consertadas. Prova feita à mão em 23/12/2026.
- [x] O kernel usa volumes criados por `mkfs.fat` e `mkfs.exfat`, também depois de uma queda, e eles continuam sem defeito nas mesmas ferramentas.
- [x] **Disco gravado passa no `chkdsk`**, em FAT32 e exFAT: no Windows 11 (compilação 26300), quatro discos, dois deles com a energia cortada e consertados, deram código 0, e os 111 arquivos lidos pelo Windows têm as mesmas somas SHA-256 (23/12/2026, `kernel/testes/chkdsk.py` e `chkdsk.ps1`).
- [ ] Fontes conferidas e spec revisada por uma pessoa.

## Revisão
- [ ] Sem código ou pseudocódigo de terceiros
- [ ] Sem nomes internos não documentados
- [ ] Toda afirmação tem fonte ou experimento
