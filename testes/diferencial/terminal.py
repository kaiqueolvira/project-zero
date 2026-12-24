"""Roda um programa dentro de um terminal de 120x30 e devolve o que ele escreveu no canal padrão.

No Windows o terminal é um pseudoconsole; no Linux, um pty. O programa pede teclas escrevendo uma
linha "@" seguida dos bytes em hexadecimal; com "@~", as teclas demoram um pouco. Uso: terminal.py SEGUNDOS PROGRAMA [ARGUMENTOS...]
"""
import os, subprocess, sys, threading, time

LARGURA, ALTURA = 120, 30


def conversar(ler, digitar):
    """Repassa a saída e digita o que o programa pedir."""
    saida, resto = [], b""
    while dados := ler():
        saida.append(dados)
        *linhas, resto = (resto + dados).split(b"\n")
        for l in linhas:
            if l.startswith(b"@~"):  # depois de um tempo, para o programa já estar lendo
                time.sleep(0.7)
            if l.startswith(b"@"):
                digitar(bytes.fromhex(l[1:].decode().strip("~\r")))
    return b"".join(saida)


def responder(pedaco, digitar):
    """O terminal conta onde está o cursor a quem perguntar."""
    if b"\x1b[6n" in pedaco:
        digitar(b"\x1b[1;1R")


def console_filho(k, c, w):
    """Handle do processo do pseudoconsole que acabou de nascer deste processo."""
    class Entrada(c.Structure):
        _fields_ = [("cb", w.DWORD), ("u", w.DWORD), ("id", w.DWORD), ("h", c.c_size_t), ("m", w.DWORD), ("t", w.DWORD), ("pai", w.DWORD), ("p", w.LONG), ("o", w.DWORD), ("nome", w.WCHAR * 260)]
    k.CreateToolhelp32Snapshot.restype = k.OpenProcess.restype = w.HANDLE
    foto = w.HANDLE(k.CreateToolhelp32Snapshot(2, 0))
    e = Entrada(cb=c.sizeof(Entrada))
    achado = None
    tem = k.Process32FirstW(foto, c.byref(e))
    while tem:
        if e.pai == os.getpid() and e.nome.lower() in ("conhost.exe", "openconsole.exe"):
            achado = w.HANDLE(k.OpenProcess(0x100001, False, e.id))
        tem = k.Process32NextW(foto, c.byref(e))
    k.CloseHandle(foto)
    return achado


def no_windows(prazo, comando):
    import ctypes as c, msvcrt
    from ctypes import wintypes as w
    k = c.WinDLL("kernel32", use_last_error=True)
    class Ficha(c.Structure):
        _fields_ = [("cb", w.DWORD), ("a", w.LPWSTR * 3), ("n", w.DWORD * 7), ("opcoes", w.DWORD), ("mostrar", w.WORD), ("r", w.WORD), ("r2", c.c_void_p), ("canais", w.HANDLE * 3), ("lista", c.c_void_p)]
    class Processo(c.Structure):
        _fields_ = [("p", w.HANDLE), ("t", w.HANDLE), ("ids", w.DWORD * 2)]
    k.CreatePseudoConsole.argtypes = [w.DWORD, w.HANDLE, w.HANDLE, w.DWORD, c.POINTER(w.HANDLE)]
    k.UpdateProcThreadAttribute.argtypes = [c.c_void_p, w.DWORD, c.c_size_t, c.c_void_p, c.c_size_t, c.c_void_p, c.c_void_p]
    k.InitializeProcThreadAttributeList.argtypes = [c.c_void_p, w.DWORD, w.DWORD, c.POINTER(c.c_size_t)]
    k.CreateProcessW.argtypes = [w.LPCWSTR, w.LPWSTR, c.c_void_p, c.c_void_p, w.BOOL, w.DWORD, c.c_void_p, w.LPCWSTR, c.c_void_p, c.c_void_p]
    k.WaitForSingleObject.argtypes = [w.HANDLE, w.DWORD]
    k.TerminateProcess.argtypes = [w.HANDLE, w.UINT]
    k.GetExitCodeProcess.argtypes = [w.HANDLE, c.POINTER(w.DWORD)]
    k.ClosePseudoConsole.argtypes = [w.HANDLE]
    entra_le, entra = os.pipe()
    sai, sai_grava = os.pipe()
    canal, canal_grava = os.pipe()
    pc = w.HANDLE()
    if k.CreatePseudoConsole(ALTURA << 16 | LARGURA, msvcrt.get_osfhandle(entra_le), msvcrt.get_osfhandle(sai_grava), 0, c.byref(pc)):
        raise OSError("sem pseudoconsole")
    console = console_filho(k, c, w)
    os.close(entra_le)
    os.close(sai_grava)
    os.set_inheritable(canal_grava, True)
    n = c.c_size_t()
    k.InitializeProcThreadAttributeList(None, 2, 0, c.byref(n))
    lista = c.create_string_buffer(n.value)
    k.InitializeProcThreadAttributeList(lista, 2, 0, c.byref(n))
    k.UpdateProcThreadAttribute(lista, 0, 0x20016, pc, c.sizeof(w.HANDLE), None, None)
    # Só o canal da saída é herdado.
    herda = w.HANDLE(msvcrt.get_osfhandle(canal_grava))
    if not k.UpdateProcThreadAttribute(lista, 0, 0x20002, c.addressof(herda), c.sizeof(w.HANDLE), None, None):
        raise c.WinError(c.get_last_error())
    f = Ficha(cb=c.sizeof(Ficha), opcoes=0x100, lista=c.addressof(lista))
    f.canais[1] = f.canais[2] = msvcrt.get_osfhandle(canal_grava)
    p = Processo()
    if not k.CreateProcessW(None, subprocess.list2cmdline(comando), None, None, True, 0x80000, None, None, c.byref(f), c.byref(p)):
        raise c.WinError(c.get_last_error())
    os.close(canal_grava)
    digitar = lambda b: os.write(entra, b)
    def esvaziar():
        try:
            while d := os.read(sai, 65536):
                responder(d, digitar)
        except OSError:
            pass
    threading.Thread(target=esvaziar, daemon=True).start()
    parar = threading.Timer(prazo, lambda: k.TerminateProcess(p.p, 0xdead))
    parar.start()
    saida = conversar(lambda: os.read(canal, 65536), digitar)
    k.WaitForSingleObject(p.p, 5000)
    parar.cancel()
    codigo = w.DWORD()
    k.GetExitCodeProcess(p.p, c.byref(codigo))
    # Fechar espera o console responder; se ele travou, é encerrado à força.
    fechar = threading.Thread(target=k.ClosePseudoConsole, args=(pc,), daemon=True)
    fechar.start()
    fechar.join(3)
    if console and k.WaitForSingleObject(console, 1000):
        k.TerminateProcess(console, 1)
    return saida, codigo.value


def no_linux(prazo, comando):
    import fcntl, pty, signal, struct, termios
    canal, canal_grava = os.pipe()
    filho, terminal = pty.fork()
    if filho == 0:
        fcntl.ioctl(0, termios.TIOCSWINSZ, struct.pack("4H", ALTURA, LARGURA, 0, 0))
        os.dup2(canal_grava, 1)
        os.dup2(canal_grava, 2)
        os.closerange(3, 64)
        os.execv(comando[0], comando)
    os.close(canal_grava)
    digitar = lambda b: os.write(terminal, b)
    def esvaziar():
        try:
            while d := os.read(terminal, 65536):
                responder(d, digitar)
        except OSError:
            pass
    threading.Thread(target=esvaziar, daemon=True).start()
    parar = threading.Timer(prazo, lambda: os.kill(filho, signal.SIGKILL))
    parar.start()
    saida = conversar(lambda: os.read(canal, 65536), digitar)
    _, estado = os.waitpid(filho, 0)
    parar.cancel()
    return saida, os.waitstatus_to_exitcode(estado) & 0xff


if __name__ == "__main__":
    saida, codigo = (no_windows if os.name == "nt" else no_linux)(float(sys.argv[1]), sys.argv[2:])
    sys.stdout.buffer.write(saida)
    sys.stdout.flush()
    os._exit(codigo & 0xff)
