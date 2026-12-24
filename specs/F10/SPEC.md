# F10 · Tabelas de texto e regras Unicode

| Campo | Valor |
|---|---|
| Estado | rascunho, três etapas implementadas; código em `crates/formatos/src/nls.rs`, `nls/ordem.rs` e `nls/estado.rs`, `crates/dlls/kernel32/src/texto.rs`, `letras.rs` e `ordem.rs` |
| Analista | sessão assistida por IA, 23/12/2026 |
| Revisor | pendente |
| Exceção da seção 4 usada? | não |
| Depende de | — |

## Objetivo
Converter texto entre bytes e letras, classificar e trocar letras, normalizar, ordenar, comparar e procurar, com o mesmo resultado do Windows.

## Fora do escopo destas etapas
- Lista de idiomas, nomes de página traduzidos e formatos regionais: A06.

## Fontes
- "MultiByteToWideChar", "WideCharToMultiByte", "GetCPInfoExW", "GetStringTypeW", "LCMapStringEx" e "FoldStringW", Microsoft Learn; escritas de conhecimento prévio e conferidas nos experimentos.
- Padrão Unicode, capítulo 3 (sílabas coreanas) e anexo 15 (normalização): os algoritmos, de conhecimento prévio. Nenhum arquivo de dados do Unicode foi copiado.
- Experimentos no Windows 11 Pro 10.0.26300, em 23/12/2026: `ferramentas/nls.py`, que mede e gera as tabelas, e `testes/programas/texto.c`.
- Ordenação: "CompareStringEx", "FindNLSStringEx", "GetNLSVersionEx" e vizinhas, Microsoft Learn, e o esqueleto da chave em [MS-UCODEREF], Microsoft Open Specifications, versão de 23/04/2024. O Windows 11 difere dessa especificação, então valem os experimentos de 24/12/2026: `ferramentas/ordem.py`, que mede e gera a tabela, `testes/diferencial/ordem.py` e `testes/programas/ordem.c`.
- Páginas com estado: experimentos de 24/12/2026, com `ferramentas/estado.py`, que mede e gera a tabela, `testes/diferencial/paginas.py` e `testes/programas/paginas.c`. A ideia geral de ISO-2022, HZ, GB18030, UTF-7, ISCII e do alfabeto de SMS é de conhecimento prévio; nenhuma norma foi copiada.
- **Para a revisão humana:** as tabelas inteiras são respostas do Windows a funções públicas, gravadas letra por letra. Decidir se isso basta ou se alguma deve vir de outra fonte.

## Páginas de código
- **R1** 115 páginas são só tabelas: 1 byte por letra ou, a partir de um byte guia, 2. Os bytes guia são os de `GetCPInfo`, e `IsDBCSLeadByteEx` responde por eles; página desconhecida, e a 42: 87. `IsDBCSLeadByte` usa a página ANSI.
- **R2** Guia no fim do texto, ou seguida de zero, dá a letra padrão da página e consome 1 byte.
- **R3** `MB_ERR_INVALID_CHARS` recusa com 1113 a guia sem par, o byte sozinho que dá uma letra entre F700 e F8FF, e o que dá a letra padrão sem ser a volta dela. O que veio antes já está gravado.
- **R4** `MB_COMPOSITE` troca a letra pronta por letra e acentos, por uma tabela antiga de 346 letras, diferente da normalização; se a letra couber e os acentos não, eles se perdem sem erro. `MB_USEGLYPHCHARS` troca os bytes 01 a 1F e 7F por desenhos nas páginas de DOS; na 864, só o 7F.
- **R5** Na volta, vale a primeira sequência que dá a letra, menos exceções guardadas por página; algumas letras lidas não têm volta. Sem par exato, vale a mais parecida. Com `WC_NO_BEST_FIT_CHARS`, a parecida é gravada e a letra padrão vai por cima, então ela precisa caber e pode sobrar um byte dela. Sem nenhuma, a letra padrão. Uma letra acima de U+FFFF dá duas letras padrão.
- **R6** `WC_COMPOSITECHECK` junta a letra e o acento seguinte, um só, em 702 pares. O acento que sobra fica, some (`WC_DISCARDNS`, que ganha das outras) ou faz a letra anterior virar a padrão (`WC_DEFAULTCHAR`), menos se ela tem 2 bytes e já termina nos bytes da padrão. Acento aqui é quem tem C3_NONSPACING sem C3_ALPHA.
- **R7** Letra padrão de 2 bytes dada pelo programa: sem `WC_COMPOSITECHECK`, a posição de gravação só anda 1, mas a conta anda 2, e é a posição que decide se falta espaço. É um defeito do Windows, reproduzido. Se só couber 1 byte, vai a letra padrão da página, e a função falha com 122.
- **R8** Falta de espaço: 122, com as letras inteiras que couberam gravadas. Ela ganha do 1113 se o espaço acabar antes do trecho inválido. O aviso de uso só conta letras padrão gravadas.
- **R9** Opções aceitas (senão, 1004): na ida, 0 a 15 sem 1 e 2 juntas; na volta, 0x200 e 0x400, e 0x10, 0x20 e 0x40 só com 0x200. A UTF-8 aceita todas essas em qualquer combinação, mais 0x80. Página inexistente é 87 e vem antes. A UTF-8 grava o texto inteiro antes de recusar com 1113.
- **R9a** `GetCPInfoEx` não aceita opções (1004), mas nas UTF-7 e UTF-8 nem olha para elas.
- **R10** Página 42: bytes a partir de 0x20 somam 0xF000. Não aceita opções (1004) nem letra padrão ou aviso de uso (87). `GetCPInfo` não a conhece.

## Letras
- **R11** `GetStringTypeW` aceita os tipos 1, 2 e 4, uma unidade por vez; os outros dão 1004.
- **R12** `LCMapStringEx` sem ordenação aplica primeiro largura, kana e chinês, depois maiúscula ou minúscula, depois a inversão dos bytes.
- **R13** Na largura cheia, uma letra se junta à seguinte sempre que a NFKC das duas é uma letra só, e o resultado pode se juntar à próxima; 309B e 309C valem por 3099 e 309A. Na meia, uma letra pode virar duas.
- **R14** Maiúscula e minúscula juntas põem maiúscula no começo de cada palavra e baixam o resto, mas só se a palavra tiver alguma minúscula: "ABC" fica como está. Conta como minúscula a primeira letra que mudou e, depois dela, toda letra que não tem minúscula própria. Ǆ, Ǉ, Ǌ e Ǳ só passam à forma de começo de palavra nesse caso. Apóstrofo, algarismo e letra acima de U+FFFF continuam uma palavra, mas não a começam nem contam.
- **R15** `LCMAP_LINGUISTIC_CASING` usa outra tabela; em turco e azeri latino, I e i fazem par com ı e İ. Sem maiúscula nem minúscula dá 1004, mas, com outra troca junto, só depois de gravar; e pedir só o tamanho funciona.
- **R16** `NORM_IGNORENONSPACE` e `NORM_IGNORESYMBOLS` valem sozinhas, juntas ou com a inversão. Texto no mesmo lugar só vale para maiúsculas e minúsculas, com ou sem inversão; senão, 87. Sem espaço, 122, e só a largura e estas duas gravam o que coube, sem aplicar maiúsculas nem inverter.
- **R17** `FoldStringW` troca ligaduras, depois algarismos, depois normaliza: 0x20 é NFC, 0x40 é NFD, e 0x10 muda para as formas de compatibilidade (NFKC ou, com 0x40, NFKD). Metade solta de par e código que não é caractere dão 1113, só se houver normalização. Com 0x10, 0x80 e 0x2000 juntas, os algarismos ficam para o fim, e dá 122 sempre que normalizar aumentar o texto em mais de uma unidade, até para pedir o tamanho.
- **R18** A normalização segue os algoritmos do Unicode com dados medidos: 2.060 separações, 3.678 de compatibilidade, 845 sinais em 54 níveis e 940 junções. Os dados são de uma versão do Unicode anterior à 13.

## Ordenação
- **R19** São 72 ordens, para 928 nomes de idioma. O primeiro byte do identificador de versão diz qual é; o resto é igual em todas. Cada ordem dá pesos às 65.536 unidades e a 5.152 grupos de letras no total, como o "ch" do espanhol tradicional. Vale o grupo mais longo.
- **R20** A chave tem cinco partes, separadas por 01 e terminadas em 00: letras (2 bytes cada), acentos, caixa, kana e pontuação. Acentos somam no byte da letra anterior, módulo 256. Nas partes de acento e de caixa, os bytes 0, 1 e 2 do fim são cortados.
- **R21** Pontuação não conta como letra: cada sinal grava a posição (FFFF menos metade dos bytes de letras já gravados) e o peso. Com `SORT_STRINGSORT`, vale como letra.
- **R22** Ideogramas gravam FD FF e mais 2 bytes. Letras de uso privado e as de algumas ordens chinesas e japonesas têm 3 bytes de letra e nenhum de acento.
- **R23** O kana grava quatro sequências: tamanho, som, tipo e largura. Os sinais de repetição copiam a letra anterior, pulando acentos; ー vira a vogal dela.
- **R24** Sílaba coreana em três pedaços modernos vale pedaço por pedaço. Com um pedaço antigo, fica logo depois da sílaba moderna mais próxima.
- **R25** `SORT_DIGITSASNUMBERS` compara sequências de até 19 algarismos pelo valor.
- **R26** Cada opção de ignorar apaga bits do peso de caixa ou some com a parte. As opções "do idioma" valem só para algumas escritas, entre elas a latina, a grega e a cirílica.
- **R27** No francês, no occitano e no uolofe, os acentos contam do fim para o começo. No húngaro, uma letra dobrada antes de um grupo vale por mais um grupo: "ccs" é "cs" duas vezes.
- **R28** Sem espaço, a função falha com 122, mas grava parte a parte enquanto couber o mínimo do que ainda falta. `LCMAP_BYTEREV` só age quando tudo coube.
- **R29** A comparação não é a das duas chaves: anda pelos dois textos ao mesmo tempo. A primeira letra diferente decide; sem ela, a primeira diferença de acento, depois de caixa, de kana e de pontuação. Só acentos colados somam antes de comparar. Entre 々 e a letra que ele repete, o terceiro byte vale como acento. Com acentos ignorados, a repetição à esquerda é igual à letra, e a letra à esquerda é maior que a repetição.
- **R30** Na busca, o que não conta é pulado; se os dois lados estão em algo que não conta, andam juntos. O zero só é igual a ele mesmo. O achado não começa nem termina no meio de um grupo ou de uma letra que vale por várias, nem antes dos acentos dela, e não vê o que vem antes dele. Com acentos ignorados, 々 no texto serve para a letra procurada, mas não o contrário. Valor que não conta nada é achado no começo ou no fim, com tamanho 0.
- **R31** `CompareStringOrdinal` e `FindStringOrdinal` usam o número da unidade e, sem caixa, a maiúscula simples.
- **R32** Nomes de idioma: 2 ou 3 letras, escrita de 4 letras e lugar de 2 letras ou 3 algarismos; depois do lugar, pedaços de 1 a 8 letras ou algarismos; sem lugar, um pedaço de uma letra só, se algo vier depois. Uma letra só no começo, como "x-", libera o resto, que precisa existir. O sublinhado segue o R2 da [A06](../A06/SPEC.md). Nome bem formado e desconhecido usa a ordem do idioma pai, com código 1000; o nome de uma ordem alternativa, como "de-DE_phoneb", só vale inteiro; malformado dá 87. Número de idioma precisa existir.
- **R33** A versão é 60502, com tamanho 12 ou 32. Os erros vêm nesta ordem: idioma ou ponteiro (87), tamanho (122), função diferente de 1 (1004). O identificador vai de 1 a 75. `IsValidNLSVersion` troca as versões antigas pela conhecida mais próxima: 100, 60102, 6020F, 60305, 60403 e 60502.
- **R34** `IsNLSDefinedString` recusa letras sem peso, menos 52 conhecidas, metades soltas de par e uso privado. Acima de U+FFFF, aceita até U+3FFFF e de U+E0100 a U+E01EF.
- **R35** `NORM_LINGUISTIC_CASING` (0x8000000) em turco e azeri latino: I pesa como ı maiúsculo e İ como i maiúsculo, também dentro de Ĳ e ㍺.
- **R36** Em seis ordens chinesas, os ideogramas acima de U+FFFF, no plano U+20000, têm peso próprio de 3 bytes. Nas outras, valem pelas duas metades.
- **R37** `LCMAP_SORTHANDLE` pede texto nulo, tamanho 0 e espaço de 8 bytes (senão, 87), devolve um número e grava o mesmo número em 64 bits. No Windows ele muda até entre duas chamadas iguais.

## Páginas com estado
- **R38** São 24: seis ISO-2022, HZ (52936), GB18030 (54936), cinco de SMS (55000 a 55004), dez indianas ISCII (57002 a 57011) e UTF-7 (65000). Nenhuma aceita opções (1004), menos recusar o inválido na GB18030 e nas de SMS. Letra padrão ou aviso de uso dão 87, antes das opções.
- **R39** As seis ISO-2022 são lidas do mesmo jeito, com todos os escapes: `(B` e `(J` letras comuns, `(I` kana, `$@`, `$B`, `$(@`, `$(B` e `$(D` pela 20932, `$)A` pela 20936, `$)C` pela 51949, `$)G` e `$*H` pela 20000. `$(D` e `$*H` deixam o segundo byte sem o bit alto. Escape desconhecido é texto e volta ao começo. 0F volta às letras comuns; 0E leva ao último modo anunciado, que depois de `(J` é o kana.
- **R40** No modo de dois bytes, o trecho inteiro vira pares com o bit alto e é lido de uma vez pela página comum. Byte que sobra no fim é lido pela 1252. Segundo byte zero encerra o texto. No modo de letras comuns, tudo é lido pela 1252.
- **R41** Na escrita, as japonesas voltam com `(B` antes de cada letra comum e no fim; o kana de meia largura vira o de largura inteira na 50220, usa `(I` na 50221 e `(J` com 0E na 50222, anunciado uma vez só. As outras três anunciam a página uma vez, abrem com 0E e fecham com 0F, menos no fim do texto. Só par exato vale; o resto é "?".
- **R42** HZ: `~{` abre, `~}` fecha, `~~` é `~`, e `~` com fim de linha some. A leitura reescreve tudo na 20936 e converte de uma vez, então um byte que sobra se junta ao seguinte. A escrita faz o contrário: passa pela 20936 e troca os bytes altos dois a dois, seja qual for a origem; um que sobre no fim some.
- **R43** GB18030: 23.940 sequências de 2 bytes por tabela; as de 4 bytes são as outras 39.420 letras em ordem crescente, e de 90308130 a E3329A35 as acima de U+FFFF. Sequência de 4 bytes bem escrita e sem letra vira "?" sem contar como erro. Byte solto vira "?" e consome 1.
- **R44** SMS: 1B leva a uma segunda tabela, uma por página; 1B no fim some. O que não existe vira espaço, ou 1113 com a recusa.
- **R45** ISCII: EF e um byte de 40 a 4B troca de escrita (40 e 41 voltam à da página); E9 depois de algumas letras dá outra letra; E8 E8 e E8 E9 dão a virama seguida de 200C e 200D, que na escrita só valem depois dela. Na escrita, a troca só aparece quando a letra é de outra escrita.
- **R46** UTF-7: escrevem-se direto letras, algarismos, zero, tabulação, fins de linha, espaço e `'(),-./:?`; "+" é "+-"; o resto vai em base 64, sempre fechado por "-". Na leitura, o que sobra de bits se perde, menos se o trecho foi interrompido por um byte alto: aí vale para o trecho seguinte.
- **R47** Falta de espaço dá 122 e deixa gravado o que coube: letra por letra na HZ, na GB18030 e na UTF-7; trecho por trecho na leitura ISO-2022, que grava um zero se nada saiu; cada escape e cada letra na escrita ISO-2022; nada nas de SMS e nas indianas. Cada byte em base 64 exige que ainda haja espaço, mesmo sem dar letra.

## Escolhas nossas
- A página padrão do sistema é a 65001. A 2, do Macintosh, é a 10000.
- `GetCPInfoExW` dá o número da página como nome.

## Diferenças conhecidas
- **D2** O Windows dá o nome da página por extenso e traduzido. Nós damos só o número. Para 1147 e 20949 os dois preenchem o resto e devolvem falha.
- **D3** O resumo (`LCMAP_HASH`) é outro número, porque o cálculo do Windows não é documentado. Textos iguais dão resumos iguais, como lá.
- **D4** Chave de tamanho ímpar com `LCMAP_BYTEREV` e espaço exato: o Windows lê e grava 1 byte além do espaço. Nós não.
- **D5** O conteúdo da memória depois do que a função diz ter gravado é igual, menos em `FoldStringW`, onde o Windows deixa restos do trabalho dele depois do texto ou quando falha. O teste só compara o texto.
- **D6** Com `WC_COMPOSITECHECK | WC_DEFAULTCHAR` e letra padrão de 2 bytes, o Windows troca a última letra sem conferir o espaço e grava 1 byte além dele. Nós devolvemos 122. O teste não aperta o espaço nesse caso.
- **D7** Restam diferenças em sequências que nenhum idioma escreve: sílaba coreana desmontada fora de ordem, sinal de repetição seguido de acento solto ou alinhado com ele, zero junto de letras sem peso na busca e acentos repetidos depois de um grupo de letras. No último sorteio, de propósito cheio desses casos, foram 42 em 216.000 respostas das 72 ordens: 37 buscas, 5 comparações e nenhuma chave.
- **D8** Nas páginas indianas, quando o texto acaba na virama, o Windows lê a letra que está na memória depois do fim e, se for 200C ou 200D, grava também o sinal dela. Nós não. O teste põe um zero depois do texto.

## Critérios de aceite
- [x] As 115 páginas iguais: todos os bytes sozinhos, com as opções de 0 a 17, todas as sequências de 2 bytes e todas as 65.536 unidades na volta, com seis opções.
- [x] Tipos, trocas e dobras iguais nas 65.536 unidades e em todas as letras de U+10000 a U+1FFFF.
- [x] Todas as combinações das 12 opções de `LCMapStringEx` sem ordenação e das opções de `FoldStringW` até 0x3FFF.
- [x] Todas as unidades seguidas de 22 sinais, na largura cheia e na volta, e todas as palavras de 3 e 4 letras com 17 letras escolhidas.
- [x] 320.000 textos sorteados, com letras que se combinam, com e sem espaço suficiente.
- [x] Chave das 65.536 unidades, sozinhas, em cada uma das 72 ordens, na medição que gerou a tabela.
- [x] Funções de comparação, busca e versão iguais em parâmetros errados, em todas as opções e em 125 palavras reais, umas contra as outras, em 50 idiomas e 12 combinações de opções.
- [ ] Zero diferenças nos sorteios das 72 ordens (D7).
- [x] Páginas com estado: as 65.536 unidades, os 65.536 pares de bytes e textos sorteados, com e sem espaço, nas 24 páginas: 3,7 milhões de respostas, nenhuma diferente.
- [ ] Fontes conferidas e spec revisada por uma pessoa.
