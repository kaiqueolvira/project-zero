"""Compara a nossa ucrtbase com a do Windows, função por função, com argumentos sorteados.
Uso: python biblioteca_c.py [--segundos N] [--semente N] [grupo ...]   (só no Windows)
"""
import concurrent.futures, ctypes, math, os, pathlib, random, shutil, struct, subprocess, sys, tempfile, time
RAIZ = pathlib.Path(__file__).resolve().parents[2]
NOSSA = RAIZ / "target/sistema/x86_64-pc-windows-msvc/release/ucrtbase.dll"
INVALIDO = ctypes.CFUNCTYPE(None, ctypes.c_wchar_p, ctypes.c_wchar_p, ctypes.c_wchar_p, ctypes.c_uint, ctypes.c_size_t)
c_int, c_uint, c_ushort, c_size, c_i64, c_u64, c_double, c_float, ptr = ctypes.c_int, ctypes.c_uint, ctypes.c_ushort, ctypes.c_size_t, ctypes.c_int64, ctypes.c_uint64, ctypes.c_double, ctypes.c_float, ctypes.c_void_p
TAM = 512

class Lado:
    """Uma das duas bibliotecas. Cada chamada devolve retorno, errno, avisos de parâmetro inválido e memória."""
    def __init__(self, dll):
        self.dll = dll; self.avisos = 0
        def avisar(*_): self.avisos += 1
        self.trata = INVALIDO(avisar); dll._set_thread_local_invalid_parameter_handler.argtypes = [INVALIDO]; dll._set_thread_local_invalid_parameter_handler(self.trata)
        dll._errno.restype = ctypes.POINTER(c_int); self.mem = [ctypes.create_string_buffer(TAM) for _ in range(4)]
        self.base = [ctypes.addressof(m) for m in self.mem]
    def ponteiro(self, v):
        for i, b in enumerate(self.base):
            if v is not None and b <= v < b + TAM: return ("mem", i, v - b)
        return ("nulo",) if not v else ("fora",)
    def chamar(self, nome, volta, tipos, valores, dados):
        f = getattr(self.dll, nome); f.argtypes = tipos; f.restype = ptr if volta == "p" else volta
        for m, d in zip(self.mem, [*dados, *[b""] * 4]): ctypes.memset(m, 0xAA, TAM); ctypes.memmove(m, d, len(d))
        self.avisos = 0; self.dll._errno()[0] = 0
        r = f(*[self.base[v[0]] + (v[1] if len(v) > 1 else 0) if isinstance(v, tuple) else v for v in valores]); e = self.dll._errno()[0]
        if volta == "p": r = self.ponteiro(r)
        elif volta in (c_double, c_float): r = struct.pack("<d", r)
        # Ponteiros gravados na memória viram posição, para poder comparar.
        fim = [bytearray(m.raw) for m in self.mem]
        if 3 in self.guarda: v = struct.unpack_from("<Q", fim[3])[0]; fim[3] = self.ponteiro(v)
        return r, e, self.avisos, [bytes(x) if isinstance(x, bytearray) else x for x in fim]
    guarda = ()

def letras(s, larga): return s.encode("utf-16-le", "surrogatepass") + b"\0\0" if larga else s.encode("latin-1") + b"\0"
class Sorteio(random.Random):
    def palavra(s, alfabeto="abcABC xyz,.\t1é", n=14): return "".join(s.choice(alfabeto) for _ in range(s.randrange(n)))
    def numero(s):
        t = s.choice(["", " ", "\t ", "\n"]) + s.choice(["", "", "+", "-"]) + s.choice(["", "", "0", "0x", "0X", "0b"])
        t += "".join(s.choice(s.choice(["0123456789", "0123456789abcdefABCDEFzZ"])) for _ in range(s.choice([0, 1, 3, 9, 10, 11, 19, 20, 24])))
        return s.choice([t, t, str(s.choice([2**31, 2**32, 2**63, 2**64]) * s.choice([1, -1]) + s.randrange(-3, 3))]) + s.choice(["", "", "x", " 1", ".5"])
    def real(s):
        return struct.unpack("<d", struct.pack("<Q", s.getrandbits(64)))[0] if s.random() < .3 else s.choice([s.uniform(-10, 10), s.randrange(-9999, 9999) / 8, s.randrange(-999, 999) / 10 ** s.randrange(6), s.uniform(-1, 1) * 10 ** s.randrange(-30, 30), 0.0, -0.0, 0.5, 1.5, 2.5, 1e15, 9.5, 99.95, 0.0001, 5e-324, 2.2250738585072014e-308, 1.7976931348623157e308, float("inf"), float("-inf")])
    def texto_real(s):
        if s.random() < .15: return s.choice(["", " ", "-"]) + s.choice(["inf", "INFINITY", "infi", "nan", "NaN(12)", "nan(ind)", "nan(snan)", "nan(", ".", "+", "e5", ".e1", "-.", "0x", "0x.p1", "0x1p", "1e", "1e+", "1e-x", "0x1.8p3z"])
        if s.random() < .25: return f"0x{s.getrandbits(s.choice([4, 20, 60, 80])):x}" + s.choice(["", ".", f".{s.getrandbits(50):x}"]) + s.choice(["", f"p{s.randrange(-1200, 1100)}", f"P+{s.randrange(9)}"])
        if s.random() < .3: return repr(s.real())
        return s.choice(["", "-", "+", "  "]) + "".join(s.choice("0123456789") for _ in range(s.choice([0, 1, 5, 17, 30]))) + s.choice(["", ".", "." + "".join(s.choice("0123456789") for _ in range(s.choice([0, 2, 20, 40])))]) + s.choice(["", "", f"e{s.randrange(-340, 320)}", f"E+{s.randrange(30)}"]) + s.choice(["", "", "f", "e", " "])

def g_texto(s):
    larga = s.random() < .5; t = c_int; w = lambda a, b: b if larga else a
    a, b = letras(s.palavra(), larga), letras(s.palavra(n=s.choice([2, 4, 14])), larga); n = s.randrange(18); c = s.choice([97, 32, 0, 66, 46, 233])
    if s.random() < .3: b = letras(s.palavra("abAB", 6), larga); a = letras(s.palavra("abAB", 12), larga)
    casos = [("strcmp wcscmp", t, [ptr, ptr], [(1,), (2,)]), ("strncmp wcsncmp", t, [ptr, ptr, c_size], [(1,), (2,), n]), ("_stricmp _wcsicmp", t, [ptr, ptr], [(1,), (2,)]), ("_strnicmp _wcsnicmp", t, [ptr, ptr, c_size], [(1,), (2,), n]), ("strcoll wcscoll", t, [ptr, ptr], [(1,), (2,)]),
        ("strlen wcslen", c_size, [ptr], [(1,)]), ("strnlen wcsnlen", c_size, [ptr, c_size], [(1,), n]), ("strchr wcschr", "p", [ptr, c_int], [(1,), c]), ("strrchr wcsrchr", "p", [ptr, c_int], [(1,), c]), ("strstr wcsstr", "p", [ptr, ptr], [(1,), (2,)]),
        ("strspn wcsspn", c_size, [ptr, ptr], [(1,), (2,)]), ("strcspn wcscspn", c_size, [ptr, ptr], [(1,), (2,)]), ("strpbrk wcspbrk", "p", [ptr, ptr], [(1,), (2,)]), ("strtok_s wcstok_s", "p", [ptr] * 3, [(1,), (2,), (3,)]),
        ("strcpy wcscpy", "p", [ptr, ptr], [(1,), (2,)]), ("strcat wcscat", "p", [ptr, ptr], [(1,), (2,)]), ("strncpy wcsncpy", "p", [ptr, ptr, c_size], [(1,), (2,), n]), ("strncat wcsncat", "p", [ptr, ptr, c_size], [(1,), (2,), n]),
        ("strcpy_s wcscpy_s", t, [ptr, c_size, ptr], [(1,), n, (2,)]), ("strcat_s wcscat_s", t, [ptr, c_size, ptr], [(1,), n, (2,)]), ("strncpy_s wcsncpy_s", t, [ptr, c_size, ptr, c_size], [(1,), n, (2,), s.choice([0, 1, 5, 9, 2**64 - 1])]), ("strncat_s wcsncat_s", t, [ptr, c_size, ptr, c_size], [(1,), n, (2,), s.choice([0, 1, 5, 9, 2**64 - 1])]),
        ("_strrev _wcsrev", "p", [ptr], [(1,)]), ("_strset _wcsset", "p", [ptr, c_int], [(1,), c or 65]), ("_strnset _wcsnset", "p", [ptr, c_int, c_size], [(1,), 65, n]), ("_strset_s _wcsset_s", t, [ptr, c_size, c_int], [(1,), n, 65]), ("_strnset_s _wcsnset_s", t, [ptr, c_size, c_int, c_size], [(1,), n, 65, s.randrange(9)]),
        ("_strlwr _wcslwr", "p", [ptr], [(1,)]), ("_strupr _wcsupr", "p", [ptr], [(1,)]), ("_strlwr_s _wcslwr_s", t, [ptr, c_size], [(1,), n]), ("_strupr_s _wcsupr_s", t, [ptr, c_size], [(1,), n]), ("strxfrm wcsxfrm", c_size, [ptr, ptr, c_size], [(1,), (2,), n]),
        ("memchr memchr", "p", [ptr, c_int, c_size], [(1,), c, n]), ("memcmp memcmp", t, [ptr, ptr, c_size], [(1,), (2,), n]), ("_memicmp _memicmp", t, [ptr, ptr, c_size], [(1,), (2,), n]), ("_memccpy _memccpy", "p", [ptr, ptr, c_int, c_size], [(1,), (2,), c, n]), ("memcpy_s memcpy_s", t, [ptr, c_size, ptr, c_size], [(1,), n, s.choice([(2,), (2,), None]), s.randrange(18)]), ("memmove_s memmove_s", t, [ptr, c_size, ptr, c_size], [(1,), n, (1, s.randrange(6)), s.randrange(18)]),
        ("mbstowcs mbstowcs", c_size, [ptr, ptr, c_size], [s.choice([None, (3,)]), (1,), n]), ("wcstombs wcstombs", c_size, [ptr, ptr, c_size], [s.choice([None, (3,)]), (1,), n]), ("mbtowc mbtowc", t, [ptr, ptr, c_size], [(3,), (1,), n % 3]), ("wctomb wctomb", t, [ptr, ctypes.c_ushort], [(3,), s.choice([65, 233, 0, 256, 8364])]),
        ("mbstowcs_s mbstowcs_s", t, [ptr, ptr, c_size, ptr, c_size], [(2,), (0,), n or 1, (1,), s.choice([0, 3, 9, 2**64 - 1])]), ("wcstombs_s wcstombs_s", t, [ptr, ptr, c_size, ptr, c_size], [(2,), (0,), n or 1, (1,), s.choice([0, 3, 9, 2**64 - 1])])]
    nomes, volta, tipos, v = s.choice(casos); nome = nomes.split()[larga]
    if "mbs" in nome or "mbtowc" in nome: a = letras(s.palavra(), False)
    if nome.startswith(("wcstombs",)): a = letras(s.palavra("abc é€", 12), True)
    return nome, volta, tipos, v, [b"", a, b], (3,) if "tok_s" in nome else ()
def g_letras(s):
    if s.random() < .5: return s.choice("isalpha isupper islower isdigit isxdigit isspace ispunct isalnum isprint isgraph iscntrl isblank toupper tolower _toupper _tolower __isascii __toascii __iscsym __iscsymf".split()), c_int, [c_int], [s.randrange(-1, 256)], [], ()
    nome = s.choice("iswalpha iswupper iswlower iswdigit iswxdigit iswspace iswpunct iswalnum iswprint iswgraph iswcntrl iswblank iswascii __iswcsym __iswcsymf towupper towlower btowc wctob".split())
    return nome, ctypes.c_ushort if nome.startswith(("tow", "btowc")) else c_int, [ctypes.c_ushort], [s.choice([s.randrange(128), s.randrange(256)])], [], ()
def g_inteiros(s):
    larga = s.random() < .5; base = s.choice([0, 0, 10, 10, 16, 8, 2, 36, 1, 37, -1]); a = letras(s.numero(), larga)
    if s.random() < .4:
        nome = s.choice(["_itoa _itow", "_ltoa _ltow", "_ultoa _ultow", "_i64toa _i64tow", "_ui64toa _ui64tow"]).split()[larga] + "_s"; bits = 64 if "64" in nome else 32
        return nome, c_int, [c_i64 if bits == 64 else c_int, ptr, c_size, c_int], [s.choice([0, -1, 1, 2**(bits - 1) - 1, -2**(bits - 1), s.getrandbits(bits - 1), -s.getrandbits(20)]), (0,), s.choice([0, 1, 2, 11, 12, 34, 66, 70]), s.choice([10, 10, 2, 16, 36, 1, 37])], [], ()
    if s.random() < .3: nome, v = s.choice([("atoi _wtoi", c_int), ("atol _wtol", c_int), ("atoll _wtoll", c_i64), ("_atoi64 _wtoi64", c_i64)]); return nome.split()[larga], v, [ptr], [(1,)], [b"", a], ()
    nome, v = s.choice([("strtol wcstol", c_int), ("strtoul wcstoul", ctypes.c_uint), ("strtoll wcstoll", c_i64), ("strtoull wcstoull", c_u64), ("_strtoi64 _wcstoi64", c_i64), ("_strtoui64 _wcstoui64", c_u64)])
    return nome.split()[larga], v, [ptr, ptr, c_int], [(1,), s.choice([(3,), (3,), None]), base], [b"", a], (3,)
def g_reais(s):
    larga = s.random() < .3; nome, v = s.choice([("strtod wcstod", c_double)] * 3 + [("strtof wcstof", c_float)])
    return nome.split()[larga], v, [ptr, ptr], [(1,), (3,)], [b"", letras(s.texto_real(), larga)], (3,)
def g_formato(s):
    larga = s.random() < .35; op = s.choice([0, 1, 2, 2 | 32, 4, 4 | 2, 1 | 4, 2 | 16, 36]); modelo = s.palavra("ab ", 4); args = []
    for _ in range(s.choice([1, 1, 2, 3])):
        largura = s.choice(["", "", str(s.randrange(1, 30)), "*"]); casas = s.choice(["", "", ".", "." + str(s.choice([0, 1, 2, 3, 5, 6, 10, 17, 40])), ".*"])
        if largura == "*": args.append(s.randrange(-20, 20))
        if casas == ".*": args.append(s.randrange(-3, 12))
        tipo = s.choice("dddiuxXopcCsSfFeEgGaAfeg"); pref = ""
        if tipo in "diuxXo": pref = s.choice(["", "", "h", "hh", "l", "ll", "I64", "I32", "I", "z", "j", "t"]); args.append(s.choice([0, 1, -1, 42, s.getrandbits(64), s.getrandbits(32), -s.getrandbits(31), s.getrandbits(8)]))
        elif tipo == "p": args.append(s.choice([0, s.getrandbits(48)]))
        elif tipo in "cC": pref = s.choice(["", "", "h", "l", "w"]); args.append(s.choice([65, 122, 233, 0, 8364]))
        elif tipo in "sS":
            pref = s.choice(["", "", "h", "l", "w"]); antigo = larga and op & 4
            e_largo = pref in "lw" and pref != "" or pref == "" and ((tipo == "s") if antigo else (tipo == "S")); args.append(s.choice([("T", e_largo), ("T", e_largo), 0]))
        else: args.append(("F", s.real() if s.random() < .95 else struct.unpack("<d", struct.pack("<Q", s.choice([0x7ff8 << 48, 0xfff8 << 48, 0x7ff0 << 48 | 1, 0xfff0 << 48 | 5, 0x7ff8 << 48 | 9])))[0]))
        modelo += "%" + "".join(s.choice("-+ #0") for _ in range(s.choice([0, 0, 1, 2]))) + largura + casas + pref + tipo + s.palavra("ab%%"[:2] + "|", 3)
    if s.random() < .03: modelo += s.choice(["%", "%5", "%y", "%lk", "%.", "%-", "%q", "%%"])
    return modelo, larga, op, args
def formato(s, lados):
    modelo, larga, op, args = g_formato(s); nome, extra = s.choice([("vsprintf", 0), ("vsprintf", 0), ("vsprintf_s", 0), ("vsnprintf_s", 1)])
    cabe = s.choice([0, 1, 5, 12, 200, 200]); max_ = s.choice([0, 3, 9, 100, 2**64 - 1]); texto = s.palavra("abc é", 12); saidas = []
    for l in lados:
        t = ctypes.create_string_buffer(letras(texto, False)); w = ctypes.create_string_buffer(letras(texto, True)); lista = (c_u64 * (len(args) + 4))()
        for i, a in enumerate(args):
            lista[i] = (ctypes.addressof(w if a[1] else t) if a[0] == "T" else struct.unpack("<Q", struct.pack("<d", a[1]))[0]) if isinstance(a, tuple) else a & 2**64 - 1
        f = "__stdio_common_" + (nome.replace("vsprintf", "vswprintf").replace("vsnprintf", "vsnwprintf") if larga else nome)
        nulo = cabe == 0 and op & 3 and nome == "vsprintf"
        saidas.append(l.chamar(f, c_int, [c_u64, ptr, c_size] + [c_size] * extra + [ptr, ptr, ptr], [op, None if nulo else (0,), cabe] + [max_] * extra + [(1,), None, ctypes.addressof(lista)], [b"", letras(modelo, larga)]))
    return (f, op, cabe, max_, modelo, args, texto), saidas
def varredura(s, lados):
    """`sscanf` com modelo e texto que combinam de vez em quando."""
    larga = s.random() < .35; op = s.choice([0, 0, 1, 2, 4, 6]); modelo = ""; texto = ""; tipos = []
    for _ in range(s.choice([1, 1, 2, 3])):
        t = s.choice("dddiuxXopfegaasscSC[[n"); largura = s.choice(["", "", "", "1", "3", "5", "12"]); mudo = s.choice(["", "", "", "", "*"]); pref = ""
        if t in "diuxXon": pref = s.choice(["", "", "h", "hh", "l", "ll", "I64", "I32", "z"]); texto += s.numero()
        elif t == "p": texto += f"{s.getrandbits(40):x}"
        elif t in "fega": pref = s.choice(["", "l", "l", "L"]); texto += s.texto_real()
        else: pref = s.choice(["", "", "h", "l"]); texto += s.palavra("abc xyz1-]", 9)
        nome = t + s.choice(["a-c]", "^x]", "]ab]", "abc1-]", "^ ]", "c-a]", "0-9]"]) if t == "[" else t
        modelo += "%" + mudo + largura + pref + nome; meio = s.choice(["", "", " ", ",", "x", "%%"]); modelo += meio; texto += s.choice([meio.replace("%%", "%"), meio.replace("%%", "%"), "", " ", ","])
        if not mudo: tipos.append((t in "sScC[", s.choice([0, 1, 4, 30, 60])))
    if s.random() < .03: modelo += s.choice(["%", "%y", "%5", "%[ab", "%l"])
    n = s.choice([2**64 - 1, 2**64 - 1, len(texto), 3]); saidas = []
    for l in lados:
        lista = (c_u64 * 12)(); i = 0; k = 0
        for texto_, cabe in tipos:
            lista[i] = l.base[0] + 128 * k; i += 1; k += 1
            if texto_ and op & 1: lista[i] = cabe; i += 1
        saidas.append(l.chamar("__stdio_common_vswscanf" if larga else "__stdio_common_vsscanf", c_int, [c_u64, ptr, c_size, ptr, ptr, ptr], [op, (1,), n, (2,), None, ctypes.addressof(lista)], [b"", letras(texto, larga), letras(modelo, larga)]))
    return (("sscanf", "swscanf")[larga], op, n, modelo, texto, tipos), saidas

def data(s): return struct.pack("<9i", s.randrange(60), s.randrange(60), s.randrange(24), s.randrange(1, 29), s.randrange(12), s.randrange(70, 200), s.randrange(7), s.randrange(366), s.choice([0, 0, 0, 1]))
def g_tempo(s):
    t = struct.pack("<q", s.choice([s.randrange(2**31), s.randrange(33 * 10**9), s.randrange(-50000, 50000), s.getrandbits(36), -1]))
    if s.random() < .4: f = s.choice(["_gmtime64_s", "_localtime64_s"]); return f, c_int, [ptr, ptr], [(0,), (1,)], [b"", t], ()
    if s.random() < .3: return "_ctime64_s", c_int, [ptr, c_size, ptr], [(0,), s.choice([26, 40, 25, 5]), (1,)], [b"", t], ()
    if s.random() < .5:
        d = struct.pack("<9i", *(s.choice([s.randrange(60), s.randrange(-99, 999)]) for _ in range(3)), s.randrange(-40, 60), s.randrange(-15, 30), s.choice([s.randrange(60, 200), s.randrange(1000, 1103)]), 0, 0, s.choice([-1, 0, 1]))
        return s.choice(["_mktime64", "_mkgmtime64"]), c_i64, [ptr], [(1,)], [b"", d], ()
    if s.random() < .2: return "asctime_s", c_int, [ptr, c_size, ptr], [(0,), 26, (1,)], [b"", data(s) if s.random() < .7 else struct.pack("<9i", *(s.randrange(-1, 40) for _ in range(9)))], ()
    larga = s.random() < .3; d = bytearray(data(s)); a = struct.unpack_from("<i", d, 20)[0]
    # Dia da semana coerente com o dia do ano, senão a semana do ano não tem sentido.
    import datetime; q = datetime.date(1900 + a, 1, 1) + datetime.timedelta(s.randrange(365)); struct.pack_into("<i", d, 24, (q.weekday() + 1) % 7); struct.pack_into("<i", d, 28, q.timetuple().tm_yday - 1)
    m = "".join(s.choice(["", "", "ab "]) + "%" + s.choice(["", "", "#", "E", "O"]) + s.choice("aAbBcCdDeFgGhHIjmMnprRStTuUVwWxXyYzZ%") for _ in range(s.choice([1, 1, 2, 4]))) + s.choice([""] * 20 + ["%", "%q"])
    return ("wcsftime" if larga else "strftime"), c_size, [ptr, c_size, ptr, ptr], [(0,), s.choice([200, 200, 200, 5, 1]), (1,), (2,)], [b"", letras(m, larga), bytes(d)], ()
PASTA = tempfile.mkdtemp(prefix="basculante_") if "--so" in sys.argv else ""
def arquivo(s, lados):
    """Uma sequência de operações sobre um arquivo, cada lado na própria pasta."""
    baixo = s.random() < float(os.environ.get("BAIXO", ".3")); passos = []; letra = lambda n: bytes(s.choice(b"ab\n\r\n1 2\x1a\xc3\xa9x") for _ in range(s.randrange(n)))
    comeco = s.choice([b"", letra(40), letra(400), letra(40) * 300, b"\xef\xbb\xbf" + letra(30), b"\xff\xfe" + letras("ab\r\nc\n", True)])
    if baixo:
        modo = s.choice([0, 1, 2]) | s.choice([0, 0, 8]) | s.choice([0, 0x100]) | s.choice([0, 0, 0x200]) | s.choice([0x8000, 0x4000, 0x4000, 0, 0x40000, 0x20000, 0x10000]) | s.choice([0, 0, 0, 0x400])
        passos.append(("_sopen_s", c_int, [ptr, ptr, c_int, c_int, c_int], [(0,), "nome", modo, 0x40, 0x180], [b""]))
        for _ in range(s.randrange(1, 9)):
            par = lambda n: s.choice([n, n, n & ~1, n & ~1])
            passos.append(s.choice([
                lambda: ("_read", c_int, [c_int, ptr, c_uint], ["fd", (0,), par(s.randrange(300))], [b""]), lambda: ("_read", c_int, [c_int, ptr, c_uint], ["fd", (0,), par(s.randrange(12))], [b""]),
                lambda: (lambda t: ("_write", c_int, [c_int, ptr, c_uint], ["fd", (0,), par(len(t))], [t]))(letra(60)), lambda: ("_lseeki64", c_i64, [c_int, c_i64, c_int], ["fd", s.randrange(-20, 60), s.randrange(3)], []),
                lambda: ("_telli64", c_i64, [c_int], ["fd"], []), lambda: ("_eof", c_int, [c_int], ["fd"], []), lambda: ("_filelengthi64", c_i64, [c_int], ["fd"], []),
                lambda: ("_chsize_s", c_int, [c_int, c_i64], ["fd", s.choice([s.randrange(50), 5000, -1])], []), lambda: ("_setmode", c_int, [c_int, c_int], ["fd", s.choice([0x4000, 0x8000, 0x8000, 5])], []), lambda: ("_isatty", c_int, [c_int], ["fd"], []),
            ])())
        # Depois de aumentar um arquivo Unicode, a leitura no Windows devolve lixo.
        if modo & 0x70000 and any(p[0] == "_chsize_s" for p in passos): passos = [p for p in passos if p[0] != "_read"]
        passos.append(("_close", c_int, [c_int], ["fd"], []))
    else:
        modo = s.choice(["r", "w", "a", "r+", "w+", "a+", "r+", "r"]) + s.choice(["", "b", "t", "b", "", "", ", ccs=UTF-8", ", ccs=UNICODE", "x", "c", "N"]); largo = "ccs" in modo
        # Fluxo Unicode só com texto válido: com bytes soltos a posição estimada não segue regra nenhuma.
        if largo: comeco = s.choice([b"", b"\xef\xbb\xbf"]) + (s.palavra("ab\nc é€", 40) * s.choice([1, 1, 90])).replace("\n", s.choice(["\n", "\r\n"])).encode()
        passos.append(("fopen", "F", [ptr, ptr], ["nome", (0,)], [modo.encode() + b"\0"]))
        if s.random() < .3 and not largo: passos.append(("setvbuf", c_int, [ptr, ptr, c_int, c_size], ["F", None, s.choice([0, 0x40, 4, 4]), s.choice([2, 5, 16, 100, 1])], []))
        lado = proibido = ""
        for _ in range(s.randrange(1, 12)):
            curtos = [
                lambda: ("fread", c_size, [ptr, c_size, c_size, ptr], [(0,), s.choice([1, 1, 2, 3, 7]), s.randrange(70), "F"], [b""]), lambda: ("fgetc", c_int, [ptr], ["F"], []), lambda: ("fgetc", c_int, [ptr], ["F"], []),
                lambda: ("fgets", "p", [ptr, c_int, ptr], [(0,), s.choice([1, 2, 5, 30, 200]), "F"], [b""]), lambda: (lambda t: ("fwrite", c_size, [ptr, c_size, c_size, ptr], [(0,), s.choice([1, 1, 2]), len(t) // 2, "F"], [t]))(letra(120)),
                lambda: ("fputc", c_int, [c_int, ptr], [s.choice(b"a\n\r\x1a"), "F"], []), lambda: ("fputs", c_int, [ptr, ptr], [(0,), "F"], [letra(20) + b"\0"]), lambda: ("ungetc", c_int, [c_int, ptr], [s.choice(b"az\n"), "F"], [])]
            largos = [lambda: ("fgetwc", c_ushort, [ptr], ["F"], []), lambda: ("fgetws", "p", [ptr, c_int, ptr], [(0,), s.choice([2, 5, 30]), "F"], [b""]), lambda: ("fputwc", c_ushort, [c_ushort, ptr], [ord(s.choice("aé\n€")), "F"], []), lambda: ("fputws", c_int, [ptr, ptr], [(0,), "F"], [letras(s.palavra("ab\né€", 12), True)])]
            comuns = [lambda: ("_fseeki64", c_int, [ptr, c_i64, c_int], ["F", s.choice([0, 0, s.randrange(-20, 60)]), s.randrange(3)], []), lambda: ("_ftelli64", c_i64, [ptr], ["F"], []), lambda: ("_ftelli64", c_i64, [ptr], ["F"], []), lambda: ("feof", c_int, [ptr], ["F"], []), lambda: ("ferror", c_int, [ptr], ["F"], []),
                lambda: ("fflush", c_int, [ptr], ["F"], []), lambda: ("rewind", None, [ptr], ["F"], []), lambda: ("clearerr", None, [ptr], ["F"], [])]
            p = s.choice((largos if largo else curtos) * (1 if s.random() < .7 or largo else 2) + comuns)()
            # A linguagem C não define ler logo depois de gravar, nem o contrário, sem se posicionar no meio.
            agora = "ler" if p[0] in ("fread", "fgetc", "fgets", "ungetc", "fgetwc", "fgetws") else "gravar" if "put" in p[0] or p[0] == "fwrite" else ""
            if agora and lado not in ("", agora) or p[0] == "fflush" and lado == "ler": continue
            # Em Unicode, voltar e gravar por cima da marca inicial deixa o arquivo sem código definido.
            if largo and p[0] in ("_fseeki64", "rewind"): proibido = "gravar"
            if agora and agora == proibido: continue
            lado = "" if p[0] in ("_fseeki64", "rewind", "fflush") else agora or lado; passos.append(p)
        passos.append(("fclose", c_int, [ptr], ["F"], []))
    saidas = []; Lado.guarda = ()
    for i, l in enumerate(lados):
        nome = os.path.join(PASTA, f"{os.getpid()}_{i}.txt")
        if not baixo and largo:
            # O Windows guarda, de um arquivo para o outro, se o último lido em UTF-8 tinha acentos; isto limpa.
            with open(nome, "wb") as f: f.write(b"abc")
            limpa = l.chamar("fopen", c_u64, [ptr, ptr], [(0,), (1,)], [nome.encode("mbcs") + b"\0", b"r, ccs=UTF-8\0"])[0]; l.chamar("fgetwc", c_int, [ptr], [limpa], []); l.chamar("fclose", c_int, [ptr], [limpa], [])
        with open(nome, "wb") as f: f.write(comeco)
        n = ctypes.create_string_buffer(nome.encode("mbcs")); fluxo = 0; fd = -1; r = []
        for f, volta, tipos, valores, dados in passos:
            vs = [ctypes.addressof(n) if v == "nome" else fluxo if v == "F" else fd if v == "fd" else v for v in valores]
            x = l.chamar(f, c_u64 if volta == "F" else volta, tipos, vs, dados)
            if volta == "F":
                fluxo = x[0]; r.append((f, bool(fluxo), *x[1:3]))
                if not fluxo: break
            elif f == "_sopen_s":
                fd = struct.unpack_from("<i", x[3][0])[0]; r.append((f, x[0], fd < 0, *x[1:3]))
                if fd < 0: break
            else: r.append((f, x[0], x[1], x[2], x[3][0]) if dados == [b""] else (f, *x[:3]))
        try: r.append(open(nome, "rb").read())
        except OSError as e: r.append(str(e.errno))
        saidas.append(r)
    a, b = saidas; k = next((k for k, (x, y) in enumerate(zip(a, b)) if x != y), -1)
    if a == b: k = 0
    corta = lambda x: (x[0], [p.split(b"\xaa" * 6)[0][:80] if isinstance(p, bytes) else p for p in x[1:]]) if isinstance(x, tuple) else x[:200]
    caso = (("baixo" if baixo else "fluxo") + ":" + (passos[k][0] if k < len(passos) else "conteúdo"), k, len(comeco), comeco[:60], [(p[0], [v for v in p[3] if v not in ("F", "fd", "nome")], *[d[:60] for d in p[4]]) for p in passos])
    return caso, [(corta(x[k]), 0, 0, []) if a != b else 0 for x in (a, b)]
UM = "sin cos tan asin acos atan sinh cosh tanh asinh acosh atanh exp exp2 expm1 log log10 log2 log1p sqrt cbrt erf erfc tgamma lgamma ceil floor trunc round rint nearbyint logb _j0 _j1 _y0 _y1".split()
DOIS = "pow fmod remainder atan2 hypot copysign fdim fmax fmin nextafter".split(); EXATAS = set("ceil floor trunc round rint nearbyint logb fmod remainder copysign fmax fmin fdim nextafter sqrt fma scalbn remquo frexp modf nexttoward ldexp".split())
def ordem(x, f): v = struct.unpack("<i" if f else "<q", struct.pack("<f" if f else "<d", x))[0]; return v if v >= 0 else -(v & (2**31 - 1 if f else 2**63 - 1))
def matematica(s, lados):
    """Valor, errno e os avisos de inválido, divisão por zero e excesso. Fora das contas exatas, aceita o número vizinho (E1 da A07)."""
    simples = s.random() < .35; t = c_float if simples else c_double; esp = [0.0, -0.0, 1.0, -1.0, 0.5, 2.0, -2.0, 3.0, 10.0, 1e-10, float("inf"), float("-inf"), float("nan"), 2.5, -3.5, 0.75]
    def real():
        r = s.random()
        if r < .15: return s.choice(esp)
        if r < .35: b = s.getrandbits(32 if simples else 64); return struct.unpack("<f" if simples else "<d", struct.pack("<I" if simples else "<Q", b))[0]
        if r < .5: return s.randrange(-40, 40) / s.choice([1, 2, 4])
        return s.choice([s.uniform(-1, 1), s.uniform(-10, 10), s.uniform(-800, 800), s.uniform(0, 3), 1 + s.uniform(-1, 1) * 2.0 ** -s.randrange(50), s.uniform(-1, 1) * 10.0 ** s.randrange(-20, 20)])
    r = s.random(); extra = []; volta = t; depois = None
    if r < .6: nome = s.choice(UM); args = [real()]; tipos = [t]
    elif r < .85: nome = s.choice(DOIS); args = [real(), real()]; tipos = [t, t]
    else: nome, args, tipos, volta = s.choice([("fma", [real(), real(), real()], [t] * 3, t), ("scalbn", [real(), s.randrange(-1200, 1200)], [t, c_int], t), ("remquo", [real(), real(), (0,)], [t, t, ptr], t), ("frexp", [real(), (0,)], [t, ptr], t), ("modf", [real(), (0,)], [t, ptr], t), ("lround", [real()], [t], c_int), ("llround", [real()], [t], c_i64), ("lrint", [real()], [t], c_int), ("llrint", [real()], [t], c_i64), ("ilogb", [real()], [t], c_int), ("_fpclass", [real()], [t], c_int), ("_finite", [real()], [t], c_int), ("_isnan", [real()], [t], c_int)])
    bessel = nome[:2] in ("_j", "_y")
    if bessel or nome == "frexp": tipos = [c_double, *tipos[1:]]; volta = c_double; simples = False
    if nome == "hypot" and simples: nome = "_hypot"
    if simples and nome not in ("_finite", "_isnan", "_fpclass"): nome += "f"
    elif nome in ("_finite", "_isnan", "_fpclass"): tipos = [c_double]
    args = [struct.unpack("<f", struct.pack("<f", max(min(a, 3e38), -3e38) if a == a and abs(a) != float("inf") else a))[0] if x is c_float else a for a, x in zip(args, tipos)]
    modo = s.choice([0, 0, 0, 0x100, 0x200, 0x300]) if nome.rstrip("f") in ("rint", "nearbyint", "lrint", "llrint") else 0; saidas = []
    for l in lados:
        l.dll._controlfp(modo, 0x300); l.dll._clearfp(); a = l.chamar(nome, volta, tipos, args, []); sinais = l.dll._statusfp() & (0 if any(x != x for x in args if isinstance(x, float)) else 0x1C); l.dll._controlfp(0, 0x300); saidas.append((*a[:2], sinais, a[3]))
    a, b = saidas
    if volta in (c_float, c_double):
        x, y = struct.unpack("<d", a[0])[0], struct.unpack("<d", b[0])[0]; saidas = [(z, *o[1:]) for z, o in zip((x, y), saidas)]; f = volta is c_float
        base = nome.rstrip("f") if nome not in ("erf",) else nome; perto = False
        if x != x and y != y: perto = math.copysign(1, x) == math.copysign(1, y)
        elif x == x and y == y:
            d = abs(ordem(x, f) - ordem(y, f)); limite = 0 if base in EXATAS else 3 if base in ("erf", "er", "erfc", "expm1", "cbrt", "acosh", "asinh", "atanh") else 1
            if bessel: perto = abs(x - y) <= 1e-13 * max(1, abs(x)) + abs(args[-1]) ** .5 * 1e-15 if abs(args[-1]) < 1e15 else abs(y) <= 1 # o ângulo do Windows perde os últimos bits
            elif "gamma" in nome: perto = d <= 1 or abs(x - y) <= (1e-6 if f else 1e-13) * (max(1, abs(x)) if "lg" in nome else abs(x))
            else: perto = d <= limite
            if d: k = d if d < 99 else "99 ou mais"; DISTANCIAS.setdefault(nome, {}).setdefault(k, 0); DISTANCIAS[nome][k] += 1
        if not perto and "lgamma" in nome and args[0] < -1 and abs(x - y) < 1e-2: perto = True; DISTANCIAS[nome]["perto de polo"] = DISTANCIAS[nome].get("perto de polo", 0) + 1  # E3 da A07: o Windows perde precisão
        if perto: saidas = [(0, *o[1:]) for o in saidas]
    return (nome, args, modo), saidas
DISTANCIAS = {}
GRUPOS = {"matematica": matematica, "arquivo": arquivo, "texto": g_texto, "letras": g_letras, "inteiros": g_inteiros, "reais": g_reais, "tempo": g_tempo, "formato": formato, "varredura": varredura}

def grupo(nome, segundos, semente):
    copia = NOSSA.with_name(f"nossa_{os.getpid()}.dll"); shutil.copy(NOSSA, copia); ctypes.CDLL("ucrtbase").setlocale(0, b"C")  # o Python escolhe o idioma da máquina
    lados = [Lado(ctypes.CDLL("ucrtbase")), Lado(ctypes.CDLL(str(copia)))]
    s = Sorteio(semente); fim = time.time() + segundos; n = falhas = 0; vistos = {}
    while time.time() < fim:
        n += 1
        if nome in ("arquivo", "formato", "varredura", "matematica"): Lado.guarda = (); caso, (a, b) = GRUPOS[nome](s, lados)
        else:
            f, volta, tipos, valores, dados, guarda = GRUPOS[nome](s); Lado.guarda = guarda; caso = (f, valores, dados)
            a, b = (l.chamar(f, volta, tipos, valores, dados) for l in lados)
        if a != b:
            falhas += 1; chave = caso[0]; vistos[chave] = vistos.get(chave, 0) + 1
            if vistos[chave] <= 2 and sum(vistos.values()) < 200: muda = [(i, k, x[k], y[k]) for i, (x, y) in enumerate(zip(a[3], b[3])) if isinstance(x, bytes) for k in range(min(len(x), len(y))) if x[k] != y[k]][:3]; print(f"  {caso} {muda}\n    windows {resumo(a)}\n    nossa   {resumo(b)}")
    print(f"{nome}: {n} casos, {falhas} diferenças {vistos or ''} {DISTANCIAS or ''}", flush=True); sys.stdout.flush(); shutil.rmtree(PASTA, ignore_errors=True); os._exit(falhas != 0)
def resumo(r): return r[0], f"errno {r[1]}", f"avisos {r[2]}", [x if isinstance(x, tuple) else x.split(b"\xaa\xaa\xaa\xaa")[0][:90] for x in r[3]]

def main():
    sys.stdout.reconfigure(encoding="utf-8", errors="backslashreplace"); args = sys.argv[1:]; op = {"--segundos": 10, "--semente": 1}
    while args and args[0] in op: op[args[0]] = int(args[1]); args = args[2:]
    if args[:1] == ["--so"]: grupo(args[1], op["--segundos"], op["--semente"])
    for v in NOSSA.parent.glob("nossa_*.dll"):
        try: v.unlink(missing_ok=True)
        except PermissionError: pass  # outra rodada ainda usa
    with concurrent.futures.ThreadPoolExecutor(3) as fila:
        rs = list(fila.map(lambda g: subprocess.run([sys.executable, __file__, "--segundos", str(op["--segundos"]), "--semente", str(op["--semente"]), "--so", g], capture_output=True, env={**os.environ, "PYTHONIOENCODING": "utf-8:backslashreplace"}), args or GRUPOS))
    for g, r in zip(args or GRUPOS, rs): print(r.stdout.decode(errors="replace").rstrip()); (r.stderr or r.returncode not in (0, 1)) and print(f"{g}: caiu com {r.returncode & 0xffffffff:#x} {r.stderr.decode(errors='replace')[-600:]}")
    sys.exit(any(r.returncode for r in rs))
if __name__ == "__main__": main()
