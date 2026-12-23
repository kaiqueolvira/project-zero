"""Gera `recursos.res`, com os recursos do programa de teste `recursos.c`. Formato: "Resource File Formats", da Microsoft."""
import struct
IDIOMAS = {20: (0x16, 0x409), 21: (9, 0x407), 22: (0x409, 0x407, 0x411), 23: (0x809, 0x407), 24: (0x416, 0x409), 25: (0x816, 0x409, 0x407), 26: (0x16, 0), 27: (0x409, 0), 28: (0xC, 0xC0C), 29: (0x411,), 30: (9, 0x409, 0x809),
           31: (0x800, 0x407), 32: (0x7F, 0x407), 33: (0xC0C, 0x1009), 34: (0x400, 0x407), 35: (0x409, 0x411), 36: (0x809, 9), 37: (0x816, 0x16)}
ITENS = [
    (10, 1, 0, b"um neutro"), (10, 1, 0x409, b"um ingles"), (10, 1, 0x416, b"um portugues"), (10, 2, 0x409, b"dois ingles\x34\x12\xbc\x9a\x78\x56"), (10, 3, 0x416, b"tres"), (10, 4, 0x816, b"quatro de Portugal"),
    (10, 5, 0x40C, b"cinco frances"), (10, 5, 0x407, b"cinco alemao"), (10, "NOME", 0, b"por nome"), (10, "AÇÃO", 0, b"nome com acento"), (10, "OUTRO", 0, b"outro nome"), (10, "VAZIO", 0, b""), (10, "minusculo", 0, b"nome minusculo"),
    ("TIPO", 1, 0, b"tipo com nome"), ("TIPO", "NOME", 0, b"tipo e nome"), (300, 7, 0, b"tipo 300"), (7777, 300, 0, b"tipo 7777"), (10, 65535, 0, b"ultimo numero"), (10, "7", 0, b"nome que parece numero"),
    *((10, n, i, f"{n} em {i:x}".encode()) for n, lista in IDIOMAS.items() for i in lista),
]
def nome(x): return struct.pack("<HH", 0xFFFF, x) if isinstance(x, int) else x.encode("utf-16-le") + b"\0\0"
def alinhar(b): return b + b"\0" * (-len(b) % 4)
def item(tipo, numero, idioma, dados):
    meio = alinhar(nome(tipo) + nome(numero)) + struct.pack("<IHHII", 0, 0x30, idioma, 0, 0)
    return alinhar(struct.pack("<II", len(dados), 8 + len(meio)) + meio + dados)
def gerar(): return item(0, 0, 0, b"").replace(struct.pack("<HHI", 0x30, 0, 0), struct.pack("<HHI", 0, 0, 0)) + b"".join(item(*i) for i in ITENS)
