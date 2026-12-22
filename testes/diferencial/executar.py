"""Roda os programas de teste no Windows e, com o nosso carregador, no Linux, e compara os resultados.

Uso: python executar.py [programas a comparar]
Antes: cargo build --release --target x86_64-unknown-linux-musl -p basculante-carregador
A distribuição é desligada no fim, para devolver a memória.
"""
import _winapi, ctypes, difflib, msvcrt, os, pathlib, subprocess, sys, tempfile
RAIZ = pathlib.Path(__file__).resolve().parents[2]
sys.path.insert(0, str(RAIZ / "testes/programas"))
import compilar
DISTRO = "Ubuntu-24.04"
TODOS = ("ola", "retorno", "erros", "sistema", "ola_c", "linguagem", "arquivos", "arquivos_c")
ESCOLHIDOS = sys.argv[1:] or TODOS
NOSSO = "/root/basculante"  # o /tmp é apagado quando a máquina virtual desliga por ociosidade
OUTRA_BASE = "0x7e0000000000"
ARGUMENTOS = {"linguagem": ["um", "dois tres", "", "c:\\pasta com espaco\\", "barra\\\\dupla", "fim"]}
ENTRADA = {"arquivos_c": b"um\ndois\nsem quebra"}
# Cada programa roda numa pasta nova e vazia, com o mesmo nome nos dois sistemas.
PASTA = "teste"
NUMA_PASTA = f'd=$(mktemp -d) && mkdir "$d/{PASTA}" && cd "$d/{PASTA}" && "$@"; r=$?; cd /; rm -rf "$d"; exit $r'
TESTE = "BASCULANTE_TESTE"; VALOR = "ação €"
AMBIENTE = {**os.environ, "WSL_UTF8": "1"}

def no_linux(p): p = str(p); return f"/mnt/{p[0].lower()}{p[2:]}".replace("\\", "/")
def rodar(cmd, prazo=60, entrada=b""): r = subprocess.run(cmd, input=entrada, capture_output=True, timeout=prazo, env=AMBIENTE); return r.returncode, r.stdout, r.stderr
def no_windows(nome, args=(), entrada=b""):
    """Código da thread principal, saída e erro. O do processo varia quando a entrada devolve (E1 da N01)."""
    with tempfile.TemporaryDirectory() as raiz, tempfile.TemporaryFile() as s, tempfile.TemporaryFile() as e, tempfile.TemporaryFile() as i:
        i.write(entrada); i.seek(0); pasta = pathlib.Path(raiz, PASTA); pasta.mkdir()
        si = subprocess.STARTUPINFO(); si.dwFlags = subprocess.STARTF_USESTDHANDLES
        si.hStdInput, si.hStdOutput, si.hStdError = (msvcrt.get_osfhandle(f.fileno()) for f in (i, s, e))
        for h in (si.hStdInput, si.hStdOutput, si.hStdError): os.set_handle_inheritable(h, True)
        processo, thread, _, _ = _winapi.CreateProcess(str(compilar.SAIDA / nome), subprocess.list2cmdline([nome, *args]), None, None, True, 0, None, str(pasta), si)
        try:
            if _winapi.WaitForSingleObject(thread, 30000): raise TimeoutError(nome)
            codigo = ctypes.c_uint32()
            if not ctypes.windll.kernel32.GetExitCodeThread(ctypes.c_void_p(thread), ctypes.byref(codigo)): raise ctypes.WinError()
        finally:
            if _winapi.WaitForSingleObject(processo, 1000):
                try: _winapi.TerminateProcess(processo, 1)
                except PermissionError: pass  # já estava encerrando
            _winapi.CloseHandle(thread); _winapi.CloseHandle(processo)
        s.seek(0); e.seek(0); return codigo.value, s.read(), e.read()
def linux(arquivo, *op, args=(), entrada=b""):
    return rodar(["wsl", "-d", DISTRO, "-u", "root", "--cd", "/", "-e", "/usr/bin/env", f"{TESTE}={VALOR}", "sh", "-c", NUMA_PASTA, "sh", NOSSO, *op, no_linux(compilar.SAIDA / arquivo), *args], entrada=entrada)

def diferenca(w, l):
    linhas = [f"\n   código: windows {w[0]}, linux {l[0]}"] if w[0] != l[0] else []
    for canal, a, b in (("saída", w[1], l[1]), ("erro", w[2], l[2])):
        linhas += [f"\n   {canal} {t.rstrip()}" for t in difflib.unified_diff(*(x.decode(errors="replace").splitlines() for x in (a, b)), "windows", "linux", n=1)][:40]
    return "".join(linhas)
def main():
    sys.stdout.reconfigure(encoding="utf-8")
    compilar.compilar(sys.argv[1:]); os.environ[TESTE] = VALOR
    binario = RAIZ / "target/x86_64-unknown-linux-musl/release/basculante"
    windows = {p: no_windows(f"{p}.exe", ARGUMENTOS.get(p, ()), ENTRADA.get(p, b"")) for p in ESCOLHIDOS}
    for _ in range(5):  # com pouca memória, a máquina virtual demora ou desiste de ligar
        r = rodar(["wsl", "-d", DISTRO, "-u", "root", "--cd", "/", "-e", "install", "-m", "755", no_linux(binario), NOSSO], 400)
        if r[0] == 0: break
    else: sys.exit(f"não consegui preparar o Linux: {r[1].decode(errors='replace')}")
    falhas = 0
    def conferir(nome, certo, detalhe=""):
        nonlocal falhas; falhas += not certo
        print("ok   " if certo else "FALHA", nome, "" if certo else detalhe)
    try:
        for p, (c, s, e) in windows.items():
            esperado = (c & 0xFF, s, e)  # o Linux só entrega 8 bits do código
            for nome, op in (("base preferida", ()), ("outra base", ("--base", OUTRA_BASE))):
                nosso = linux(f"{p}.exe", *op, args=ARGUMENTOS.get(p, ()), entrada=ENTRADA.get(p, b""))
                conferir(f"{p}, {nome}", nosso == esperado, diferenca(esperado, nosso))
        if sys.argv[1:]: sys.exit(falhas != 0)
        c, s, e = linux("fixo.exe"); conferir("sem relocações, base preferida", (c, s) == (42, b"Ola, mundo!\n"), (c, s, e))
        for nome, arq, op, textos in (
            ("função inexistente", "falta.exe", (), ("FuncaoQueNaoExiste", "OutraQueNaoExiste")),
            ("DLL", "vazia.dll", (), ("não é um programa",)), ("32 bits", "x86.exe", (), ("x86-64",)),
            ("não executável", "ola.obj", (), ("não é um executável",)),
            ("sem relocações, outra base", "fixo.exe", ("--base", OUTRA_BASE), ("sem relocações",))):
            c, s, e = linux(arq, *op)
            conferir(f"recusa: {nome}", c == 127 and s == b"" and all(t in e.decode() for t in textos), (c, s, e.decode()))
    finally:
        rodar(["wsl", "--terminate", DISTRO])
        print(f"{falhas} falhas")
    sys.exit(falhas != 0)
if __name__ == "__main__": main()
