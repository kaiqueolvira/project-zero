# D02 · virtio para máquina virtual

| Campo | Valor |
|---|---|
| Estado | rascunho, etapa K2 implementada; código em `kernel/nucleo/src/virtio.rs` |
| Analista | sessão assistida por IA, 22/12/2026 |
| Revisor | pendente |
| Exceção da seção 4 usada? | não |
| Depende de | D01 |

## Objetivo
Usar disco, rede e vídeo da máquina virtual.

## Fora do escopo da K2
Uso pelos programas (precisa da K06), vários pedidos ao mesmo tempo, troca de modo de vídeo, ponteiro por hardware e a interface antiga (anterior à 1.0).

## Fontes
OASIS Virtual I/O Device (VIRTIO) 1.2: início (3.1), PCI (4.1), filas divididas (2.7), rede (5.1), bloco (5.2) e vídeo (5.7). RFC 826, para o ARP do teste. **Escrita de conhecimento prévio; falta conferir na revisão.**

## Comportamento
- **R1** O dispositivo é reiniciado e só é usado se aceitar a versão 1.
- **R2** Dispositivo que não responde em 2 s dá erro, sem prender o kernel.
- **R3** Disco: leitura e gravação de um setor. Setor fora do disco dá erro.
- **R4** O disco só é gravado se o setor 0 começar com `BASCULANTE DISCO DE TESTE`. Qualquer outro é apenas lido.
- **R5** Rede: envio e recepção de um pacote por vez.
- **R6** Vídeo: uma imagem de 640 x 480 na saída 0.
- Hoje o kernel testa cada dispositivo no início; isso vira interface de driver na K3.

## Critérios de aceite
- [x] Disco: gravação conferida no arquivo, pelo lado de fora (caso `dispositivos`).
- [x] Rede: pacote visto na captura do QEMU e resposta recebida.
- [x] Vídeo: cores conferidas em uma foto da tela.
- [ ] Fontes conferidas e spec revisada por uma pessoa.

## Revisão
- [ ] Sem código ou pseudocódigo de terceiros
- [ ] Sem nomes internos não documentados
- [ ] Toda afirmação tem fonte ou experimento
