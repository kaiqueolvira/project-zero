# D09 · Drivers no formato do Windows

| Campo | Valor |
|---|---|
| Estado | rascunho; ver os critérios de aceite |
| Analista | sessão assistida por IA, 24/12/2026 |
| Revisor | pendente |
| Exceção da seção 4 usada? | não |
| Depende de | K06, K11 |

## Objetivo
Carregar um arquivo `.sys` de 64 bits, deixar que ele crie um dispositivo e atender os programas que o usam.

## Fora do escopo
- Drivers de aparelhos: Plug and Play, energia, interrupções, DMA e registradores. Os de hoje só conversam com programas.
- WDF, filtros (um driver sobre outro), chamadas adiadas, threads e temporizadores de driver, cancelar um pedido.
- Pedidos que não passam por cópia no kernel (`METHOD_IN_DIRECT`, `METHOD_OUT_DIRECT`, `METHOD_NEITHER` e dispositivos sem `DO_BUFFERED_IO`): "não suportado".
- Conferir a assinatura do driver. O Windows a exige; nós ainda não.

## Fontes
Documentação da Microsoft, acessada em 24/12/2026:

| Página | O que ela dá |
|---|---|
| [PE Format](https://learn.microsoft.com/en-us/windows/win32/debug/pe-format) | O arquivo |
| [`DRIVER_OBJECT`](https://learn.microsoft.com/en-us/windows-hardware/drivers/ddi/wdm/ns-wdm-_driver_object), [`DEVICE_OBJECT`](https://learn.microsoft.com/en-us/windows-hardware/drivers/ddi/wdm/ns-wdm-_device_object), [`IRP`](https://learn.microsoft.com/en-us/windows-hardware/drivers/ddi/wdm/ns-wdm-_irp) e [`IO_STACK_LOCATION`](https://learn.microsoft.com/en-us/windows-hardware/drivers/ddi/wdm/ns-wdm-_io_stack_location) | Campos e ordem deles; as posições seguem das regras da linguagem C |
| [Buffer Descriptions for I/O Control Codes](https://learn.microsoft.com/en-us/windows-hardware/drivers/kernel/buffer-descriptions-for-i-o-control-codes) | Uma área só para entrada e saída, do tamanho da maior |
| [Kernel-mode code signing policy](https://learn.microsoft.com/en-us/windows-hardware/drivers/install/kernel-mode-code-signing-policy--windows-vista-and-later-) | A regra de assinatura do Windows |

Falta achar a página dos pedidos de limpeza e de fechamento (`IRP_MJ_CLEANUP` e `IRP_MJ_CLOSE`): R6 foi escrito de conhecimento prévio.

## Comportamento
- **R1** Só quem tem o privilégio de carregar drivers carrega ou descarrega um.
- **R2** São recusados, sem rodar nada: arquivo que não é driver de x86-64, seção que se grava e se executa, tabela torta, e função importada que não temos. O nome da que falta sai no registro do kernel.
- **R3** O driver recebe o objeto dele e a chave de serviço. Se a entrada devolve erro, tudo é desfeito e o programa recebe esse mesmo código.
- **R4** Cada parte da imagem só tem as permissões de que precisa.
- **R5** Abrir, ler, gravar e controlar chegam ao driver com os dados em uma cópia. O programa recebe de volta os bytes que o driver informou, ou o código de erro dele. Endereço ruim do programa é recusado antes de o driver saber.
- **R6** O driver pode terminar o pedido depois; quem pediu espera. Quando o último handle se vai, o driver recebe a limpeza e, depois de devolver o que segurava, o fechamento. Isso vale também para um programa encerrado no meio.
- **R7** Driver com dispositivo aberto não sai. Ao sair, a memória da imagem é devolvida.

## Limites conhecidos
- Um driver roda como parte do kernel: um defeito nele derruba o sistema. Alguns abusos (terminar o mesmo pedido duas vezes, devolver memória alheia) param com uma mensagem clara.
- Memória que o driver esqueceu de devolver continua ocupada.
- Enquanto um driver roda, nenhum outro programa entra no kernel.

## Critérios de aceite
- [ ] O leitor monta, realoca e liga um driver mínimo, e não cai com nenhum arquivo cortado ou estragado (`comum/src/pe.rs`).
- [ ] No QEMU, um `.sys` compilado por nós é carregado, usado, descarregado, e nada sobra no kernel (`testar.py drivers`).
- [ ] **Um driver de exemplo público funciona.** É o critério da D09, e o nosso driver não serve para ele. Depende de baixar o exemplo da Microsoft e o kit de drivers (WDK), que não está neste PC. Falta a autorização do usuário.
- [ ] O nosso `.sys` carrega no Windows com o mesmo resultado. Depende de administrador e de modo de teste.
- [ ] Spec revisada por uma pessoa.

## Revisão
- [ ] Sem código ou pseudocódigo de terceiros
- [ ] Sem nomes internos não documentados
- [ ] Toda afirmação tem fonte ou experimento
