# R03 · DNS, DHCP e configuração

| Campo | Valor |
|---|---|
| Estado | rascunho; código em `kernel/comum/src/rede/{dhcp,dns,mod}.rs` |
| Analista | sessão assistida por IA, 24/12/2026 |
| Revisor | pendente |
| Exceção da seção 4 usada? | não |
| Depende de | R01 |

## Objetivo
Ligado o cabo, o computador ganha endereços, caminho e servidores de nomes sozinho, e os programas acham outros computadores pelo nome.

## Fora do escopo
Telas e comandos de configuração. DHCPv6. Nomes da rede local (mDNS, LLMNR, NetBIOS), arquivo `hosts`, nomes com acento, DNSSEC e DNS cifrado. Guardar no registro o que foi configurado à mão.

## Fontes
RFCs 2131 e 2132 (DHCP), 3927 (endereço automático), 5227 (conflito), 4861, 4862 e 8106 (anúncios de roteador), 1035, 3596, 5452, 6891 e 7766 (DNS). **Escrito de conhecimento prévio dessas fontes; falta conferir seção por seção na revisão.**

## Comportamento
- **R1** Com o cabo, pede um endereço IPv4 e confere se ninguém o usa antes de usá-lo. Se alguém usa, recusa-o e pede outro.
- **R2** Renova na metade do prazo. Se o prazo acaba sem resposta, para de usar o endereço, e as conexões dele caem.
- **R3** Sem servidor, usa um endereço `169.254.x.y` e tenta de novo a cada minuto.
- **R4** Em IPv6, usa um endereço da ligação e um para cada rede anunciada. Nenhum revela o número da placa.
- **R5** Sem cabo, tudo some; quando ele volta, configura de novo.
- **R6** Um nome dá os endereços IPv4 e IPv6, primeiro os que se alcançam. Segue apelidos, repete a pergunta a outros servidores e usa TCP quando a resposta não cabe.
- **R7** Erros: 11001 o nome não existe, 11002 ninguém respondeu, 11004 existe, mas sem endereço.
- **R8** Lembra as respostas pelo prazo que elas trazem, e esquece tudo quando a rede muda.
- **R9** `localhost` e endereços escritos por extenso não geram perguntas.

## Dúvidas abertas
- Os tempos entre tentativas não foram comparados com os do Windows.
- A ordem de R6 é mais simples que a da RFC 6724.
- O nome sem pontos ganha o sufixo dado pelo DHCP; o Windows tem mais regras, não medidas.

## Critérios de aceite
- [x] Ligado o cabo, o programa ganha endereço, acha o caminho e baixa uma página sem configurar nada; tirado e ligado de novo, volta a funcionar (`testar.py rede`, com três placas).
- [x] Endereços dados pelo Linux e pelos anúncios dele, nome com IPv4 e IPv6, resposta grande por TCP, nome que não existe e nome sem endereço, também com 3% de perda (`testar.py rede_linux`).
- [x] Endereço em uso recusado, prazo, falta de servidor e guarda de nomes, em computadores simulados (`cargo test -p basculante-comum --test rede`).
- [ ] Rede doméstica de verdade, com acesso à internet. **Nunca testado.**
- [ ] Fontes conferidas e spec revisada por uma pessoa.

## Revisão
- [ ] Sem código ou pseudocódigo de terceiros
- [ ] Sem nomes internos não documentados
- [ ] Toda afirmação tem fonte ou experimento
