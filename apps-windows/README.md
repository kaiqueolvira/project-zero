# Apps Limpos

Versões em Rust dos apps básicos do Windows 11, com o visual **Maktub**, **sem telemetria**. A rede só é
usada por quatro apps:

- **Clima:** pede a previsão ao Open-Meteo, com o nome que você digitou e a posição da cidade que você escolheu.
- **Notícias:** baixa os feeds dos sites que você deixou ligados, depois que você manda baixar a primeira vez.
- **Área Remota:** só ao conectar. **Media Player:** só ao transmitir para um aparelho da sua casa.

Clima e Notícias só fazem isso abertos (na hora e a cada meia hora), sempre por HTTPS, sem cookies,
conta nem identificador. Como em qualquer site, o servidor vê o endereço de internet da sua casa.

| App | Crate | O que cobre |
|---|---|---|
| Bloco de Notas | `bloco-de-notas` | [funções](apps/bloco-de-notas/FUNCOES.md) |
| Calculadora | `calculadora` | [funções](apps/calculadora/FUNCOES.md) |
| Relógio | `relogio` | [funções](apps/relogio/FUNCOES.md) |
| Câmera | `camera` | [funções](apps/camera/FUNCOES.md) |
| Ferramenta de Captura | `captura` | [funções](apps/captura/FUNCOES.md) |
| Media Player | `media-player` | [funções](apps/media-player/FUNCOES.md) |
| Notas Autoadesivas | `notas-adesivas` | [funções](apps/notas-adesivas/FUNCOES.md) |
| Lupa | `lupa` | [funções](apps/lupa/FUNCOES.md) |
| Narrador | `narrador` | [funções](apps/narrador/FUNCOES.md) |
| Teclado Virtual | `teclado-virtual` | [funções](apps/teclado-virtual/FUNCOES.md) |
| Acesso de Voz | `acesso-voz` | [funções](apps/acesso-voz/FUNCOES.md) |
| Legendas ao Vivo | `legendas` | [funções](apps/legendas/FUNCOES.md) |
| Paint | `paint` | [funções](apps/paint/FUNCOES.md) |
| Executar | `executar` | [funções](apps/executar/FUNCOES.md) |
| Segurança do Windows | `seguranca` | [funções](apps/seguranca/FUNCOES.md) |
| Firewall | `firewall` | [funções](apps/firewall/FUNCOES.md) |
| Área Remota | `area-remota` | [funções](apps/area-remota/FUNCOES.md) |
| Fotos | `fotos` | [funções](apps/fotos/FUNCOES.md) |
| Gravador de Som | `gravador-de-som` | [funções](apps/gravador-de-som/FUNCOES.md) |
| Clima | `clima` | [funções](apps/clima/FUNCOES.md) |
| Notícias | `noticias` | [funções](apps/noticias/FUNCOES.md) |
| Game Bar | `game-bar` | [funções](apps/game-bar/FUNCOES.md) |
| Mapa de Caracteres | `mapa-caracteres` | [funções](apps/mapa-caracteres/FUNCOES.md) |
| WordPad | `wordpad` | [funções](apps/wordpad/FUNCOES.md) |
| Leitor de PDF | `leitor-pdf` | [funções](apps/leitor-pdf/FUNCOES.md) |
| Scanner | `scanner` | [funções](apps/scanner/FUNCOES.md) |
| Gravador de Passos | `gravador-de-passos` | [funções](apps/gravador-de-passos/FUNCOES.md) |
| Tela sem Fio | `tela-sem-fio` | [funções](apps/tela-sem-fio/FUNCOES.md) |

Cada `FUNCOES.md` diz o que o app faz, o que ficou de fora e por quê.
Segurança e Firewall são painéis: quem protege o computador continua sendo o Defender e o firewall
do próprio Windows.

## Compilar e instalar

```powershell
cargo build --release --workspace -j 4
powershell -ExecutionPolicy Bypass -File .\tools\instalar.ps1
```

Vai para `%LOCALAPPDATA%\Programs\AppsLimpos`, com atalhos no Menu Iniciar. `-So clima,fotos` instala só
esses, sem fechar os outros. `-Remover` desfaz (os dados ficam). `tools\conferir-instalacao.ps1` mostra o que está instalado.

### Modelo de fala (não está no repositório)

`assets/modelos/ggml-small-q5_1.bin` (Whisper small, 190.085.487 bytes) passa do limite de tamanho do GitHub.
Sem ele tudo compila, mas o ditado livre do Acesso de Voz e o português das Legendas ficam sem modelo.
Ponha o arquivo nessa pasta antes de instalar e confira o SHA-256:
`ae85e4a935d7a567bd102fe55afc16bb595bdb618e11b2fc7591bc08120411bb`

## Convenções (para quem for mexer no código)

- **Interface:** [Slint](https://slint.dev). O `build.rs` de cada app inclui `fluent/ui`; a `.slint`
  importa os componentes de `mk.slint` (`Mk` tem as cores e medidas, `Ph` os ícones Phosphor) e
  exporta o que o Rust precisa. No `main`: `fluent::maktub!(ui)` e depois `fluent::run`.
- **Tema:** paleta, cor principal e fundo vivo são um só para todos os apps (`fluent/src/tema.rs`,
  tela `MkTema`).
- **Não ponha `opacity` na raiz de um componente comum:** o Slint copia o componente inteiro a cada
  uso, e o código gerado e a memória do compilador disparam. Ponha no elemento de dentro.
- **Diálogos:** `MkDialogo` leva o foco para si, Esc cancela e Enter confirma, menos com
  `perigo: true`. Em `fechou`, devolva o foco a quem ouve os atalhos do app.
- **Dados:** só em `fluent::data_dir("<app>")` → `%APPDATA%\AppsLimpos\<app>`.
- **Rede:** só pela crate `rede` (WinHTTP do Windows: HTTPS, sem cookies, com limite de tamanho e de
  tempo), usada só por Clima e Notícias. O que chega é dado não confiável: sem DTD nem entidade externa
  no XML, HTML vira texto puro, link só http/https. Em teste, `REDE_TESTE_PASTA` responde no lugar da
  internet. Nenhuma crate de HTTP; confira com
  `cargo tree -p <crate> | Select-String "hyper|reqwest|ureq|tungstenite"`.
- **Mudanças de segurança** (Segurança e Firewall): o app nunca roda como administrador. Ele abre
  uma cópia de si mesmo com o aviso do Windows para **uma** ação de uma lista fechada, conferida de
  novo do lado elevado.
- **Idioma:** textos da interface em português do Brasil.

## Testar sem nada aparecer na tela

`palco` abre o app numa área de trabalho escondida, manda cliques e teclas só para ele e fotografa
só a janela dele. Com `APPS_TESTE` ligado, nenhum app muda o sistema.

```powershell
target\palco\release\palco.exe --exe target\debug\paint.exe --dados C:\temp\p --passos "espera:3; foto:C:\temp\a.png; fechar"
```

`MK_PALETA`, `MK_PRINCIPAL` e `MK_FUNDO` trocam o tema só nessa execução.

## Janelas de administrador

A opção de compilação `APPS_UIACCESS`, desligada, está explicada em [UIACCESS.md](UIACCESS.md).

## Ícones

`tools/glifos_maktub.py`, `tools/glifos_novos.py`, `tools/glifos_terceira.py` e `tools/glifos_quarta.py` desenham as peças; `tools/aplicar_maktub.py`
aplica o estilo 3D (sem ornamento) e `tools/icones.py --exportar [app ...]` gera os `.png` e `.ico`.
O `build-support` embute o `.ico` no executável.
