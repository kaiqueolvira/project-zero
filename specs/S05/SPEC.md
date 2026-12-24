# S05 · Contas locais e logon

| Campo | Valor |
|---|---|
| Estado | rascunho; código em `kernel/comum/src/estado/sessoes.rs`, `kernel/contas/` e `kernel/usuario/src/{contas.rs,bin/entrada.rs}` |
| Analista | sessão assistida por IA, 24/12/2026 |
| Revisor | pendente |
| Exceção da seção 4 usada? | não |
| Depende de | K09, S02 |

## Objetivo
Cada pessoa entra com a própria conta e senha, e os programas de uma não alcançam os da outra.

## Fora do escopo
Domínio e NTLM (S06), tela de entrada, elevação (S07), PIN e biometria. Política de senhas e bloqueio por tentativas ficam para depois das contas.

## Fontes
RFC 9106 (Argon2) e a recomendação de custo da OWASP para guardar senhas. Microsoft Learn: "System Error Codes", "Kernel object namespaces", "ProcessIdToSessionId", "ExitWindowsEx", "CreateFileMapping" (privilégio para nomes de todos) e "Privilege Constants". **Escrito de conhecimento prévio dessas páginas; falta conferi-las uma a uma na revisão.**

## Comportamento

### Sessões
- **R1** Cada sessão tem um número. A zero é a dos serviços. O número faz parte da ficha, e o filho nasce na sessão do pai.
- **R2** Só quem tem o privilégio 7 abre uma sessão, e só quem tem o 2 faz uma ficha para ela.
- **R3** Um nome de objeto vale dentro da sessão. `Global\` leva aos nomes de todos, e `Local\`, aos da própria. Os prefixos distinguem maiúsculas. Na sessão zero, os dois são iguais.
- **R4** Criar memória compartilhada com nome de todos, fora da sessão zero, exige o privilégio 30. Abrir uma que existe, não.
- **R5** Sair encerra todos os programas da sessão. Pode pedir quem está nela ou quem tem o privilégio 7.

### Contas e senhas
- **R6** A senha nunca é guardada: fica só um resumo com sorteio próprio, feito pelo Argon2id com 19 MiB e duas voltas. O cálculo é da biblioteca `argon2`, da RustCrypto, na versão fixada em `kernel/Cargo.lock`.
- **R7** Conta que não existe e senha errada dão a mesma resposta (1326), no mesmo tempo. Conta desligada: 1331, mas só para quem acertou a senha. O nome não distingue maiúsculas.
- **R8** A ficha da conta comum não tem privilégios de sistema e tem integridade comum.
- **R9** As contas ficam no registro, em uma chave que só o sistema abre. A lista dela é trocada depois de criada: na criação, somam-se as regras herdadas da raiz, que deixam todos lerem.

### Serviço de entrada
- **R10** Um serviço da sessão zero recebe conta, senha e programa pela porta `Global\entrada`. Se a senha confere, abre a sessão, faz a ficha e começa o programa. Quem pediu ganha só o direito de esperar pelo programa e ver como ele terminou.
- **R11** Pedido cortado ou sem sentido: 87. Programa que não existe: 2. Nome de conta com barra é recusado, porque levaria a outra chave.
- **R12** Um pedido por vez, o que limita quantas senhas se tentam. São até 16 ligações; na seguinte, sai a mais antiga, para que quem fica calado não tranque os outros.

## Interface
Chamadas próprias e provisórias: 106 (nova sessão, sessão de um processo e encerrar uma sessão) e 107 (bytes sorteados).

## Dúvidas abertas
- **A biblioteca de R6 não tem auditoria que tenhamos achado** (buscas de 24/12/2026), e a regra do projeto pede uma. O dono do projeto autorizou o uso assim mesmo em 24/12/2026. Reavaliar na S02. As 12 peças que ela traz são MIT ou Apache-2.0.
- As contas ainda são criadas pelo programa de teste. Criar, mudar a senha e apagar por um administrador depende das funções públicas da trilha A.
- O serviço ainda não começa sozinho com o sistema: falta o gerenciador de serviços (C05).
- Sem o gerador do processador, o sorteio de R6 vem só do contador de ciclos, que é fraco.
- A senha fica na memória do programa depois de conferida; falta apagá-la.
- FAT32 e exFAT não têm permissões, então **os arquivos de um usuário não ficam protegidos do outro**. Isso depende da gravação em NTFS (D07).
- Comportamento das sessões não medido no Windows: só segue a documentação. Nomes com barra depois do prefixo são aceitos aqui, e a documentação diz que não deveriam ser.
- A área de transferência, as janelas e a entrada de cada sessão dependem das partes G.

## Critérios de aceite
- [x] No QEMU, dois usuários ao mesmo tempo: nenhum alcança eventos, porta, memória, processo ou chaves do registro do outro, nem as senhas guardadas (caso `sessoes`).
- [x] No QEMU, sair encerra só os programas daquela sessão.
- [x] O cálculo dá o exemplo da RFC 9106, seção 5.3.
- [x] No QEMU, senha certa aceita; errada, de outra conta, de conta que não existe e de conta desligada, recusadas.
- [x] No QEMU, um serviço de entrada confere a senha e abre a sessão, em vez do programa de teste (caso `sessoes`).
- [ ] Arquivos de um usuário protegidos do outro.
- [ ] Fontes conferidas e spec revisada por uma pessoa.

## Revisão
- [ ] Sem código ou pseudocódigo de terceiros
- [ ] Sem nomes internos não documentados
- [ ] Toda afirmação tem fonte ou experimento
