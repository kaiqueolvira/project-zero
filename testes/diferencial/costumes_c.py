"""Compara ordem, números, dinheiro e datas do idioma, na nossa ucrtbase e na do Windows.
Uso: python costumes_c.py [semente] [segundos]   (só no Windows)
Cada rodada sorteia o idioma de cada parte de `setlocale` e chama as mesmas funções nos dois lados.
"""
import _ctypes, ctypes, os, pathlib, random, shutil, struct, sys, time
from nomes_c import RAIZ, idiomas
P, N, C, W = ctypes.c_void_p, ctypes.c_size_t, ctypes.c_char_p, ctypes.c_wchar_p
COPIA = RAIZ / f"target/nossa_{os.getpid()}.dll"
FIXOS = "C pt-BR pt-BR.utf8 en-US de-CH hi-IN ar-SA ja-JP fa-IR pl-PL th-TH ru-RU tr-TR zh-CN sv-SE ps-AF la ko-KR".split() + ["Polish_Poland.852", ""]
PALAVRAS = ["", "a", "A", "b", "á", "Á", "ä", "a-b", "ab", "co-op", "coop", "ch", "cz", "ll", "ñ", "n", "ß", "ss", "ı", "i", "I", "é", "'", "-", "a b", "a\u0301", "ж", "Ж", "あ", "ア", "中", "\u00ad", "a\u00ad", "1", "10", "\u0660", "\ufffe", "\ud83d\ude00", "\ud83d"]
MODELOS = "x X c #x #X #c Ex Oc a A b B h p r #r #a y Y #y d #d H I m #m S e D F T R j U W V G u w % Z Q".split()
class Convencao(ctypes.Structure): _fields_ = [(f"c{i}", C) for i in range(10)] + [("limites", ctypes.c_ubyte * 8)] + [(f"l{i}", W) for i in range(8)]
AVISO = ctypes.CFUNCTYPE(None, P, P, P, ctypes.c_uint, N)(lambda *_: None)

class Lado:
    def __init__(s, dll):
        s.u = u = dll; u._set_invalid_parameter_handler.argtypes = [P]; u._set_invalid_parameter_handler(AVISO)
        u._errno.restype = ctypes.POINTER(ctypes.c_int); u.localeconv.restype = ctypes.POINTER(Convencao); u.setlocale.restype = C
        for n in ("strtod", "wcstod"): getattr(u, n).restype = ctypes.c_double; getattr(u, n).argtypes = [P, P]
        for n in ("strftime", "wcsftime", "strxfrm", "wcsxfrm"): getattr(u, n).restype = N
        u.strftime.argtypes = u.wcsftime.argtypes = [P, N, P, P]; u.strxfrm.argtypes = u.wcsxfrm.argtypes = [P, P, N]
        for n in "strcoll wcscoll _stricoll _wcsicoll _strncoll _wcsncoll _strnicoll _wcsnicoll".split(): getattr(u, n).argtypes = [P, P, N]
        for n in "sprintf swprintf sscanf swscanf".split(): getattr(u, "__stdio_common_v" + n).argtypes = [ctypes.c_uint64, P, N, P, P, P]
        s.m = [ctypes.create_string_buffer(2000) for _ in range(3)]
    def fazer(s, f, *a):
        """Textos entram como bytes; `None` é a memória de saída."""
        ctypes.memset(s.m[0], 0xAA, 2000); guardados = [ctypes.create_string_buffer(x) if isinstance(x, bytes) else x for x in a]
        s.u._errno()[0] = 0; r = getattr(s.u, f)(*[s.m[0] if x is None else x for x in guardados]); return r, s.u._errno()[0], s.m[0].raw
    def convencao(s): c = s.u.localeconv()[0]; return [getattr(c, n) if n != "limites" else bytes(c.limites) for n, _ in Convencao._fields_]
    def ler(s, f, t):
        q = ctypes.c_uint64(); b = ctypes.create_string_buffer(t); r = getattr(s.u, f)(b, ctypes.byref(q)); return r, q.value - ctypes.addressof(b)

def larga(t): return t.encode("utf-16-le", "surrogatepass") + b"\0\0"
def principal():
    sys.stdout.reconfigure(encoding="utf-8", errors="backslashreplace"); s = random.Random(int(sys.argv[1]) if len(sys.argv) > 1 else 1)
    fim = time.time() + float(sys.argv[2] if len(sys.argv) > 2 else 30)
    shutil.copy(RAIZ / "target/sistema/x86_64-pc-windows-msvc/release/ucrtbase.dll", COPIA)
    lados = [Lado(ctypes.CDLL("ucrtbase")), Lado(ctypes.CDLL(str(COPIA), winmode=0))]; nomes = [t[0] for t in idiomas()]
    paginas = ["cp1252", "utf8", "cp932", "cp1251", "gbk", "cp1250", "cp1254"]; casos = 0; erros = {}
    def conferir(tipo, contexto, f):
        nonlocal casos; casos += 1; w, n = map(f, lados)
        if repr(w) != repr(n): erros.setdefault(tipo, []).append((contexto, w, n))
    def texto(): return "".join(s.choice(PALAVRAS) for _ in range(s.choice([1, 1, 1, 2, 3])))
    while time.time() < fim:
        passos = [(s.choice([0, 0, 0, 1, 2, 3, 4, 5]), s.choice(FIXOS + s.sample(nomes, 12))) for _ in range(s.choice([1, 1, 2, 3]))]
        for l in lados: l.u.setlocale(0, b"C"); [l.u.setlocale(p, n.encode()) for p, n in passos]
        conferir("localeconv", passos, Lado.convencao)
        for _ in range(12):
            a, b = texto(), texto(); n = s.choice([0, 1, 2, 3, 9]); p = s.choice(paginas)
            for f, t in (("wcscoll", larga), ("_wcsicoll", larga), ("_wcsncoll", larga), ("_wcsnicoll", larga)): conferir(f, (passos, a, b, n), lambda l: l.fazer(f, t(a), t(b), n)[:2])
            x, y = (t.encode(p, "replace") + s.choice([b"", b"", b"", b"\x81", b"\xe9"]) for t in (a, b))
            for f in ("strcoll", "_stricoll", "_strncoll", "_strnicoll"): conferir(f, (passos, x, y, n), lambda l: l.fazer(f, x, y, n)[:2])
            k = s.choice([0, 1, 5, 40, 900]); conferir("wcsxfrm", (passos, a, k), lambda l: l.fazer("wcsxfrm", None, larga(a), k)); conferir("strxfrm", (passos, x, k), lambda l: l.fazer("strxfrm", None, x, k))
            v = s.choice([1.5, -0.25, 1234.5, 7.0, 1e30, float("inf")]); m = "%" + s.choice(["", "#", "+", "012"]) + s.choice(["", ".0", ".2"]) + s.choice("fgeaG"); arg = struct.pack("<d", v)
            conferir("printf", (passos, m, v), lambda l: (l.fazer("__stdio_common_vsprintf", 0, None, 200, m.encode() + b"\0", 0, arg), l.fazer("__stdio_common_vswprintf", 0, None, 200, larga(m), 0, arg)))
            t = "".join(s.choice(["1", "2", ".", ",", "/", "e1", "0x", "a", "5", "-"]) for _ in range(s.randrange(1, 7)))
            conferir("strtod", (passos, t), lambda l: (l.ler("strtod", t.encode()), l.ler("wcstod", larga(t))))
            def leitura(l):
                ctypes.memset(l.m[1], 0xAA, 24); e = ctypes.addressof(l.m[1]); q = struct.pack("<QQQ", e, e + 8, e + 16); r = []
                for f, c in (("sscanf", lambda t: t.encode() + b"\0"), ("swscanf", larga)): r += [l.fazer("__stdio_common_v" + f, 0, c(t), len(t), c("%lf%n%c"), 0, q)[:2], l.m[1].raw[:24]]
                return r
            conferir("scanf", (passos, t), leitura)
            d = [s.randrange(60), s.randrange(60), s.randrange(24), s.randrange(1, 29), s.randrange(12), s.choice([126, s.randrange(-300, 500)]), s.randrange(7), s.randrange(365), 0]
            if s.random() < .2: i = s.randrange(7); d[i] = s.choice([-1, 0, 7, 12, 24, 31, 32, 60, 61, 8099, 8100, -1900, -1901])
            m = s.choice(["", "", "a|", "é ", "日"]) + "".join("%" + s.choice(MODELOS) + s.choice(["", " "]) for _ in range(s.choice([1, 1, 2]))); k = s.choice([500, 500, s.randrange(1, 30)]); q = struct.pack("<9i", *d); z = m.encode(p, "replace") + s.choice([b"", b"", b"\x81"])
            if not 0 <= d[6] <= 6: m, z = m.replace("V", "Y").replace("G", "Y"), z.replace(b"V", b"Y").replace(b"G", b"Y")  # dia da semana impossível: E10 da A07
            conferir("wcsftime", (passos, m, d, k), lambda l: l.fazer("wcsftime", None, k, larga(m), q)); conferir("strftime", (passos, z, d, k), lambda l: l.fazer("strftime", None, k, z, q))
    def curto(x): return x[0], x[1], x[2].split(b"\xaa" * 8)[0] if x[2:] else None
    for tipo, l in erros.items():
        print("FALHA", tipo, len(l))
        for c, w, n in l[:: max(1, len(l) // 6)][:6]: print("   ", c, "\n      W", curto(w) if isinstance(w, tuple) and len(w) == 3 else w, "\n      N", curto(n) if isinstance(n, tuple) and len(n) == 3 else n)
    _ctypes.FreeLibrary(lados[1].u._handle); COPIA.unlink(missing_ok=True); print(f"{casos} casos, {sum(map(len, erros.values()))} diferenças"); return len(erros)
if __name__ == "__main__":
    falhas = principal(); sys.stdout.flush()
    os._exit(falhas != 0)
