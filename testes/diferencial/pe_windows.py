"""Compara `lerpe` com o carregador do Windows e com o llvm-readobj.

Uso: python pe_windows.py estrutura|carregador|relocacoes|encaminhadas [segundos] [padrão de arquivos]...
As DLLs são mapeadas sem executar nada delas (DONT_RESOLVE_DLL_REFERENCES).
"""
import bisect, collections, ctypes as C, glob, os, pathlib, re, subprocess, sys, time
from concurrent.futures import ThreadPoolExecutor
LER = str(pathlib.Path(__file__).resolve().parents[2] / "target/release/lerpe.exe")
W = C.WinDLL("kernel32", use_last_error=True)
W.LoadLibraryExW.restype = C.c_void_p; W.LoadLibraryExW.argtypes = [C.c_wchar_p, C.c_void_p, C.c_uint32]
W.GetProcAddress.restype = C.c_void_p; W.GetProcAddress.argtypes = [C.c_void_p, C.c_void_p]
W.GetModuleHandleW.restype = C.c_void_p; W.FreeLibrary.argtypes = [C.c_void_p]; W.SetErrorMode(0x8007)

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

def relocacoes(arqs):
    """Lista de (endereço, tipo) de cada arquivo, nossa e do llvm, e o que se lê dos cabeçalhos."""
    nossas = nosso(["--relocacoes", *arqs]); dele = collections.defaultdict(list); f = None; pag = {}
    for l in subprocess.run(["llvm-readobj", "--coff-basereloc", *arqs], capture_output=True).stdout.decode("utf-8", "replace").splitlines():
        s = l.strip()
        if l.startswith("File: "): f = s[6:]; dele[f]
        elif s.startswith("Type: "): t = s[6:]
        elif s.startswith("Address: ") and t != "ABSOLUTE": dele[f].append((int(s[9:], 0), {"HIGHLOW": 3, "DIR64": 10}.get(t, t)))
    return nossas, dele

def conferir_relocacoes(arqs):
    """Aplica as nossas relocações ao arquivo e compara com a imagem que o Windows montou na memória."""
    c = collections.Counter(); difs = []; nossas, dele = relocacoes(arqs)
    for f, x in nossas.items():
        r = [(int(a, 16), int(t)) for a, t in x["relocacao"]]
        if "erro" in x and f not in dele: continue
        c["arquivos"] += 1; c["relocações"] += len(r)
        if r and not dele.get(f): dele[f] = relocacoes([f])[1][f]  # um arquivo recusado interrompe o lote do llvm
        if r != dele.get(f, []): difs.append((f, "llvm", len(r), len(dele.get(f, [])))); continue
        if not x["cabecalho"] or x["cabecalho"][0][0] != "8664": continue
        cab = x["cabecalho"][0]
        if W.GetModuleHandleW(f): c["já em uso no processo"] += 1; continue  # os dados já mudaram
        h = W.LoadLibraryExW(f, None, 1)
        if not h: c["não mapeados"] += 1; continue
        delta = h - int(cab[3], 16); d = pathlib.Path(f).read_bytes(); c["imagens de 64 bits"] += 1; c["movidas"] += delta != 0
        o = int.from_bytes(d[60:64], "little") + 24; clr = int.from_bytes(d[o + 224:o + 228], "little")
        for _, end, mem, pos, tam, _ in x["secao"]:
            # Só código .NET (sinal 1 em 16 do cabeçalho .NET): o Windows não aplica as relocações.
            if clr and int(end, 16) <= clr < int(end, 16) + int(tam, 16) and d[clr - int(end, 16) + int(pos, 16) + 16] & 1: delta = 0; c["só .NET, não relocadas"] += 1
        for nome, end, mem, pos, tam, op in x["secao"]:
            end, mem, pos, tam = (int(v, 16) for v in (end, mem, pos, tam)); n = min(mem, tam) or 0
            if int(op, 16) & 0x02000000 or n <= 0: continue
            b = bytearray(d[pos:pos + n])
            for a, t in r[bisect.bisect_left(r, (end, 0)):bisect.bisect_left(r, (end + n - 7, 0))]: b[a - end:a - end + 8] = ((int.from_bytes(b[a - end:a - end + 8], "little") + delta) & (1 << 64) - 1).to_bytes(8, "little")
            m = C.string_at(h + end, n); c["MB comparados"] += n
            if m == b: c["seções iguais"] += 1; continue
            fora = sorted({i & ~7 for i in range(n) if m[i] != b[i]}); reloc = {a - end for a, _ in r}
            c["seções com escrita do carregador"] += 1; ruins = [i for i in fora if any(i - 7 <= k <= i + 7 for k in reloc)]
            c["palavras escritas pelo carregador"] += len(fora); c["delas, relocadas"] += len(ruins); ONDE[nome, len(fora)] += 1
            # Numa DLL que o próprio processo já usa, a tabela de carga tardia está preenchida.
            if ruins and nome == ".didat": c["tabelas tardias já preenchidas"] += 1; continue
            if ruins: difs.append((f, nome, [(hex(i + end), m[i:i + 8].hex(), bytes(b[i:i + 8]).hex()) for i in ruins[:2]], len(ruins), len(fora)))
        W.FreeLibrary(h)
    c["MB comparados"] //= 1000000
    return c, difs
ONDE = collections.Counter()

def conferir_encaminhadas(arqs, prazo):
    """Segue o texto `DLL.Nome` que lemos e compara com o endereço que o Windows dá à função encaminhada."""
    c = collections.Counter(); difs = []; k = C.WinDLL("kernel32"); mod = {}
    def achar(h, chave): return W.GetProcAddress(h, C.c_void_p(int(chave[1:])) if chave.startswith("#") else C.cast(C.c_char_p(chave.encode()), C.c_void_p))
    for i in range(0, len(arqs), 40):
        if time.time() > prazo: c["sem tempo"] += len(arqs) - i; break
        for f, x in nosso(arqs[i:i + 40]).items():
            enc = [(o, n, a[2:]) for o, n, a in x["exporta"] if a.startswith("->")]
            if not enc or x["cabecalho"][0][0] != "8664": continue
            h = W.LoadLibraryExW(f, None, 1)
            if not h: c["DLLs não carregadas"] += 1; continue
            c["DLLs"] += 1
            for o, n, alvo in enc:
                dll, _, nome = alvo.rpartition("."); real = achar(h, n or "#" + o); c["encaminhadas"] += 1
                if dll not in mod: mod[dll] = W.LoadLibraryExW(dll + ("" if dll.lower().endswith(".dll") else ".dll"), None, 1)
                esperado = achar(mod[dll], nome) if mod[dll] else None
                if real != esperado: difs.append((os.path.basename(f), n or "#" + o, alvo, hex(real or 0), hex(esperado or 0)))
                elif not real: c["sem destino para os dois"] += 1
    return c, difs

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
    elif modo == "relocacoes":
        n = collections.Counter(); difs = []; arqs = [f for i in range(37) for f in arqs[i::37]][int(os.environ.get("PULAR", 0)):]  # PULAR continua uma rodada anterior
        for i in range(0, len(arqs), 20):
            if time.time() > prazo: n["sem tempo"] += len(arqs) - i; break
            a, b = conferir_relocacoes(arqs[i:i + 20]); n += a; difs += b
        print(dict(n), f"| {len(difs)} divergências"); print("  palavras escritas pelo carregador, por seção:", sum(ONDE.values()), ONDE.most_common(8))
    elif modo == "encaminhadas":
        n, difs = conferir_encaminhadas([f for f in arqs if f.lower().endswith(".dll")], prazo); print(dict(n), f"| {len(difs)} divergências")
    else:
        dlls = [f for f in arqs if f.lower().endswith(".dll")]
        dlls = [f for i in range(37) for f in dlls[i::37]]  # espalha a amostra
        d, c, e, p, difs = conferir_carregador(dlls, prazo)
        print(f"exportações x carregador: {d} DLLs, {c} buscas, {e} encaminhadas não conferidas, {p} puladas, {len(difs)} divergências")
    for x in difs[:12]: print("  ", *x)
    sys.exit(bool(difs))
