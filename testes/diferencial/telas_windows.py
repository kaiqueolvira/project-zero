"""Compara `lerrec --telas` com o que o Windows monta de ícones, cursores, diálogos, menus e teclas.

Uso: python telas_windows.py [segundos] [padrão]...
     python telas_windows.py --montados [segundos] [semente]   recursos sorteados, postos numa cópia do `lerrec`
Os arquivos são abertos como dados. Os diálogos são criados numa área de trabalho própria, que ninguém vê e
que some no fim, com classes vazias no lugar das que faltam: nada do arquivo é executado.
"""
import collections, ctypes as C, glob, os, random, shutil, struct, subprocess, sys, tempfile, time, zlib
from recursos_windows import LER, P, D, H, U, W, abrir, api, cru, desc, esc, fechar, ptr, windows
G = C.WinDLL("gdi32"); I = C.c_int; L = C.c_ssize_t; T = C.c_wchar_p
criar_icone = api(U.CreateIconFromResourceEx, P, P, D, I, D, I, I, D); info_icone = api(U.GetIconInfo, I, P, P); sumir_icone = api(U.DestroyIcon, I, P)
procurar = api(U.LookupIconIdFromDirectoryEx, I, P, I, I, I, D); objeto = api(G.GetObjectW, I, P, I, P); bits = api(G.GetDIBits, I, P, P, D, D, P, P, D); apagar = api(G.DeleteObject, I, P)
abrir_menu = api(U.LoadMenuIndirectW, P, P); sumir_menu = api(U.DestroyMenu, I, P); quantos = api(U.GetMenuItemCount, I, P); item = api(U.GetMenuItemInfoW, I, P, D, I, P); ajuda_menu = api(U.GetMenuContextHelpId, D, P)
abrir_teclas = api(U.LoadAcceleratorsW, P, P, P); copiar_teclas = api(U.CopyAcceleratorTableW, I, P, P, I); sumir_teclas = api(U.DestroyAcceleratorTable, I, P)
PROC = C.WINFUNCTYPE(L, P, D, P, P); GANCHO = C.WINFUNCTYPE(L, I, P, P)
criar_dialogo = api(U.CreateDialogIndirectParamW, P, P, P, P, PROC, P); sumir = api(U.DestroyWindow, I, P); mapear = api(U.MapDialogRect, I, P, P); seguir = api(U.CallNextHookEx, L, P, I, P, P)
mandar = api(U.SendMessageW, L, P, D, P, P); padrao = api(U.DefWindowProcW, L, P, D, P, P); classe_info = api(U.GetClassInfoExW, I, P, T, P); registrar = api(U.RegisterClassExW, H, P)
ajuda_janela = api(U.GetWindowContextHelpId, D, P); menu_de = api(U.GetMenu, P, P); area_cliente = api(U.GetClientRect, I, P, P); nome_classe = api(U.GetClassNameW, I, P, P, I)
criar_janela = api(U.CreateWindowExW, P, D, T, T, D, I, I, I, I, P, P, P, P); por_gancho = api(U.SetWindowsHookExW, P, I, GANCHO, P, D)
SISTEMA = {0x80: "Button", 0x81: "Edit", 0x82: "Static", 0x83: "ListBox", 0x84: "ScrollBar", 0x85: "ComboBox"}

def pontos(hdc, b):
    o = C.create_string_buffer(32); objeto(b, 32, o); l, a = struct.unpack_from("<ii", o, 4)
    cab = C.create_string_buffer(struct.pack("<IiiHHIIiiII", 40, l, -a, 1, 32, 0, 0, 0, 0, 0, 0) + b"\0" * 1024); m = C.create_string_buffer(l * a * 4)
    bits(hdc, b, 0, a, m, cab, 0); return l, a, m.raw[: l * a * 4]

def imagem(hdc, b, cursor):
    """Largura, altura, foco, cores (0xAARRGGBB) e máscara do ícone que o Windows montou."""
    h = criar_icone(b, len(b), not cursor, 0x30000, 0, 0, 0)
    if not h: return None
    i = C.create_string_buffer(32); info_icone(h, i); x, y = struct.unpack_from("<II", i, 4); mm, mc = struct.unpack_from("<QQ", i, 16)
    l, a, m = pontos(hdc, mm)
    if mc: _, _, c = pontos(hdc, mc); apagar(mc)
    else: a //= 2; c = m[l * a * 4:]; m = m[: l * a * 4]  # preto e branco: a imagem vem embaixo da máscara
    apagar(mm); sumir_icone(h); return l, a, x, y, c, bytes(1 if z else 0 for z in m[::4])

def menu(m, caminho=""):
    r = []
    for n in range(quantos(m)):
        texto = C.create_unicode_buffer(4096); i = C.create_string_buffer(struct.pack("<IIIIIIQQQQQI4xQ", 80, 0x147, 0, 0, 0, 0, 0, 0, 0, 0, C.addressof(texto), 4096, 0))
        item(m, n, 1, i); _, _, tipo, estado, num, _, sub = struct.unpack_from("<IIIIIIQ", i); c = f"{caminho}/{n}"
        r.append((c, str(tipo), str(estado), str(num) if not sub else "*", esc(cru(texto.value)), str(ajuda_menu(sub)) if sub else "-"))
        if sub: r += menu(sub, c)
    return r

class Dialogos:
    def __init__(s):
        mesa = api(U.CreateDesktopW, P, T, P, P, D, D, P)("BasculanteTelas", None, None, 0, 0x10000000, None)
        if not mesa or not api(U.SetThreadDesktop, I, P)(mesa): raise SystemExit("sem área de trabalho própria")
        s.vazia = PROC(lambda h, m, w, l: padrao(h, m, w, l)); s.nada = PROC(lambda h, m, w, l: 0); s.vistas = []; s.nomes = []
        s.classe("BasculantePai"); s.pai = criar_janela(0, "BasculantePai", "", 0x80000000, 0, 0, 2000, 2000, None, None, None, None)
        s.gancho = GANCHO(s.criou); s.h = por_gancho(5, s.gancho, None, api(W.GetCurrentThreadId, D)())
    def classe(s, nome):
        x = C.create_string_buffer(80); struct.pack_into("<I", x, 0, 80)
        if classe_info(None, nome, x): return
        n = C.create_unicode_buffer(nome); s.nomes.append(n)
        # Global (0x4000), para valer com qualquer módulo; a sobra permite que diálogos usem a classe.
        struct.pack_into("<IIQiiQQQQQQQ", x, 0, 80, 0x4000, C.cast(s.vazia, P).value, 0, 64, 0, 0, 0, 0, 0, C.addressof(n), 0); registrar(x)
    def criou(s, codigo, janela, info):
        if codigo == 3:
            cs = C.cast(info, C.POINTER(P))[0]; b = C.string_at(cs, 80)
            dados, _, num, pai, cy, cx, y, x, estilo, titulo, _, ext = struct.unpack("<QQQQiiiiI4xQQI4x", b)
            n = C.create_unicode_buffer(300); nome_classe(janela, n, 300)
            if titulo: t = f"#{H.from_address(titulo + 2).value}" if H.from_address(titulo).value == 0xFFFF else esc(cru(C.wstring_at(titulo)))
            else: t = ""
            s.vistas.append((janela, pai, estilo, ext, (x, y, cx, cy), num & 0xFFFFFFFF, n.value, t, dados))
        return seguir(None, codigo, janela, info)
    def montar(s, h, b):
        s.vistas.clear(); m = C.create_string_buffer(b + b"\0" * 64); s.modelo = m
        return criar_dialogo(h, m, s.pai, s.nada, None)

CAIXA = collections.namedtuple("CAIXA", "estendido ajuda estilo ext x y l a menu classe titulo pontos peso ita conj fonte n")
CONTROLE = collections.namedtuple("CONTROLE", "ajuda estilo ext x y l a num classe titulo dados")
def nome_de(i): return SISTEMA.get(int(i[1:]), i) if i.startswith("#") else desc(i)
def dialogo(d, h, b, x, cs):
    """Pares (campo, Windows, nosso) do diálogo que o Windows criou a partir dos mesmos bytes."""
    for c in [x.classe] + [c.classe for c in cs]:
        if c and not c.startswith("#"): d.classe(desc(c))
    j = d.montar(h, b)
    if not j: return None
    eu = d.vistas[0]; vistas = [v for v in d.vistas if v[1] == j]
    def mapa(c): q = (I * 4)(int(c.x), int(c.y), int(c.l), int(c.a)); mapear(j, q); return tuple(q)
    a = (I * 4)(); area_cliente(j, a); lf = C.create_string_buffer(92)
    r = [("quantidade", len(vistas), len(cs)), ("título", eu[7], x.titulo), ("ajuda", ajuda_janela(j), int(x.ajuda)), 
         # O Windows só mostra a janela no fim, liga o aspecto 3D (4) e soma estilos estendidos próprios de diálogo.
         # Diálogo feito para viver dentro de outro (0x400) perde a barra de título.
         ("estilo", eu[2], int(x.estilo) & ~(0x10000000 | 0x80000 & ~eu[2] | (0xC00000 if int(x.estilo) & 0x400 else 0)) | 4), ("estendido", eu[3] & int(x.ext), int(x.ext))]
    m = mapa(x)
    barras = (17 if int(x.estilo) & 0x200000 else 0, 17 if int(x.estilo) & 0x100000 else 0)  # rolagem: tira da área útil
    # Janela comum, sem 0x80000000 nem 0x40000000, ganha moldura; a minimizada (0x20000000) não tem área.
    if m[2] >= 120 and 0 < m[3] < 700 and int(x.estilo) & 0xC0000000 and not int(x.estilo) & 0x20000000: r.append(("área", (a[2] + barras[0], a[3] + barras[1]), m[2:]))  # fora disso vale o tamanho mínimo ou máximo de janela
    if x.classe: r.append(("classe", eu[6].lower(), nome_de(x.classe).lower()))
    if x.pontos != "-" and x.pontos != "32767" and mandar(j, 0x31, None, None):
        objeto(mandar(j, 0x31, None, None), 92, lf); alt, _, _, _, peso, it, _, _, conj = struct.unpack_from("<iiiiiBBBB", lf)
        w = esc(cru(C.wstring_at(C.addressof(lf) + 28))); nossa = x.fonte
        # Com o estilo 0x48, o Windows troca este nome pelo da fonte mais nova.
        if x.estendido == "1" and int(x.estilo) & 0x48 == 0x48 and nossa.lower() == "ms\\u0020shell\\u0020dlg": nossa = "MS\\u0020Shell\\u0020Dlg\\u00202"
        if w == "System": r.append(("fonte que falta no PC", True, True))
        else: r.append(("fonte", (alt, w.lower(), peso, it), (-((int(x.pontos) * 96 + 36) // 72), nossa.lower(), 400, int(x.ita))))
    for v, c in zip(vistas, cs):
        # Controle em diálogo 3D não avisa o pai (4), ganha bordas (0x100, 0x200) e troca a simples (0x800000) pela funda.
        # Em diálogo espelhado (0x400000), os controles herdam o espelho.
        ext = int(c.ext) | 4 | v[3] & 0x300 | int(x.ext) & 0x400000; estilo = int(c.estilo) & ~(0x800000 if v[3] & 0x200 and not v[2] & 0x800000 else 0) & (0x7FFFFFFF if int(c.estilo) & 0x40000000 else -1)
        for k, w, n in zip(("estilo", "estendido", "posição", "número", "classe", "título", "ajuda"), (v[2], v[3], v[4], v[5], v[6].lower(), v[7], ajuda_janela(v[0])),
                           (estilo, ext, mapa(c), int(c.num), nome_de(c.classe).lower(), c.titulo, int(c.ajuda))): r.append(("controle, " + k, w, n))
        nosso = bytes.fromhex(c.dados); t = len(nosso)
        r.append(("controle, dados", C.string_at(v[8] + 2, t).hex() if v[8] and nosso else "", nosso.hex()))
    sumir(j); return r

def ler(arqs):
    saida = {}; atual = None
    for l in subprocess.run([LER, "--telas", *arqs], capture_output=True).stdout.decode().splitlines():
        p = l.split("\t"); k = 4 if p[0] in ("recurso", "opcao", "imagem", "invalido") else 3
        if p[0] == "arquivo": atual = saida[p[1]] = collections.defaultdict(list)
        else: atual[tuple(p[:k])].append(p[k:])
    return saida

def conferir(f, x, h, hdc, d, n, difs):
    def ver(o_que, w, nos, onde):
        n[o_que] += 1
        if w != nos: difs[o_que].append((os.path.basename(f), onde, "windows", str(w)[:300], "nosso", str(nos)[:300]))
    for t, nome, idi, tam, soma, b in windows(h):
        if t not in ("#1", "#3", "#4", "#5", "#9", "#12", "#14") or [tam, soma] not in x["recurso", t, nome, idi]: continue
        q = (nome, idi); onde = (t, *q); ruim = x.get(("invalido", t, *q)); n["recurso " + t] += 1
        folga = C.create_string_buffer(b + b"\0" * 64)
        if t in ("#1", "#3"):
            w = imagem(hdc, b, t == "#1")
            if ruim: ver("recusa de imagem", w is None, True, (onde, ruim)); continue
            i = x["imagem", t, *q][0]
            if not w: ver("recusa de imagem", True, False, (onde, i)); continue
            ver("medidas", w[:2], (int(i[0]), int(i[1])), onde)
            if t == "#1":
                # O Windows recalcula o foco conforme a escala, e o negativo, que não faz sentido, pode vir somado de 1.
                a, z = [z - (z >> 31 << 32) for z in w[2:4]], [int(z) for z in i[3:5]]; ver("foco", True, all(p == q or q < 0 and p == q + 1 for p, q in zip(a, z)), (onde, a, z))
            # Abaixo de 32 bits, o byte alto não tem sentido.
            c = w[4] if i[2] == "32" else bytes(0 if k & 3 == 3 else z for k, z in enumerate(w[4]))
            ver(f"cores de {i[2]} bits", f"{zlib.crc32(c):08x}", i[5], onde); ver(f"máscara de {i[2]} bits", f"{zlib.crc32(w[5]):08x}", i[6], onde)
        elif t in ("#12", "#14"):
            ops = [tuple(map(int, o)) for o in x["opcao", t, *q]]
            for l, a, *_ in ops:
                if a > 256 and t == "#14": continue
                # Qual é a melhor é escolha da API, que pesa também as cores; aqui basta ser uma das nossas.
                num = procurar(folga, t == "#14", l, a, 0); ver("procura por tamanho", num in [o[6] for o in ops], True, (onde, l, a, num, ops))
        elif t == "#4":
            m = abrir_menu(folga)
            if ruim or not m: ver("recusa de menu", not m, bool(ruim), (onde, ruim)); continue
            w = menu(m); sumir_menu(m)
            nos = [(c, a, e, "*" if j != "-" else i, "" if int(a) & 256 else y, j) for c, a, e, i, y, j in x["item", *q]]; n["itens de menu"] += len(w); ver("menu", w, nos, onde)
        elif t == "#9":
            chave = int(nome[1:]) if nome[0] == "#" else C.create_unicode_buffer(desc(nome)); a = abrir_teclas(h, ptr(chave))
            if not a: ver("recusa de teclas", True, bool(ruim), onde); continue
            c = copiar_teclas(a, None, 0); m = C.create_string_buffer(c * 6); copiar_teclas(a, m, c); sumir_teclas(a)
            ver("teclas", [(z[0], z[1], z[2]) for z in struct.iter_unpack("<BxHH", m.raw[: c * 6])], [tuple(map(int, z)) for z in x["tecla", *q]], onde); n["teclas ao todo"] += c
        elif t == "#5":
            if ruim: ver("recusa de diálogo", d.montar(h, b) is None, True, (onde, ruim)); continue
            r = dialogo(d, h, b, CAIXA(*x["dialogo", *q][0]), [CONTROLE(*c) for c in x["controle", *q]])
            if r is None: ver("recusa de diálogo", True, False, onde); continue
            n["controles"] += len(x["controle", *q])
            for o_que, w, nos in r: ver("diálogo: " + o_que, w, nos, onde)

def montados(segundos, semente):
    """Grava recursos sorteados numa cópia da nossa ferramenta e compara cada um."""
    r = random.Random(semente); texto = lambda: "".join(r.choice("aZ&\t é\u3042;#") for _ in range(r.choice((0, 1, 1, 3, 9)))); al = lambda b: b + b"\0" * (-len(b) % 4)
    def menu_comum(nivel=0):
        s = b""; q = r.randint(1, 4)
        for i in range(q):
            abre = nivel < 3 and r.random() < 0.3; o = r.getrandbits(16) & r.getrandbits(16) & 0xFF6F | 0x10 * abre | 0x80 * (i == q - 1)
            s += struct.pack("<H", o) + (b"" if abre else struct.pack("<H", r.choice((0, 5, 65535)))) + cru(texto() + "\0") + (menu_comum(nivel + 1) if abre else b"")
        return s
    def menu_estendido(s, nivel=0):
        q = r.randint(1, 4)
        for i in range(q):
            abre = nivel < 3 and r.random() < 0.3; tipo = r.choice((0, 0, 0, 4, 32, 64, 256, 512, 2048, 8192, 16384, 0x10000, 0x20000, 1 << r.randrange(32) if r.random() < 0.05 else 0)); est = r.choice((0, 0, 1, 2, 3, 8, 128, 4096, 1 << r.randrange(32) if r.random() < 0.05 else 0))
            s = al(s) + struct.pack("<IIIH", tipo, est, r.choice((0, 7, 1 << 20)), abre | 0x80 * (i == q - 1) | (1 << r.randrange(16) & 0xFF7E if r.random() < 0.02 else 0)) + cru(texto() + "\0")
            if abre: s = menu_estendido(al(s) + struct.pack("<I", r.randrange(9)), nivel + 1)
        return s
    def nome_ou_numero(numeros, textos): return struct.pack("<HH", 0xFFFF, r.choice(numeros)) if r.random() < 0.6 else cru(r.choice(textos) + "\0")
    def caixa():
        ex = r.random() < 0.5; q = r.randint(0, 6); est = 0x80000000 | r.choice((0, 0x40, 0x48, 0x40)) | r.choice((0, 0xC00000, 0xCC0000)); lados = lambda: struct.pack("<hhhh", r.randint(-9, 200), r.randint(-9, 200), r.randint(0, 300), r.randint(0, 200))
        s = (struct.pack("<HHIIIH", 1, 0xFFFF, r.randrange(99), 0, est, q) if ex else struct.pack("<IIH", est, 0, q)) + lados() + b"\0\0" + (cru(r.choice(("", "ClasseMinha")) + "\0")) + cru(texto() + "\0")
        if est & 0x40: s += struct.pack("<H", r.randint(6, 30)) + (struct.pack("<HBB", r.choice((0, 400, 700, 350)), r.randint(0, 1), r.choice((0, 1, 2, 128))) if ex else b"") + cru(r.choice(("Segoe UI", "MS Shell Dlg", "Arial")) + "\0")
        for _ in range(q):
            e = 0x40000000 | r.choice((0, 0x10000000, 0x800000, 0x10000)); d = bytes(r.randrange(256) for _ in range(r.choice((0, 0, 1, 2, 5, 8)))); s = al(s)
            s += (struct.pack("<III", r.randrange(99), 0, e) if ex else struct.pack("<II", e, 0)) + lados() + (struct.pack("<I", r.choice((1, 0xFFFFFFFF, 1 << 20))) if ex else struct.pack("<H", r.choice((1, 65535)))) + nome_ou_numero((0x80, 0x81, 0x82), ("Button", "ClasseMinha", "Outra Classe")) + cru(texto() + "\0") + struct.pack("<H", len(d)) + d
        return s
    def desenho():
        b = r.choice((1, 4, 8, 16, 24, 32)); l, a = r.randint(1, 40), r.randint(1, 40); u = r.choice((0, 0, r.randint(1, 1 << b), 1, (1 << b) + 1)) if b <= 8 else 0; n = 4 * (u or 1 << b) if b <= 8 else 0
        return struct.pack("<IiiHHIIiiII", 40, l, a * 2, 1, b, 0, 0, 0, 0, u, 0) + r.randbytes(n) + r.randbytes(((l * b + 31) // 32 * 4 + (l + 31) // 32 * 4) * a)
    def foto():  # cinza de 16 bits fica de fora: o Windows varia em até 1 na conversão
        cor, prof = r.choice([(0, p) for p in (1, 2, 4, 8)] + [(3, p) for p in (1, 2, 4, 8)] + [(c, p) for c in (2, 4, 6) for p in (8, 16)]); l, a = r.randint(1, 40), r.randint(1, 40); por = {0: 1, 2: 3, 3: 1, 4: 2, 6: 4}[cor] * prof; entre = r.randint(0, 1); s = b""
        for x, y, dx, dy in ((0, 0, 8, 8), (4, 0, 8, 8), (0, 4, 4, 8), (2, 0, 4, 4), (0, 2, 2, 4), (1, 0, 2, 2), (0, 1, 1, 2)) if entre else ((0, 0, 1, 1),):
            c = -(-(l - x) // dx)
            if c > 0 and a > y: s += b"".join(bytes([r.randrange(5)]) + bytes(r.choice((0, 0, 1, 7, 255, r.randrange(256))) for _ in range((c * por + 7) // 8)) for _ in range(-(-(a - y) // dy)))
        def bloco(t, d): return struct.pack(">I", len(d)) + t + d + struct.pack(">I", zlib.crc32(t + d))
        z = zlib.compressobj(r.choice((0, 1, 6, 9)), 8, 15, 8, r.choice((0, 2, 3, 4))); z = z.compress(s) + z.flush(); k = r.randint(0, len(z)); t = b""
        if cor in (0, 2, 3) and r.random() < 0.4: t = bloco(b"tRNS", r.randbytes(r.randint(1, 1 << prof)) if cor == 3 else struct.pack(">H", r.choice((0, 1, (1 << prof) - 1))) * (1 if cor == 0 else 3))
        return b"\x89PNG\r\n\x1a\n" + bloco(b"IHDR", struct.pack(">IIBBBBB", l, a, prof, cor, 0, 0, entre)) + (bloco(b"PLTE", r.randbytes(3 << prof)) if cor == 3 else b"") + t + bloco(b"IDAT", z[:k]) + bloco(b"IDAT", z[k:]) + bloco(b"IEND", b"")
    abre = api(W.BeginUpdateResourceW, P, T, I); poe = api(W.UpdateResourceW, I, P, P, P, H, P, D); fecha = api(W.EndUpdateResourceW, I, P, I)
    n = collections.Counter(); difs = collections.defaultdict(list); d = Dialogos(); hdc = api(U.GetDC, P, P)(None); fim = time.time() + segundos
    with tempfile.TemporaryDirectory() as pasta:
        while time.time() < fim:
            f = os.path.join(pasta, f"m{n['arquivos']}.exe"); shutil.copyfile(LER, f); h = abre(f, 1)
            for i in range(1, 301):
                t, b = r.choice(((4, lambda: b"\0" * 4 + menu_comum()), (4, lambda: menu_estendido(struct.pack("<HHI", 1, 4, r.randrange(9)))), (5, caixa), (3, desenho), (1, lambda: r.randbytes(4) + desenho()), (3, foto),
                                 (9, lambda: b"".join(struct.pack("<HHHH", r.randrange(32) | 128 * (k == 0), r.randrange(256), r.randrange(65536), 0) for k in range(r.randint(0, 5), -1, -1)))))
                b = b(); poe(h, t, i, 0, b, len(b))
            fecha(h, 0); x = ler([f])[f]; h = abrir(f, None, 0x22); n["arquivos"] += 1; conferir(f, x, h, hdc, d, n, difs); fechar(h); os.remove(f)
    mostrar(n, difs)

def mostrar(n, difs):
    print(f"{n['arquivos']} arquivos, {sum(map(len, difs.values()))} divergências")
    for k, v in sorted(n.items()): print(f"  {k}: {v}" + (f", {len(difs[k])} divergentes" if k in difs else ""))
    for k, v in difs.items():
        for z in v[:3]: print("##", k, *z)
    sys.exit(bool(difs))

def main():
    sys.stdout.reconfigure(encoding="utf-8")
    if sys.argv[1:2] == ["--montados"]: montados(float(sys.argv[2]) if len(sys.argv) > 2 else 40, int(sys.argv[3]) if len(sys.argv) > 3 else 1)
    prazo = time.time() + (float(sys.argv[1]) if len(sys.argv) > 1 else 40); w = os.environ["WINDIR"]
    arqs = [f for p in (sys.argv[2:] or [w + p for p in (r"\System32\*.dll", r"\System32\*.exe", r"\System32\pt-BR\*.mui", r"\SystemResources\*.mun", r"\SysWOW64\*.exe")]) for f in glob.glob(p)]
    arqs = [f for i in range(53) for f in arqs[i::53]]; n = collections.Counter(); difs = collections.defaultdict(list); d = Dialogos(); hdc = api(U.GetDC, P, P)(None); vistos = set()
    for i in range(0, len(arqs), 20):
        if time.time() > prazo: break
        for f, x in ler(arqs[i:i + 20]).items():
            if time.time() > prazo: break
            h = abrir(f, None, 0x22)
            if h: n["arquivos"] += 1; conferir(f, x, h, hdc, d, n, difs); fechar(h)
    print(f"{len(arqs)} disponíveis"); mostrar(n, difs)
if __name__ == "__main__": main()
