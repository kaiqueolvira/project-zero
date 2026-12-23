"""Compara `lerhive` com a API de registro do Windows.

Só usa arquivos particulares, numa pasta temporária, abertos com `RegLoadAppKey`: não lê nem muda o
registro do computador. Os outros arquivos pedidos são
copiados antes e só servem para regravar, porque o Windows recusa abrir assim os que têm chaves com
seguranças diferentes.

Uso: python hive_windows.py [segundos] [semente] [arquivo]...
"""
import collections, ctypes as C, os, pathlib, random, shutil, subprocess, sys, tempfile, time, zlib
from ctypes import wintypes as W
LER = str(pathlib.Path(__file__).resolve().parents[2] / "target/release/lerhive.exe")
A = C.WinDLL("advapi32"); H, D, T = C.c_void_p, W.DWORD, C.c_char_p; PD = C.POINTER(D)
for nome, *tipos in (("LoadAppKeyW", W.LPCWSTR, C.POINTER(H), D, D, D), ("CreateKeyExW", H, T, D, T, D, D, H, C.POINTER(H), PD), ("OpenKeyExW", H, T, D, D, C.POINTER(H)), ("SetValueExW", H, T, D, D, T, D),
                     ("DeleteKeyExW", H, T, D, D), ("DeleteValueW", H, T), ("EnumKeyExW", H, D, T, PD, PD, T, PD, C.POINTER(C.c_uint64)), ("EnumValueW", H, D, T, PD, PD, PD, T, PD),
                     ("QueryInfoKeyW", H, T, PD, PD, PD, PD, PD, PD, PD, PD, PD, C.POINTER(C.c_uint64)), ("GetKeySecurity", H, D, T, PD), ("CloseKey", H), ("FlushKey", H)):
    getattr(A, "Reg" + nome).argtypes = tipos
def certo(e, *aceitos):
    if e and e not in aceitos: raise C.WinError(e)
    return e
def z(u): return u + b"\0\0"  # nomes em bytes UTF-16, que podem ser malformados
def esc(b): return "".join(chr(u) if u < 128 and (chr(u).isalnum() or chr(u) in "-._") else f"\\u{u:04x}" for u in memoryview(b).cast("H"))

def regras(d):
    """Dono, grupo e permissões de um descritor, sem o espaço que sobra entre eles."""
    n = lambda i, q: int.from_bytes(d[i : i + q], "little"); sid = lambda i: d[i : i + 8 + 4 * d[i + 1]].hex(); acl = n(16, 4); saida = [sid(n(4, 4)), sid(n(8, 4))]; i = acl + 8
    for _ in range(n(acl + 4, 2)): saida.append(d[i : i + n(i + 2, 2)].hex()); i += n(i + 2, 2)
    return " ".join(saida)

def carregar(arquivo): r = H(); certo(A.RegLoadAppKeyW(str(arquivo), C.byref(r), 0x2001F, 0, 0)); return r
def listar(k, caminho, saida):
    n = [D() for _ in range(8)]; quando = C.c_uint64(); cl = C.create_string_buffer(2048); tam = D(1023)
    certo(A.RegQueryInfoKeyW(k, cl, C.byref(tam), None, *(C.byref(x) for x in n[:7]), C.byref(quando)))
    t = D(0); certo(A.RegGetKeySecurity(k, 7, None, C.byref(t)), 122); s = C.create_string_buffer(t.value); certo(A.RegGetKeySecurity(k, 7, s, C.byref(t)))
    saida.append(f"chave\t{caminho}\t{esc(cl.raw[: tam.value * 2])}\t{quando.value}\t{regras(s.raw)}")
    dados = C.create_string_buffer(n[5].value + 2)
    for i in range(n[3].value):
        nome = C.create_string_buffer(32770); tn, tipo, td = D(16384), D(), D()
        certo(A.RegEnumValueW(k, i, nome, C.byref(tn), None, None, None, C.byref(td))); tn.value = 16384  # com espaço sobrando, a API muda o fim dos textos
        certo(A.RegEnumValueW(k, i, nome, C.byref(tn), None, C.byref(tipo), dados, C.byref(td)))
        saida.append(f"valor\t{caminho}\t{esc(nome.raw[: tn.value * 2])}\t{tipo.value}\t{td.value}\t{zlib.crc32(dados.raw[: td.value]):08x}")
    for i in range(n[0].value):
        nome = C.create_string_buffer(1024); tn = D(511); certo(A.RegEnumKeyExW(k, i, nome, C.byref(tn), None, None, None, None)); u = nome.raw[: tn.value * 2]
        f = H(); certo(A.RegOpenKeyExW(k, z(u), 0, 0x20019, C.byref(f))); listar(f, f"{caminho}/{esc(u)}", saida); A.RegCloseKey(f)

LETRAS = ["abcXYZ 019_-.", "áçÃõüÿÀß", "жшЯ日本語", "\x01\x1f~[]{}^", "İıǅΣςſK\U0001F600"]
def nome(s, maximo):
    n = "".join(s.choice(LETRAS[0 if s.random() < .7 else s.randrange(5)]) for _ in range(s.choice((1, 2, 3, 5, 8, 20, maximo)))).replace("\\", "").encode("utf-16-le")
    if s.random() < .03: n += s.choice((b"\0\xd8", b"\x12\xdf"))
    return n[: maximo * 2]
def montar(arquivo, s):
    raiz = carregar(arquivo); vivas = [(raiz, 0)]; muitas = s.random() < .3
    for _ in range(s.choice((3, 30, 200)) if not muitas else 0): mexer(s, vivas)
    if muitas:
        for i in range(s.choice((507, 508, 1015, 2300))):
            f = H(); certo(A.RegCreateKeyExW(raiz, z(f"{s.choice('kKzé')}{i * 7919 % 10007}".encode("utf-16-le")), 0, None, 0, 0x2001F, None, C.byref(f), None)); A.RegCloseKey(f)
    certo(A.RegFlushKey(raiz)); [A.RegCloseKey(k) for k, _ in reversed(vivas)]
def mexer(s, vivas):
    k, nivel = s.choice(vivas); que = s.random()
    if que < .4 and len(vivas) < 60 and nivel < 20:
        f = H(); classe = z(nome(s, 40)) if s.random() < .2 else None
        if not certo(A.RegCreateKeyExW(k, z(nome(s, 255)), 0, classe, 0, 0x2001F, None, C.byref(f), None), 87, 123, 161): vivas.append((f, nivel + 1))
    elif que < .9:
        b = s.randbytes(s.choice((0, 1, 2, 3, 4, 5, 8, 60, 1000, 4000, 16343, 16344, 16345, 32688, 40000, 70000) if s.random() < .5 else range(80)))
        certo(A.RegSetValueExW(k, z(nome(s, 300)) if s.random() < .95 else None, 0, s.choice((0, 1, 2, 3, 4, 7, 11, 99, 0xFFFFFFFF)), b, len(b)))
    else:
        n = C.create_string_buffer(32770); t = D(16384)
        if not A.RegEnumValueW(k, 0, n, C.byref(t), None, None, None, None): A.RegDeleteValueW(k, n.raw[: t.value * 2] + b"\0\0")

def nosso(arquivo): r = subprocess.run([LER, str(arquivo)], capture_output=True).stdout.decode().splitlines()[1:]; return ["\t".join(c[:4] + [regras(bytes.fromhex(c[4]))]) if (c := l.split("\t"))[0] == "chave" else l for l in r]
def diferenca(a, b): i = next((i for i, (x, y) in enumerate(zip(a, b)) if x != y), min(len(a), len(b))); return i, "nosso", a[i : i + 1], "windows", b[i : i + 1]
def gravados(arquivo, modelo, s, conta, difs, titulo):
    """O Windows abre o que gravamos, muda umas coisas e nós lemos de novo."""
    versao = s.choice("3456"); novo = arquivo.with_suffix(f".v{versao}"); r = subprocess.run([LER.replace("lerhive", "regravar_hive"), versao, str(arquivo), str(novo), str(modelo)], capture_output=True)
    if r.returncode: difs.append((titulo, "não gravou", r.stderr)); return
    antes = nosso(novo); real = []; raiz = carregar(novo); listar(raiz, "", real); conta["gravados 1." + versao] += 1
    if antes[1:] != real: difs.append((titulo, "gravado", versao, *diferenca(antes[1:], real)))
    vivas = [(raiz, 0)]
    for i in range(1, 6):
        f = H(); n = C.create_string_buffer(1024); t = D(511)
        if not A.RegEnumKeyExW(raiz, i * 7, n, C.byref(t), None, None, None, None) and not A.RegOpenKeyExW(raiz, n.raw[: t.value * 2] + b"\0\0", 0, 0x2001F, C.byref(f)): vivas.append((f, 1))
    for _ in range(40): mexer(s, vivas)
    real = []; listar(raiz, "", real); certo(A.RegFlushKey(raiz)); [A.RegCloseKey(k) for k, _ in reversed(vivas)]; depois = nosso(novo)
    if depois[1:] != real: difs.append((titulo, "mexido", versao, *diferenca(depois[1:], real)))

def comparar(arquivo, conta, difs, titulo):
    r = nosso(arquivo); real = []; copia = arquivo.with_suffix(".copia"); shutil.copy(arquivo, copia)
    raiz = carregar(copia); listar(raiz, "", real); A.RegCloseKey(raiz)
    conta["arquivos"] += 1; conta["itens"] += len(real); conta[r[0] if r else "nada"] += 1
    if r[1:] != real: difs.append((titulo, *diferenca(r[1:], real)))
def main():
    sys.stdout.reconfigure(encoding="utf-8"); limite = float(sys.argv[1]) if len(sys.argv) > 1 else 40; semente = int(sys.argv[2]) if len(sys.argv) > 2 else 1; prazo = time.time() + limite; conta = collections.Counter(); difs = []
    with tempfile.TemporaryDirectory(ignore_cleanup_errors=True) as p:
        p = pathlib.Path(p)
        for i, f in enumerate(sys.argv[3:]):
            a = p / f"real{i}.dat"; shutil.copyfile(f, a)
            m = p / "modelo.dat"; A.RegCloseKey(carregar(m)); [gravados(a, m, random.Random(k), conta, difs, f) for k in range(6)]
        while time.time() < prazo and len(difs) < 8:
            a = p / f"{semente}.dat"; montar(a, random.Random(semente)); comparar(a, conta, difs, f"semente {semente}"); gravados(a, a, random.Random(semente), conta, difs, f"semente {semente}"); semente += 1
    print({str(k).replace("\t", " "): v for k, v in conta.items()}, "|", len(difs), "divergências"); [print("  ", *d) for d in difs]
    sys.exit(bool(difs))
if __name__ == "__main__": main()
