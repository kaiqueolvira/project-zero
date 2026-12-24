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
Senha para editar: sem Secure Boot (B03), quem está no computador pode trocar o próprio arquivo, e a senha não protegeria nada.

## Fontes
Formato próprio. Teclado: UEFI Specification 2.10, seção 12.3.

## Comportamento
- **R1** O arquivo é `\bascula\boot.cfg`, em UTF-8, com marca inicial opcional. Linha vazia ou iniciada por `#` é ignorada.
- **R2** Antes da primeira entrada valem `padrao` (identificador) e `espera` (0 a 3600 segundos; ausente vale 0) e `lembrar` (`sim` ou `nao`; ausente vale `nao`).
- **R3** `[identificador]` abre uma entrada, com `kernel` (obrigatório), `nome` (ausente vale o identificador), `opcoes`, `tela` (como `1280x720`; B01, R10) e `modulos` (até 12 programas, separados por espaço; o primeiro é o que inicia). São no máximo 9 entradas.
- **R4** As opções são `teste` (roda as verificações e desliga a máquina virtual) e `falha` (provoca um erro de propósito).
- **R5** Chave desconhecida ou repetida, valor vazio ou inválido, entrada repetida, padrão inexistente e entrada sem kernel são erros. A mensagem diz a linha, ou 0 quando o problema é do arquivo todo.
- **R6** Sem `padrao`, vale a primeira entrada.
- **R7** Com `espera` 0, o padrão inicia sem menu. Senão, o menu aparece: um número escolhe, Enter usa o padrão e outra tecla é ignorada. No fim do tempo, vale o padrão.
- **R8** `E` e um número (ou Enter, para o padrão) editam a entrada: uma linha por chave (`kernel`, `modulos`, `opcoes` e `tela`), já com o valor atual, mudada pelo fim. Enter aceita, valor inválido é pedido de novo e Esc volta ao menu sem mudar nada. A mudança vale só para esta partida; o arquivo não é tocado. Depois do `E`, o tempo não corre mais.
- **R9** Com `lembrar = sim`, a entrada escolhida é guardada em `\bascula\ultima.txt` e vira o padrão da próxima partida. Arquivo ausente, estragado ou com nome que não existe mais é ignorado. Se a gravação falhar, há uma mensagem e o sistema inicia do mesmo jeito.

## Critérios de aceite
- [x] Cada erro de R5 é detectado, com a linha certa.
- [x] Escolhe entre dois kernels pela tecla (caso `menu`) e pelo tempo (caso `padrao`).
- [ ] Edita o kernel, as opções e a tela pelo menu, com desistência e valor errado no caminho (caso `editar`).
- [ ] A escolha de uma partida é o padrão da seguinte (caso `lembrar`).
- [ ] Spec revisada por uma pessoa.

## Revisão
- [ ] Sem código ou pseudocódigo de terceiros
- [ ] Sem nomes internos não documentados
- [ ] Toda afirmação tem fonte ou experimento
