# K08 · Registro (motor)

| Campo | Valor |
|---|---|
| Estado | rascunho; código em `kernel/comum/src/registro.rs`, `kernel/comum/src/registro/disco.rs` e `kernel/nucleo/src/registro.rs` |
| Analista | sessão assistida por IA, 23/12/2026 |
| Revisor | pendente |
| Exceção da seção 4 usada? | não |
| Depende de | K04, K07, K09 |

## Objetivo
Guardar as configurações dos programas em uma árvore de chaves e valores, com avisos, transações e segurança, e com as respostas que o Windows dá.

## Fora do escopo
O formato de arquivo do Windows (F05); as funções das DLLs (A05), inclusive o zero que elas põem e tiram do fim dos textos; quais chaves existem em um sistema pronto e a área de cada usuário (A05, S05).

## Fontes
- Microsoft Learn: "Registry Functions", "Registry Element Size Limits", "Registry Key Security and Access Rights", `RegNotifyChangeKeyValue`, `RegCreateKeyTransacted` e `CreatePrivateObjectSecurityEx`. **Falta conferir as fontes na revisão.**
- Caixa-preta no Windows 11 26300, com `RegLoadAppKeyW` em pasta temporária: um registro particular, sem tocar no do computador. Do registro real, só leitura.

## Comportamento
### Chaves e valores
- **R1** Nomes são UTF-16 e não diferenciam maiúsculas, com a tabela do Windows, que não é a do Unicode atual. O nome fica escrito como na primeira vez.
- **R2** Criar cria também o que falta no caminho. O que vem antes de um nome ou nível impossível é criado mesmo assim, e o erro é 87.
- **R3** Limites: nome de chave com 256 letras, nome de valor com 16.383, valor com 1.048.572 bytes (acima, 1450) e 509 níveis. O registro inteiro usa até 16 MiB, limite nosso.
- **R4** Barra no começo do caminho é 161. Barras repetidas ou no fim não contam.
- **R5** Os filhos saem em ordem alfabética, primeiro os que ficam e depois os voláteis. Os valores saem na ordem em que foram criados.
- **R6** Os maiores tamanhos informados só diminuem quando não sobra nenhum filho ou valor.
- **R7** Uma chave volátil some ao desligar e não aceita filha fixa (1021).
- **R8** Só se exclui chave sem filhas. Quem a tem aberta passa a receber 1018, mas pedidos impossíveis (nome longo, barra no começo, filtro inválido) respondem o erro deles antes. Handle ruim é 6 antes de tudo.
- **R9** Renomear para um nome já usado é 5, mesmo que só mudem as maiúsculas.

- **R25** A classe dada ao criar vale para todas as chaves criadas no caminho, e abrir de novo com outra não a troca. Ela tem até 32.766 letras (mais é 206) e continua depois de renomear.
- **R26** Um atalho é uma chave com o valor `SymbolicLinkValue`, do tipo 6. Quem passa por ele vai ao destino; quem pede o próprio atalho o recebe. Criar um sobre uma chave que existe é 183, gravar nele outro valor ou outro tipo é 5, e abrir sem destino é 2. Mais de 16 saltos é erro, limite nosso.

### Avisos
- **R10** O primeiro pedido fixa o que aquela abertura acompanha. O que muda entre dois pedidos sinaliza o seguinte na hora.
- **R11** Um pedido bem formado desliga o evento, até quando a chave já foi excluída.
- **R12** Excluir ou renomear a chave acompanhada avisa com qualquer filtro e encerra o acompanhamento. Um renomear que falha por nome repetido também avisa.
- **R13** Fechar a chave sinaliza quem espera. O pedido também acaba, sinalizando, junto com a thread que o fez, a menos que ela use o sinal `REG_NOTIFY_THREAD_AGNOSTIC`.

### Segurança
- **R14** Abrir por caminho é decidido pelo descritor da chave de destino, não pelos direitos do handle de partida. Criar exige o direito 4 na chave de cima.
- **R15** Pelo handle: 1 para ler valores e contas, 2 para gravar e apagar valores, 8 para listar, 0x10 para acompanhar e 0x20006 para renomear. Guardar no disco não exige nenhum.
- **R16** Uma chave nova junta as regras ditas por quem cria e as herdadas. Sem nenhuma das duas, vale a lista padrão da ficha.
  - As ditas marcadas como herdadas não contam.
  - Direitos genéricos e "quem criar" viram duas regras: uma traduzida, que vale aqui, e uma como era, que segue adiante.
  - Uma regra herdada não repete o que outra anterior já diz da mesma identidade; se só a parte daqui está repetida, ela passa a valer só para baixo.
  - Regra sem nenhum direito não segue adiante, a não ser a dita agora sobre "quem criar".
  - Um rótulo de integridade dito substitui o herdado, exceto se ele não chega a lugar nenhum.
- **R17** Trocar o descritor de uma chave não muda as de dentro: no Windows, é a função que percorre a árvore.
- **R18** Excluir uma árvore confere tudo antes. Se algo não pode sair, nada sai. **O Windows apaga chave por chave e pode parar no meio.**

### Transações
- **R19** Uma transação vê o registro como estava quando ela começou, mais as próprias mudanças. Fora dela nada aparece antes de confirmar.
- **R20** Se outra pessoa mudou as mesmas chaves nesse meio tempo, confirmar é 6800 e nada vale. Depois de terminada, a transação responde 6701. Fechar o último handle desiste.

### Disco
- **R21** `\registro.dat` é uma foto inteira e `\registro.log`, o que mudou depois dela. Cada mudança, ou cada transação, é um grupo com soma, encadeado ao anterior: vale inteiro ou não vale.
- **R22** As mudanças vão ao disco em cerca de um segundo, ou quando um programa pede, e então a resposta só vem com elas guardadas.
- **R23** Uma foto nova é escrita ao lado e troca de nome depois de guardada. Uma foto que não se lê vai para `\registro.rui` em vez de ser perdida. Se o disco não deixa ler, nada é gravado por cima.
- **R24** Sem volume, o registro funciona só na memória.

## Interface
Chamadas 78 a 90, próprias e provisórias, descritas em `kernel/nucleo/src/registro.rs`.

## Experimentos
`basculante-diferencial` sorteia operações, faz as mesmas no Windows e aqui, e compara respostas, listagens, contas e avisos.

| O que | Quanto | Diferentes |
|---|---|---|
| Operações (`registro`) | 480.000 em 6.000 registros | 0 |
| Herança de segurança (`chaves`) | 5.000.000 | 0 |
| Aberturas de chaves reais, só leitura (`chaves`) | cerca de 57.000 aceitas | 0, e 22 à parte |

As 22 à parte têm a mesma causa: a ficha perdeu o privilégio de atravessar pastas e não pode ler a raiz. Nesse caso o Windows recusa o que está logo abaixo de `SOFTWARE` e o `Environment` do usuário, mas aceita chaves com a mesma segurança em `SYSTEM`. O descritor não explica a diferença, e **a causa não foi descoberta**.

## Dúvidas abertas
- Transações não foram comparadas com o Windows: o registro particular as recusa (6801). O que está aqui segue a documentação.
- Dar um descritor ao criar também não foi comparado em chaves, porque o registro particular recusa (5). A comparação usou a função pública que calcula a herança. Uma lista vazia de propósito ("libera tudo") dá erro nela, então ficou fora.
- Quando o caminho cria várias chaves, damos o descritor pedido só à última. Não foi medido.
- Os volumes FAT e exFAT não têm permissões: antes de o registro abrir os arquivos dele, um programa pode mexer neles. Só o NTFS (D06, D07) resolve isso.
- A hora vem do relógio do computador, sem fuso.
- O registro particular cria atalhos, mas recusa segui-los (5). Seguir foi feito pela documentação.

## Critérios de aceite
- [ ] Testes de A05 passam no kernel próprio. **A A05 e a F05 ainda não existem.**
- [x] Operações sorteadas iguais às do Windows (`registro`).
- [x] Segurança das chaves igual à do Windows, com a ressalva acima (`chaves`).
- [x] Dentro do kernel: valores de até 1 MiB, avisos entre processos, 800 transações disputadas por 4 processos sem perder nenhuma, um programa fraco barrado e 20.000 pedidos ruins, sem deixar chave aberta nem memória presa (caso `registro`).
- [x] A máquina é morta no meio das gravações: nada do que foi guardado se perde e nenhuma transação volta pela metade (caso `quedas`).
- [x] Gravação cortada em pontos sorteados, foto e diário estragados (`cargo test`).
- [x] Classe das chaves e atalhos com as respostas medidas no Windows por `classes` (`cargo test`, `classe_das_chaves` e `atalhos`; caso `registro`).
- [ ] Spec revisada por uma pessoa.

## Revisão
- [ ] Sem código ou pseudocódigo de terceiros
- [ ] Sem nomes internos não documentados
- [ ] Toda afirmação tem fonte ou experimento
