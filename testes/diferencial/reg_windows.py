"""Compara `lerreg` com o `reg import` do Windows em casos aleatórios.

Uso: python reg_windows.py [segundos] [semente]
Escreve só em HKCU\\Software\\BasculanteTeste, que apaga no fim.
"""
import pathlib, random, subprocess, sys, tempfile, time
import registro

RAIZ = pathlib.Path(__file__).resolve().parents[2]
LER = str(RAIZ / "target/release/lerreg.exe")
K = r"HKEY_CURRENT_USER\Software\BasculanteTeste"
PEDACOS = ['"', '"', '\\', '\\\\', '\\"', '=', '=', '-', '@', ';', ' ', '\t', ',', ',', ':', '(', ')', '[', ']',
           'dword:', 'dword:', 'hex:', 'hex:', 'hex(2):', 'hex(7):', 'hex(1):', 'hex(', 'hex', '0', '1', '41', '00', 'ff', 'g', 'x', 'é', '\\\r\n  ', '\r\n', '\n', '\r',
           '01,02', '00000001', '"a"="b"', '"n"=', '@=', '\0', '€', '\u3042', 'Ā', '\u2215', '\u221e', 'ｱ', 'Ａ', '\U0001F600', '\x85', '\x0b', '\u2028', '\xa0']
MODELOS = ['"a"="x"', '"a"=dword:0000002a', '"a"=hex:01,02,03', '"a"=hex(2):41,00,00,00', '"a"=hex(7):41,00,00,00,00,00', '@="p"',
           '"a"=-', '"a"=hex:01,\\\r\n  02,03', '"c\\\\d"="e\\"f"', '; nota', '"a"=hex(1):41', '"a"=hex(b):01,00,00,00,00,00,00,00',
           '"a"="x" ; nota', '[%K\\sub]', '[-%K\\sub]', '[-%K\\sub]\r\n"a"="x"', '"a"=hex(1):41,00', '"a"=hex(2):41,00,42']

def linha(r):
    s = r.choice(MODELOS)
    for _ in range(r.choice([0, 1, 1, 1, 2, 3])):
        i = r.randint(0, len(s)); p = r.choice(PEDACOS)
        s = s[:i] + p + s[min(len(s), i + r.choice([0, 0, 1, 2])):]
    return s

def comparar(corpos, antigo, codec, pasta):
    cab = "REGEDIT4" if antigo else "Windows Registry Editor Version 5.00"
    texto = cab + "\r\n\r\n" + "".join(f"[{K}\\{i:04}]\r\n" + c.replace("%K", f"{K}\\{i:04}") + f"\r\n[{K}\\{i:04}\\fim]\r\n" for i, c in enumerate(corpos))
    arq = pasta / "caso.reg"; arq.write_bytes(texto.encode(codec, "replace"))
    subprocess.run(["reg", "delete", K, "/f"], capture_output=True)
    win = subprocess.run(["reg", "import", str(arq)], capture_output=True).returncode
    real = registro.linhas(K)
    p = subprocess.run([LER, str(arq)], capture_output=True)
    pref = registro.esc(K)
    nosso = [l for l in p.stdout.decode("utf-8").split("\n") if l.upper().startswith(pref.upper())]
    a, b = set(real), set(nosso)
    ruins = {}
    for origem, conj in (("windows", a - b), ("nosso", b - a)):
        for l in conj:
            i = l[len(pref) + 6:len(pref) + 10]
            ruins.setdefault(i, []).append((origem, l[len(pref) + 6:]))
    return win, p.returncode, len(real), ruins

if __name__ == "__main__":
    sys.stdout.reconfigure(encoding="utf-8")
    limite = float(sys.argv[1]) if len(sys.argv) > 1 else 20
    semente = int(sys.argv[2]) if len(sys.argv) > 2 else 1
    r = random.Random(semente); t = time.time(); casos = 0; falhas = 0
    with tempfile.TemporaryDirectory() as d:
        try:
            while time.time() - t < limite:
                corpos = ["\r\n".join(linha(r) for _ in range(r.randint(1, 3))) for _ in range(200)]
                antigo = r.random() < 0.3; codec = r.choice(["utf-16", "cp1252"])
                w, n, tam, ruins = comparar(corpos, antigo, codec, pathlib.Path(d)); casos += 200
                if (w != 0) != (n != 0): print("retorno diferente", w, n)
                for i, difs in sorted(ruins.items()):
                    falhas += 1
                    if falhas <= 25: print("##", "REGEDIT4" if antigo else "v5", codec, repr(corpos[int(i)]) if i.isdigit() else i, *difs, sep="\n   ")
        finally:
            subprocess.run(["reg", "delete", K, "/f"], capture_output=True)
    print(f"{casos} casos, {falhas} divergentes, semente {semente}")
    sys.exit(falhas != 0)
