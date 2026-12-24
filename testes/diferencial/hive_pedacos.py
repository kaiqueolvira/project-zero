"""Mede como o Windows divide os dados grandes num arquivo do registro (R8 da F05).

O arquivo é particular, vazio e feito por `regravar_hive`; quem grava os valores é o Windows, com
`RegLoadAppKey`. O registro do computador não é lido nem alterado.

Uso: python hive_pedacos.py
"""
import ctypes, os, pathlib, struct, subprocess, sys, tempfile
from ctypes import wintypes as W
A = ctypes.WinDLL("advapi32")
REGRAVAR = str(pathlib.Path(__file__).resolve().parents[2] / "target/release/regravar_hive.exe")
PEDACO = 16344
TAMANHOS = (16345, 20000, 32688, 32689, 40000, 70000)

def certo(erro):
    if erro: raise ctypes.WinError(erro)
def abrir(arquivo): h = W.HKEY(); certo(A.RegLoadAppKeyW(arquivo, ctypes.byref(h), 0xF003F, 0, 0)); return h

def medir(versao):
    """Tamanho dos dados e das células de cada pedaço, por valor."""
    with tempfile.TemporaryDirectory(ignore_cleanup_errors=True) as pasta:
        vazio, arquivo = (os.path.join(pasta, n) for n in ("vazio.dat", "novo.dat"))
        h = abrir(vazio); certo(A.RegFlushKey(h)); certo(A.RegCloseKey(h))
        subprocess.run([REGRAVAR, str(versao), vazio, arquivo], check=True)
        h = abrir(arquivo)
        for n in TAMANHOS: certo(A.RegSetValueExW(h, f"v{n}", 0, 3, b"x" * n, n))
        certo(A.RegFlushKey(h)); certo(A.RegCloseKey(h))
        b = pathlib.Path(arquivo).read_bytes()
    assert struct.unpack_from("<II", b, 0x14) == (1, versao)
    celula = lambda onde: -struct.unpack_from("<i", b, onde + 4096)[0]
    achados, i = {}, -1
    while (i := b.find(b"vk", i + 1)) >= 0:
        nome, tamanho, dados = struct.unpack_from("<HII", b, i + 2)
        if b[i + 0x14 : i + 0x14 + nome] != f"v{tamanho}".encode(): continue
        p = dados + 4096 + 4; assert b[p : p + 2] == b"db"
        quantos, lista = struct.unpack_from("<HI", b, p + 2)
        achados[tamanho] = [celula(x) for x in struct.unpack_from(f"<{quantos}I", b, lista + 4096 + 4)]
    return achados

def main():
    sys.stdout.reconfigure(encoding="utf-8"); bom = True
    for versao in (4, 5, 6):
        achados = medir(versao); bom &= set(achados) == set(TAMANHOS)
        for n, celulas in sorted(achados.items()):
            # Cada célula tem 4 bytes de tamanho, 4 de sobra e os 16344 de dados.
            bom &= celulas == [PEDACO + 8] * -(-n // PEDACO)
            print(f"1.{versao}: {n} bytes, último pedaço com {(n - 1) % PEDACO + 1}, células {celulas}")
    print("todas cheias" if bom else "DIFERENTE da R8"); sys.exit(not bom)
if __name__ == "__main__": main()
