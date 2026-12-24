# F04 · Texto do registro `.reg` (leitura e gravação)

| Campo | Valor |
|---|---|
| Estado | em revisão; implementação em `crates/formatos/src/reg.rs` |
| Analista | sessões assistidas por IA, 22 e 24/12/2026 |
| Revisor | pendente |
| Exceção da seção 4 usada? | não |
| Depende de | F10, para as páginas de código |

## Objetivo
Converter um `.reg` na mesma sequência de mudanças que o Windows faria, e escrever chaves e valores com os mesmos bytes que o `reg export`.

## Fora do escopo
Gravar no formato antigo (o `reg export` não faz isso), aplicar no registro e nomes que o próprio registro recusa (por exemplo, longos demais).

## Fontes
Só caixa-preta: `reg import` e `reg export` do Windows 11 Pro 10.0.26300, com página de código 1252, e as funções públicas de conversão de texto, para as outras páginas. Todos os requisitos abaixo vêm de observação.

## Comportamento

**Arquivo**
- **R1** Com a marca FF FE, o texto é UTF-16 little-endian. Sem ela, usa a página de código do sistema. UTF-8 com marca é recusado.
- **R2** A primeira linha, ignorando espaços e tabulações no início, decide o formato. Começando com `Windows Registry Editor Version 5.00`, formato 5, com qualquer coisa depois. Exatamente `REGEDIT4`, formato antigo. Outro texto que comece com `REGEDIT` é aceito sem efeito. O resto é erro. Maiúsculas importam.
- **R3** CR e LF são, cada um, fim de linha.
- **R4** Linha inválida é ignorada sem erro.

**Chaves**
- **R5** `[caminho]` abre ou cria; `[-caminho]` apaga com as subchaves. O caminho vai até o **último** `]` da linha.
- **R6** A raiz precisa ser o nome completo, em maiúsculas ou minúsculas. Abreviação como `HKCU` é inválida.
- **R7** Barras repetidas ou no fim não criam níveis. Um caractere nulo encerra o caminho.
- **R8** Depois de uma chave apagada ou inválida, as linhas são puladas sem interpretação até a próxima chave.

**Valores**
- **R9** `"nome"=valor`, ou `@=valor` para o padrão. Espaços e tabulações são aceitos em volta do `=`. Um nulo encerra o nome.
- **R10** Entre aspas, só `\\` e `\"` são escapes. Qualquer outro invalida a linha.
- **R11** Aspas sem fechamento invalidam a linha e consomem o caractere de fim de linha: com LF ou CR sozinho, a linha seguinte também se perde.
- **R12** `"texto"` é tipo 1, com terminador. `dword:` tem de 1 a 8 dígitos hexadecimais. `-` apaga o valor.
- **R13** `hex:` é tipo 3, e `hex(n):` tem o tipo `n` em hexadecimal. Bytes têm 1 ou 2 dígitos e vírgula entre eles; uma vírgula final é aceita. As palavras `dword` e `hex` só valem em minúsculas.
- **R14** `\` no lugar de um byte continua na próxima linha com conteúdo. Linhas vazias ou só com comentário são puladas. Uma linha que já comece com `\` invalida o valor.
- **R15** Depois do valor só pode haver espaço ou comentário `;`.
- **R16** Em `hex` dos tipos 1, 2 e 7, com tamanho par, não vazio e sem dois zeros no fim, são acrescentados dois zeros.
- **R17** No formato antigo, `hex(2)` e `hex(7)` trazem texto na página de código, convertido para UTF-16. O nome desses valores também passa por ela, ida e volta: letra que ela não tem vira a mais parecida (`Ā` vira `A`) e, sem parecida, a letra padrão, quase sempre `?`. (Até 24/12/2026 esta spec dizia que era sempre `?`: estava errado, e E2 não tinha letra parecida no sorteio.)

**Gravação** (formato 5, observada no `reg export`)
- **R18** Marca FF FE, UTF-16, linhas com CR LF. Cabeçalho; depois, para cada chave, uma linha vazia, `[caminho]` e os valores na ordem recebida; no fim, uma linha vazia. Apagar chave é `[-caminho]` e apagar valor é `"nome"=-`; o `reg export` nunca escreve esses dois, e a forma é a que R5 e R12 leem.
- **R19** Tipo 1 é texto entre aspas, até o primeiro nulo; byte ímpar no fim conta como letra. Tipo 4 com 4 bytes é `dword:` com 8 dígitos. O resto é `hex:` (tipo 3) ou `hex(n):`, em minúsculas. Aspas e barra levam `\` antes; cada LF, em texto, nome ou caminho, vira CR LF. Por isso texto com nulo no meio ou com LF não volta igual, como no Windows.
- **R20** Depois de uma vírgula que passe da coluna 76, vem `\` e a linha seguinte começa com dois espaços. A coluna conta desde o último LF, mesmo dentro do nome.
- **R21** Fora os casos de R19, ler o que foi gravado devolve as mesmas operações.

## Experimentos
- **E1** Sondagem dirigida de cabeçalho, escapes, quebras de linha e fins de arquivo.
- **E2** `testes/diferencial/reg_windows.py`: 20.000 casos aleatórios malformados, nos dois formatos e nas duas codificações, **0 divergentes** (semente 5). Em 24/12/2026, com letras parecidas no sorteio: mais 17.000 casos (sementes 11 e 12), 0 divergentes.
- **E3** `testes/diferencial/reg_real.py`: seis chaves reais exportadas e reimportadas pelo Windows numa chave de teste, 5.246 itens, **0 divergentes**.

- **E4** `reg_gravar.py`: dez chaves reais, só lidas, 19.751 itens; os 6,4 MB do `reg export` saem **iguais byte a byte**.
- **E5** `reg_gravar.py --sorteados`: 18.405 itens com nomes, caminhos e dados estranhos (sementes 1 e 2), arquivos **iguais byte a byte**. Em cada rodada, o `reg import` também aplica um arquivo nosso que apaga chaves e valores, com o resultado esperado.
- **E6** `reg_gravar.py --paginas`: nomes e dados do formato antigo nas 115 páginas de um ou dois bytes que o Windows tem, 138.000 valores (sementes 1 a 3), **0 diferenças** em relação às funções de conversão do Windows.

## Limites conhecidos
- O `reg import` só usa a página do sistema, que aqui é a 1252, e trocar isso muda a configuração do PC. Nas outras páginas foi conferida a conversão (E6), não o programa. Falta ver, num Windows em japonês ou chinês, se ele converte o arquivo inteiro de uma vez, como o leitor, quando uma sequência dupla é cortada por aspas ou fim de linha.
- UTF-8 como página do sistema (opção experimental do Windows) não é aceita.

## Dúvidas abertas
- Se o `regedit.exe` difere do `reg import`.

## Critérios de aceite
- [x] Teste para cada requisito.
- [x] Comparação aleatória com o Windows sem divergência.
- [ ] Fuzzing de 1 hora sem pânico.

## Revisão
- [x] Sem código ou pseudocódigo de terceiros
- [x] Sem nomes internos não documentados
- [x] Toda afirmação tem fonte ou experimento
- [ ] Revisão feita por uma pessoa
