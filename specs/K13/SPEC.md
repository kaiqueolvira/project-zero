# K13 · Máquinas virtuais

| Campo | Valor |
|---|---|
| Estado | rascunho; ver os critérios de aceite |
| Analista | sessão assistida por IA, 24/12/2026 |
| Revisor | pendente |
| Exceção da seção 4 usada? | não |
| Depende de | K03 |

## Objetivo
Um programa cria uma máquina virtual mínima, dá memória a ela e a roda sem que ela alcance o resto do computador.

## Fora do escopo
- **Processadores Intel.** O recurso deles (VMX) é outro, e o QEMU sem aceleração não o imita, então não haveria como provar. O computador em que isto foi feito é Intel: nele, criar uma máquina responde "não suportado".
- Isolar partes do próprio sistema com o mesmo recurso (o que o Windows chama de VBS). A tarefa "isolamento" da K13 fica só com o isolamento entre a máquina e o resto.
- Dispositivos imitados, controlador de interrupções da máquina e registradores de depuração. Quem cria a máquina imita o que ela precisar.
- Ser igual à Windows Hypervisor Platform. Só os números dos motivos de parada são os dela; as funções ficam para a camada de cima.

## Fontes
- "AMD64 Architecture Programmer's Manual", volume 2, capítulo 15 e apêndices B e C (publicação da AMD).
- [`WHvRunVirtualProcessor`](https://learn.microsoft.com/en-us/virtualization/api/hypervisor-platform/funcs/whvrunvirtualprocessor), acessada em 24/12/2026: motivos de parada e seus números. O nosso 0x1005 (a máquina chamou quem a criou) **não está nessa página**; falta a fonte dele, ou trocar o número.

## Comportamento
- **R1** Criar exige processador AMD com SVM e tabela dupla de páginas, sem trava do firmware. Sem isso, o erro é "não suportado".
- **R2** Só o processo que criou a máquina a usa. Ela acaba com o último handle ou com o processo.
- **R3** A memória da máquina é um trecho da memória do programa, com permissão de ler, gravar e executar. O que não foi dado, foi tirado ou não é permitido para a máquina com o endereço e o tipo de acesso.
- **R4** Se o programa solta ou protege a memória que deu, a máquina também a perde na mesma hora.
- **R5** Toda porta e todo registrador de modelo fora dos que são dela param a máquina e são entregues ao programa.
- **R6** O que ela não pode usar (o próprio SVM, por exemplo) vira falha dentro dela, e o processador que ela vê não anuncia o recurso.
- **R7** O programa lê e muda os registradores com a máquina parada, entrega interrupções e exceções e cancela uma execução. Cancelar antes de rodar vale para a próxima vez.
- **R8** Uma máquina em laço não segura o computador: as interrupções de fora continuam a ser atendidas, e a thread dela perde a vez como outra qualquer.
- **R9** Três falhas seguidas ou um estado impossível param só a máquina.

## Dúvidas abertas
- Comportamento em um processador AMD real. O QEMU imita o recurso, e um erro que ele não mostra só aparece lá.

## Critérios de aceite
- [ ] Contas dos registradores, trechos e motivos de parada (`comum/src/maquina.rs`).
- [ ] No QEMU, uma máquina parte do modo de 16 bits, chega ao de 64, escreve um texto, recebe interrupções e devolve tudo ao fim (`testar.py virtuais`).
- [ ] O mesmo em um PC com processador AMD. **Depende de um computador que não temos.**
- [ ] Spec revisada por uma pessoa.

## Revisão
- [ ] Sem código ou pseudocódigo de terceiros
- [ ] Sem nomes internos não documentados
- [ ] Toda afirmação tem fonte ou experimento
