# B03 · Boot assinado

| Campo | Valor |
|---|---|
| Estado | rascunho; ver os critérios de aceite |
| Analista | sessão assistida por IA, 24/12/2026 |
| Revisor | pendente |
| Exceção da seção 4 usada? | não |
| Depende de | B01 |

## Objetivo
Com o Secure Boot ligado e uma chave do dono, o computador só inicia o que o dono assinou: o boot, a configuração, o kernel e os programas do início.

## Fora do escopo
- **Medir no TPM.** Falta fazer: o QEMU instalado neste Windows não oferece TPM.
- Assinatura da Microsoft, que faria o boot funcionar sem trocar a chave do firmware. Exige pedido e contrato.
- Guardar e trocar chaves, revogar um arquivo assinado, impedir a volta a uma versão antiga (que continua assinada).

## Fontes
- UEFI 2.10: seção 8.2 (variáveis com assinatura) e capítulo 32 (Secure Boot, `PK`, `KEK`, `db`).
- "Windows Authenticode Portable Executable Signature Format", da Microsoft, e RFC 2315.
- RFC 8017, seção 8.2.2, e FIPS 180-4.

## Comportamento
- **R1** São duas chaves RSA de 2048 bits. A do firmware assina o arquivo do boot. A do boot fica dentro dele e assina o resto. As partes particulares nunca vão para o disco do sistema.
- **R2** Se o firmware está no modo de configuração e há `\bascula\dono.var`, o boot oferece gravar a chave. Só grava se a pessoa apertar S; em 10 segundos segue sem gravar. A ordem é `db`, `KEK` e `PK`, e depois o computador reinicia.
- **R3** Com a chave no firmware, é ele que recusa um boot sem assinatura ou mudado.
- **R4** Um boot com chave só usa configuração, kernel e módulo que tenham ao lado um arquivo `.sig` certo. Sem ele ou com ele errado, para e diz por quê, antes de rodar qualquer coisa.
- **R5** A assinatura inclui o caminho do arquivo: trocar um arquivo assinado por outro, também assinado, não passa.
- **R6** Um boot feito sem chave funciona como antes e diz na tela que não confere os arquivos.

## Limites conhecidos
- O texto de `dono.var` não é conferido pelo boot; quem decide é a pessoa que aperta S.
- As ferramentas usam o `openssl` para as contas com a chave particular. O sistema só confere.

## Critérios de aceite
- [ ] Resumo e assinatura conferidos com uma amostra feita pelo `openssl`, e recusados com qualquer mudança (`comum/src/assinatura.rs`).
- [ ] No QEMU, com firmware de Secure Boot: a chave é gravada, o boot certo inicia, e são recusados o boot sem assinatura ou mudado e o kernel, a configuração e o módulo mudados, trocados ou sem assinatura (`testar.py assinado`).
- [ ] Medição no TPM. **Depende de um QEMU com TPM ou de um PC real.**
- [ ] Um PC real com a chave do dono. **Depende do usuário.**
- [ ] Spec revisada por uma pessoa.

## Revisão
- [ ] Sem código ou pseudocódigo de terceiros
- [ ] Sem nomes internos não documentados
- [ ] Toda afirmação tem fonte ou experimento
