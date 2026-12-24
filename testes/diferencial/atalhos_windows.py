"""Compara `lerlnk --campos` com o que o Windows informa dos mesmos atalhos.

Uso: python atalhos_windows.py                          atalhos do menu Iniciar, da mesa e do perfil
     python atalhos_windows.py --criados                atalhos criados pela API, locais e de rede
     python atalhos_windows.py --montados [segundos] [semente]   listas de IDs e blocos de local sorteados
Tudo que é criado fica numa pasta temporária. A rede é a própria máquina (`\\\\localhost\\C$`), que já existe
em toda instalação: nada é compartilhado nem configurado. O relatório só traz contagens; as diferenças, com
nomes de arquivos do PC, vão para a tela só com `--detalhes`.
"""
import collections, ctypes as C, os, random, struct, subprocess, sys, tempfile, time

LER = os.path.join(os.path.dirname(__file__), "..", "..", "target", "release", "lerlnk.exe")
OLE, SHELL, NUCLEO = C.WinDLL("ole32"), C.WinDLL("shell32"), C.WinDLL("kernel32")
P, D, T, I = C.c_void_p, C.c_uint32, C.c_wchar_p, C.c_int
SHELL.ILGetSize.argtypes = [P]; SHELL.SHGetPathFromIDListW.argtypes = [P, P]; OLE.CoTaskMemFree.argtypes = [P]
SHELL.SHParseDisplayName.argtypes = [T, P, P, D, P]; SHELL.SHGetKnownFolderPath.argtypes = [P, D, P, P]
SEM_TRADUZIR = 4  # SLGP_RAWPATH
RESOLVER = 0x1 | 0x8 | 0x10 | 0x20  # sem janela, sem gravar, sem procurar

def guid(t): b = C.create_string_buffer(16); OLE.CLSIDFromString(T(t), b); return b
ATALHO, INTERFACE, ARQUIVO = map(guid, ("{00021401-0000-0000-C000-000000000046}", "{000214F9-0000-0000-C000-000000000046}", "{0000010B-0000-0000-C000-000000000046}"))
MESA, MESA_COMUM = (guid(g).raw[:16] for g in ("{B4BFCC3A-DB2C-424C-B029-7FE99A87C641}", "{C4AA340D-F20F-4863-AFEF-F87EF2E6BA25}"))

def chamar(objeto, n, tipos, *valores):
    tabela = C.cast(C.cast(objeto, C.POINTER(P))[0], C.POINTER(P))
    return C.WINFUNCTYPE(C.c_long, P, *tipos)(tabela[n])(objeto, *valores)

class Atalho:
    def __init__(s, arquivo=None):
        s.o, s.a = P(), P(); assert OLE.CoCreateInstance(ATALHO, None, 1, INTERFACE, C.byref(s.o)) == 0
        assert chamar(s.o, 0, (P, P), ARQUIVO, C.byref(s.a)) == 0
        s.abriu = arquivo is None or chamar(s.a, 5, (T, D), arquivo, 0) == 0
    def fechar(s): chamar(s.a, 2, ()); chamar(s.o, 2, ())
    def salvar(s, arquivo): assert chamar(s.a, 6, (T, I), arquivo, 1) == 0
    def caminho(s, opcoes): b = C.create_unicode_buffer(33000); chamar(s.o, 3, (P, I, P, D), b, 33000, None, opcoes); return b.value
    def texto(s, n): b = C.create_unicode_buffer(33000); chamar(s.o, n, (P, I), b, 33000); return b.value
    def icone(s): b, i = C.create_unicode_buffer(33000), I(); chamar(s.o, 16, (P, I, P), b, 33000, C.byref(i)); return b.value, i.value
    def numero(s, n, tipo): v = tipo(); chamar(s.o, n, (P,), C.byref(v)); return v.value

def pela_lista(b): g = C.create_string_buffer(b + b"\0" * 0x10010); s = C.create_unicode_buffer(33000); return s.value if SHELL.SHGetPathFromIDListW(g, s) else None
def itens(caminho):
    p = P(); assert SHELL.SHParseDisplayName(caminho, None, C.byref(p), 0, None) == 0; b = C.string_at(p, SHELL.ILGetSize(p)); OLE.CoTaskMemFree(p); r = []
    while (t := struct.unpack_from("<H", b)[0]): r.append(b[:t]); b = b[t:]
    return r
RAIZES = {"completo": ""}
def pasta(raiz):
    """Onde fica nesta máquina a pasta de onde a lista parte: pergunta ao Windows pelo identificador, sozinho."""
    if raiz not in RAIZES:
        g = {"mesa": MESA, "mesa comum": MESA_COMUM}.get(raiz) or bytes.fromhex(raiz); s = T()
        RAIZES[raiz] = pela_lista(struct.pack("<HBB", 0x14, 0x1F, 0) + g + b"\0\0")
        if RAIZES[raiz] is None and SHELL.SHGetKnownFolderPath(C.create_string_buffer(g), 0, None, C.byref(s)) == 0: RAIZES[raiz] = s.value
    return RAIZES[raiz]
def juntar(a, b): return a + b if not a or not b or a.endswith("\\") else a + "\\" + b

CAMPOS = "raiz ids ambiente local rede unidade argumentos pasta nome icone indice janela tecla"
Nosso = collections.namedtuple("Nosso", CAMPOS)
def ler(arquivos):
    r = []
    for i in range(0, len(arquivos), 100):
        for l in subprocess.run([LER, "--campos", *arquivos[i:i + 100]], capture_output=True).stdout.decode().splitlines():
            r.append(None if l == "erro" else Nosso(*(None if c == "-" else c[1:].encode("latin-1").decode("unicode_escape").encode("utf-16", "surrogatepass").decode("utf-16", "replace") if c[0] == "=" else c for c in l.split("\t"))))
    assert len(r) == len(arquivos); return r
def nossa_lista(x):
    if x.raiz is None: return None
    base = pasta(x.raiz); return juntar(base, x.ids) if base is not None and (x.ids or x.raiz != "completo") else None

class Conta:
    def __init__(s): s.n, s.d = collections.Counter(), collections.defaultdict(list)
    def ver(s, o_que, windows, nosso, onde=""):
        s.n[o_que] += 1
        if windows != nosso: s.d[o_que].append((onde, windows, nosso))
    def fim(s):
        print(f"{s.n['atalhos']} atalhos, {sum(map(len, s.d.values()))} divergências")
        for k, v in sorted(s.n.items()): print(f"  {k}: {v}" + (f", {len(s.d[k])} divergentes" if k in s.d else ""))
        if "--detalhes" in sys.argv:
            for k, v in s.d.items():
                for z in v[:int(os.environ.get("MOSTRAR", 6))]: print("##", k, *z)
        sys.exit(bool(s.d))

def desmontar(b):
    r = []
    while len(b) > 3 and 2 < (t := struct.unpack_from("<H", b)[0]) <= len(b): r.append(b[:t].hex() if b[2] & 0x70 == 0x30 or b[2] & 0xF0 == 0xC0 or b[2] == 0x74 else b[:6].hex() + "..."); b = b[t:]
    return " ".join(r)

def conferir(c, f, x):
    c.n["atalhos"] += 1; dados = open(f, "rb").read(); a = Atalho(f); c.ver("abre", a.abriu, x is not None, f)
    if not a.abriu or x is None: a.fechar(); return
    opcoes = struct.unpack_from("<I", dados, 20)[0]; lista = None
    if opcoes & 1:
        lista = pela_lista(dados[78:78 + struct.unpack_from("<H", dados, 76)[0]])
        c.ver("lista de IDs", lista, nossa_lista(x), f); c.n["lista com caminho" if lista else "lista sem caminho"] += 1
    if x.ambiente is not None: c.ver("destino com variáveis", a.caminho(SEM_TRADUZIR), x.ambiente, f)
    # Só muda a caixa das letras, e só quando o Windows refaz a parte que é pasta conhecida (bloco 0xA000000B).
    else: c.ver("destino", a.caminho(SEM_TRADUZIR).lower(), (lista and nossa_lista(x) or "").lower(), f)
    if x.local is not None and lista: c.ver("destino local", lista.lower(), x.local.lower(), f)
    if x.rede is not None: c.ver("destino de rede", a.caminho(SEM_TRADUZIR).lower(), x.rede.lower(), f)
    # O texto da API é o do arquivo, que só não volta quando falta.
    c.ver("argumentos", a.texto(10), x.argumentos or "", f); c.ver("pasta de trabalho", a.texto(8), x.pasta or "", f)
    c.ver("ícone", a.icone()[1], int(x.indice), f); c.ver("janela", a.numero(14, I), {"Normal": 1, "Maximizada": 3, "Minimizada": 7}[x.janela], f)
    c.ver("tecla", a.numero(12, C.c_uint16), int(x.tecla), f); a.fechar()

def reais(c):
    a = os.environ; meu = a["APPDATA"] + "\\Microsoft\\"
    lugares = [a["ProgramData"] + r"\Microsoft\Windows\Start Menu", a["PUBLIC"], a["USERPROFILE"] + r"\Links", meu + "Windows", meu + "Internet Explorer", a["LOCALAPPDATA"] + r"\Microsoft\Windows\WinX"]
    arquivos = []
    for l in [a["USERPROFILE"] + r"\Desktop", *lugares]:
        for r, pastas, nomes in os.walk(l):
            if l.endswith("Desktop"): pastas.clear()  # a mesa costuma ter pastas de trabalho enormes
            arquivos += [os.path.join(r, f) for f in nomes if f.lower().endswith(".lnk") and os.path.getsize(os.path.join(r, f))]
    for f, x in zip(arquivos, ler(arquivos)): conferir(c, f, x)

def criados(c, tmp):
    alvo = os.path.join(tmp, "alvo ção"); os.mkdir(alvo); nomes = ["a.txt", "nome comprido.texto", "日本語.txt", "sem extensão", "pasta.d"]
    for n in nomes[:-1]: open(os.path.join(alvo, n), "w").close()
    os.mkdir(os.path.join(alvo, nomes[-1])); bases = [alvo, r"\\localhost\C$" + alvo[2:], r"\\127.0.0.1\C$" + alvo[2:]]
    destinos = [os.path.join(b, n) for b in bases for n in nomes] + bases + ["C:\\", r"\\localhost\C$", r"%windir%\notepad.exe", r"\\nao.existe.invalid\pasta\arquivo.txt", r"C:\nao existe\arquivo.txt", r"Q:\nao\existe.txt"]
    teclas = [0, 0x064B, 0x0570, 0x0790, 0x0131, 0x0387]; arquivos = []
    for i, d in enumerate(destinos):
        a = Atalho(); assert chamar(a.o, 20, (T,), d) == 0
        chamar(a.o, 11, (T,), "" if i % 3 == 0 else f'/x "ção 日 {i}"'); chamar(a.o, 9, (T,), "" if i % 4 == 0 else alvo); chamar(a.o, 7, (T,), f"descrição {i}")
        chamar(a.o, 17, (T, I), r"C:\Windows\notepad.exe", i - 3); chamar(a.o, 15, (I,), (1, 3, 7)[i % 3]); chamar(a.o, 13, (C.c_uint16,), teclas[i % 6])
        f = os.path.join(tmp, f"{i}.lnk"); a.salvar(f); a.fechar(); arquivos.append(f)
    for f, x, d in zip(arquivos, ler(arquivos), destinos):
        conferir(c, f, x); a = Atalho(f); c.ver("nome", a.texto(6), x.nome or "", f); c.ver("arquivo do ícone", a.icone()[0], x.icone, f); a.fechar()

def curto(tipo, nome, atributos=0x10): b = bytes([tipo, 0]) + struct.pack("<IIH", 0, 0, atributos) + nome; return struct.pack("<H", len(b) + 2) + b
def montados(c, tmp, segundos, semente):
    r = random.Random(semente); fim = time.time() + segundos
    alvo = os.path.join(tmp, "alvo"); os.makedirs(os.path.join(alvo, "çã")); nomes = ["a.txt", "ção.txt", "日本.txt", "çã\\b.txt"]
    for n in nomes: open(os.path.join(alvo, n), "w").close()
    computador, unidade, *_ = itens(r"C:\Windows"); rede, servidor, partilha, *_ = itens(r"\\localhost\C$\Windows")
    perfil, emprestado, *_ = itens(os.environ["APPDATA"]); serie = D(); NUCLEO.GetVolumeInformationW("C:\\", None, 0, C.byref(serie), None, None, None, 0)
    letra = lambda: "".join(r.choice("abZ ~1.çã日é") for _ in range(r.choice((1, 3, 8)))).rstrip(" .") or "a"  # nome vazio, ou terminado assim, não existe no Windows
    def longo(curto_, nome):
        b = curto_[2:]; b += b"\0" * (len(b) % 2); versao = r.choice((3, 7, 8, 9, 9, 2)); onde = r.choice((0x14, 0x1E, 0x26, 0x2E)); bloco = b"\0" * (onde - 8) + (nome + "\0").encode("utf-16-le")
        cab = struct.pack("<HHI", len(bloco) + 10, versao, r.choice((0xBEEF0004,) * 9 + (0xBEEF0005,)))
        bloco = cab + bloco[:8] + struct.pack("<H", onde) + bloco[10:] + b"\0\0"; antes = r.choice((b"", b"", struct.pack("<HHI", 8, 0, 0xBEEF0025)))
        return struct.pack("<H", len(b) + len(antes) + len(bloco) + 2) + b + antes + bloco[:-2] + struct.pack("<H", len(b) + 2)
    def de_arquivo():
        t = r.choice((0x30, 0x31, 0x31, 0x31, 0x32, 0x35, 0x36, 0x39, 0xB1)); n = letra()
        i = curto(t, (n + "\0").encode("utf-16-le") if t & 4 else n.encode("cp1252", "replace") + b"\0"); return longo(i, letra()) if r.random() < 0.7 else i
    def de_partilha():
        op = r.choice((0, 0x40, 0x80, 0xC0)) | r.choice((0, 0x10)) | r.randrange(16); t = ["\\\\serv\\" + letra(), "desc", "ção"][: 1 + bool(op & 0x80) + bool(op & 0x40)]
        b = bytes([r.randrange(0xC0, 0xD0), 0, op]) + b"".join(x.encode("cp1252", "replace") + b"\0" for x in t) + (b"".join((x + "\0").encode("utf-16-le") for x in t) if op & 0x10 else b"") + b"\2\0"
        return struct.pack("<H", len(b) + 2) + b
    def sorteada():
        k = r.randrange(6); u = unidade[:3] + r.choice((b"C:\\", b"d:\\", b"Q:", b"C:\\x")) + b"\0" + unidade[7:]
        s = [[computador, u], [rede, servidor, de_partilha()], [perfil, emprestado], [], [computador], [rede, r.choice((servidor, partilha)), partilha]][k][:]
        s += [de_arquivo() for _ in range(r.randrange(4))]
        if r.random() < 0.1 and s: s.pop(r.randrange(len(s)))
        # O servidor guarda um bloco de propriedades que o leitor não confere: fica fora do estrago.
        if r.random() < 0.15 and s and (i := r.randrange(len(s))) >= 0 and s[i] != servidor: b = bytearray(s[i]); b[r.randrange(2, len(b))] = r.choice((0, 0xFF, r.randrange(256))); s[i] = bytes(b)
        return b"".join(s) + b"\0\0"
    def cabeca(op): return struct.pack("<I", 0x4C) + ATALHO.raw[:16] + struct.pack("<II", op, 0x20) + b"\0" * 32 + struct.pack("<I", 1) + b"\0" * 12
    def textos(cab, partes):
        """Posições (ou zero) e corpo de textos postos depois de `cab` bytes. Os em UTF-16 ficam alinhados."""
        corpo, onde = b"", []
        for p in partes:
            if isinstance(p, str): corpo += b"\0" * ((cab + len(corpo)) % 2); p = (p + "\0").encode("utf-16-le")
            onde.append(0 if p is None else cab + len(corpo)); corpo += p or b""
        return onde, corpo
    def de_local():
        """Bloco de local cujo destino existe, escrito de vários jeitos."""
        d = os.path.join(alvo, r.choice(nomes)); em_rede = r.random() < 0.6; corte = r.choice([i for i, l in enumerate(d) if l == "\\" and i > 2]); larga = r.random() < 0.5 or "日" in d
        base, resto = (r"\\localhost\C$", d[3:]) if em_rede else (d[:corte], d[corte + 1:]); barra = r.randrange(3)
        base += "\\" * (barra == 1); resto = "\\" * (barra == 2) + resto; an = lambda t: t.encode("cp1252", "replace") + b"\0"; so_sufixo = r.random() < 0.3
        if em_rede:
            z = r.choice((None, "Z:")); n16 = larga and not so_sufixo; h = 0x1C if n16 else 0x14
            (n, u, *x), t = textos(h, [an(base), an(z) if z else None] + ([base, z] if n16 else [])); tipo = r.choice((0, 2))
            blr = struct.pack("<5I", h + len(t), bool(z) | tipo, n, u, 0x20000 * bool(tipo)) + struct.pack(f"<{len(x)}I", *x) + t; partes = [None, None, blr, an(resto)]
        else: partes = [struct.pack("<IIII", 0x11, 3, serie.value, 0x10) + b"\0", an(base), None, an(resto)]
        h = 0x24 if larga else 0x1C; (v, b, n, s, *x), t = textos(h, partes + ([None if em_rede else base, resto] if larga else []))
        return d, struct.pack("<7I", h + len(t), h, 2 if em_rede else 1, v, b, n, s) + struct.pack(f"<{len(x)}I", *x) + t
    ausente = b"".join([computador, unidade, curto(0x31, b"nao\0\0"), curto(0x32, b"ha.txt\0\0")]) + b"\0\0"
    while time.time() < fim:
        listas = [sorteada() for _ in range(400)]; locais = [de_local() for _ in range(40)]; arquivos = []
        for i, d in enumerate([cabeca(0x81) + struct.pack("<H", len(l)) + l + b"\0" * 4 for l in listas] + [cabeca(0x83) + struct.pack("<H", len(ausente)) + ausente + b + b"\0" * 4 for _, b in locais]):
            arquivos.append(os.path.join(tmp, f"m{i}.lnk")); open(arquivos[-1], "wb").write(d)
        x = ler(arquivos); c.n["atalhos"] += len(x)
        for l, y in zip(listas, x):
            try: w = pela_lista(l)
            except OSError: c.n["lista estragada que derruba a API"] += 1; continue
            # Sem servidor no texto da partilha, o Windows usa o do item anterior, que não é lido.
            if w and w.startswith("\\\\localhost") and not (y and nossa_lista(y)): c.n["partilha sem servidor no texto: não lida"] += 1; continue
            c.n["lista com caminho" if w else "lista sem caminho"] += 1; c.ver("lista de IDs", w, y and nossa_lista(y), desmontar(l))
        for (d, b), f, y in zip(locais, arquivos[400:], x[400:]):
            # A lista aponta para o que não existe: o Windows acha o destino pelo bloco de local.
            a = Atalho(f); chamar(a.o, 19, (P, D), None, RESOLVER); tipo = "rede" if y.rede is not None else "local"
            nosso = y.rede.lower().replace(r"\\localhost\c$", "c:") if y.rede is not None else y.local.lower(); c.ver("destino resolvido, " + tipo, a.caminho(SEM_TRADUZIR).lower(), nosso, b.hex()); a.fechar()

def main():
    sys.stdout.reconfigure(encoding="utf-8"); OLE.CoInitialize(None); c = Conta(); v = [a for a in sys.argv[1:] if a != "--detalhes"]
    with tempfile.TemporaryDirectory() as tmp:
        tmp = os.path.realpath(tmp)
        if v[:1] == ["--criados"]: criados(c, tmp)
        elif v[:1] == ["--montados"]: montados(c, tmp, float(v[1]) if len(v) > 1 else 40, int(v[2]) if len(v) > 2 else 1)
        else: reais(c)
    c.fim()
if __name__ == "__main__": main()
