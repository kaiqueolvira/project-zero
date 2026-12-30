"""Um computador Linux do outro lado do fio, em uma rede só dele, que some com o programa.

Uso, como root: unshare -n python3 linux.py <perda em %> <semente>
Os quadros entram e saem pela entrada e saída padrão, com 4 bytes de tamanho antes de cada um.
O TCP, o UDP, o ICMP e a descoberta de vizinhos são do núcleo do Linux; aqui ficam só o DHCP, o
anúncio de roteador, os nomes e o conteúdo das conversas. Os recados vão na saída de erros.
"""

import fcntl
import os
import random
import socket
import struct
import subprocess
import sys
import threading
import time

PERDA, SORTE = float(sys.argv[1]), random.Random(int(sys.argv[2]))
MEU, DELE, MEU6 = "10.77.0.1", "10.77.0.50", "fd77::1"


def recado(*a):
    print(*a, file=sys.stderr, flush=True)


def dado(i, n):
    return bytes((((k * 31) >> 3) ^ (k >> 11)) & 255 for k in range(i, i + n))


def ler(n):
    b = b""
    while len(b) < n:
        p = os.read(0, n - len(b))
        if not p:
            os._exit(0)
        b += p
    return b


def servir(familia, tipo, porta, f):
    s = socket.socket(familia, tipo)
    if familia == socket.AF_INET6:
        s.setsockopt(socket.IPPROTO_IPV6, socket.IPV6_V6ONLY, 1)
    if tipo == socket.SOCK_STREAM:
        s.setsockopt(socket.SOL_SOCKET, socket.SO_REUSEADDR, 1)
    s.bind(("::" if familia == socket.AF_INET6 else "0.0.0.0", porta))

    def rodar():
        if tipo == socket.SOCK_STREAM:
            s.listen(16)
            while True:
                threading.Thread(target=f, args=(s.accept()[0],), daemon=True).start()
        while True:
            b, de = s.recvfrom(65535)
            f(s, b, de)

    threading.Thread(target=rodar, daemon=True).start()
    return s


def devolver(c):
    while b := c.recv(65536):
        c.sendall(b)
    c.shutdown(socket.SHUT_WR)


def dhcp(s, b, _):
    tipo = b[b.index(b"\x63\x82\x53\x63") + 6]
    r = bytearray(b[:240])
    r[0] = 2
    r[16:20] = socket.inet_aton(DELE)
    eu = socket.inet_aton(MEU)
    r += bytes([53, 1, 2 if tipo == 1 else 5, 54, 4]) + eu + bytes([51, 4]) + struct.pack(">I", 3600)
    r += bytes([1, 4, 255, 255, 255, 0, 3, 4]) + eu + bytes([6, 4]) + eu + b"\xff"
    s.sendto(r, ("255.255.255.255", 68))


def nomes(b, por_tcp):
    p, partes = 12, []
    while b[p]:
        partes.append(b[p + 1 : p + 1 + b[p]].decode())
        p += 1 + b[p]
    nome, tipo = ".".join(partes), struct.unpack_from(">H", b, p + 1)[0]
    marcas, r = 0x8580, []

    def item(dono, tipo, dados):
        return dono + struct.pack(">HHIH", tipo, 1, 60, len(dados)) + dados

    ip = {1: socket.inet_aton(MEU), 28: socket.inet_pton(socket.AF_INET6, MEU6)}
    if nome == "site.prova":
        r = [item(b"\xc0\x0c", 5, b"\4real\xc0\x11"), item(b"\4real\5prova\0", tipo, ip[tipo])]
    elif nome == "grande.prova":
        r = [item(b"\xc0\x0c", 1, bytes([10, 77, 1, i])) for i in range(120)] if tipo == 1 else []
    elif nome != "vazio.prova":
        marcas |= 3
    dono = [] if r else [item(b"\xc0\x0c", 6, b"\0\0" + struct.pack(">5I", 1, 1, 1, 1, 30))]
    corpo = b"".join(r + dono)
    if not por_tcp and len(corpo) > 1000:
        marcas, corpo, r = marcas | 0x200, b"", []
        recado("nomes: resposta cortada")
    return b[:2] + struct.pack(">HHHHH", marcas, 1, len(r), len(dono) if corpo else 0, 0) + b[12 : p + 5] + corpo


def nomes_por_tcp(c):
    n = struct.unpack(">H", c.recv(2, socket.MSG_WAITALL))[0]
    r = nomes(c.recv(n, socket.MSG_WAITALL), True)
    recado("nomes: perguntado por TCP")
    c.sendall(struct.pack(">H", len(r)) + r)
    c.close()


def anunciar():
    s = socket.socket(socket.AF_INET6, socket.SOCK_RAW, socket.IPPROTO_ICMPV6)
    s.setsockopt(socket.IPPROTO_IPV6, socket.IPV6_MULTICAST_HOPS, 255)
    rede = socket.inet_pton(socket.AF_INET6, "fd77::")
    b = struct.pack(">BBHBBHII", 134, 0, 0, 64, 0, 1800, 0, 0)
    b += struct.pack(">BBBBIII", 3, 4, 64, 0xC0, 86400, 14400, 0) + rede
    while True:
        try:
            s.sendto(b, ("ff02::1", 0, 0, socket.if_nametoindex("fio")))
        except OSError:
            pass
        time.sleep(0.5)


def mandar_e_conferir(familia, ip, n):
    c = socket.socket(familia, socket.SOCK_STREAM)
    c.settimeout(100)
    c.connect((ip, 7000))
    b = dado(n, n)

    def ida():
        c.sendall(b)
        c.shutdown(socket.SHUT_WR)

    t = threading.Thread(target=ida)
    t.start()
    volta = bytearray()
    while p := c.recv(65536):
        volta += p
    t.join()
    assert volta == b, f"{len(volta)} de {n} bytes, ou diferentes"
    c.close()


def ligar_nele():
    """O programa diz quando está escutando, por uma linha no arquivo que o teste cria."""
    vizinhos = subprocess.run(["ip", "-6", "neigh"], capture_output=True, text=True).stdout.split()
    ip6 = next(x for x in vizinhos if x.startswith("fd77::") and x != MEU6)
    falhas = []

    def um(familia, ip, n):
        try:
            mandar_e_conferir(familia, ip, n)
        except BaseException as e:
            falhas.append(f"{ip}: {e!r}")

    casos = [(f, ip, n) for f, ip in [(socket.AF_INET, DELE), (socket.AF_INET6, ip6)] for n in (1, 70_000, 300_000)]
    ts = [threading.Thread(target=um, args=c) for c in casos]
    [t.start() for t in ts]
    [t.join() for t in ts]
    recado("linux: 6 conversas certas" if not falhas else f"linux: FALHOU {falhas}")
    for ip in (DELE, ip6):
        r = subprocess.run(["ping", "-c", "10", "-i", "0.1", "-W", "1", "-s", "3000", ip], capture_output=True, text=True)
        recado("linux: eco", next((x for x in r.stdout.splitlines() if "received" in x), r.stderr))


def principal():
    tap = os.open("/dev/net/tun", os.O_RDWR)
    fcntl.ioctl(tap, 0x400454CA, struct.pack("16sH", b"fio", 0x1002))
    comandos = [
        "ip link set lo up", "ip link set fio address 02:77:00:00:00:01 up",
        f"ip addr add {MEU}/24 dev fio", f"ip -6 addr add {MEU6}/64 dev fio nodad",
    ]
    if PERDA:
        # Perde, repete, atrasa e troca a ordem do que vai do Linux para o kernel.
        comandos.append(f"tc qdisc add dev fio root netem delay 5ms 3ms loss {PERDA}% duplicate 1% limit 5000")
    for c in comandos:
        subprocess.run(c.split(), check=True)
    for f in (socket.AF_INET, socket.AF_INET6):
        servir(f, socket.SOCK_STREAM, 7000, devolver)
    servir(socket.AF_INET, socket.SOCK_STREAM, 53, nomes_por_tcp)
    servir(socket.AF_INET, socket.SOCK_DGRAM, 53, lambda s, b, de: s.sendto(nomes(b, False), de))
    s = servir(socket.AF_INET, socket.SOCK_DGRAM, 67, dhcp)
    s.setsockopt(socket.SOL_SOCKET, socket.SO_BROADCAST, 1)
    s.setsockopt(socket.SOL_SOCKET, socket.SO_BINDTODEVICE, b"fio")
    threading.Thread(target=anunciar, daemon=True).start()

    def sair():
        while True:
            b = os.read(tap, 65535)
            b = struct.pack(">I", len(b)) + b
            while b:
                b = b[os.write(1, b) :]

    threading.Thread(target=sair, daemon=True).start()
    recado("linux: pronto")
    while True:
        n = struct.unpack(">I", ler(4))[0]
        if n == 0:
            # Recado do teste: já pode ligar.
            threading.Thread(target=ligar_nele, daemon=True).start()
            continue
        b = ler(n)
        if SORTE.random() * 100 >= PERDA:
            os.write(tap, b)


principal()
