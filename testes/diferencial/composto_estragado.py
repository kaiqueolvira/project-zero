"""Estraga arquivos compostos criados pelo Windows e compara o que nós e ele ainda lemos: itens, erros no meio da lista e cada fluxo.

Uso: python composto_estragado.py [segundos] [semente]              um campo por vez num arquivo pequeno
     python composto_estragado.py --sorteados [segundos] [semente]  árvores sorteadas com até 20 mudanças juntas, e cortes
     python composto_estragado.py --cadeias [segundos] [semente]    fluxos partidos em muitos trechos, com marcas de fim no meio
     python composto_estragado.py --indice [segundos] [semente]     arquivo de 7,5 MB, com a extensão do índice estragada
     python composto_estragado.py --estavel [segundos] [semente]    só o Windows: repete cada leitura, reabrindo o arquivo, sem reabrir, e em pedaços
     python composto_estragado.py --arquivo <arquivo>               mostra as duas leituras de um arquivo guardado
Cada fluxo é lido numa chamada só: com a cadeia quebrada, a resposta do Windows muda se o fluxo for lido em pedaços e, raramente, pelo que ele leu antes. Por isso o arquivo é reaberto.
Os arquivos diferentes ficam em target/estragados.
"""
import collections, ctypes as C, pathlib, random, struct, subprocess, sys, tempfile, time, zlib
from composto_gravar import criar, fluxo, subpasta
from composto_windows import D, Info, LER, O, P, esc
FIM, NADA = 0xFFFFFFFE, 0xFFFFFFFF
FUNDO, LINHAS = 9, 60
GUARDAR = pathlib.Path(LER).parents[1] / "estragados"

def met(o, i, *t):  # como em composto_windows, mas devolve o código em vez de lançar exceção
    f = C.cast(C.cast(o, C.POINTER(P))[0], C.POINTER(P))[i]
    return lambda *a: C.WINFUNCTYPE(C.c_ulong, P, *t)(f)(o, *a)
def abrir(f):
    g = C.WinDLL("ole32").StgOpenStorage; g.restype = C.c_ulong; s = P()
    return g(C.c_wchar_p(str(f)), None, D(0x20), None, D(0), C.byref(s)), s
def pasta(p, nome): x = P(); return met(p, 6, C.c_wchar_p, P, D, P, D, P)(nome, None, 0x10, None, 0, C.byref(x)), x
def soltar(l): [met(x, 2)() for x in reversed(l)]
def ler_fluxo(f, caminho, tamanho, pedido, codigos, aberta=None, pedaco=0):
    k, s = (0, aberta) if aberta else abrir(f); ab = [] if aberta else [s]
    try:
        for n in () if aberta else caminho[:-1]:
            k, s = pasta(s, n)
            if k: return None
            ab.append(s)
        x = P(); k = met(s, 4, C.c_wchar_p, P, D, D, P)(caminho[-1], None, 0x10, 0, C.byref(x))
        if k: codigos[f"abrir fluxo {k:08X}"] += 1; return None
        ab.append(x); q = min(tamanho, pedido)
        if pedaco:
            tudo = b""; b = C.create_string_buffer(pedaco); n = D()
            while len(tudo) < q and not (k := met(x, 3, P, D, P)(b, min(pedaco, q - len(tudo)), C.byref(n))) and n.value: tudo += b.raw[:n.value]
            return None if k else (str(len(tudo)), f"{zlib.crc32(tudo):08x}")
        b = C.create_string_buffer(q or 1); n = D(); k = met(x, 3, P, D, P)(b, q, C.byref(n))
        if k: codigos[f"ler {k:08X}"] += 1; return None
        return str(n.value), f"{zlib.crc32(b.raw[:n.value]):08x}"
    finally: soltar(ab)
def windows(f, pedido, codigos, reabrir=True, pedaco=0):
    k, s = abrir(f)
    if k: codigos[f"abrir arquivo {k:08X}"] += 1; return None
    i = Info(); met(s, 17, P, D)(C.byref(i), 1); r = [("raiz", bytes(i.classe).hex(), f"{i.estado:x}")]; ab = [s]
    def andar(p, prefixo, caminho):
        e = P(); met(p, 11, D, P, D, P)(0, None, 0, C.byref(e)); ab.append(e)
        while len(r) < LINHAS:
            i = Info(); n = D(); k = met(e, 3, D, P, P)(1, C.byref(i), C.byref(n))
            if k == 1: break
            if k or len(caminho) == FUNDO:
                if k: codigos[f"listar {k:08X}"] += 1
                r.append(("falha", prefixo[:-1])); break
            nome = C.wstring_at(i.nome); O.CoTaskMemFree(P(i.nome)); c = prefixo + esc(nome.encode("utf-16-le", "surrogatepass"))
            if i.tipo == 1:
                k, x = pasta(p, nome); r.append(("pasta", c, bytes(i.classe).hex(), f"{i.estado:x}", str(i.cri), str(i.alt)) + (("erro",) if k else ()))
                if k: codigos[f"abrir pasta {k:08X}"] += 1
                else: ab.append(x); andar(x, c + "/", caminho + [nome])
            else: r.append(("fluxo", c) + (ler_fluxo(f, caminho + [nome], i.tam, pedido, codigos, None if reabrir else p, pedaco) or (str(i.tam), "erro")))
    andar(s, "", []); soltar(ab); return r[:LINHAS]
def nosso(fs, pedido):
    """Uma leitura por arquivo; o motivo do erro não é comparado."""
    r = []
    for l in subprocess.run([LER, "--limites", str(FUNDO), str(LINHAS), str(pedido), *map(str, fs)], capture_output=True).stdout.decode().splitlines():
        c = tuple(l.split("\t"))
        if c[0] == "arquivo": r.append([])
        elif c[0] == "erro": r[-1] = None
        else: r[-1].append(c[:2] if c[0] == "falha" else tuple("erro" if x.startswith("erro: ") else x for x in c))
    return [x and x[:LINHAS] for x in r]

class Arquivo:
    def __init__(s, d):
        s.d = bytes(d); s.z = 1 << d[0x1E]; s.fat = s.pos(s.u(0x4C)); s.n = len(d) // s.z - 1; s.mfat = s.pos(s.u(0x3C)); s.ent = []; x = s.u(0x30)
        while x != FIM: s.ent += range(s.pos(x), s.pos(x) + s.z, 128); x = s.u(s.pos(s.u(0x4C + x * 4 // s.z * 4)) + x * 4 % s.z)
        s.vivos = [i for i, p in enumerate(s.ent) if s.d[p + 66]]
    def u(s, p): return struct.unpack_from("<I", s.d, p)[0]
    def pos(s, x): return (x + 1) * s.z
    def com(s, trocas):
        d = bytearray(s.d)
        for p, k, v in trocas: d[p:p + k] = (v & ((1 << 8 * k) - 1)).to_bytes(k, "little")
        return bytes(d)
def corrida(tabela, x, fim):
    """Faz os setores de x até o fim da tabela ficarem em sequência, para a cadeia sair dela."""
    return tabela + x * 4, (fim - x) * 4, int.from_bytes(struct.pack(f"<{fim - x}I", *range(x + 1, fim + 1)), "little")
CAB = {0: "assinatura", 8: "classe", 0x18: "versão menor", 0x1A: "versão", 0x1C: "ordem", 0x1E: "expoente", 0x20: "mini expoente", 0x22: "reservado", 0x28: "nº entradas", 0x2C: "nº tabela", 0x30: "1º entradas", 0x34: "transação", 0x38: "limite", 0x3C: "1º minitabela", 0x40: "nº minitabela", 0x44: "1º extensão", 0x48: "nº extensão", 0x4C: "índice[0]", 0x50: "índice livre"}
ENT = {0: "nome", 64: "tamanho do nome", 66: "tipo", 67: "cor", 68: "esquerda", 72: "direita", 76: "filha", 80: "classe", 96: "estado", 100: "criação", 108: "alteração", 116: "1º setor", 120: "tamanho", 124: "tamanho alto"}

def fechar(f, s): met(s, 9, D)(0); met(s, 2)(); return Arquivo(f.read_bytes())
def um_campo(f, r):
    base = []
    for v in (3, 4):
        s = criar(f, v); p = subpasta(s, "pasta"); fluxo(p, "dentro", b"d" * 100); fluxo(p, "vazio", b""); met(p, 2)()
        for n, k in (("a", 10), ("bb", 64), ("ccc", 4096), ("dddd", 9000), ("e", 700)): fluxo(s, n, r.randbytes(k))
        base.append(fechar(f, s))
    while True:
        a = r.choice(base); onde = r.choice(("cabeçalho", "tabela", "minitabela", "entrada", "entrada", "corte"))
        if onde == "corte": p = r.randrange(1, len(a.d)); yield onde, "no último setor" if p > len(a.d) - a.z else "antes", a.d[:p]; continue
        if onde == "cabeçalho": p, nome = r.choice(list(CAB.items())); k = 2 if 0x18 <= p < 0x22 else 4
        elif onde == "entrada": n = r.randrange(9); q, nome = r.choice(list(ENT.items())); p = a.ent[n] + q; k = {64: 2, 66: 1, 67: 1}.get(q, 4); nome += "" if n else " (raiz)"
        else: p = (a.fat + r.randrange(a.n) * 4) if onde == "tabela" else a.mfat + r.randrange(14) * 4; k = 4; nome = ""
        yield onde, nome, a.com([(p, k, r.choice((0, 1, 2, 3, 5, 9, FIM, NADA, 0xFFFFFFFD, a.u(p) + 1, a.u(p) - 1, r.randrange(1 << 32))))])
def sorteados(f, r):
    def encher(p, fundo):
        for _ in range(r.choice((0, 1, 4) if fundo else (3, 8, 15))):
            n = "".join(r.choice("abcXYZ") for _ in range(r.choice((1, 1, 2, 3, 3, 4))))
            try:
                if fundo < 3 and r.random() < .3: x = subpasta(p, n); encher(x, fundo + 1); met(x, 2)()
                else: fluxo(p, n, r.randbytes(r.choice((0, 10, 64, 100, 700, 3000, 4096, 5000, 9000))))
            except OSError: pass  # nome repetido
    def mudar(a, arvore):
        s = lambda: r.choice((r.randrange(a.n), r.randrange(a.n), a.n, a.n + 1, FIM, FIM, NADA, 0xFFFFFFFD, r.randrange(1 << 32))); p = a.ent[r.choice(a.vivos)]; k = r.random() * (.35 if arvore else 1)
        if k < .35: return p + r.choice((68, 72, 76)), 4, r.choice((*r.choices(a.vivos, k=5), NADA, r.randrange(len(a.ent) + 2)))
        if k < .45: return p + 116, 4, s()
        if k < .5: return p + 120, 4, r.choice((0, 1, 64, 4095, 4096, 5000, r.randrange(20000), r.randrange(1 << 32)))
        if k < .53: return p + 64, 2, r.choice((0, 1, 2, 3, 4, 6, 8, 10, 64, 66))
        if k < .56: return p + 66, 1, r.choice((0, 1, 2, 5))
        if k < .6: return p + r.choice((0, 2, 4)), 2, r.choice((0, 97, 98, 99, 0x5A, 0x2F))
        if k < .62: return corrida(a.fat, r.randrange(a.n), a.z // 4)
        if k < .63 and a.u(0x40): return corrida(a.mfat, r.randrange(20), a.z // 4)
        if k < .75: return a.fat + r.randrange(a.n + 3) * 4, 4, s()
        if k < .85 and a.u(0x40): return a.mfat + r.randrange(40) * 4, 4, s()
        if k < .95: return r.choice((0x28, 0x2C, 0x30, 0x38, 0x3C, 0x40, 0x44, 0x48, 0x4C, 0x50)), 4, r.choice((0, 1, 2, 3, s()))
        return r.randrange(len(a.d) - 4) & ~3, 4, s()
    while True:
        v = r.choice((3, 4)); s = criar(f, v); encher(s, 0); a = fechar(f, s)
        if v == 3 and a.n > 118: continue  # um só setor de tabela
        for _ in range(25):
            arvore = r.random() < .4; d = a.com([mudar(a, arvore) for _ in range(r.choice((1, 3, 8, 20) if arvore else (0, 1, 1, 2, 3, 6)))])
            yield "árvore" if arvore else "tudo", "", d[:r.randrange(512, len(d))] if r.random() < .1 else d
def cadeias(f, r):
    base = []
    for v, k, passo in ((3, 36 * 512, 512), (3, 100 * 512, 512), (4, 60 * 4096, 4096), (3, 4095, 64), (4, 4095, 64)):
        s = criar(f, v); fluxo(s, "g", r.randbytes(k)); a = fechar(f, s); base.append((a, a.mfat if passo == 64 else a.fat, a.u(a.ent[1] + 116), -(-k // passo), "minissetores" if passo == 64 else "setores"))
    while True:
        a, tabela, inicio, q, nome = r.choice(base); o = [0] + r.sample(range(1, q), q - 1); t = dict(zip(o, o[1:] + [r.choice((*o, None))])); i = r.randrange(q - 1)
        for k in r.choice(((), (i,), (i, min(i + r.randrange(28, 36), q - 1)), r.sample(range(q), 3))): t[o[k]] = r.choice((None, None, None, NADA - inicio, q + 1))
        if r.random() < .2: x, fora = o[r.randrange(q)], a.z // 4 - inicio - r.randrange(1, 20); t[fora] = t[x]; t[x] = fora  # buraco além do fim do arquivo
        x = r.randrange(q); resto = [corrida(tabela, inicio + x, a.z // 4)] if r.random() < .2 and inicio + x < a.z // 4 else []
        if r.random() < .1: resto.append((a.ent[0] + 120, 4, r.randrange(4096)))  # fluxo da raiz mais curto
        yield "cadeia", nome, a.com([(tabela + (inicio + x) * 4, 4, FIM if y is None else inicio + y) for x, y in t.items()] + resto)
def indice(f, r):
    s = criar(f, 3); fluxo(s, "a", r.randbytes(7_400_000)); fluxo(s, "b", r.randbytes(5000)); fluxo(s, "c", r.randbytes(900)); a = fechar(f, s); assert a.u(0x48) == 1; ext = a.pos(a.u(0x44)); usados = a.u(0x2C) - 109
    while True:
        p, nome = r.choice(((0x44, "1º extensão"), (0x48, "nº extensão"), (0x2C, "nº tabela"), (ext + 4 * r.randrange(usados), "número"), (ext + 4 * r.randrange(usados, 127), "número livre"), (ext + 508, "próximo")))
        yield "extensão", nome, a.com([(p, 4, r.choice((0, 1, 2, a.u(p) + 1, a.u(p) - 1, a.n - 1, a.n, FIM, NADA, r.randrange(a.n), r.randrange(1 << 32))))])

def estavel(prazo, r):
    """Mede se a resposta do Windows depende só do arquivo ou também do jeito de ler."""
    n = collections.Counter(); c = collections.Counter()
    with tempfile.TemporaryDirectory() as t:
        f = pathlib.Path(t) / "x"; fontes = [sorteados(pathlib.Path(t) / "a", r), cadeias(pathlib.Path(t) / "b", r)]
        while time.time() < prazo:
            f.write_bytes(next(r.choice(fontes))[2]); um = windows(f, 1 << 20, c); n["arquivos"] += um is not None
            if um: n["mudaram ao repetir, reabrindo"] += um != windows(f, 1 << 20, c); n["mudaram sem reabrir"] += um != windows(f, 1 << 20, c, False); n["mudaram em pedaços de 512"] += um != windows(f, 1 << 20, c, True, 512)
    print(dict(n))
def main():
    sys.stdout.reconfigure(encoding="utf-8"); arg = sys.argv[1:]; modo = arg.pop(0) if arg and arg[0].startswith("--") else ""
    if modo == "--arquivo":
        for x in (windows(arg[0], 1 << 20, collections.Counter()), *nosso(arg[:1], 1 << 20)): print(*(x or ["recusado"]), sep="\n", end="\n\n")
        return
    prazo = time.time() + (float(arg[0]) if arg else 30); semente = int(arg[1]) if len(arg) > 1 else 1; r = random.Random(semente); conta, codigos, grupos = (collections.Counter() for _ in range(3)); guardados = 0
    if modo == "--estavel": return estavel(prazo, r)
    with tempfile.TemporaryDirectory() as t:
        t = pathlib.Path(t); gera = {"": um_campo, "--sorteados": sorteados, "--cadeias": cadeias, "--indice": indice}[modo](t / "base", r)
        while time.time() < prazo:
            lote = []; vistos = []; pedido = r.choice((1 << 20, 1 << 20, 1 << 20, r.randrange(1, 100_000), r.randrange(1, 5000)))
            for k in range(3 if modo == "--indice" else 25): onde, nome, d = next(gera); f = t / str(k); f.write_bytes(d); lote.append(f); vistos.append((onde, nome, windows(f, pedido, codigos)))
            for f, (onde, nome, w), n in zip(lote, vistos, nosso(lote, pedido), strict=True):
                conta["arquivos"] += 1; conta["abertos pelo Windows"] += w is not None; conta["itens"] += len(w or ()); conta["com algum erro"] += w is None or any(x[-1] == "erro" or x[0] == "falha" for x in w)
                if w == n: conta["iguais"] += 1; continue
                x, y = next(((x, y) for x, y in zip((w or []) + [None], (n or []) + [None]) if x != y), (w and "aberto", n and "aberto")); g = ("só nós abrimos" if w is None else "só o Windows abre" if n is None else "leituras diferentes", onde, nome); grupos[g] += 1
                if guardados < 20: guardados += 1; GUARDAR.mkdir(exist_ok=True); q = GUARDAR / f"{modo.strip('-') or 'campo'}_{semente}_{guardados}"; q.write_bytes(f.read_bytes()); print(q.name, "| pedido", pedido, "| windows", x, "| nosso", y)
    print(dict(conta), "|", sum(grupos.values()), "diferenças"); print("  códigos do Windows:", dict(sorted(codigos.items())))
    for g, q in sorted(grupos.items()): print(f"{q:5}", *g)
    sys.exit(bool(grupos))
if __name__ == "__main__": main()
