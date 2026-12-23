# K03 · Memória virtual

| Campo | Valor |
|---|---|
| Estado | rascunho, etapa K1 implementada; código em `kernel/comum/src/{paginas,quadros}.rs` e `kernel/nucleo/src/memoria.rs` |
| Analista | sessão assistida por IA, 22/12/2026 |
| Revisor | pendente |
| Exceção da seção 4 usada? | não |
| Depende de | B01, K01 |

## Objetivo
O kernel controla a memória física e decide o que cada endereço alcança.

## Fora do escopo da K1
Processos separados (K2), paginação em disco, memória compartilhada e páginas de 1 GiB.

## Fontes
- Intel SDM, volume 3, capítulo de paginação; AMD64 APM, volume 2, seção sobre páginas não executáveis.
- Escrita de conhecimento prévio; **falta conferir com os documentos na revisão**.

## Comportamento
- **R1** Só é usada a memória que o boot marcou como livre, acima de 1 MiB. Um quadro nunca é entregue duas vezes; devolver em dobro é erro.
- **R2** Mapear exige endereços alinhados e válidos e nunca substitui um mapeamento existente.
- **R3** As permissões efetivas juntam as de todos os níveis da tabela.
- **R4** Página do kernel nunca é gravável e executável ao mesmo tempo. O próprio kernel respeita páginas só de leitura.
- **R5** Depois do início, nada da metade baixa continua mapeado: usar endereço nulo ou solto causa falha.
- **R6** Registradores de dispositivos são mapeados sem cache.

## Critérios de aceite
- [x] R1 a R3 testados no computador comum, com tabelas simuladas.
- [x] R4 e R5 e a ida e volta de uma página conferidos dentro do kernel (caso `inicio`).
- [x] Processo inválido morre sem derrubar o sistema (K2).
- [ ] Fontes conferidas e spec revisada por uma pessoa.

## Revisão
- [ ] Sem código ou pseudocódigo de terceiros
- [ ] Sem nomes internos não documentados
- [ ] Toda afirmação tem fonte ou experimento
