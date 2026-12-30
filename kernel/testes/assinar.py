"""Chaves e assinaturas do boot (spec B03), com o `openssl` fazendo só as contas de RSA.

Uso:
  python assinar.py chaves <pasta nova>             cria as duas chaves
  python assinar.py efi <pasta das chaves> <entrada.efi> <saída.efi>
  python assinar.py arquivo <pasta das chaves> <caminho no boot> <arquivo> <saída.sig>
  python assinar.py amostra <saída>                 amostra para o teste de `comum`

As chaves particulares ficam na pasta criada. Quem as tiver assina no lugar do dono.

Fontes: "Windows Authenticode Portable Executable Signature Format", RFC 2315 (PKCS#7) e UEFI
2.10, seções 8.2 e 32.4.
"""

import hashlib
import os
import shutil
import struct
import subprocess
import sys
import tempfile
from pathlib import Path


def openssl(*a, entrada=None):
    onde = shutil.which("openssl") or r"C:\Program Files\Git\mingw64\bin\openssl.exe"
    r = subprocess.run([onde, *map(str, a)], input=entrada, stdout=subprocess.PIPE, stderr=subprocess.PIPE)
    if r.returncode:
        raise RuntimeError(r.stderr.decode(errors="replace"))
    return r.stdout


def criar_chaves(pasta):
    """`firmware`: vai para o firmware e assina o boot. `boot`: vai dentro do boot e assina o resto."""
    pasta = Path(pasta)
    pasta.mkdir(parents=True)
    # O Git Bash trocaria a barra do nome; assim, sem casca no meio, ela chega inteira.
    cfg = pasta / "openssl.cnf"
    cfg.write_text("[req]\ndistinguished_name=n\nprompt=no\n[n]\nCN=Basculante, chave do dono\n", encoding="utf8")
    openssl("req", "-config", cfg, "-utf8", "-x509", "-newkey", "rsa:2048", "-nodes", "-sha256", "-days", 3650,
            "-keyout", pasta / "firmware.pem", "-out", pasta / "firmware.crt")
    (pasta / "firmware.der").write_bytes(openssl("x509", "-in", pasta / "firmware.crt", "-outform", "DER"))
    openssl("genrsa", "-out", pasta / "boot.pem", 2048)
    modulo = openssl("rsa", "-in", pasta / "boot.pem", "-noout", "-modulus").decode().strip()
    (pasta / "boot.bin").write_bytes(bytes.fromhex(modulo.removeprefix("Modulus=")).rjust(256, b"\0"))


def rsa(chave, dados):
    return openssl("dgst", "-sha256", "-sign", chave, entrada=dados)


def assinar_arquivo(pasta, caminho, dados):
    c = caminho.lower().replace("/", "\\").encode()
    return rsa(Path(pasta) / "boot.pem", b"Basculante boot 1\0" + c + b"\0" + dados)


# --- DER ---

def tlv(marca, *partes):
    b = b"".join(partes)
    if len(b) < 128:
        return bytes([marca, len(b)]) + b
    n = len(b).to_bytes(-(-len(b).bit_length() // 8), "big")
    return bytes([marca, 0x80 | len(n)]) + n + b


def oid(texto):
    a, b, *resto = map(int, texto.split("."))
    r = [a * 40 + b]
    for n in resto:
        g = [n & 127]
        while n := n >> 7:
            g.insert(0, n & 127 | 128)
        r += g
    return tlv(6, bytes(r))


def ler_tlv(b, p=0):
    """(marca, começo do conteúdo, fim)."""
    n, q = b[p + 1], p + 2
    if n & 128:
        k = n & 127
        n, q = int.from_bytes(b[q : q + k], "big"), q + k
    return b[p], q, q + n


SHA256 = tlv(0x30, oid("2.16.840.1.101.3.4.2.1"), b"\5\0")


def emissor_e_numero(certificado):
    _, p, _ = ler_tlv(certificado)
    _, p, _ = ler_tlv(certificado, p)
    if certificado[p] == 0xA0:
        p = ler_tlv(certificado, p)[2]
    numero = certificado[p : ler_tlv(certificado, p)[2]]
    p += len(numero)
    p = ler_tlv(certificado, p)[2]
    return certificado[p : ler_tlv(certificado, p)[2]], numero


# --- programa EFI ---

def assinar_efi(pasta, b):
    b = bytearray(b)
    b += bytes(-len(b) % 8)
    pe = struct.unpack_from("<I", b, 0x3C)[0]
    assert b[pe : pe + 4] == b"PE\0\0" and struct.unpack_from("<H", b, pe + 24)[0] == 0x20B
    soma, tabela = pe + 24 + 64, pe + 24 + 112 + 4 * 8
    assert b[tabela : tabela + 8] == bytes(8), "já está assinado"
    # Fora do resumo ficam a soma de conferência e o lugar da assinatura.
    resumo = hashlib.sha256(b[:soma] + b[soma + 4 : tabela] + b[tabela + 8 :]).digest()
    imagem = tlv(0x30, tlv(3, b"\0"), tlv(0xA0, tlv(0xA2, tlv(0x80, "<<<Obsolete>>>".encode("utf-16-be")))))
    conteudo = tlv(0x30, tlv(0x30, oid("1.3.6.1.4.1.311.2.1.15"), imagem), tlv(0x30, SHA256, tlv(4, resumo)))
    # O resumo é só do que está dentro da sequência.
    _, dentro, _ = ler_tlv(conteudo)
    tipo = oid("1.3.6.1.4.1.311.2.1.4")
    itens = sorted([
        tlv(0x30, oid("1.2.840.113549.1.9.3"), tlv(0x31, tipo)),
        tlv(0x30, oid("1.2.840.113549.1.9.4"), tlv(0x31, tlv(4, hashlib.sha256(conteudo[dentro:]).digest()))),
    ])
    pasta = Path(pasta)
    certificado = (pasta / "firmware.der").read_bytes()
    assinatura = rsa(pasta / "firmware.pem", tlv(0x31, *itens))
    quem = tlv(
        0x30, tlv(2, b"\1"), tlv(0x30, *emissor_e_numero(certificado)), SHA256, tlv(0xA0, *itens),
        tlv(0x30, oid("1.2.840.113549.1.1.1"), b"\5\0"), tlv(4, assinatura),
    )
    dados = tlv(0x30, tlv(2, b"\1"), tlv(0x31, SHA256), tlv(0x30, tipo, tlv(0xA0, conteudo)), tlv(0xA0, certificado), tlv(0x31, quem))
    p7 = tlv(0x30, oid("1.2.840.113549.1.7.2"), tlv(0xA0, dados))
    p7 += bytes(-len(p7) % 8)
    struct.pack_into("<II", b, tabela, len(b), len(p7) + 8)
    return bytes(b) + struct.pack("<IHH", len(p7) + 8, 0x200, 2) + p7


# --- variáveis do firmware ---

DONO = bytes(range(16))
X509 = struct.pack("<IHH", 0xA5C059A1, 0x94E4, 0x4AA7) + bytes.fromhex("87b5ab155c2bf072")
PKCS7 = struct.pack("<IHH", 0x4AAFD29D, 0x68DF, 0x49EE) + bytes.fromhex("8aa9347d375665a7")


def variavel(pasta):
    """O valor de PK, KEK e db, com o cabeçalho de hora e nenhuma assinatura: no modo de
    configuração o firmware ainda não tem com o que a conferir."""
    certificado = (Path(pasta) / "firmware.der").read_bytes()
    lista = X509 + struct.pack("<III", 28 + 16 + len(certificado), 0, 16 + len(certificado)) + DONO + certificado
    hora = struct.pack("<HBBBBBxIhBx", 2026, 1, 1, 0, 0, 0, 0, 0, 0)
    vazia = tlv(0x30, tlv(2, b"\1"), tlv(0x31), tlv(0x30, oid("1.2.840.113549.1.7.1")), tlv(0x31))
    return hora + struct.pack("<IHH", 24 + len(vazia), 0x200, 0x0EF1) + PKCS7 + vazia + lista


def principal(a):
    if a[:1] == ["chaves"] and len(a) == 2:
        criar_chaves(a[1])
    elif a[:1] == ["efi"] and len(a) == 4:
        Path(a[3]).write_bytes(assinar_efi(a[1], Path(a[2]).read_bytes()))
    elif a[:1] == ["arquivo"] and len(a) == 5:
        Path(a[4]).write_bytes(assinar_arquivo(a[1], a[2], Path(a[3]).read_bytes()))
    elif a[:1] == ["amostra"] and len(a) == 2:
        with tempfile.TemporaryDirectory() as t:
            criar_chaves(Path(t) / "c")
            dados = b"um kernel de mentira\n" * 20
            s = assinar_arquivo(Path(t) / "c", "\\bascula\\kernel.elf", dados)
            Path(a[1]).write_bytes((Path(t) / "c/boot.bin").read_bytes() + s + dados)
    else:
        raise SystemExit(__doc__)


if __name__ == "__main__":
    os.environ.setdefault("MSYS_NO_PATHCONV", "1")
    principal(sys.argv[1:])
