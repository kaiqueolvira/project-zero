# Basculante (codinome provisório)

Implementação independente e open source de um sistema compatível com programas Win32, feita por clean-room, com nome e visual próprios.

**Estado:** fase 1. Leitores de `.lnk`, `.reg`, `.exe`/`.dll`, recursos e arquivos compostos OLE prontos, sem divergência nas comparações com o Windows. Ainda não executa programas.

Tudo é escrito do zero. O projeto não se baseia em Wine, ReactOS nem em código da Microsoft.

Projeto sem vínculo com a Microsoft. Windows é marca registrada da Microsoft e é citada aqui só para descrever compatibilidade.

## Leia nesta ordem

1. [Regras clean-room](docs/00-regras-clean-room.md): o que pode e o que não pode. Obrigatório.
2. [Mapa do sistema](docs/01-mapa-do-sistema.md): todas as partes, com ID, dificuldade e fase.
3. [Arquitetura](docs/02-arquitetura.md): decisões e forma de testar.
4. [Roadmap](docs/03-roadmap.md): passo a passo e próximas tarefas.
5. [Plano por parte](docs/04-partes.md): dependências, tarefas, prova e estado das 96 partes.

## Experimentar

```
cargo test
cargo run --bin lerlnk -- atalho.lnk
cargo run --bin lerreg -- arquivo.reg
cargo run --bin lerpe -- programa.exe
```

As comparações com o Windows ficam em `testes/diferencial` (Python; a do `.exe` usa também o LLVM). Compile antes com `cargo build --release`.

## Contribuir

Para começar uma parte, use o [modelo de spec](specs/_MODELO.md). Exemplo preenchido: [F01, atalho `.lnk`](specs/F01/SPEC.md).

## Licença

[MIT](LICENSE-MIT) ou [Apache-2.0](LICENSE-APACHE), à sua escolha. Contribuições entram sob as duas.
