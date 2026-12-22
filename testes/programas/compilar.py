"""Compila os programas de teste com clang e lld-link, em target/programas.

Os de PROGRAMAS não usam SDK nem biblioteca C. Os de EM_C usam a biblioteca C do Visual Studio, embutida
no `.exe`; por isso os `.exe` ficam só em target e nunca entram no repositório.
"""
import pathlib, subprocess, sys
AQUI = pathlib.Path(__file__).resolve().parent
SAIDA = AQUI.parents[1] / "target/programas"
PROGRAMAS = ["ola", "retorno", "erros", "falta", "sistema", "arquivos"]
EM_C = ["ola_c", "linguagem", "arquivos_c"]

def rodar(*args): subprocess.run([str(a) for a in args], cwd=AQUI, check=True)

def programa(nome, saida, alvo, maquina, *opcoes, libs=()):
    obj = SAIDA / f"{saida}.obj"
    rodar("clang", f"--target={alvo}", "-O1", "-ffreestanding", "-fno-builtin", "-Wall", "-Wno-unused-function", "-c", nome, "-o", obj)
    rodar("lld-link", "-nodefaultlib", f"-machine:{maquina}", *opcoes, obj, *libs)

def compilar(so=()):
    SAIDA.mkdir(parents=True, exist_ok=True)
    for d in ("apis", "falta"): rodar("llvm-dlltool", "-m", "i386:x86-64", "-d", f"{d}.def", "-l", SAIDA / f"{d}.lib")
    x64 = "x86_64-pc-windows-msvc"; libs = [SAIDA / "apis.lib", SAIDA / "falta.lib"]
    for p in PROGRAMAS:
        if so and p not in so: continue
        programa(f"{p}.c", p, x64, "x64", "-entry:inicio", "-subsystem:console", f"-out:{SAIDA / p}.exe", libs=libs)
    for p in EM_C:
        if so and p not in so: continue
        rodar("clang", f"--target={x64}", "-O1", "-fuse-ld=lld", "-D_CRT_SECURE_NO_WARNINGS", "-Wall", f"{p}.c", "-o", SAIDA / f"{p}.exe")
    if so: return
    programa("ola.c", "fixo", x64, "x64", "-entry:inicio", "-subsystem:console", "-fixed", f"-out:{SAIDA / 'fixo'}.exe", libs=libs)
    programa("vazio.c", "vazia", x64, "x64", "-dll", "-noentry", f"-out:{SAIDA / 'vazia'}.dll")
    programa("vazio.c", "x86", "i686-pc-windows-msvc", "x86", "-entry:inicio", "-subsystem:console", "-safeseh:no", f"-out:{SAIDA / 'x86'}.exe")

if __name__ == "__main__": compilar(sys.argv[1:])
