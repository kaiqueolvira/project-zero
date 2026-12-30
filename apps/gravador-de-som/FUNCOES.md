# Gravador de Som: funções do original e situação aqui

Equivale ao Gravador de Som do Windows 11. Sem rede, telemetria ou IA. O microfone só abre com clique em Gravar ou Ctrl+R com a janela em foco, nunca sozinho.

- **feito e testado**: tem teste automático ou foi conferido no palco, sempre com microfone de mentira (tom e fala gerados por código) e saída de som muda.
- **feito, não testado de verdade**: escrito, mas nunca executado com o aparelho ou o recurso real do Windows, para não gravar nem tocar nada no PC do dono.
- **não dá** / **não feito**: fica de fora, com o motivo.

| Função do original | Situação | Observação |
|---|---|---|
| Gravar, pausar, continuar, parar | feito e testado | A pausa não entra no arquivo |
| Captura do microfone pelo Windows (WASAPI) | feito, não testado de verdade | Nenhum microfone foi aberto |
| Escolher o microfone, com o padrão do Windows | feito e testado com aparelhos falsos | A lista de aparelhos reais não foi testada. O escolhido que sumiu aparece como desligado |
| Medidor de nível | feito e testado | Só durante a gravação; em decibéis |
| Forma de onda ao vivo | feito e testado | |
| Formatos M4A, MP3, WMA, FLAC e WAV | feito e testado | Ao abrir, o app codifica um pedacinho de silêncio em cada um e só oferece os que funcionam |
| Qualidade (melhor, alta, média) | feito e testado | Usa o valor mais próximo que o codificador do Windows aceita. FLAC e WAV guardam o som inteiro |
| Mono ou estéreo | feito e testado | Se o codificador não aceitar mono, o arquivo sai em estéreo |
| Marcar pontos gravando e ouvindo | feito e testado | Ficam nos dados do app, não dentro do arquivo: outro programa não as vê |
| Recuperar gravação interrompida | feito e testado | Grava direto num WAV temporário. Queda do app não perde o que já foi gravado; queda de energia pode perder os últimos 5 s |
| Aviso de disco cheio, antes e durante | feito e testado com espaço simulado | Para e salva quando restam 64 MB além do espaço do arquivo final |
| Microfone removido | feito e testado com aparelho falso | Para e salva o que tem |
| Microfone bloqueado pela privacidade | feito e testado com aparelho falso | Oferece abrir a página do Windows. Também avisa depois de 5 s de silêncio absoluto |
| Gravações longas | memória fixa testada; horas seguidas não testadas de verdade | Acima de 4 GB o WAV vira RF64, que alguns programas não abrem. O cabeçalho foi testado, um arquivo desse tamanho não |
| O PC não dorme durante a gravação | feito, não testado de verdade | |
| Lista com nome, data, duração e tamanho; busca | feito e testado | A busca ignora acentos. Acompanha mudanças feitas por fora |
| Pasta configurável | feito e testado com pasta de teste | Padrão: "Gravações de som" em Documentos, criada só ao gravar ou importar |
| Ouvir, posição, 10 s para trás, 30 s para frente, repetir | feito e testado sem som | |
| Som na saída do Windows | feito, não testado de verdade | Nada foi tocado |
| Volume e sem som | feito, não testado de verdade | |
| Velocidade de 0,5x a 4x sem mudar o tom | feito e testado | Tom e duração medidos nas dez velocidades |
| Forma de onda da gravação, zoom, posição e marcas | feito e testado | Roda do mouse aproxima; Shift+roda anda para o lado |
| Cortar: manter ou remover o trecho | feito e testado | Exato na amostra em WAV e FLAC. MP3, M4A e WMA são codificados de novo, com pequena perda, e o começo pode variar alguns milésimos |
| Salvar cópia ou substituir | feito e testado | Cópia é o padrão. Ao substituir, o original vai para a Lixeira |
| Renomear | feito e testado | Recusa nome repetido ou proibido |
| Exportar em outro formato | feito e testado | No mesmo formato, copia sem perda |
| Importar por diálogo | feito e testado | Copia para a pasta; o original não muda |
| Importar arrastando | feito, não testado de verdade | O palco não simula arrastar arquivos do Explorador |
| Apagar para a Lixeira, com confirmação | feito; Lixeira real não testada de verdade | Em teste vai para uma pasta separada |
| Copiar o arquivo, abrir a pasta, mostrar na pasta | feito, não testado de verdade | |
| Fechar durante a gravação | feito e testado | Pergunta, salva e sai |
| Rótulos para leitor de tela | feito, não testado de verdade | Não foi ouvido com um leitor |
| Compartilhar | não feito | Copie o arquivo e cole onde quiser |
| Apagar ou exportar várias de uma vez | não feito | |
| Ver as marcas gravadas pelo app da Microsoft | não dá | Ela não documenta onde as guarda |

## Atalhos

| Tecla | Faz |
|---|---|
| Ctrl+R | Grava; durante a gravação, para e salva |
| Ctrl+M | Marca |
| Ctrl+P, Espaço | Pausa e continua (gravando ou ouvindo) |
| Setas, com Shift | 5 s para os lados; com Shift, 10 s para trás e 30 s para frente |
| Home, End | Começo e fim |
| Para cima, para baixo | Outra gravação da lista |
| Ctrl+T, F2, Ctrl+E, Ctrl+C, Delete | Cortar, renomear, exportar, copiar o arquivo, apagar |
| Ctrl+O, Ctrl+F, Ctrl+mais, Ctrl+menos | Importar, buscar, zoom |
| Backspace, Esc | Voltar; cancelar o corte |
