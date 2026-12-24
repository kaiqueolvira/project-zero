"""Compara os nomes que a `setlocale` aceita, na nossa ucrtbase e na do Windows.
Uso: python nomes_c.py [semente]   (só no Windows)
Sorteia línguas, siglas, países e páginas da lista de idiomas do sistema, com os apelidos documentados.
"""
import _ctypes, ctypes, os, pathlib, random, shutil, sys
RAIZ = pathlib.Path(__file__).resolve().parents[2]; COPIA = RAIZ / f"target/nossa_{os.getpid()}.dll"
APELIDOS = "american|american english|australian|belgian|canadian|chh|chi|chinese-hongkong|chinese-simplified|chinese-singapore|chinese-traditional|dutch-belgian|english-aus|english-can|english-ire|english-nz|english-trinidad y tobago|english-uk|english-us|english-usa|french-belgian|french-canadian|french-swiss|german-austrian|german-lichtenstein|german-swiss|irish-english|italian-swiss|norwegian|norwegian-bokmal|norwegian-nynorsk|portuguese-brazilian|spanish-argentina|spanish-mexican|spanish-modern|swedish-finland|swiss|uk|us|usa".split("|")
PAISES = "america|britain|china|czech|england|great britain|holland|hong-kong|new-zealand|nz|pr china|puerto-rico|slovak|south africa|south-korea|trinidad & tobago|uk|united-states|us|PRC".split("|")
CANTOS = "C C_C POSIX C.utf8 LC_CTYPE=C xx zz-ZZ a pt-BR. pt-BR.ACP pt-BR_x pt_BR.1252 EN-us PT ptb. ptb.x ptb_BRA.0 english_us. _Brazil portuguese_ Portuguese__Brazil . .x .1252x .-5 .ACP .OCP .850".split() + ["", " portuguese", "portuguese brazil"]

def idiomas():
    k = ctypes.windll.kernel32; nomes = []
    chamada = ctypes.WINFUNCTYPE(ctypes.c_int, ctypes.c_wchar_p, ctypes.c_uint, ctypes.c_void_p)(lambda n, f, x: (nomes.append(n), 1)[1])
    k.EnumSystemLocalesEx(chamada, 1, None, None)
    def dado(n, q): b = ctypes.create_unicode_buffer(200); k.GetLocaleInfoEx(n, q, b, 200); return b.value
    return [(n, *(dado(n, q) for q in (0x1001, 0x1002, 3, 7))) for n in nomes]

def principal():
    sys.stdout.reconfigure(encoding="utf-8"); s = random.Random(int(sys.argv[1]) if len(sys.argv) > 1 else 1)
    shutil.copy(RAIZ / "target/sistema/x86_64-pc-windows-msvc/release/ucrtbase.dll", COPIA)
    lados = [ctypes.CDLL("ucrtbase"), ctypes.CDLL(str(COPIA), winmode=0)]; todos = [t for t in idiomas() if t[2]]
    linguas = [t[i] for t in todos for i in (1, 3)] + APELIDOS; lugares = [t[i] for t in todos for i in (2, 4)] + PAISES
    pedidos = APELIDOS + CANTOS + [f"{l}_{p}" for l in ("english", "chinese") for p in PAISES]
    for n, l, p, sl, sp in s.sample(todos, 400): pedidos += s.sample([n, l, sl, f"{l}_{p}", f"{sl}_{sp}"], 2)
    pedidos += [f"{s.choice(linguas)}_{s.choice(lugares)}{s.choice(['', '', '.850', '.utf8', '.ACP', '.OCP', '.'])}" for _ in range(500)]
    # Mais de 15 letras depois do ponto derrubam o Windows (E7 da A07).
    pedidos = [p for p in pedidos if p.isascii() and len(p.partition(".")[2]) < 16]
    def usar(u, p): u.setlocale.restype = ctypes.c_char_p; u.setlocale(0, b"C"); return u.setlocale(0, p.encode()), u.___lc_codepage_func()
    errados = [(p, w, n) for p in pedidos for w, n in [[usar(u, p) for u in lados]] if w != n]
    for e in errados[:30]: print("FALHA", *e)
    _ctypes.FreeLibrary(lados[1]._handle); COPIA.unlink(missing_ok=True)
    print(f"{len(pedidos)} nomes, {len(errados)} diferenças"); return len(errados)
if __name__ == "__main__":
    falhas = principal(); sys.stdout.flush()
    os._exit(falhas != 0)
