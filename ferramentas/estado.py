"""Mede no Windows as páginas de código com estado (F10) e grava a tabela que a biblioteca usa.

Só chama MultiByteToWideChar e WideCharToMultiByte e anota as respostas. As regras estão em `specs/F10/SPEC.md`; o
formato do arquivo, em `crates/formatos/src/nls/estado.rs`. As páginas ISO-2022 e a HZ usam tabelas que já existem.
"""
import ctypes as C, pathlib, struct
K = C.WinDLL("kernel32"); SAIDA = pathlib.Path(__file__).resolve().parents[1] / "crates/formatos/src/nls/estado.bin"
_largo = (C.c_uint16 * 16)(); _curto = (C.c_ubyte * 16)()
def ida(p, *b, o=0): n = K.MultiByteToWideChar(p, o, bytes(b), len(b), _largo, 16); return list(_largo[:n])
def volta(p, *u): n = K.WideCharToMultiByte(p, 0, (C.c_uint16 * len(u))(*u), len(u), _curto, 16, None, None); return bytes(_curto[:n])
def u16(*v): return struct.pack(f"<{len(v)}H", *v)
def lista(itens): return u16(len(itens)) + b"".join(itens)
LETRAS = [u for u in range(0x80, 0x10000) if not 0xD800 <= u < 0xE000]

def gb18030():
    """As duplas. As de quatro bytes são as outras letras, em ordem."""
    duplas = []
    for a in range(0x81, 0xFF):
        for b in range(0x40, 0xFF):
            if b != 0x7F: (letra,) = ida(54936, a, b); duplas.append(letra)
    outras = sorted(set(LETRAS) - set(duplas)); assert len(set(duplas)) == len(duplas) and len(outras) == 39420
    for i, u in enumerate(outras): b = 0x81 + i // 12600, 0x30 + i // 1260 % 10, 0x81 + i // 10 % 126, 0x30 + i % 10; assert ida(54936, *b) == [u] and volta(54936, u) == bytes(b)
    return u16(*duplas)

def sms(p):
    """Letra de cada byte sozinho e depois do escape (zero se não tem), e os bytes de cada letra."""
    r = b""
    for antes in ([], [0x1B]):
        letras = [ida(p, *antes, b, o=8) or [0] for b in range(128)]; assert all(len(x) == 1 for x in letras); r += u16(*(x[0] for x in letras))
    voltas = {u: v for u in [*range(128), *LETRAS] if (v := volta(p, u)) != b" "}; assert all(len(v) == 1 or v[0] == 0x1B and len(v) == 2 for v in voltas.values())
    return r + lista([u16(u, int.from_bytes(v)) for u, v in voltas.items()])

def iscii(p):
    """Letra de cada byte alto, e as que mudam com o nukta (E9) depois."""
    letras = [ida(p, b)[0] for b in range(0xA0, 0x100)]; juntas = [(b, x[0]) for b in range(0xA1, 0xFB) if b not in (0xE8, 0xEF) and len(x := ida(p, b, 0xE9)) == 1]
    return u16(*letras) + lista([u16(*x) for x in juntas])

def iscii_volta():
    """Escrita (o byte que a escolhe) e bytes de cada letra."""
    r = []
    for u in LETRAS:
        v = volta(57002, u)
        if u < 0xA0 or v == b"?": continue
        escrita, v = (v[1], v[2:]) if v[0] == 0xEF else (0x42, v); assert volta(57003, u) == (b"" if escrita == 0x43 else bytes([0xEF, escrita])) + v
        r.append(struct.pack("<HBH", u, escrita, int.from_bytes(v)))
    return lista(r)

def kana(): return u16(*(int.from_bytes(volta(50220, u)[3:5]) for u in range(0xFF61, 0xFFA0)))

if __name__ == "__main__":
    dados = gb18030() + b"".join(sms(p) for p in range(55000, 55005)) + b"".join(iscii(p) for p in range(57002, 57012)) + iscii_volta() + kana()
    SAIDA.write_bytes(dados); print(len(dados), "bytes")
