"""Compila os programas de teste com clang e lld-link, em target/programas.

Os de PROGRAMAS não usam SDK nem biblioteca C. Os de EM_C usam a biblioteca C do Visual Studio, embutida
no `.exe`; por isso os `.exe` ficam só em target e nunca entram no repositório.
"""
import concurrent.futures, pathlib, subprocess, sys, recursos
AQUI = pathlib.Path(__file__).resolve().parent
SAIDA = AQUI.parents[1] / "target/programas"
PROGRAMAS = ["ola", "retorno", "erros", "falta", "sistema", "arquivos"]
# Nome da DLL: opções de compilação de dll.c, DLLs que ela usa e o que exporta (`-` tira de quem importa).
DLLS = {
    "dois": ("DOIS", "", "dobro @1|quinto @5 NONAME"),
    "quatro": ("QUATRO", "", "quatro"),
    "um": ("UM COM_DOIS", "dois", "soma|sete @7 NONAME|valor DATA|aponta DATA|estourar|chamar|-adiante=dois.dobro|-por_numero=dois.#5|-nucleo=KERNEL32.GetCurrentProcessId|-quebrada=dois.nao_existe|-sem_casa=inexistente.nada|-leva=quatro.quatro"),
    "tres": ("TRES COM_DOIS COM_QUATRO", "dois quatro", "tres"),
    "mae": ("TRES COM_DOIS COM_QUATRO", "dois filha", "tres"),
    "calada": ("CALADA", "", ""), "comtls": ("COM_TLS", "", "variavel"), "dentro": ("DENTRO", "", ""),
    "recusa": ("RECUSA COM_QUATRO TRES COM_DOIS", "quatro dois", "ninguem=tres"), "explode": ("EXPLODE QUATRO", "", "ninguem=quatro"),
    "ciclo_a": ("CICLO ESTE=lado_a OUTRO=lado_b", "ciclo_b", "lado_a|pelos_dois"), "ciclo_b": ("CICLO ESTE=lado_b OUTRO=lado_a", "ciclo_a", "lado_b|pelos_dois"),
    "semcasa": ("SEM_CASA", "inexistente", "tentar"), "semfuncao": ("SEM_CASA", "sumida", "tentar"),
}
# Bibliotecas de importação de DLLs que não têm a função, não existem ou são cópias com outro nome.
SO_LIB = {"inexistente": ("inexistente", "ninguem"), "sumida": ("dois", "ninguem"), "filha": ("filha", "quatro"), "dll_cpp": ("dll_cpp", "lancar|atraves|segura|soma_thread")}
FRACOS = {"sem_dll": "inexistente", "sem_funcao": "sumida", "recusada": "recusa", "explodida": "explode"}
USA_DLLS = {"registro": ["advapi32.lib"], "registro_nosso": ["advapi32.lib"], "dlls": ["-Wno-deprecated-non-prototype", "um.lib"], "recursos": ["recursos.res"], "dlls_cpp": ["dll_cpp.lib", "quatro.lib", "inexistente.lib", "-ldelayimp", "-Wl,-delayload:quatro.dll,-delayload:inexistente.dll"]}
EM_C = ["copia", "atributos", "computador", "utilitarios", "lugares", "moldes", "idiomas", "ordem", "paginas", "texto", "registro", "registro_nosso", "sincronia", "tempo", "memoria", "memoria_protecao", "memoria_sorteio", "mapas", "acesso", "modulos", "recursos", "console", "heap", "moveis", "transicoes", "heap_threads", "ola_c", "linguagem", "arquivos_c", "excecoes", "fatal", "desenrolar", "threads", "processos", "dlls", "dlls_cpp", "excecoes_cpp", "threads_cpp"]
# Os mesmos programas, mas com a biblioteca C nas DLLs do sistema: `ola_c_md.exe` sai de `ola_c.c`.
COM_DLL = [f"{p}_md" for p in ("ola_c", "linguagem", "arquivos_c", "excecoes", "fatal", "desenrolar", "threads", "processos", "fim", "gerados", "biblio", "fluxos", "idioma_c", "costumes_c")]
NAS_DLLS = ["-D_DLL", "-D_MT", "-Xclang", "--dependent-lib=msvcrt", "-Wl,-nodefaultlib:libcmt"]

def rodar(*args): subprocess.run([str(a) for a in args], cwd=AQUI, check=True)

def programa(nome, saida, alvo, maquina, *opcoes, libs=()):
    obj = SAIDA / f"{saida}.obj"
    rodar("clang", f"--target={alvo}", "-O1", "-ffreestanding", "-fno-builtin", "-Wall", "-Wno-unused-function", "-c", nome, "-o", obj)
    rodar("lld-link", "-nodefaultlib", f"-machine:{maquina}", *opcoes, obj, *libs)

def dlls():
    """DLLs próprias e suas bibliotecas de importação. Todas pedem a mesma base, então quase todas são relocadas."""
    fontes = [AQUI / f for f in ("dll.c", "dll_cpp.cpp", "fraco.c", "apis.h", "apis.def", "compilar.py")]; marca = SAIDA / "dlls.ok"
    if marca.exists() and marca.stat().st_mtime > max(f.stat().st_mtime for f in fontes): return
    for nome, (dll, itens) in [*((n, (n, d[2])) for n, d in DLLS.items()), *SO_LIB.items()]:
        itens = [i for i in itens.split("|") if i]; def_ = lambda filtro: f"LIBRARY {dll}.dll\nEXPORTS\n" + "\n".join(filtro(i) for i in itens) + "\n"
        (SAIDA / f"{nome}.def").write_text(def_(lambda i: i.lstrip("-"))); (SAIDA / f"{nome}_lib.def").write_text(def_(lambda i: "" if i[0] == "-" else i.split("=")[0]))
        rodar("lld-link", "-lib", "-machine:x64", f"-def:{SAIDA / nome}_lib.def", f"-out:{SAIDA / nome}.lib")
    x64 = "x86_64-pc-windows-msvc"
    for nome, (opcoes, usa, _) in DLLS.items():
        obj = SAIDA / f"{nome}.obj"; rodar("clang", f"--target={x64}", "-O1", "-ffreestanding", "-fno-builtin", "-w", f'-DEU="{nome}"', *(f"-D{o}" for o in opcoes.split()), "-c", "dll.c", "-o", obj)
        rodar("lld-link", "-nodefaultlib", "-dll", "-entry:inicio", f"-def:{SAIDA / nome}.def", "-noimplib", f"-out:{SAIDA / nome}.dll", obj, SAIDA / "apis.lib", *(SAIDA / f"{u}.lib" for u in usa.split()))
    for nome, usa in FRACOS.items(): programa("fraco.c", nome, x64, "x64", "-entry:inicio", "-subsystem:console", f"-out:{SAIDA / nome}.exe", libs=[SAIDA / "apis.lib", SAIDA / f"{usa}.lib"])
    rodar("clang", f"--target={x64}", "-O1", "-fuse-ld=lld", "-shared", "-std=c++17", "-fexceptions", "-Wl,-noimplib", "dll_cpp.cpp", "-o", SAIDA / "dll_cpp.dll")
    marca.touch()

def compilar(so=()):
    SAIDA.mkdir(parents=True, exist_ok=True)
    for d in ("apis", "falta", "advapi32"): rodar("llvm-dlltool", "-m", "i386:x86-64", "-d", f"{d}.def", "-l", SAIDA / f"{d}.lib")
    x64 = "x86_64-pc-windows-msvc"; libs = [SAIDA / "apis.lib", SAIDA / "falta.lib"]
    if not so or {"dlls", "dlls_cpp", "modulos", "recursos"} & set(so): dlls()
    if not so or "recursos" in so:
        (SAIDA / "recursos.res").write_bytes(recursos.gerar())
        rodar("lld-link", "-nologo", "-dll", "-noentry", "-machine:x64", f"-out:{SAIDA / 'so_recursos'}.dll", SAIDA / "recursos.res")
    def puro(p): programa(f"{p}.c", p, x64, "x64", "-entry:inicio", "-subsystem:console", f"-out:{SAIDA / p}.exe", libs=libs)
    def em_c(p):
        fonte = [f"{p}.cpp", "-std=c++17", "-fexceptions"] if p.endswith("_cpp") else [f"{p.removesuffix('_md')}.c", *(NAS_DLLS if p in COM_DLL else ())]
        pronto = SAIDA / f"{p}.exe"  # C++ leva minutos com pouca memória: só refaz se algo mudou
        if pronto.exists() and pronto.stat().st_mtime > max(f.stat().st_mtime for f in (AQUI / fonte[0], *AQUI.glob("*.h"), AQUI / "compilar.py", *AQUI.glob("recursos.py"))): return
        rodar("clang", f"--target={x64}", "-O1", "-fuse-ld=lld", "-D_CRT_SECURE_NO_WARNINGS", "-Wall", "-Wno-infinite-recursion", "-Wno-unused-result", "-Wno-exceptions", *fonte, *(SAIDA / u if u.endswith((".lib", ".res")) else u for u in USA_DLLS.get(p, ())), "-o", SAIDA / f"{p}.exe")
    with concurrent.futures.ThreadPoolExecutor(3) as fila:  # poucos por vez: cada um usa bastante memória
        list(fila.map(lambda p: (puro if p in PROGRAMAS else em_c)(p), [p for p in PROGRAMAS + EM_C + COM_DLL if not so or p in so]))
    if so: return
    programa("ola.c", "fixo", x64, "x64", "-entry:inicio", "-subsystem:console", "-fixed", f"-out:{SAIDA / 'fixo'}.exe", libs=libs)
    programa("vazio.c", "vazia", x64, "x64", "-dll", "-noentry", f"-out:{SAIDA / 'vazia'}.dll")
    programa("vazio.c", "x86", "i686-pc-windows-msvc", "x86", "-entry:inicio", "-subsystem:console", "-safeseh:no", f"-out:{SAIDA / 'x86'}.exe")

if __name__ == "__main__": compilar(sys.argv[1:])
