"""Compara com o Windows a leitura e a escrita das 24 páginas de código com estado (F10).

Uso: python testes/diferencial/paginas.py [semente] [textos por página] [página]
Com a semente 1, primeiro toda letra, todo byte e todo par de bytes; depois, textos sorteados com e sem espaço de sobra. Só roda no Windows, com
`cargo build --release -p basculante-ferramentas` feito antes.
"""
import ctypes as C, pathlib, random, struct, subprocess, sys
RAIZ = pathlib.Path(__file__).resolve().parents[2]; K = C.WinDLL("kernel32", use_last_error=True)
PAGINAS = [50220, 50221, 50222, 50225, 50227, 50229, 52936, 54936, *range(55000, 55005), *range(57002, 57012), 65000]
RECUSAM = {54936, *range(55000, 55005)}; ESTADOS = {0: 0, 122: 1, 1113: 2}; NADA = 0x7777; SOBRA = 200

def windows(p, cabe, recusar, escrever, t):
    """Estado e o que foi gravado."""
    if escrever: de = (C.c_uint16 * (len(t) + 1))(*t); para = (C.c_ubyte * (cabe or SOBRA))(); C.set_last_error(0); n = K.WideCharToMultiByte(p, 0x80 * recusar, de, len(t), para, cabe or SOBRA, None, None)
    else: para = (C.c_uint16 * (cabe or SOBRA))(*[NADA] * (cabe or SOBRA)); C.set_last_error(0); n = K.MultiByteToWideChar(p, 8 * recusar, bytes(t), len(t), para, cabe or SOBRA)
    return ESTADOS[C.get_last_error()], n, list(para)

def nossos(pedidos):
    entra = b"".join(struct.pack("<5I", p, c, r, e, len(t)) + (struct.pack(f"<{len(t)}H", *t) if e else bytes(t)) for p, c, r, e, t in pedidos)
    s = subprocess.run([str(RAIZ / "target/release/converter.exe")], input=entra, capture_output=True, check=True).stdout; i = 0; r = []
    for _, _, _, e, _ in pedidos:
        estado, n = struct.unpack_from("<2I", s, i); i += 8; r.append((estado, list(struct.unpack_from(f"<{n}{'B' if e else 'H'}", s, i)))); i += n * (1 if e else 2)
    return r

BASE = [b"!", b"0", b"A", b" ", b"~", b"\n", b"\0", b"$", b"(", b"\x7f", b"\x80", b"\x8e", b"\xb1", b"\xff", b"\x1b", b"-", b"/"]
def pedacos(p):
    """Bytes que aparecem mais no sorteio desta página."""
    if p < 50230: return BASE + [b"\x1b" + x for x in (b"(B", b"(J", b"(I", b"$@", b"$B", b"$(@", b"$(B", b"$(D", b"$)A", b"$)C", b"$)G", b"$*H", b"$A", b"(")] * 2 + [b"\x0e", b"\x0f", b"!!", b"0!", b"$\"", b"F|"] * 2
    if p == 52936: return BASE + [b"~{", b"~}", b"~~", b"~\n", b"!!", b"0!", b"\xb0\xa1", b"\xa1"] * 2
    if p == 54936: return BASE + [bytes(R.choices(b"\x81\x84\x90\xe3\xfe\x30\x31\x39\x40\x7e", k=4)), b"\x81\x30\x81\x30", b"\x90\x30\x81\x30", b"\xe3\x32\x9a\x35", b"\xe3\x32\x9a\x36", b"\x84\x31\xa4\x39", b"\x84\x31\xa5\x30", b"\xb0\xa1", b"\x81"]
    if p < 57000: return BASE + [b"\x1b" + bytes([R.randrange(256)]) for _ in range(9)] + [bytes([R.randrange(128)]) for _ in range(9)]
    if p < 60000: return BASE[:6] + [bytes([R.randrange(0xA0, 256)]) for _ in range(12)] + [b"\xe8", b"\xe9", b"\xef", b"\xf0", b"\xb8", b"\xbf", b"\xa1", b"\xea"] * 2 + [bytes([0xEF, x]) for x in range(0x3F, 0x4D)] + [b"\x1b(B", b"\x80", b"\xff", b"\xf0\xb8", b"\xf0\xbf", b"\xb3\xe9", b"\xe8\xe8"]
    return BASE + [b"+", b"+AOE", b"A6Q", b"+2D3eAA", b"-", b"+-", b"q"] * 2
def letras(p):
    comuns = [97, 32, 10, 0, 126, 43, 45, 0x7F, 0x80, 0xE1, 0x4E00, 0x3042, 0xFF71, 0xFF9E, 0x7E8A, 0x4E02, 0xAC00, 0x5F00, 0x20AC, 0xD83D, 0xDE00, 0xDC00, 0xE000, 0xF8D8, 0xF8F7]
    if 57000 < p < 60000: comuns += [0x94D, 0x9CD, 0xB4D, 0x200C, 0x200D, 0x964, 0x915, 0x93C, 0x958, 0x995, 0xB15, *(R.randrange(0x900, 0xD80) for _ in range(20))] * 2
    return comuns + [R.randrange(65536) for _ in range(6)]

if __name__ == "__main__":
    semente = int(sys.argv[1]) if len(sys.argv) > 1 else 1; n = int(sys.argv[2]) if len(sys.argv) > 2 else 4000; R = random.Random(semente); total = ruins = 0
    for p in [int(p) for p in sys.argv[3:]] or PAGINAS:
        pedidos = [(p, 0, r, 1, [u]) for r in range(1 + (p in RECUSAM)) for u in range(65536)] + [(p, 0, r, 0, [b]) for r in range(1 + (p in RECUSAM)) for b in range(256)] if semente == 1 else []
        pedidos += [(p, 0, 0, 0, [a, b]) for a in range(256) for b in range(256)] if semente == 1 else []
        for _ in range(n):
            e = R.random() < .5; r = int(p in RECUSAM and R.random() < .4); cabe = R.choice((0, 0, R.randint(1, 12)))
            t = [R.choice(letras(p)) for _ in range(R.randint(1, 14))] if e else list(b"".join(R.choice(pedacos(p)) for _ in range(R.randint(1, 14))))
            pedidos.append((p, cabe, r, int(e), t))
        erros = []
        for pedido, (estado, nosso) in zip(pedidos, nossos(pedidos)):
            dele, k, para = windows(*pedido); total += 1
            # Sem espaço, a função devolve zero, mas o que já foi gravado fica.
            if not pedido[3]: ok = estado == dele and para[:len(nosso)] == nosso and (estado != 0 or k == len(nosso)) and (len(nosso) == len(para) or para[len(nosso)] == (0 if p < 50230 and not nosso else NADA))
            else: ok = estado == dele and para[:len(nosso)] == nosso and not any(para[len(nosso):]) and (estado != 0 or k == len(nosso))
            if not ok: erros.append((pedido, (estado, nosso), (dele, para[:k or 14])))
        ruins += len(erros)
        if erros:
            erros.sort(key=lambda x: len(x[0][4])); print(p, len(erros), "diferenças")
            for (_, c, r, e, t), a, b in erros[:4]: print("  ", "escrita" if e else "leitura", "espaço", c, "recusa" * r, *("%x" % x for x in t), "| nosso", a[0], *("%x" % x for x in a[1]), "| deles", b[0], *("%x" % x for x in b[1]))
    print(total, "respostas,", ruins, "diferenças"); sys.exit(ruins != 0)
