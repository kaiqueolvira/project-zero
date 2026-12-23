# B02 · Configuração de boot

| Campo | Valor |
|---|---|
| Estado | rascunho, etapa K1 implementada; código em `kernel/comum/src/config.rs` e `kernel/boot` |
| Analista | sessão assistida por IA, 22/12/2026 |
| Revisor | pendente |
| Exceção da seção 4 usada? | não |
| Depende de | B01 |

## Objetivo
Escolher o que iniciar por um arquivo de texto e um menu. O formato é nosso e não imita o do Windows.

## Fora do escopo
Edição pelo menu, gravação da última escolha e senha.

## Fontes
Formato próprio. Teclado: UEFI Specification 2.10, seção 12.3.

## Comportamento
- **R1** O arquivo é `\bascula\boot.cfg`, em UTF-8, com marca inicial opcional. Linha vazia ou iniciada por `#` é ignorada.
- **R2** Antes da primeira entrada valem `padrao` (identificador) e `espera` (0 a 3600 segundos; ausente vale 0).
- **R3** `[identificador]` abre uma entrada, com `kernel` (obrigatório), `nome` (ausente vale o identificador), `opcoes` e `modulos` (até 12 programas, separados por espaço; o primeiro é o que inicia). São no máximo 9 entradas.
- **R4** As opções são `teste` (roda as verificações e desliga a máquina virtual) e `falha` (provoca um erro de propósito).
- **R5** Chave desconhecida ou repetida, valor vazio ou inválido, entrada repetida, padrão inexistente e entrada sem kernel são erros. A mensagem diz a linha, ou 0 quando o problema é do arquivo todo.
- **R6** Sem `padrao`, vale a primeira entrada.
- **R7** Com `espera` 0, o padrão inicia sem menu. Senão, o menu aparece: um número escolhe, Enter usa o padrão e outra tecla é ignorada. No fim do tempo, vale o padrão.

## Critérios de aceite
- [x] Cada erro de R5 é detectado, com a linha certa.
- [x] Escolhe entre dois kernels pela tecla (caso `menu`) e pelo tempo (caso `padrao`).
- [ ] Spec revisada por uma pessoa.

## Revisão
- [ ] Sem código ou pseudocódigo de terceiros
- [ ] Sem nomes internos não documentados
- [ ] Toda afirmação tem fonte ou experimento
