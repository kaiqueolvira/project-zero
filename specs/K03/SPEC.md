# K03 · Memória virtual

| Campo | Valor |
|---|---|
| Estado | rascunho; código em `kernel/comum/src/{regioes,paginas,quadros}.rs` e `kernel/nucleo/src/{memoria,espaco,troca}.rs` |
| Analista | sessão assistida por IA, 22/12/2026 |
| Revisor | pendente |
| Exceção da seção 4 usada? | não |
| Depende de | B01, K01 |

## Objetivo
O kernel controla a memória física e dá a cada programa uma memória só dele, com as regras de `VirtualAlloc` e das seções do Windows.

## Fora do escopo
Páginas grandes. No Windows, usar páginas grandes exige um privilégio que só o administrador dá: sem ele só dá para medir as recusas.

## Fontes
Microsoft Learn: `VirtualAlloc`, `VirtualFree`, `VirtualProtect`, `VirtualQuery`, "Memory Protection Constants", "Creating Guard Pages", "File Mapping", "Thread Stack Size", `SetThreadStackGuarantee`, `GetWriteWatch`, `ResetWriteWatch`, `CreateFileMapping` e "PE Format". Intel SDM, volume 3, capítulo de paginação. "Medido" quer dizer observado no Windows 11 (compilação 26300) por `kernel/diferencial`, que só usa funções públicas e só olha o que elas devolvem. **Falta conferir as fontes na revisão.**

## Comportamento
- **R1** Só é usada a memória que o boot marcou como livre. Um quadro nunca é entregue duas vezes; devolver em dobro é erro.
- **R2** Página do kernel nunca é gravável e executável ao mesmo tempo, e nada da metade baixa pertence a ele.
- **R3** Reservar, efetivar, desfazer, soltar, proteger e consultar dão os mesmos resultados e os mesmos erros do Windows (medido), com reserva de 64 KiB em 64 KiB.
- **R4** Página efetivada só ocupa memória quando é usada, e começa zerada. A soma do que foi efetivado não passa da memória mais o disco de troca; pedir mais é erro na hora.
- **R5** Tocar em página de guarda gera um aviso e tira a guarda. O kernel nunca a gasta sozinho ao examinar uma falha.
- **R6** Seção é memória que vários processos veem. As visões têm as proteções medidas no Windows, inclusive a cópia ao gravar, página a página. O handle limita o acesso da visão. A visão continua depois de fechado o handle, mas o nome some.
- **R7** A pilha tem 1 MiB, ou o tamanho pedido arredondado a 64 KiB. Começa com 2 páginas usáveis e 3 de guarda abaixo, e cresce sozinha. Sem espaço, a falha é 0xC00000FD (medido).
- **R8** Quando falta memória, páginas pouco usadas vão para o disco de troca e voltam no próximo uso. Só é usado um disco que comece com `BASCULANTE TROCA`; os outros não são tocados. Sem disco, nada sai da memória.
- **R9** Se o disco falhar ao devolver uma página, só o programa que a usou é encerrado.

- **R10** Uma thread pode aumentar o espaço que terá para tratar o estouro da própria pilha. O pedido é arredondado a páginas, com mínimo de 8 KiB; as páginas de guarda passam a ser as do pedido mais uma. O valor nunca diminui, zero só consulta, e a resposta é o valor anterior. É recusado o pedido que faria a guarda chegar à página em uso (medido).
- **R11** Uma reserva pode ser criada com vigia de gravação. O programa pergunta quais páginas de um trecho foram gravadas, em ordem de endereço e até encher a lista, e pode mandar esquecê-las. Em página com a proteção comum de leitura e gravação, o primeiro uso conta mesmo que seja leitura. Desfazer ou descartar a página apaga a marca, menos se a proteção mudou depois dela (medido). Descartar só tem esse efeito se houver outra página em uso no mesmo bloco de 2 MiB (medido).
- **R12** Uma seção pode ter o conteúdo de um arquivo aberto. O handle precisa poder ler; também gravar, se a proteção for de leitura e gravação; e também executar, se ela deixar executar. Tamanho zero é o arquivo inteiro. Um tamanho maior aumenta o arquivo, se a seção é gravável. São recusados: arquivo vazio com tamanho zero (1006) e tamanho maior em seção que não grava (8) (medido).
- **R13** Todas as visões de um arquivo, de qualquer seção ou processo, e as leituras e gravações comuns mostram sempre o mesmo conteúdo. A cópia ao gravar fica só na visão. O que foi escrito depois do fim aparece se o arquivo crescer (medido).
- **R14** Enquanto há seção ou visão, o arquivo pode crescer, mudar de nome e ser excluído, mas não encolher nem ser esvaziado (1224) (medido).
- **R15** O que as visões mudaram vai ao arquivo quando o programa pede, quando o arquivo é lido ou levado ao disco, quando o último uso acaba e ao desligar. Pedir fora de uma visão dá 487 (medido).
- **R16** Uma seção sem arquivo pode só reservar: as páginas nascem reservadas e não prometem memória. Efetivar uma página em qualquer visão efetiva em todas, de qualquer processo; nas outras, ela fica com a proteção da visão. Depois de efetivada, ela não se desfaz. Reservar e efetivar ao mesmo tempo dá 87. Em seção de arquivo, só reservar não tem efeito. A seção pode ainda ser sem cache ou de gravação combinada; esta não pode executar (medido).
- **R17** Uma seção pode ser de programa: o arquivo PE aparece na memória com cada parte no seu lugar e com a sua proteção. Gravar faz uma cópia só da visão, menos nas partes compartilhadas. Valem PE32+ (x64 e ARM64) e PE32 (x86 e ARM); o que não se pode mapear dá 193. Só o fim da última parte é conferido com o tamanho do arquivo. Uma seção maior que a imagem dá 14, ou 8 se o programa já está na memória. Programa que exige assinatura conferida dá 577, menos como só dados (medido).
- **R18** Com base dinâmica, o conteúdo é acertado uma vez para um lugar sorteado, igual em todos os processos, e a primeira visão de cada processo fica nele. As outras ficam em qualquer lugar, com o mesmo conteúdo. Um erro na lista de relocações prende o programa na base pedida; uma lista fora das partes dele dá 998 (medido).
- **R19** Dentro de uma visão de programa, qualquer proteção comum é aceita, e pedir gravação sempre dá uma cópia. Efetivar dá 5; descartar, 1224; sem cache, 87. A seção de programa só de dados é toda de leitura e não deixa executar (medido).
- **R20** Enquanto o programa está na memória, abrir o arquivo para gravar, para esvaziar ou sem compartilhar leitura dá 32; excluir ou pôr outro no lugar dá 5. Mudar o nome pode. Quem já o tinha aberto ainda grava, mas o programa na memória não muda (medido).
- **R21** Conferência dos cabeçalhos (medido). A tabela de seções precisa caber no tamanho declarado da imagem. O alinhamento no arquivo é potência de 2, de 512 até o da memória. Com alinhamento de memória de uma página ou mais, as seções vêm em ordem e sem espaço entre elas; os dados começam no múltiplo de 512 anterior e terminam no múltiplo do alinhamento do arquivo, sem passar das páginas que o tamanho deles ocupa. Com menos de uma página, os dois alinhamentos também podem ser iguais e menores que 512, o arquivo aparece como está até o tamanho declarado (em múltiplos de 512), e de cada seção só se confere que a posição no arquivo é igual ao endereço e que o tamanho na memória não passa do tamanho no arquivo. ARM exige base dinâmica, dados que não executam e alinhamento de página. ARM e contêiner de aplicativo precisam poder mudar de lugar: uma lista de relocações malfeita dá 193 neles e só prende os outros. Seção sem dados aparece no cabeçalho com posição zero. Do último setor do cabeçalho, ou do arquivo que aparece como está, só se vê o resto se alguém o tem aberto para gravar.
- **R22** Páginas do programa sem nada do arquivo nascem ausentes, se ninguém o tem aberto para gravar. Quem lê uma ausente com proteção de cópia já ganha a sua; quem encontra uma presente continua a dividi-la. Ela fica presente quando alguém a lê sem cópia ou quando guarda a lista de relocações, e volta a ausente quando fechar a página ou pôr guarda tira o último uso. Relocações nelas só são aplicadas se havia quem gravasse, e nunca em parte compartilhada que se grava (medido).

As páginas de um arquivo vêm do disco quando são tocadas, pelo programa ou por uma chamada ao kernel (K07, R14). Só as que as visões mudaram, e o arquivo ainda não tem, contam como memória prometida; as outras saem da memória sem ir ao disco de troca. Quantas páginas vizinhas vêm juntas é escolha nossa, não medida.

Outra diferença conhecida: o programa também é lido inteiro ao criar a seção.

Diferença que não será copiada: no Windows, uma página de programa sem acesso, com a proteção original, pode ser lida se outra visão a estiver usando. Aqui ela nunca pode ser lida.

Outra que não será copiada, só em arquivo cortado no meio de uma parte: sem ninguém gravando, as páginas depois do fim do arquivo não recebem relocações, mas no Windows recebem quando uma relocação da página anterior passa para elas.

Ainda falta: páginas grandes, que no Windows exigem um privilégio de administrador e não foram medidas.

## Critérios de aceite
- [x] Regras testadas no computador comum e comparadas com o Windows (`diferencial`, modo `memoria`).
- [x] As mesmas operações, gravadas no Windows, dão as mesmas respostas dentro do kernel, com páginas de verdade (caso `rastro`).
- [x] Crescimento e garantia da pilha comparados com uma thread do Windows, página a página (`diferencial`, modo `pilha`; ele para quando a guarda encosta na thread, porque aí a consulta já muda a pilha), e o tratador de estouro usando a garantia dentro do kernel (caso `programas`).
- [x] Vigia de gravação comparada com o Windows no mesmo modo `memoria` e repetida no kernel no caso `rastro`.
- [x] Seções ligadas a arquivo com as respostas medidas no Windows, em FAT32 e exFAT (caso `mapas`).
- [ ] Arquivo maior que a memória, página que o disco não entrega e chamadas do kernel com páginas ausentes (caso `demanda`).
- [ ] Seção que só reserva: comparada com o Windows (`memoria`, `rastro`) e entre dois processos (caso `geral`).
- [ ] Seção de programa: arquivos PE sorteados, certos e estragados, comparados com o Windows na abertura, nas proteções e no conteúdo inteiro (`memoria`), repetidos no kernel (caso `rastro`), e mais lugar sorteado, partes compartilhadas entre processos e trancas do arquivo em FAT32 e exFAT (caso `imagem`).
- [x] Processo inválido morre sem derrubar o sistema (caso `programas`).
- [x] Dois processos usam mais memória do que a máquina tem, e tudo volta igual do disco (caso `troca`).
- [x] Criar, destruir e esgotar não perde memória (caso `programas`).
- [x] Página que o disco não devolve encerra só o programa que a usou (caso `troca_ruim`).
- [ ] Fontes conferidas e spec revisada por uma pessoa.

## Revisão
- [ ] Sem código ou pseudocódigo de terceiros
- [ ] Sem nomes internos não documentados
- [ ] Toda afirmação tem fonte ou experimento
