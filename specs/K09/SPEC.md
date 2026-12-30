# K09 · Segurança do kernel

| Campo | Valor |
|---|---|
| Estado | rascunho; código em `kernel/comum/src/{seguranca,estado/guarda}.rs` e `kernel/nucleo/src/fichas.rs` |
| Analista | sessão assistida por IA, 23/12/2026 |
| Revisor | pendente |
| Exceção da seção 4 usada? | não |
| Depende de | K04, K05 |

## Objetivo
Decidir quem pode abrir o quê com a mesma resposta do Windows, e impedir que um programa fraco alcance o resto do sistema.

## Fora do escopo
Contas e logon (S05), arquivos protegidos por usuário (FAT32 e exFAT não guardam permissões; NTFS é a D06), regras com condição, regras de objeto do Active Directory, isolamento de aplicativos (AppContainer) e integridade de processos protegidos.

## Fontes
[MS-DTYP]: SID, ACE, ACL e descritor de segurança, forma binária. Microsoft Learn: "Access Control", `AccessCheck`, "How AccessCheck Works", "Mandatory Integrity Control", "Restricted Tokens", "Privilege Constants", "Owner of a New Object", `SetKernelObjectSecurity`, `DuplicateHandle` e "Synchronization Object Security and Access Rights". "Medido" quer dizer observado no Windows 11 (compilação 26300) por `kernel/diferencial`, só com funções públicas. **Falta conferir as fontes na revisão.**

"Ficha" é o nosso nome para o token de acesso.

## Comportamento

### Decisão (medido)
- **R1** Ordem dos exames: pedido com direito genérico (1360), descritor sem dono ou grupo (1338), integridade (5), privilégio de auditoria (1314), privilégio de tomar posse, regras (5).
- **R2** Descritor sem lista de permissões libera tudo. Lista vazia não libera nada além do que o dono sempre tem: ler e mudar as permissões.
- **R3** Os direitos do dono somem se uma regra cita "direitos do dono" (S-1-3-4). Uma identidade só para negar não conta como dono.
- **R4** Direitos genéricos dentro das regras não são traduzidos na decisão; são traduzidos quando o objeto nasce (R9).
- **R5** Integridade: vale a primeira regra de rótulo; se ela é só de herança, vale o nível comum (0x2000). Quem está abaixo do rótulo nunca grava. A política pode vetar também ler e executar.
- **R6** Com identidades restritas, a lista é examinada duas vezes e só passa o que as duas derem. Na variante "só gravar", o segundo exame vale só para direitos de gravação.

### Objetos (medido)
- **R7** Com descritor dado, ele vale. Sem descritor e com nome, valem as regras herdadas da sessão ou, sem elas, a lista padrão da ficha. Sem nome e sem descritor, o objeto não é conferido.
- **R8** Dono que a ficha não pode usar: 1307. Rótulo acima da ficha: 1314 ao criar e 1299 ao trocar.
- **R9** As máscaras guardadas são traduzidas e cortadas ao que o tipo tem, menos nas regras só de herança.
- **R10** Quem tem integridade abaixo da comum cria objetos com o próprio rótulo. Jobs, processos e threads sempre têm rótulo.
- **R11** Pedir um direito que o tipo não tem é recusado (5), mesmo para quem pode tudo.
- **R12** Ao duplicar, só o que passa dos direitos do handle de origem é conferido no descritor.
- **R13** Uma seção nova dá direitos conforme a proteção: `0xf0005` só leitura, `0xf0007` leitura e escrita, e mais `8` se executa.
- **R14** Quem está abaixo na integridade ainda consegue encerrar um processo do mesmo usuário se a lista permitir, porque o rótulo de processo veta ler e gravar, e encerrar conta como executar.

### Fichas
- **R15** O primeiro programa é a conta do sistema. O filho recebe uma cópia da ficha do pai, sem o que a thread do pai tenha emprestado (documentação).
- **R16** Fazer uma ficha do zero exige o privilégio 2. Sem os privilégios 3 e 29, uma ficha só pode ser usada por inteiro se é do mesmo usuário e da mesma sessão, se a integridade dela não passa da ficha do processo e, quando esta tem identidades restritas, se ela também tem; restrições que só valem para gravar não bastam a um processo restrito por inteiro. Para dá-la a um filho, as identidades restritas não contam; fora disso é 1314. Agir com ela nunca é recusado, mas ela passa a só dizer quem é: pedir acesso a um objeto com ela dá 1346, e a uma chave do registro, 5.
- **R17** Baixar a integridade para menos que a comum desliga os privilégios, menos 23, 25 e 33 (medido). Subir exige o privilégio 32.
- **R18** Agir com uma ficha usa uma cópia: mudar a original depois não muda a thread.

### Auditoria
- **R19** As regras de auditoria anotam sucesso ou recusa: processo, pedido, resultado e identidade. Ficam as últimas anotações em memória, e só quem tem o privilégio 8 as lê.

## Interface
Chamadas 57 a 69, próprias e provisórias, descritas em `kernel/nucleo/src/fichas.rs`. A criação de objetos recebe um descritor opcional no quinto argumento.

## Experimentos
Windows 11, compilação 26300, conta comum sem elevação.

| O que | Como | Resultado |
|---|---|---|
| Decisão pura | `seguranca`: fichas, descritores, pedidos e mapas sorteados, contra `AccessCheck` | 0 diferenças em 600.000 na última versão |
| Objetos | `donos`: criar, abrir, criar de novo, duplicar e trocar partes | 0 diferenças em 15.000 objetos |
| Processos e threads | `donos`: `OpenProcess` e `OpenThread` com fichas emprestadas | 0 diferenças em 3.750 |
| Agir com uma ficha e dá-la a um filho | `emprestar`: processos com fichas enfraquecidas, também de integridade baixa, tentam usar outras | 1.204 de 1.204 iguais |
| Direitos de um handle de ficha | `emprestar`: abrir e copiar com cada direito genérico | iguais |
| Dentro do kernel | caso `quem`: 800 decisões e 400 objetos gravados no Windows | respostas iguais |

As identidades deste computador são trocadas por fictícias na gravação: a decisão só depende de quais são iguais.

## Dúvidas abertas
- **Não medido**, porque a conta de teste não tem os privilégios: auditoria, tomar posse, restaurar, mudar rótulo para cima e depurar. Esses caminhos seguem só a documentação.
- Suposição sem medida: se o grupo que era dono padrão vira "só para negar", o dono padrão volta a ser o usuário.

## Critérios de aceite
- [x] Mesma decisão de acesso que o Windows, em casos sorteados (`seguranca` e `donos`).
- [x] As mesmas respostas dentro do kernel (caso `quem`).
- [x] Um programa sem privilégios e de integridade baixa não lê nem grava a memória de um forte, não abre os objetos dele, não faz ficha, não sobe a integridade e não lê a auditoria; o filho dele nasce igual (caso `quem`).
- [x] Descritores e fichas com bytes estragados não derrubam nada (`cargo test`, `leitores_aguentam_bytes_estragados`).
- [ ] Privilégios e auditoria comparados com o Windows em uma conta que os tenha.
- [x] Usar e dar fichas: os mesmos casos aceitos e recusados que no Windows (`emprestar`; `cargo test`, `ficha_que_so_diz_quem_e`).
- [ ] Fontes conferidas e spec revisada por uma pessoa.

## Revisão
- [ ] Sem código ou pseudocódigo de terceiros
- [ ] Sem nomes internos não documentados
- [ ] Toda afirmação tem fonte ou experimento
