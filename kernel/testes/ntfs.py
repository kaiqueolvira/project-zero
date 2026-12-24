"""Compara o que o nosso código lê de volumes NTFS com as somas que o ntfs-3g anotou.

Uso: python testes/ntfs.py <pasta com ntfs-*.img e ntfs-*.txt, feitos por ntfs.sh>
"""

import hashlib
import subprocess
import sys
from pathlib import Path

VOLUME = Path(__file__).parent.parent / "target" / "release" / "examples" / "volume.exe"


def extrair(imagem):
    """Caminho e conteúdo de cada arquivo, com `None` nas pastas, e os bytes livres."""
    b = subprocess.run([VOLUME, "extrair", imagem], check=True, stdout=subprocess.PIPE).stdout
    achados, p = {}, 0
    while True:
        fim = b.index(b"\n", p)
        n, resto = b[p:fim].decode().split(" ", 1)
        p = fim + 1
        if resto == "livres":
            return achados, int(n)
        n = int(n)
        achados[resto[1:].replace("\\", "/")] = None if n < 0 else b[p : p + n]
        p += max(n, 0)


def somas(lista):
    linhas = Path(lista).read_text(encoding="utf8").splitlines()
    return {linha[66:].removeprefix("./"): linha[:64] for linha in linhas}


if __name__ == "__main__":
    imagens = sorted(Path(sys.argv[1]).glob("ntfs-*.img"))
    assert imagens, "nenhuma imagem"
    for i in imagens:
        achados, livres = extrair(i)
        nossas = {c: hashlib.sha256(b).hexdigest() for c, b in achados.items() if b is not None}
        # O ntfs-3g guarda um atalho como um arquivo de sistema, e é assim que o Windows o mostra.
        assert achados["atalho"].startswith(b"IntxLNK\1")
        del nossas["atalho"]
        assert "juncao" not in nossas and livres == int(i.with_suffix(".livres").read_text())
        certas = somas(i.with_suffix(".txt"))
        ruins = sorted(c for c in nossas.keys() | certas.keys() if nossas.get(c) != certas.get(c))
        print(f"{i.name}: {len(certas) - len(ruins)} de {len(certas)} iguais, {livres} bytes livres")
        assert not ruins, ruins[:10]
