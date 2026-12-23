"""Prepara discos virtuais (.vhd) para o chkdsk do Windows conferir volumes gravados pelo kernel.

Uso: python testes/chkdsk.py preparar   roda o kernel no QEMU e cria target/chkdsk/*.vhd
     python testes/chkdsk.py conferir   lê o que `chkdsk.ps1` anotou e compara os arquivos

Entre os dois, rode `testes/chkdsk.ps1` como administrador. Só mexe em arquivos de target/chkdsk.
"""

import hashlib
import json
import os
import struct
import sys
import uuid
from pathlib import Path

AQUI = Path(__file__).resolve().parent
PASTA = AQUI.parent / "target" / "chkdsk"
INICIO = 2048  # setor da partição: 1 MiB, como o Windows costuma fazer


def vhd(volume, exfat):
    """Disco com uma partição que tem o volume, byte por byte como o kernel o deixou."""
    setores = len(volume) // 512
    mbr = bytearray(512)
    struct.pack_into("<I", mbr, 440, int.from_bytes(os.urandom(4), "little") | 1)
    tipo = 7 if exfat else 0x0C
    struct.pack_into("<B3sB3sII", mbr, 446, 0, b"\xfe\xff\xff", tipo, b"\xfe\xff\xff", INICIO, setores)
    mbr[510:] = b"\x55\xaa"
    disco = bytes(mbr) + bytes((INICIO - 1) * 512) + volume + bytes(1 << 20)
    # Rodapé do formato VHD de tamanho fixo, publicado pela Microsoft.
    cilindros = min(len(disco) // 512 // (16 * 63), 65535)
    rodape = bytearray(512)
    struct.pack_into(
        ">8sIIQI4sI4sQQHBBI", rodape, 0, b"conectix", 2, 0x10000, 2**64 - 1, 0, b"bscl", 0x10000,
        b"Wi2k", len(disco), len(disco), cilindros, 16, 63, 2,
    )
    rodape[68:84] = uuid.uuid4().bytes
    struct.pack_into(">I", rodape, 64, ~sum(rodape) & 0xFFFFFFFF)
    return disco + bytes(rodape)


def somas(b):
    import volume

    return {k: hashlib.sha256(v).hexdigest() for k, v in volume.conferir(b).items() if v is not None}


def preparar():
    PASTA.mkdir(parents=True, exist_ok=True)
    os.environ.update(BASCULANTE_GUARDAR=str(PASTA), BASCULANTE_CORTES="15", BASCULANTE_QUEDAS="3")
    import testar

    if testar.principal(["--sem-compilar", "desligar", "energia"]):
        raise SystemExit("o kernel falhou; nada foi preparado")
    esperado = {}
    for formato in ("fat32", "exfat"):
        for origem, nome in ((formato, f"{formato}-normal"), (f"{formato}-corte15", f"{formato}-consertado")):
            b = (PASTA / f"{origem}.img").read_bytes()
            esperado[nome] = somas(b)
            (PASTA / f"{nome}.vhd").write_bytes(vhd(b, formato == "exfat"))
            print(f"{nome}.vhd: {len(esperado[nome])} arquivos")
    for x in PASTA.glob("*.img"):
        x.unlink()
    (PASTA / "esperado.json").write_text(json.dumps(esperado, indent=1), encoding="utf-8")


def conferir():
    esperado = json.loads((PASTA / "esperado.json").read_text(encoding="utf-8"))
    visto = json.loads((PASTA / "resultado.json").read_text(encoding="utf-8-sig"))
    ruins = 0
    for nome, arquivos in esperado.items():
        r = visto.get(nome, {})
        iguais = {k: v.lower() for k, v in (r.get("arquivos") or {}).items()} == arquivos
        certo = r.get("codigo") == 0 and iguais
        ruins += not certo
        print(f"{nome}: chkdsk {r.get('codigo')}, {len(arquivos)} arquivos {'iguais' if iguais else 'DIFERENTES'}")
        if not certo:
            print(r.get("erro") or r.get("texto"))
    print("CHKDSK CERTO" if not ruins else f"{ruins} disco(s) com problema")
    return ruins > 0


if __name__ == "__main__":
    sys.stdout.reconfigure(encoding="utf-8")
    acoes = {"preparar": preparar, "conferir": conferir}
    if len(sys.argv) != 2 or sys.argv[1] not in acoes:
        raise SystemExit(__doc__)
    sys.exit(acoes[sys.argv[1]]())
