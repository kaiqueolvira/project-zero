"""Compara um volume montado pelo ntfs-3g com o que `ntfs_gravar` diz ter gravado.

Uso: python3 ntfs_gravar.py <pasta montada> <lista> [mudar]
Com `mudar`, depois cria e apaga arquivos em todas as pastas, para o ntfs-3g mexer no que gravamos.
"""

import os
import sys

raiz, lista = sys.argv[1:3]
b, certo, p = open(lista, "rb").read(), {}, 0
while True:
    fim = b.index(b"\n", p)
    if fim == p:
        p += 1
        continue
    n, nome = b[p:fim].decode().split(" ", 1)
    p, n = fim + 1, int(n)
    if nome == "livres":
        break
    certo[nome] = None if n < 0 else b[p : p + n]
    p += max(n, 0)
certo["/d"] = None
achado = {}
for pasta, pastas, arquivos in os.walk(raiz):
    de = pasta[len(raiz) :]
    achado.update({f"{de}/{x}": None for x in pastas})
    for x in arquivos:
        with open(f"{pasta}/{x}", "rb") as f:
            achado[f"{de}/{x}"] = f.read()
        assert os.path.getsize(f"{pasta}/{x}") == len(achado[f"{de}/{x}"])
ruins = sorted(c for c in certo.keys() | achado.keys() if c not in certo or c not in achado or certo[c] != achado[c])
assert not ruins, (len(ruins), ruins[:10])
if len(sys.argv) > 3:
    for pasta in [""] + [c for c, v in certo.items() if v is None]:
        for i in range(60):
            with open(f"{raiz}{pasta}/depois {i}", "wb") as f:
                f.write(b"y" * i * 50)
        assert len(os.listdir(raiz + pasta)) >= 60
    for c, v in certo.items():
        if v is not None:
            os.unlink(raiz + c)
print(f"{len(certo)} itens iguais", end="; ")
