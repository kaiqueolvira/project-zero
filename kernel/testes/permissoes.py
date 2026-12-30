"""Mede no Windows o que um arquivo ou pasta novo herda da pasta de cima, e guarda os casos.

Uso: python permissoes.py <pasta vazia em NTFS> <saída>
Só mexe dentro da pasta dada. As identidades reais não saem daqui: a conta vira 1-2-3-1001 e o grupo, 1-2-3-513.
Cada caso: 1 se é pasta, e três descritores (da mãe, o pedido e o que saiu), cada um com o tamanho antes.
"""

import ctypes
import random
import struct
import sys
from ctypes import wintypes as w
from pathlib import Path

k = ctypes.WinDLL("kernel32", use_last_error=True)
a = ctypes.WinDLL("advapi32", use_last_error=True)
k.CreateFileW.argtypes = [w.LPCWSTR, w.DWORD, w.DWORD, ctypes.c_void_p, w.DWORD, w.DWORD, w.HANDLE]
k.CreateFileW.restype = w.HANDLE
k.GetCurrentProcess.restype = w.HANDLE
k.CloseHandle.argtypes = [w.HANDLE]
a.OpenProcessToken.argtypes = [w.HANDLE, w.DWORD, ctypes.POINTER(w.HANDLE)]
a.GetTokenInformation.argtypes = [w.HANDLE, ctypes.c_int, ctypes.c_void_p, w.DWORD, ctypes.POINTER(w.DWORD)]
a.GetLengthSid.argtypes = [ctypes.c_void_p]
TUDO = 0x1 | 0x2 | 0x4 | 0x10


def sid(autoridade, *partes):
    return bytes([1, len(partes), 0, 0, 0, 0, 0, autoridade]) + struct.pack(f"<{len(partes)}I", *partes)


def da_ficha(classe):
    h, n, b = w.HANDLE(), w.DWORD(), ctypes.create_string_buffer(1024)
    assert a.OpenProcessToken(k.GetCurrentProcess(), 8, ctypes.byref(h))
    assert a.GetTokenInformation(h, classe, b, 1024, ctypes.byref(n))
    k.CloseHandle(h)
    onde = ctypes.cast(b, ctypes.POINTER(ctypes.c_void_p))[0]
    return ctypes.string_at(onde, a.GetLengthSid(onde))


EU, GRUPO = da_ficha(1), da_ficha(5)
FALSO_EU, FALSO_GRUPO = sid(5, 21, 1, 2, 3, 1001), sid(5, 21, 1, 2, 3, 513)
CRIADOR, GRUPO_CRIADOR = sid(3, 0), sid(3, 1)
QUEM = [EU, GRUPO, sid(1, 0), sid(5, 32, 545), sid(5, 18), CRIADOR, CRIADOR, GRUPO_CRIADOR]
ACESSOS = [0x1F01FF, 0x120089, 0x120116, 0x1200A0, 1, 2, 0x10000000, 0x80000000, 0xA0000000, 0, 0x40, 0x1301BF]


def regra(tipo, sinais, acesso, quem):
    return struct.pack("<BBHI", tipo, sinais, 8 + len(quem), acesso) + quem


def lista(regras):
    return struct.pack("<BBHHH", 2, 0, 8 + sum(map(len, regras)), len(regras), 0) + b"".join(regras)


def descritor(regras, rotulos, automatica=False):
    # Juntos, estes dois sinais dizem que a lista segue a herança automática.
    b, controle = b"", 0x8004 | 0x500 * automatica
    onde = [0, 0, 0, 0]
    if rotulos:
        controle |= 0x10
        onde[2] = 20
        b = lista(rotulos)
    onde[3] = 20 + len(b)
    b += lista(regras)
    return struct.pack("<BBH4I", 1, 0, controle, *onde) + b


def ler(c):
    n, b = w.DWORD(), ctypes.create_string_buffer(65536)
    if not a.GetFileSecurityW(str(c), TUDO & ~8, b, 65536, ctypes.byref(n)):
        return None
    return b.raw[: n.value]


def disfarcar(b):
    for real, falso in ((EU, FALSO_EU), (GRUPO, FALSO_GRUPO)):
        assert len(real) == len(falso), "conta de outro tipo"
        b = b.replace(real, falso)
    # O número da máquina também está em outros SIDs, se houver.
    assert EU[8:24] not in b
    return b


class Atributos(ctypes.Structure):
    _fields_ = [("n", w.DWORD), ("d", ctypes.c_void_p), ("herda", w.BOOL)]


def main():
    raiz, saida = Path(sys.argv[1]), Path(sys.argv[2])
    assert raiz.is_dir() and not any(raiz.iterdir()), "a pasta precisa estar vazia"
    s, casos = random.Random(7), []
    while len(casos) < 300:
        mae, filho = raiz / "mae", raiz / "mae" / "filho"
        mae.mkdir()

        def sorteadas(n, herdaveis):
            v = []
            for _ in range(n):
                sinais = s.choice([0, 1, 2, 3, 3, 3, 11, 9, 10, 7, 15, 5, 6]) if herdaveis or s.random() < 0.3 else 0
                v.append(regra(s.choice([0, 0, 0, 1]), sinais, s.choice(ACESSOS), s.choice(QUEM)))
            return v

        def rotulo(chance):
            if s.random() > chance:
                return []
            nivel = s.choice([0x1000, 0x2000, 0])
            return [regra(0x11, s.choice([0, 1, 2, 3, 11, 9, 10, 7]), s.choice([1, 1, 3, 0]), sid(16, nivel))]

        # A primeira regra deixa este programa trabalhar, e não se herda.
        d = descritor([regra(0, 0, 0x1F01FF, EU)] + sorteadas(s.randrange(5), True), rotulo(0.25), s.random() < 0.6)
        quais = 4 | (0x10 if d[2] & 0x10 else 0)
        assert a.SetFileSecurityW(str(mae), quais, d), ctypes.get_last_error()
        antes = ler(mae)
        pedido = descritor(sorteadas(s.randrange(4), False), rotulo(0.2)) if s.random() < 0.4 else b""
        b = ctypes.create_string_buffer(pedido, max(len(pedido), 1))
        at = Atributos(ctypes.sizeof(Atributos), ctypes.addressof(b), 0)
        dado = ctypes.byref(at) if pedido else None
        pasta = s.random() < 0.4
        if pasta:
            certo = k.CreateDirectoryW(str(filho), dado)
        else:
            h = k.CreateFileW(str(filho), 0x40000000, 7, dado, 1, 0x80, None)
            certo = h != w.HANDLE(-1).value
            if certo:
                k.CloseHandle(h)
        depois = ler(filho) if certo else None
        if certo:
            # O dono sempre pode trocar as permissões, e sem isso alguns não sairiam.
            assert a.SetFileSecurityW(str(filho), 4, descritor([regra(0, 0, 0x1F01FF, EU)], []))
            (k.RemoveDirectoryW if pasta else k.DeleteFileW)(str(filho))
        mae.rmdir()
        if antes and depois:
            casos.append((pasta, disfarcar(antes), disfarcar(pedido), disfarcar(depois)))
    with open(saida, "wb") as f:
        for pasta, *partes in casos:
            f.write(bytes([pasta]) + b"".join(struct.pack("<H", len(p)) + p for p in partes))
    print(len(casos), "casos,", saida.stat().st_size, "bytes")


main()
