# D10 · Placa de vídeo real

| Campo | Valor |
|---|---|
| Estado | só plano; **nenhum código** |
| Analista | sessão assistida por IA, 24/12/2026 |
| Revisor | pendente |
| Exceção da seção 4 usada? | não |
| Depende de | D09, G05 |

## Objetivo
A área de trabalho desenhada pela placa de vídeo de um computador real.

## Por que não há código
O critério é uma placa real. O QEMU não imita nenhuma placa Intel, AMD ou NVIDIA com aceleração, e o que ele tem (`virtio-gpu`) já é usado pela D02 sem aceleração. Escrever um driver sem poder rodá-lo daria uma peça que parece pronta e não é.

## Dois caminhos, e a decisão que falta
| Caminho | A favor | Contra |
|---|---|---|
| Usar o driver do fabricante feito para o Windows | Serve a qualquer placa | Pede quase toda a interface de vídeo do kernel do Windows, muito maior que a D09, e um driver assinado que não podemos distribuir |
| Escrever um driver nosso para uma família de placas | Tamanho conhecido, código nosso | Só serve a ela, e exige manual público |

**Proposta:** começar por vídeo integrado Intel, porque a Intel publica os manuais dos registradores ("Programmer's Reference Manuals") e é o que há no computador do projeto. Os manuais da geração exata precisam ser achados antes de começar.

## Etapas
1. Reconhecer a placa no PCI e ler a memória e os modos dela, sem mudar nada.
2. Trocar o modo da tela e mostrar uma imagem nossa, com volta à tela do firmware se falhar.
3. Memória de vídeo: tabela de páginas da placa e cópia feita por ela.
4. Fila de comandos, com aviso de fim e recuperação quando ela trava.
5. Desenho: preencher, copiar e misturar, comparados ponto a ponto com o que a G05 desenha no processador.

## O que dá para provar sem a placa
A montagem dos comandos e das tabelas, byte a byte contra os exemplos do manual, e a comparação de imagens da etapa 5. Isso não basta para marcar a D10.

## Critérios de aceite
- [ ] Área de trabalho acelerada em uma placa real. **Depende de iniciar o Basculante em um PC real, com alguém olhando a tela.**
- [ ] Nenhuma placa fica sem imagem depois de uma falha: a tela do firmware volta.
- [ ] Spec revisada por uma pessoa.

## Revisão
- [ ] Sem código ou pseudocódigo de terceiros
- [ ] Sem nomes internos não documentados
- [ ] Toda afirmação tem fonte ou experimento
