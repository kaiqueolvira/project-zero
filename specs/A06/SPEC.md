# A06 · Texto, locale e conversões

| Campo | Valor |
|---|---|
| Estado | rascunho, primeira etapa implementada; código em `crates/formatos/src/nls/idiomas.rs` e `crates/dlls/kernel32/src/idiomas.rs` |
| Analista | sessão assistida por IA, 24/12/2026 |
| Revisor | pendente |
| Exceção da seção 4 usada? | não |
| Depende de | F10, N01 |

## Objetivo
Dizer que idiomas existem e como cada um escreve datas, números, dias e meses, com as mesmas respostas do Windows. Um idioma aqui é a língua com a escrita e o lugar, como `pt-BR`.

## Fora do escopo desta etapa
- Montar datas, horas, números e moedas (`GetDateFormat` e vizinhas), calendários, dados de países e a lista de línguas preferidas da tela.
- `VerLanguageName`, que tem textos próprios, e nomes de página de código traduzidos.
- `SetLocaleInfo` e as preferências que a pessoa muda no painel.
- Conversão e comparação de texto: [F10](../F10/SPEC.md).

## Fontes
- "GetLocaleInfoEx", "Locale Information Constants", "Locale Names", "ResolveLocaleName", "EnumSystemLocalesEx", "LCIDToLocaleName", "SetThreadUILanguage" e vizinhas, Microsoft Learn; escritas de conhecimento prévio e conferidas nos experimentos. Códigos de idioma: [MS-LCID], Microsoft Open Specifications.
- Experimentos no Windows 11 Pro 10.0.26300 em português, em 24/12/2026: `ferramentas/idiomas.py`, que mede e gera a tabela, e `testes/programas/idiomas.c`.
- **Para a revisão humana:** a tabela inteira são respostas do Windows a funções públicas: 934 idiomas com 150 tipos de dado, em português e inglês onde o texto é traduzido. Parte desses textos parece vir do CLDR, do Unicode, que tem licença e aviso próprios. Decidir se a tabela medida basta, se deve sair do CLDR ou se precisa do aviso.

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
- **R28** `SetThreadUILanguage` devolve o que foi pedido. O idioma só passa a valer se usa apenas letras latinas e tem página antiga diferente de 1 e 1258; senão, volta o da pessoa. 0 não muda nada. Falha devolvendo o atual: 2 para desconhecido, 50 para 0x7F, 0x400, 0x800, 0xC00, 0x1000 e 0x1400, e 31 para os outros da pessoa.

## Decisões
- **D1** O idioma da pessoa sai de `LC_ALL`, `LC_TIME` ou `LANG`; o da tela, de `LC_ALL`, `LC_MESSAGES` ou `LANG`. O que vem depois de `.` ou `@` não conta. Sem nada conhecido, inglês dos Estados Unidos. O do sistema é o mesmo.
- **D2** Só há textos traduzidos em português e inglês. Em outra língua de tela, saem em inglês; o Windows usaria os do pacote instalado.
- **D3** A página do sistema é a UTF-8 (D9 da [A03](../A03/SPEC.md)), então os textos de R13 que dependem dela têm bytes diferentes.
- **D4** Não há preferências da pessoa: `LOCALE_NOUSEROVERRIDE` não muda nada.

## Dúvidas abertas
- R28 foi medida com a página 850 no terminal; falta ver se outra página muda os idiomas aceitos.
- O que muda quando a pessoa altera os formatos no painel.

## Critérios de aceite
- [x] Os 928 nomes, com todos os tipos, como texto, número e genitivo, iguais.
- [x] 2.640 nomes sorteados, com pedaços que existem e que não existem, iguais, e parte deles com a tela em inglês.
- [x] Todos os códigos de 0 a 0x5FFFF, menos 0x1000 (testado à parte), nas cinco funções que os recebem.
- [x] As listas, com todos os filtros até 0x47, e paradas no meio.
- [x] Espaços de 0 a 90 e negativo, cada bit de opção, nomes de fronteira e os 65.536 códigos da língua da tela.
- [ ] Formatos de data, hora, número e moeda.
- [ ] Fontes conferidas e spec revisada por uma pessoa.

## Revisão
- [ ] Sem código ou pseudocódigo de terceiros
- [ ] Sem nomes internos não documentados
- [ ] Toda afirmação tem fonte ou experimento
