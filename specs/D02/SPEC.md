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
Troca de modo de vídeo, ponteiro por hardware e a interface antiga (anterior à 1.0).

## Fontes
OASIS Virtual I/O Device (VIRTIO) 1.2: início (3.1), PCI (4.1), filas divididas (2.7), rede (5.1), bloco (5.2) e vídeo (5.7). RFC 826, para o ARP do teste. **Escrita de conhecimento prévio; falta conferir na revisão.**

## Comportamento
- **R1** O dispositivo é reiniciado e só é usado se aceitar a versão 1.
- **R2** Dispositivo que não responde em 2 s dá erro, sem prender o kernel.
- **R3** Disco: leitura e gravação de setores. Setor fora do disco dá erro.
- **R7** Até 16 pedidos de disco ficam em andamento ao mesmo tempo, ou menos se a fila do aparelho for menor. Ele os termina em qualquer ordem. O cache de arquivos junta em um só envio os trechos que não são seguidos.
- **R8** Se um pedido do grupo falha, os que já estavam no disco são esperados, o resto não é enviado e o erro volta a quem pediu. Na gravação, tudo o que era do grupo continua à espera de nova tentativa.
- **R9** Os outros tipos de disco (NVMe, SATA, USB) seguem com um pedido por vez.
- **R4** O disco só é gravado se o setor 0 começar com `BASCULANTE DISCO DE TESTE`. Qualquer outro é apenas lido.
- **R5** Rede: envio e recepção de um pacote por vez.
- **R6** Vídeo: uma imagem de 640 x 480 na saída 0.
- Hoje o kernel testa cada dispositivo no início; isso vira interface de driver na K3.

## Critérios de aceite
- [ ] Disco: gravação conferida no arquivo, pelo lado de fora (caso `dispositivos`). Passava com um pedido por vez; **falta repetir**.
- [ ] R7 e R8 no QEMU, com erro no meio de um grupo (caso `varios`). A primeira execução parou em um erro do programa de prova, já corrigido. **Falta rodar.**
- [x] Rede: pacote visto na captura do QEMU e resposta recebida.
- [ ] Vídeo: cores conferidas em uma foto da tela (caso `dispositivos`). **Falta repetir.**
- [ ] Fontes conferidas e spec revisada por uma pessoa.

## Revisão
- [ ] Sem código ou pseudocódigo de terceiros
- [ ] Sem nomes internos não documentados
- [ ] Toda afirmação tem fonte ou experimento
