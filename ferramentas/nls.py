"""Mede no Windows as tabelas de texto da F10 e grava os arquivos que a biblioteca usa.

Só chama funções públicas (MultiByteToWideChar, WideCharToMultiByte, GetCPInfoEx, GetStringTypeW,
LCMapStringEx e FoldStringW) e anota as respostas. Cada regra escrita na spec é conferida aqui: se uma
página não a seguir, o programa para. O formato dos arquivos está em `crates/formatos/src/nls.rs`.

Uso: python nls.py
"""
import array, collections, ctypes as C, multiprocessing, pathlib, struct, sys
from ctypes import wintypes as W
K = C.WinDLL("kernel32", use_last_error=True)
SAIDA = pathlib.Path(__file__).resolve().parents[1] / "crates/formatos/src/nls"
# Páginas com estado ou com regra própria: não são só uma tabela.
SEM_TABELA = {50220, 50221, 50222, 50225, 50227, 50229, 52936, 54936, *range(55000, 55005), *range(57002, 57012), 65000, 65001}
LARGAS = [u for u in range(65536) if not 0xD800 <= u < 0xE000]
FIM = 10  # separa as sequências de um pedido só

class Info(C.Structure): _fields_ = [("maior", W.UINT), ("padrao", C.c_ubyte * 2), ("guias", C.c_ubyte * 12), ("largo", C.c_ushort), ("pagina", W.UINT), ("nome", C.c_ushort * 260)]
_largo = (C.c_ushort * 400000)(); _curto = C.create_string_buffer(1 << 20)
def alargar(p, opcoes, b):
    n = K.MultiByteToWideChar(p, opcoes, bytes(b), len(b), _largo, 400000); return tuple(_largo[:n])
def estreitar(p, opcoes, u, padrao=None):
    n = K.WideCharToMultiByte(p, opcoes, (C.c_ushort * len(u))(*u), len(u), _curto, 1 << 20, padrao, None); return C.string_at(_curto, n)

def medir_pagina(p):
    i = Info(); K.GetCPInfoExW(p, 0, C.byref(i)); g = bytes(i.guias)
    guias = [b for a in range(0, 12, 2) if g[a] for b in range(g[a], g[a + 1] + 1)]; padrao = bytes(i.padrao[:1])
    ida = [alargar(p, 0, [b]) for b in range(256)]; assert all(len(w) == 1 for w in ida)
    linha = tuple(w[0] for w in ida); assert all(linha[b] == i.largo for b in guias), p  # guia sem par
    duplas = {}
    for b in guias:
        todos = [alargar(p, 0, [b, t]) for t in range(256)]
        assert todos[0] == (i.largo, 0) and all(len(w) == 1 for w in todos[1:]), p
        duplas[b] = (i.largo, *(w[0] for w in todos[1:]))
    inverso = {}
    for b in range(256):
        if b not in guias: inverso.setdefault(linha[b], bytes([b]))
    for b in guias:
        for t in range(1, 256): inverso.setdefault(duplas[b][t], bytes([b, t]))
    def volta(opcoes, outro=None):
        o = estreitar(p, opcoes, LARGAS, outro); r = {}; j = 0
        for u in LARGAS: n = 2 if o[j] in guias else 1; r[u] = o[j : j + n]; j += n
        assert j == len(o); return r
    normal, exata = volta(0), volta(0x400)
    # O que é recusado: um byte sozinho que cai em F7xx ou F8xx, e a letra padrão quando os bytes não são os da volta.
    invalida = lambda w, b: len(b) == 1 and 0xF700 <= w < 0xF900 or w == i.largo and exata[w] != bytes(b)
    casos = [([b], linha[b]) for b in range(256) if b not in guias] + [([b, t], duplas[b][t]) for b in guias for t in range(1, 256)]
    trocas = [(b, w) for b, w in casos if invalida(w, b) == bool(alargar(p, 8, b))]
    excecoes = {u: b for u, b in exata.items() if b != inverso.get(u, padrao)}
    # Com outro caractere padrão, só o que não tem par muda; o que vira mesmo a letra padrão fica.
    outro = b"\x01" if padrao != b"\x01" else b"\x02"; falta = volta(0, outro)
    parecidas = {u: b for u, b in normal.items() if b != exata[u] or b == padrao == falta[u] and inverso.get(u) != padrao}
    assert all(falta[u] == (normal[u] if u in parecidas or normal[u] != padrao or inverso.get(u) == padrao else outro) for u in LARGAS), p
    simbolos = tuple((b, w[0]) for b in range(256) if b not in guias and (w := alargar(p, 4, [b])) != ida[b])
    soltas = {linha[b]: alargar(p, 2, [b]) for b in range(256) if b not in guias} | {duplas[b][t]: alargar(p, 2, [b, t]) for b in guias for t in range(1, 256)}
    return p, i.maior, bytes(i.padrao), g, i.largo, linha, duplas, excecoes, parecidas, simbolos, {u: s for u, s in soltas.items() if s != (u,)}, trocas, normal, volta(0x400, outro), outro

class Linhas:
    """Trechos de 256 valores, guardados uma vez só."""
    def __init__(self): self.onde = {}
    def __call__(self, linha): return self.onde.setdefault(tuple(linha), len(self.onde))
    def bytes(self): return struct.pack("<H", len(self.onde)) + b"".join(struct.pack("<256H", *l) for l in self.onde)

def trecho(b): return b[0] if len(b) == 1 else b[0] << 8 | b[1]
def lista(d): return struct.pack("<H", len(d)) + b"".join(struct.pack("<HH", u, v) for u, v in sorted(d.items()))
def sequencias(d): return struct.pack("<H", len(d)) + b"".join(struct.pack(f"<HB{len(s)}H", u, len(s), *s) for u, s in sorted(d.items()))
def trios(d): return struct.pack("<H", len(d)) + b"".join(struct.pack("<HHH", *k, v) for k, v in sorted(d.items()))

def trocar(opcoes, u):
    n = K.LCMapStringEx("", opcoes, (C.c_ushort * len(u))(*u), len(u), _largo, 400000, None, None, 0); return tuple(_largo[:n])
def dobrar(opcoes, u):
    n = K.FoldStringW(opcoes, (C.c_ushort * len(u))(*u), len(u), _largo, 400000); return tuple(_largo[:n])
def separar(t): return " ".join(map(str, t)).split(f" {FIM}")[:-1]

def compor(paginas, soltas):
    """Pares de letra e acento que WC_COMPOSITECHECK junta, e em quê."""
    bases = [u for u in LARGAS if u != FIM]
    normais = {c: dobrar(0x40, [c]) for c in range(65536)}
    provaveis = sorted({s[0] for s in [*soltas.values(), *normais.values()] if len(s) > 1} | set(range(0x20, 0x250)))
    def juntos(m, b):
        pedacos = estreitar(1252, 0x200, [x for l in b for x in (l, m, FIM)]).split(b"\n")[:-1]; assert len(pedacos) == len(b)
        return [l for l, s in zip(b, pedacos) if len(s) == 1]
    def viva(m):
        todas[1::2] = array.array("H", [m]) * len(provaveis); return K.WideCharToMultiByte(1252, 0x200, onde, len(todas), _curto, 1 << 20, None, None) < len(todas)
    todas = array.array("H", [x for l in provaveis for x in (l, 0)]); onde = (C.c_ushort * len(todas)).from_buffer(todas)
    vivas = [m for m in bases if viva(m)]; pares = [(l, m) for m in vivas for l in juntos(m, bases)]
    # A letra pronta só aparece pelo que cada página responde: serve qualquer uma que responda igual em todas.
    ordem = [p[0] for p in paginas]; como = collections.defaultdict(list)
    for u in LARGAS: como[tuple((p[12][u], p[13][u]) for p in paginas)].append(u)
    prontas = {s: u for u, s in normais.items() if len(s) == 2} | {s: u for u, s in soltas.items() if len(s) == 2}
    respostas = []
    for p in paginas:
        fim = estreitar(p[0], 0, [FIM]); s = [estreitar(p[0], o, [x for par in pares for x in (*par, FIM)], d).split(fim)[:-1] for o, d in ((0x200, None), (0x600, p[14]))]
        assert len(s[0]) == len(s[1]) == len(pares), p[0]; respostas.append(list(zip(*s)))
    r = {}
    for par, resposta in zip(pares, zip(*respostas)):
        candidatas = como[resposta]; assert candidatas, [hex(x) for x in par]
        r[par] = prontas[par] if prontas.get(par) in candidatas else candidatas[0]
    return r

def tipos(qual, guardados={}):
    if qual not in guardados:
        o = (C.c_ushort * 65536)(); K.GetStringTypeW(qual, (C.c_ushort * 65536)(*range(65536)), 65536, o); guardados[qual] = list(o)
    return guardados[qual]

def gravar_paginas(paginas):
    descartadas = [c for c in range(1, 65536) if not 0xD800 <= c < 0xE000 and len(estreitar(1252, 0x210, [0x41, c])) == 1]
    assert descartadas == [c for c, t in enumerate(tipos(4)) if t & 0x8001 == 1]  # sinal: não ocupa espaço e não é letra
    linhas = Linhas(); corpo = b""; simbolos = max((p[9] for p in paginas), key=len); soltas = {}
    for p, maior, padrao, guias, largo, linha, duplas, excecoes, parecidas, dele, partes, trocas, *_ in paginas:
        assert all(soltas.setdefault(u, s) == s for u, s in partes.items()); assert dele in ((), simbolos, simbolos[-1:]), p
        if trocas: print("recusa fora da regra:", p, len(trocas), [(bytes(b).hex(), hex(w)) for b, w in trocas[:6]])
        corpo += struct.pack("<HBB2s12sHH", p, maior, 0 if not dele else 1 if dele == simbolos else 2, padrao, guias, largo, linhas(linha)) + struct.pack("<B", len(duplas)) + b"".join(struct.pack("<BH", b, linhas(d)) for b, d in duplas.items())
        corpo += lista({u: trecho(b) for u, b in excecoes.items()}) + lista({u: trecho(b) for u, b in parecidas.items()})
    juntas = compor(paginas, soltas)
    dados = linhas.bytes() + struct.pack("<H", len(paginas)) + corpo + lista(dict(simbolos)) + sequencias(soltas) + trios(juntas)
    SAIDA.mkdir(exist_ok=True); (SAIDA / "paginas.bin").write_bytes(dados); print(len(paginas), "páginas,", len(linhas.onde), "linhas,", len(juntas), "pares,", len(dados), "bytes")

def unidades(c): return [c] if c < 65536 else [0xD7C0 + (c >> 10), 0xDC00 | c & 1023]
def codigos(u): return list(struct.unpack(f"<{len(b) // 4}I", b)) if (b := struct.pack(f"<{len(u)}H", *u).decode("utf-16le").encode("utf-32le")) else []
def altos(d): return struct.pack("<H", len(d)) + b"".join(struct.pack("<II", *par) for par in sorted(d.items()))

def normalizar():
    """Separações, ordem dos sinais e junções, tiradas das respostas de FoldString."""
    usados = [c for c in range(0x30000) if not 0xD800 <= c < 0xE000 and not 0xFDD0 <= c < 0xFDF0 and c & 0xFFFE != 0xFFFE and not 0xAC00 <= c < 0xD7A4]
    NFKC, NFC, NFD, NFKD = 0x10, 0x20, 0x40, 0x50
    separa = {c: s for c in usados if (s := codigos(dobrar(NFD, unidades(c)))) != [c]}
    afrouxa = {c: s for c in usados if (s := codigos(dobrar(NFKD, unidades(c)))) != separa.get(c, [c])}
    # Um sinal passa para trás de outro quando a classe dele é menor: quantos passam dá a ordem.
    troca = lambda a, b: codigos(dobrar(NFD, unidades(a) + unidades(b))) == [b, a]
    sinais = [c for c in usados if c not in separa and (troca(c, 0x334) or troca(0x345, c))] + [0x334, 0x345]; sinais = sorted(set(sinais))
    ordem = {}
    for a in sinais:
        r = codigos(dobrar(NFD, [x for b in sinais for x in (*unidades(a), *unidades(b), FIM)])); assert len(r) == 3 * len(sinais)
        ordem[a] = 1 + sum(r[3 * i] != a for i in range(len(sinais)))
    niveis = {n: i + 1 for i, n in enumerate(sorted(set(ordem.values())))}; ordem = {c: niveis[n] for c, n in ordem.items()}
    junta = {}
    for c, s in separa.items():
        if codigos(dobrar(NFC, unidades(c))) == [c]:
            antes = codigos(dobrar(NFC, [x for d in s[:-1] for x in unidades(d)])); assert len(antes) == 1, hex(c); junta[antes[0], s[-1]] = c
    texto = lambda d: struct.pack("<H", len(d)) + b"".join(struct.pack(f"<IB{len(s)}I", c, len(s), *s) for c, s in sorted(d.items()))
    dados = texto(separa) + texto(afrouxa) + struct.pack("<H", len(ordem)) + b"".join(struct.pack("<IB", c, n) for c, n in sorted(ordem.items()))
    dados += struct.pack("<H", len(junta)) + b"".join(struct.pack("<III", *par, c) for par, c in sorted(junta.items()))
    (SAIDA / "normal.bin").write_bytes(dados); print(len(separa), "separações,", len(afrouxa), "de compatibilidade,", len(ordem), "sinais em", len(niveis), "níveis,", len(junta), "junções,", len(dados), "bytes")

def letras():
    linhas = Linhas(); corpo = b""; todas = list(range(65536)); sumiu = lambda s: s[0] if s else 0xFFFF
    um = lambda opcoes: trocar(opcoes, todas); cada = lambda opcoes: [trocar(opcoes, [u]) for u in todas]
    meia, cheia, sem_acento, sem_simbolo, titulo = cada(0x400000), cada(0x800000), cada(2), cada(4), cada(0x300); assert all(len(s) == 1 for s in cheia)
    digitos = [dobrar(0x80, [u])[0] for u in todas]; ligaduras = {u: s for u in todas if (s := dobrar(0x2000, [u])) != (u,)}
    # Para a primeira maiúscula: quem continua uma palavra (bit 0), quem começa uma (bit 1) e quem,
    # dentro dela, faz as maiúsculas seguintes baixarem (bit 2).
    palavra = [(trocar(0x300, [0x62, u, 0x62])[2] == 0x62) | (trocar(0x300, [u, 0x62])[1] == 0x62) << 1 | (trocar(0x300, [0x41, u, 0x42])[2] == 0x62) << 2 for u in todas]
    trocas = [um(0x100), um(0x200), um(0x1000100), um(0x1000200), [s[0] for s in titulo], um(0x100000), um(0x200000), um(0x2000000), um(0x4000000)]
    trocas += [[s[0] if len(s) == 1 else u for u, s in enumerate(meia)], [s[0] for s in cheia], digitos, [sumiu(s) for s in sem_acento], [sumiu(s) for s in sem_simbolo]]
    for t in (tipos(1), tipos(2), tipos(4), palavra): corpo += struct.pack("<256H", *(linhas(t[i : i + 256]) for i in range(0, 65536, 256)))
    for t in trocas: assert len(t) == 65536; corpo += struct.pack("<256H", *(linhas((v - u) & 0xFFFF for u, v in enumerate(t[i : i + 256], i)) for i in range(0, 65536, 256)))
    fora = [c for c in range(0x10000, 0x30000) if c & 0xFFFE != 0xFFFE]
    for f in (lambda u: trocar(0x100, u), lambda u: trocar(0x200, u), lambda u: trocar(0x1000100, u), lambda u: trocar(0x1000200, u), lambda u: trocar(0x800000, u), lambda u: dobrar(0x80, u)):
        r = [codigos(f(unidades(c))) for c in fora]; assert all(len(x) == 1 for x in r); corpo += altos({c: x[0] for c, x in zip(fora, r) if x != [c]})
    corpo += sequencias({u: s for u, s in enumerate(meia) if len(s) > 1}) + sequencias(ligaduras)
    dados = linhas.bytes() + corpo; (SAIDA / "letras.bin").write_bytes(dados); print(len(linhas.onde), "linhas,", len(ligaduras), "ligaduras,", len(dados), "bytes")

def main():
    sys.stdout.reconfigure(encoding="utf-8"); numeros = [p for p in range(65536) if p not in SEM_TABELA and K.IsValidCodePage(p)]
    with multiprocessing.Pool(5) as fila:
        outras = [fila.apply_async(letras), fila.apply_async(normalizar)]; gravar_paginas(fila.map(medir_pagina, numeros, 4)); [f.get() for f in outras]
if __name__ == "__main__": main()
