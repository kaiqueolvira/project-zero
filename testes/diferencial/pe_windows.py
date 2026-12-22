"""Compara `lerpe` com o carregador do Windows e com o llvm-readobj.

Uso: python pe_windows.py estrutura|carregador [segundos] [padrão de arquivos]...
As DLLs são mapeadas sem executar nada delas (DONT_RESOLVE_DLL_REFERENCES).
"""
import collections, ctypes as C, glob, os, pathlib, re, subprocess, sys, time
from concurrent.futures import ThreadPoolExecutor
LER = str(pathlib.Path(__file__).resolve().parents[2] / "target/release/lerpe.exe")
W = C.WinDLL("kernel32", use_last_error=True)
W.LoadLibraryExW.restype = C.c_void_p; W.LoadLibraryExW.argtypes = [C.c_wchar_p, C.c_void_p, C.c_uint32]
W.GetProcAddress.restype = C.c_void_p; W.GetProcAddress.argtypes = [C.c_void_p, C.c_void_p]
W.FreeLibrary.argtypes = [C.c_void_p]; W.SetErrorMode(0x8007)

def nosso(arqs):
    saida = {}; atual = None
    for l in subprocess.run([LER, *arqs], capture_output=True).stdout.decode().splitlines():
        p = l.split("\t")
        if p[0] == "arquivo": atual = saida.setdefault(p[1], collections.defaultdict(list))
        else: atual[p[0]].append(p[1:])
    return saida

def llvm(arqs):
    saida = {}; blocos = []; dll = ""
    t = subprocess.run(["llvm-readobj", "--file-headers", "--sections", "--coff-imports", *arqs], capture_output=True).stdout.decode("utf-8", "replace")
    for l in t.splitlines():
        s = l.strip()
        if l.startswith("File: "): f = saida[s[6:]] = collections.defaultdict(list); blocos = []; continue
        if s.endswith(("{", "[")): blocos.append(s[:-1].strip()); continue
        if s in ("}", "]"): blocos and blocos.pop(); continue
        k, _, v = s.partition(": "); topo = blocos[-1] if blocos else ""
        if topo in ("Import", "DelayImport"):
            if k == "Name": dll = v
            elif k == "Symbol":
                m = re.fullmatch(r"(.*?) ?\((\d+)\)", v); nome = m[1] or "#" + m[2]
                f["tardia" if "DelayImport" in blocos else "importa"].append([dll, nome])
        elif topo == "Section":
            if k == "Name": f["secao"].append([v.rsplit(" (", 1)[0]])
            elif k in ("VirtualSize", "VirtualAddress", "RawDataSize", "PointerToRawData"): f["secao"][-1].append(int(v, 0))
        elif topo == "ImageOptionalHeader" and k in ("AddressOfEntryPoint", "ImageBase", "SizeOfImage", "SizeOfHeaders"): f[k] = int(v, 0)
    return saida

def conferir_estrutura(arqs):
    a, b = nosso(arqs), llvm(arqs); difs = []; imp = 0
    for f in arqs:
        x, y = a.get(f, {}), b.get(f)
        # Um arquivo recusado interrompe o lote do llvm: repete sozinho. Recusado pelos dois é concordância.
        if y is None: y = llvm([f]).get(f)
        if not (y and "SizeOfImage" in y) and "erro" in x: continue
        if y is None or "erro" in x: difs.append((f, "erro", x.get("erro"), "llvm leu" if y else "llvm não leu")); continue
        c = x["cabecalho"][0]
        pares = [("cabecalho", [int(c[i], 16) for i in (2, 3, 6, 7)], [y[k] for k in ("AddressOfEntryPoint", "ImageBase", "SizeOfImage", "SizeOfHeaders")]),
                 ("secao", [[s[0]] + [int(s[i], 16) for i in (2, 1, 4, 3)] for s in x["secao"]], y["secao"])]
        for t in ("importa", "tardia"):
            pares.append((t, x[t] if t in x else [], y[t])); imp += len(y[t])
        difs += [(f, n, str([i for i in p if i not in q][:2]), str([i for i in q if i not in p][:2])) for n, p, q in pares if p != q]
    return len(arqs), imp, difs

def conferir_carregador(arqs, prazo):
    dlls = conf = enc = pulados = 0; difs = []
    for i in range(0, len(arqs), 40):
        if time.time() > prazo: break
        for f, x in nosso(arqs[i:i + 40]).items():
            if x["cabecalho"][0][0] != "8664" if x["cabecalho"] else True: pulados += 1; continue
            if time.time() > prazo: break
            h = W.LoadLibraryExW(f, None, 1)
            if not h: pulados += 1; continue
            dlls += 1
            for o, nome, alvo in x["exporta"]:
                if alvo.startswith("->"): enc += 1; continue
                for chave in ([C.c_char_p(nome.encode().decode("unicode_escape").encode("latin1"))] if nome else []) + [C.c_void_p(int(o))]:
                    r = W.GetProcAddress(h, C.cast(chave, C.c_void_p)); conf += 1
                    if (r or 0) - h != int(alvo, 16): difs.append((f, o, nome, alvo, hex((r or 0) - h)))
            W.FreeLibrary(h)
    return dlls, conf, enc, pulados, difs

if __name__ == "__main__":
    sys.stdout.reconfigure(encoding="utf-8")
    modo = sys.argv[1]; limite = float(sys.argv[2]) if len(sys.argv) > 2 else 40
    w = os.environ["WINDIR"]
    padroes = sys.argv[3:] or [w + p for p in (r"\System32\*.dll", r"\System32\*.exe", r"\System32\drivers\*.sys", r"\SysWOW64\*.dll")]
    arqs = [f for p in padroes for f in sorted(glob.glob(p))]
    prazo = time.time() + limite
    if modo == "estrutura":
        n = imp = 0; difs = []
        lotes = [arqs[i::max(1, len(arqs) // 40)] for i in range(max(1, len(arqs) // 40))]
        with ThreadPoolExecutor(4) as ex:
            for a, b, c in ex.map(lambda l: conferir_estrutura(l) if time.time() < prazo else (0, 0, []), lotes): n += a; imp += b; difs += c
        print(f"estrutura x llvm: {n} de {len(arqs)} arquivos, {imp} importações, {len(difs)} divergências")
    else:
        dlls = [f for f in arqs if f.lower().endswith(".dll")]
        dlls = [f for i in range(37) for f in dlls[i::37]]  # espalha a amostra
        d, c, e, p, difs = conferir_carregador(dlls, prazo)
        print(f"exportações x carregador: {d} DLLs, {c} buscas, {e} encaminhadas não conferidas, {p} puladas, {len(difs)} divergências")
    for x in difs[:12]: print("  ", *x)
    sys.exit(bool(difs))
