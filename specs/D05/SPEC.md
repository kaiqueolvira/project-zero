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
FAT12 e FAT16 (só o boot os lê), partições (D03 e D04; aqui o volume ocupa o disco inteiro), TexFAT e as permissões opcionais do exFAT. O fuso do computador é configuração (A05, S05): até lá, a hora local é a do relógio.

## Fontes
"Microsoft Extensible Firmware Initiative FAT32 File System Specification", versão 1.03. "exFAT file system specification", Microsoft Learn. **Falta conferir as fontes na revisão.**

## Comportamento
- **R1** O volume só é aceito se as medidas do setor de boot forem possíveis e couberem no disco. Medidas absurdas dão erro, nunca travamento.
- **R2** FAT32: arquivos até 4 GiB menos 1 byte, duas cópias da tabela sempre iguais ao desligar, os quatro bits altos de cada valor preservados.
- **R3** Nomes têm até 255 letras, guardam maiúsculas e minúsculas como foram escritos e são comparados sem diferenciá-las. No FAT32, nome que não cabe em 8.3 ganha também um curto, como `NOMECO~1.DAD`; nome que só difere de 8.3 por estar em minúsculas usa os dois bits que o Windows usa.
- **R4** exFAT: a comparação usa a tabela de maiúsculas do próprio volume. Arquivos com partes seguidas dispensam a tabela; a parte ainda não escrita de um arquivo é lida como zeros.
- **R5** Itens do exFAT de tipos que não conhecemos não são apagados, nem o espaço que eles ocupam, também em um conserto. Os itens secundários desconhecidos de um arquivo o acompanham quando ele muda de nome ou de pasta, e o espaço deles é solto quando ele é excluído.
- **R6** Pasta com conteúdo não é removida. Uma pasta não pode ir para dentro dela mesma.
- **R7** O conserto, ao ligar um volume que não foi desligado direito, solta espaço sem dono, corta sequências quebradas, tira descrições pela metade e nomes repetidos, limpa o que sobrou depois do fim das pastas e iguala as cópias da tabela.
- **R8** Formatar cria um volume vazio; é usado só nos testes, em arquivo.

- **R9** Datas de criação, gravação e acesso são guardadas com a precisão de cada formato. No exFAT, uma data com fuso escrito é lida como horário universal.
- **R10** O rótulo tem até 11 letras (mais é 154) e pode ser lido e mudado. No FAT32 fica em maiúsculas.
- **R11** Um arquivo criado com um nome que saiu da mesma pasta há até 15 segundos fica com a data de criação de quem o tinha, seja ele excluído, renomeado ou levado para outra pasta. Vale também para quem ganha o nome ao ser renomeado, e a caixa das letras não conta. Pastas não herdam, mas um arquivo herda de uma pasta. Ficam lembradas as últimas 256 saídas. Pôr um arquivo por cima de outro não herda nada.

## Critérios de aceite
- [x] Operações sorteadas comparadas com um modelo em memória, com a estrutura inteira conferida depois (`cargo test`, `igual_ao_modelo`).
- [x] Volumes com bytes estragados ao acaso nunca derrubam o código (`cargo test`, `volumes_estragados`).
- [x] Imagens gravadas pelo kernel passam em `testes/volume.py`, um verificador rigoroso feito só pelas especificações, sem código em comum com o kernel (casos `arquivos`, `cancelar`, `desligar` e `energia`).
- [x] O kernel lê volumes criados por esse outro programa (mesmos casos).
- [x] FAT32 trocado com o Linux (`vfat`, no WSL, sobre cópias das imagens): ele leu 28 arquivos do kernel com as mesmas somas SHA-256; mudou o volume, e o kernel continuou nele com os 60 arquivos do Linux intactos. O 7-Zip também leu a imagem sem erro. Prova feita à mão em 23/12/2026; não está no teste automático.
- [x] Imagens gravadas pelo kernel passam sem nenhum defeito em `fsck.fat -n` (dosfstools 4.2) e `fsck.exfat -n` (exfatprogs 1.2.2): 16 imagens, 12 delas de energia cortada e consertadas. Prova feita à mão em 23/12/2026.
- [x] O kernel usa volumes criados por `mkfs.fat` e `mkfs.exfat`, também depois de uma queda, e eles continuam sem defeito nas mesmas ferramentas.
- [x] **Disco gravado passa no `chkdsk`**, em FAT32 e exFAT: no Windows 11 (compilação 26300), quatro discos, dois deles com a energia cortada e consertados, deram código 0, e os 111 arquivos lidos pelo Windows têm as mesmas somas SHA-256 (23/12/2026, `kernel/testes/chkdsk.py` e `chkdsk.ps1`).
- [x] Volumes com setores de 1024, 2048 e 4096 bytes passam pelas operações sorteadas e pelo conserto (`cargo test`, `setores_maiores`).
- [x] A data de criação volta como medido no Windows por `tunel` (`cargo test`, `nome_solto_ha_pouco`).
- [ ] Fontes conferidas e spec revisada por uma pessoa.

## Revisão
- [ ] Sem código ou pseudocódigo de terceiros
- [ ] Sem nomes internos não documentados
- [ ] Toda afirmação tem fonte ou experimento
