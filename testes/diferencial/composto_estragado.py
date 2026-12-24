"""Estraga um campo por vez de um arquivo composto pequeno e compara o que nós e o Windows ainda lemos.

Uso: python composto_estragado.py [segundos] [semente]
As diferenças são agrupadas por campo e por tipo; a spec F06 explica cada grupo.
"""
import collections, ctypes as C, os, pathlib, random, struct, subprocess, sys, tempfile, time, zlib
from composto_gravar import criar, abrir, fluxo, subpasta
from composto_windows import D, Info, LER, O, P, esc, met
TETO = 200  # entradas lidas, contra ciclo

def ler_windows(f):
    try: s = abrir(f)
    except OSError as e: return None
    r = {}; abertos = []
    def andar(p, prefixo):
        e = P(); met(p, 11, D, P, D, P)(0, None, 0, C.byref(e)); abertos.append(e)
        while len(r) < TETO:
            i = Info(); n = D()
            if met(e, 3, D, P, P)(1, C.byref(i), C.byref(n)) or n.value == 0: break
            nome = C.wstring_at(i.nome); O.CoTaskMemFree(P(i.nome)); c = prefixo + esc(nome.encode("utf-16-le", "surrogatepass")); x = P()
            try:
                if i.tipo == 1:
                    r[c] = "pasta"; met(p, 6, C.c_wchar_p, P, D, P, D, P)(nome, None, 0x10, None, 0, C.byref(x)); andar(x, c + "/")
                else:
                    r[c] = "ilegível"; met(p, 4, C.c_wchar_p, P, D, D, P)(nome, None, 0x10, 0, C.byref(x)); b = C.create_string_buffer(1 << 16); soma = lidos = 0
                    while lidos < 1 << 20:
                        met(x, 3, P, D, P)(b, len(b), C.byref(n))
                        if not n.value: break
                        soma = zlib.crc32(b.raw[:n.value], soma); lidos += n.value
                    r[c] = f"{lidos} {soma:08x}"
            except OSError: r[c] = "ilegível"
            finally: x and met(x, 2)()
    try: andar(s, "")
    except OSError: r["?"] = "lista interrompida"
    [met(x, 2)() for x in abertos + [s]]; return r
def ler_nosso(f):
    r = {}
    for l in subprocess.run([LER, str(f)], capture_output=True).stdout.decode().splitlines()[1:]:
        c = l.split("\t")
        if c[0] == "erro": return None
        if c[0] == "pasta": r[c[1]] = "pasta"
        elif c[0] == "fluxo": r[c[1]] = f"{c[2]} {c[3]}" if not c[3].startswith("erro") else "ilegível"
    return r
CAB = {0: "assinatura", 8: "classe", 0x18: "versão menor", 0x1A: "versão", 0x1C: "ordem", 0x1E: "expoente", 0x20: "mini expoente", 0x22: "reservado", 0x28: "nº entradas", 0x2C: "nº tabela", 0x30: "1º entradas", 0x34: "transação", 0x38: "limite", 0x3C: "1º minitabela", 0x40: "nº minitabela", 0x44: "1º extensão", 0x48: "nº extensão", 0x4C: "índice[0]", 0x50: "índice livre"}
ENT = {0: "nome", 64: "tamanho do nome", 66: "tipo", 67: "cor", 68: "esquerda", 72: "direita", 76: "filha", 80: "classe", 96: "estado", 100: "criação", 108: "alteração", 116: "1º setor", 120: "tamanho", 124: "tamanho alto"}

def main():
    sys.stdout.reconfigure(encoding="utf-8"); prazo = time.time() + (float(sys.argv[1]) if len(sys.argv) > 1 else 30); r = random.Random(int(sys.argv[2]) if len(sys.argv) > 2 else 1); conta = collections.Counter(); grupos = collections.Counter(); ex = {}
    with tempfile.TemporaryDirectory() as t:
        t = pathlib.Path(t); base = {}
        for v in (3, 4):
            f = t / "base"; s = criar(f, v); p = subpasta(s, "pasta"); fluxo(p, "dentro", b"d" * 100); fluxo(p, "vazio", b""); met(p, 2)()
            for n, k in (("a", 10), ("bb", 64), ("ccc", 4096), ("dddd", 9000), ("e", 700)): fluxo(s, n, r.randbytes(k))
            met(s, 9, D)(0); met(s, 2)(); base[v] = f.read_bytes(); assert ler_nosso(f) == ler_windows(f)
        while time.time() < prazo:
            v = r.choice((3, 4)); d = bytearray(base[v]); z = 512 if v == 3 else 4096; u = lambda p: struct.unpack_from("<I", d, p)[0]; onde = r.choice(("cabeçalho", "tabela", "minitabela", "entrada", "entrada", "corte")); fat = (u(0x4C) + 1) * z
            if onde == "cabeçalho": p, nome = r.choice(list(CAB.items())); k = 2 if 0x18 <= p < 0x22 else 4
            elif onde == "entrada":
                n = r.randrange(9); s = u(0x30)
                for _ in range(n * 128 // z): s = u(fat + s * 4)
                q, nome = r.choice(list(ENT.items())); p = (s + 1) * z + n * 128 % z + q; k = {64: 2, 66: 1, 67: 1}.get(q, 4); nome += " (raiz)" if n == 0 else ""
            elif onde == "corte": p = r.randrange(1, len(d)); nome = "no último setor" if p > len(d) - z else "antes"; del d[p:]
            else: usados = len(d) // z - 1 if onde == "tabela" else 14; p = (fat if onde == "tabela" else (u(0x3C) + 1) * z) + r.randrange(usados) * 4; k = 4; nome = ""
            if onde != "corte":
                valor = r.choice((0, 1, 2, 3, 5, 9, 0xFFFFFFFE, 0xFFFFFFFF, 0xFFFFFFFD, u(p) + 1, u(p) - 1, r.randrange(1 << 32))) & ((1 << 8 * k) - 1); novo = valor.to_bytes(k, "little")
                if d[p:p + k] == novo: continue
                d[p:p + k] = novo
            f = t / "x"; f.write_bytes(d); w, n = ler_windows(f), ler_nosso(f); conta["estragados"] += 1
            if w == n: conta["iguais"] += 1; continue
            tipo = "só o Windows abre" if n is None else "só nós abrimos" if w is None else "nós lemos mais" if all(n.get(c) == x or x in ("ilegível", "lista interrompida") for c, x in w.items()) else "Windows lê mais" if all(w.get(c) == x or x == "ilegível" for c, x in n.items()) else "leituras diferentes"
            g = (tipo, onde, nome); grupos[g] += 1; ex.setdefault(g, (v, None if onde == "corte" else hex(valor), w and {c: x for c, x in w.items() if (n or {}).get(c) != x}, n and {c: x for c, x in n.items() if (w or {}).get(c) != x}))
    print(dict(conta))
    for g, q in sorted(grupos.items()): print(f"{q:5}", *g, "|", *[str(x)[:150] for x in ex[g]])
if __name__ == "__main__": main()
