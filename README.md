# Basculante (codinome provisório)

Implementação independente e open source de um sistema compatível com programas Win32, feita por clean-room, com nome e visual próprios.

**Estado:** fases 1 e 2, em andamento. Leitores de `.lnk`, `.reg`, `.exe`/`.dll`, recursos, arquivos compostos OLE e arquivos binários do registro prontos, sem divergência nas comparações com o Windows. O carregador já executa no Linux programas de console simples de 64 bits, inclusive em C e C++ com a biblioteca C embutida no `.exe`. Eles podem usar arquivos, threads, exceções e o console, com teclas e cores, ver datas no fuso certo, abrir outros programas, ler a saída deles e trazer as próprias DLLs. Programas em C também podem usar a biblioteca C como DLL. Das DLLs do Windows, só existem parte da `kernel32`, da `ucrtbase` e da `vcruntime140`, e ainda não há janelas, então a maioria dos programas não roda.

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

Para executar um programa no Linux (x86-64):

```
cargo build --release --target x86_64-unknown-linux-musl -p basculante-carregador
basculante programa.exe argumentos
```

Se ele usa a biblioteca C como DLL, compile as nossas no Windows, com `cargo build --release` dentro de `sistema/`, e copie as `.dll` para a pasta `system32` ao lado do `basculante`. Os `.exe` que saem dali (`attrib`, `comp`, `fc`, `find`, `hostname`, `more`, `replace`, `sort`, `timeout`, `tree`, `where` e `xcopy`) vão para a mesma pasta; lá, `more.exe` e `tree.exe` precisam se chamar `more.com` e `tree.com`, como no Windows.

O programa roda com os mesmos poderes de quem o executa: o carregador não isola nada, e a unidade `C:` é a raiz do Linux. Use só com programas de confiança.

O registro fica em `~/.local/share/basculante`; a variável `BASCULANTE_DADOS` escolhe outra pasta.

As comparações com o Windows ficam em `testes/diferencial` (Python; a do `.exe` usa também o LLVM). Compile antes com `cargo build --release`.

## Contribuir

Para começar uma parte, use o [modelo de spec](specs/_MODELO.md). Exemplo preenchido: [F01, atalho `.lnk`](specs/F01/SPEC.md).

## Licença

[MIT](LICENSE-MIT) ou [Apache-2.0](LICENSE-APACHE), à sua escolha. Contribuições entram sob as duas.
