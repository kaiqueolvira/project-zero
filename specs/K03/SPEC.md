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
Seção ligada a arquivo (precisa da K06), páginas grandes, vigia de gravação e garantia de pilha ajustável.

## Fontes
Microsoft Learn: `VirtualAlloc`, `VirtualFree`, `VirtualProtect`, `VirtualQuery`, "Memory Protection Constants", "Creating Guard Pages", "File Mapping" e "Thread Stack Size". Intel SDM, volume 3, capítulo de paginação. "Medido" quer dizer observado no Windows 11 (compilação 26300) por `kernel/diferencial`, que só usa funções públicas e só olha o que elas devolvem. **Falta conferir as fontes na revisão.**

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

## Critérios de aceite
- [x] Regras testadas no computador comum e comparadas com o Windows (`diferencial`, modo `memoria`).
- [x] As mesmas operações, gravadas no Windows, dão as mesmas respostas dentro do kernel, com páginas de verdade (caso `rastro`: 15.342 operações; em outras quatro sementes, mais 122.609).
- [x] Processo inválido morre sem derrubar o sistema (caso `programas`).
- [x] Dois processos usam mais memória do que a máquina tem, e tudo volta igual do disco (caso `troca`).
- [x] Criar, destruir e esgotar não perde memória (caso `programas`).
- [x] Página que o disco não devolve encerra só o programa que a usou (caso `troca_ruim`).
- [ ] Fontes conferidas e spec revisada por uma pessoa.

## Revisão
- [ ] Sem código ou pseudocódigo de terceiros
- [ ] Sem nomes internos não documentados
- [ ] Toda afirmação tem fonte ou experimento
