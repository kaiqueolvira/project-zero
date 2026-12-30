"""Casos do `more` sem terminal para utilitarios.py. Caso: `more argumentos ## variável MORE ## arquivo da entrada`."""
import os, pathlib, random, re, subprocess
AQUI = pathlib.Path(__file__).resolve().parent
CASOS = [l for l in (AQUI / "utilitarios_mais.txt").read_text(encoding="utf-8").splitlines() if l]
u16 = lambda t: t.encode("utf-16-le")
ARQUIVOS = {
    "l": b"".join(b"l%d\r\n" % i for i in range(1, 8)), "c": b"c1\r\nc2", "t": b"a\tb\r\n\tx\r\n12345678\ty\r\n1234567\tz\r\n\xc3\xa9\tq\r\n", "lf": b"a\nb\n\nc", "cr": b"a\rb\r\r\nc\rd", "nul": b"a\0b\r\nc\0\0d\r\n",
    "ff": b"a\x0cb\r\n\x0c\r\nc\x0c\r\nd\r\n", "v": b"", "z": b"ab\x1acd\r\nef\r\n", "e": b"a\r\n\r\n\r\n\r\nb\r\n\r\n   \r\n\t\r\nc\r\n", "u": u16("\ufeffolá\r\n€b\r\n"), "u2": u16("abc\r\ndef\r\n"), "u8": "\ufeffolá\r\n".encode(),
    "alto": bytes(range(128, 256)) + b"\r\n", "ctl": bytes(x for x in range(1, 32) if x not in (9, 10, 13, 26)) + b"\x7f|\r\n", "longa": b"x" * 5000 + b"\r\n" + b"\ty" * 600 + b"\r\n", "um nome": b"espaco\r\n", "sem": b"abc", "tab": b"\x01\tb\r\nab\x08\tb\r\nab\rc\td\r\na\x0c\tb\r\n",
    "impar": u16("\ufeffab\r\nc") + b"A", "marca": b"\xff\xfe", "marca1": b"\xff\xfeA", "nada_u": u16("\ufeff\r\n"), "be": "\ufeffolá\r\n".encode("utf-16-be"), "enorme": b"x" * 65535 + b"\ty\r\nz\r\n", "enche": b"x" * 65535 + b"\r\ny\r\n", "unul": u16("\ufeffa\0b\r\nc\r\n"), "dois": b"a ", "a_n": b"a\n", "a_r": b"a\ra\ra\ra\r",
    "grande": b"ab cd\r\n" * 9000 + b"x", "grande_u": u16("ab cd\r\n" * 4000) + b"x", "meio_u": u16("ab cd\r\n" * 80) + b"ab" * 3000, "sp": b" \t \r\n\r\nx",
    "corte": u16("\ufeffq\r\n" + "x" * 2050 + "\r\nb\r\n"), "corte2": u16("\ufeff" + "x" * 2046), "corte3": u16("\ufeff" + "x" * 3000) + b"y", "largo": b"\x82\x07" * 3000 + b"a\n" + b"\x07", "zero": b"\x82\x07" * 200 + b"a\0" + b"\x82\x07" * 3000,
}


def preparar(pasta):
    (pasta / "pasta").mkdir(parents=True)
    for n, b in ARQUIVOS.items(): (pasta / n).write_bytes(b)


def rodar(pasta, exe, caso):
    args, variavel, entrada = (caso + " ## ## ").split("##")[:3]
    ambiente = {k: v for k, v in os.environ.items() if k != "MORE"}
    if variavel.strip(): ambiente["MORE"] = variavel.strip()
    entrada = entrada.strip()
    if entrada[:1] == "<": dados = {"stdin": open(pasta / entrada[1:], "rb")}  # um arquivo, e não um cano
    else: dados = {"input": (pasta / entrada).read_bytes() if entrada else b"e1\r\ne2\r\n"}
    original = exe.name.lower() == "system32"
    try: r = subprocess.run(args[:-1] if args[-1:] == " " else args, executable=str(exe / ("more.com" if original else "more.exe")), cwd=pasta, **dados, capture_output=True, timeout=30, env=ambiente, creationflags=0x08000000)
    except subprocess.TimeoutExpired: return exe.name, b"", b"passou de 30 s"
    s, e = r.stdout, r.stderr
    if re.match(rb"(Par.metro inv.lido|Op..o desconhecida) - ", s): s = b"OPCAO" + s.split(b"- ", 1)[1]
    elif len(s) > 300 and b"MORE [/" in s: s = b"AJUDA"
    limpo = str(pasta).encode("cp850", "replace")
    nome = re.search(rb"(?: ao arquivo |ler - )(.*)", e)
    return r.returncode, s, nome[1].replace(limpo, b"@").strip() if nome else b"ERRO" if e else b""


def sorteio_more(pasta, s):
    a = random.Random(s)
    letras = a.choice(["ab\r\n", "ab \t\r\n", "a\n", "a\0b\n", "a\r\r\n", " \t\r\n\n", "abc\t\r\n\x0b\x07\x08\x1a", "áé€\tb\r\n", "\u0761\u0782\n", "a中\r\n\t "])
    t = "".join(a.choice(letras) for _ in range(a.choice([0, 1, 2, 3, 4, 6, 8, 12, 20, 60, 300])))
    if a.random() < 0.5: t = re.sub("\r?\n", "\r\n", t)
    b = {0: lambda: u16(t), 1: lambda: u16("\ufeff" + t), 2: lambda: bytes(a.randrange(256) for _ in t), 3: lambda: u16("\ufeff" + t) + bytes([a.randrange(256)])}.get(a.randrange(8), lambda: t.encode("cp850", "replace"))()
    n = f"m{s}"; (pasta / n).write_bytes(b)
    ops = [x for x in ("/s", "/e", "/c", f"/t{a.choice([0, 1, 2, 3, 4, 5, 7, 9, 16, 99])}", f"+{a.choice([0, 1, 2, 3, 9])}") if a.random() < 0.25]
    if a.random() < 0.5: ops.append(n)
    a.shuffle(ops)
    return "more " + " ".join(ops) + " ## " + a.choice(["", "", "", "/s", "/t3", "+1", "/t2 /s"]) + " ## " + a.choice(["", "<"]) + n
