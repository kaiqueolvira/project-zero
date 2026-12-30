"""Confere com a API de armazenamento do Windows os arquivos que `lercomp --regravar` grava.

Uso: python composto_gravar.py [segundos] [padrão]...       regrava arquivos reais (numa pasta temporária), nas duas versões
     python composto_gravar.py --sorteados [segundos] [semente]   arquivos sorteados, criados pelo Windows, regravados por nós e depois modificados pelo Windows
     python composto_gravar.py --letras                     um fluxo com cada nome de uma letra
     python composto_gravar.py --indice                     arquivos grandes, com extensão do índice
"""
import collections, ctypes as C, glob, os, pathlib, random, struct, subprocess, sys, tempfile, time
from composto_windows import D, Info, LER, O, P, SO_LEITURA, andar, met
CRIAR = 0x1012  # cria, lê e grava, exclusivo
class Opcoes(C.Structure): _fields_ = [("versao", C.c_uint16), ("res", C.c_uint16), ("setor", D), ("modelo", C.c_wchar_p)]
IID = (C.c_ubyte * 16)(0x0B, 0, 0, 0, 0, 0, 0, 0, 0xC0, 0, 0, 0, 0, 0, 0, 0x46)

def criar(f, versao): s = P(); O.StgCreateStorageEx(C.c_wchar_p(str(f)), D(CRIAR), D(5), D(0), C.byref(Opcoes(1, 0, 512 if versao == 3 else 4096, None)), None, IID, C.byref(s)); return s
def abrir(f, modo=0x20): s = P(); O.StgOpenStorage(C.c_wchar_p(str(f)), None, D(modo), None, D(0), C.byref(s)); return s
def fluxo(pasta, nome, dados):
    x = P(); met(pasta, 3, C.c_wchar_p, D, D, D, P)(nome, 0x12, 0, 0, C.byref(x)); n = D()
    if dados: met(x, 4, P, D, P)(dados, len(dados), C.byref(n))
    met(x, 2)()
def subpasta(pasta, nome): x = P(); met(pasta, 5, C.c_wchar_p, D, D, D, P)(nome, 0x12, 0, 0, C.byref(x)); return x
def windows(f):
    s = abrir(f); i = Info(); met(s, 17, P, D)(C.byref(i), 1); r = [("raiz", bytes(i.classe).hex(), f"{i.estado:x}")]
    try: andar(s, "", r)
    finally: met(s, 2)()
    return sorted(r)
def nosso(f): return sorted(tuple(l.split("\t")) for l in subprocess.run([LER, str(f)], capture_output=True).stdout.decode().splitlines()[1:])
def regravar(versao, a, b): return subprocess.run([LER, "--regravar", str(versao), str(a), str(b)], capture_output=True).returncode == 0

def forma(f):
    """Confere no arquivo o que a API não mostra: todo setor usado uma vez só, sobras zeradas, e árvore em ordem e com as cores certas."""
    d = f.read_bytes(); z = 1 << struct.unpack_from("<H", d, 0x1E)[0]; u = lambda p: struct.unpack_from("<I", d, p)[0]; nt = u(0x2C); extras = []; dif = list(struct.unpack_from("<109I", d, 0x4C)); p = u(0x44)
    while p != 0xFFFFFFFE: extras.append(p); l = struct.unpack_from(f"<{z // 4}I", d, (p + 1) * z); dif += l[:-1]; p = l[-1]
    assert len(extras) == u(0x48) and all(x == 0xFFFFFFFF for x in dif[nt:]) and len(d) % z == 0 and (z == 512 or not any(d[512:z]))
    fat = [x for s in dif[:nt] for x in struct.unpack_from(f"<{z // 4}I", d, (s + 1) * z)]; n = len(d) // z - 1; assert all(x == 0xFFFFFFFF for x in fat[n:]) and len(fat) >= n
    usados = collections.Counter(dif[:nt]) + collections.Counter(extras); assert all(fat[s] == 0xFFFFFFFD for s in dif[:nt]) and all(fat[s] == 0xFFFFFFFC for s in extras)
    def cadeia(p, t, conta):
        r = []
        while p != 0xFFFFFFFE: r.append(p); p = t[p]
        conta.update(r); return r
    junta = lambda c: b"".join(d[(s + 1) * z:(s + 2) * z] for s in c)
    ent = cadeia(u(0x30), fat, usados); assert u(0x28) == (len(ent) if z == 4096 else 0); e = junta(ent); mf = cadeia(u(0x3C), fat, usados); assert len(mf) == u(0x40); mfat = list(struct.unpack(f"<{len(mf) * z // 4}I", junta(mf))); minis = collections.Counter()
    E = [struct.unpack_from("<64sHBBIII16sIQQIQ", e, i) for i in range(0, len(e), 128)]; raiz = E[0]; mini = cadeia(raiz[11], fat, usados); assert len(mini) == -(-raiz[12] // z); vistos = set()
    def no(i):
        """Quantas pretas até o fim e os nomes em ordem."""
        if i == 0xFFFFFFFF: return 1, []
        assert i not in vistos; vistos.add(i); x = E[i]; a, na = no(x[4]); b, nb = no(x[5]); assert a == b
        assert x[3] or all(k == 0xFFFFFFFF or E[k][3] for k in x[4:6]); return a + x[3], na + [i] + nb
    pend = [raiz[6]]
    while pend:
        _, ordem = no(pend.pop()); assert all(E[a][1] <= E[b][1] for a, b in zip(ordem, ordem[1:]))
        for i in ordem:
            x = E[i]
            if x[2] == 1: pend.append(x[6]); assert x[11] == x[12] == 0
            else:
                assert x[2] == 2 and x[6] == 0xFFFFFFFF and not any(x[7]) and x[8] == x[9] == x[10] == 0
                pequeno = x[12] < 4096; c = cadeia(x[11], mfat if pequeno else fat, minis if pequeno else usados); assert len(c) == -(-x[12] // (64 if pequeno else z))
                if c and not pequeno and x[12] % z: assert not any(d[(c[-1] + 1) * z + x[12] % z:(c[-1] + 2) * z])
    assert vistos | {0} == {i for i, x in enumerate(E) if x[2]} and all(v == 1 for c in (usados, minis) for v in c.values()) and set(usados) == set(range(n)), "setores"
    assert all(x[4:7] == (0xFFFFFFFF,) * 3 and not any(x[0]) and x[1] == x[3] == 0 for x in E if not x[2])

class Conta:
    def __init__(s): s.n = collections.Counter(); s.d = []
    def ver(s, f, original, d):
        """Regrava nas duas versões e compara o que o Windows lê dos dois lados."""
        for v in (3, 4):
            b = d / f"r{v}.cfb"
            if not regravar(v, f, b): s.d.append((os.path.basename(f), v, "não gravou")); continue
            try: lido = windows(b); forma(b)
            except (OSError, AssertionError, struct.error, IndexError) as e: s.d.append((os.path.basename(f), v, "recusado", repr(e), sys.exc_info()[2].tb_next and sys.exc_info()[2].tb_next.tb_lineno)); continue
            s.n[f"regravados na versão {v}"] += 1; s.n["itens"] += len(lido); s.n["KB"] += sum(int(x[2]) for x in lido if x[0] == "fluxo") // 1000
            if lido != original: s.d.append((os.path.basename(f), v, [x for x in original if x not in lido][:2], [x for x in lido if x not in original][:2]))
    def fim(s): print(dict(s.n), "|", len(s.d), "divergências"); [print("  ", *d) for d in s.d[:10]]; return bool(s.d)

def reais(c, d, limite, pad):
    w = os.environ["WINDIR"]; prazo = time.time() + limite; pad = pad or [w + r"\Installer\*.ms[ip]", os.environ["LOCALAPPDATA"] + r"\Microsoft\Windows\Explorer\*.db", w + r"\System32\*.msc", w + r"\**\*.msi"]
    for f in sorted({f for p in pad for f in glob.glob(p)}, key=os.path.getsize):
        if time.time() > prazo: c.n["não testados por tempo"] += 1; continue
        if os.path.getsize(f) > 60 << 20: c.n["maiores que 60 MB, pulados"] += 1; continue
        try: o = windows(f)
        except OSError: c.n["recusados pelo Windows"] += 1; continue
        c.n["versão do original: %d" % open(f, "rb").read(0x1C)[0x1A]] += 1; c.ver(f, o, d)

def sorteados(c, d, limite, semente):
    r = random.Random(semente); prazo = time.time() + limite; letras = "abcxyzABCXYZ019 .-_éÉçÇßſıİσςΣͅǅʼn日本ￅ\u0250\u1fc3\u1fcc\ua641\ua640\u2c65\u023a\x05\x01"
    def nome(): return "".join(r.choice(letras) for _ in range(r.choice((1, 1, 2, 2, 3, 5, 8, 31))))
    def encher(pasta, fundo):
        for _ in range(r.choice((0, 1, 2, 3, 4, 7, 8, 20, 60)) if fundo else r.choice((0, 1, 5, 12, 40))):
            n = nome()
            try:
                if fundo < 5 and r.random() < 0.12:
                    x = subpasta(pasta, n)
                    if r.random() < 0.5: met(x, 15, P)(bytes(r.randrange(256) for _ in range(16))); met(x, 16, D, D)(r.randrange(1 << 32), 0xFFFFFFFF)
                    encher(x, fundo + 1); met(x, 2)()
                else: t = r.choice((0, 1, 63, 64, 65, 500, 511, 512, 513, 4095, 4096, 4097, 8192, r.randrange(40000))); fluxo(pasta, n, r.randbytes(t))
            except OSError as e:
                if e.winerror & 0xFFFF != 0x50: raise  # 0x50: já existe
    rodada = 0
    while time.time() < prazo:
        rodada += 1; f = d / "o.cfb"; v = r.choice((3, 4)); s = criar(f, v); met(s, 15, P)(bytes(r.randrange(256) for _ in range(16))); met(s, 16, D, D)(r.randrange(1 << 32), 0xFFFFFFFF); encher(s, 0); met(s, 9, D)(0); met(s, 2)(); o = windows(f)
        if nosso(f) != o: c.d.append(("leitura do original", semente, rodada))
        c.n[f"criados pelo Windows na versão {v}"] += 1; c.ver(f, o, d)
        # O Windows continua usando o arquivo que gravamos: apaga, cria e aumenta.
        for v in (3, 4):
            b = d / f"r{v}.cfb"; s = abrir(b, 0x12); quer = []
            topo = [x[1] for x in o if x[0] != "raiz" and "/" not in x[1]]; bruto = lambda t: struct.pack("<" + "H" * len(u), *u).decode("utf-16-le", "surrogatepass") if (u := desescapar(t)) else ""
            for x in r.sample(topo, len(topo) // 2): met(s, 12, C.c_wchar_p)(bruto(x))
            for i in range(r.randrange(20)): fluxo(s, f"novo {i}", r.randbytes(r.choice((10, 3000, 5000, 30000))))
            met(s, 9, D)(0); met(s, 2)(); c.n["modificados pelo Windows"] += 1
            if windows(b) != nosso(b): c.d.append(("depois de modificado", v, semente, rodada))
def desescapar(t):
    r = []; i = 0
    while i < len(t): r.append(int(t[i + 2:i + 6], 16) if t[i] == "\\" else ord(t[i])); i += 6 if t[i] == "\\" else 1
    return r

def letras(c, d):
    f = d / "l.cfb"; s = criar(f, 4)
    for i in range(1, 0x10000):
        try: fluxo(s, chr(i), b"")
        except OSError: c.n["nomes que o Windows recusa ou repete"] += 1
    met(s, 9, D)(0); met(s, 2)(); assert regravar(3, f, d / "r.cfb"); forma(d / "r.cfb") if sys.setrecursionlimit(5000) is None else None
    s = abrir(d / "r.cfb"); o = windows(f); c.n["nomes"] = len(o) - 1
    for x in o:
        if x[0] == "fluxo":
            y = P(); n = "".join(chr(u) for u in desescapar(x[1]))
            try: met(s, 4, C.c_wchar_p, P, D, D, P)(n, None, SO_LEITURA, 0, C.byref(y)); met(y, 2)()
            except OSError: c.d.append(("não achou", x[1]))
    met(s, 2)()
    if windows(d / "r.cfb") != o: c.d.append(("lista diferente",))

def indice(c, d):
    r = random.Random(7)
    # 109 setores de tabela cobrem 6,9 MB; cada extensão, mais 7,9 MB.
    for mb in (6.7, 6.8, 6.81, 6.86, 6.9, 9, 14.7, 15, 24):
        f = d / "g.cfb"; s = criar(f, 3); total = int(mb * (1 << 20))
        while total > 0: t = min(total, r.randrange(1 << 20, 3 << 20)); fluxo(s, f"f{total}", r.randbytes(t)); total -= t
        fluxo(s, "pequeno", b"abc"); met(s, 9, D)(0); met(s, 2)(); c.ver(f, windows(f), d)
        c.n["com extensão do índice"] += struct.unpack_from("<I", (d / "r3.cfb").read_bytes()[:512], 0x48)[0] > 0
        if nosso(f) != nosso(d / "r3.cfb"): c.d.append(("leitura", mb))

if __name__ == "__main__":
    sys.stdout.reconfigure(encoding="utf-8"); v = sys.argv[1:]; c = Conta()
    with tempfile.TemporaryDirectory() as d:
        d = pathlib.Path(d)
        if v[:1] == ["--sorteados"]: sorteados(c, d, float(v[1]) if len(v) > 1 else 40, int(v[2]) if len(v) > 2 else 1)
        elif v == ["--letras"]: letras(c, d)
        elif v == ["--indice"]: indice(c, d)
        else: reais(c, d, float(v[0]) if v else 40, v[1:])
    sys.exit(c.fim())
