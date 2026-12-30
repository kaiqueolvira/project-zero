# Notas Autoadesivas: funções do original e situação aqui

- **testado**: coberto por teste automático com dados inventados, ou usado na área de trabalho escondida.
- **feito, não testado de verdade**: está escrito, mas o teste não pode exercitar, com o motivo.
- **não dá** / **não feito**: fica de fora, com o motivo.

| Função do original | Situação | Observação |
|---|---|---|
| Notas em janelas próprias, cores, lista e busca | testado | A busca ignora acento e inclui a descrição da imagem |
| Negrito, itálico, sublinhado, tachado, lista | testado | |
| Imagens: adicionar, ver, descrever, salvar e remover | testado na tela escondida; o seletor de arquivos do Windows não foi aberto | |
| Reconhecer telefone, e-mail, link e data | testado | Feito no computador. Nada abre sem clique |
| Sempre à frente, por nota | feito, não testado de verdade | |
| Reabrir as notas que estavam abertas | testado | |
| Abrir junto com o Windows | feito, não testado de verdade | O teste não muda o registro |
| Desfazer a exclusão | testado | Enquanto o app estiver aberto |
| Trazer as notas do aplicativo da Microsoft (plum.sqlite e .snt) | testado com arquivos inventados | Só lê, sobre uma cópia. As notas do dono não foram tocadas |
| Exportar e importar cópia de segurança | testado | |
| Sincronizar com a conta Microsoft, Outlook e celular | não dá | Precisa de conta e internet |
| Escrita com caneta | não feito | |
