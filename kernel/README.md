# Kernel próprio (trilha K)

Boot UEFI, kernel e programas de teste para x86-64. As partes K01 a K12, D03 a D06, R01 e R03 rodam no QEMU, com até 16 processadores (provado com 4); **nada foi testado iniciando um PC real**.

| Pasta | O que é |
|---|---|
| `comum/` | Lógica sem hardware, sem `unsafe`, testada no computador comum |
| `boot/` | Aplicativo UEFI: menu e carga do kernel |
| `nucleo/` | O kernel |
| `usuario/` | Programas de teste em modo usuário |
| `testes/` | Prova automática no QEMU |
| `contas/` | Senhas das contas locais. É a única parte com biblioteca externa: `argon2`, da RustCrypto |
| `diferencial/` | Comparador: faz o mesmo no Windows e na nossa lógica e mostra diferenças |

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

No Windows com a "Plataforma do Hipervisor do Windows" ligada, `BASCULANTE_HARDWARE=1` usa o processador de verdade em vez do imitado. É mais rápido e é o único modo que prova os erros de conta do SSE, que o processador imitado não gera.

Alguns casos:

| Caso | O que prova |
|---|---|
| `arquivos` | Respostas iguais às do Windows em FAT32 e exFAT |
| `cancelar` | Leituras canceladas em disco lento não deixam nada |
| `desligar` | A máquina é morta no meio das gravações e religada |
| `pulso` | Um programa encurta o pulso do relógio só para si |
| `horario` | Temporizadores avisam na hora, também entre processos |
| `teclas` | Teclado brasileiro, com acentos |
| `sessoes` | Dois usuários entram com senha, e nenhum alcança o que é do outro |
| `energia` | O disco é refeito como ficaria com a energia cortada em pontos sorteados |

`BASCULANTE_SEMENTE` muda o sorteio, `BASCULANTE_QUEDAS` e `BASCULANTE_CORTES` a quantidade, e `BASCULANTE_GUARDAR=pasta` guarda as imagens de `arquivos`, `desligar` e `energia`, inclusive as que falharem. As imagens guardadas também podem ser conferidas no Linux com `fsck.fat -n` e `fsck.exfat -n`. `python testes/volume.py conferir <imagem>` confere uma imagem FAT32 ou exFAT com um verificador que não usa código do kernel.

Para conferir com o `chkdsk` do Windows, `python testes/chkdsk.py preparar` cria quatro discos virtuais em `target/chkdsk`. Rode `testes/chkdsk.ps1` como administrador: ele abre cada um só para leitura. Depois, `python testes/chkdsk.py conferir` mostra o resultado.

O kernel usa como volume do sistema o primeiro disco que comece com FAT32, exFAT ou NTFS (este, só para leitura), sem partições.

## Quando o kernel cai

Com disco de troca, ele guarda um relatório e, na partida seguinte, o grava em `\despejo.dmp`. Para ler, com o `kernel.elf` da mesma compilação:

```
python testes/despejo.py despejo.dmp target/kernel.elf
```

É um minidump comum. O caso `despejo` derruba o kernel de cinco jeitos e confere o relatório, no Windows também com a `dbghelp`.

## Prova longa do relógio

A prova de uma hora do relógio (K01):

```powershell
$env:BASCULANTE_HARDWARE=1; $env:BASCULANTE_MINUTOS=61; python testes/testar.py relogio
```

## Comparar com o Windows

```
cargo build --release -p basculante-diferencial
target/release/basculante-diferencial.exe <sorteios> <semente> <modo>
```

Modos: `objetos`, `processos`, `memoria`, `falhas`, `acessos`, `afinidade`, `tempo`, `arquivos`, `cancelar`, `seguranca` (decisões de acesso) `donos` (descritores de objetos novos, abertos e trocados), `registro` (em registros particulares, em pasta temporária) e `chaves` (segurança das chaves; do registro do computador, só lê). O comparador só usa funções públicas do Windows.

`temporizadores` (sorteios, semente) depende do tempo real: com o computador ocupado, repete sequências e pode deixar algumas sem resposta. `teclado` só compara as disposições que o computador já tem carregadas. `processos` aceita uma parte no fim, como `0 11 processos 0/4`, que roda uma em cada quatro sequências. `python testes/pulso.py` mede no Windows o que `timeBeginPeriod` muda nas esperas (cerca de 15 s).

Os modos `gravar-memoria`, `gravar-objetos`, `gravar-processos` e `gravar-seguranca` recebem também um arquivo e guardam as respostas do Windows. O modo `arquivos` também grava, se receber um arquivo. Os programas `rastro`, `objetos`, `familia`, `arquivos` e `quem` repetem os arquivos de `usuario/src/*.bin` dentro do nosso kernel e exigem as mesmas respostas. Para testar com outra semente, grave por cima do arquivo e rode o caso de mesmo nome. Na gravação de segurança, as identidades deste computador são trocadas por fictícias.

Rode de dentro de `kernel/`: o endereço do kernel depende de `kernel/.cargo/config.toml`.

## NTFS

O caso `ntfs` precisa de discos feitos por outro programa. No Linux, como root e com o `ntfs-3g`, `sh testes/ntfs.sh pasta` cria dois, em arquivos comuns. Depois:

```
cargo build --release -p basculante-comum --examples
python testes/ntfs.py pasta
```

compara cada arquivo com a soma que o `ntfs-3g` calculou, e a variável `BASCULANTE_NTFS=pasta` liga o caso. Sem ela, ele é pulado e avisa. O kernel só lê NTFS.

A gravação (D07) ainda não está ligada ao kernel. Para conferi-la com o `ntfs-3g`, compile `cargo build --release -p basculante-comum --example ntfs_gravar` e, no WSL como root, rode `sh testes/ntfs_gravar.sh <pasta> target/release/examples/ntfs_gravar.exe`.

## Rede

O caso `rede` liga as placas virtio e Intel à rede simulada do QEMU; o programa só fala com o próprio computador. O caso `rede_linux` põe do outro lado o TCP/IP de um Linux do WSL, em uma rede isolada que some no fim. Ele precisa de root e de `python3`, `ip` e `tc` nessa distribuição, e só roda se você disser qual é:

```
$env:BASCULANTE_LINUX = 'Ubuntu-24.04'
$env:BASCULANTE_PERDA = '0 3'
python testes/testar.py rede_linux
```

`BASCULANTE_PERDA` lista as porcentagens de pacotes perdidos em cada sentido. Sem `BASCULANTE_LINUX`, o caso é pulado e avisa.
