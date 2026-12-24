"""Mede no Windows os idiomas e os dados de cada um (A06) e grava a tabela que a biblioteca usa.

Só chama funções públicas (EnumSystemLocalesEx, GetLocaleInfoEx, LCIDToLocaleName, ResolveLocaleName...) e anota as
respostas de fábrica, sem o que a pessoa mudou no painel. As regras estão em `specs/A06/SPEC.md`; o formato do arquivo,
em `crates/formatos/src/nls/idiomas.rs`. Precisa dos idiomas de exibição português e inglês instalados.
"""
import concurrent.futures, ctypes as C, itertools, pathlib, string, struct
K = C.WinDLL("kernel32"); SAIDA = pathlib.Path(__file__).resolve().parents[1] / "crates/formatos/src/nls/idiomas.bin"
_b = C.create_unicode_buffer(3000); FABRICA, GENITIVO, NEUTRO = 0x80000000, 0x10000000, 0x08000000
def info(n, t): r = K.GetLocaleInfoEx(n, C.c_uint(t | FABRICA), _b, 3000); return C.string_at(_b, r * 2 - (t != 0x58) * 2) if r else None
def texto(n, t): return info(n, t).decode("utf-16-le")
def resolver(n): r = K.ResolveLocaleName(n, _b, 300); assert r; return _b[:r - 1]
def nome_do_codigo(i, o=NEUTRO): r = K.LCIDToLocaleName(i, _b, 300, o); return _b[:r - 1] if r else None
def tela(lingua):
    n = C.c_ulong(); assert K.SetThreadPreferredUILanguages(8, C.create_unicode_buffer(lingua + "\0"), C.byref(n)) and n.value == 1

def procurar_apelidos(nomes):
    """O Windows guarda todo nome que vê e fica lento: cada pedaço da busca roda num processo novo."""
    return {n.lower(): texto(n, 0x5C) for n in nomes if K.GetLocaleInfoEx(n, 0x7D, _b, 9) and _b.value == "0"}

def main():
    lista = {}; _ex = C.WINFUNCTYPE(C.c_int, C.c_wchar_p, C.c_uint, C.c_void_p)(lambda n, o, _: lista.__setitem__(n, o) or 1)
    K.EnumSystemLocalesEx(_ex, 0, None, None)
    def codigos(o): r = []; assert K.EnumSystemLocalesW(C.WINFUNCTYPE(C.c_int, C.c_wchar_p)(lambda n: r.append(int(n, 16)) or 1), o); return r
    listados = codigos(5)  # sem ordens alternativas são os menores de 0x10000, na mesma ordem
    DA_PESSOA = {0, 0x400, 0x800, 0xC00, *range(0x1400, 0x5000, 0x400)}  # variam com a máquina
    por_codigo = {i: n for i in range(0x60000) if i not in DA_PESSOA and (n := nome_do_codigo(i)) is not None}
    for n in dict.fromkeys(por_codigo.values()): lista.setdefault(n, 0)  # têm código, mas não aparecem na lista
    nomes = list(lista); onde = {n: i for i, n in enumerate(nomes)}
    TIPOS = [t for t in range(0x2000) if info("pt-BR", t) is not None]; MESES = range(0x38, 0x50); DA_TELA = [2, 6, 0x6F, 0x1013]
    PEDIDOS = [*TIPOS, *(t | GENITIVO for t in MESES)]
    textos = {}
    def guardar(v): return textos.setdefault(v, len(textos))
    tela("pt-BR\0"); dados = [[guardar(info(n, t)) for t in PEDIDOS] + [guardar(info(n, t)) for t in DA_TELA] for n in nomes]
    tela("en-US\0")
    for n, d in zip(nomes, dados):
        for i, t in enumerate(DA_TELA): d[TIPOS.index(t)] = guardar(info(n, t))

    A = string.ascii_lowercase; linguas = sorted({n.split("-")[0] for n in nomes if n}); lugares = sorted({p for n in nomes for p in n.split("_")[0].split("-")[1:] if len(p) in (2, 3)})
    ESCRITAS = "Adlm Aghb Ahom Arab Aran Armi Armn Avst Bali Bamu Bass Batk Beng Bhks Bopo Brah Brai Bugi Buhd Cakm Cans Cari Cham Cher Copt Cprt Cyrl Deva Dogr Dsrt Dupl Egyp Elba Ethi Geok Geor Glag Gong Gonm Goth Gran Grek Gujr Guru Hang Hani Hans Hant Hatr Hebr Hira Hluw Hmng Hrkt Hung Ital Jamo Java Jpan Kali Kana Khar Khmr Khoj Knda Kore Kthi Lana Laoo Latf Latg Latn Lepc Limb Lina Linb Lisu Lyci Lydi Mahj Maka Mand Mani Marc Medf Mend Merc Mero Mlym Modi Mong Mroo Mtei Mult Mymr Narb Nbat Newa Nkoo Nshu Ogam Olck Orkh Orya Osge Osma Palm Pauc Perm Phag Phli Phlp Phnx Plrd Prti Rjng Rohg Runr Samr Sarb Saur Sgnw Shaw Shrd Sidd Sind Sinh Sogd Sogo Sora Soyo Sund Sylo Syrc Tagb Takr Tale Talu Taml Tang Tavt Telu Tfng Tglg Thaa Thai Tibt Tirh Ugar Vaii Wara Xpeo Xsux Yiii Zanb Zinh Zmth Zsye Zsym Zxxx Zyyy Zzzz".split()
    # Outros nomes do mesmo idioma ("prs" é "fa"): os que o Windows não marca como inventados na hora.
    baixos = {n.lower() for n in nomes}
    do_lugar = {l: sorted({n.split("_")[0].split("-")[-1] for n in nomes if n.startswith(l + "-")}) for l in linguas}
    candidatos = [n for n in itertools.chain((a + b for a in A for b in A), (a + b + c for a in A for b in A for c in A), (f"{l}-{x}" for l in linguas for x in lugares + ESCRITAS), (f"{l}-{s}-{x}" for l in linguas for s in ESCRITAS for x in do_lugar[l] if len(x) in (2, 3))) if n.lower() not in baixos]
    def buscar(nomes, de=4000):
        with concurrent.futures.ProcessPoolExecutor(4, max_tasks_per_child=1) as fila: return {k: onde[v] for a in fila.map(procurar_apelidos, [nomes[i:i + de] for i in range(0, len(nomes), de)]) for k, v in a.items()}
    apelidos = buscar(candidatos)
    # E os nomes que começam por uma língua que é, ela mesma, um apelido.
    outras = [l for l in apelidos if "-" not in l]
    apelidos |= buscar([n for l in outras for n in [f"{l}-{x}" for x in lugares + ESCRITAS] + [f"{l}-{s}-{x}" for s in ("Arab", "Latn", "Cyrl") for x in lugares] if n.lower() not in baixos])
    regioes = [(r, [guardar(info("xx-" + r, t)) for t in (5, 0x14, 0x15, 0x5B)]) for r in [a + b for a in string.ascii_uppercase for b in string.ascii_uppercase] + ["%03d" % i for i in range(1000)]]
    vazia = [guardar(info("xx-AA", t)) for t in (5, 0x14, 0x15, 0x5B)]
    direcoes = [(l, int(d)) for l in (*linguas, *(a + b for a in A for b in A)) if l not in ("x",) and (d := texto(l + "-YY", 0x70)) != "0"]; direcoes = sorted(set(direcoes))
    escritas = [(s, int(d)) for s in ESCRITAS if (d := texto("xx-" + s, 0x70)) != "0"]

    def u16(*v): return struct.pack(f"<{len(v)}H", *v)
    def curto(n): return bytes([len(n)]) + n.encode("ascii")
    def grupo(itens): itens = list(itens); return u16(len(itens)) + b"".join(itens)
    sai = grupo(u16(t & 0xFFFF) for t in TIPOS) + grupo(u16(len(v) // 2) + v for v in textos)
    def idioma(i, n):
        # Só o que difere do idioma de cima, que vem antes na lista.
        pai = onde[texto(n, 0x6D)]; assert pai < i or i == 0 or n == "", n
        muda = [(k, v) for k, v in enumerate(dados[i]) if i == 0 or v != dados[pai][k]]
        codigo = K.LocaleNameToLCID(n, NEUTRO); assert codigo == 0x1000 or por_codigo[codigo] == n, n
        return curto(n) + struct.pack("<BIHH", lista[n], codigo, onde[resolver(n)], pai) + grupo(bytes([k]) + u16(v) for k, v in muda)
    def fundo(n): return 0 if n == "" else 1 + fundo(texto(n, 0x6D))
    ordem = sorted(nomes, key=lambda n: (fundo(n), n.lower())); assert ordem[0] == ""
    dados = [dados[onde[n]] for n in ordem]; antes = onde; volta = {antes[n]: i for i, n in enumerate(ordem)}; onde = {n: i for i, n in enumerate(ordem)}; apelidos = {k: volta[v] for k, v in apelidos.items()}
    sai += grupo(idioma(i, n) for i, n in enumerate(ordem)) + grupo(curto(k) + u16(v) for k, v in apelidos.items())
    sai += grupo(curto(r) + u16(*v) for r, v in regioes if v != vazia) + u16(*vazia)
    sai += grupo(curto(l) + bytes([d]) for l, d in direcoes) + grupo(curto(s) + bytes([d]) for s, d in escritas)
    sai += grupo(struct.pack("<I", c) for c in listados)
    sai += grupo(struct.pack("<IH", i, onde[n]) for i, n in por_codigo.items() if K.LocaleNameToLCID(n, NEUTRO) != i)
    SAIDA.write_bytes(sai)
    print(f"{len(sai)} bytes: {len(nomes)} idiomas, {len(PEDIDOS)} dados cada, {len(textos)} textos, {len(apelidos)} apelidos, {len(por_codigo)} códigos, {len(direcoes)} direções")
    print([(hex(i), n) for i, n in por_codigo.items() if K.LocaleNameToLCID(n, NEUTRO) != i], direcoes, escritas)

if __name__ == "__main__": main()
