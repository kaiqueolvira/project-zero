"""Compara `lercomp` com a API de armazenamento estruturado do Windows. Só leitura.

Uso: python composto_windows.py [segundos] [padrão]...
"""
import collections, ctypes as C, glob, os, pathlib, subprocess, sys, time, zlib
LER = str(pathlib.Path(__file__).resolve().parents[2] / "target/release/lercomp.exe")
O = C.OleDLL("ole32"); P, D, Q = C.c_void_p, C.c_uint32, C.c_uint64
class Info(C.Structure):
    _fields_ = [("nome", P), ("tipo", D), ("tam", Q), ("alt", Q), ("cri", Q), ("ace", Q), ("modo", D), ("trava", D), ("classe", C.c_ubyte * 16), ("estado", D), ("res", D)]
def met(o, i, *t):  # chama o método i da interface
    f = C.cast(C.cast(o, C.POINTER(P))[0], C.POINTER(P))[i]
    return lambda *a: C.WINFUNCTYPE(C.HRESULT, P, *t)(f)(o, *a)
def esc(b): return "".join(chr(u) if u < 128 and (chr(u).isalnum() or chr(u) in "-._") else f"\\u{u:04x}" for u in memoryview(b).cast("H"))
SO_LEITURA = 0x10  # exclusivo, como a API exige para itens internos

def andar(pasta, prefixo, saida):
    e = P(); met(pasta, 11, D, P, D, P)(0, None, 0, C.byref(e))
    while True:
        i = Info(); n = D()
        if met(e, 3, D, P, P)(1, C.byref(i), C.byref(n)) or n.value == 0: break
        nome = C.wstring_at(i.nome); O.CoTaskMemFree(P(i.nome)); c = prefixo + esc(nome.encode("utf-16-le", "surrogatepass")); x = P()
        if i.tipo == 1:
            saida.append(("pasta", c, bytes(i.classe).hex(), f"{i.estado:x}", str(i.cri), str(i.alt)))
            met(pasta, 6, C.c_wchar_p, P, D, P, D, P)(nome, None, SO_LEITURA, None, 0, C.byref(x)); andar(x, c + "/", saida)
        else:
            met(pasta, 4, C.c_wchar_p, P, D, D, P)(nome, None, SO_LEITURA, 0, C.byref(x))
            soma = lidos = 0; b = C.create_string_buffer(1 << 20)
            while True:
                met(x, 3, P, D, P)(b, len(b), C.byref(n))
                if not n.value: break
                soma = zlib.crc32(memoryview(b)[: n.value], soma); lidos += n.value
            saida.append(("fluxo", c, str(lidos), f"{soma:08x}"))
        met(x, 2)()
    met(e, 2)()

def main():
    sys.stdout.reconfigure(encoding="utf-8"); limite = float(sys.argv[1]) if len(sys.argv) > 1 else 40; w = os.environ["WINDIR"]
    pad = sys.argv[2:] or [w + r"\Installer\*.ms[ip]", os.environ["LOCALAPPDATA"] + r"\Microsoft\Windows\Explorer\*.db", w + r"\System32\*.msc", w + r"\**\*.msi"]
    arqs = sorted({f for p in pad for f in glob.glob(p, recursive=False)}, key=lambda f: os.path.getsize(f)); prazo = time.time() + limite; n = collections.Counter(); difs = []
    for f in arqs:
        if time.time() > prazo: n["não testados por tempo"] += 1; continue
        if os.path.getsize(f) > 100 << 20: n["maiores que 100 MB, pulados"] += 1; continue
        nosso = [tuple(l.split("\t")) for l in subprocess.run([LER, f], capture_output=True).stdout.decode().splitlines()][1:]
        s = P()
        try: O.StgOpenStorage(C.c_wchar_p(f), None, D(0x20), None, D(0), C.byref(s))
        except OSError as e:
            n["recusados pelo Windows"] += 1
            if not any(l[0] == "erro" for l in nosso): difs.append((f, "só o nosso abriu", e.winerror))
            continue
        real = []; i = Info(); met(s, 17, P, D)(C.byref(i), 1); real.append(("raiz", bytes(i.classe).hex(), f"{i.estado:x}"))
        try: andar(s, "", real)
        except OSError as e: difs.append((f, "Windows falhou ao ler", e))
        met(s, 2)(); n["arquivos"] += 1; n["itens"] += len(real); n["MB"] += sum(int(x[2]) for x in real if x[0] == "fluxo") // 1000000
        if sorted(real) != sorted(nosso): difs.append((os.path.basename(f), "windows", [x for x in real if x not in nosso][:2], "nosso", [x for x in nosso if x not in real][:2]))
    print(dict(n), f"| {len(arqs)} disponíveis | {len(difs)} divergências")
    for d in difs[:12]: print("  ", *d)
    sys.exit(bool(difs))
if __name__ == "__main__": main()
