"""Funções de Bessel: compara com o Windows os números minúsculos e as ordens altas, e confere o nosso valor com conta exata.

Uso: python testes/diferencial/bessel.py [--casos N] [--semente S]. Precisa do pacote mpmath (só o teste usa).
"""
import argparse, collections, ctypes, math, os, random, shutil, struct, sys
import mpmath as mp

RAIZ = os.path.abspath(os.path.join(os.path.dirname(__file__), "..", ".."))
NOSSA = os.path.join(RAIZ, "target", "sistema", "x86_64-pc-windows-msvc", "release", "ucrtbase.dll")
# Casos que já deram diferença: (função, ordem, x).
FIXOS = [("_y1", 1, x) for x in (4.138625830588513e-309, 3.54e-309, 3.55e-309, 5.56e-309, 5.57e-309, 5e-324)]
FIXOS += [("_y0", 0, x) for x in (5e-324, 1.5e-323, 6.571651719e-314)]
FIXOS += [("_yn", 276, 13.685637102762872), ("_yn", 20, 6.641166187645025e-17), ("_yn", 3, 1e-320), ("_yn", -3, 1e-320), ("_jn", 3, -1e-320), ("_jn", 5, 1e-200), ("_jn", 1000, 100.0), ("_jn", 183, 2.7711328249871507), ("_jn", -234, 8.32023957494733), ("_jn", 365, 38.906817440450624), ("_yn", 633, 153.18552921526282), ("_yn", 1000, 100.0)]
ORDENS = [0, 1, 2, 3, 4, 5, 6, 20, 50, 100]


def chamar(dll, f, n, x):
    dll._clearfp(); dll._errno()[0] = 0
    v = getattr(dll, f)(n, x) if f[2] == "n" else getattr(dll, f)(x)
    # Avisos comparados: excesso (4), divisão por zero (8) e inválido (16).
    return v, dll._errno()[0], dll._statusfp() & 0x1C


def sortear(s):
    f = s.choice(("_j0", "_j1", "_y0", "_y1", "_jn", "_yn"))
    n = int(f[2]) if f[2] != "n" else s.choice((s.choice(ORDENS), s.randrange(300))) * s.choice((1, 1, -1))
    x = s.choice((struct.unpack("<d", struct.pack("<Q", s.getrandbits(52)))[0], 10 ** s.uniform(-309, -300), 10 ** s.uniform(-323, -100), 10 ** s.uniform(-160, 0), s.uniform(0, 300)))
    return f, n, x * s.choice((1, 1, 1, -1))


def fronteira(s):
    """Ordem e x em que a conta do Windows está perto de estourar."""
    while True:
        n = s.randrange(3, 900); x = math.exp(s.uniform(math.log(0.01), math.log(n)))
        if -345 < n * math.log10(x / 2) - math.lgamma(n + 1) / math.log(10) < -285: return s.choice(("_jn", "_yn")), n, x


def exato(f, n, x):
    mp.mp.dps = 40 + max(0, int(math.log10(abs(x))) if x else 0) + abs(n) // 4
    return (mp.besselj if f[1] == "j" else mp.bessely)(n, mp.mpf(x))


def main():
    a = argparse.ArgumentParser(); a.add_argument("--casos", type=int, default=60000); a.add_argument("--exatos", type=int, default=3000); a.add_argument("--semente", type=int, default=1); a = a.parse_args()
    copia = os.path.join(RAIZ, "target", f"nossa_bessel_{os.getpid()}.dll"); shutil.copy(NOSSA, copia)
    lados = [ctypes.CDLL("ucrtbase"), ctypes.CDLL(copia)]
    for d in lados:
        d._errno.restype = ctypes.POINTER(ctypes.c_int)
        for f in ("_j0", "_j1", "_y0", "_y1", "_jn", "_yn"):
            g = getattr(d, f); g.restype = ctypes.c_double; g.argtypes = ([ctypes.c_int] if f[2] == "n" else []) + [ctypes.c_double]
    s = random.Random(a.semente); falhas = 0; imprecisos = 0
    for i in range(a.casos + len(FIXOS)):
        f, n, x = FIXOS[i] if i < len(FIXOS) else fronteira(s) if i % 3 == 0 else sortear(s)
        w, o = (chamar(d, f, n, x) for d in lados); v, u = w[0], o[0]
        if v != v or u != u or math.isinf(v) or math.isinf(u) or v == 0 or u == 0: igual = struct.pack("<d", v) == struct.pack("<d", u)
        else:
            igual = abs(v - u) <= 1e-13 * max(1, abs(v))
            if not igual and f == "_jn" and abs(n) > abs(x): igual = abs(v - u) <= 1e-3; imprecisos += igual  # E6 da A07; o nosso valor é conferido abaixo
        if not igual or w[1:] != o[1:]:
            falhas += 1
            if falhas < 9: print("DIFERENTE", f, n, repr(x), "Windows", w, "nosso", o)
    pior = collections.defaultdict(lambda: [0.0, None])
    for _ in range(a.exatos):
        f, n, _x = sortear(s); x = s.choice((_x, 10 ** s.uniform(-3, 3), 10 ** s.uniform(0, 25) if f[2] != "n" else abs(n) * s.uniform(0.8, 1.2) + 0.1))
        if f[1] == "y": x = abs(x)
        e = exato(f, n, x)
        if not 1e-300 < abs(e) < 1e300: continue
        for lado, d in zip(("Windows", "nosso"), lados):
            v = chamar(d, f, n, x)[0]
            if v != v or math.isinf(v): continue
            u = float(abs(mp.mpf(v) - e) / mp.mpf(math.ulp(float(e))))
            if u > pior[f, lado][0]: pior[f, lado] = [u, (n, x)]
    for (f, lado), (u, onde) in sorted(pior.items()):
        print(f"{f} {lado}: maior erro, {u:.3g} vizinhos em {onde}")
        if lado == "nosso" and u > 1.01: falhas += 1; print("IMPRECISO", f, onde)
    print(f"{a.casos + len(FIXOS)} comparados, {imprecisos} pela regra E6, {a.exatos} conferidos com conta exata, {falhas} falhas")
    sys.stdout.flush(); os._exit(falhas != 0)


main()
