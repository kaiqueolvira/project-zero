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
            return p / "edk2-x86_64-code.fd", p / "edk2-i386-vars.fd"
    raise SystemExit("ERRO: firmware UEFI (edk2-x86_64-code.fd) não encontrado junto do QEMU.")


class Maquina:
    def __init__(self, pasta, arquivos, extras=(), memoria=192):
        self.pasta = Path(pasta)
        self.serial = self.pasta / "serial.txt"
        qemu = achar_qemu()
        codigo, variaveis = achar_firmware(qemu)
        shutil.copyfile(variaveis, self.pasta / "vars.fd")
        imagem.criar(self.pasta / "boot.img", arquivos)
        # Caminhos relativos à pasta de trabalho evitam vírgulas e espaços nas opções.
        shutil.copyfile(codigo, self.pasta / "code.fd")
        comando = [
            str(qemu), "-machine", "q35", "-accel", "tcg", "-m", str(memoria), "-smp", "2",
            "-display", "none", "-no-reboot", "-nic", "none",
            "-serial", "file:serial.txt", "-qmp", "stdio",
            "-device", "isa-debug-exit,iobase=0xf4,iosize=0x04",
            "-drive", "if=pflash,format=raw,unit=0,readonly=on,file=code.fd",
            "-drive", "if=pflash,format=raw,unit=1,file=vars.fd",
            "-drive", "format=raw,file=boot.img,snapshot=on",
            *extras,
        ]
        self.erros = open(self.pasta / "qemu.txt", "wb")
        self.processo = subprocess.Popen(
            comando, cwd=self.pasta, stdin=subprocess.PIPE, stdout=subprocess.PIPE,
            stderr=self.erros,
        )
        self.respostas = queue.Queue()
        threading.Thread(target=self._ouvir, daemon=True).start()
        self.controle("qmp_capabilities")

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
        self.respostas.put(None)

    def controle(self, comando, **argumentos):
        pedido = {"execute": comando}
        if argumentos:
            pedido["arguments"] = argumentos
        try:
            self.processo.stdin.write(json.dumps(pedido).encode() + b"\n")
            self.processo.stdin.flush()
            r = self.respostas.get(timeout=20)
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
        fim = time.monotonic() + limite
        while time.monotonic() < fim:
            if trecho in self.texto():
                return
            if self.processo.poll() is not None:
                break
            time.sleep(0.05)
        if trecho not in self.texto():
            raise AssertionError(f"não apareceu {trecho!r} em {limite} s. {self.diagnostico()}")

    def esperar_fim(self, limite=60):
        try:
            return self.processo.wait(limite)
        except subprocess.TimeoutExpired:
            raise AssertionError(f"a máquina não terminou em {limite} s") from None

    def tecla(self, *codigos):
        self.controle("send-key", keys=[{"type": "qcode", "data": c} for c in codigos])

    def foto(self, nome="tela.ppm", **onde):
        """Imagem da tela: (largura, altura, bytes RGB)."""
        self.controle("screendump", filename=nome, **onde)
        b = (self.pasta / nome).read_bytes()
        tipo, medidas, _, pixels = b.split(b"\n", 3)
        assert tipo == b"P6"
        largura, altura = map(int, medidas.split())
        return largura, altura, pixels
