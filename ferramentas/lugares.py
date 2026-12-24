"""Mede no Windows os lugares do mundo e os nomes de VerLanguageName (A06) e grava a tabela que a biblioteca usa.

Só chama funções públicas (EnumSystemGeoID, GetGeoInfoW, GetGeoInfoEx, VerLanguageNameW) e anota as respostas. As regras
estão em `specs/A06/SPEC.md`; o formato do arquivo, em `crates/formatos/src/nls/lugares.rs`. Precisa dos idiomas de
exibição português e inglês instalados.
"""
import ctypes as C, pathlib, struct
K = C.WinDLL("kernel32"); SAIDA = pathlib.Path(__file__).resolve().parents[1] / "crates/formatos/src/nls/lugares.bin"
_b = C.create_unicode_buffer(500); NACAO, REGIAO = 16, 14
def tela(lingua):
    n = C.c_ulong(); assert K.SetThreadPreferredUILanguages(8, C.create_unicode_buffer(lingua + "\0"), C.byref(n)) and n.value == 1
def listar(classe, pai=0): r = []; assert K.EnumSystemGeoID(classe, pai, C.WINFUNCTYPE(C.c_int, C.c_int)(lambda i: r.append(i) or 1)); return r
def lugar(i, t): n = K.GetGeoInfoW(i, t, _b, 500, 0); assert n, (i, t); return _b[:n - 1]
def por_nome(nome, t): n = K.GetGeoInfoEx(nome, t, _b, 500); assert n, (nome, t); return _b[:n - 1]
def lingua(c): return _b[:K.VerLanguageNameW(c, _b, 500)]

# Latitude, longitude, siglas, número da ONU, pai, telefone, moeda, símbolo e nome; os nomes traduzidos vão à parte.
FIXOS, TRADUZIDOS = (2, 3, 4, 5, 12, 13, 14, 15, 16, 17), (8, 9)
textos = {}
def guardar(v): return textos.setdefault(v, len(textos))
nacoes, regioes = listar(NACAO), listar(REGIAO); listados = sorted(nacoes + regioes); assert listados == listar(0)
# Alguns valem sem estar na lista: pedaços de países e países antigos, todos com número baixo.
ids = sorted({*listados, *(i for i in range(1_200_000) if K.GetGeoInfoW(i, 4, _b, 500, 0))})
assert all(K.GetGeoInfoW(i, 1, _b, 500, 0) == 0 if i in regioes else lugar(i, 1) == str(i) for i in ids) and all(lugar(i, 18) == str(i) for i in ids)
DA_PESSOA = {0x400, 0x800, 0xC00, 0x1000, *range(0x1400, 0x5000, 0x400)}  # variam com a máquina
nomes = {}; linguas = {}
for t in ("pt-BR", "en-US"):
    tela(t); vazio = lingua(0)
    for i in ids: nomes.setdefault(i, []).extend(guardar(lugar(i, c)) for c in TRADUZIDOS)
    for c in range(0x10000):
        if c not in DA_PESSOA or c == 0x400: linguas.setdefault(c, []).append(lingua(c))
linguas = {c: [guardar(x) for x in v] for c, v in linguas.items() if c == 0 or v != linguas[0]}
sai = []; nome_de = {i: lugar(i, 17) for i in ids}; do_nome = {n: i for i, n in nome_de.items()} | {"XX": 39070}  # o nome repetido é do último
for n, i in do_nome.items():
    assert all(por_nome(n, c) == lugar(i, c) for c in (*FIXOS, *TRADUZIDOS, 18) if c != 13) and por_nome(n, 13) == nome_de[int(lugar(i, 13))], n
for i in ids: sai.append(struct.pack("<IB14H", i, 0 if i in nacoes else 1 if i in regioes else 2, *(guardar(lugar(i, c)) for c in FIXOS), *nomes[i]))
for classe, quais in ((NACAO, nacoes), (REGIAO, regioes)):
    for pai in ids: assert listar(classe, pai) == [i for i in quais if lugar(i, 13) == str(pai) or (pai, i) == (12, 309)], (classe, pai)  # a Ilha Christmas aparece em dois
def grupo(itens): itens = list(itens); return struct.pack("<H", len(itens)) + b"".join(itens)
def texto(v): d = v.encode("utf-16-le"); return struct.pack("<H", len(d) // 2) + d
tudo = grupo(map(texto, textos)) + grupo(sai) + grupo(struct.pack("<3H", c, *v) for c, v in sorted(linguas.items()))
SAIDA.write_bytes(tudo); print(len(tudo), "bytes,", len(ids), "lugares,", len(linguas), "nomes de língua,", len(textos), "textos")
