# A08 · Tempo e fusos horários

| Campo | Valor |
|---|---|
| Estado | rascunho, primeira etapa implementada; código em `crates/dlls/kernel32` (`tempo.rs`, `fusos.rs`) e `crates/plataforma` (`relogio.rs`) |
| Analista | sessão assistida por IA, 23/12/2026 |
| Revisor | pendente |
| Exceção da seção 4 usada? | não |
| Depende de | N01 |

## Objetivo
Datas, fusos horários, relógios e tempos de processo dão os mesmos resultados do Windows, de 1601 ao fim do calendário.

## Fora do escopo desta etapa
- Mudar o relógio ou o fuso.
- `EnumDynamicTimeZoneInformation` e `GetDynamicTimeZoneInformationEffectiveYears`, que são da `advapi32.dll`; entram com a A05.
- Datas por extenso (`GetDateFormat`), que são da F10.

## Fontes
- "Time Functions", "Dynamic Time Zone Support" e páginas das funções citadas, Microsoft Learn; escrita de conhecimento prévio. **Falta conferir com as páginas na revisão**.
- CLDR (Unicode, licença Unicode-3.0), pela API pública do ICU: ligação entre os nomes da IANA e os do Windows.
- Base de fusos da IANA, domínio público, só para conferir essa ligação.
- Experimentos no Windows 11 Pro 10.0.26300, em 23/12/2026: `tempo.c`, em `testes/programas`. Só entrada e saída foram observadas.

As regras dos 144 fusos em `fusos.rs` foram **medidas** por `ferramentas/fusos.py`, perguntando cada ano à API pública. São fatos (diferenças e datas) e chaves necessárias para compatibilidade. Os nomes por extenso não foram copiados. **Para a revisão humana:** confirmar que essa tabela é aceitável e incluir o aviso de licença do CLDR antes de publicar.

## Comportamento
### Datas
- **R1** Instantes são intervalos de 100 ns desde 1601. `FileTimeToSystemTime` recusa (erro 87) valores a partir de 2^63; a data mais alta é 14/9/30828.
- **R2** `SystemTimeToFileTime` aceita de 1601 a 30827, ignora o dia da semana e recusa com erro 87 qualquer campo fora da faixa, sem mexer na saída.
- **R3** Data do MS-DOS: de 1980 a 2107. A ida arredonda para cima, de 2 em 2 segundos, e o limite vale depois do arredondamento.

### Regras de um fuso
- **R4** Sem uma das duas datas de mudança, vale só a diferença do fuso; as somas de cada horário são ignoradas.
- **R5** Mudança por semana: a semana vai de 1 a 5, e 5 é a última. O dia da semana pode passar de 6: conta dias a mais, e o que sair do mês volta uma semana só. Se ainda assim sair, erro 87. Mudança com ano é uma data fixa.
- **R6** De UTC para local, o ano da regra é o da data em UTC. De local para UTC, a hora repetida é a primeira das duas, e a hora pulada já conta no horário novo.

### Fusos com regras por ano
- **R7** Antes do primeiro ano vale a primeira regra; depois do último, a última. Os valores de 64537 a 65535 contam como anteriores ao primeiro. Com a opção de ignorar os anos, vale a regra fixa.
- **R8** Chave: sem diferença entre maiúsculas e minúsculas, e uma barra no fim é aceita. Chave vazia ou desconhecida: erro 2.
- **R9** As formas `Ex` seguem uma linha do tempo contínua. Cada ano começa à meia-noite do relógio que valia no ano anterior, e a hora pulada segue a diferença que valia antes dela. Em Samoa, isso vale para o dia inteiro pulado na virada de 2011 para 2012, que o Windows põe em 1/1.
- **R10** Mudança na primeira semana de janeiro, à meia-noite, quer dizer 1º de janeiro, qualquer que seja o dia da semana. Só nas formas `Ex`. Mudança exatamente na virada não gera hora pulada.
- **R11** As formas `Ex` dão erro 87 a partir de 31/12/30826 (para local) e de 1/1/30827 (para UTC). Para local, também em 1/1/1601, se o fuso tiver horário de verão.

### O fuso da máquina
- **R12** Nas formas sem `Ex`, fuso nulo, ou igual em tudo ao que `GetTimeZoneInformation` devolve, inclusive nos nomes, segue as regras de cada ano, mas como em R6, sem R9 a R11.
- **R13** `FileTimeToLocalFileTime` e a volta usam a diferença **de agora**, qualquer que seja a data, e dão a volta nos extremos sem erro.
- **R14** Carregar os nomes de um fuso diferente do último zera o último erro, mesmo dando certo.

### Relógios e tempos
- **R15** O contador de desempenho anda a 10 MHz e conta desde que o computador ligou, junto com `GetTickCount64`.
- **R16** `GetProcessTimes` e `GetThreadTimes` continuam respondendo depois do fim, com a mesma criação e a hora do fim; antes dele, o fim é zero.
- **R17** Acertar o relógio com data malfeita: erro 87. Com data certa e sem privilégio: erro 1314.

## Escolhas nossas
- O fuso vem de `TZ`, de `/etc/localtime` ou de `/etc/timezone`, nessa ordem, no primeiro nome conhecido. Sem nenhum, UTC. É lido uma vez por processo.
- Os nomes dos horários saem da chave, em inglês. No Windows, vêm traduzidos.
- Os ciclos de `QueryProcessCycleTime` são nanossegundos de processador.

## Diferenças conhecidas
- **D1** Mudar o fuso do Linux com o programa aberto só vale para os próximos programas.
- **D2** Nunca se pode acertar o relógio, nem como administrador: sempre erro 1314.
- **D3** O tempo de processador de outra thread ou de outro processo anda de 10 em 10 ms, e o de criação tem essa mesma precisão.
- **D4** Um fuso criado no Linux, ou mais novo que a tabela, vira UTC. A tabela é a do Windows medido; o Marrocos em 2026 e Cuba e Manitoba no fim de 2026 já diferem dos dados da IANA de 2026.
- **D5** Para a thread principal de outro processo, os tempos são os do processo inteiro.
- **D6** O erro 1314 de R17 foi escrito pela documentação: não tentamos acertar o relógio da máquina de teste.
- **D7** `GetSystemTimeAdjustment` diz sempre que o ajuste periódico está ligado. No Windows isso depende do serviço de hora: antes do primeiro acerto depois de ligar a máquina, ele diz que está desligado. O teste só confere que o valor é 0 ou 1. Enquanto o serviço acerta a hora, o ajuste do Windows foge um pouco do intervalo (156.247 em vez de 156.250); o nosso é sempre o intervalo, e o teste aceita 1% de diferença.

## Critérios de aceite
- [x] Datas iguais de 1601 a 2100: um instante por dia, ida e volta, mais os extremos.
- [x] Regras dos 144 fusos, ano a ano, de 1995 a 2044.
- [x] Conversões nos dois sentidos, em todos os fusos: de 2 em 2 horas por 25 anos e, por amostra, de 1601 a 2100.
- [x] Vinte e cinco regras inventadas, de 5 em 5 minutos, por 400 dias.
- [x] Os nomes da IANA instalados no Linux de teste (492) dão a mesma hora do fuso escolhido em 2025 e 2026, fora os casos de D4.
- [ ] Fontes conferidas e spec revisada por uma pessoa.
