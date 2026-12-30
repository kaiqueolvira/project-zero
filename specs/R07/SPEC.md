# R07 · Wi-Fi e Bluetooth

| Campo | Valor |
|---|---|
| Estado | só plano; **nenhum código** |
| Analista | sessão assistida por IA, 24/12/2026 |
| Revisor | pendente |
| Exceção da seção 4 usada? | não |
| Depende de | D04, D09, R01 |

## Objetivo
Entrar em uma rede Wi-Fi com WPA3 e usar um teclado Bluetooth.

## Por que não há código
O critério pede um rádio, um ponto de acesso e um teclado reais, e o QEMU instalado não imita nenhum dos três. Além do rádio, falta quase sempre o programa interno do chip, que é do fabricante: ler a licença dele e decidir se pode ser usado vem **antes** de escolher o chip.

## Wi-Fi
Fontes: IEEE 802.11 (quadros, entrada na rede, SAE) e a especificação WPA3 da Wi-Fi Alliance. A troca de chaves pede curva elíptica P-256, HMAC-SHA-256 e AES, com CCMP para os dados e a proteção dos quadros de controle, que o WPA3 exige.

1. Um chip com documentação pública ou licença aberta, em USB (já há xHCI, da D04), para poder ser trocado de um PC para outro.
2. Procurar redes e mostrar a lista.
3. Entrar em rede aberta, e a pilha da R01 funcionar por ela.
4. WPA3 com senha, com renovação de chaves e recusa de ponto de acesso falso.

## Bluetooth
Fontes: Bluetooth Core Specification (HCI sobre USB, L2CAP, segurança) e os perfis HID e HID over GATT.

1. Falar com o adaptador USB pelos comandos padronizados, que são os mesmos em todo fabricante.
2. Procurar aparelhos e parear com confirmação de número.
3. Teclado: as teclas entram pela mesma fila do teclado USB.

## O que dá para provar sem os aparelhos
- As contas de segurança, contra os exemplos publicados nas próprias normas.
- A troca de mensagens do WPA3 e do pareamento, contra um par escrito por nós. Isso só mostra que concordamos com nós mesmos.

Nada disso basta para marcar a R07.

## Decisões que faltam, do usuário
- Qual adaptador Wi-Fi USB e qual Bluetooth comprar ou emprestar.
- Se um programa interno do fabricante, sem código aberto, pode acompanhar o sistema.

## Critérios de aceite
- [ ] Conecta em um ponto de acesso WPA3 real e abre uma página. **Depende dos aparelhos.**
- [ ] Pareia um teclado Bluetooth real e escreve com ele. **Depende dos aparelhos.**
- [ ] Senha errada e aparelho fora de alcance dão erro claro, sem travar.
- [ ] Spec revisada por uma pessoa.

## Revisão
- [ ] Sem código ou pseudocódigo de terceiros
- [ ] Sem nomes internos não documentados
- [ ] Toda afirmação tem fonte ou experimento
