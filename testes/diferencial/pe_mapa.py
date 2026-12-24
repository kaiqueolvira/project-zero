"""Pergunta ao Windows como ele mapeia executáveis montados aqui, bons e ruins, e compara com `lerpe --mapa`.

Uso: python pe_mapa.py [segundos] [semente]    cabeçalhos e seções sorteados
     python pe_mapa.py --sistema [segundos]    arquivos do Windows
     python pe_mapa.py --importacoes           onde a tabela de importações termina
Só cria a seção de imagem e olha os bytes: nada é executado. Em `--importacoes` a DLL montada não tem ponto de entrada. A comparação do conteúdo é feita antes das relocações.
"""
import collections, ctypes as C, glob, os, pathlib, random, struct, subprocess, sys, tempfile, time
LER = os.environ.get("LERPE") or str(pathlib.Path(__file__).resolve().parents[2] / "target/release/lerpe.exe")
K = C.WinDLL("kernel32", use_last_error=True); P, D = C.c_void_p, C.c_uint32
K.CreateFileW.restype = K.CreateFileMappingW.restype = K.MapViewOfFile.restype = P
K.CreateFileW.argtypes = [C.c_wchar_p, D, D, P, D, D, P]; K.CreateFileMappingW.argtypes = [P, P, D, D, D, P]
K.MapViewOfFile.argtypes = [P, D, D, D, C.c_size_t]; K.UnmapViewOfFile.argtypes = K.CloseHandle.argtypes = [P]; K.VirtualQuery.argtypes = [P, P, C.c_size_t]
class Regiao(C.Structure): _fields_ = [("base", P), ("dona", P), ("p", D), ("x", C.c_uint16), ("tam", C.c_size_t), ("est", D), ("prot", D), ("tipo", D)]

def windows(f):
    """(erro, bytes por região legível)"""
    h = K.CreateFileW(str(f), 0x80000000, 7, None, 3, 0, None); s = K.CreateFileMappingW(h, None, 0x1000002, 0, 0, None); r = C.get_last_error(), {}
    if s:
        v = K.MapViewOfFile(s, 4, 0, 0, 0); r = C.get_last_error(), {}
        if v:
            a = v; r = 0, {}
            while True:
                m = Regiao(); K.VirtualQuery(a, C.byref(m), C.sizeof(m))
                if m.dona != v: break
                if m.est == 0x1000 and m.prot & 0xEE: r[1][a - v] = C.string_at(a, m.tam)
                a += m.tam
            K.UnmapViewOfFile(v)
        K.CloseHandle(s)
    K.CloseHandle(h); return r

def nosso(arqs):
    r = {}
    for l in subprocess.run([LER, "--mapa", *map(str, arqs)], capture_output=True).stdout.decode().splitlines():
        c = l.split("\t")
        if c[0] == "arquivo": atual = r[c[1]] = []
        elif c[0] == "erro": r[list(r)[-1]] = c[1]
        else: atual.append([int(x, 16) for x in c[1:]])
    return r

def montar(r, v):
    """Cabeçalhos quase sempre válidos, com de zero a três defeitos."""
    d = bytearray(0x3000); d[:2] = b"MZ"; largo = r.random() < 0.6; to = 240 if largo else 224; n = r.choice((1, 1, 2, 3)); ali = r.choice((0x1000,) * 6 + (0x2000, 0x10000, 0x200, 0x20)); arq = ali if ali < 0x1000 else r.choice((0x200, 0x200, 0x1000)); pe = r.choice((0x40, 0x40, 0x48, 0x80, 0xF0)); fim_cab = pe + 24 + to + n * 40; cab = r.choice((0x200, 0x400, fim_cab))
    for i in range(0x200, len(d), 4): struct.pack_into("<I", d, i, r.randrange(1 << 32))
    teto = lambda x, a: -(-x // a) * a
    pos = teto(cab, max(arq, 0x200)); end = teto(cab, ali) if ali >= 0x1000 else pos; secs = []
    for i in range(n):
        tam = r.choice((0x200, 0x400, 0x600, 0x1200, r.randrange(1, 0x900))); mem = r.choice((0, 1, 0x100, tam, tam, tam + 1, 0x1000, 0x1001, 0x2345)) if ali >= 0x1000 else r.choice((0, tam, max(1, tam - 9)))
        if ali < 0x1000: end = pos
        p = pos if r.random() < 0.9 else r.choice((0, pos + 1, pos + 0x10, pos + 0x1FF)); t = tam if r.random() < 0.9 else 0
        if ali < 0x1000: p = pos; t = tam
        secs.append([end, mem, t, p]); end = teto(end + (mem or t), ali); pos = teto(pos + tam, max(arq, 0x200)) if ali >= 0x1000 else end
    img = end; k = dict(maq=0x8664 if largo else 0x14C, magic=0x20B if largo else 0x10B, carac=0x2022, base=0x10000000, ali=ali, arq=arq, img=img, cab=cab, ndir=16, nsec=n, to=to, pe=pe, entrada=0x1000, sub=3, loader=0); fim = max([p + t for _, _, t, p in secs] + [cab])
    defeitos = []
    for _ in range(r.choice((0, 0, 1, 1, 1, 2, 3))):
        x = r.choice(list(k) + ["sec"] * 8 + ["fim"] * 2); defeitos.append(x)
        if x == "sec":
            s = r.choice(secs); i = r.randrange(4); s[i] = max(0, r.choice((0, 1, s[i] + 1, s[i] - 1, s[i] + 0x200, s[i] - 0x200, s[i] + 0x1000, s[i] - 0x1000, 0xFFFFF000, 0xFFFFFFFF, 0x80000000))) & 0xFFFFFFFF; defeitos[-1] += " " + ("end", "mem", "tam", "pos")[i]
        elif x == "fim": fim = max(0x40, fim + r.choice((-1, -0x200, -r.randrange(0x800), 1, 0x300)))
        elif x == "pe": pass
        elif x == "maq": k[x] = r.choice((0x14C, 0x8664, 0xAA64, 0, 0x1C4, 0x1C0, 0x200))
        elif x == "magic": k[x] = r.choice((0x10B, 0x20B, 0x107))
        elif x == "base": k[x] = r.choice((0, 0x1000, 0x10000, 0x7FFF0000, 0xFFFF0000))
        elif x == "nsec": k[x] = r.choice((0, n - 1, n + 1))
        elif x == "to": k[x] = r.choice((to - 8, to + 8, to - 128, 96, 112, 0))
        elif x in ("ali", "arq"): k[x] = r.choice((0, 1, 0x10, 0x20, 0x100, 0x200, 0x400, 0x800, 0x1000, 0x1001, 0x2000, 0x3000, 0x10000))
        elif x == "carac": k[x] = r.choice((0, 2, 0x20, 0x2000, 3, 0x103, 0x1002))
        elif x in ("ndir", "sub", "loader"): k[x] = r.randrange(20)
        else: k[x] = max(0, r.choice((0, 1, k[x] + 1, k[x] - 1, k[x] + 0x1000, k[x] - 0x1000, k[x] + 0x200, k[x] // 2)))
    # Com o cabeçalho curto, a segunda seção cobriria os diretórios de relocações e .NET, que o Windows confere à parte.
    if n > 1: k["to"] = max(k["to"], to)
    fim = max(fim, k["pe"] + 24 + k["to"] + n * 40)  # cabeçalho cortado é um limite conhecido da spec
    pe = k["pe"]; struct.pack_into("<I", d, 0x3C, pe); d[pe:pe + 4] = b"PE\0\0"; struct.pack_into("<HHIIIHH", d, pe + 4, k["maq"], k["nsec"], 0, 0, 0, k["to"], k["carac"]); o = pe + 24
    struct.pack_into("<H", d, o, k["magic"]); struct.pack_into("<I", d, o + 16, k["entrada"]); struct.pack_into("<Q" if largo else "<I", d, o + (24 if largo else 28), k["base"]); struct.pack_into("<II", d, o + 32, k["ali"], k["arq"])
    struct.pack_into("<HHHH", d, o + 40, 6, 0, 0, 0); struct.pack_into("<HHI", d, o + 48, 6, 0, 0); struct.pack_into("<II", d, o + 56, k["img"], k["cab"]); struct.pack_into("<HH", d, o + 68, k["sub"], 0x140); struct.pack_into("<II", d, o + (104 if largo else 88), k["loader"], k["ndir"])
    for i, (e, m, t, p) in enumerate(secs): struct.pack_into("<8sIIIIIIHHI", d, o + k["to"] + i * 40, b".s%d" % i, m, e, t, p, 0, 0, 0, 0, 0x40000040)
    return bytes(d[:fim]), defeitos, (k, secs, fim)

def comparar(d, w, n):
    """Texto da diferença, ou nada."""
    if w[0] or isinstance(n, str): return None if w[0] and isinstance(n, str) else f"Windows {w[0] or 'aceita'}, nós: {n if isinstance(n, str) else 'aceitamos'}"
    for a, b in w[1].items():
        e = bytearray(len(b))
        for end, pos, tam in n:
            i, f = max(end, a), min(end + tam, a + len(b))
            if i < f: e[i - a:f - a] = d[pos + i - end:pos + f - end]
        if a == 0 and struct.unpack_from("<I", d, struct.unpack_from("<I", d, 0x3C)[0] + 56)[0] >= 0x1000:  # nas seções sem dados, o Windows zera a posição no cabeçalho
            p = struct.unpack_from("<I", d, 0x3C)[0]; t = p + 24 + struct.unpack_from("<H", d, p + 20)[0]
            for i in range(struct.unpack_from("<H", d, p + 6)[0]):
                if struct.unpack_from("<I", d, t + i * 40 + 16)[0] == 0: e[t + i * 40 + 20:t + i * 40 + 24] = bytes(4)
        if a == 0:  # o Windows escreve no cabeçalho a base que escolheu
            q = struct.unpack_from("<I", d, 0x3C)[0] + 24; q, t = (q + 24, 8) if d[q + 1] == 2 else (q + 28, 4); b = b[:q] + bytes(e[q:q + t]) + b[q + t:]
        if e != b: i = next(i for i in range(len(b)) if b[i] != e[i]); return f"conteúdo em {a + i:x}: {b[i:i + 4].hex()} e não {e[i:i + 4].hex()}"

def importacoes():
    """O Windows liga as mesmas importações que nós listamos? Cada descritor importa uma função conhecida."""
    K.LoadLibraryExW.restype = K.GetProcAddress.restype = P; K.LoadLibraryExW.argtypes = [C.c_wchar_p, P, D]; K.GetProcAddress.argtypes = [P, C.c_char_p]; K.FreeLibrary.argtypes = [P]
    alvo = K.GetProcAddress(K.LoadLibraryExW("kernel32.dll", None, 0), b"GetTickCount"); dif = total = 0
    with tempfile.TemporaryDirectory() as t:
        for i, lista in enumerate((0x1600, 0, 0x1620, 0x9000, 0x2008, 0x1FF8)):
            for j, nome in enumerate((0x1400, 0)):
                for k, ends in enumerate((0x1700, 0)):
                    d = bytearray(0x1200); d[:2] = b"MZ"; struct.pack_into("<I", d, 0x3C, 0x40); d[0x40:0x44] = b"PE\0\0"; struct.pack_into("<HHIIIHH", d, 0x44, 0x8664, 1, 0, 0, 0, 240, 0x2022); struct.pack_into("<H", d, 0x58, 0x20B); struct.pack_into("<QIIHHIHHIII", d, 0x70, 0x10000000, 0x1000, 0x200, 6, 0, 0, 6, 0, 0, 0x2000, 0x200); struct.pack_into("<HH", d, 0x9C, 3, 0x140); struct.pack_into("<I", d, 0xC4, 16); struct.pack_into("<II", d, 0xD0, 0x1000, 80)
                    struct.pack_into("<8sIIIIIIHHI", d, 0x148, b".dado", 0x1000, 0x1000, 0x1000, 0x200, 0, 0, 0, 0, 0xC0000040); a = lambda x: x - 0xE00
                    d[a(0x1400):a(0x140D)] = b"kernel32.dll\0"; d[a(0x1502):a(0x150F)] = b"GetTickCount\0"
                    for x in (0x1600, 0x1700, 0x1800, 0x1900): struct.pack_into("<QQ", d, a(x), 0x1500, 0)
                    for n, (l, m, e) in enumerate(((0x1600, 0x1400, 0x1800), (lista, nome, ends), (0x1600, 0x1400, 0x1900))): struct.pack_into("<IIIII", d, a(0x1000) + n * 20, l, 0, 0, m, e)
                    f = os.path.join(t, f"i{i}{j}{k}.dll"); pathlib.Path(f).write_bytes(d); h = K.LoadLibraryExW(f, None, 0); w = [struct.unpack("<Q", C.string_at(h + x, 8))[0] == alvo for x in (0x1700, 0x1800, 0x1900)].count(True) if h else "erro"; h and K.FreeLibrary(h)
                    n = subprocess.run([LER, f], capture_output=True).stdout.decode().count("importa\t"); total += 1
                    if n != w: dif += 1; print("   lista", hex(lista), "nome", hex(nome), "endereços", hex(ends), "Windows", w, "nós", n)
    print(f"{total} tabelas de importação | {dif} divergências"); return dif

def main():
    sys.stdout.reconfigure(encoding="utf-8"); v = sys.argv[1:]
    if v == ["--importacoes"]: sys.exit(bool(importacoes()))
    sistema = v[:1] == ["--sistema"]; v = v[sistema:]; prazo = time.time() + (float(v[0]) if v else 30); c = collections.Counter(); difs = collections.Counter(); ex = {}
    if sistema:
        w = os.environ["WINDIR"]; arqs = [f for p in (r"\System32\*.dll", r"\System32\*.exe", r"\System32\drivers\*.sys", r"\SysWOW64\*.dll") for f in glob.glob(w + p)]; arqs = [f for i in range(37) for f in arqs[i::37]]
        for i in range(0, len(arqs), 40):
            if time.time() > prazo: c["sem tempo"] += len(arqs) - i; break
            for f, n in nosso(arqs[i:i + 40]).items():
                x = windows(f); c["recusados pelo Windows" if x[0] else "mapeados"] += 1
                if bool(x[0]) != isinstance(n, str): difs[f] += 1; ex[f] = (x[0], n)
    else:
        r = random.Random(int(v[1]) if len(v) > 1 else 1)
        with tempfile.TemporaryDirectory() as t:
            t = pathlib.Path(t); num = 0
            while time.time() < prazo:
                lote = {}
                for _ in range(50): num += 1; f = t / f"{num}.dll"; m = montar(r, 0); f.write_bytes(m[0]); lote[str(f)] = m
                n = nosso(lote)
                for f, (d, defs, tudo) in lote.items():
                    w = windows(f); os.unlink(f); c["recusados pelo Windows" if w[0] else "mapeados"] += 1; x = comparar(d, w, n[f])
                    if x: g = (x if x.startswith("W") else "conteúdo", " ".join(sorted(defs))); difs[g] += 1; ex.setdefault(g, (x, {k: hex(v) for k, v in tudo[0].items()}, [[hex(i) for i in s] for s in tudo[1]], hex(tudo[2])))
    print(dict(c), f"| {sum(difs.values())} divergências")
    for g, q in difs.most_common(14): print("  ", q, g, *ex[g])
    sys.exit(bool(difs))
if __name__ == "__main__": main()
