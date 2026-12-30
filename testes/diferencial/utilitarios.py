"""Compara os nossos utilitários com os do Windows, os dois rodando no Windows.

Uso: python utilitarios.py [find|sort|where|hostname|attrib|tree|comp|fc|replace|more|xcopy] [quantos sorteios]
Antes: cargo build --release, em sistema/. A saída e o código têm de ser iguais. As mensagens têm
texto nosso (regra 1 do projeto): do canal de erro só se compara se houve mensagem, e os nomes nela.
"""
import concurrent.futures, ctypes, itertools, os, pathlib, random, re, subprocess, sys, tempfile
import utilitarios_mais as mais
import utilitarios_pares as pares
import utilitarios_troca as troca
import utilitarios_xcopy as xcopy
AQUI = pathlib.Path(__file__).resolve().parent
RAIZ = pathlib.Path(__file__).resolve().parents[2]
NOSSOS = RAIZ / "target/sistema/x86_64-pc-windows-msvc/release"
WINDOWS = pathlib.Path(os.environ["SystemRoot"], "System32")
SEM_JANELA = 0x08000000
JUNTOS = 6
UM = "\u0761\u0782"  # letras de linhas que a estatística acha ser UTF-16

ARQUIVOS = {
    "a.txt": b"um\r\ndois\r\nTres um\r\n\r\nquatro", "b.txt": b"UM\nx\ty\n\x00z um\r\num\r", "vazio.txt": b"",
    "c d.txt": b"um\r\n", "u16.txt": "\ufeffum\r\nação um\r\n".encode("utf-16-le"), "u8.txt": "\ufeffum ação\r\nx".encode(),
    "sem.txt": ("um\n" + UM * 9 + "\n").encode("utf-16-le"), "s.txt": b"banana\r\nAbacate\r\nabacate\r\n10\r\n9\r\n\r\nzebra\r\n\xe9gua\r\nBanana\r\na b\r\na-b\r\nab",
    "n.txt": b"b\na\r\nc\rd\n", "z.txt": b"b\x00z\r\na\x1ab\r\n", "longa.txt": b"q" * 5000 + b"a\r\nb", "aspas.txt": b'diz "um" e\r\num',
    "sub/a.txt": b"um\r\n", "sub/d.log": b"um", "bom.txt": b"\xff\xfe",
}
FIND = '''|"um"|"um" a.txt|um a.txt|"UM" a.txt|/i "UM" a.txt|"UM" /I a.txt|a.txt "um"|/v "um" a.txt|/c "um" a.txt|/n "um" a.txt|/c /n "um" a.txt|/v /c "um" a.txt
/c /v /n /i "UM" a.txt b.txt|"um" a.txt b.txt|"um" nao.txt|"um" nao.txt a.txt|"um" *.txt|"zz" a.txt|"" a.txt|/v "" a.txt|/c /v "" a.txt|"um|"um"a.txt|"um" "c d.txt"|/x "um" a.txt
/off "um" a.txt|/offline "um" a.txt|/offli "um" a.txt|/i/n "UM" a.txt|/vn "um" a.txt|-n "um" a.txt|"u""m" a.txt|"a""b"|"um" vazio.txt|/c "um" vazio.txt|"um" u16.txt|"um" u8.txt|"um" sem.txt
/? |/? "um" a.txt|"um" "dois" a.txt|"um" .|"um" *.zzz|"dois|"um" A.TXT|"um" .\\a.txt|"um" c:|/n|"um" /n|/N/V "um" a.txt|'um' a.txt|/c "um" b.txt nao.txt|"um" sub|"um" sub\\*|"um" sub/a.txt
"um" sub\\?.txt|"um" sub\\|"um" "a.txt" "a.txt"|"um" ???.txt|"um" ..\\t\\a.txt|"um" nul|"um" *|"um" con:|"um" a.txt:x|"um" a.*|"um" <a>|"um" sub a.txt|"um" sub nao.txt|"um" nao\\x.txt
""" a.txt|"u""m"|/c /c "um" a.txt|"um" /c/n a.txt|/ "um" a.txt|"/n" a.txt|"um"/n a.txt|/C:"um" a.txt|/i"UM" a.txt|um "um"|/?x|x /?|"/?"|"um" /? a.txt|"um" -?|"um" /of a.txt
"um" a.txt, b.txt|"um" "a.txt|"um" ""|"" ""|/v "" vazio.txt|"UM" "" a.txt|"um" *.zzz a.txt|/x /? "um"|/x um|"um" /x|/? "um|"um"" a.txt|a.txt "um" *.zzz|"um" a.txt sub\\*.zzz b.txt|"um" *.zzz *.yyy|"um" nao\\*.txt|"um" nao\\*|"um" nao\\* a.txt|"um" "/v"|"um" "/x"|"um" x"/v"|"um" "a/v"|"um" ""/v|"um" "/v" *.zzz|/x "um" "/v"|"um" "/v" /x|/? "um" "/v"|"um" a.txt nao\\*|"um" nao\\* nao\\*|"um" nao\\* /v|"um" *.zzz nao\\*|"um" a.txt nao\\* a.txt|"um" "" a.txt|"um" *.zzz /x|/x "um" *.zzz|"um" *.zzz "/v"|*.zzz|*.zzz "um"|nao\\* "um"|nao\\*|"um" *.zzz /?|"um" /? *.zzz|"um" *.zzz "a|/? "um" nao\\*|/? "um" nao\\* a.txt|/x "um" nao\\* a.txt|"um" nao\\* /x|"um" "*.zzz"|"um" "nao\\*" a.txt|"um" "nao\\*"|"um" "/*.zzz"|"um" nao\\*.txt *.zzz|"um" nao.txt *.zzz|/x *.zzz|/? "um"a.txt|/x "um|/x "um"a.txt|/? /x "um"|/x|/? um|""um"" a.txt|"""um""" aspas.txt|"um" bom.txt|"um" nao*\\a.txt
/v "um" longa.txt|/n "b" longa.txt|/n "a" longa.txt|/I/C "um"|/v/c "um"|"um" sub\\*.log nao.txt|a.txt|"um" *.TXT /c|"um" s?b|"um" sub*|/i "ÉGUA" s.txt|/i "AÇÃO" u8.txt u16.txt|"  um" a.txt|"um "'''
SORT = '''s.txt|/r s.txt|/R s.txt|/+2 s.txt|/+2 /r s.txt|/+0 s.txt|/+ s.txt|/+x s.txt|/+99 s.txt|/unique s.txt|/u s.txt|/uni s.txt|/C s.txt|/case_sensitive s.txt|/l C s.txt|/l c s.txt|/locale C s.txt
/l pt-BR s.txt|/m 200 s.txt|/m 100 s.txt|/m 160 s.txt|/m 159 s.txt|/m 1 s.txt|/m x s.txt|/rec 5 s.txt|/rec 128 s.txt|/t . s.txt|/t nada s.txt|/t "x"" s.txt|/t "x""y" s.txt|/t "x"""y" s.txt|n.txt|vazio.txt|z.txt|u16.txt|u8.txt|sem.txt|nao.txt|s.txt n.txt|/x s.txt|/?
|-r s.txt|/r/+2 s.txt|/r /r s.txt|/re s.txt|/b s.txt|/uniq /r s.txt|/uniq /case s.txt|/o|/+2|*.txt|.|"s.txt"|/unique /l C s.txt|s.txt /r|/case /l C s.txt|/o . s.txt|/o nao/o.txt s.txt|/+2x s.txt
/+-1 s.txt|/+1 /+2 s.txt|/l|/l C|/L s.txt|/l /r|/m|/m 200|/rec|/t|/m -5 s.txt|/m 0 s.txt|/m 200x s.txt|/rec 65535 s.txt|/rec 65536 s.txt|/rec 0 s.txt|-|/|/ s.txt|+2 s.txt|/reverso s.txt|/l "" s.txt|'s.txt'
s.txt/r|/r /? s.txt|/z /?|/? /z|sub|s?.txt|/r:s.txt|/+3 /+0 s.txt|/uniquex n.txt|/unicode n.txt|/unic n.txt|nul|/o nul n.txt|"" n.txt|""|/l C C|longa.txt|/rec 8000 longa.txt|/rec 5002 longa.txt|/rec 5001 longa.txt
/u u16.txt|/u u8.txt|/u sem.txt|/l C u16.txt|/l C /u u16.txt|/rec -1 s.txt|/+1 s.txt|"/r" s.txt|/"r" s.txt|s".txt"|/m|/+2 /uniq s.txt|/C /r s.txt|/uniq /C /r s.txt|"c d.txt"'''


# `@` é a pasta do teste. Depois de ` ## `, variáveis de ambiente.
ONDE = [n for l in (AQUI / "utilitarios_where.txt").read_text(encoding="utf-8").splitlines() for n in l.split("|")]
NOMES = ("a.txt b.txt c.exe c.cmd c sub/a.txt sub/fundo/a.txt sub/d.exe com_esp/a.txt p1/x.exe p1/x.bat p1/a.txt p2/x.exe p2/y.com p2/sem sub/a.txt.exe p3/oculto.exe "
         "p3/oculta/dentro.exe p3/.ponto p3/a.b.c p3/semext p3/x.exe.bat p3/x.exe p3/x.txt p3/ab.exe p3/abc p3/ação.exe p3/中.exe p3/a;b.txt p3/[a].txt p3/grande.bin p3/zero.bin p3/x.js "
         "p3/pasta.exe/n.txt p3/pasta.exe/z/n.txt p3/verao.bin").split()


def preparar_onde(raiz):
    for i, n in enumerate(NOMES):
        f = raiz / n.replace("_", " "); f.parent.mkdir(parents=True, exist_ok=True); f.write_bytes(b"1" * (i * 379)); os.utime(f, (1e9 + i * 5e6 + i, 1e9 + i * 5e6 + i))
    os.utime(raiz / "p3/abc", (86400 * 3,) * 2)
    dica = ctypes.windll.kernel32.SetFileAttributesW
    dica(str(raiz / "p3/oculto.exe"), 2); dica(str(raiz / "p3/oculta"), 6)
    subprocess.run(["cmd", "/c", "mklink", "/J", str(raiz / "p2/desvio"), str(raiz / "sub")], capture_output=True, check=True)


PASTAS = [l.split(" ", 1) for l in (AQUI / "utilitarios_pastas.txt").read_text(encoding="utf-8").splitlines()]
MARCADOS = {"b.txt": 0x23, "ambos.txt": 0x27, "sub/c.txt": 0x24, "sub/fundo/e.log": 0x80, "oculta": 2, "Zeta/s": 4}


def rodar_pastas(pasta, exe, nome, args):
    """`attrib` e `tree` mudam e mostram atributos: cada chamada tem a sua pasta, sempre com o mesmo nome."""
    kernel = ctypes.windll.kernel32
    with tempfile.TemporaryDirectory(dir=pasta, ignore_cleanup_errors=True) as unica:
        raiz = pathlib.Path(unica, "arvore")
        for n in "a.txt b.txt ambos.txt sub/c.txt sub/fundo/d.txt sub/fundo/e.log vazia/ Zeta/z.txt Zeta/s/ oculta/h.txt oculta/dentro/k.txt com_esp/i_j.txt pé/ação.txt pé/x/ sub/meio/y.txt".split():
            f = raiz / n.replace("_", " "); f.parent.mkdir(parents=True, exist_ok=True)
            f.mkdir() if n[-1] == "/" else f.write_bytes(b"1")
        subprocess.run(["cmd", "/c", "mklink", "/J", str(raiz / "desvio"), str(raiz / "sub")], capture_output=True, check=True)
        for n, v in MARCADOS.items(): kernel.SetFileAttributesW(str(raiz / n), v)
        r = subprocess.run(f"{exe} {args.replace('@', str(raiz))}", cwd=raiz, timeout=60, capture_output=True, stdin=subprocess.DEVNULL)
        todos = sorted(raiz.rglob("*")); ficou = " ".join(f"{f.relative_to(raiz)}={kernel.GetFileAttributesW(str(f)):x}" for f in todos)
        for f in todos: kernel.SetFileAttributesW(str(f), 128)
        os.rmdir(raiz / "desvio")
        limpo = lambda b: b.replace(str(raiz).encode("cp1252"), b"@").replace(str(raiz).upper().encode("cp1252"), b"@").replace(str(raiz)[2:].upper().encode("cp1252"), b"@")
        return r.returncode, limpo(r.stdout), r.stderr, ficou


def iguais_pastas(nome, args, w, n):
    if "/?" in args and len(w[1]) > 200: return len(n[1]) > 100 and w[0] == n[0]
    def linhas(b):
        l = b.split(b"\r\n")
        if nome == "tree" and len(l) > 3: l[0] = b""; l[1] = l[1][-9:]  # o cabeçalho é nosso; o número de série, não
        # Dos avisos, só o nome citado.
        return [b"aviso" + x.split(b" -", 1)[1].strip() if b" - " in x or x.endswith(b" -") else b"aviso" if re.match(rb"(N.o |Especifica|There|Unidade)", x) else x for x in l]
    return w[0] == n[0] and w[2:] == n[2:] and linhas(w[1]) == linhas(n[1])


def sorteio_pastas(nome, s):
    a = random.Random(s)
    alvo = a.choice(["", "", "*", "*.txt", "sub", "sub\\*", "s*", "?.txt", "oculta", "Zeta\\*", "*.log", "b.txt", "ambos.txt", "pé\\*", '"com esp\\*"', "f*", "nada", "sub\\fundo", "a*", "*o*", "sub\\fundo\\e.log", "."])
    if nome == "tree": partes = [a.choice(["", "sub", "Zeta", "oculta", "PÉ", '"com esp"', "sub\\", ".", "@", "vazia", "nada\\x"])] + [x for x in ("/f", "/a") if a.random() < 0.6]
    else: partes = [alvo] + [x for x in ("/s", "/d", "/l") if a.random() < 0.4] + ([a.choice("+-") + a.choice("rashoixpu") for _ in range(a.choice([1, 1, 2, 3, 4]))] if a.random() < 0.7 else [])
    a.shuffle(partes)
    return " ".join(x for x in partes if x)


def ambiente_onde(raiz, extra):
    e = {**os.environ, "PATH": "@\\p1;@\\p2;@\\nao", "PATHEXT": ".COM;.EXE;.BAT;.CMD", "VAR": "@\\p2;@\\p1", "UMA": "@\\sub", **extra}
    return {k: v.replace("@", str(raiz)) for k, v in e.items() if v != "-"}


DESDE = int(os.environ.get("SORTEIO", 0))  # primeiro sorteio: outro valor dá outros casos


def rodar(pasta, exe, nome, args, entrada=b""):
    ambiente = None
    if nome == "where":
        args, *extra = args.split(" ## "); pasta = pasta / "onde"; args = args.replace("@", str(pasta))
        ambiente = ambiente_onde(pasta, dict(x.split("=", 1) for x in extra))
    try: r = subprocess.run(f"{nome} {args}".rstrip(), executable=str(exe / f"{nome}.exe"), input=entrada, capture_output=True, cwd=pasta, env=ambiente, timeout=20, creationflags=SEM_JANELA)
    except subprocess.TimeoutExpired: return exe.name, b"", b"passou de 20 s"
    return r.returncode, r.stdout, r.stderr


def erro(e):
    """Do canal de erro, os nomes ASCII depois de traço ou nada."""
    linhas = [l for l in re.split(rb"[\r\n]+", e) if l]
    return [m[1] if (m := re.search(rb" - ([\x20-\x7e]*)$", l)) else b"" for l in linhas]


def iguais(nome, w, n):
    if w[1] and n[1] and all(f"{nome.upper()} [/".encode() in x[1] for x in (w, n)): return w[0] == n[0]  # a ajuda tem texto nosso
    if nome == "hostname" and w[1] and n[1] and w[0] == 1: return n[0] == 1
    if nome == "where" and w[0] < 2:  # os nomes citados, que o Windows também põe entre aspas
        citados = lambda e: re.findall(rb'"([^"]*)"', e)
        return w[:2] == n[:2] and citados(w[2]) == citados(n[2]) and bool(w[2]) == bool(n[2])
    e = erro(w[2]) == erro(n[2]) if nome == "find" else bool(w[2]) == bool(n[2])
    return w[:2] == n[:2] and e


def sorteio_find(s):
    a = random.Random(s)
    letras = a.choice(["ab\r\n", "abAB \n", "abcdefgh ijk\r\n", "aé\0\n", "ab\"\r\n", "çÇãÃéÉßæ\r\n", "a中€\n", UM + "\n", "ab\r\n\x1a\t"])
    t = "".join(a.choice(letras) for _ in range(a.choice([0, 1, 2, 3, 5, 9, 20, 60, 200])))
    b = {0: lambda: t.encode("utf-16-le"), 1: lambda: ("\ufeff" + t).encode("utf-16-le"), 2: lambda: bytes(a.randrange(256) for _ in t)}.get(a.randrange(8), lambda: t.encode("cp850", "replace"))()
    if a.random() < 0.1: b += b"\0"
    if a.random() < 0.08: b = b * a.choice([30, 70])
    procura = "".join(a.choice(letras) for _ in range(a.choice([1, 1, 1, 2, 3]))).translate({0: 97, 10: 98, 13: 97, 34: '""', 26: 97})
    op = " ".join(x for x in ("/v", "/c", "/n", "/i") if a.random() < 0.4)
    partes = [op, f'"{procura}"']; a.shuffle(partes)
    return " ".join(partes), b, a.random() < 0.5


def sorteio_aspas(s):
    a = random.Random(s)
    return "".join(a.choice(a.choice(['"', 'um', ' ', 'a.txt', '/n', '""', '" ', ' "', '/v', 'b.txt', '\t'])) if a.random() < 0.05 else a.choice(['"', 'um', ' ', 'a.txt', '/n', '""', '" ', ' "', '/v', ' b.txt', '\t']) for _ in range(a.randrange(1, 8)))


def sorteio_sort(s):
    a = random.Random(s)
    letras = a.choice(["ab\n", "abAB\n\n", "aábcçdeéê -\r\n", "aé\0\n\n", "çÇãÃéÉßæÆñ'-\n\n", "a中€\n", "0123456789.,\n", UM + "\n", "zZyY _.\n\n", "ab\n\x1a\t\t\n\n\n"])
    t = "".join(a.choice(letras) for _ in range(a.choice([0, 1, 2, 5, 9, 20, 60, 200, 900])))
    if a.random() < 0.5: t = t.replace("\n", "\r\n")
    b = {0: lambda: t.encode("utf-16-le"), 1: lambda: ("\ufeff" + t).encode("utf-16-le"), 2: lambda: bytes(a.randrange(256) for _ in t)}.get(a.randrange(9), lambda: t.encode("cp850", "replace"))()
    ops = ["/r", "/c", "/uniq", f"/+{a.randrange(1, 5)}", "/l C", "/u"]
    return " ".join(x for x in ops if a.random() < 0.25), b, a.random() < 0.3


def sorteio_where(s):
    a = random.Random(s)
    def nome():
        n = a.choice(NOMES).replace("_", " ").split("/")[-1]
        for _ in range(a.choice([0, 0, 1, 1, 2, 3])):
            i = a.randrange(len(n) + 1); n = n[:i] + a.choice(["*", "?", "*", "?", ".", ""]) + n[i + a.choice([0, 1, 1, 2]):]
        return n if a.random() < 0.7 else n.split(".")[0] or "x"
    def um(raiz):
        n = nome()
        if not raiz and a.random() < 0.5: n = a.choice(["p1", "p3", "p1;p2", "p3;p1;sub", "p1;P1", "$VAR", "$UMA", "$NAO", ".", "sub\\fundo", "p2\\..", "@\\p3", "p3\\", "$PATH"]) + ":" + n
        return f'"{n}"' if n != "" else "x"
    raiz = a.random() < 0.3
    partes = [um(raiz) for _ in range(a.choice([1, 1, 1, 2, 3]))] + [x for x in ("/f", "/t", "-Q") if a.random() < 0.12]
    if raiz: partes.append("/r " + a.choice([".", "p3", "sub", "p2", "@", "@\\p3\\pasta.exe", "sub\\..\\p3"]))
    a.shuffle(partes)
    return " ".join(partes) + a.choice(["", "", "", " ## PATHEXT=.exe;.b?t;.*", " ## PATHEXT=-", " ## PATH=p3;.;sub", " ## PATHEXT=.txt;.exe"]), b"", False


def repetidas(args, w, n):
    """D4 da spec: em `/unique /u` o Windows compara memória não preenchida e deixa passar repetidas."""
    if not (re.search("/uniq", args) and re.search(r"/u( |$|ni?( |$))", args)) or w[0] or n[0]: return False
    a, b = ([x for x, _ in itertools.groupby(t[1].decode("utf-16-le", "replace").lower().split("\r\n"))] for t in (w, n))
    return a == b and len(w[1]) > len(n[1])


def main():
    sys.stdout.reconfigure(encoding="utf-8")
    quais = [a for a in sys.argv[1:] if not a.isdigit()] or ["find", "sort", "where", "hostname", "attrib", "tree", "comp", "fc", "replace", "more", "xcopy"]
    sorteios = next((int(a) for a in sys.argv[1:] if a.isdigit()), 400)
    falhas = 0
    with tempfile.TemporaryDirectory() as raiz:
        pasta = pathlib.Path(raiz, "t")
        for n, b in ARQUIVOS.items():
            (pasta / n).parent.mkdir(parents=True, exist_ok=True); (pasta / n).write_bytes(b)
        if "where" in quais: preparar_onde(pasta / "onde")
        def fixo(c):
            nome, args = c
            entrada = b"um ENTRADA\r\nb\r\na"
            return nome, args, entrada, *(rodar(pasta, e, nome, args, entrada) for e in (WINDOWS, NOSSOS))
        def sorteado(c):
            nome, s = c
            if nome == "aspas": args = sorteio_aspas(s); return "find", args, b"um\r\na", *(rodar(pasta, e, "find", args, b"um\r\na") for e in (WINDOWS, NOSSOS))
            args, b, arquivo = {"find": sorteio_find, "sort": sorteio_sort, "where": sorteio_where}[nome](s)
            entrada = b
            if arquivo:
                (pasta / f"x{s}.bin").write_bytes(b); args += f" x{s}.bin"; entrada = b""
            r = nome, args, b, *(rodar(pasta, e, nome, args, entrada) for e in (WINDOWS, NOSSOS))
            if arquivo: (pasta / f"x{s}.bin").unlink()
            return r
        def saida(nome_s):  # `sort /o`
            r = []
            for e in (WINDOWS, NOSSOS):
                o = pasta / f"o{nome_s[0]}{e == NOSSOS}.txt"; c = rodar(pasta, e, "sort", f"{nome_s[1]} /o {o.name}"); r.append((c[0], o.read_bytes() if o.exists() else None, c[2]))
            return "sort", nome_s[1] + " /o", b"", *r
        with concurrent.futures.ThreadPoolExecutor(JUNTOS) as fila:
            for nome in [q for q in quais if q in ("attrib", "tree")]:
                original = WINDOWS / ("tree.com" if nome == "tree" else "attrib.exe")
                casos = [a for q, a in PASTAS if q == nome] + [sorteio_pastas(nome, s) for s in range(DESDE, DESDE + sorteios)]
                ambos = lambda c: (c, *(rodar_pastas(pasta, e, nome, c) for e in (original, NOSSOS / f"{nome}.exe")))
                feitos = list(fila.map(ambos, casos)); ruins = [f for f in feitos if not iguais_pastas(nome, *f)]; falhas += len(ruins)
                for c, w, n in ruins[:12]:
                    print(f"FALHA {nome} {c}\n   windows {w[0]} {w[1][:400]}\n   nosso   {n[0]} {n[1][:400]}")
                    if w[3] != n[3]: print("   ficou  ", [x for x in zip(w[3].split(), n[3].split()) if x[0] != x[1]][:6])
                print(f"{nome}: {len(feitos)} casos, {len(ruins)} diferenças")
            if {"comp", "fc"} & {*quais}: pares.preparar(pasta / "pares")
            if "more" in quais: mais.preparar(pasta / "mais")
            for nome in [q for q in quais if q in ("comp", "fc", "replace", "more", "xcopy")]:
                modulo, lugar = {"replace": (troca, pasta), "more": (mais, pasta / "mais"), "xcopy": (xcopy, pasta)}.get(nome, (pares, pasta / "pares"))
                casos = [c for c in modulo.CASOS if c.split()[0] == nome]
                casos += [troca.sorteio_replace(s) if nome == "replace" else mais.sorteio_more(lugar, s) if nome == "more" else xcopy.sorteio(s) if nome == "xcopy" else pares.sorteio_comp(s) if nome == "comp" else pares.sorteio_fc(pasta / "pares", s) for s in range(DESDE, DESDE + sorteios)]
                feitos = list(fila.map(lambda c: (c, *(modulo.rodar(lugar, e, c) for e in (WINDOWS, NOSSOS))), casos))
                ruins = [f for f in feitos if f[1] != f[2]]; falhas += len(ruins)
                for c, w, n in ruins[:int(os.environ.get("MOSTRAR", 12))]:
                    i = max(0, len(os.path.commonprefix([w[1], n[1]])) - 60)
                    print(f"FALHA {c}\n   windows {w[0]} {w[1][i:i + 260]} {w[2][:120]}\n   nosso   {n[0]} {n[1][i:i + 260]} {n[2][:120]}")
                    if w[3:] != n[3:]: print("   ficou w", sorted({*str(w[3]).split("; ")} - {*str(n[3]).split("; ")})[:8], "\n   ficou n", sorted({*str(n[3]).split("; ")} - {*str(w[3]).split("; ")})[:8])
                print(f"{nome}: {len(feitos)} casos, {len(ruins)} diferenças")
            for nome in [q for q in quais if q not in ("attrib", "tree", "comp", "fc", "replace", "more", "xcopy")]:
                casos = [a for l in {"find": FIND, "sort": SORT, "where": "", "hostname": "|x|/?|-?|-s nome|/x|\"\"|/? x|x /?"}[nome].split("\n") for a in l.split("|")]
                if nome == "where": casos = ONDE
                feitos = list(fila.map(fixo, [(nome, a) for a in casos])) + list(fila.map(sorteado, [(nome, s) for s in range(DESDE, DESDE + sorteios * (nome != "hostname"))]))
                if nome == "find": feitos += list(fila.map(sorteado, [("aspas", s) for s in range(DESDE, DESDE + sorteios)]))
                if nome == "sort": feitos += list(fila.map(saida, enumerate(["s.txt", "/u n.txt", "nao.txt", "vazio.txt", "/r u16.txt", "/x s.txt", "longa.txt"])))
                ruins = [f for f in feitos if not iguais(nome, f[3], f[4])]
                sabidas = [f for f in ruins if nome == "sort" and repetidas(f[1], f[3], f[4])]
                ruins = [f for f in ruins if f not in sabidas]
                falhas += len(ruins)
                if sabidas: print(f"{nome}: {len(sabidas)} casos em que o Windows não tirou todas as repetidas (D4 da spec)")
                for _, args, b, w, n in ruins[:12]:
                    i = max(0, len(os.path.commonprefix([w[1] or b"", n[1] or b""])) - 40) // 2 * 2  # perto de onde difere
                    print(f"FALHA {nome} {args}  entrada {b[:60]}\n   windows {w[0]} {(w[1] or b'')[i:i + 160]} {w[2][:90]}\n   nosso   {n[0]} {(n[1] or b'')[i:i + 160]} {n[2][:90]}")
                print(f"{nome}: {len(feitos)} casos, {len(ruins)} diferenças")
    sys.exit(falhas != 0)


if __name__ == "__main__":
    main()
