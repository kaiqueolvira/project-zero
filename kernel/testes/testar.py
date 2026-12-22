"""Prova automática da trilha K no QEMU. Sai com 0 se tudo passou e 1 se algo falhou.

Uso: python testes/testar.py [--sem-compilar] [nome do caso...]
"""

import os
import re
import subprocess
import sys
import tempfile
import time
import traceback
from pathlib import Path

from maquina import CERTO, ERRADO, Maquina

RAIZ = Path(__file__).resolve().parent.parent
ALVO = RAIZ / "target"


def compilar():
    def cargo(*a, nome=None):
        amb = dict(os.environ)
        amb.pop("BASCULANTE_NOME", None)
        if nome:
            amb["BASCULANTE_NOME"] = nome
        subprocess.run(["cargo", "build", "-j", "2", "--release", *a], cwd=RAIZ, env=amb, check=True)

    cargo("-p", "basculante-boot", "--target", "x86_64-unknown-uefi")
    kernel = ALVO / "x86_64-unknown-none/release/basculante-nucleo"
    # O mesmo kernel com outro nome, para provar a escolha entre dois.
    cargo("-p", "basculante-nucleo", "--target", "x86_64-unknown-none", nome="reserva")
    (ALVO / "reserva.elf").write_bytes(kernel.read_bytes())
    cargo("-p", "basculante-nucleo", "--target", "x86_64-unknown-none")
    (ALVO / "kernel.elf").write_bytes(kernel.read_bytes())


def disco(config, **troca):
    a = {
        "EFI/BOOT/BOOTX64.EFI": (
            ALVO / "x86_64-unknown-uefi/release/basculante-boot.efi"
        ).read_bytes(),
        "bascula/boot.cfg": config.encode(),
        "bascula/kernel.elf": (ALVO / "kernel.elf").read_bytes(),
        "bascula/reserva.elf": (ALVO / "reserva.elf").read_bytes(),
    }
    a.update({f"bascula/{k}.elf": v for k, v in troca.items()})
    return a


def config(opcoes="teste", padrao="principal", espera=0):
    linha = f"opcoes = {opcoes}\n" if opcoes else ""
    return (
        f"padrao = {padrao}\nespera = {espera}\n"
        f"[principal]\nnome = Basculante\nkernel = \\bascula\\kernel.elf\n{linha}"
        f"[reserva]\nnome = Reserva\nkernel = \\bascula\\reserva.elf\n{linha}"
    )


def tem(texto, *trechos):
    for t in trechos:
        assert t in texto, f"faltou {t!r}"


def caso_inicio(pasta):
    """Boot, memória, relógio e fim com código certo."""
    with Maquina(pasta, disco(config())) as m:
        assert m.esperar_fim() == CERTO, "código de saída errado"
        t = m.texto()
    tem(t, "kernel principal no ar", "memória virtual: ok", "processadores: 2", "RESULTADO: certo")
    ms = int(re.search(r"relógio: 100 pulsos em (\d+) ms", t)[1])
    assert 950 <= ms <= 1050, f"100 pulsos deveriam levar 1000 ms, levaram {ms}"


def caso_tela(pasta):
    """O texto do kernel aparece na tela."""
    with Maquina(pasta, disco(config(opcoes=""))) as m:
        m.esperar_texto("Pronto.")
        largura, altura, p = m.foto()
        letras = sum(p[i : i + 3] == b"\xe8\xee\xf4" for i in range(0, len(p), 3))
        fundo = sum(p[i : i + 3] == b"\x10\x1c\x2c" for i in range(0, len(p), 3))
    assert letras > 1000, f"só {letras} pixels de texto"
    assert letras + fundo == largura * altura, "há pixels que o kernel não desenhou"


def caso_menu(pasta):
    """A tecla 2 escolhe o segundo kernel."""
    with Maquina(pasta, disco(config(espera=30))) as m:
        m.esperar_texto("2) Reserva")
        m.tecla("2")
        assert m.esperar_fim() == CERTO
        tem(m.texto(), "kernel reserva no ar")


def caso_padrao(pasta):
    """Sem tecla, o padrão entra quando o tempo acaba."""
    with Maquina(pasta, disco(config(padrao="reserva", espera=1))) as m:
        assert m.esperar_fim() == CERTO
        tem(m.texto(), "2) Reserva (padr", "kernel reserva no ar")


def caso_falha(pasta):
    """Uma falha no kernel é informada e o código de saída é de erro."""
    with Maquina(pasta, disco(config(opcoes="teste falha"))) as m:
        assert m.esperar_fim() == ERRADO, "a falha não virou código de erro"
        tem(m.texto(), "falha de página", "endereço 0x100000", "RESULTADO: errado")


def caso_disco_ruim(pasta):
    """Configuração ou kernel inválido gera mensagem, não travamento."""
    bom = (ALVO / "kernel.elf").read_bytes()
    for i, (a, texto) in enumerate(
        [
            (disco("[a]\nchave = 1\n"), "linha 2: ChaveDesconhecida"),
            (disco(config(), kernel=b"MZ" + bom[2:]), "NaoEElf"),
            (disco(config(), kernel=bom[:5000]), "Curto"),
            (disco("[a]\nkernel = \\nada.elf\n"), "ERRO no boot"),
        ]
    ):
        p = Path(pasta) / str(i)
        p.mkdir()
        with Maquina(p, a) as m:
            m.esperar_texto(texto)
            assert "no ar" not in m.texto()


def principal(argumentos):
    casos = {k[5:]: v for k, v in globals().items() if k.startswith("caso_")}
    pedidos = [a for a in argumentos if not a.startswith("--")]
    if ruins := [p for p in pedidos if p not in casos]:
        raise SystemExit(f"caso desconhecido: {ruins}. Existem: {list(casos)}")
    if "--sem-compilar" not in argumentos:
        compilar()
    falhas = 0
    for nome in pedidos or casos:
        with tempfile.TemporaryDirectory(prefix="basculante-") as pasta:
            inicio = time.monotonic()
            try:
                casos[nome](pasta)
                r = "certo"
            except Exception as e:
                falhas += 1
                r = f"FALHOU: {e or type(e).__name__}"
                if not isinstance(e, AssertionError):
                    traceback.print_exc()
                for s in Path(pasta).rglob("serial.txt"):
                    print(f"--- {s.name}\n{s.read_bytes().decode('utf-8', 'replace')[-3000:]}\n---")
            print(f"{nome}: {r} ({time.monotonic() - inicio:.1f} s)", flush=True)
    print("TUDO CERTO" if not falhas else f"{falhas} caso(s) com falha")
    return 1 if falhas else 0


if __name__ == "__main__":
    sys.stdout.reconfigure(encoding="utf-8")
    sys.exit(principal(sys.argv[1:]))
