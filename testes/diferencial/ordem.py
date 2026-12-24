"""Confere a ordem dos textos (F10) contra o Windows, com textos sorteados em cada grupo de idiomas.

Uso: cargo build --release -p basculante-ferramentas --bin ordenar
     python ordem.py [semente] [textos por idioma] [idioma...]
"""
import collections, ctypes as C, json, pathlib, random, struct, subprocess, sys
RAIZ = pathlib.Path(__file__).resolve().parents[2]; sys.path.insert(0, str(RAIZ / "ferramentas"))
import ordem
K = ordem.K; PROGRAMA = RAIZ / "target/release/ordenar.exe"
def largo(s): return (C.c_ushort * max(1, len(s)))(*s)
def chave(l, f, a):
    b = (C.c_ubyte * 4096)(); n = K.LCMapStringEx(l, 0x400 | f, largo(a), len(a), b, 4096, None, None, 0); return bytes(b[:n])
def comparar(l, f, a, b): return bytes([K.CompareStringEx(l, f, largo(a), len(a), largo(b), len(b), None, None, None)])
def achar(l, f, a, b):
    n = C.c_int(); i = K.FindNLSStringEx(l, f & 0x7FFFFFFF, largo(a), len(a), largo(b), len(b), C.byref(n), None, None, None); return struct.pack("<ii", i, n.value if i >= 0 else 0)
def windows(p): l, f, a, b = p; return chave(l, f, a) if b is None else achar(l, f, a, b) if f >> 31 else comparar(l, f, a, b)
def nossos(pedidos):
    e = b""; partes = []
    for l, f, a, b in pedidos:
        n = l.encode("utf-16le"); partes.append(struct.pack("<I", len(n) // 2) + n + struct.pack(f"<II{len(a)}H", f, len(a), *a) + (b"\xff" * 4 if b is None else struct.pack(f"<I{len(b)}H", len(b), *b)))
    o = subprocess.run([PROGRAMA], input=b"".join(partes), capture_output=True, check=True).stdout; r = []; i = 0
    while i < len(o): n, = struct.unpack_from("<I", o, i); r.append(o[i + 4 : i + 4 + n]); i += 4 + n
    assert len(r) == len(pedidos); return r

COMUNS = ["aAbBcCdDhHnN\u0301\u0308-' 0", "aÁbé'1 0.²ßæ", "カかｶァー々-ゝヾヷガ", "0123४५०0１１-a", "\u1100\u1161\u11a8가각힣ㄱ", "中文字一丁七々", "iİıIIiĲ㍺\u0307\u0301n"]
# Ideogramas de duas unidades: com e sem peso próprio.
ALTOS = [*([0xD800 + (c >> 10), 0xDC00 + (c & 1023)] for c in (0x10000, 0x10001, 0x100D0, 0x1A6D6, 0x1A6DD, 0x1A700, 0x1B734, 0xF600)), [0xD840], [0xDC00], 0x4E00, 0x3005, 0x301]
OPCOES = [0, 0, 0, 0, 1, 2, 4, 8, 0x10, 0x20, 0x1000, 0x10000, 0x20000, 0x8000000]
def sortear(r, escritas):
    if r.random() < 0.15: letras = [r.choice(range(0x20, 0x3100)) for _ in range(12)]
    else: letras = r.choice(escritas)
    def texto(): return [x for _ in range(r.randint(1, 8)) for x in (r.choice(letras),)]
    a = [u for u in texto()]; b = list(a)
    for _ in range(r.randint(1, 3)):
        i = r.randrange(len(b) + 1)
        if r.random() < 0.5: b[i : i + 1] = [r.choice(letras)]
        elif r.random() < 0.6: b.insert(i, r.choice(letras))
        elif len(b) > 1: del b[min(i, len(b) - 1)]
    achatar = lambda t: [u for x in t for u in (x if isinstance(x, (tuple, list)) else [x])]
    f = r.choice(OPCOES) | r.choice(OPCOES)
    if f & 0x11 == 0x11 or f & 0x22 == 0x22: f = 0
    return f, achatar(a), achatar(b)

def main():
    sys.stdout.reconfigure(encoding="utf-8"); semente = int(sys.argv[1]) if len(sys.argv) > 1 else 1; n = int(sys.argv[2]) if len(sys.argv) > 2 else 1500
    nomes, _ = ordem.idiomas(); por = collections.defaultdict(list)
    for nome, (g, _) in nomes.items(): por[g].append(nome)
    dados = (RAIZ / "crates/formatos/src/nls/ordem.bin").read_bytes(); grupos = ler_grupos(dados); r = random.Random(semente); pedidos = []; de = []
    for g, lista in sorted(por.items()):
        if sys.argv[3:] and not set(sys.argv[3:]) & set(lista): continue
        gr = grupos[g]; escritas = [*(list(map(ord, c)) for c in COMUNS), ALTOS]
        if gr:
            for _ in range(8):
                base = r.sample(gr, min(5, len(gr))); escritas.append(base + [u for x in base for u in x] + [0x301, 0x61])
        for _ in range(n):
            f, a, b = sortear(r, escritas); l = r.choice(lista); pedidos += [(l, f, a, None), (l, f, a, b)]; de += [g, g]
            # A busca não aceita as opções de número e de pontuação como símbolo.
            i = r.randrange(len(a)); v = r.choice([b, a[i : i + r.randint(1, 3)], a[i : i + r.randint(1, 3)]]); pedidos.append((l, 1 << 31 | 0x100000 << r.randrange(4) | f & ~0x10001008, a, v)); de.append(g)
    erros = collections.defaultdict(list)
    for p, g, a in zip(pedidos, de, nossos(pedidos)):
        if a != (w := windows(p)): erros[g, "chave" if p[3] is None else "busca" if p[1] >> 31 else "comparação"].append((p, a.hex(" "), w.hex(" ")))
    print(len(pedidos), "respostas,", sum(map(len, erros.values())), "diferenças")
    for (g, tipo), x in sorted(erros.items()):
        (l, f, a, b), nos, win = min(x, key=lambda y: len(y[0][2]) + len(y[0][3] or [])); print(g, tipo, len(x), repr(l), hex(f), [hex(u)[2:] for u in a], b and [hex(u)[2:] for u in b], "\n   nosso", nos, "\n   deles", win)
    return bool(erros)

def ler_grupos(d):
    """Só as letras que juntas têm peso próprio, de cada ordem."""
    i = 2 + struct.unpack_from("<H", d)[0] * 512; i += 2 + 5 * struct.unpack_from("<H", d, i)[0]; n, = struct.unpack_from("<H", d, i); i += 2; r = {}
    for _ in range(n):
        g = d[i]; i += 2 + (5 if d[i + 1] & 4 else 3) * 512; m, = struct.unpack_from("<H", d, i); i += 2; r[g] = []
        for _ in range(m): i += 3 + 4 * d[i + 2]
        m, = struct.unpack_from("<H", d, i); i += 2
        for _ in range(m): k = d[i]; r[g].append(struct.unpack_from(f"<{k}H", d, i + 1)); i += 1 + 2 * k; i += 1 + 4 * d[i]
    return r
if __name__ == "__main__": sys.exit(main())
