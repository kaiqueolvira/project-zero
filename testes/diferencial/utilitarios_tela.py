"""Compara o `more` num terminal de verdade, escondido, com teclas injetadas: a tela inteira, depois de cada caso.

Uso: python utilitarios_tela.py [partes do nome do caso]   (antes: cargo build --release, em sistema/)
Cada tecla só vai quando a tela mudou e sossegou, então a velocidade da máquina não muda o resultado.
"""
import ctypes, json, os, pathlib, re, subprocess, sys, tempfile, threading, time
from ctypes import wintypes as w
from utilitarios_terminal import Evento
NOSSO = pathlib.Path(__file__).resolve().parents[2] / "target/sistema/x86_64-pc-windows-msvc/release/more.exe"
WINDOWS = pathlib.Path(os.environ["SystemRoot"], "System32/more.com")
LARGURA, ALTURA, LINHAS = 40, 10, 200
n = lambda c, q: b"".join(b"%s%d\r\n" % (c, i) for i in range(1, q + 1))
ARQUIVOS = {
    "l": n(b"l", 30), "c": n(b"c", 2), "n8": n(b"n", 8), "n9": n(b"n", 9), "n10": n(b"n", 10), "p": b"a\x0c\r\nc\r\n\x0c\r\n" + n(b"m", 20), "g": b"x" * 100 + b"\r\nk\r\n" + b"y" * 400 + b"\r\nfim\r\n", "w40": (b"z" * 40 + b"\r\n") * 6 + b"w\r\n" * 9,
    "w41": (b"z" * 41 + b"\r\n") * 6 + b"w\r\n" * 9, "w80": (b"z" * 80 + b"\r\n") * 8, "e": b"a\r\n\r\n\r\n\r\nb\r\n" + b"\r\n" * 3 + n(b"m", 20), "t": b"\tx\r\n" * 3 + b"a\tb\r\n" * 20, "tw": (b"a" * 36 + b"\tb\r\n") * 8, "v": b"", "ff": b"\x0c\x0c\r\nx\r\n", "sem": b"n\r\n" * 8 + b"fim", "sem9": b"n\r\n" * 9 + b"fim",
    "u": ("\ufeff" + "".join(f"olá {i} ü\r\n" for i in range(20))).encode("utf-16-le"), "ctl": b"a\rb\r\nab\x08c\r\nab\x07c\r\n" + b"m\r\n" * 9, "nl": b"\r\n" * 30,
}
# argumentos | teclas. `<x` e `!x` põem o arquivo `x` na entrada, direto ou por um cano; `^` antes da letra é CTRL e `#8`, um código.
CASOS = """l||l|=|l|?|l|h|l|H|l|p|l|p12|l|px3|l|p3~|l|p~|l|p12#8~|l|p0~|l|p99~|l|p#27|l|s|l|s3~|/e l|s5|l|P2~|l|==|l|=~|l|f|l c|f|l c|F|l c|=f|l|~|l|~~|l|^J|l|  |l|   |l|Q|n8||n9||n10||g||g|~|g| |w40||w40| |p||/p p||/p p| |/p p|  |/c l||/c l| |/c l|~|/c l|p3~
/s e||/s e|~|/s e|p2~|+3 l||+25 l||+30 l||c l||c l| |c c l|  |n8 c| |/c c l| |t||/t20 t||/t45 t||l|^C|l|ab=|l|p1#8#82~|l|p123456789012|l|p1234567890123456|l|p12345678901234#8#8#8~|l|p3 |l|p3q|l|p20~|l|p21~|l|p15~ |/s e|=|g|=|/c l c|f|n9 c||n9 c|=|n9 c| =|v||nada||c nada| |l|#112|l|#16|l|#40|l|??|l|??~|l|? |l|?q|l c|?f|l|?=|l|?p3~|l|p0000000000000000003~|l|p12345678901234567890#8#8#8#8#8#8#8#8#8#8#8#8~|l|p1234567890123456789012345678901234567890123456789012345678901234567890~|!l|?~|!l|? |g|?~|/c l|? |/c l|f|l c c|f |l nada|f|ff||ff| |/p ff||/p ff| |/p ff|  |l|p12345678901234567890123456789012345678901234567890|l|p2~ 
l|d3~|l|z|l|v|l|:|l|i|c l|~|c l|p3~|c l|p3~ |w41||w80||w80|~|tw||sem||sem9||sem9| |u||u| |ctl||nl||nl|=|+3 l|=|+3 c l||+3 l|~=|/c l|=|w41|p2~|w41|=|u|=|l|p002~|l|p42949672999~|!l||!l|=|!l| |!l|   |!c||/c !l| |!n9||!n8||<l||<l| |<l|=|/e +3 !l|=|!sem9|=|!l|f|!l|p2~=|!n10| |<n9| |!l|?""".replace("\n", "|").split("|")
CASOS = list(zip(CASOS[::2], CASOS[1::2]))


def filho(de, para):
    k = ctypes.windll.kernel32; C = w._COORD; H = w.HANDLE
    k.CreateFileW.restype = H; k.CreateFileW.argtypes = [w.LPCWSTR, w.DWORD, w.DWORD, w.LPVOID, w.DWORD, w.DWORD, H]
    k.WriteConsoleInputW.argtypes = [H, ctypes.c_void_p, w.DWORD, ctypes.c_void_p]; k.FlushConsoleInputBuffer.argtypes = [H]; k.SetConsoleScreenBufferSize.argtypes = [H, C]; k.SetConsoleWindowInfo.argtypes = [H, w.BOOL, ctypes.c_void_p]
    k.ReadConsoleOutputCharacterW.argtypes = [H, w.LPWSTR, w.DWORD, C, ctypes.c_void_p]; k.FillConsoleOutputCharacterW.argtypes = [H, w.WCHAR, w.DWORD, C, ctypes.c_void_p]; k.SetConsoleCursorPosition.argtypes = [H, C]
    entrada, tela = (k.CreateFileW(x, 0xC0000000, 3, None, 3, 0, None) for x in ("CONIN$", "CONOUT$")); quantos = w.DWORD(); letras = ctypes.create_unicode_buffer(LARGURA * LINHAS)
    k.SetConsoleWindowInfo(tela, 1, (w.SHORT * 4)(0, 0, 9, 3)); k.SetConsoleScreenBufferSize(tela, C(LARGURA, LINHAS)); k.SetConsoleWindowInfo(tela, 1, (w.SHORT * 4)(0, 0, LARGURA - 1, ALTURA - 1))
    def foto(): k.ReadConsoleOutputCharacterW(tela, letras, LARGURA * LINHAS, C(0, 0), ctypes.byref(quantos)); return letras[:]
    def tecla(letra, codigo, estado): k.WriteConsoleInputW(entrada, ctypes.byref(Evento(1, 0, 1, 1, codigo or ord(letra.upper()), 0, letra, estado)), 1, ctypes.byref(quantos))
    def sossego(p, antes, prazo):
        """Espera a tela mudar, mostrar um aviso e ficar parada; `prazo` vale para a tecla que não muda nada."""
        comeco = mudou = time.time(); agora = antes
        while p.poll() is None and time.time() - comeco < 40:
            time.sleep(0.05); f = foto()
            if f != agora: agora = f; mudou = time.time()
            elif time.time() - mudou > (0.5 if agora != antes else prazo) and "--" in agora.rstrip()[-130:]: break
        return foto()
    feitos = []
    for exe, linha, teclas, desvio in json.loads(pathlib.Path(de).read_text()):
        k.FillConsoleOutputCharacterW(tela, " ", LARGURA * LINHAS, C(0, 0), ctypes.byref(quantos)); k.SetConsoleCursorPosition(tela, C(0, 0)); k.FlushConsoleInputBuffer(entrada); vazia = foto()
        with open("CONIN$") as i, open("CONOUT$", "w") as s:
            dados = open(desvio[1:], "rb") if desvio else None
            p = subprocess.Popen(linha, executable=exe, stdin=dados if desvio[:1] == "<" else subprocess.PIPE if desvio else i, stdout=s, stderr=s)
            if desvio[:1] == "!": p.stdin.write(dados.read()); p.stdin.close()
            f = sossego(p, vazia, 40)
            for t in teclas: tecla(*t); f = sossego(p, f, 2)
            codigo = p.poll()
            if codigo is None: p.kill(); p.wait()
            if dados: dados.close()
        f = [f[a:a + LARGURA].rstrip() for a in range(0, LARGURA * LINHAS, LARGURA)]
        feitos.append((codigo, "\n".join(f).rstrip()))
    pathlib.Path(para).write_text(json.dumps(feitos))


def todos(exe, pasta, casos):
    def pedido(args, teclas):
        partes = args.split(); desvio = next((x for x in partes if x[0] in "<!"), "")
        linha = "more " + " ".join(x if x[0] in "/+" else str(pasta / x) for x in partes if x != desvio)
        lista = [(chr(ord(t[1]) - 64), 0, 8) if t[0] == "^" else (chr(int(t[1:])) if int(t[1:]) in (8, 27) else "\0", int(t[1:]), 0) if len(t) > 1 else ("\r", 13, 0) if t == "~" else (t, 0, 0) for t in re.findall(r"\^.|#(?:8|27|112|16|40)|.", teclas)]
        return str(exe), linha, lista, desvio and desvio[0] + str(pasta / desvio[1:])
    with tempfile.TemporaryDirectory() as d:
        de, para = pathlib.Path(d, "de"), pathlib.Path(d, "para"); de.write_text(json.dumps([pedido(*c) for c in casos]))
        subprocess.run([sys.executable, __file__, "filho", str(de), str(para)], creationflags=subprocess.CREATE_NEW_CONSOLE, startupinfo=subprocess.STARTUPINFO(dwFlags=1, wShowWindow=0))
        return json.loads(para.read_text())


# O texto do Windows e o nosso, com o mesmo comprimento: assim a tela toda se compara, até o que sobra de um aviso cortado (regra 1 do projeto).
PARES = [("-- Mais ", "-- Siga "), ("[Linha: ", "[linha= "), ("[Opções: psfq=<espaço><enter>]", "[Teclas: espaço ENTER P F Q =]"), (" Linhas: ", " Quanto: ")]


def igualar(caso, r):
    codigo, t = r; t = "".join(l.ljust(LARGURA) for l in t.split("\n"))
    for deles, nosso in PARES:
        for n in range(len(deles), 6, -1): t = t.replace(deles[:n], nosso[:n])
    t = re.sub("r>] --|=] --", "=] --", re.sub(r"(?:Não é possível .*? ao\s+arquivo |Não consigo ler - ).*", "<FALTA>", t))
    return codigo, t.rstrip()


def main():
    sys.stdout.reconfigure(encoding="utf-8"); casos = [c for c in CASOS if not sys.argv[1:] or any(a in "|".join(c) for a in sys.argv[1:])]
    with tempfile.TemporaryDirectory() as d:
        pasta = pathlib.Path(d); lados = {}
        for nome, b in ARQUIVOS.items(): (pasta / nome).write_bytes(b)
        # Cada lado em três terminais ao mesmo tempo.
        def lado(e, i): lados[e, i] = todos(e, pasta, casos[i::3])
        fila = [threading.Thread(target=lado, args=(e, i)) for e in (WINDOWS, NOSSO) for i in range(3)]
        for t in fila: t.start()
        for t in fila: t.join()
    ruins = 0
    for i, c in enumerate(casos):
        a, b = (lados[e, i % 3][i // 3] for e in (WINDOWS, NOSSO))
        if igualar(c, a) != igualar(c, b): ruins += 1; print("FALHA", "|".join(c), "\n   windows", a[0], repr(a[1][-400:]), "\n   nosso  ", b[0], repr(b[1][-400:]))
    print(f"more na tela: {len(casos)} casos, {ruins} diferenças"); sys.exit(ruins != 0)


if __name__ == "__main__": filho(*sys.argv[2:]) if sys.argv[1:2] == ["filho"] else main()
