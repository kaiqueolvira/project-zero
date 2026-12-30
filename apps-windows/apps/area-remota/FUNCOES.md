# Área Remota: funções do original e situação aqui

Equivale à "Conexão de Área de Trabalho Remota" (`mstsc.exe`). A sessão usa o componente do próprio Windows (`mstscax.dll`).

- **feito e testado**: coberto por teste automático ou visto na tela escondida.
- **aceito pelo componente**: o ajuste foi entregue ao componente de verdade, sem conectar.
- **feito, não testado de verdade**: precisa de uma conexão real, que não foi feita.
- **não dá**: fica de fora, com o motivo.

| Função do original | Situação | Observação |
|---|---|---|
| Computador, usuário, conectar | feito, não testado de verdade | Nenhuma conexão foi feita |
| Senha | feito, não testado de verdade | Só na janela do Windows. O app não tem campo de senha |
| Credencial guardada no Windows: avisar e esquecer | feito, não testado de verdade | |
| Abrir, salvar, salvar como, arquivo padrão | leitura e escrita do `.rdp` testadas | Linhas que o app não conhece são mantidas |
| Recentes | feito e testado | |
| Exibição: tamanho, tela cheia, monitores, cores, barra, resolução que acompanha a janela, ajustar imagem | aceito pelo componente; ver não testado de verdade | |
| Som, microfone, teclas do Windows | aceito pelo componente; não testado de verdade | |
| Área de transferência, impressoras, unidades, portas, cartões, câmeras, localização, outros aparelhos | aceito pelo componente; não testado de verdade | |
| Ligar ou desligar o uso de chaves de segurança e Windows Hello na sessão | não dá | O componente do Windows não oferece esse ajuste a outros programas (testado nesta máquina). A linha do arquivo é mantida, e o aviso antes de conectar diz "talvez", porque o padrão do componente não é conhecido |
| Escolher uma câmera ou um aparelho específico | não dá | A escolha que já estiver no arquivo é mantida |
| Experiência: velocidade, itens visuais, cache, reconexão | aceito pelo componente; não testado de verdade | |
| Avançado: conferir o servidor, gateway, sessão de administração, modo público, administração restrita, guarda remota | aceito pelo componente; não testado de verdade | |
| Iniciar um programa | feito, não testado de verdade | |
| Linha de comando: arquivo, `/v`, `/f`, `/w`, `/h`, `/admin`, `/public`, `/multimon`, `/span`, `/prompt`, `/edit`, `/g`, `/restrictedAdmin`, `/remoteGuard` | leitura testada | |
| Observar a sessão de outra pessoa (`/shadow`) | não dá | Não faz parte do componente |
| RemoteApp e conexões da empresa | não dá | O arquivo é recusado com aviso, em vez de abrir errado |
| Conferir a assinatura de um `.rdp` | não dá | Todo arquivo aberto mostra o que ele quer compartilhar antes de conectar |
| Usar a senha gravada em um `.rdp` | não dá | De propósito. A linha é mantida no arquivo |

O app só acessa a rede ao conectar, e só com o computador (e o gateway) que a pessoa escolheu.
