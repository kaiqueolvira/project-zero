"""Compara o `timeout` num terminal de verdade, escondido, com teclas injetadas. Leva uns 40 segundos.

Uso: python utilitarios_terminal.py   (antes: cargo build --release, em sistema/)
"""
import ctypes, json, os, pathlib, re, subprocess, sys, tempfile, threading, time
from ctypes import wintypes as w
NOSSOS = pathlib.Path(__file__).resolve().parents[2] / "target/sistema/x86_64-pc-windows-msvc/release"
WINDOWS = pathlib.Path(os.environ["SystemRoot"], "System32")


class Evento(ctypes.Structure): _fields_ = [("tipo", w.WORD), ("vago", w.WORD), ("baixou", w.BOOL), ("vezes", w.WORD), ("codigo", w.WORD), ("lugar", w.WORD), ("letra", w.WCHAR), ("estado", w.DWORD)]


# linha, teclas (segundos até ela, letra, código, apertou), se o tempo que levou importa
CASOS = [(f"/t {n}", [], 1) for n in (0, 1, 2, 11)] + [("0", [], 1), ("2", [], 1), ("+2", [], 1), ("-0", [], 1), ("/nobreak 2", [], 1), ("-T:2", [], 1), ("/t 2 /nobreak", [(0.3, "a", 0, 1)], 1),
    ("/t 2", [(0, "a", 0, 1)], 1), ("/t 2", [(0.6, "a", 0, 0)], 1), ("/t 90", [(1.5, "a", 0, 1)], 0), ("/t 100", [(1.5, "\r", 13, 1)], 0), ("/t 99999", [(1.5, " ", 32, 1)], 0), ("/t 9", [(0.5, "", 16, 1)], 0), ("/t 9", [(0.5, "", 112, 1)], 0),
    ("/t -1", [(0.5, "x", 0, 1)], 0), ("-1", [(0.5, "\r", 13, 1)], 0), ("/t 1 /x", [], 1), ("/t \" 1\"", [], 1), ("/t \"1 \"", [], 1), ("/t \" 1  \"", [], 1), ("/t \"1 1\"", [], 1), ("/t \"1\t\"", [], 1), ("/t \"\t1\"", [], 1), ("/t \" \"", [], 1), ("/t \"+ 1\"", [], 1), ("/t \"1\u00a0\"", [], 1), ("/t 1.5", [], 1), ("/t 0x1", [], 1), ("/t \"\"", [], 1)]


def filho(de, para):
    k = ctypes.windll.kernel32; k.CreateFileW.restype = w.HANDLE; k.CreateFileW.argtypes = [w.LPCWSTR, w.DWORD, w.DWORD, w.LPVOID, w.DWORD, w.DWORD, w.HANDLE]
    k.WriteConsoleInputW.argtypes = [w.HANDLE, ctypes.c_void_p, w.DWORD, ctypes.c_void_p]; k.FlushConsoleInputBuffer.argtypes = [w.HANDLE]
    h = k.CreateFileW("CONIN$", 0xC0000000, 3, None, 3, 0, None); feitos = []
    def tecla(letra, codigo, baixou): k.WriteConsoleInputW(h, ctypes.byref(Evento(1, 0, baixou, 1, codigo or ord(letra.upper() or "\0"), 0, letra or "\0", 0)), 1, ctypes.byref(w.DWORD()))
    for exe, linha, teclas in json.loads(pathlib.Path(de).read_text()):
        k.FlushConsoleInputBuffer(h); inicio = time.time(); futuras = [threading.Timer(q, tecla, t) for q, *t in teclas]
        for f in futuras: f.start() if f.interval else tecla(*f.args)
        with open("CONIN$") as i:
            try: r = subprocess.run(linha, executable=exe, stdin=i, capture_output=True, timeout=14); r = r.returncode, r.stdout, r.stderr
            except subprocess.TimeoutExpired as e: r = "PAROU", e.stdout or b"", b""
        for f in futuras: f.cancel()
        feitos.append([r[0], r[1].decode("cp850"), r[2].decode("cp850"), time.time() - inicio])
    pathlib.Path(para).write_text(json.dumps(feitos))


def todos(pasta):
    with tempfile.TemporaryDirectory() as d:
        de, para = pathlib.Path(d, "de"), pathlib.Path(d, "para"); de.write_text(json.dumps([(str(pasta / "timeout.exe"), "timeout " + l, t) for l, t, _ in CASOS]))
        escondido = subprocess.STARTUPINFO(dwFlags=1, wShowWindow=0)
        subprocess.run([sys.executable, __file__, "filho", str(de), str(para)], creationflags=subprocess.CREATE_NEW_CONSOLE, startupinfo=escondido, timeout=180, check=True)
        return json.loads(para.read_text())


def main():
    sys.stdout.reconfigure(encoding="utf-8"); lados = [None, None]
    juntos = [threading.Thread(target=lambda i=i, p=p: lados.__setitem__(i, todos(p))) for i, p in enumerate((WINDOWS, NOSSOS))]
    for t in juntos: t.start()
    for t in juntos: t.join()
    # Do texto ficam o número e tudo o que vem depois da frase.
    sinal = lambda s: re.sub(r"^\r\n(?:Aguardando|Esperando) (\d+)[^\x08\r]*", r"\n<ESPERA \1>", re.sub(r"^\r\n(?:Pressione|Esperando:) [^\r]*", "\n<TECLA>", s))
    ruins = 0
    for (l, t, medir), a, b in zip(CASOS, *lados):
        # Com tecla no meio, a contagem em que ela cai varia um segundo.
        certo = a[0] == b[0] and bool(a[2]) == bool(b[2]) and (sinal(a[1]) == sinal(b[1]) if medir else sinal(a[1]).split(">")[0] == sinal(b[1]).split(">")[0] and abs(len(a[1]) - len(b[1])) < 40) and abs(a[3] - b[3]) < 1.5
        ruins += not certo
        if not certo: print("FALHA", l, t, "\n   windows", a[0], repr(sinal(a[1])), a[2:], "\n   nosso  ", b[0], repr(sinal(b[1])), b[2:])
    print(f"timeout: {len(CASOS)} casos, {ruins} diferenças"); sys.exit(ruins != 0)


if __name__ == "__main__": filho(*sys.argv[2:]) if sys.argv[1:2] == ["filho"] else main()
