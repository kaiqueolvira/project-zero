"""NaN comum e sinalizador na matemática da ucrtbase: valor, errno e avisos, nossa contra a do Windows.

O sorteio de `biblioteca_c.py` quase nunca tira um sinalizador, e o Python pode mudar os bits; aqui os casos são fixos e em C."""
import collections, pathlib, subprocess, sys, tempfile
AQUI = pathlib.Path(__file__).parent; NOSSA = AQUI.parents[1] / "target/sistema/x86_64-pc-windows-msvc/release/ucrtbase.dll"

def main():
    falhas = 0
    with tempfile.TemporaryDirectory(ignore_cleanup_errors=True) as pasta:
        for nome, fonte, *op in (("32 bits", "nan_reais.c"), ("64 bits", "nan_reais.c", "-DDUPLA"), ("outras", "nan_outras.c")):
            exe = pathlib.Path(pasta, nome.replace(" ", "") + ".exe")
            subprocess.run(["clang", "-O1", "-w", *op, "-o", str(exe), str(AQUI / fonte)], check=True)
            a, b = (subprocess.run([str(exe), str(d)], capture_output=True, check=True).stdout.decode().splitlines() for d in ("ucrtbase.dll", NOSSA))
            assert len(a) == len(b) > 1000, (len(a), len(b))
            ruins = [(x, y) for x, y in zip(a, b) if x != y]; falhas += len(ruins)
            print(f"{nome}: {len(a)} casos, {len(ruins)} diferenças", dict(collections.Counter(x.split()[0] for x, _ in ruins)) or "")
            for x, y in ruins[:10]: print("  windows", x, "\n  nossa  ", y)
    return falhas != 0

if __name__ == "__main__": sys.stdout.reconfigure(encoding="utf-8"); sys.exit(main())
