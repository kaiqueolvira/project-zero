"""Mede no Windows como o NTFS trata datas, atributos, nomes e erros (specs D06 e D07).

Só usa funções públicas do Win32, em uma pasta temporária própria, sem administrador.
Uso, no Windows: python ntfs_regras.py
"""

import ctypes
import os
import shutil
import sys
import tempfile
import time
from ctypes import wintypes as w

k = ctypes.WinDLL("kernel32", use_last_error=True)
k.CreateFileW.argtypes = [w.LPCWSTR, w.DWORD, w.DWORD, w.LPVOID, w.DWORD, w.DWORD, w.HANDLE]
k.CreateFileW.restype = w.HANDLE
k.CloseHandle.argtypes = [w.HANDLE]
k.WriteFile.argtypes = [w.HANDLE, w.LPCVOID, w.DWORD, w.LPVOID, w.LPVOID]
k.SetFilePointerEx.argtypes = [w.HANDLE, ctypes.c_longlong, w.LPVOID, w.DWORD]
RUIM = w.HANDLE(-1).value
LER, GRAVAR = 0x80000000, 0x40000000


class Dados(ctypes.Structure):
    _fields_ = [("atributos", w.DWORD), ("datas", ctypes.c_ulonglong * 3), ("alto", w.DWORD), ("baixo", w.DWORD)]
    _pack_ = 4


def ver(c):
    d = Dados()
    if not k.GetFileAttributesExW(c, 0, ctypes.byref(d)):
        return None
    # Atributos e datas: criação, acesso e gravação. O acesso depende de ajuste do computador.
    return d.atributos, d.datas[0], d.datas[2]


def abrir(c, acesso, como, atributos=0x80, compartilha=7):
    ctypes.set_last_error(0)
    h = k.CreateFileW(c, acesso, compartilha, None, como, atributos, None)
    return h, ctypes.get_last_error()


def criar(c, texto=b"", atributos=0x80):
    h, e = abrir(c, GRAVAR, 1, atributos)
    assert h != RUIM, e
    if texto:
        assert k.WriteFile(h, texto, len(texto), ctypes.byref(w.DWORD()), None)
    k.CloseHandle(h)


def erro(certo):
    return 0 if certo else ctypes.get_last_error()


def mudou(antes, depois):
    nomes = [n for n, a, b in zip(("atributos", "criação", "gravação"), antes, depois) if a != b]
    return ", ".join(nomes) or "nada"


def principal():
    base = tempfile.mkdtemp(prefix="basculante-ntfs-")
    try:
        medir(lambda n: os.path.join(base, n), base)
    finally:
        shutil.rmtree(base, ignore_errors=True)


def medir(p, base):
    nome = ctypes.create_unicode_buffer(32)
    k.GetVolumeInformationW(os.path.splitdrive(base)[0] + "\\", None, 0, None, None, None, nome, 32)
    print("volume:", nome.value, "| Windows", sys.getwindowsversion().build)

    def passo(o_que, alvo, f):
        os.mkdir(p("pasta")) if not os.path.exists(p("pasta")) else None
        antes, mae = ver(alvo), ver(p("pasta"))
        time.sleep(0.03)
        r = f()
        depois = ver(alvo)
        print(f"{o_que}: erro {r}; no item: {mudou(antes, depois) if antes and depois else 'não comparado'}; na pasta: {mudou(mae, ver(p('pasta')))}")

    os.mkdir(p("pasta"))
    a = p("pasta\\a.txt")
    passo("criar arquivo", a, lambda: criar(a, b"abc"))
    print("atributos do novo:", hex(ver(a)[0]), "| pasta nova:", hex(ver(p("pasta"))[0]))

    def gravar(texto=b"xyz", como=3):
        h, e = abrir(a, GRAVAR, como)
        if texto and h != RUIM:
            k.WriteFile(h, texto, len(texto), ctypes.byref(w.DWORD()), None)
        k.CloseHandle(h)
        return e

    def tamanho(n):
        h, e = abrir(a, GRAVAR, 3)
        k.SetFilePointerEx(h, n, None, 0)
        k.SetEndOfFile(h)
        k.CloseHandle(h)
        return e

    passo("abrir para gravar e fechar", a, lambda: gravar(b""))
    passo("gravar por cima", a, gravar)
    passo("mudar para o mesmo tamanho", a, lambda: tamanho(3))
    passo("aumentar", a, lambda: tamanho(5000))
    passo("CREATE_ALWAYS sobre existente", a, lambda: gravar(b"", 2))
    passo("TRUNCATE_EXISTING de vazio", a, lambda: gravar(b"", 5))
    passo("mudar atributos", a, lambda: erro(k.SetFileAttributesW(a, 0x22)))
    passo("CREATE_ALWAYS comum sobre oculto", a, lambda: gravar(b"", 2))
    passo("SetFileAttributes(0x80)", a, lambda: erro(k.SetFileAttributesW(a, 0x80)))
    print("atributos depois de 0x80:", hex(ver(a)[0]))
    b = p("pasta\\b.txt")
    antes = ver(a)
    passo("mover na mesma pasta", b, lambda: erro(k.MoveFileExW(a, b, 0)))
    print("  o movido mudou:", mudou(antes, ver(b)), "| atributos", hex(ver(b)[0]))
    passo("trocar só as letras do nome", b, lambda: erro(k.MoveFileExW(b, p("pasta\\B.TXT"), 0)))
    print("  nome no disco:", os.listdir(p("pasta")))
    passo("mover para si mesmo", b, lambda: erro(k.MoveFileExW(p("pasta\\B.TXT"), p("pasta\\B.TXT"), 0)))
    criar(p("fora.txt"), b"1")
    passo("mover para nome existente", b, lambda: erro(k.MoveFileExW(p("fora.txt"), b, 0)))
    k.SetFileAttributesW(b, 1)
    passo("substituir somente leitura", b, lambda: erro(k.MoveFileExW(p("fora.txt"), b, 1)))
    passo("excluir somente leitura", b, lambda: erro(k.DeleteFileW(b)))
    passo("abrir somente leitura para gravar", b, gravar_ro(b))
    passo("CREATE_ALWAYS em somente leitura", b, lambda: abrir(b, GRAVAR, 2)[1])
    k.SetFileAttributesW(b, 0x80)
    passo("excluir", b, lambda: erro(k.DeleteFileW(b)))
    passo("excluir o que não há", b, lambda: erro(k.DeleteFileW(b)))
    passo("DeleteFile em pasta", p("pasta"), lambda: erro(k.DeleteFileW(p("pasta"))))
    passo("RemoveDirectory em arquivo", p("fora.txt"), lambda: erro(k.RemoveDirectoryW(p("fora.txt"))))
    os.mkdir(p("pasta\\sub"))
    passo("RemoveDirectory cheia", p("pasta"), lambda: erro(k.RemoveDirectoryW(p("pasta"))))
    passo("mover pasta para dentro dela", p("pasta"), lambda: erro(k.MoveFileExW(p("pasta"), p("pasta\\sub\\x"), 0)))
    passo("mover arquivo sobre pasta", p("pasta"), lambda: erro(k.MoveFileExW(p("fora.txt"), p("pasta\\sub"), 1)))
    passo("mover pasta sobre arquivo", p("pasta"), lambda: erro(k.MoveFileExW(p("pasta\\sub"), p("fora.txt"), 1)))
    longo = "\\\\?\\" + p("pasta") + "\\"
    for n in (255, 256):
        h, e = abrir(longo + "n" * n, GRAVAR, 1)
        k.CloseHandle(h) if h != RUIM else None
        print(f"nome de {n} letras: erro {e}")
    for n in ("a:b:c", "a?b", "a*b", 'a"b', "a<b", "a|b", "a\tb", "fim.", "fim ", "\U0001F600"):
        h, e = abrir(longo + n, GRAVAR, 1)
        k.CloseHandle(h) if h != RUIM else None
        print(f"nome {n!r}: erro {e}")
    print("na pasta:", sorted(ascii(n) for n in os.listdir(p("pasta")) if len(n) < 200))
    for x, y in (("é", "É"), ("ß", "ẞ"), ("ı", "I"), ("ǆ", "ǅ"), ("ﬀ", "FF"), ("σ", "ς"), ("ÿ", "Ÿ")):
        criar(longo + "l " + x)
        h, e = abrir(longo + "l " + y, GRAVAR, 1)
        k.CloseHandle(h) if h != RUIM else None
        print(f"{x!a} e {y!a} são o mesmo nome:", "sim" if e == 80 else f"não ({e})")
        for n in (x, y):
            k.DeleteFileW(longo + "l " + n)
    h, _ = abrir(longo + "grande", GRAVAR, 1)
    ctypes.set_last_error(0)
    k.SetFilePointerEx(h, 1 << 62, None, 0)
    print("tamanho de 2^62:", erro(k.SetEndOfFile(h)))
    k.CloseHandle(h)


def gravar_ro(b):
    return lambda: abrir(b, GRAVAR, 3)[1]


if __name__ == "__main__":
    sys.stdout.reconfigure(encoding="utf-8")
    principal()
