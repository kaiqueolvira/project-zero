"""Mede no Windows a ordem dos textos (F10) e grava a tabela que a biblioteca usa.

Só chama funções públicas (LCMapStringEx, GetNLSVersion(Ex), GetLocaleInfoW e EnumSystemLocalesEx) e anota as respostas.
As regras estão em `specs/F10/SPEC.md`; o formato do arquivo, em `crates/formatos/src/nls/ordem.rs`.

Uso: python ordem.py PASTA
Procurar as letras que juntas têm peso próprio leva uns dez minutos: cada idioma pronto fica em PASTA, e não é
procurado de novo.
"""
import array, collections, ctypes as C, itertools, json, multiprocessing, pathlib, struct, sys, unicodedata
K = C.WinDLL("kernel32", use_last_error=True); K.LocaleNameToLCID.restype = C.c_uint32
SAIDA = pathlib.Path(__file__).resolve().parents[1] / "crates/formatos/src/nls/ordem.bin"
class Versao(C.Structure): _fields_ = [("tamanho", C.c_uint32), ("versao", C.c_uint32), ("definida", C.c_uint32), ("efetivo", C.c_uint32), ("guid", C.c_ubyte * 16)]
_saida = (C.c_ubyte * 9000000)()

def chave(u, f=0, l=""):
    a = u if isinstance(u, array.array) else array.array("H", u)
    n = K.LCMapStringEx(l, 0x400 | f, (C.c_ushort * len(a)).from_buffer(a), len(a), _saida, len(_saida), None, None, 0); assert n, (u[:4], f, l)
    return C.string_at(_saida, n)

# ---- peso de cada letra ----
MARCO = 0x1E30  # Ḱ: letra com acento e caixa que nenhum idioma muda; no fim do texto, segura os pesos comuns
JAMO_L = {*range(0x1100, 0x1160), *range(0xA960, 0xA97D)}; JAMO_V = {*range(0x1160, 0x11A8), *range(0xD7B0, 0xD7C7)}; JAMO_T = {*range(0x11A8, 0x1200), *range(0xD7CB, 0xD7FC)}
JAMO = JAMO_L | JAMO_V | JAMO_T
DO_IDIOMA = {0, 1, 3, 6, *range(13, 21), 41}  # escritas em que a opção de ignorar os acentos do idioma vale

def partes(u, l):
    k = chave([*u, MARCO, MARCO], 0, l); i = k.index(b"\x0e\x36\x0e\x36\1"); uw = k[:i]; r = k[i + 5 :]
    j = r.index(b"\x0e\x0e\1"); dw = r[:j]; r = r[j + 3 :]; j = r.index(b"\x12\x12\1"); return uw, dw, r[:j], r[j + 3 :]

def jamos():
    """Para cada pedaço de sílaba: se é moderno, a posição do moderno que vem antes e o peso de ordem."""
    k = {u: chave([u]) for u in JAMO}; cru = {u: k[u][3 if u in JAMO_L else 5 if u in JAMO_V else 7] for u in JAMO}; r = {}
    for todos, primeiro, n in ((JAMO_L, 0x1100, 19), (JAMO_V, 0x1161, 21), (JAMO_T, 0x11A8, 27)):
        final = todos is JAMO_T; limpo = lambda u: cru[u] & (0x7F if todos is JAMO_L else 0xFF); modernos = [limpo(u) for u in range(primeiro, primeiro + n)]
        for u in todos:
            moderno = primeiro <= u < primeiro + n; indice = u - primeiro + final if moderno else sum(m < limpo(u) for m in modernos) - (not final)
            r[u] = (moderno, indice & 255, cru[u])
    return r

def peso(u, l, jamo):
    """O peso como (tipo, cinco bytes), ou ("e", lista) para a letra que vale por várias."""
    if u in JAMO: return (7, chave([u, 0x3005])[9], *jamo[u])
    uw, dw, cw, r = partes([u], l)
    if not uw:
        if r != b"\1\0": q = chave([u, MARCO, MARCO], 0x1000, l)[7:].split(b"\1"); return (2, r[3], q[0][0], q[1][0])
        return (1, dw[0]) if dw else (0,)
    if uw == b"\xff\xff":
        _, dw, _, r = partes([0x30AB, u], l); c = r.split(b"\xff"); return (6, c[1][1] != 4, dw[1], c[2] != b"\xc5\xc4")
    if uw[0] == 0x22 and r[-3:] == b"\xff\1\0":
        q = r.split(b"\xff"); largo, meia = r[r.index(b"\xff\2") + 2 : -2].split(b"\xff")[:2]
        return (5, uw[1], dw[0], (2 if q[0] != b"\xc4" else 0) | (0 if largo == b"\xc4" else 0x20) | (0 if meia == b"\xc4" else 1))
    if uw[:2] == b"\xfd\xff" and len(uw) == 4: return (4, uw[2], uw[3], dw[0], cw[0])
    if len(uw) == 3 and not dw: return (3, uw[0], uw[1], 0, cw[0], uw[2])
    if len(uw) == 2: return (3, uw[0], uw[1], dw[0], cw[0], 0)
    n = len(cw); assert len(uw) == 2 * n and len(dw) == n, (l, hex(u)); return ("e", [(uw[2 * i], uw[2 * i + 1], dw[i], cw[i]) for i in range(n)])

def do_fim(l): return chave([0x78, 0x301, 0x78, 0x78], 0, l)[7] == 2
def pesos(l):
    # Onde os acentos contam de trás para a frente, a leitura não serve: só confere que as letras são as comuns.
    if do_fim(l):
        for u in range(65536): a, b = chave([u], 0, l), chave([u]); assert a.split(b"\1")[0] == b.split(b"\1")[0], (l, hex(u))
        l = ""
    jamo = jamos(); return [peso(u, l, jamo) for u in range(65536)]

# ---- letras que juntas têm peso próprio ----
SEPARA = 0x21; ACENTOS = [*range(0x300, 0x305), *range(0x306, 0x30D), 0x31B, 0x323, 0x326, 0x327, 0x328, 0x331]; LATINAS = [*range(65, 91), *range(97, 123)]
class Procura:
    """Compara a chave de muitos trechos de uma vez com a soma dos pesos; onde difere, divide até achar o trecho."""
    def __init__(s, l, t):
        s.l = l; s.t = t; s.letras = {}; s.marcas = {}; s.grupos = {}; s.maior = 1; s.fim = do_fim(l); s.hungaro = chave(map(ord, "ggy"), 0, l) == chave(map(ord, "gygy"), 0, l)
        _, a, b, d, c, _ = t[SEPARA]; s.sep = bytes([a, b]), bytes([d]), bytes([c])
        for u, p in enumerate(t):
            if p[0] == 3 and not p[5]: s.letras[u] = bytes(p[1:3]), bytes([p[3]]), bytes([p[4]])
            elif p[0] == "e": s.letras[u] = b"".join(bytes(x[:2]) for x in p[1]), bytes(x[2] for x in p[1]), bytes(x[3] for x in p[1])
            elif p[0] == 1: s.marcas[u] = p[1]
    def soma(s, it, f=0):
        i = 0; uw = dw = cw = b""
        while i < len(it):
            a = None; n = len(it) - i
            if it[i] in s.letras:
                for dobra in (1, 0) if s.hungaro and n > 2 and s.t[it[i]][:4] == s.t[it[i + 1]][:4] else (0,):
                    for c in range(min(s.maior, n - dobra), 1, -1):
                        if a := s.grupos.get(it[i + dobra : i + dobra + c]): a = tuple(x * (1 + dobra) for x in a); i += c + dobra; break
                    if a: break
            if not a:
                u = it[i]; i += 1
                if u in s.marcas: dw = dw[:-1] + bytes([((dw[-1] if dw else 0) + (2 if f else s.marcas[u])) & 255]); continue
                a = s.letras[u]
            if f: a = a[0], bytes(2 if a[0][2 * j] in DO_IDIOMA else d for j, d in enumerate(a[1])), a[2]
            uw += a[0]; dw += a[1]; cw += a[2]
        return uw, dw, cw
    def bate(s, itens, f=0):
        a = array.array("H", [SEPARA])
        for it in itens: a.extend(it); a.append(SEPARA)
        uw, dw, cw = (x + b"".join(y + x for y in ys) for x, ys in zip(s.sep if not f else (s.sep[0], b"\2", s.sep[2]), zip(*(s.soma(it, f) for it in itens)))); comuns = b"\0\1\2"
        dw = dw.lstrip(comuns)[::-1] if s.fim else dw.rstrip(comuns); return chave(a, f, s.l) == uw + b"\1" + dw + b"\1" + cw.rstrip(comuns) + b"\1\1\0"
    def varrer(s, itens, f=0):
        achados = []; itens = iter(itens)
        while bloco := list(itertools.islice(itens, 1500)):
            pilha = [bloco]
            while pilha:
                x = pilha.pop()
                if s.bate(x, f): continue
                if len(x) == 1: achados += x
                else: pilha += [x[len(x) // 2 :], x[: len(x) // 2]]
            assert len(achados) < 20000, (s.l, achados[:3])
        return achados
    def guardar(s, itens):
        for it in itens: s.grupos[it] = partes(it, s.l)[:3]; s.maior = max(s.maior, len(it))
    def escondidos(s):
        """Grupos que a primeira procura não vê: com acento solto no lugar da letra pronta e, comparando sem os
        acentos do idioma, os que têm por acaso o mesmo peso da soma das partes."""
        letras = [u for u, x in s.letras.items() if x[0][0] in DO_IDIOMA and u < 0x2000]; marcas = [m for m in s.marcas if m < 0x370]
        soltos = {tuple(map(ord, unicodedata.normalize("NFD", "".join(map(chr, it))))) for it in s.grupos} - s.grupos.keys()
        s.guardar(s.varrer(x for x in soltos if x[0] in s.letras and all(u in s.letras or u in s.marcas for u in x)))
        s.guardar(s.varrer(itertools.product(LATINAS, LATINAS, ACENTOS)))
        s.guardar(s.varrer(itertools.product(letras, marcas), 0x20))
        s.guardar(s.varrer(itertools.product(letras, sorted({*ACENTOS, *(it[-1] for it in s.grupos if it[-1] in marcas)}), ACENTOS), 0x20))
    def escrita(s, u):
        faixa = range(0xF40, 0xFBD) if 0xF00 <= u < 0x1000 else range(u & ~127, (u | 127) + 1); return [x for x in faixa if x in s.letras or x in s.marcas]
    def pares(s):
        # Em tailandês, tudo acontece dentro do alfabeto dele (uma amostra das outras escritas confirmou).
        if s.l == "th-TH": yield from ((a, b) for a in s.escrita(0xE01) if a in s.letras for b in s.escrita(0xE01)); return
        por = collections.defaultdict(list)
        for u, x in s.letras.items():
            if x[0][0] >= 0x0D and not 0x3400 <= u < 0xA000 and not 0xAC00 <= u < 0xFB00: por[x[0][0]].append(u)
        comuns = [m for m in s.marcas if m < 0x370]
        for letras in por.values():
            blocos = {u >> 7 for u in letras}; depois = letras + comuns + [m for m in s.marcas if m >= 0x370 and m >> 7 in blocos]; yield from itertools.product(letras, depois)
    def longos(s, achados):
        yield from itertools.product(LATINAS, repeat=3)
        if any(0x400 <= u < 0x530 for it in achados for u in it): yield from itertools.product([u for u in range(0x410, 0x460) if u in s.letras], repeat=3)
        yield from itertools.product([u for u in s.letras if u < 0x250 or 0x1E00 <= u < 0x1F00 or 0x400 <= u < 0x530], ACENTOS, ACENTOS)
        for b in [0xF40] if s.l == "bo-CN" else sorted({it[0] & ~127 for it in achados if it[0] >= 0x530}):
            if len(g := s.escrita(b)) <= 135: yield from (x for x in itertools.product(g, repeat=3) if x[0] in s.letras)
    def maiores(s, base, duas):
        r = set()
        for it in base:
            g = s.escrita(it[0]) if it[0] >= 0x530 else LATINAS + ACENTOS
            for c in g:
                r |= {it + (c,), (c,) + it}
                if duas and len(base) < 150: r |= {it + (c, d) for d in g}
        return [x for x in r if x[0] in s.letras]
    def tudo(s):
        dois = sorted(set(s.varrer(s.pares()))); s.guardar(dois); tres = s.varrer(s.longos(dois)); s.guardar(tres); base = dois + tres
        for volta in range(6):
            novos = []
            for it in sorted(s.varrer(s.maiores(base, volta == 0)), key=len):
                if len(it) <= 8 and not s.bate([it]): s.guardar([it]); novos.append(it)
            if not (base := novos): break
        s.escondidos()
        return {"hu": s.hungaro, "fr": s.fim, "grupos": [[list(it), *(x.hex() for x in p)] for it, p in s.grupos.items()]}

def altos(l):
    """Peso dos ideogramas acima de U+FFFF, onde não é a soma das duas metades."""
    so = lambda u: chave(u, 0, l).split(b"\1")[0]; baixas = [so([u]) for u in range(0xDC00, 0xE000)]; r = {}
    for h in range(0xD840, 0xD880):
        alta = so([h])
        for i, baixa in enumerate(baixas):
            if (uw := so([h, 0xDC00 + i])) != alta + baixa:
                assert uw[0] and partes([h, 0xDC00 + i], l) == (uw, b"", b"\2", b"\1\0") and len(uw) == 3, (l, h, i); r[(h & 63) << 10 | i] = uw
    return r

def medir(pedido):
    l, pasta = pedido; t = pesos(l); arquivo = pasta / f"grupos-{l or 'raiz'}.json"
    if not arquivo.exists(): arquivo.write_text(json.dumps(Procura(l, t).tudo()))
    return t, json.loads(arquivo.read_text()), altos(l), chave([0x49], 0x8000000, l) != chave([0x49], 0, l)

# ---- idiomas ----
def versao(f, quem): v = Versao(tamanho=32); return (v.guid[0], v.efetivo) if f(1, quem, C.byref(v)) else None
def pagina(c): b = (C.c_ushort * 2)(); K.GetLocaleInfoW(c, 0x20001004, b, 2); return b[0]
def idiomas():
    nomes = []; aviso = C.WINFUNCTYPE(C.c_int, C.c_wchar_p, C.c_uint32, C.c_void_p); K.EnumSystemLocalesEx(aviso(lambda n, *_: nomes.append(n) or 1), 0, None, None)
    codigos = {c: v for c in [*range(65536), *(s << 16 | b for s in range(1, 8) for b in range(65536) if b & 0x3FF < 0x100)] if (v := versao(K.GetNLSVersion, c))}
    # Os que querem dizer "o idioma da pessoa" não entram na tabela.
    return {n: versao(K.GetNLSVersionEx, n) for n in nomes}, {c: (*v, pagina(c)) for c, v in codigos.items() if c not in (0, 0x400, 0x800, 0xC00)}

def digitos(t):
    r = {}
    for u in range(65536):
        k = chave([u], 8)
        if k[:2] == b"\x0d\2" and k != chave([u]): r[u] = (0 if k[2] == 2 else (k[3] & 15) - 2, t[u][3], t[u][4])
    return r

class Linhas:
    """Trechos de 256 valores, guardados uma vez só."""
    def __init__(self): self.onde = {}
    def __call__(self, linha): return self.onde.setdefault(tuple(linha), len(self.onde))
    def bytes(self): return struct.pack("<H", len(self.onde)) + b"".join(struct.pack("<256H", *l) for l in self.onde)

def quatros(x): return bytes([len(x)]) + b"".join(bytes(y) for y in x)
def main():
    sys.stdout.reconfigure(encoding="utf-8"); pasta = pathlib.Path(sys.argv[1]); pasta.mkdir(exist_ok=True); nomes, codigos = idiomas()
    grupos = collections.defaultdict(list)
    for n, (g, _) in nomes.items(): grupos[g].append(n)
    ordem = sorted(grupos); quem = ["" if g == 1 else next((n for n in grupos[g] if len(n) > 2), grupos[g][0]) for g in ordem]
    with multiprocessing.Pool(3) as fila: medidos = fila.map(medir, [(l, pasta) for l in quem], 1)
    linhas = Linhas(); corpo = b""; juntas = 0
    for g, (t, x, alto, turca) in zip(ordem, medidos):
        b = [bytes([8] if p[0] == "e" else map(int, p)).ljust(6, b"\0") for p in t]; corpo += bytes([g, x["fr"] | x["hu"] << 1 | bool(alto) << 2 | turca << 3])
        for m in (0, 2, 4): corpo += struct.pack("<256H", *(linhas(b[u][m] | b[u][m + 1] << 8 for u in range(i, i + 256)) for i in range(0, 65536, 256)))
        for m in ((0, 1), (2,)) if alto else (): corpo += struct.pack("<256H", *(linhas(sum(alto[u][k] << 8 * n for n, k in enumerate(m)) if u in alto else 0 for u in range(i, i + 256)) for i in range(0, 65536, 256)))
        varias = [(u, p[1]) for u, p in enumerate(t) if p[0] == "e"]; corpo += struct.pack("<H", len(varias)) + b"".join(struct.pack("<H", u) + quatros(p) for u, p in varias)
        corpo += struct.pack("<H", len(x["grupos"])); juntas += len(x["grupos"])
        for it, uw, dw, cw in x["grupos"]:
            uw, dw, cw = map(bytes.fromhex, (uw, dw, cw)); assert len(uw) == 2 * len(dw) == 2 * len(cw), (g, it)
            corpo += bytes([len(it)]) + struct.pack(f"<{len(it)}H", *it) + quatros([(uw[2 * i], uw[2 * i + 1], dw[i], cw[i]) for i in range(len(dw))])
    d = digitos(medidos[0][0]); dados = linhas.bytes() + struct.pack("<H", len(d)) + b"".join(struct.pack("<HBBB", u, *v) for u, v in d.items()) + struct.pack("<H", len(ordem)) + corpo
    dados += struct.pack("<H", len(nomes)) + b"".join(bytes([len(n)]) + n.lower().replace("_", "-").encode() + struct.pack("<BI", *v) for n, v in nomes.items())
    dados += struct.pack("<H", len(codigos)) + b"".join(struct.pack("<IBIH", c, *v) for c, v in codigos.items())
    SAIDA.write_bytes(dados); print(len(ordem), "ordens,", len(linhas.onde), "linhas,", juntas, "grupos de letras,", len(nomes), "nomes,", len(codigos), "códigos,", len(dados), "bytes")
if __name__ == "__main__": main()
