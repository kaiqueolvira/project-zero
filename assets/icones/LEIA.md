# Ícones do SuperOffice

Direção escolhida pelo dono: **B · Objeto em camadas**. Não há placa: a forma do objeto é o ícone. São peças cheias
sobrepostas, com luz de cima, feitas com a skill `maktub-app-icon` (`--style object`).

## Arquivos

Cada pasta `<id>/` (24 apps e `superoffice`) tem:

- `glifo.svg`: o desenho em camadas, sem luz. É a fonte da pele, não o ícone pronto.
- `icone.svg`: o ícone pronto, 1024, sem fonte nem arquivo externo. Usa filtros e máscaras de SVG; se o
  desenhista de SVG do programa não tiver isso, use os PNGs.
- `256.png`, `64.png`, `48.png`, `32.png`, `16.png`: fundo transparente. Em 32 e 16 o desenho é maior e sem sombra no chão.
- `app.ico`: os cinco tamanhos juntos, para o Windows.

`folha.png` mostra todos em tamanho real, no claro e no escuro.

## Cores

A cor é a do app na interface; o ícone usa tons mais claros e escuros dela, e quase todos têm uma peça de destaque âmbar.

| id | cor | antes |
|---|---|---|
| `superoffice` | #2f5fe0 | novo |
| `dados` | #0f6c5c | igual |
| `bi` | #8a6100 | igual |
| `apps` | #6a2c91 | igual |
| `fluxos` | #0b5cad | igual |
| `agentes` | #0a6b74 | igual |
| `texto` | #185abd | igual |
| `planilha` | #107c41 | igual |
| `slides` | #c43e1c | igual |
| `banco` | #8a2846 | #a4373a |
| `publicador` | #557a00 | #077568 |
| `diagramas` | #3955a3 | igual |
| `agenda` | #0f6cbd | igual |
| `arquivos` | #0a7896 | #0f6cbd |
| `notas` | #b05a00 | #6b4fa0 |
| `tarefas` | #3b5bdb | igual |
| `planos` | #31752f | igual |
| `assistente` | #6b4fd8 | igual |
| `listas` | #c62828 | #a4262c |
| `quadro` | #4a5a78 | #0b6a6f |
| `video` | #7a3fc9 | igual |
| `midia` | #c2305a | igual |
| `blocos` | #8f5426 | #6b4fbb |
| `estudio` | #a4378c | igual |
| `historias` | #0f7b5f | igual |

Mudaram para separar apps que tinham a mesma cor ou cores vizinhas demais.

## Como refazer

Precisa de Python com Pillow, Node, Chrome ou Edge, a skill `maktub-app-icon` em `~/.claude/skills` e o
`playwright-core` que já está em `node_modules`.

```
python assets/icones/receitas/gerar.py            # todos
python assets/icones/receitas/gerar.py texto bi   # só alguns
```

- `receitas/desenhos.py`: as formas e as cores. É aqui que se muda um ícone.
- `receitas/gerar.py`: aplica a luz e grava SVG, PNG, ICO e a folha. Só redesenha o que mudou.
- `receitas/render.mjs`: SVG para PNG num navegador invisível, um por vez.
- `receitas/direcoes/` e `direcoes.py`: os estudos das três direções mostradas ao dono.
