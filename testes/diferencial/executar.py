"""Roda os programas de teste no Windows e, com o nosso carregador, no Linux, e compara os resultados.

Uso: python executar.py [--windows] [programas a comparar]
Com --windows, só mostra o resultado de referência. `desenrolar:0:9` roda `desenrolar.exe 0 9`.
Antes: cargo build --release, em sistema/, e
cargo build --release --target x86_64-unknown-linux-musl -p basculante-carregador
A distribuição é desligada no fim, para devolver a memória.
"""
import _winapi, concurrent.futures, ctypes, difflib, msvcrt, os, pathlib, subprocess, sys, tempfile
RAIZ = pathlib.Path(__file__).resolve().parents[2]
sys.path.insert(0, str(RAIZ / "testes/programas"))
import compilar
DISTRO = "Ubuntu-24.04"
TODOS = ("ola", "retorno", "erros", "sistema", "ola_c", "linguagem", "arquivos", "arquivos_c")
TODOS += (*(f"dlls:{v}" for v in "ligacao contagem nomes pastas modos falhas threads excecao fim_noutra fim_normal explode programa_tls".split()), "dlls_cpp")
TODOS += ("excecoes", "excecoes_cpp", "desenrolar", "threads", "threads_cpp", *(f"processos:parte:{v}" for v in "basico suspenso linhas procura heranca padroes ambiente pipes biblioteca".split()), *(f"fatal:{v}" for v in "acesso codigo filtro continua troca abort rapida pilha ilegal parada no_final sair em_thread sair_em_thread principal_sai thread_esquecida".split()))
HEAP = "criar blocos andar global_ local_ dobro dobro_nao dobro_filtro meio torto vizinho passou valida depois segue de_fora de_outro antes raspao realoca realoca_nao grande heap_nulo heap_solto destroi_dobro destroi_processo destroi_nulo global handle_meio handle_do_handle c_dobro".split()
TODOS += (*(f"heap:{v}" for v in HEAP), *(f"moveis:{v}" for v in range(1, 5)), "transicoes", "heap_threads")
TODOS += (*(f"memoria:{v}" for v in "alocar proteger consultar guarda copiar maus info".split()), "memoria_protecao", *(f"memoria_sorteio:{v}" for v in range(1, 5)), *(f"mapas:{v}" for v in "memoria proteger arquivo nomes ponteiro limites".split()))
TODOS += ("acesso", "modulos", *(f"recursos:{v}" for v in "procurar modulo linguas listar dados opcoes maus".split()))
# Com a biblioteca C em DLL: no Windows, a dele; no Linux, a nossa.
FIM = "comum exit _exit quick processo abort abort3 abortsig raise raise2 segv segvdfl ign fpe thread cexit inval args".split()
TODOS += tuple(f"{t.split(':')[0]}_md{t[len(t.split(':')[0]):]}" for t in TODOS if t.split(":")[0] in ("ola_c", "linguagem", "arquivos_c", "excecoes", "desenrolar", "threads", "processos", "fatal"))
TODOS += (*(f"fim_md:{v}" for v in FIM), "gerados_md", "biblio_md", "fluxos_md", "idioma_c_md", *(f"idioma_c_md:{v}" for v in "C pt-BR pt-BR.utf8 ru-RU pl-PL el-GR tr-TR ja-JP zh-CN polish.852".split()), *(f"costumes_c_md:{v}" for v in "C pt-BR en-US pl-PL de-CH hi-IN ar-SA fa-IR th-TH ja-JP ko-KR ru-RU.utf8".split()))
SO_WINDOWS = "--windows" in sys.argv
PEDIDOS = [a for a in sys.argv[1:] if a != "--windows"]
# Estes rodam dentro de um terminal, nos dois sistemas.
TODOS += tuple(f"console:{v}" for v in "geral escrever bytes blocos buffers sequencias:1 sequencias:2 sequencias:3 sequencias:4 dobras evento linha editar teclas ctrl filho".split())
TODOS += tuple(f"tempo:{v}" for v in "datas dos anos bordas local fins fusos:0 fusos:1 fusos:2 fusos:3 fusos:4 fusos:5".split())
TODOS += tuple(f"sincronia:{v}" for v in "barreira secao listas pulso temporizador apc disputa unico nomes".split())
TODOS += (*(f"registro:{v}" for v in "abrir valores get enumerar info apagar arvore acesso raizes ansi extras arquivo avisos".split()), *(f"registro:sorteio:{v}" for v in range(1, 7)))
TODOS += (*(f"texto:paginas:{v}" for v in range(4)), "texto:letras", "texto:opcoes", "texto:maus", "texto:composicao", *(f"texto:sorteio:{v}" for v in range(1, 9)))
TODOS += ("ordem:maus", "ordem:versoes", *(f"ordem:textos:{v}" for v in range(8)))
TODOS += ("paginas:maus", *(f"paginas:tudo:{v}" for v in range(4)), "paginas:sorteio:1", "paginas:sorteio:2")
TODOS += ("idiomas:maus", "idiomas:tela", "idiomas:listas", "idiomas:codigos", *(f"idiomas:nomes:{v}" for v in range(8)), "idiomas:nomes:3:409", *(f"idiomas:sorteio:{v}" for v in range(1, 7)), "idiomas:sorteio:7:409")
TODOS += ("moldes:maus", "moldes:bytes", *(f"moldes:calendarios:{v}" for v in range(8)), *(f"moldes:{g}:{v}" for g in ("datas", "horas", "duracoes", "numeros", "listas") for v in range(1, 5)))
TODOS += (*(f"lugares:{v}" for v in "maus tudo grupos versoes opcoes linguas".split()), *(f"lugares:sorteio:{v}" for v in range(1, 5)))
TODOS += ("utilitarios", "utilitarios:pastas", "utilitarios:pares", "utilitarios:trocas", "utilitarios:mostras", "utilitarios:copias", "computador:nomes", "computador:longos", "computador:volume", "atributos", "copia")
NO_TERMINAL = RAIZ / "testes/diferencial/terminal.py"
ESCOLHIDOS = [t for p in PEDIDOS for t in ([t for t in TODOS if p in (t, t.split(":")[0])] or [p])] if PEDIDOS else TODOS
ESCOLHIDOS = [t for t in ESCOLHIDOS if t != "registro_nosso"]  # não tem o que comparar no Windows
NOSSO = "/root/basculante"  # o /tmp é apagado quando a máquina virtual desliga por ociosidade
OUTRA_BASE = "0x7e0000000000"
ARGUMENTOS = {"linguagem": ["um", "dois tres", "", "c:\\pasta com espaco\\", "barra\\\\dupla", "fim"]}
ARGUMENTOS["linguagem_md"] = ARGUMENTOS["linguagem"]
ENTRADA = {p: b"um\ndois\nsem quebra" for p in ("arquivos_c", "arquivos_c_md")}
# Cada programa roda numa pasta nova e vazia, com o mesmo nome nos dois sistemas.
PASTA = "teste"
SEM_JANELA = 0x08000000  # terminal só dele: troca a página, que é de todos os programas do mesmo terminal
JUNTOS = 6  # programas ao mesmo tempo em cada sistema
NUMA_PASTA = f'd=$(mktemp -d) && mkdir "$d/{PASTA}" && cd "$d/{PASTA}" && BASCULANTE_DADOS="$d/dados" "$@"; r=$?; cd /; rm -rf "$d"; exit $r'
TESTE = "BASCULANTE_TESTE"; VALOR = "ação €"
os.environ.pop("NoDefaultCurrentDirectoryInExePath", None)  # muda onde o Windows procura programas
AMBIENTE = {**os.environ, "WSL_UTF8": "1"}

ctypes.windll.kernel32.SetErrorMode(3)  # programa que cai não abre janela; os filhos herdam
def exe(p): return p.split(":")[0] + ".exe"
def argumentos(p): return ARGUMENTOS.get(p, p.split(":")[1:])
def no_linux(p): p = str(p); return f"/mnt/{p[0].lower()}{p[2:]}".replace("\\", "/")
def rodar(cmd, prazo=60, entrada=b""):
    try: r = subprocess.run(cmd, input=entrada, capture_output=True, timeout=prazo, env=AMBIENTE)
    except subprocess.TimeoutExpired as e: return -1, e.stdout or b"", f"passou de {prazo} s".encode()
    return r.returncode, r.stdout, r.stderr
def no_windows(nome, args=(), entrada=b""):
    """Código da thread principal, saída e erro. O do processo varia quando a entrada devolve (E1 da N01)."""
    if nome == "console.exe": return rodar([sys.executable, str(NO_TERMINAL), "240", str(compilar.SAIDA / nome), *args], 270)  # com a máquina cheia, o console do Windows passa de um minuto
    # O Windows às vezes demora a encerrar um processo, que segura a pasta; isso não muda o resultado.
    with tempfile.TemporaryDirectory(ignore_cleanup_errors=True) as raiz, tempfile.TemporaryFile() as s, tempfile.TemporaryFile() as e, tempfile.TemporaryFile() as i:
        i.write(entrada); i.seek(0); pasta = pathlib.Path(raiz, PASTA); pasta.mkdir()
        si = subprocess.STARTUPINFO(); si.dwFlags = subprocess.STARTF_USESTDHANDLES
        si.hStdInput, si.hStdOutput, si.hStdError = (msvcrt.get_osfhandle(f.fileno()) for f in (i, s, e))
        for h in (si.hStdInput, si.hStdOutput, si.hStdError): os.set_handle_inheritable(h, True)
        # Só os três canais: um handle herdado a mais guardaria o número que tem aqui, e um teste de handle inválido o acharia válido.
        si.lpAttributeList = {"handle_list": [si.hStdInput, si.hStdOutput, si.hStdError]}
        processo, thread, _, _ = _winapi.CreateProcess(str(compilar.SAIDA / nome), subprocess.list2cmdline([nome, *args]), None, None, True, SEM_JANELA if nome == "lugares.exe" else 0, None, str(pasta), si)
        try:
            if _winapi.WaitForSingleObject(thread, 60000): raise TimeoutError(nome)
            codigo = ctypes.c_uint32()
            if "principal_sai" in args:  # quem encerra é outra thread: só o código do processo serve
                if _winapi.WaitForSingleObject(processo, 30000): raise TimeoutError(nome)
                codigo.value = _winapi.GetExitCodeProcess(processo)
            elif not ctypes.windll.kernel32.GetExitCodeThread(ctypes.c_void_p(thread), ctypes.byref(codigo)): raise ctypes.WinError()
        finally:
            if _winapi.WaitForSingleObject(processo, 1000):
                try: _winapi.TerminateProcess(processo, 1)
                except PermissionError: pass  # já estava encerrando
                _winapi.WaitForSingleObject(processo, 5000)
            _winapi.CloseHandle(thread); _winapi.CloseHandle(processo)
        s.seek(0); e.seek(0); return codigo.value, s.read(), e.read()
def linux(arquivo, *op, args=(), entrada=b""):
    return rodar(["wsl", "-d", DISTRO, "-u", "root", "--cd", "/", "-e", "/usr/bin/env", f"{TESTE}={VALOR}", "LANG=pt_BR.UTF-8", "sh", "-c", NUMA_PASTA, "sh", *(["python3", no_linux(NO_TERMINAL), "50"] if arquivo == "console.exe" else []), NOSSO, *op, no_linux(compilar.SAIDA / arquivo), *args], entrada=entrada)

# O registro do sistema só é testado no nosso: no Windows seria o de verdade. Uma pasta de dados para tudo.
REGISTRO_NOSSO = """d=$(mktemp -d); export BASCULANTE_DADOS="$d"; t() { "$0" "$P" "$@" 2>&1; echo "código $?"; }; P=$1
t gravar; t ler; for i in 0 1 2 3; do t disputa $i > "$d/saida$i" & done; wait; cat "$d"/saida?; t conferir 4; t apagada; t ler; ls "$d" | grep registro
echo "cortado no meio"; t apagada > /dev/null; truncate -s -3 "$d/registro.diario"; t ler; t gravar > /dev/null; t ler
echo "ligou de novo"; printf x | dd of="$d/registro.diario" bs=1 seek=9 conv=notrunc 2> /dev/null; t ler; t ler; rm -rf "$d" """
def registro_nosso():
    r = rodar(["wsl", "-d", DISTRO, "-u", "root", "--cd", "/root", "-e", "sh", "-c", REGISTRO_NOSSO, NOSSO, no_linux(compilar.SAIDA / "registro_nosso.exe")], 120)
    texto = r[1].decode(errors="replace").replace("\r", ""); novas = sum(int(l.split()[1]) for l in texto.splitlines() if l.startswith("novas "))
    esperado = (RAIZ / "testes/diferencial/registro_nosso.txt").read_text(encoding="utf-8")
    texto = "".join(l + "\n" for l in texto.splitlines() if not l.startswith("novas ")) + f"novas {novas}\n"
    return texto == esperado, "\n" + texto

def desligar():
    """Devolve a memória, mas só se ninguém mais usa a distribuição; na dúvida, deixa o WSL desligar sozinho."""
    r = rodar(["wsl", "-d", DISTRO, "-u", "root", "--cd", "/", "-e", "ps", "-eo", "comm="])
    if r[0] == 0 and r[1].decode(errors="replace").split().count("SessionLeader") == 1: rodar(["wsl", "--terminate", DISTRO])  # a única sessão é a do ps

def diferenca(w, l):
    linhas = [f"\n   código: windows {w[0]}, linux {l[0]}"] if w[0] != l[0] else []
    for canal, a, b in (("saída", w[1], l[1]), ("erro", w[2], l[2])):
        linhas += [f"\n   {canal} {t.rstrip()}" for t in difflib.unified_diff(*(x.decode(errors="replace").splitlines() for x in (a, b)), "windows", "linux", n=1)][:40]
    return "".join(linhas)
def main():
    sys.stdout.reconfigure(encoding="utf-8")
    compilar.compilar([p.split(":")[0] for p in PEDIDOS]); os.environ[TESTE] = VALOR
    # O Windows cai em _spawnve quando falta a variável oculta da pasta, que o cmd sempre cria (E4 da A07).
    ctypes.windll.kernel32.SetEnvironmentVariableW("=C:", "C:\\")
    binario = RAIZ / f"target/x86_64-unknown-linux-musl/{os.environ.get('PERFIL', 'release')}/basculante"
    dlls = [no_linux(p) for p in sorted((RAIZ / "target/sistema/x86_64-pc-windows-msvc/release").glob("*.[de][lx][le]")) if not p.name.startswith("nossa")]
    # Os dois sistemas trabalham ao mesmo tempo.
    fila_windows = concurrent.futures.ThreadPoolExecutor(JUNTOS)
    pedidos = {p: fila_windows.submit(no_windows, exe(p), argumentos(p), ENTRADA.get(p, b"")) for p in ESCOLHIDOS}
    if SO_WINDOWS:
        for p, f in pedidos.items(): c, s, e = f.result(); print(f"=== {p}: código {c:#x}\n{s.decode(errors='replace')}{e.decode(errors='replace')}")
        return
    for _ in range(5):  # com pouca memória, a máquina virtual demora ou desiste de ligar
        r = rodar(["wsl", "-d", DISTRO, "-u", "root", "--cd", "/", "-e", "sh", "-c", 'mkdir -p /root/system32 && install -m 755 "$0" "$1" && shift && install -m 644 -t /root/system32 "$@" && for n in tree more; do mv /root/system32/$n.exe /root/system32/$n.com; done', no_linux(binario), NOSSO, *dlls], 400)
        if r[0] == 0: break
    else: sys.exit(f"não consegui preparar o Linux: {(r[1] + r[2]).decode(errors="replace")}")
    falhas = 0
    def conferir(nome, certo, detalhe=""):
        nonlocal falhas; falhas += not certo
        print("ok   " if certo else "FALHA", nome, "" if certo else detalhe)
    try:
        casos = [(p, nome, op) for p in pedidos for nome, op in (("base preferida", ()), ("outra base", ("--base", OUTRA_BASE)))]
        with concurrent.futures.ThreadPoolExecutor(JUNTOS) as fila:
            nossos = fila.map(lambda c: linux(exe(c[0]), *c[2], args=argumentos(c[0]), entrada=ENTRADA.get(c[0], b"")), casos)
            for (p, nome, _), nosso in zip(casos, nossos):
                c, s, e = pedidos[p].result(); esperado = (c & 0xFF, s, e)  # o Linux só entrega 8 bits do código
                conferir(f"{p}, {nome}", nosso == esperado, diferenca(esperado, nosso))
        if not PEDIDOS or "registro_nosso" in PEDIDOS: conferir("registro do sistema", *registro_nosso())
        if PEDIDOS: sys.exit(falhas != 0)
        c, s, e = linux("fixo.exe"); conferir("sem relocações, base preferida", (c, s) == (42, b"Ola, mundo!\n"), (c, s, e))
        for nome, arq, op, textos in (
            ("função inexistente", "falta.exe", (), ("FuncaoQueNaoExiste", "OutraQueNaoExiste")),
            ("DLL", "vazia.dll", (), ("não é um programa",)), ("32 bits", "x86.exe", (), ("x86-64",)),
            ("não executável", "ola.obj", (), ("não é um executável",)),
            ("sem relocações, outra base", "fixo.exe", ("--base", OUTRA_BASE), ("sem relocações",))):
            c, s, e = linux(arq, *op)
            conferir(f"recusa: {nome}", c == 127 and s == b"" and all(t in e.decode() for t in textos), (c, s, e.decode()))
    finally:
        desligar()
        print(f"{falhas} falhas")
    sys.exit(falhas != 0)
if __name__ == "__main__": main()
