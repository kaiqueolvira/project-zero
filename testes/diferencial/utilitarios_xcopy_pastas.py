"""Compara o `xcopy` em árvores pequenas: quais pastas ele cria, veste e apaga.

Uso: python utilitarios_xcopy_pastas.py   (antes: cargo build --release, em sistema/)
Caso: `árvore | argumentos ## respostas`. Um nome que acaba em `/` é uma pasta vazia, e `=22` são os atributos.
"""
import concurrent.futures, ctypes, os, pathlib, shutil, subprocess, sys, tempfile
AQUI = pathlib.Path(__file__).resolve().parent
NOSSO = AQUI.parents[1] / "target/sistema/x86_64-pc-windows-msvc/release/xcopy.exe"
WINDOWS = pathlib.Path(os.environ["SystemRoot"], "System32/xcopy.exe")
K = ctypes.windll.kernel32


def rodar(exe, caso):
    arvore, _, resto = caso.partition(" | "); args, _, respostas = resto.partition(" ## "); raiz = pathlib.Path(tempfile.mkdtemp())
    for i in arvore.split():
        nome, _, a = i.partition("="); f = raiz / nome.rstrip("/"); f.parent.mkdir(parents=True, exist_ok=True)
        if nome[-1] == "/": f.mkdir(exist_ok=True)
        else: f.write_text(nome)
        if a: K.SetFileAttributesW(str(f), int(a, 16))
    r = subprocess.run("xcopy " + args, executable=str(exe), cwd=raiz, input=respostas.encode(), capture_output=True, timeout=60, creationflags=0x08000000)
    ficou = [f"{f.relative_to(raiz).as_posix()}{'/' * f.is_dir()}={K.GetFileAttributesW(str(f)) & 0x27:x}" for f in sorted(raiz.rglob("*"))]
    for f in raiz.rglob("*"): K.SetFileAttributesW(str(f), 0x80)
    shutil.rmtree(raiz, ignore_errors=True)
    return r.returncode, " ".join(ficou)


def main():
    sys.stdout.reconfigure(encoding="utf-8"); casos = (AQUI / "utilitarios_xcopy_pastas.txt").read_text(encoding="utf-8").splitlines(); ruins = 0
    with concurrent.futures.ThreadPoolExecutor(8) as p:
        for c, w, n in zip(casos, p.map(lambda c: rodar(WINDOWS, c), casos), p.map(lambda c: rodar(NOSSO, c), casos)):
            if w != n: ruins += 1; print("FALHA", c, "\n   windows", *w, "\n   nosso  ", *n)
    print(f"xcopy em árvores: {len(casos)} casos, {ruins} diferenças"); sys.exit(ruins != 0)


if __name__ == "__main__": main()
