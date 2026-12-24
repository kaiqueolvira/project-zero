"""Lê o relatório de uma falha do kernel (`despejo.dmp`) e mostra o que aconteceu.

Uso: python testes/despejo.py despejo.dmp [kernel.elf]
"""

import re
import struct
import sys
from datetime import datetime, timezone
from pathlib import Path

TIPOS = {
    1: "nasceu processo", 2: "acabou processo", 3: "nasceu thread", 4: "acabou thread",
    5: "falha de programa", 6: "falha do kernel", 7: "falha de disco", 8: "nota", 9: "troca de thread", 10: "chamada",
}
NOMES = "rax rcx rdx rbx rsp rbp rsi rdi r8 r9 r10 r11 r12 r13 r14 r15".split()


def ler(b):
    marca, versao, n, indice, _, hora, _ = struct.unpack_from("<4sIIIIIQ", b)
    assert marca == b"MDMP" and versao & 0xFFFF == 0xA793, "não é um relatório de falha"
    partes = {}
    for i in range(n):
        tipo, tamanho, onde = struct.unpack_from("<III", b, indice + i * 12)
        assert onde + tamanho <= len(b), "relatório cortado"
        partes[tipo] = b[onde : onde + tamanho]
    e = partes[6]
    thread, _, codigo, _, _, endereco, quantos = struct.unpack_from("<IIIIQQI", e)
    tamanho, onde = struct.unpack_from("<II", e, 160)
    c = b[onde : onde + tamanho]
    regs = dict(zip(NOMES, struct.unpack_from("<16Q", c, 0x78)))
    regs["rip"] = struct.unpack_from("<Q", c, 0xF8)[0]
    inicio, bytes_, onde = struct.unpack_from("<QII", partes[5], 4)
    return {
        "hora": hora, "thread": thread, "codigo": codigo, "endereco": endereco,
        "acesso": struct.unpack_from("<QQ", e, 40) if quantos == 2 else None,
        "registradores": regs, "pilha": (inicio, b[onde : onde + bytes_]),
        "texto": partes[11].decode("utf-16-le").rstrip("\0"),
        "eventos": [struct.unpack_from("<QHHIQQ", partes[0x10001], i) for i in range(0, len(partes[0x10001]), 32)],
    }


def funcoes(elf):
    """Funções do kernel, em ordem: (endereço, tamanho, nome)."""
    onde, = struct.unpack_from("<Q", elf, 0x28)
    tamanho, quantas = struct.unpack_from("<HH", elf, 0x3A)
    secoes = [struct.unpack_from("<IIQQQQIIQQ", elf, onde + i * tamanho) for i in range(quantas)]
    achadas = []
    for s in secoes:
        if s[1] != 2:
            continue
        nomes = secoes[s[6]][4]
        for i in range(s[4], s[4] + s[5], 24):
            nome, info, _, _, valor, n = struct.unpack_from("<IBBHQQ", elf, i)
            if info & 15 == 2 and valor:
                fim = elf.index(b"\0", nomes + nome)
                achadas.append((valor, n, legivel(elf[nomes + nome : fim].decode())))
    return sorted(achadas)


def legivel(nome):
    """O nome da função sem os enfeites do compilador."""
    if nome.startswith("_ZN"):
        partes, i = [], 3
        while m := re.match(r"(\d+)", nome[i:]):
            i += len(m[1])
            partes.append(nome[i : i + int(m[1])])
            i += int(m[1])
        return "::".join(p for p in partes if not re.fullmatch(r"h[0-9a-f]{16}", p))
    if nome.startswith("_R"):
        # Só os nomes; tipos e números que separam versões ficam de fora.
        partes, i = [], 2
        while i < len(nome):
            if m := re.match(r"(\d+)_?", nome[i:]):
                i += len(m[0])
                partes.append(nome[i : i + int(m[1])])
                i += int(m[1])
            elif nome[i] in "sB" and "_" in nome[i:]:
                i = nome.index("_", i) + 1
            else:
                i += 1
        return "::".join(p for p in partes if p) or nome
    return nome


def onde_fica(fs, e):
    for inicio, n, nome in reversed(fs):
        if inicio <= e:
            # Trechos em linguagem de máquina não dizem o tamanho.
            return f"{nome}+{e - inicio:#x}" if n == 0 or e < inicio + n else "?"
    return "?"


def caminho(d, fs):
    """Por onde o kernel passou, do mais recente ao mais antigo."""
    es = [int(e, 16) for e in re.findall(r"veio de (0x[0-9a-f]+)", d["texto"])]
    # Um endereço de volta é o da instrução seguinte à chamada, que pode já ser de outra função.
    return [(e, onde_fica(fs, e - (i > 0))) for i, e in enumerate(es)]


def mostrar(d, fs=()):
    print("Falha do kernel em", datetime.fromtimestamp(d["hora"], timezone.utc).strftime("%d/%m/%Y %H:%M:%S"))
    print(f"código {d['codigo']:#010x}, thread {d['thread']}, em {d['endereco']:#x} {onde_fica(fs, d['endereco'])}")
    if d["acesso"]:
        print({0: "lendo", 1: "gravando", 8: "executando"}[d["acesso"][0]], f"{d['acesso'][1]:#x}")
    for i, (n, v) in enumerate(d["registradores"].items()):
        print(f"{n:>4} {v:016x}", end="\n" if i % 4 == 3 else " ")
    print("\n\nCaminho:")
    for e, nome in caminho(d, fs):
        print(f"  {e:#x} {nome}")
    print("\nÚltimos acontecimentos:")
    for hora, tipo, cpu, processo, a, b in d["eventos"][-20:]:
        print(f"  {hora / 1e7:10.3f} s  cpu {cpu}  processo {processo:<4} {TIPOS.get(tipo, tipo)}: {a:#x} {b:#x}")
    print("\nMensagens:\n" + d["texto"])


if __name__ == "__main__":
    sys.stdout.reconfigure(encoding="utf-8")
    fs = funcoes(Path(sys.argv[2]).read_bytes()) if len(sys.argv) > 2 else ()
    mostrar(ler(Path(sys.argv[1]).read_bytes()), fs)
