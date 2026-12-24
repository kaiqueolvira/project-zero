"""Compara a gravação de `.reg` (`lerreg --gravar`) com o `reg export` do Windows, byte a byte.

Uso: python reg_gravar.py                        chaves reais, só lidas
     python reg_gravar.py --sorteados [segundos] [semente]   chaves e valores sorteados; confere também o `reg import` do que gravamos
     python reg_gravar.py --paginas [semente]    leitura e escrita em todas as páginas de código, contra as funções do Windows
O sorteio escreve só em HKCU\\Software\\BasculanteTesteGravar, que apaga no fim.
"""
import ctypes as C, pathlib, random, struct, subprocess, sys, tempfile, time
import registro
from reg_windows import LER
A = C.WinDLL("advapi32"); K = C.WinDLL("kernel32"); SUB = r"Software\BasculanteTesteGravar"; CHAVE = "HKEY_CURRENT_USER\\" + SUB
for f in (A.RegCreateKeyExW, A.RegSetValueExW, A.RegCloseKey): f.restype = C.c_long
CHAVES = [r"HKEY_CURRENT_USER\Control Panel", r"HKEY_CURRENT_USER\Environment", r"HKEY_LOCAL_MACHINE\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Fonts", r"HKEY_LOCAL_MACHINE\SYSTEM\CurrentControlSet\Control\Nls",
    r"HKEY_LOCAL_MACHINE\SYSTEM\CurrentControlSet\Services\Tcpip", r"HKEY_LOCAL_MACHINE\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall", r"HKEY_LOCAL_MACHINE\SOFTWARE\Microsoft\Windows\CurrentVersion\Policies",
    r"HKEY_LOCAL_MACHINE\SOFTWARE\Microsoft\Windows\CurrentVersion\Explorer", r"HKEY_LOCAL_MACHINE\SOFTWARE\Classes\Directory", r"HKEY_LOCAL_MACHINE\SYSTEM\CurrentControlSet\Control\Class"]
u16 = lambda t: t.encode("utf-16-le", "surrogatepass")
def texto(t): return struct.pack("<I", len(u16(t)) // 2) + u16(t)
def pedido(linhas): return b"".join(b"\0" + texto(k) if n is None else b"\2" + texto(n) + struct.pack("<II", t, len(d)) + d for k, n, t, d in linhas)
def nosso(b): return subprocess.run([LER, "--gravar"], input=b, capture_output=True, check=True).stdout
def exportar(k, a): return a.read_bytes() if subprocess.run(["reg", "export", k, str(a), "/y"], capture_output=True).returncode == 0 else None
def apagar(): subprocess.run(["reg", "delete", CHAVE, "/f"], capture_output=True)

def reais(d):
    ruins = 0
    for k in CHAVES:
        linhas = []; registro.despejar(k, linhas); w = exportar(k, d / "w.reg"); n = nosso(pedido(linhas))
        if w is None: print("sem acesso:", k); continue
        ruins += w != n; print(f"{'igual' if w == n else 'DIFERENTE'}: {len(linhas)} itens, {len(w)} bytes: {k}")
    return ruins

def por(sub, nome, tipo, dados):
    h = C.c_void_p(); assert A.RegCreateKeyExW(C.c_void_p(0x80000001), SUB + sub, 0, None, 0, 0xF003F, None, C.byref(h), None) == 0
    if nome is not None: A.RegSetValueExW(h, nome, 0, tipo, dados, len(dados))
    A.RegCloseKey(h)

def sorteados(d, segundos, semente):
    r = random.Random(semente); fim = time.time() + segundos; n = ruins = 0
    letras = 'ab"\\=;@[]-%, é日\n\r\t\x01\x7f\x85\u2028\ud83d\U0001F600'
    def nome(vazio=True): return "".join(r.choice(letras) for _ in range(r.choice((0, 1, 2, 5, 20, 66, 67, 68, 69, 70, 71, 80, 200)))) or ("" if vazio else "x")
    def dados(t):
        if t in (1, 2, 7) and r.random() < 0.85: return u16("".join(r.choice(letras + "\0") for _ in range(r.randrange(30))) + r.choice(("", "\0", "\0\0")))
        return bytes(r.randrange(256) if r.random() < 0.8 else 0 for _ in range(r.choice((0, 1, 2, 3, 4, 4, 4, 5, 8, 22, 23, 24, 25, 48, 49, 100, 700, 5000))))
    while time.time() < fim:
        apagar(); por("", None, 0, b"")
        for _ in range(60):
            sub = "".join("\\" + (nome(False).replace("\\", "/")[:60]) for _ in range(r.randrange(3)))
            for _ in range(r.randrange(5)): t = r.choice((0, 1, 1, 1, 2, 3, 3, 4, 4, 5, 6, 7, 8, 11, 12, 0x99, 0xFFFF0001)); por(sub, nome(), t, dados(t))
        linhas = []; registro.despejar(CHAVE, linhas); w = exportar(CHAVE, d / "w.reg"); b = nosso(pedido(linhas)); n += len(linhas)
        if w != b:
            ruins += 1; x, y = w.decode("utf-16", "surrogatepass"), b.decode("utf-16", "surrogatepass"); i = next((i for i, (p, q) in enumerate(zip(x, y)) if p != q), min(len(x), len(y)))
            if ruins < 6: print("## windows", repr(x[max(0, i - 60):i + 60]), "\n   nosso  ", repr(y[max(0, i - 60):i + 60]))
        # Apagar chaves e valores: o Windows precisa entender o que gravamos.
        chaves = sorted({k for k, *_ in linhas} - {CHAVE}); valores = [(k, m) for k, m, *_ in linhas if m is not None]
        limpo = lambda t: not set("\r\n") & set(t)
        fora = [k for k in r.sample(chaves, min(3, len(chaves))) if limpo(k)]; some = [(k, m) for k, m in r.sample(valores, min(8, len(valores))) if limpo(k + m) and not any((k + "\\").upper().startswith(f.upper() + "\\") for f in fora)]
        (d / "n.reg").write_bytes(nosso(b"".join(b"\0" + texto(k) + b"\3" + texto(m) for k, m in some) + b"".join(b"\1" + texto(k) for k in fora)))
        subprocess.run(["reg", "import", str(d / "n.reg")], capture_output=True); depois = []; registro.despejar(CHAVE, depois)
        espera = [l for l in linhas if not any((l[0] + "\\").upper().startswith(f.upper() + "\\") for f in fora) and (l[0], l[1]) not in some]
        if sorted(map(repr, depois)) != sorted(map(repr, espera)): ruins += 1; print("## apagar", len(espera), len(depois))
    print(f"{n} itens sorteados, {ruins} diferenças, semente {semente}"); return ruins

def paginas(d, semente):
    """O `reg import` só usa a página do sistema. Para as outras, a referência são as funções de conversão."""
    r = random.Random(semente); ruins = n = 0; quais = []
    for p in range(1, 65000):
        if K.IsValidCodePage(p) and subprocess.run([LER, "--pagina", str(p), "nao-existe"], capture_output=True).returncode == 1: quais.append(p)
    def largo(p, b): s = C.create_unicode_buffer(len(b) + 2); return s[:K.MultiByteToWideChar(p, 0, b, len(b), s, len(b) + 1)] if b else ""
    def estreito(p, t): s = C.create_string_buffer(4 * len(t) + 4); n = K.WideCharToMultiByte(p, 0, t, len(u16(t)) // 2, s, 4 * len(t) + 4, None, None); return s.raw[:n]
    for p in quais:
        casos = []
        for i in range(400):
            b = bytes(r.randrange(1, 256) for _ in range(r.randrange(1, 12))) + b"\0"; t = "".join(chr(r.choice((r.randrange(0x23, 0x5B), r.randrange(0xA0, 0x600), r.randrange(0x2000, 0x2700), r.randrange(0x3040, 0x30FF), r.randrange(0x4E00, 0x9FFF), r.randrange(0xAC00, 0xD7A0), r.randrange(0xFF01, 0xFFE0)))) for _ in range(4)); casos.append((t, b))
        (d / "p.reg").write_bytes(("REGEDIT4\r\n" + "".join(f'[HKEY_CURRENT_USER\\{i}]\r\n"{t}"=hex(7):{b.hex(",")}\r\n' for i, (t, b) in enumerate(casos))).encode("utf-16"))
        saida = subprocess.run([LER, "--pagina", str(p), str(d / "p.reg")], capture_output=True).stdout.decode("utf-8").split("\n"); tem = {l.split("\t")[0].split("u005c")[1]: l.split("\t")[1:] for l in saida if l.count("\t") == 3}
        for i, (t, b) in enumerate(casos):
            dados = largo(p, b); dados = u16(dados); dados += b"" if dados.endswith(b"\0\0") else b"\0\0"; quer = [registro.esc(largo(p, estreito(p, t))), "7", dados.hex()]; n += 1
            if tem.get(str(i)) != quer:
                ruins += 1
                if ruins < 8: print("##", p, ascii(t), b.hex(), "windows", ascii(quer), "nosso", ascii(tem.get(str(i))))
    print(f"{len(quais)} páginas, {n} valores, {ruins} diferenças, semente {semente}"); return ruins

if __name__ == "__main__":
    sys.stdout.reconfigure(encoding="utf-8", errors="backslashreplace"); v = sys.argv[1:]
    with tempfile.TemporaryDirectory() as d:
        d = pathlib.Path(d)
        if v[:1] == ["--sorteados"]:
            try: ruins = sorteados(d, float(v[1]) if len(v) > 1 else 30, int(v[2]) if len(v) > 2 else 1)
            finally: apagar()
        elif v[:1] == ["--paginas"]: ruins = paginas(d, int(v[1]) if len(v) > 1 else 1)
        else: ruins = reais(d)
    sys.exit(ruins != 0)
