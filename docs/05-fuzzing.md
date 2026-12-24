# Fuzzing

Fuzzing é entregar ao leitor milhares de arquivos estragados e ver se ele trava. O executor é [fuzz.rs](../crates/ferramentas/src/bin/fuzz.rs), sem dependências.

## Usar

Compile uma vez, com as conferências de conta ligadas:

```powershell
cargo build --profile fuzz -p basculante-ferramentas --bin fuzz
```

Um minuto em um formato (`lnk`, `pe`, `recursos`, `reg` ou `composto`):

```powershell
target\fuzz\fuzz.exe lnk --segundos 60 --semente 1
```

**Prova de 24 horas**, dividida entre os cinco formatos (4 h 48 min cada), em prioridade baixa:

```powershell
cmd /c start "" /low /b /wait target\fuzz\fuzz.exe todos --segundos 86400 --semente 1
```

Usa um processo de cada vez. O PC não pode dormir. No Linux, o mesmo com `nice -n 19 target/fuzz/fuzz`.

## Entender o resultado

- No fim sai uma linha por formato, com casos e falhas. O código de saída é 0 sem falhas, 1 com falhas e 2 se não conseguiu rodar.
- Cada falha vai para `target/falhas/<formato>/`. Para repetir: `fuzz <formato> --caso <arquivo>`.
- São falhas: pânico, conta que estoura, processo que morre, caso que passa de 10 s e gravação que não volta igual na leitura (`.reg` e composto).
- "Não se repetiu" é um processo que morreu ou demorou e, refeito o mesmo lote, passou. Não conta como falha, mas merece um olhar.

## Como funciona

- A mesma semente dá os mesmos casos. Cada lote de 20.000 depende só da semente e do seu número.
- Os exemplos de partida, em [testes/fuzz](../testes/fuzz), foram montados pelos nossos testes. Nenhum veio do Windows.
- Caso que leva a uma resposta nova do leitor vira ponto de partida para outros, dentro do lote.
- **Limite:** o executor não mede quais linhas do código foram alcançadas. Tamanho máximo de um caso: 64 KB.
