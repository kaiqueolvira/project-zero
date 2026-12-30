"""Cria e confere imagens FAT32 e exFAT. Feito só pelas especificações publicadas, sem usar nada
do código do kernel, para um servir de prova do outro. Só abre arquivos comuns.

Uso: python testes/volume.py conferir <imagem>
"""

import struct
import sys

SETOR = 512
FIM = 0xFFFFFFFF


def _gira(soma, b):
    return ((soma & 1) << 31 | soma >> 1) + b & 0xFFFFFFFF


def _gira16(soma, b):
    return ((soma & 1) << 15 | soma >> 1) + b & 0xFFFF


def criar(destino, formato, mib, por_grupo, arquivos=None):
    """`arquivos`: {"nome.ext": bytes}, só na raiz e em 8.3."""
    setores = mib * 2048
    grupo = por_grupo * SETOR
    arquivos = arquivos or {}
    dados, fat = {}, {}
    livre = 2

    def guardar(b):
        nonlocal livre
        n = max(1, -(-len(b) // grupo))
        eu = livre
        livre += n
        for i in range(n):
            fat[eu + i] = eu + i + 1 if i + 1 < n else FIM
        dados[eu] = b
        return eu

    with open(destino, "wb") as f:
        f.truncate(setores * SETOR)

        def por(setor, b):
            f.seek(setor * SETOR)
            f.write(b)

        if formato == "fat32":
            reservados = 32
            tabela = -(-((setores - reservados) // por_grupo + 2) // 128)
            inicio = reservados + 2 * tabela
            grupos = (setores - inicio) // por_grupo
            assert grupos >= 65525, "poucos grupos para FAT32"
            raiz = guardar(b"")
            itens = b""
            for nome, b in arquivos.items():
                base, _, ext = nome.upper().partition(".")
                g = guardar(b)
                itens += struct.pack(
                    "<8s3sB8xHHHHI", base.ljust(8).encode(), ext.ljust(3).encode(), 0x20,
                    g >> 16, 0, 0x21, g & 0xFFFF, len(b),
                )
            assert len(itens) <= grupo
            dados[raiz] = itens
            boot = struct.pack(
                "<3s8sHBHBHHBHHHII", b"\xeb\x58\x90", b"TESTE   ", SETOR, por_grupo, reservados, 2,
                0, 0, 0xF8, 0, 63, 255, 0, setores,
            ) + struct.pack("<IHHIHH12xBBBI11s8s", tabela, 0, 0, raiz, 1, 6, 0x80, 0, 0x29, 7, b"NO NAME    ", b"FAT32   ")
            boot = boot.ljust(510, b"\0") + b"\x55\xaa"
            info = b"RRaA".ljust(484, b"\0") + b"rrAa" + struct.pack("<II", FIM, FIM)
            info = info.ljust(510, b"\0") + b"\x55\xaa"
            for s in (0, 6):
                por(s, boot)
                por(s + 1, info)
            t = [0x0FFFFFF8, FIM >> 4] + [fat[g] & 0x0FFFFFFF for g in range(2, livre)]
            for c in range(2):
                por(reservados + c * tabela, struct.pack(f"<{len(t)}I", *t))
        else:
            tab_em = 128
            tabela = -(-((setores - tab_em) // por_grupo + 2) // 128)
            inicio = -(-(tab_em + tabela) // por_grupo) * por_grupo
            grupos = (setores - inicio) // por_grupo
            mapa = guardar(bytes(-(-grupos // 8)))
            letras = []
            for c in range(0x10000):
                m = chr(c).upper() if not 0xD800 <= c < 0xE000 else chr(c)
                letras.append(ord(m) if len(m) == 1 and ord(m) < 0x10000 else c)
            # 0xFFFF e um número: tantas letras seguidas que não mudam. Sem resumir, o valor da última
            # letra, que é 0xFFFF, seria lido como uma dessas marcas.
            resumo, c = [], 0
            while c < 0x10000:
                n = 0
                while c + n < 0x10000 and n < 0xFFFF and letras[c + n] == c + n:
                    n += 1
                resumo += [0xFFFF, n] if n else [letras[c]]
                c += n or 1
            letras = struct.pack(f"<{len(resumo)}H", *resumo)
            soma = 0
            for b in letras:
                soma = _gira(soma, b)
            maiusculas = guardar(letras)
            itens = struct.pack("<BB18xIQ", 0x81, 0, mapa, -(-grupos // 8))
            itens += struct.pack("<B3xI12xIQ", 0x82, soma, maiusculas, len(letras))
            for nome, b in arquivos.items():
                g = guardar(b)
                u = nome.encode("utf-16-le")
                k = -(-len(nome) // 15)
                h = 0
                for i in range(0, len(u), 2):
                    m = nome[i // 2].upper().encode("utf-16-le")
                    h = _gira16(_gira16(h, m[0]), m[1])
                x = bytearray(struct.pack("<BBHH2xIII12x", 0x85, 1 + k, 0, 0x20, *[0x21 << 16] * 3))
                x += struct.pack("<BBxBH2xQ4xIQ", 0xC0, 3, len(nome), h, len(b), g, len(b))
                for i in range(k):
                    x += b"\xc1\0" + u[i * 30 : i * 30 + 30].ljust(30, b"\0")
                soma = 0
                for i, y in enumerate(x):
                    if i not in (2, 3):
                        soma = _gira16(soma, y)
                x[2:4] = struct.pack("<H", soma)
                itens += x
            assert len(itens) <= grupo
            raiz = guardar(itens)
            bits = bytearray(-(-grupos // 8))
            for i in range(livre - 2):
                bits[i // 8] |= 1 << i % 8
            dados[mapa] = bits
            t = [0xFFFFFFF8, FIM] + [fat[g] for g in range(2, livre)]
            por(tab_em, struct.pack(f"<{len(t)}I", *t))
            boot = bytearray(12 * SETOR)
            boot[:11] = b"\xeb\x76\x90EXFAT   "
            struct.pack_into("<QIIIIII", boot, 72, setores, tab_em, tabela, inicio, grupos, raiz, 7)
            struct.pack_into("<HHBBBBB", boot, 104, 0x100, 0, 9, por_grupo.bit_length() - 1, 1, 0x80, 0xFF)
            for s in range(9):
                boot[s * SETOR + 510 : s * SETOR + 512] = b"\x55\xaa"
            boot[11 * SETOR :] = struct.pack("<I", _soma_do_boot(boot)) * 128
            por(0, boot)
            por(12, boot)
        assert livre - 2 <= grupos, "não cabe"
        for g, b in dados.items():
            por(inicio + (g - 2) * por_grupo, b)


def _soma_do_boot(b):
    soma = 0
    for i, x in enumerate(b[: 11 * SETOR]):
        if i not in (106, 107, 112):
            soma = _gira(soma, x)
    return soma


class Ruim(AssertionError):
    """O volume está errado."""


def _exige(certo, texto):
    if not certo:
        raise Ruim(texto)


def conferir(b, inteiro=True):
    """{caminho: bytes, ou None se é pasta}. Com `inteiro`, exige um volume sem nenhum defeito, como
    depois de desligar direito. Sem ele, aceita o que uma queda pode deixar para o conserto: grupos
    marcados que ninguém usa, cadeia maior que o arquivo, cadeia que termina em um grupo ainda
    livre, o aviso de volume em uso e um arquivo com dois nomes, no meio de uma troca de nome."""
    if b[3:11] == b"EXFAT   ":
        return _exfat(b, inteiro)
    _exige(b[82:90] == b"FAT32   ", "não é FAT32 nem exFAT")
    return _fat32(b, inteiro)


def _cadeia(fat, g, grupos, usados, nome, inteiro):
    v = []
    while True:
        _exige(2 <= g < grupos + 2, f"{nome}: grupo {g} não existe")
        _exige(g not in usados, f"{nome}: grupo {g} usado duas vezes")
        usados.add(g)
        v.append(g)
        g = fat(g)
        if g >= 0x0FFFFFF8 or g == 0 and not inteiro:
            return v


def _fat32(b, inteiro):
    tam, por_grupo, reservados, copias = struct.unpack_from("<HBHB", b, 11)
    setores, tabela = struct.unpack_from("<II", b, 32)
    raiz, info = struct.unpack_from("<IH", b, 44)
    _exige((tam, copias, b[510:512]) == (512, 2, b"\x55\xaa"), "setor de boot")
    _exige(setores * SETOR <= len(b), "volume maior que o disco")
    inicio = reservados + 2 * tabela
    grupos = (setores - inicio) // por_grupo
    t = struct.unpack_from(f"<{grupos + 2}I", b, reservados * SETOR)
    outra = struct.unpack_from(f"<{grupos + 2}I", b, (reservados + tabela) * SETOR)
    grupo = por_grupo * SETOR
    usados, achados, vistos = set(), {}, {}

    def conteudo(g):
        i = (inicio + (g - 2) * por_grupo) * SETOR
        return b[i : i + grupo]

    def cadeia(g, nome):
        if inteiro or g not in vistos:
            vistos[g] = _cadeia(lambda x: t[x] & 0x0FFFFFFF, g, grupos, usados, nome, inteiro)
        return vistos[g]

    def pasta(g, caminho, eu, pai):
        d = b"".join(map(conteudo, cadeia(g, caminho or "raiz")))
        partes, soma, nomes, fim = [], None, set(), False
        for i in range(0, len(d), 32):
            x = d[i : i + 32]
            if x[0] == 0:
                fim = True
            if fim:
                _exige(not inteiro or x[0] == 0, f"{caminho}: item depois do fim")
                continue
            if x[0] == 0xE5:
                _exige(not inteiro or not partes, f"{caminho}: pedaço de nome solto")
                partes = []
                continue
            if x[11] == 0x0F:
                n = x[0] & 0x1F
                if x[0] & 0x40:
                    _exige(not inteiro or not partes, f"{caminho}: pedaço de nome solto")
                    partes, soma, falta = [], x[13], n
                if partes is None or n != falta or x[13] != soma or n == 0:
                    _exige(not inteiro, f"{caminho}: nome comprido fora de ordem")
                    partes = []
                    continue
                falta -= 1
                partes.insert(0, x[1:11] + x[14:26] + x[28:32])
                continue
            if x[11] & 8:
                continue
            s = 0
            for y in x[:11]:
                s = ((s & 1) << 7 | s >> 1) + y & 0xFF
            curto = x[:8].decode("cp850").rstrip(), x[8:11].decode("cp850").rstrip()
            curto = (curto[0].lower() if x[12] & 8 else curto[0]), (curto[1].lower() if x[12] & 16 else curto[1])
            nome = ".".join(filter(None, curto))
            if partes:
                if falta == 0 and s == soma:
                    u = b"".join(partes)
                    nome = u.decode("utf-16-le").split("\0")[0]
                else:
                    _exige(not inteiro, f"{caminho}: nome comprido de outro item")
            partes = []
            alto, _, _, baixo, tamanho = struct.unpack_from("<HHHHI", x, 20)
            g = alto << 16 | baixo
            if nome in (".", ".."):
                if x[:2] in (b". ", b".."):
                    _exige(g == (eu if nome == "." else pai), f"{caminho}: {nome} aponta para {g}")
                    continue
            _exige(nome.upper() not in nomes, f"{caminho}: {nome} repetido")
            nomes |= {nome.upper(), x[:11]}
            c = f"{caminho}\\{nome}" if caminho else nome
            if x[11] & 0x10:
                _exige(tamanho == 0, f"{c}: pasta com tamanho")
                achados[c] = None
                pasta(g, c, g, eu)
            else:
                v = cadeia(g, c) if g else []
                precisa = -(-tamanho // grupo)
                _exige(len(v) == precisa or (not inteiro and len(v) > precisa), f"{c}: {len(v)} grupos para {tamanho} bytes")
                achados[c] = b"".join(map(conteudo, v))[:tamanho]
        _exige(fim or len(d) % grupo == 0, "pasta")

    pasta(raiz, "", 0, 0)
    if inteiro:
        _exige(t == outra, "as duas tabelas são diferentes")
        marcados = {i for i, x in enumerate(t[2:], 2) if x & 0x0FFFFFFF}
        _exige(marcados == usados, f"{len(marcados - usados)} grupos perdidos")
        _exige(t[1] >> 26 & 3 == 3, "volume marcado como em uso")
        livres = struct.unpack_from("<I", b, info * SETOR + 488)[0]
        _exige(livres in (FIM, grupos - len(usados)), f"contagem de livres {livres}, são {grupos - len(usados)}")
    return achados


def _exfat(b, inteiro):
    setores, tab_em, tabela, inicio, grupos, raiz = struct.unpack_from("<QIIIII", b, 72)
    situacao = struct.unpack_from("<H", b, 106)[0]
    por_grupo = 1 << b[109]
    grupo = por_grupo * SETOR
    _exige(b[108] == 9 and b[110] == 1 and b[510:512] == b"\x55\xaa", "setor de boot")
    _exige(setores * SETOR <= len(b), "volume maior que o disco")
    for de in (0, 12) if inteiro else (0,):
        soma = struct.pack("<I", _soma_do_boot(b[de * SETOR :][: 11 * SETOR])) * 128
        _exige(b[(de + 11) * SETOR :][:SETOR] == soma, "soma do setor de boot")
    t = struct.unpack_from(f"<{grupos + 2}I", b, tab_em * SETOR)
    usados, achados, especiais, vistos = set(), {}, {}, {}

    def conteudo(g):
        i = (inicio + (g - 2) * por_grupo) * SETOR
        return b[i : i + grupo]

    def ler(g, tamanho, seguidos, nome):
        n = -(-tamanho // grupo)
        if n == 0:
            _exige(g == 0, f"{nome}: vazio com grupo")
            return b""
        if not inteiro and (g, tamanho) in vistos:
            v = vistos[g, tamanho]
        elif seguidos:
            v = list(range(g, g + n))
            _exige(g >= 2 and g + n <= grupos + 2, f"{nome}: grupos fora do volume")
            _exige(not usados.intersection(v), f"{nome}: grupos usados duas vezes")
            usados.update(v)
        else:
            v = _cadeia(lambda x: t[x], g, grupos, usados, nome, inteiro)
            _exige(len(v) == n or (not inteiro and len(v) > n), f"{nome}: {len(v)} grupos para {tamanho} bytes")
        vistos[g, tamanho] = v
        return b"".join(map(conteudo, v[:n]))

    def pasta(d, caminho):
        nomes, i, fim = set(), 0, False
        while i < len(d):
            tipo = d[i]
            if tipo == 0:
                fim = True
            if fim or tipo < 0x80:
                _exige(not fim or not inteiro or tipo == 0, f"{caminho}: item depois do fim")
                i += 32
                continue
            if tipo in (0x81, 0x82, 0x83):
                _exige(not caminho and tipo not in especiais, f"item {tipo:#x} fora de lugar")
                especiais[tipo] = d[i : i + 32]
                i += 32
                continue
            _exige(tipo == 0x85, f"{caminho}: item {tipo:#x}")
            n = d[i + 1] + 1
            x = d[i : i + n * 32]
            soma = 0
            for k, y in enumerate(x):
                if k not in (2, 3):
                    soma = _gira16(soma, y)
            certo = n >= 3 and len(x) == n * 32 and x[32] == 0xC0 and struct.unpack_from("<H", x, 2)[0] == soma
            if not certo:
                _exige(not inteiro, f"{caminho}: conjunto de itens com soma errada")
                i += 32
                while i < len(d) and d[i] in (0xC0, 0xC1):
                    i += 32
                continue
            i += n * 32
            letras, dispersao = x[35], struct.unpack_from("<H", x, 36)[0]
            valido, g, tamanho = struct.unpack_from("<Q4xIQ", x, 40)
            u = b"".join(x[k + 2 : k + 32] for k in range(64, n * 32, 32) if x[k] == 0xC1)
            nome = u[: letras * 2].decode("utf-16-le")
            _exige(len(nome) == letras and n == 2 + -(-letras // 15), f"{caminho}: nome {nome!r}")
            h = 0
            for y in "".join(c.upper() if len(c.upper()) == 1 else c for c in nome).encode("utf-16-le"):
                h = _gira16(h, y)
            c = f"{caminho}\\{nome}" if caminho else nome
            _exige(h == dispersao, f"{c}: dispersão do nome")
            _exige(nome.upper() not in nomes, f"{c}: repetido")
            nomes.add(nome.upper())
            _exige(valido <= tamanho, f"{c}: {valido} bytes válidos de {tamanho}")
            r = ler(g, tamanho, x[33] & 2, c)
            if struct.unpack_from("<H", x, 4)[0] & 0x10:
                _exige(valido == tamanho > 0 and tamanho % grupo == 0, f"{c}: tamanho da pasta")
                achados[c] = None
                pasta(r, c)
            else:
                achados[c] = (r[:valido]).ljust(tamanho, b"\0")

    pasta(b"".join(map(conteudo, _cadeia(lambda x: t[x], raiz, grupos, usados, "raiz", inteiro))), "")
    mapa = ler(*struct.unpack_from("<IQ", especiais[0x81], 20), False, "mapa")
    letras = ler(*struct.unpack_from("<IQ", especiais[0x82], 20), False, "letras")
    if inteiro:
        soma = 0
        for y in letras[: struct.unpack_from("<Q", especiais[0x82], 24)[0]]:
            soma = _gira(soma, y)
        _exige(struct.unpack_from("<I", especiais[0x82], 4)[0] == soma, "soma da tabela de letras")
        marcados = {i + 2 for i in range(grupos) if mapa[i // 8] >> i % 8 & 1}
        _exige(marcados == usados, f"{len(marcados - usados)} grupos perdidos, {len(usados - marcados)} sem marca")
        _exige(situacao & 2 == 0, "volume marcado como em uso")
    return achados


if __name__ == "__main__":
    sys.stdout.reconfigure(encoding="utf-8")
    if len(sys.argv) != 3 or sys.argv[1] != "conferir":
        raise SystemExit(__doc__)
    with open(sys.argv[2], "rb") as arquivo:
        for caminho, x in sorted(conferir(arquivo.read()).items()):
            print("pasta" if x is None else len(x), caminho)
    print("VOLUME CERTO")
