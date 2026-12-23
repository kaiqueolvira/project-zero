# Kernel próprio (trilha K)

Boot UEFI, kernel e programas de teste para x86-64. As fases K1 e K2 rodam no QEMU; **nada foi testado em um PC real**.

| Pasta | O que é |
|---|---|
| `comum/` | Lógica sem hardware, sem `unsafe`, testada no computador comum |
| `boot/` | Aplicativo UEFI: menu e carga do kernel |
| `nucleo/` | O kernel |
| `usuario/` | Programas de teste em modo usuário |
| `testes/` | Prova automática no QEMU |

É um workspace separado porque usa alvos sem sistema operacional.

## Preparar

```
rustup target add x86_64-unknown-uefi x86_64-unknown-none
```

Também são necessários Python 3 e QEMU com o firmware `edk2-x86_64-code.fd`. O teste procura o QEMU no PATH, no Scoop e em `C:\Program Files\qemu`; a variável `QEMU` indica outro lugar.

## Testar

Dentro de `kernel/`:

```
cargo test
python testes/testar.py
python testes/testar.py --sem-compilar duplas
```

O segundo comando compila tudo, liga uma máquina virtual de 128 MB por caso e sai com 0 se tudo passou ou 1 se algo falhou. Cada espera tem limite de tempo; em computador muito ocupado, `BASCULANTE_FOLGA=4` multiplica os limites por 4. Só são usadas imagens de disco em arquivo temporário.

Rode de dentro de `kernel/`: o endereço do kernel depende de `kernel/.cargo/config.toml`.
