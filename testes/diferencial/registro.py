"""Lê o registro real pela API pública e imprime: chave TAB nome TAB tipo TAB bytes em hex."""
import ctypes as C, sys
from ctypes import wintypes as W
A = C.WinDLL("advapi32")
RAIZES = {"HKEY_CURRENT_USER": 0x80000001, "HKEY_LOCAL_MACHINE": 0x80000002}

def despejar(caminho, saida, sub=""):
    raiz, _, resto = caminho.partition("\\")
    h = W.HKEY()
    if A.RegOpenKeyExW(W.HKEY(RAIZES[raiz]), resto, 0, 0x20019, C.byref(h)):
        return
    saida.append((caminho, None, None, None))
    i = 0
    while True:
        nome = C.create_unicode_buffer(16384); n = W.DWORD(16384); t = W.DWORD(); tam = W.DWORD(0)
        r = A.RegEnumValueW(h, i, nome, C.byref(n), None, C.byref(t), None, C.byref(tam))
        if r not in (0, 234): break
        dados = C.create_string_buffer(tam.value + 2); n = W.DWORD(16384); cap = W.DWORD(tam.value)
        if A.RegEnumValueW(h, i, nome, C.byref(n), None, C.byref(t), dados, C.byref(cap)) == 0:
            saida.append((caminho, nome[: n.value], t.value, dados.raw[: cap.value]))
        i += 1
    filhos = []; i = 0
    while True:
        nome = C.create_unicode_buffer(300); n = W.DWORD(300)
        if A.RegEnumKeyExW(h, i, nome, C.byref(n), None, None, None, None): break
        filhos.append(nome.value); i += 1
    A.RegCloseKey(h)
    for f in filhos: despejar(caminho + "\\" + f, saida)

def esc(t): return "".join(c if 32 <= ord(c) < 0xD800 and c != "\\" else "\\u%04x" % u for c in t for u in memoryview(c.encode("utf-16-le", "surrogatepass")).cast("H"))

def linhas(caminho):
    s = []; despejar(caminho, s)
    return [esc(k) if n is None else f"{esc(k)}\t{esc(n)}\t{t}\t{d.hex()}" for k, n, t, d in s]

if __name__ == "__main__":
    sys.stdout.reconfigure(encoding="utf-8", newline="\n")
    print("\n".join(linhas(sys.argv[1])))
