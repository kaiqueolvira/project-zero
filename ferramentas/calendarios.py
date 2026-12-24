"""Mede no Windows os calendários de cada idioma (A06) e grava a tabela que a biblioteca usa.

Só chama funções públicas (EnumCalendarInfoExEx, GetCalendarInfoEx, EnumTimeFormatsEx, GetDateFormatEx) e anota as
respostas. As regras estão em `specs/A06/SPEC.md`; o formato do arquivo, em `crates/formatos/src/nls/calendarios.rs`.
"""
import ctypes as C, datetime, pathlib, struct
K = C.WinDLL("kernel32"); SAIDA = pathlib.Path(__file__).resolve().parents[1] / "crates/formatos/src/nls/calendarios.bin"
_b = C.create_unicode_buffer(3000); TODOS = 0xFFFFFFFF; GENITIVO = 0x10000000
AVISO = C.WINFUNCTYPE(C.c_int, C.c_wchar_p, C.c_uint, C.c_wchar_p, C.c_void_p)
def listar(n, c, t):
    r = []; assert K.EnumCalendarInfoExEx(AVISO(lambda v, i, *_: r.append((v, i)) or 1), n, C.c_uint(c), None, C.c_uint(t), None); return r
def horas(n, o): r = []; assert K.EnumTimeFormatsEx(C.WINFUNCTYPE(C.c_int, C.c_wchar_p, C.c_void_p)(lambda v, _: r.append(v) or 1), n, o, None); return r
def genitivo(n, c, t): k = K.GetCalendarInfoEx(n, c, None, C.c_uint(t | GENITIVO), _b, 3000, None); assert k; return [_b[:k - 1]]
def data(n, d): h = (C.c_ushort * 8)(d.year, d.month, 0, d.day); k = K.GetDateFormatEx(n, 0, h, "yyyy M d", _b, 99, None); assert k; return [int(x) for x in _b[:k - 1].split()]
nomes = {}; K.EnumSystemLocalesEx(C.WINFUNCTYPE(C.c_int, C.c_wchar_p, C.c_uint, C.c_void_p)(lambda n, *_: nomes.setdefault(n, 1)), 0, None, None)
for i in range(0x400, 0x10000):  # têm código, mas não aparecem na lista
    if i % 0x400 and K.LCIDToLocaleName(i, _b, 99, 0x08000000): nomes.setdefault(_b.value, 1)
textos, listas = {}, {}
def guardar(valores): return listas.setdefault(tuple(textos.setdefault(v, len(textos)) for v in valores), len(listas))
def u16(*v): return struct.pack(f"<{len(v)}H", *v)
def grupo(itens): itens = list(itens); return u16(len(itens)) + b"".join(itens)

MESES = range(0x15, 0x2F); medidos = []; primeiro = {}; onde = {}; idiomas = []
def pai(n): K.GetLocaleInfoEx(n, 0x6D, _b, 99); return _b.value
for n in sorted(nomes, key=lambda n: (n.count("-") + n.count("_"), n)):
    partes = []
    for _, c in listar(n, TODOS, 1):
        tudo = [guardar([v for v, _ in listar(n, c, t)]) for t in range(1, 0x3B)] + [guardar(genitivo(n, c, t)) for t in MESES]
        # Só o que difere do mesmo calendário no idioma de cima ou no primeiro que o teve, o que der menos.
        def muda(i): return [(k, v) for k, v in enumerate(tudo) if i is None or v != medidos[i][k]]
        base = min({onde.get((pai(n), c)), primeiro.get(c)}, key=lambda i: (len(muda(i)), i or 0)); dif = muda(base)
        i = len(medidos); medidos.append(tudo); primeiro.setdefault(c, i); onde[n, c] = i
        partes.append(bytes([c]) + u16(0xFFFF if base is None else base) + grupo(bytes([k]) + u16(v) for k, v in dif))
    idiomas.append(bytes([len(n)]) + n.encode("ascii") + u16(guardar(horas(n, 0)), guardar(horas(n, 2))) + grupo(partes))

# O ano persa segue a primavera astronômica: um bit por ano, aceso se tem 366 dias.
def ano_novo(a): return next(d for k in range(10, 29) if data("fa-IR", d := datetime.date(a, 3, k))[1:] == [1, 1])
novos = [ano_novo(a) for a in range(1601, 10000)]; comeco = data("fa-IR", novos[0])[0]; longos = [(b - a).days for a, b in zip(novos, novos[1:])]
assert set(longos) == {365, 366}; persa = bytearray(len(longos) // 8 + 1)
for i, d in enumerate(longos): persa[i // 8] |= (d == 366) << i % 8
# O de Umm al-Qura é publicado mês a mês: um bit por mês, aceso se tem 30 dias.
inicios = []; d = PRIMEIRO = datetime.date(1900, 4, 30)
while d <= datetime.date(2077, 11, 16):
    a, m, q = data("ar-SA", d); assert q == 1 and (a - 1318) * 12 + m - 1 == len(inicios), d; inicios.append(d); d += datetime.timedelta(29)
    if d <= datetime.date(2077, 11, 16) and data("ar-SA", d)[2] == 30: d += datetime.timedelta(1)
inicios.append(datetime.date(2077, 11, 17)); arabe = []
for a in range(0, len(inicios) - 1, 12): arabe.append(sum(((inicios[a + m + 1] - inicios[a + m]).days == 30) << m for m in range(12)))
def largo(s): s = s.encode("utf-16-le"); return u16(len(s) // 2) + s
sai = grupo(map(largo, textos)) + grupo(grupo(map(u16, l)) for l in listas) + grupo(idiomas) + grupo(bytes([x]) for x in persa) + grupo(map(u16, arabe))
SAIDA.write_bytes(sai)
print(f"{len(sai)} bytes: {len(idiomas)} idiomas, {len(medidos)} calendários, {len(textos)} textos, {len(listas)} listas; persa desde {comeco} ({novos[0]}), {len(longos)} anos; árabe {len(arabe)} anos")
