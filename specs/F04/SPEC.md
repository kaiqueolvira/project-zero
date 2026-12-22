# F04 · Texto do registro `.reg` (leitura)

| Campo | Valor |
|---|---|
| Estado | em revisão; implementação em `crates/formatos/src/reg.rs` |
| Analista | sessão assistida por IA, 22/12/2026 |
| Revisor | pendente |
| Exceção da seção 4 usada? | não |
| Depende de | nada |

## Objetivo
Converter um `.reg` na mesma sequência de mudanças que o Windows faria.

## Fora do escopo
Gravar `.reg`, aplicar no registro e nomes que o próprio registro recusa (por exemplo, longos demais).

## Fontes
Só caixa-preta: `reg import` e `reg export` do Windows 11 Pro 10.0.26300, com página de código 1252. Todos os requisitos abaixo vêm de observação.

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
- **R17** No formato antigo, `hex(2)` e `hex(7)` trazem texto na página de código, convertido para UTF-16. O nome desses valores também passa por ela, e o que não existe nela vira `?`.

## Experimentos
- **E1** Sondagem dirigida de cabeçalho, escapes, quebras de linha e fins de arquivo.
- **E2** `testes/diferencial/reg_windows.py`: 20.000 casos aleatórios malformados, nos dois formatos e nas duas codificações, **0 divergentes** (semente 5).
- **E3** `testes/diferencial/reg_real.py`: seis chaves reais exportadas e reimportadas pelo Windows numa chave de teste, 5.246 itens, **0 divergentes**.

## Dúvidas abertas
- Páginas de código diferentes da 1252, inclusive as que aproximam caracteres em vez de usar `?`.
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
