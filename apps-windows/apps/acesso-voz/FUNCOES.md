# Acesso de Voz: funções

Referência: Acesso por voz do Windows 11 (24H2/25H2). Tudo local, sem rede. O único modelo de IA é o do ditado livre, opcional e desligado por padrão.
Reconhecedor: `MS-1046-110-WINMO-DNN` (Microsoft, pt-BR, já instalado no Windows), por SAPI 5 no próprio processo, com gramática de comandos.

"Testado" quer dizer: interpretador e gramática com testes automáticos, e a tela conferida no palco com frases sintéticas. As ações no Windows (mouse, teclas, janelas) nunca foram executadas de verdade, porque os testes não podem mexer no PC.

| Função do original | Situação |
|---|---|
| Barra no topo com microfone, estado e o que foi ouvido | feito e testado |
| Encaixar a barra reservando o espaço da tela | feito, não testado de verdade (AppBar muda a área de trabalho) |
| Ligar o microfone | feito, não testado de verdade (só por clique; nunca abre sozinho) |
| "Acordar", "dormir", "desligar o microfone" | feito e testado |
| Modos padrão, comando e ditado | feito e testado |
| Reconhecer comandos em português | feito e testado no reconhecedor real, com a gramática inteira e voz sintetizada em arquivo (Maria e Daniel): 54 de 56 comandos certos, 2 recusados por pouca certeza, nenhum trocado; atraso típico de 0,7 s |
| Não agir com conversa perto do microfone | feito e testado: 0 disparos em 18 frases de conversa. Além da certeza, o comando precisa cobrir 75% da fala |
| Abrir app pelo nome | feito, não testado de verdade |
| Mudar, fechar, minimizar, maximizar, restaurar janela | feito, não testado de verdade |
| Mostrar área de trabalho; listar janelas e escolher por número | feito, não testado de verdade |
| Clicar no item pelo nome (simples, duplo, direito) | feito, não testado de verdade |
| Nome repetido na janela: mostra números só nesses itens | feito, não testado de verdade |
| "Mostrar números" e clicar pelo número | desenho e escolha testados; clique não testado de verdade |
| "Mostrar grade" dividindo a tela, com volta | desenho e escolha testados; clique não testado de verdade |
| Mover o mouse em pixels; marcar e arrastar | feito, não testado de verdade |
| Rolar, rolar N vezes, rolar até "parar" | feito, não testado de verdade |
| Teclas e atalhos, com repetição | feito, não testado de verdade |
| Letras, maiúsculas, números, espaço, pontuação, nova linha e parágrafo (também no modo ditado, para soletrar) | feito, não testado de verdade |
| Selecionar, apagar, ir para início e fim | feito, não testado de verdade |
| Selecionar, apagar ou corrigir uma palavra do campo | feito, não testado de verdade (depende de o programa expor o texto) |
| Correção com opções numeradas | feito: opções de maiúsculas, "apagar para dizer de novo" e, no ditado livre, outras formas que o modelo ouviu da mesma fala. Não testado com microfone nem escrevendo em outros programas |
| Negrito, itálico, sublinhado, maiúsculas, minúsculas, iniciais | feito, não testado de verdade (usa os atalhos do Office em português no Office) |
| Copiar, recortar, colar, desfazer, refazer | feito, não testado de verdade |
| Comandos próprios: texto, teclas, abrir arquivo ou site, espera, em sequência | editor testado; execução não testada de verdade |
| Lista de comandos com busca; guia inicial; testar frase sem executar | feito e testado |
| Confiança mínima por risco; fechar e apagar pedem mais | feito e testado |
| Ditado de texto livre em português | feito com o modelo local (veja abaixo). Decisão entre comando e texto testada com os reconhecedores de verdade; escrever em outros programas não foi testado de verdade |
| Vocabulário próprio para o ditado e trocas ("quando ouvir X, escreva Y") | feito, com testes automáticos da lista e das trocas; o ganho com voz de gente não foi medido |
| Usar na tela de bloqueio e de entrada do Windows | não dá (exige assinatura e registro como tecnologia assistiva) |
| Controlar janelas abertas como administrador | não dá sem rodar como administrador (o Windows bloqueia) |
| Comandos em linguagem natural do Copilot+ | fora de propósito (IA generativa) |
| Outros idiomas | fora: os comandos são só em português |

## Modelo local de português (Whisper small, q5_1)

Opcional e desligado por padrão. É IA, e roda só neste computador: sem rede, sem gravar som nem texto. O app nunca baixa o modelo.

- Arquivo: `modelos\ggml-small-q5_1.bin` ao lado do executável (181 MB). Tamanho e SHA-256 são conferidos antes de abrir. Se faltar ou for outro, a opção aparece indisponível com o motivo.
- Precisa de processador com AVX2. Se houver menos de 500 MB livres, avisa em vez de travar.
- Memória: 310 MB em uso e pico de 383 MB; ao desligar, o programa de medida voltou para 10 a 22 MB. Abre em 0,6 a 1,6 s.
- Medido com voz sintetizada (Maria e Daniel, 48 falas, 540 palavras) em arquivo: 3,7% das palavras erradas em silêncio, 6,7% com ruído de 10 dB, 12,2% com ruído de 5 dB. Com música ao fundo, 3,5%, medido antes do último ajuste no detector de voz. Voz de gente, com microfone de verdade, não foi medida.
- Atraso do fim da fala ao texto: mediana de 3 s com o computador livre; de 6 a 8 s com o processador a 75% de uso por outros programas, com piores casos de 13 a 31 s.
- Silêncio, ruído de sala, tom, música sem voz e barulhos soltos (30 s de cada): nenhuma frase inventada.

### Como o ditado convive com os comandos

- O mesmo som vai para os dois reconhecedores. Uma fala só é comando se o comando ocupar pelo menos 70% dela e passar pela certeza de sempre; senão é texto. O texto do modelo nunca passa pelo interpretador de comandos.
- Medido com os dois reconhecedores de verdade e 16 falas sintetizadas: 15 com o destino certo e nenhuma frase executada como comando. O erro foi para o lado seguro: "apagar palavra anterior" veio com pouca certeza e foi escrito como texto.
- Uma fala que é, sozinha, igual a um comando ("dormir") é tratada como comando.
- No ditado livre valem só: trocar de modo, dormir, desligar o microfone, pontuação, letras, "digitar número", desfazer, apagar letra ou palavra anterior e os seus comandos que apenas escrevem.
- Tudo sai na ordem em que foi dito. Só "desligar o microfone" não espera.
- Quebra de linha e outros controles vindos do modelo viram espaço: o ditado nunca aperta Enter.
- Só escreve em caixa de texto ou documento que o programa declare como não sendo senha e aceitando texto. Recusa senha, janela de comandos (Terminal, console, terminal do VS Code, PuTTY) e o que não der para confirmar, como uma célula do Excel fora da edição ou uma área de trabalho remota. Se o foco mudar de campo antes de o texto ficar pronto, não escreve.

## Privacidade

- O som passa só pela memória. O app grava apenas `dados.json`: seus comandos próprios e o ajuste de certeza.
- A adaptação do reconhecedor é desligada. Na primeira vez que o microfone liga, o SAPI do Windows cria sozinho um perfil de fala vazio em `HKCU\Software\Microsoft\Speech`. Não contém áudio nem texto.
- Campo de senha: o conteúdo nunca é lido.
