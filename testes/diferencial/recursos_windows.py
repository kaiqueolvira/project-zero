"""Compara `lerrec` com a API de recursos do Windows. Uso: python recursos_windows.py [segundos] [padrão]...

Os arquivos são mapeados como dados, sem executar nada. Quem tem par em `.mui` ou `.mun` é aberto por uma
cópia temporária, senão o Windows devolve os recursos do par no lugar dos do arquivo.
"""
import collections, ctypes as C, glob, os, pathlib, shutil, subprocess, sys, tempfile, time, zlib
LER = str(pathlib.Path(__file__).resolve().parents[2] / "target/release/lerrec.exe")
W = C.WinDLL("kernel32", use_last_error=True); U = C.WinDLL("user32"); V = C.WinDLL("version")
P, D, H = C.c_void_p, C.c_uint32, C.c_uint16
def api(f, r, *a): f.restype = r; f.argtypes = a; return f
abrir = api(W.LoadLibraryExW, P, C.c_wchar_p, P, D); fechar = api(W.FreeLibrary, C.c_int, P)
FT = C.WINFUNCTYPE(C.c_int, P, P, P); FN = C.WINFUNCTYPE(C.c_int, P, P, P, P); FL = C.WINFUNCTYPE(C.c_int, P, P, P, H, P)
tipos = api(W.EnumResourceTypesExW, C.c_int, P, FT, P, D, H); nomes = api(W.EnumResourceNamesExW, C.c_int, P, P, FN, P, D, H)
idiomas = api(W.EnumResourceLanguagesExW, C.c_int, P, P, P, FL, P, D, H)
achar = api(W.FindResourceExW, P, P, P, P, H); carregar = api(W.LoadResource, P, P, P); travar = api(W.LockResource, P, P); tam = api(W.SizeofResource, D, P, P)
texto = api(U.LoadStringW, C.c_int, P, C.c_uint, P, C.c_int); consulta = api(V.VerQueryValueW, C.c_int, P, C.c_wchar_p, C.POINTER(P), C.POINTER(C.c_uint))

def esc(b): return "".join(chr(u) if u < 128 and (chr(u).isalnum() or chr(u) in "-._") else f"\\u{u:04x}" for u in memoryview(b).cast("H"))
def cru(s): return s.encode("utf-16-le", "surrogatepass")
def desc(s):
    import re
    return re.sub(r"\\u([0-9a-f]{4})", lambda m: chr(int(m[1], 16)), s)
def ident(p): return f"#{p or 0}" if (p or 0) < 65536 else esc(cru(C.wstring_at(p)))
def guardar(p): return p or 0 if (p or 0) < 65536 else C.create_unicode_buffer(C.wstring_at(p))
def ptr(g): return g if isinstance(g, int) else C.addressof(g)

def windows(h):
    r = []; ts = []; tipos(h, FT(lambda _, t, __: ts.append(guardar(t)) or 1), None, 1, 0)
    for t in ts:
        ns = []; nomes(h, ptr(t), FN(lambda _, __, n, ___: ns.append(guardar(n)) or 1), None, 1, 0)
        for n in ns:
            ls = []; idiomas(h, ptr(t), ptr(n), FL(lambda _, __, ___, l, ____: ls.append(l) or 1), None, 1, 0)
            for l in ls:
                x = achar(h, ptr(t), ptr(n), l); s = tam(h, x) if x else 0; q = travar(carregar(h, x)) if x else None
                b = C.string_at(q, s) if q and s else b""
                r.append((ident(ptr(t)), ident(ptr(n)), str(l), str(s), f"{zlib.crc32(b):08x}", b))
    return r

def main(pasta):
    sys.stdout.reconfigure(encoding="utf-8"); limite = float(sys.argv[1]) if len(sys.argv) > 1 else 40
    w = os.environ["WINDIR"]
    arqs = [f for p in (sys.argv[2:] or [w + p for p in (r"\System32\*.dll", r"\System32\*.exe", r"\System32\pt-BR\*.mui", r"\SysWOW64\*.dll")]) for f in glob.glob(p)]
    arqs = [f for i in range(53) for f in arqs[i::53]]; prazo = time.time() + limite; n = collections.Counter(); difs = []
    for i in range(0, len(arqs), 30):
        if time.time() > prazo: break
        nosso = {}; atual = None
        for l in subprocess.run([LER, *arqs[i:i + 30]], capture_output=True).stdout.decode().splitlines():
            p = l.split("\t")
            if p[0] == "arquivo": atual = nosso[p[1]] = collections.defaultdict(list)
            else: atual[p[0]].append(tuple(p[1:]))
        for f, x in nosso.items():
            if time.time() > prazo: break
            alvo = f
            if (any(z[0] == "MUI" for z in x["recurso"]) or os.path.exists(f"{w}\\SystemResources\\{os.path.basename(f)}.mun")) and not f.endswith(".mui"):
                if os.path.getsize(f) > 8 << 20: n["grandes, pulados"] += 1; continue
                alvo = os.path.join(pasta, f"c{n['arquivos']}.bin"); shutil.copyfile(f, alvo)
            h = abrir(alvo, None, 0x22)
            if not h: n["recusados pelo Windows"] += 1; n["recusados pelos dois"] += "erro" in x; continue
            n["arquivos"] += 1; real = windows(h)
            a, b = sorted(r[:5] for r in real), sorted(x["recurso"])
            # A API lê nome iniciado por # como número e não acha o recurso.
            inalcancaveis = [z for z in b if z[0].startswith("\\u0023") or z[1].startswith("\\u0023")]
            n["inalcançáveis pela API"] += len(inalcancaveis); b = [z for z in b if z not in inalcancaveis]; n["recursos"] += len(a)
            if a != b or "erro" in x: difs.append((f, "recursos", x.get("erro"), "windows", [r for r in a if r not in b][:2], "nosso", [r for r in b if r not in a][:2]))
            if x["invalido"]: n["blocos inválidos"] += len(x["invalido"]); difs.append((f, "inválido", x["invalido"][:2]))
            # LoadString pode ir ao .mui ou escolher idioma: só compara quando não há dúvida.
            if len({t[0] for t in x["texto"]}) == 1 and not any(r[0] == "MUI" for r in a):
                for _, num, t in x["texto"]:
                    q = P(); c = texto(h, int(num), C.byref(q), 0); n["textos"] += 1
                    v = esc(C.string_at(q, c * 2)) if c > 0 else ""
                    if v != t: difs.append((f, "texto", num, v[:60], t[:60]))
            for r in real:
                if r[0] != "#16" or not r[5]: continue
                bloco = C.create_string_buffer(r[5] + b"\0" * (len(r[5]) * 2 + 64)); q = P(); c = C.c_uint()
                if consulta(bloco, "\\", C.byref(q), C.byref(c)) and c.value >= 24:
                    m = C.cast(q, C.POINTER(D)); num = lambda k: ".".join(str(z) for z in (m[k] >> 16, m[k] & 65535, m[k + 1] >> 16, m[k + 1] & 65535)); n["versões"] += 1
                    if (r[2], num(2), num(4)) not in x["versao"]: difs.append((f, "versao", num(2), num(4), x["versao"]))
                vistos = set()
                for idi, tab, nome, val in x["rotulo"]:
                    if idi != r[2] or (tab.lower(), nome.lower()) in vistos: continue
                    vistos.add((tab.lower(), nome.lower())); n["rótulos"] += 1
                    ok = consulta(bloco, f"\\StringFileInfo\\{desc(tab)}\\{desc(nome)}", C.byref(q), C.byref(c))
                    v = esc(cru(C.wstring_at(q, c.value).split("\0")[0])) if ok and c.value else ""
                    if not ok or v != val: difs.append((f, "rotulo", tab, nome, ok, v[:50], val[:50]))
            fechar(h)
            if alvo != f: os.remove(alvo)
    print(dict(n), f"| {len(arqs)} disponíveis | {len(difs)} divergências")
    for d in difs[:15]: print("  ", *d)
    sys.exit(bool(difs))
if __name__ == "__main__":
    with tempfile.TemporaryDirectory() as d: main(d)
