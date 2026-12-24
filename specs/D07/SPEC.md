# D07 · Escrita segura em NTFS

| Campo | Valor |
|---|---|
| Estado | rascunho; lógica em `kernel/comum/src/ntfs/gravar.rs` e `diario.rs`, **ainda não ligada ao kernel** |
| Analista | sessão assistida por IA, 24/12/2026 |
| Revisor | pendente |
| Exceção da seção 4 usada? | não |
| Depende de | D06 |

## Objetivo
Criar, gravar, cortar e apagar arquivos em um volume NTFS sem que uma falta de energia o estrague.

## Fora do escopo
- Aplicar o diário do Windows. Volume com ele em uso não aceita gravação (R2).
- Mudar arquivo comprimido, com buracos, cifrado, redirecionado ou com a descrição dividida em vários registros. Os divididos só aceitam gravação por cima do que já existe.
- Trocar nome, criar outros nomes para o mesmo arquivo, nomes curtos, conteúdos alternativos.
- Diário de mudanças, cotas e permissões próprias: o que nasce copia a permissão da pasta.
- Setores que não sejam de 512 bytes, e blocos de nomes menores que 4 KiB.

## Fontes
Páginas da Microsoft, acessadas em 24/12/2026:

| Página | O que ela dá |
|---|---|
| [`MULTI_SECTOR_HEADER`](https://learn.microsoft.com/en-us/windows/win32/devnotes/multi-sector-header) | Proteção do fim de cada setor |
| [`FILE_RECORD_SEGMENT_HEADER`](https://learn.microsoft.com/en-us/windows/win32/devnotes/file-record-segment-header) | Registro, sinais de uso e de pasta, vez do registro |
| [`ATTRIBUTE_RECORD_HEADER`](https://learn.microsoft.com/en-us/windows/win32/devnotes/attribute-record-header) | Atributos, tamanhos e como os trechos são escritos |
| [`FILE_NAME`](https://learn.microsoft.com/en-us/windows/win32/devnotes/file-name) e [`STANDARD_INFORMATION`](https://learn.microsoft.com/en-us/windows/win32/devnotes/standard-information) | Só parte dos campos; o resto aparece como reservado |
| [Master File Table](https://learn.microsoft.com/en-us/windows/win32/devnotes/master-file-table) | Papel da tabela de registros |
| [FAT, HPFS e NTFS](https://learn.microsoft.com/en-us/troubleshoot/windows-client/backup-and-storage/fat-hpfs-and-ntfs-file-systems) | O NTFS anota transações e desfaz as incompletas |
| [`fsutil dirty`](https://learn.microsoft.com/en-us/windows-server/administration/windows-commands/fsutil-dirty) | O sinal de volume sujo faz o Windows conferir o volume ao iniciar |

### O que essas páginas não cobrem
- **O formato do diário** (`$LogFile`): nenhuma página encontrada o descreve. É a razão de R2 e R3.
- Onde fica o sinal de volume sujo, o formato dos blocos de nomes e as regras para dividi-los, as datas e tamanhos dentro de `FILE_NAME`, a cópia da tabela e o sentido dos bits dos mapas. Foram **escritos de conhecimento prévio; falta apontar a fonte de cada um na revisão**.
- O que o Windows faz ao achar um diário em branco com o volume marcado como sujo. Só um teste com ele responde.

## Comportamento
- **R1** Abrir para gravar marca o volume como sujo; fechar tira a marca e deixa o diário em branco, como estava.
- **R2** Só aceita volume NTFS 3.0 ou 3.1, sem a marca de sujo e com o diário inteiro em branco. Nos outros casos, erro 19 e nenhum byte gravado. Um volume que o Windows já usou normalmente cai aqui.
- **R3** Cada operação vale por inteiro ou não vale, em qualquer corte. Para isso, os setores que mudam na descrição do volume são copiados antes para um diário **nosso**, na segunda metade do arquivo de diário.
- **R4** A ordem, com uma barreira entre os passos, é: conteúdo novo em grupos livres e cópia dos setores; aviso de que a cópia vale; setores no lugar; os da cópia da tabela de registros; aviso de fim. A cópia fica para o fim porque o primeiro registro é preciso para chegar ao diário: um dos dois está sempre inteiro.
- **R5** Ao abrir depois de uma queda, a cópia completa é aplicada e a incompleta é ignorada. Se um dos setores não é nem o de antes nem o de depois, ou se a marca de sujo sumiu, outro sistema mexeu no volume: erro 19, sem gravar nada.
- **R6** Gravar por cima de dados existentes é feito no lugar. Um corte pode deixar parte velha e parte nova dentro desse pedaço, nunca fora dele.
- **R7** O que se pula ao gravar depois do fim vale zero, e o resto do último grupo é zerado.
- **R8** Grupos e registros soltos só servem de novo na operação seguinte.
- **R9** O que não sabemos mudar é recusado com erro 1920, sem mudar o arquivo.
- **R10** Sem espaço, erro 112, e o volume continua inteiro. O mesmo erro sai se a mudança não couber no diário.

## Limites conhecidos
- Entre a queda e a próxima abertura para gravar, um registro pode estar pela metade. **Quem só lê (D06) não aplica a cópia** e pode achar erro nele.
- As datas e o tamanho repetidos no nome de uma pasta, dentro da pasta de cima, não são atualizados.
- Um arquivo dividido demais para um registro só recusa crescer.

## Dúvidas abertas
- Se o Windows aceita sem reparo um volume gravado e fechado por nós: `chkdsk` (exige administrador).
- O que o `chkdsk` faz com um volume cortado no meio, ainda com o nosso diário.
- Que tipo de nome o Windows espera em nomes sem par curto. Usamos o que não promete regra nenhuma.

## Critérios de aceite
- [x] Sorteio de criar, gravar, cortar e apagar igual a um modelo na memória, com conferência dos mapas, nomes e cópia da tabela, em grupos de 512, 4096 e 8192 bytes (`ntfs/testes.rs`, em volume montado pelo próprio teste).
- [x] Pasta com 500 nomes: cria, acha, apaga em ordem sorteada e devolve os blocos.
- [x] Volume cheio continua inteiro; diário alheio e volume mexido depois da queda são recusados sem gravar.
- [x] Corte depois dos setores gravados, com perda sorteada do que ainda não estava garantido: volta ao antes ou ao depois. São 8 mudanças sorteadas em cada um dos três tamanhos de grupo, com abertura e fechamento; dos setores que só deixam o diário em branco, uma amostra. O teste achou um defeito, corrigido em R4: as duas vias do primeiro registro podiam ficar pela metade.
- [ ] O `ntfs-3g` lê o volume mudado, com os mesmos arquivos e espaço livre, e continua a gravar nele (`testes/ntfs_gravar.sh`). **Nunca rodou**, nem foi compilado o `ntfs_gravar` que ele usa: o WSL não iniciou na primeira tentativa, e a fila não abriu a tempo da segunda.
- [ ] `chkdsk` limpo depois de cortes simulados. **Nunca testado**; exige administrador.
- [ ] O kernel grava em NTFS. **Não ligado.**
- [ ] Fontes conferidas e spec revisada por uma pessoa.

## Revisão
- [ ] Sem código ou pseudocódigo de terceiros
- [ ] Sem nomes internos não documentados
- [ ] Toda afirmação tem fonte ou experimento
