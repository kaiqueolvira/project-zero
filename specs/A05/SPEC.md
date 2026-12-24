# A05 · Registro (API)

| Campo | Valor |
|---|---|
| Estado | rascunho, primeira etapa implementada; código em `crates/dlls/kernel32/src/registro.rs` e na pasta `registro`, e em `crates/plataforma/src/diario.rs` |
| Analista | sessão assistida por IA, 23/12/2026 |
| Revisor | pendente |
| Exceção da seção 4 usada? | não |
| Depende de | F04, F05, N01 |

## Objetivo
Um programa abre, lê, grava, lista e apaga chaves do registro com os mesmos resultados do Windows, e o que grava continua lá na próxima execução.

## Fora do escopo desta etapa
- Segurança das chaves, salvar e restaurar arquivos, montar arquivos em `HKEY_USERS` e transações. Essas funções existem, mas terminam o programa com uma mensagem.
- Visão separada para programas de 32 bits.
- As funções da `advapi32` que não são do registro.

## Fontes
- "Registry Functions" e as páginas de cada função, "Registry Element Size Limits" e "Registry Key Security and Access Rights", Microsoft Learn; escrita de conhecimento prévio.
- Experimentos no Windows 11 Pro 10.0.26300, em 23/12/2026: `testes/programas/registro.c`. Tudo acontece num arquivo particular aberto por `RegLoadAppKeyW`. As raízes são trocadas por ele só dentro do processo, e o teste confere uma marca antes de gravar por elas.

## Comportamento

### Nomes e limites
- **R1** Maiúsculas não importam (tabela da F05). Barras repetidas ou no fim são ignoradas; uma no começo dá 161. `.`, `..`, `/` e espaços são letras comuns.
- **R2** Nome de chave: até 256 letras; mais dá 87, e um caminho de 32767 ou mais, 206. São até 512 níveis; ao passar, dá 87, com os primeiros já criados.
- **R3** Nome de valor: até 16383 letras. Dados: até 1048572 bytes; mais dá 1450.
- **R4** Uso de chave apagada: 1018.

### Abrir e criar
- **R5** Sem nome, abrir uma chave comum dá outro handle, e abrir uma raiz devolve ela mesma. `RegOpenKeyW` devolve sempre o mesmo handle.
- **R6** Criar sem nome (nulo) ou sem destino dá 1010.
- **R7** Criar faz todas as chaves que faltam, e cada uma recebe a classe pedida. Com barra no fim e duas ou mais novas, a resposta diz que a chave já existia.
- **R8** Chave comum dentro de volátil: 1021. A resposta ainda diz "existia" se a primeira chave de um caminho com mais de uma já existia.
- **R9** Opções: 0x20 ou mais, 87; cópia de segurança (4) sem o privilégio, 5 se a chave existe e 2 se não. Ligação (2) sobre chave existente, 183.
- **R10** Ligação: só aceita o valor `SymbolicLinkValue`, tipo 6, e leva ao caminho dele. Abrir com a opção 8 fica nela mesma.
- **R11** Uma chave nova é criada com qualquer acesso pedido, menos os dois tipos de visão juntos (87, sem criar) e o de auditoria (5, mas a chave fica).

### Valores
- **R12** A ordem é a da primeira gravação, e regravar conserva a posição e o nome original.
- **R13** Texto gravado sem o zero final ganha um se a memória logo depois dele tiver zero.
- **R14** Ao ler texto sem zero final, com 2 bytes sobrando, a API escreve o zero na última posição par, sem contá-lo.
- **R15** Espaço insuficiente: 234, com o tamanho e o tipo. Valor que falta: tipo 0, e tamanho 0 se não há destino. A chave apagada responde igual.
- **R16** `RegGetValue` completa os zeros finais e, se não couberem todos, escreve os que couberem e dá 234. Ela expande variáveis, e o tamanho pedido é o maior entre o texto cru e o expandido; a versão `A` conta uma letra a mais. Tipo recusado: 1630. Tamanho recusado: 1629.
- **R17** `RegQueryMultipleValues` alinha cada valor em 4 bytes, com zeros entre eles.

### Listar e informar
- **R18** Chaves em ordem de nome, com as voláteis no fim. Depois da última: 259.
- **R19** Em `RegEnumValue`, o nome é entregue mesmo que os dados não caibam, se nome e dados couberem na área de passagem: `(20 + 2 × letras)`, arredondado para 8, mais os dados. Essa área é o espaço pedido (`2 × letras + dados`), ou 220 bytes se ele for menor que 200.
- **R20** `RegQueryInfoKey`: com espaço 0 para a classe, o tamanho dela só é informado se o maior tamanho de classe também for pedido. Na versão `W`, faltando só o zero final, o erro é 122, com uma letra a menos no tamanho; faltando mais, 234 e os números zerados. A versão `A` dá 234 com os números certos.
- **R21** Os maiores tamanhos não diminuem ao apagar, até não sobrar nenhuma filha ou nenhum valor.

### Apagar, renomear e copiar
- **R22** `RegDeleteKey` recusa chave com filhas (5). `RegDeleteTree` sem nome esvazia a chave: as filhas saem com qualquer acesso do handle, e os valores exigem ler e gravar.
- **R23** `RegRenameKey` com nome nulo exige do handle o acesso de escrita completo, 0x20006. Com nome vazio, a chave é aberta de novo e o acesso do handle não conta. Nome já usado: 5, até o da própria chave.
- **R24** `RegCopyTree` com arquivo particular em qualquer das pontas: 87 se a chave de origem tem classe, 5 se não.

### Raízes e avisos
- **R25** `RegOverridePredefKey` troca uma raiz só neste processo. Fechar a raiz desfaz a troca. Depois de `RegDisablePredefinedCache`, `HKEY_CURRENT_USER` não pode mais ser trocada: 6.
- **R26** `RegNotifyChangeKeyValue` avisa uma vez por pedido. Uma mudança entre dois pedidos acende o segundo na hora.

## Escolhas nossas
- **E1** O registro do sistema é uma base no formato da F05, `registro.dat`, mais um diário de mudanças, `registro.diario`. Ficam em `BASCULANTE_DADOS`, ou `$XDG_DATA_HOME/basculante`, ou `~/.local/share/basculante`.
- **E2** Cada mudança é anotada com uma trava tomada, e os outros processos a leem antes de consultar. Um processo sozinho junta o diário à base quando ele passa de 1 MiB ou o computador ligou de novo.
- **E3** Uma anotação cortada no meio é descartada; as anteriores ficam.
- **E4** O conteúdo inicial é mínimo e próprio. `ProductName` é "Basculante".
- **E5** Fora do ramo do usuário só se lê, como um usuário comum. `BASCULANTE_ADMINISTRADOR=1` libera a gravação.
- **E6** Se a pasta de dados não puder ser usada, o registro fica só na memória, com um aviso na saída de erro.

## Diferenças conhecidas
- **D1** Mudança feita por outro processo só acende o aviso quando este consulta o registro.
- **D2** `HKEY_CLASSES_ROOT` procura no ramo do usuário e depois no da máquina, mas não lista os dois juntos.
- **D3** Um arquivo particular é gravado ao pedir, ao fechar a última chave e no fim do processo; se ele for morto antes, as mudanças se perdem.
- **D4** Um arquivo particular aberto por outro processo dá 32.
- **D5** As versões `A` usam UTF-8, a página de código do nosso sistema (A07). A comparação delas só usa ASCII.
- **D6** `RegCopyTree` para o registro do sistema não foi comparada: no Windows seria o registro de verdade.

## Critérios de aceite
- [x] 19 programas de teste, 6 deles com 4000 operações sorteadas, com saída idêntica nas duas bases.
- [x] Mais 10 sorteios que não foram usados para corrigir o código, idênticos.
- [x] Registro do sistema: os dados ficam entre execuções; quatro processos disputando 300 chaves, sem perder nem repetir nada; diário cortado e computador religado.
- [ ] Um instalador real grava e lê suas chaves.
- [ ] Fontes conferidas e spec revisada por uma pessoa.
