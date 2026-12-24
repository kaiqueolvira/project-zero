# A06 · Texto, locale e conversões

| Campo | Valor |
|---|---|
| Estado | rascunho, três etapas implementadas; código em `crates/formatos/src/nls/` (`idiomas.rs`, `calendarios.rs`, `moldes.rs`, `linguas.rs`, `lugares.rs`) e `crates/dlls/kernel32/src/` (`idiomas.rs`, `moldes.rs`, `linguas.rs`, `lugares.rs`) |
| Analista | sessão assistida por IA, 24/12/2026 |
| Revisor | pendente |
| Exceção da seção 4 usada? | não |
| Depende de | F10, N01 |

## Objetivo
Dizer que idiomas existem, como cada um escreve datas, números, dias e meses, e escrever datas, horas, durações, números e moedas, com as mesmas respostas do Windows. Também diz que lugares existem e em que ordem de línguas um programa procura textos. Um idioma aqui é a língua com a escrita e o lugar, como `pt-BR`.

## Fora do escopo destas etapas
- `SetUserGeoID` e `SetUserGeoName`, que gravam a escolha da pessoa, e `GetFileMUIInfo` e `GetFileMUIPath`, dos arquivos de tradução.
- Nomes de página de código traduzidos.
- `SetLocaleInfo`, `SetCalendarInfo` e as preferências que a pessoa muda no painel.
- Conversão e comparação de texto: [F10](../F10/SPEC.md).

## Fontes
- "GetLocaleInfoEx", "Locale Information Constants", "Locale Names", "ResolveLocaleName", "EnumSystemLocalesEx", "LCIDToLocaleName", "SetThreadUILanguage", "GetDateFormatEx", "GetTimeFormatEx", "GetDurationFormatEx", "GetNumberFormatEx", "GetCurrencyFormatEx", "GetCalendarInfoEx", "EnumCalendarInfoExEx", "GetGeoInfoW", "GetGeoInfoEx", "EnumSystemGeoID", "EnumSystemGeoNames", "SYSGEOTYPE", "SetThreadPreferredUILanguages", "GetThreadPreferredUILanguages", "GetUILanguageInfo", "EnumUILanguagesW", "User Interface Language Management", "VerLanguageNameW", "Calendar Type Information", "Day, Month, Year, and Era Format Pictures" e vizinhas, Microsoft Learn; escritas de conhecimento prévio e conferidas nos experimentos. Códigos de idioma: [MS-LCID], Microsoft Open Specifications.
- Experimentos no Windows 11 Pro 10.0.26300 em português, em 24/12/2026: `ferramentas/idiomas.py`, que mede e gera a tabela, e `testes/programas/idiomas.c`; e, para os formatos, `ferramentas/calendarios.py` e `testes/programas/moldes.c`; para lugares e línguas da tela, `ferramentas/lugares.py` e `testes/programas/lugares.c`.
- **Para a revisão humana:** a tabela inteira são respostas do Windows a funções públicas: 934 idiomas com 150 tipos de dado, em português e inglês onde o texto é traduzido. O mesmo vale para `lugares.bin`, com 300 lugares e 923 nomes de língua, e para `calendarios.bin`, com os textos de 1.439 calendários e as contas do persa e do Umm al-Qura. Parte desses textos parece vir do CLDR, do Unicode, que tem licença e aviso próprios. Decidir se a tabela medida basta, se deve sair do CLDR ou se precisa do aviso.

## Nomes
- **R1** Um nome é língua (2 ou 3 letras), escrita (4 letras, opcional), lugar (2 letras ou 3 algarismos, opcional) e outros pedaços de 1 a 8 letras ou algarismos. Sem lugar, só pode vir depois um pedaço de uma letra seguido de outro. No total, até 84 letras.
- **R2** Os nomes da tabela aceitam `_` no lugar de qualquer `-`; os outros, só do lugar em diante. Maiúsculas não importam.
- **R3** Um nome que começa por uma letra só (`x-abc`, `a-bc`) é particular: vale, mas não diz língua, escrita nem lugar.
- **R4** São 928 idiomas na lista, 6 fora dela que têm código, e 127 apelidos, como `prs` para `fa` e `zh-Hant-TW` para `zh-TW`.
- **R5** Um nome bem escrito que a tabela não tem também vale. O programa o guarda ao usá-lo: depois disso, `_` e `-` se equivalem nele, e um nome particular volta sempre como foi escrito primeiro. `ResolveLocaleName` não guarda.
- **R6** Nulo e `!x-sys-default-locale` são o idioma da pessoa; vazio é o sem idioma. `IsValidLocaleName` recusa os dois primeiros.
- **R7** `ResolveLocaleName` procura a língua com escrita e lugar, com lugar, com escrita e sozinha, e devolve o idioma com lugar que a representa, sem a ordem alternativa. Só exige letras, algarismos, `-` e `_`, então aceita nomes mal escritos; sem língua conhecida, devolve vazio.

## Dados
- **R8** São 150 tipos. 45 também saem como número com `LOCALE_RETURN_NUMBER`: 2 unidades de 16 bits, lidas do texto em base 16 nos tipos 1 e 9 e em base 10 nos outros. Nos demais, essa opção dá 1004.
- **R9** `LOCALE_RETURN_GENITIVE_NAMES` só muda os nomes dos meses. São aceitos e ignorados os bits 0x10000 a 0x800000, 0x40000000 e 0x80000000; os outros dão 1004.
- **R10** A assinatura de fontes (0x58) são 32 bytes, sem zero no fim.
- **R11** Erros, nesta ordem: idioma ou espaço inválido (87), tipo ou opção (1004), falta de espaço (122, sem gravar nada).
- **R12** Os tipos 2, 6, 0x6F e 0x1013 seguem a língua da tela.
- **R13** A versão de bytes usa a página do idioma, ou a do sistema se ele não tiver uma, se vier `LOCALE_USE_CP_ACP` ou no tipo 2. Se faltar espaço, grava o que couber. Ela não conhece os tipos 0x70 a 0x1000 (1004).

## Nomes que a tabela não tem
- **R14** Os dados são os do idioma de R7. Mudam: o código é 1000; os nomes viram "Localidade Desconhecida (nome)", "Idioma Desconhecido (língua)" e "Região Desconhecida (lugar)", e, sem lugar, este fica sem fechar o parêntese; em inglês, "Unknown Locale", "Unknown Language" e "Unknown Region".
- **R15** O nome de cima é o que vem antes do primeiro pedaço de uma letra ou, sem ele, do último pedaço. No nome da língua, um apelido dá lugar ao nome principal.
- **R16** Se o lugar não é o do idioma que empresta os dados, telefone, moeda e número do país vêm de uma tabela por lugar; as outras partes da moeda e o papel, do sem idioma; as siglas do país viram `ZZZ`. A sigla da língua (tipo 3) é a do nome que casou em R7, antes de escolher o lugar.
- **R17** O sentido da leitura vem da escrita do nome; sem ela, só 9 línguas são da direita para a esquerda.

## Códigos
- **R18** O código só de língua (`0x16`) vira o lugar mais comum dela (`pt-BR`), menos com `LOCALE_ALLOW_NEUTRAL_NAMES`, a única opção aceita (senão, 87). O mesmo vale do nome para o código.
- **R19** Quem não tem código recebe 0x1000. Na volta, 0x1000 é o primeiro nome sem código que o programa usou, ou o idioma da pessoa.
- **R20** 0, 0x400, 0x800, 0xC00 e os múltiplos de 0x400 de 0x1400 a 0x4C00, menos 0x1800 e 0x1C00, são o idioma da pessoa.
- **R21** `IsValidLocale` aceita as opções 0, 1 e 2 e recusa os códigos só de língua abaixo de 0x400, menos 0x7F, e também 0, 0x400 e 0x800.
- **R22** `ConvertDefaultLocale` aplica R18 e R20; sem código próprio, dá 0xC00; código desconhecido volta igual.
- **R23** `LCIDToLocaleName` e `ResolveLocaleName` gravam o começo do nome, com zero, quando falta espaço (122). Espaço negativo é 87 na primeira; na segunda, 122 com um zero gravado.

## Listas
- **R24** `EnumSystemLocalesEx` vai em ordem alfabética sem ver maiúsculas. O jeito informado é 33 com lugar, 17 sem lugar e 4 nas ordens alternativas. O sem idioma informa 33, mas o filtro o conta como sem lugar. Filtro 0 traz tudo; bits fora de 0x37 dão 1004; sem função ou com o reservado preenchido, 87, que vem antes. Parar no meio é sucesso.
- **R25** `EnumSystemLocalesW` e `A` dão 259 códigos em oito algarismos, numa ordem fixa; com 4, as 14 ordens alternativas; com 5 ou 6, as duas coisas. O resto dá 1004.

## Pessoa, sistema e thread
- **R26** `GetUserDefaultLocaleName` falha com 266 quando falta espaço, gravando o começo; `GetSystemDefaultLocaleName`, com 122, e só grava se faltar apenas o lugar do zero.
- **R27** `SetThreadLocale` guarda o código pedido, até o só de língua; os da pessoa viram o código dela, e 0x1000 vira 0xC00. Desconhecido é 87. Não muda o idioma das outras funções.
- **R28** `SetThreadUILanguage` põe na lista da thread (R63) só a língua pedida e devolve o código dela. Com 0, a lista passa a ser como o filtro atual a mostra, o filtro do terminal é ligado (R66) e volta a língua atual. Falha devolvendo a atual: 2 para desconhecido, 50 para 0x7F, 0x400, 0x800, 0xC00, 0x1000 e 0x1400, e 31 para os outros da pessoa. `GetThreadUILanguage` é a primeira da lista de R64.

## Calendários
- **R29** Cada idioma tem uma lista de calendários, com o padrão primeiro, e cada calendário tem textos de 58 tipos (1 a 0x3A) naquele idioma. O calendário 2 (gregoriano em inglês) usa sempre os textos dos Estados Unidos.
- **R30** O calendário japonês tem três tipos a mais, iguais em todo idioma que o usa: 0x3B e 0x3C, os nomes das eras em inglês e a primeira letra deles, que só saem nas listas daquele calendário; e 0x3D, "元年", que só sai em `GetCalendarInfo` (nos outros calendários, 87).
- **R31** O maior ano de dois algarismos (0x30) vale para os calendários 1 a 24, mesmo os que o idioma não usa: 2049 em 1, 2 e 9 a 13; 4382 em 5; 1451 em 6 e 23; 2592 em 7; 5810 em 8; 1429 em 22; 99 no resto.
- **R32** Só os tipos 1, 3 e 0x30 saem como número. `GetCalendarInfoA` devolve 4 nesse caso; as outras, 2. Nas listas em bytes, pedir número só troca a página pela do sistema.
- **R33** Na lista, um mês que não existe vem vazio, e no genitivo não vem.
- **R34** Erros: idioma, espaço ou calendário (87), depois tipo (1004). Em bytes, o tipo é visto antes do idioma e do calendário, e não existem o genitivo nem os tipos de 0x38 em diante. `GetCalendarInfoEx` ignora o campo reservado; `EnumCalendarInfoExEx` e `GetDateFormatEx` o recusam (87).
- **R35** As listas de datas trazem o calendário 1 primeiro e depois os outros. Na de horas, a opção 2 traz as sem segundos; em bytes, ela dá 1004 antes de tudo.

## Datas
- **R36** Valem datas de 1601 a 30827 que existam. As horas e o dia da semana informados não contam.
- **R37** O molde vai até 255 letras (87). Um resultado maior dá 87, mas quem só pergunta o tamanho recebe zero sem que o erro mude; em bytes, 87 sempre.
- **R38** Sem molde, vale o curto, o longo (2) ou o de ano e mês (8), só um deles; com molde, essas opções dão 1004. A opção 4 usa o calendário opcional do idioma, se houver. As de direção (0x10, 0x20, 0x40) também não se misturam; em bytes, as duas primeiras só valem nas páginas 1255 e 1256.
- **R39** Campos: `d` e `dd`, o dia; `ddd` e `dddd`, o dia da semana; `M` do mesmo jeito; `y` e `yy`, dois algarismos; `yyy` em diante, o ano inteiro; `g`, a era. Entre aspas, tudo é texto, e duas aspas valem uma. Aspa sem fechar vai até o fim.
- **R40** O mês vai para o genitivo se o campo anterior é `d` ou `dd`, ou se é ele o próximo campo que não é `M`.
- **R41** No calendário japonês, o ano tem no máximo dois algarismos de enchimento, e o ano 1 seguido de "年", com ou sem aspa antes, vira "元". No hebraico, dia, mês e ano saem em letras; em ano comum, o nome do segundo adar é pulado.
- **R42** A direção põe U+200E ou U+200F antes de cada campo e de cada texto entre aspas; letras soltas não levam marca. Na automática, ela vem do idioma, menos no calendário 2, que é da esquerda para a direita.
- **R43** Na automática, com a língua ou o calendário hebraicos, a direção sai do resultado: se há letra hebraica, todas as marcas viram U+200F; se não, U+200E. Isso muda até as que já estavam no molde, menos quando não há letra hebraica e o calendário hebraico vem de outra língua ou de um nome que a tabela não tem.

## Horas
- **R44** Valem hora até 23, minuto até 59, segundo até 60 e milésimo até 999. A data não conta. Os limites de R37 são os mesmos.
- **R45** `h` conta até 12, ou até 24 com a opção 8; `H`, até 24; `m`, `s`; `t` é a primeira letra do marcador, `ttt`, o curto (tipos 0x7E e 0x7F) e os outros, o inteiro. Sem molde, as opções 1 e 2 usam o sem segundos.
- **R46** Tirar os minutos (1) tira também os segundos. Do que separava o campo tirado do anterior, só fica o que estava entre aspas; se a aspa não fecha antes do campo, ele entra junto, como texto. Do que o separa do próximo, só ficam os espaços, e só se vier algo depois.
- **R47** Se logo depois do campo tirado vem uma aspa, o Windows olha uma letra sim, outra não até o próximo campo.
- **R48** Tirar o marcador (4) leva o que o separava dos dois vizinhos. Num idioma sem marcador, sai só o que vinha antes dele.

## Durações
- **R49** O valor vem em centenas de nanossegundos ou numa data, da qual contam dia, hora, minuto, segundo e milésimo; os dois juntos dão 87, que vem antes do erro de opção.
- **R50** O maior campo do molde (`d`, `h` ou `H`, `m`, `s`, `f`) leva o total; os outros, o que sobra. `h` e `H` colados são um campo só. `f` tem até nove algarismos. Não há limite de tamanho. Se faltar espaço, grava o começo (122).

## Números e moedas
- **R51** O valor é texto: `-` opcional, algarismos e um ponto. Outra coisa dá 87. O arredondamento é no primeiro algarismo que sobra, de 5 para cima. O que arredonda para zero perde o sinal.
- **R52** Limites do jeito informado: 9 casas, zero na frente 0 ou 1, grupos até 9999, separadores de até 3 letras, símbolo de até 12, nenhum deles com algarismos, e sinal decimal vazio só sem casas (87). Com jeito informado, só a opção de página é aceita (1004).
- **R53** Cada algarismo dos grupos é um tamanho, do fim para o começo; o último se repete, e um zero no fim manda não separar mais. Um zero no meio cria um grupo vazio, com o seu separador, menos quando o algarismo ao lado nasceu do arredondamento.
- **R54** São 5 jeitos de número negativo, 4 de moeda e 16 de moeda negativa, os documentados.
- **R55** Num nome cujo lugar não é o do idioma que empresta os dados, o símbolo da moeda é "¤", mesmo que `GetLocaleInfoEx` dê o do lugar.

## Lugares
- **R56** Um lugar tem número e nome: a sigla de duas letras ou três algarismos. São 250 nações e 31 regiões nas listas, em ordem de número, e 19 lugares que só respondem a quem sabe o número, menos `CS`, que também responde pelo nome. Dois lugares têm o nome `SJ`, que é do 220; `XX` e `001` são o mundo (39070).
- **R57** `EnumSystemGeoID` aceita as classes 16 (nações), 14 (regiões) e 0 (todos), e um pai, se não for 0. Função nula é 87 e classe errada, 1004, nesta ordem. A Ilha Christmas aparece em dois pais: a Austrália e o que os dados dela dizem. `EnumSystemGeoNames` dá os nomes em ordem, sem repetir; `XX` entra com as regiões.
- **R58** Os tipos vão de 1 a 18. O nome comum e o oficial (8 e 9) seguem a língua da tela, não a pedida. Os tipos 10 e 11 devolvem 0 sem erro, e o 1 também, nas regiões. O 6 é a língua pedida com a sigla do lugar em minúsculas (`pt-br`), e o 7, o código pedido em oito algarismos; 0 é a pessoa, e um código só de língua ganha 0x400.
- **R59** Erros: lugar, idioma ou espaço inválido (87), tipo (1004), falta de espaço (122, sem gravar nada). O lugar -1 devolve 0 sem erro. A versão de bytes só recusa um tamanho negativo depois de conferir o tipo.
- **R60** `GetGeoInfoEx` procura pelo nome, sem ligar para maiúsculas. Não aceita os tipos 1, 6 e 7 (1004), e o pai sai como nome.
- **R61** `GetUserGeoID` é o lugar do idioma da pessoa na classe 16, o mundo na 14 e -1 nas outras.

## Línguas da tela
- **R62** O processo e cada thread têm uma lista de línguas pedidas: as cinco primeiras que valem, sem repetir. As que não valem são puladas; se nenhuma vale, falha com 31 e a lista antiga fica. Uma lista vazia ou nula limpa, e não escreve a quantidade.
- **R63** As línguas vão por nome ou, com a opção 4, por código em base 16, do qual só contam os algarismos do começo e os 16 bits de baixo. Valem os 928 idiomas e os apelidos; uma ordem alternativa vale pelo idioma. Os nomes inventados não valem. Um código da pessoa, 0x7F ou 0x1000 faz o pedido todo falhar com 50.
- **R64** `GetThreadPreferredUILanguages` junta, sem repetir: as da thread, as do processo, a da pessoa, o inglês dos Estados Unidos e, por fim, as que entraram no lugar de outras (R66). A opção 0x10 põe depois de cada uma as de cima, até a primeira sem código próprio; a da pessoa as traz sempre. O inglês entra com 0x20 ou sem nenhuma entre 0x10, 0x20 e 0x40. A opção 0x40 é só a lista da thread. A 0x10000, que não achamos documentada, é a lista sem os pedidos do programa.
- **R65** Se falta espaço (122), vão as línguas que couberem, e depois os dois primeiros lugares são zerados, menos na lista do processo. O tamanho necessário é sempre dito; a quantidade, só na da thread e na do processo. A lista do processo mostra só o que foi pedido, até o sem idioma, que as outras escondem.
- **R66** O filtro da thread troca as línguas que o terminal não mostra; as listas não mudam. Com 0x100, saem as que não são só de letras latinas ou javanesas e as de página antiga 1 ou 1258. Com 0x200, ficam 32 delas que não são de escrita complexa, como russo, grego, japonês e chinês. Com 1, o filtro sai. A opção vai sozinha ou com 4 ou 8, sem lista (87).
- **R67** No lugar da que sai entra a do tipo 0x6E do idioma, se ela servir no terminal e se a página do terminal for a antiga ou a do sistema dela; senão, o inglês. A página é a de quando o filtro foi ligado com o ponteiro de quantidade nulo ou por `SetThreadUILanguage(0)`; antes disso, ou sem terminal, vale a anterior ou, se não houver, qualquer uma.
- **R68** Os textos do sistema saem na primeira língua da lista que tenha textos instalados.
- **R69** Um recurso pedido com um código sem língua (`código & 0x3FF` igual a 0) segue a lista de R64 com 0x10 e 0x20, e depois o primeiro que houver.
- **R70** As línguas da pessoa, do sistema e as de `EnumUILanguages` são as instaladas: a da pessoa e o inglês.
- **R71** `GetUILanguageInfo` recebe uma língua e, se quiser, uma em que ela se apoia; com três é 87. O inglês responde 0x61 e não se apoia em nada; a da pessoa, 0x62 e se apoia no inglês. Conhecida mas não instalada é 2, e desconhecida, 87. Se falta espaço, o tamanho necessário não é dito.

## Nomes de língua
- **R72** `VerLanguageName` tem 938 nomes próprios, em português e inglês, muitos diferentes dos do tipo 2; os outros códigos são a língua neutra. Só contam os 16 bits de baixo. 0x400 é "Idioma padrão de processo", e os outros códigos da pessoa são o nome do idioma dela na própria língua. O que não cabe é cortado, sem erro; com espaço para uma letra só, a versão larga não grava nada.

## Decisões
- **D1** O idioma da pessoa sai de `LC_ALL`, `LC_TIME` ou `LANG`; o da tela, de `LC_ALL`, `LC_MESSAGES` ou `LANG`. O que vem depois de `.` ou `@` não conta. Sem nada conhecido, inglês dos Estados Unidos. O do sistema é o mesmo.
- **D2** Só há textos traduzidos em português do Brasil e inglês. Em outra língua de tela, saem em inglês; o Windows usaria os do pacote instalado. Quem usa o português de outro lugar também recebe o nosso.
- **D3** A página do sistema é a UTF-8 (D9 da [A03](../A03/SPEC.md)), então os textos de R13 e de R32 que dependem dela têm bytes diferentes. O teste os deixa de fora.
- **D4** Não há preferências da pessoa: `LOCALE_NOUSEROVERRIDE` não muda nada.
- **D5** A pessoa tem uma língua de tela só, a de D1; o Windows permite várias.
- **D6** `GetSystemPreferredUILanguages` com o tamanho nulo derruba o programa no Windows; aqui é 87, como nas outras.

## Dúvidas abertas
- Que nomes de língua da tela valem quando há mais de dois pacotes instalados (R68, R70 e R71 foram medidas com português e inglês).
- O que muda quando a pessoa altera os formatos no painel.

## Critérios de aceite
- [x] Os 928 nomes, com todos os tipos, como texto, número e genitivo, iguais.
- [x] 2.640 nomes sorteados, com pedaços que existem e que não existem, iguais, e parte deles com a tela em inglês.
- [x] Todos os códigos de 0 a 0x5FFFF, menos 0x1000 (testado à parte), nas cinco funções que os recebem.
- [x] As listas, com todos os filtros até 0x47, e paradas no meio.
- [x] Espaços de 0 a 90 e negativo, cada bit de opção, nomes de fronteira e os 65.536 códigos da língua da tela.
- [x] Todos os calendários dos 934 idiomas, com todos os tipos, em 8 partes.
- [x] Pelo menos 100 mil sorteios de cada um entre datas, horas, durações e números com moedas, com moldes tortos, aspas abertas e nomes inventados, e 10.000 pedidos às funções de código e de bytes, iguais.
- [x] Os 300 lugares, com todos os tipos e cinco línguas de tela, todos os pares de letras e números de três algarismos, os filhos de cada um e os erros.
- [x] Os 65.536 códigos de `VerLanguageName` em três línguas de tela.
- [x] Listas de línguas: todas as opções até 0x47F e cada bit acima, os 927 idiomas com cada filtro, 16.000 mudanças sorteadas e os recursos de cada uma de 42 listas.
- [ ] Fontes conferidas e spec revisada por uma pessoa.

## Revisão
- [ ] Sem código ou pseudocódigo de terceiros
- [ ] Sem nomes internos não documentados
- [ ] Toda afirmação tem fonte ou experimento
