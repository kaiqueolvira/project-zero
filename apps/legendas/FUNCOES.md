# Legendas ao Vivo: funções

Referência: Legendas ao Vivo do Windows 11 (24H2/25H2). Tudo local, sem rede. O único modelo de IA é o de português, opcional e desligado por padrão.

"Testado" quer dizer: testes automáticos da lógica e tela conferida no palco com transcrição sintética. Som e microfone nunca foram abertos nos testes.

| Função do original | Situação |
|---|---|
| Faixa sempre à frente, em cima, embaixo ou solta | feito; posições testadas, encaixe reservando espaço (AppBar) não testado de verdade |
| Arrastar e mudar o tamanho quando solta | feito, não testado de verdade |
| Legendar o som do computador | feito, não testado de verdade (captura WASAPI loopback) |
| Incluir o microfone | feito, não testado de verdade (só por clique; começa sempre desligado) |
| Texto parcial que vira definitivo e rola | feito e testado |
| Idioma: escolher entre os reconhecedores instalados | feito e testado |
| Legendar em inglês | feito e testado no reconhecedor real, com voz sintetizada em arquivo: 10 de 10 frases certas (uma escreveu "10:00" no lugar de "ten o'clock") |
| Legendar em português | feito com o modelo local (veja abaixo), com prévia e texto final. Testado com voz sintetizada em arquivo; não testado com o som do computador nem com microfone. O reconhecedor do Windows não serve: em português ele só entende listas de comandos (`LoadDictation` devolve `0x8004503A`) |
| Estilo: tamanho, cor do texto, cor e opacidade do fundo | feito e testado; a opacidade sobre outras janelas não foi vista de verdade |
| Fonte (as famílias do original), efeito do texto (contorno, sombra) e opacidade do texto | feito e testado. O original tem também relevo alto e baixo, que ficaram fora |
| Estilos prontos | feito e testado: cinco. O original deixa criar e nomear estilos; aqui há um só, o que está em uso |
| Salvar o texto em arquivo | não existe no original. Feito e testado (gravação e conteúdo); a janela "Salvar" do Windows não abre no teste. Só por clique, com a hora de cada frase e o filtro de palavrões, se ligado |
| Filtro de palavrões | feito e testado (português e inglês) |
| Pausar e continuar; limpar | feito e testado |
| Atalho global | feito, não testado de verdade. Desligado por padrão, Ctrl+Alt+L, configurável; Win+Ctrl+L é do sistema e é recusado |
| Aparelho de som trocado ou perdido | feito, não testado de verdade (avisa e tenta de novo em 4 s) |
| Tradução das legendas | fora de propósito (nuvem ou IA) |
| Pontuação automática | só em português, com o modelo local. O reconhecedor do Windows não pontua |
| Baixar idiomas ou modelos | fora de propósito (sem rede) |

## Modelo local de português (Whisper small, q5_1)

Opcional e desligado por padrão. É IA, e roda só neste computador: sem rede, sem gravar som nem texto. O app nunca baixa o modelo.

- Arquivo: `modelos\ggml-small-q5_1.bin` ao lado do executável (181 MB). Tamanho e SHA-256 são conferidos antes de abrir. Se faltar ou for outro, a opção aparece indisponível com o motivo.
- Precisa de processador com AVX2. Se houver menos de 500 MB livres, avisa em vez de travar.
- Memória: 310 MB em uso e pico de 383 MB; ao desligar, o programa de medida voltou para 10 a 22 MB. Abre em 0,6 a 1,6 s.
- Medido com voz sintetizada (Maria e Daniel, 48 falas, 540 palavras) em arquivo: 3,7% das palavras erradas em silêncio, 6,7% com ruído de 10 dB, 12,2% com ruído de 5 dB. Com música ao fundo, 3,5%, medido antes do último ajuste no detector de voz. Voz de gente, com microfone de verdade, não foi medida.
- Atraso do fim da fala ao texto: mediana de 3 s com o computador livre; de 6 a 8 s com o processador a 75% de uso por outros programas, com piores casos de 13 a 31 s.
- Silêncio, ruído de sala, tom, música sem voz e barulhos soltos (30 s de cada): nenhuma frase inventada.
- Se o computador não acompanhar por mais de 30 s de fala, o pedaço perdido aparece na faixa como `[faltaram N s]`.

## Privacidade

- O som passa por uma fila na memória, de no máximo 20 segundos, e as legendas ficam na memória (até 4.000 frases) até limpar ou fechar. O app grava sozinho apenas `ajustes.json`, sem nada do que foi ouvido. O texto só vira arquivo quando a pessoa clica em "Salvar o texto…" e escolhe onde.
- A adaptação do reconhecedor é desligada. No primeiro uso, o SAPI do Windows cria sozinho um perfil de fala vazio em `HKCU\Software\Microsoft\Speech`. Não contém áudio nem texto.
