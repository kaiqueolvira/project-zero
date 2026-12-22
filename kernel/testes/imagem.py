"""Cria uma imagem de disco FAT16 em arquivo. Nunca abre disco nem partição de verdade."""

import struct

SETOR = 512
POR_GRUPO = 4
SETORES = 32 * 1024 * 1024 // SETOR
SETORES_FAT = 64
ITENS_RAIZ = 512


def _nome_curto(nome):
    base, _, ext = nome.upper().partition(".")
    if not (1 <= len(base) <= 8 and len(ext) <= 3 and (base + ext).isalnum()):
        raise ValueError(f"nome fora do formato 8.3: {nome}")
    return base.ljust(8).encode() + ext.ljust(3).encode()


def criar(destino, arquivos):
    """`arquivos`: {"pasta/nome.ext": bytes}. Grava a imagem em `destino`."""
    inicio_raiz = 1 + 2 * SETORES_FAT
    inicio_dados = inicio_raiz + ITENS_RAIZ * 32 // SETOR
    tamanho_grupo = POR_GRUPO * SETOR
    grupos = (SETORES - inicio_dados) // POR_GRUPO
    assert 4085 <= grupos < 65525 and (grupos + 2) * 2 <= SETORES_FAT * SETOR
    fat = [0xFFF8, 0xFFFF]
    dados = bytearray()

    def guardar(b):
        if not b:
            return 0
        n = -(-len(b) // tamanho_grupo)
        primeiro = len(fat)
        if primeiro + n > grupos + 2:
            raise ValueError("os arquivos não cabem na imagem")
        fat.extend(range(primeiro + 1, primeiro + n))
        fat.append(0xFFFF)
        dados.extend(b.ljust(n * tamanho_grupo, b"\0"))
        return primeiro

    def item(nome, atributo, grupo, tamanho):
        return struct.pack("<11sB8xHHHHI", nome, atributo, 0, 0, 0x21, grupo, tamanho)

    arvore = {}
    for caminho, b in arquivos.items():
        *pastas, nome = caminho.split("/")
        no = arvore
        for p in pastas:
            no = no.setdefault(p, {})
        no[nome] = b

    def pasta(no, pai):
        # Reserva o lugar antes dos filhos, que precisam do número desta pasta.
        quantos = len(no) + 2
        eu = guardar(b"\0" * max(1, quantos * 32))
        itens = [item(b".".ljust(11), 0x10, eu, 0), item(b"..".ljust(11), 0x10, pai, 0)]
        itens += conteudo(no, eu)
        b = b"".join(itens)
        p = (eu - 2) * tamanho_grupo
        dados[p : p + len(b)] = b
        return eu

    def conteudo(no, eu):
        saida = []
        for nome, x in no.items():
            if isinstance(x, dict):
                saida.append(item(_nome_curto(nome), 0x10, pasta(x, eu), 0))
            else:
                saida.append(item(_nome_curto(nome), 0x20, guardar(x), len(x)))
        return saida

    raiz = b"".join(conteudo(arvore, 0))
    assert len(raiz) <= ITENS_RAIZ * 32
    boot = struct.pack(
        "<3s8sHBHBHHBHHHIIBBBI11s8s",
        b"\xeb\x3c\x90", b"BASCULA ", SETOR, POR_GRUPO, 1, 2, ITENS_RAIZ, 0, 0xF8, SETORES_FAT,
        63, 255, 0, SETORES, 0x80, 0, 0x29, 0x20261222, b"BASCULANTE ", b"FAT16   ",
    ).ljust(510, b"\0") + b"\x55\xaa"
    tabela = struct.pack(f"<{len(fat)}H", *fat).ljust(SETORES_FAT * SETOR, b"\0")
    with open(destino, "wb") as f:
        f.write(boot + tabela + tabela + raiz.ljust(ITENS_RAIZ * 32, b"\0") + dados)
        f.truncate(SETORES * SETOR)
