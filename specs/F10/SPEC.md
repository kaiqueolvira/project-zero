# F10 · Tabelas de texto e regras Unicode

| Campo | Valor |
|---|---|
| Estado | rascunho, primeira etapa implementada; código em `crates/formatos/src/nls.rs`, `crates/dlls/kernel32/src/texto.rs` e `letras.rs` |
| Analista | sessão assistida por IA, 23/12/2026 |
| Revisor | pendente |
| Exceção da seção 4 usada? | não |
| Depende de | — |

## Objetivo
Converter texto entre bytes e letras, classificar e trocar letras e normalizar, com o mesmo resultado do Windows.

## Fora do escopo desta etapa
- Ordenação: `CompareString`, chave de ordenação e resumo (`LCMAP_SORTKEY`, `LCMAP_HASH`, `LCMAP_SORTHANDLE`). É a segunda etapa.
- Páginas com estado ou regra própria: 50220 a 50229, 52936, 54936, 55000 a 55004, 57002 a 57011 e 65000.
- Lista de idiomas, nomes de página traduzidos e formatos regionais: A06.

## Fontes
- "MultiByteToWideChar", "WideCharToMultiByte", "GetCPInfoExW", "GetStringTypeW", "LCMapStringEx" e "FoldStringW", Microsoft Learn; escritas de conhecimento prévio e conferidas nos experimentos.
- Padrão Unicode, capítulo 3 (sílabas coreanas) e anexo 15 (normalização): os algoritmos, de conhecimento prévio. Nenhum arquivo de dados do Unicode foi copiado.
- Experimentos no Windows 11 Pro 10.0.26300, em 23/12/2026: `ferramentas/nls.py`, que mede e gera as tabelas, e `testes/programas/texto.c`.
- **Para a revisão humana:** as tabelas inteiras são respostas do Windows a funções públicas, gravadas letra por letra. Decidir se isso basta ou se alguma deve vir de outra fonte.

## Páginas de código
- **R1** 115 páginas são só tabelas: 1 byte por letra ou, a partir de um byte guia, 2. Os bytes guia são os de `GetCPInfo`.
- **R2** Guia no fim do texto, ou seguida de zero, dá a letra padrão da página e consome 1 byte.
- **R3** `MB_ERR_INVALID_CHARS` recusa com 1113 a guia sem par, o byte sozinho que dá uma letra entre F700 e F8FF, e o que dá a letra padrão sem ser a volta dela. O que veio antes já está gravado.
- **R4** `MB_COMPOSITE` troca a letra pronta por letra e acentos, por uma tabela antiga de 346 letras, diferente da normalização; se a letra couber e os acentos não, eles se perdem sem erro. `MB_USEGLYPHCHARS` troca os bytes 01 a 1F e 7F por desenhos nas páginas de DOS; na 864, só o 7F.
- **R5** Na volta, vale a primeira sequência que dá a letra, menos exceções guardadas por página; algumas letras lidas não têm volta. Sem par exato, vale a mais parecida. Com `WC_NO_BEST_FIT_CHARS`, a parecida é gravada e a letra padrão vai por cima, então ela precisa caber e pode sobrar um byte dela. Sem nenhuma, a letra padrão. Uma letra acima de U+FFFF dá duas letras padrão.
- **R6** `WC_COMPOSITECHECK` junta a letra e o acento seguinte, um só, em 702 pares. O acento que sobra fica, some (`WC_DISCARDNS`, que ganha das outras) ou faz a letra anterior virar a padrão (`WC_DEFAULTCHAR`), menos se ela tem 2 bytes e já termina nos bytes da padrão. Acento aqui é quem tem C3_NONSPACING sem C3_ALPHA.
- **R7** Letra padrão de 2 bytes dada pelo programa: sem `WC_COMPOSITECHECK`, a posição de gravação só anda 1, mas a conta anda 2, e é a posição que decide se falta espaço. É um defeito do Windows, reproduzido. Se só couber 1 byte, vai a letra padrão da página, e a função falha com 122.
- **R8** Falta de espaço: 122, com as letras inteiras que couberam gravadas. Ela ganha do 1113 se o espaço acabar antes do trecho inválido. O aviso de uso só conta letras padrão gravadas.
- **R9** Opções aceitas (senão, 1004): na ida, 0 a 15 sem 1 e 2 juntas; na volta, 0x200 e 0x400, e 0x10, 0x20 e 0x40 só com 0x200. A UTF-8 aceita todas essas em qualquer combinação, mais 0x80. Página inexistente é 87 e vem antes. A UTF-8 grava o texto inteiro antes de recusar com 1113.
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

## Escolhas nossas
- A página padrão do sistema é a 65001. A 2, do Macintosh, é a 10000.
- `GetCPInfoExW` dá o número da página como nome.

## Diferenças conhecidas
- **D1** As páginas fora do escopo são recusadas como se não existissem. O Windows as aceita.
- **D2** O Windows dá o nome da página por extenso e traduzido. Nós damos só o número. Para 1147 e 20949 os dois preenchem o resto e devolvem falha.
- **D3** Nome de idioma é aceito pelo formato, e número de idioma, sempre. O Windows recusa os desconhecidos com 87. Fica para a A06.
- **D4** Resumo e alça de ordenação dão 87, e a chave de ordenação, 1004, até a segunda etapa.
- **D5** O conteúdo da memória depois do que a função diz ter gravado é igual, menos em `FoldStringW`, onde o Windows deixa restos do trabalho dele depois do texto ou quando falha. O teste só compara o texto.
- **D6** Com `WC_COMPOSITECHECK | WC_DEFAULTCHAR` e letra padrão de 2 bytes, o Windows troca a última letra sem conferir o espaço e grava 1 byte além dele. Nós devolvemos 122. O teste não aperta o espaço nesse caso.

## Critérios de aceite
- [x] As 115 páginas iguais: todos os bytes sozinhos, com as opções de 0 a 17, todas as sequências de 2 bytes e todas as 65.536 unidades na volta, com seis opções.
- [x] Tipos, trocas e dobras iguais nas 65.536 unidades e em todas as letras de U+10000 a U+1FFFF.
- [x] Todas as combinações das 12 opções de `LCMapStringEx` sem ordenação e das opções de `FoldStringW` até 0x3FFF.
- [x] Todas as unidades seguidas de 22 sinais, na largura cheia e na volta, e todas as palavras de 3 e 4 letras com 17 letras escolhidas.
- [x] 320.000 textos sorteados, com letras que se combinam, com e sem espaço suficiente.
- [ ] Ordenação e comparação de textos.
- [ ] Páginas com estado.
- [ ] Fontes conferidas e spec revisada por uma pessoa.
