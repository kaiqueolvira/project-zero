"""Liga o QEMU com limite de tempo, lê a porta serial e conversa pelo canal de controle (QMP)."""

import json
import os
import queue
import shutil
import subprocess
import threading
import time
from pathlib import Path

import imagem

# Saídas do `isa-debug-exit`: (valor << 1) | 1.
CERTO, ERRADO = 0x21, 0x23

# Multiplica todos os limites de tempo, para computadores muito ocupados.
FOLGA = float(os.environ.get("BASCULANTE_FOLGA", "1"))

# Com BASCULANTE_HARDWARE=1, usa o processador de verdade, pelo recurso de virtualização do Windows.
HARDWARE = os.environ.get("BASCULANTE_HARDWARE") == "1"
ACELERACAO = (
    ["-accel", "whpx,kernel-irqchip=off", "-cpu", "max"]
    if HARDWARE
    else ["-accel", "tcg", "-cpu", "qemu64,+smep,+smap"]
)


def achar_qemu():
    lugares = [os.environ.get("QEMU"), shutil.which("qemu-system-x86_64")]
    lugares += [r"C:\Program Files\qemu\qemu-system-x86_64.exe"]
    lugares += [str(Path.home() / r"scoop\apps\qemu\current\qemu-system-x86_64.exe")]
    for x in lugares:
        if x and Path(x).is_file():
            return Path(x)
    raise SystemExit("ERRO: QEMU não encontrado. Instale-o ou defina a variável QEMU.")


def achar_firmware(qemu):
    pastas = [qemu.parent / "share", qemu.parent.parent / "share" / "qemu"]
    pastas += [qemu.resolve().parent / "share"]
    for p in pastas:
        if (p / "edk2-x86_64-code.fd").is_file():
            return p / "edk2-x86_64-code.fd"
    raise SystemExit("ERRO: firmware UEFI (edk2-x86_64-code.fd) não encontrado junto do QEMU.")


class Maquina:
    def __init__(self, pasta, arquivos, extras=(), memoria=128, boot_grava=False, seguro=False):
        """Sem `arquivos`, liga de novo com o disco que já está na pasta. Com `boot_grava`, o que a
        máquina gravar no disco de boot fica no arquivo."""
        self.pasta = Path(pasta)
        self.serial = self.pasta / "serial.txt"
        qemu = achar_qemu()
        if arquivos is not None:
            imagem.criar(self.pasta / "boot.img", arquivos)
        # Caminhos relativos à pasta de trabalho evitam vírgulas e espaços nas opções.
        firmware = achar_firmware(qemu)
        guarda = []
        if seguro:
            # O firmware com Secure Boot, que guarda as chaves em um arquivo desta pasta.
            firmware = firmware.with_name("edk2-x86_64-secure-code.fd")
            if not (self.pasta / "vars.fd").exists():
                (self.pasta / "vars.fd").write_bytes(b"\xff" * ((4 << 20) - firmware.stat().st_size))
            guarda = [
                "-machine", "smm=on", "-global", "driver=cfi.pflash01,property=secure,value=on",
                "-drive", "if=pflash,format=raw,unit=1,file=vars.fd",
            ]
        shutil.copyfile(firmware, self.pasta / "code.fd")
        comando = [
            str(qemu), "-machine", "q35", *ACELERACAO, "-m", str(memoria), "-smp", "4",
            "-display", "none", "-no-reboot", "-nic", "none",
            "-serial", "file:serial.txt", "-qmp", "stdio",
            "-device", "isa-debug-exit,iobase=0xf4,iosize=0x04",
            # Sem arquivo de variáveis, o firmware as guarda só na memória.
            "-drive", "if=pflash,format=raw,unit=0,readonly=on,file=code.fd",
            "-drive", f"format=raw,file=boot.img,snapshot={'off' if boot_grava else 'on'}",
            *guarda, *extras,
        ]
        self.erros = open(self.pasta / "qemu.txt", "wb")
        self.processo = subprocess.Popen(
            comando, cwd=self.pasta, stdin=subprocess.PIPE, stdout=subprocess.PIPE,
            stderr=self.erros,
        )
        self.respostas = queue.Queue()
        self.avisos = []
        threading.Thread(target=self._ouvir, daemon=True).start()
        try:
            # A primeira abertura pode ser lenta: o antivírus confere o QEMU inteiro.
            self.controle("qmp_capabilities", _limite=90)
        except BaseException:
            self.__exit__()
            raise

    def __enter__(self):
        return self

    def __exit__(self, *_):
        # Só encerra o processo criado aqui.
        if self.processo.poll() is None:
            self.processo.kill()
        self.processo.wait()
        self.erros.close()

    def _ouvir(self):
        for linha in self.processo.stdout:
            try:
                m = json.loads(linha)
            except ValueError:
                continue
            if "return" in m or "error" in m:
                self.respostas.put(m)
            elif "event" in m:
                self.avisos.append(m)
        self.respostas.put(None)

    def controle(self, comando, _limite=20, **argumentos):
        pedido = {"execute": comando}
        if argumentos:
            pedido["arguments"] = argumentos
        try:
            self.processo.stdin.write(json.dumps(pedido).encode() + b"\n")
            self.processo.stdin.flush()
            r = self.respostas.get(timeout=_limite * FOLGA)
        except (OSError, queue.Empty):
            r = None
        if r is None:
            raise AssertionError(f"o QEMU não respondeu a {comando}: {self.diagnostico()}")
        if "error" in r:
            raise AssertionError(f"{comando}: {r['error']}")
        return r["return"]

    def diagnostico(self):
        return (self.pasta / "qemu.txt").read_text(errors="replace")[-500:]

    def texto(self):
        try:
            return self.serial.read_bytes().decode("utf-8", "replace").replace("\r", "")
        except FileNotFoundError:
            return ""

    def esperar_texto(self, trecho, limite=60):
        self.esperar_condicao(lambda t: trecho in t, repr(trecho), limite)

    def esperar_condicao(self, certo, nome, limite=60):
        fim = time.monotonic() + limite * FOLGA
        while time.monotonic() < fim and self.processo.poll() is None:
            if certo(self.texto()):
                return
            time.sleep(0.05)
        if not certo(self.texto()):
            raise AssertionError(f"não apareceu {nome} em {limite * FOLGA:.0f} s. {self.diagnostico()}")

    def esperar_fim(self, limite=60):
        try:
            return self.processo.wait(limite * FOLGA)
        except subprocess.TimeoutExpired:
            raise AssertionError(f"a máquina não terminou em {limite * FOLGA:.0f} s") from None

    def tecla(self, *codigos):
        self.controle("send-key", keys=[{"type": "qcode", "data": c} for c in codigos])

    def mouse(self, x=0, y=0, botao=None):
        eventos = [
            {"type": "rel", "data": {"axis": e, "value": v}} for e, v in (("x", x), ("y", y)) if v
        ]
        if botao:
            eventos.append({"type": "btn", "data": {"down": True, "button": botao}})
        self.controle("input-send-event", events=eventos)

    def toque(self, tipo, dedo, contato, x=None, y=None):
        """Um dedo na tela, com posição de 0 a 0x7fff."""
        def aviso(t, eixo="x", valor=0):
            d = {"type": t, "slot": dedo, "tracking-id": contato, "axis": eixo, "value": valor}
            return {"type": "mtt", "data": d}

        eventos = [aviso(tipo)]
        eventos += [aviso("data", e, v) for e, v in (("x", x), ("y", y)) if v is not None]
        self.controle("input-send-event", events=eventos)

    def foto(self, nome="tela.ppm", **onde):
        """Imagem da tela: (largura, altura, bytes RGB)."""
        self.controle("screendump", filename=nome, **onde)
        b = (self.pasta / nome).read_bytes()
        tipo, medidas, _, pixels = b.split(b"\n", 3)
        assert tipo == b"P6"
        largura, altura = map(int, medidas.split())
        return largura, altura, pixels
