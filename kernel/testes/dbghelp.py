"""Abre um relatório com a biblioteca de depuração do Windows, que é quem define o formato.

Só usa funções públicas: `MiniDumpReadDumpStream`, da dbghelp.
"""

import ctypes as c
import struct
import sys
from pathlib import Path

if __name__ == "__main__":
    b = sys.stdin.buffer.read() if sys.argv[1] == "-" else Path(sys.argv[1]).read_bytes()
    memoria = c.create_string_buffer(b, len(b))
    base = c.addressof(memoria)
    ler = c.WinDLL("dbghelp", use_last_error=True).MiniDumpReadDumpStream
    ler.argtypes = [c.c_void_p, c.c_uint32, c.c_void_p, c.c_void_p, c.c_void_p]
    # Threads, módulos, memória, exceção, sistema, comentário e os nossos acontecimentos.
    for tipo, minimo in {3: 52, 4: 112, 5: 20, 6: 168, 7: 56, 11: 2, 0x10001: 32}.items():
        pasta, onde, n = c.c_void_p(), c.c_void_p(), c.c_uint32()
        certo = ler(base, tipo, c.byref(pasta), c.byref(onde), c.byref(n))
        assert certo, f"o Windows não achou a parte {tipo}: erro {c.get_last_error()}"
        assert n.value >= minimo and base <= onde.value <= base + len(b) - n.value, (tipo, n.value)
        if tipo == 6:
            codigo = struct.unpack_from("<I", c.string_at(onde.value, n.value), 8)[0]
    assert not ler(base, 9, None, None, None), "achou uma parte que não existe"
    print(f"    aberto pela dbghelp do Windows, código {codigo:#x}")
