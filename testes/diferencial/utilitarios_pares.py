"""Casos do `comp` e do `fc` para utilitarios.py. As mensagens têm texto nosso: as dos dois lados viram os mesmos sinais, e o resto da saída tem de ser igual byte a byte."""
import ctypes, pathlib, random, re, subprocess, tempfile
AQUI = pathlib.Path(__file__).resolve().parent
CASOS = [l for l in (AQUI / "utilitarios_pares.txt").read_text(encoding="utf-8").splitlines() if l]
linhas = lambda n, f: b"".join(f(i) for i in range(1, n + 1) if f(i))
ABC = b"um\r\ndois\r\ntres\r\n"
ARQUIVOS = {
    "a.txt": ABC, "a2.txt": ABC, "b.txt": b"um\r\ndoiz\r\ntres\r\n", "c.txt": ABC + b"quatro\r\n", "v.txt": b"", "v2.txt": b"", "M.txt": ABC.upper(), "x.bin": bytes(range(256)), "y.bin": bytes(range(255, -1, -1)),
    "lf.txt": b"um\ndois\ntres\n", "so.txt": ABC[:-2], "p/a.txt": ABC, "p/b.txt": b"outro\r\n", "tab.txt": b"um\tdois\r\n", "esp.txt": b"um      dois\r\n", "esp2.txt": b"um dois  \r\n", "l1.txt": linhas(30, lambda i: b"l%d\r\n" % i),
    "l2.txt": linhas(30, lambda i: b"" if i in (5, 20) else b"l%d\r\n" % i), "l3.txt": linhas(30, lambda i: (b"muda %d\r\n" if i in (3, 4, 15, 28) else b"l%d\r\n") % i), "c1.txt": b"um\ndois\ntres", "c2.txt": b"um\ndois\ntres\n",
    "so1.txt": b"um\r\ndois\r\ntres", "g1.txt": b"A\xe3\xc3b", "g2.txt": b"a\xc3\xe3B", "r1.txt": b"a\rb\rc", "r2.txt": b"a\rx\ry", "v/z.txt": b"1", "sub/k/x": b"1", "ã.txt": b"1", "linhas.txt": b"1", "sem": b"1", "p/sem": b"2", "sem2": b"2",
    "um.dois.tres": b"1", "z.bin": bytes([0, 7, 8, 9, 10, 13, 26, 27, 128]), "y2.bin": bytes([255, 128, 130, 196, 179, 159, 160, 170, 240]), "com esp.txt": b"1", "x.obj": b"1", "x.sys": b"1", "x.lib": b"1", "x.dll": b"1", "a.bin.txt": b"1",
    "x.exe": b"MZab", "y.exe": b"MZac", "x.com": b"a", "x2.com": b"b", "oculto.txt": b"1",
}
# (no Windows, nosso, sinal)
SINAIS = [(re.compile(w.encode("cp1252"), re.M), re.compile(n.encode("cp1252"), re.M), s) for w, n, s in [
    (r"^Comparando (?:os arquivos )?(.*) e (.*?)(?:\.\.\.)?(?=\r\n)", r"^Comparando (.*?) com (.*?):?(?=\r\n)", rb"<PAR \1|\2>"), (r"^Compara..o de .* correta", "^Conteúdo igual", b"<IGUAL>"), (r"^FC: nenhuma .*(?=\r)", r"^FC: sem diferenças(?=\r)", b"<IGUAL>"),
    (r"^Erro de .* em (?=OFF|LIN)", "^Diferença em ", b"<DIF>"), (r"^Os arquivos possuem .*(?=\r)", r"^Os tamanhos .*(?=\r)", b"<TAM>"), (r"^10 .*(?=\r)", r"^10 dif.*(?=\r)", b"<DEZ>"), (r"^(Arquivo.) s. possui", "^(Arquivo.) só tem", rb"\1 TEM"),
    (r"^N.o . poss.vel loc[^:]*:", "^Arquivo não encontrado:", b"<NAO>"), (r"^Op..o inv.lida - ", "^Opção desconhecida - ", b"<OPC>"), (r"^Sintaxe .*(?=\r)", r"^Linha de comando .*(?=\r)", b"<SINT>"), (r"^Argumento num.*:", "^Número incorreto:", b"<NUM>"),
    (r"^O formato .*(?=\r)", r"^Use /n.*(?=\r)", b"<FMT>"), (r"^Final de .*(?=\r)", r"^A entrada acabou .*(?=\r)", b"<FIM>"), (r"^N.o foi poss.vel exp.*\r\n.*(?=\r)", r"^Faltam letras .*\r\n.*(?=\r)", b"<CORINGA>"), (r"^Erro ao tentar .*(?=\r)", r"^Os arquivos são dif.*(?=\r)", b"<LONGE>"),
    (r"^FC: (.*) . maior que ", r"^FC: (.*) é maior que ", rb"<MAIOR \1>"), (r"^FC: n.o . poss.vel abrir (.*) - .*(?=\r)", r"^FC: arquivo não encontrado: (.*)(?=\r)", rb"<NAO \1>"), (r"^FC: Op..o .*(?=\r)", r"^FC: opção .*(?=\r)", b"<OPC>"),
    (r"^FC: n.mero .*(?=\r)", r"^FC: faltam .*(?=\r)", b"<POUCOS>"), (r"^FC: op..es .*(?=\r)", r"^FC: essas .*(?=\r)", b"<JUNTAS>"), (r"^FC: mem.*(?=\r)", r"^FC: mem.*(?=\r)", b"<MEM>"),
    (r"Deseja .*?\? ", r"Comparar mais .*?\? ", b"<MAIS>"), (r"Nome do p.*?: ", "Primeiro arquivo: ", b"<N1>"), (r"Nome do s.*?: ", "Segundo arquivo: ", b"<N2>"), (r"Op..o: ", "Opção: ", b"<OP>")]]


def preparar(raiz):
    for n, b in ARQUIVOS.items():
        (raiz / n).parent.mkdir(parents=True, exist_ok=True); (raiz / n).write_bytes(b)
    (raiz / "sorteios").mkdir()
    ctypes.windll.kernel32.SetFileAttributesW(str(raiz / "oculto.txt"), 2)


def sinais(b, nosso):
    for r in SINAIS: b = r[nosso].sub(r[2], b)
    return b


def rodar(raiz, exe, linha):
    linha, _, entrada = linha.partition(" ## "); nome, _, args = linha.partition(" ")
    arquivo = entrada[:1] == "@"; entrada = entrada.lstrip("@").replace("~", "\r\n").encode("cp850"); canal = {"input": entrada}
    with tempfile.TemporaryFile() as f:
        if arquivo: f.write(entrada); f.seek(0); canal = {"stdin": f}  # de arquivo; se não, de pipe
        try: r = subprocess.run(linha, executable=str(exe / f"{nome}.exe"), cwd=raiz, capture_output=True, timeout=20, creationflags=0x08000000, **canal)
        except subprocess.TimeoutExpired: return "PAROU", b"", b""
    nosso = "System32" not in str(exe); s = r.stdout
    if "/?" in args and len(s) > 300: s = b"<AJUDA>"
    return r.returncode, sinais(s, nosso), sinais(r.stderr, nosso)


def nome(a): return a.choice(["a.txt", "b.txt", "c.txt", "a2.txt", "M.txt", "p", "p\\", "sem", "nada", "um.dois.tres", "*.txt", "a*.txt", "?.txt", "*", "*.*", "p\\*", "b?.txt", "*.", "s*", "a*", "???.txt", "p\\*.txt", "l1.txt", "lf.txt", "v.txt", "so.txt", "A.TXT", ".", "z.bin", "*.bin", "a?.*", "\"com esp.txt\"", "*.t?t", "u*.d*", "um.*.x", "x.*", "?em", "r1.txt"])


def sorteio_comp(s):
    a = random.Random(s); partes = [nome(a) for _ in range(a.choice([2, 2, 2, 2, 2, 1, 0, 3]))]
    ops = lambda l: [a.choice(l) for _ in range(a.choice([0, 0, 1, 1, 2, 3]))]
    # Com só o CRLF das nossas perguntas, a entrada curta leva ao fim inesperado.
    partes += ops(["/d", "/a", "/l", "/c", "/n=1", "/n=3", "/n=99", "/n", "/off", "/M", "/m", "/x", "/n=x"]) + ["/m"] * (a.random() < 0.6); a.shuffle(partes)
    ent = "".join(a.choice(["s", "n", "s", "a.txt", "b.txt", "c.txt", "", "", "/d", "/a", "/l", "/c", "/n=2", "/n", "/m", "x", nome(a).strip('"')]) + "~" for _ in range(a.choice([0, 3, 6, 12, 20])))
    if a.random() < 0.3 and ent: ent = ent[:-1]
    return "comp " + " ".join(partes) + " ## " + a.choice(["", "@"]) + ent


def sorteio_fc(raiz, s):
    a = random.Random(s)
    if a.random() < 0.3:
        partes = [nome(a) for _ in range(a.choice([2, 2, 2, 2, 1, 3]))] + [a.choice(["/a", "/b", "/c", "/l", "/n", "/t", "/w", "/u", "/1", "/3", "/lb", "/lb3", "/x", "/off", "/N"]) for _ in range(a.choice([0, 1, 2, 3]))]
        a.shuffle(partes); return "fc " + " ".join(partes)
    letras = a.choice([["a", "b", "c"], list("abcdefghijklmnop"), ["", "a", " a", "a ", "a\tb", "a b", "a  b", "\t"], ["ab", "AB", "aB", "ã", "Ã", "ç", "Ç", "é"], ["", "\0", "\r", "x" * 126, "x" * 127, "x" * 128, "x" * 300, "x" * 125 + "\ta", "\t" * 17 + "k"]])
    um = [a.choice(letras) for _ in range(a.choice([0, 3, 9, 30, 130]))]; dois = um[:]
    for _ in range(a.choice([0, 1, 2, 5, 9])):
        k = a.randrange(len(dois) + 1); dois[k:k + a.choice([0, 1, 1, 2])] = [a.choice(letras + ["X", "Y"]) for _ in range(a.choice([0, 1, 1, 3]))]
    if a.random() < 0.2: dois = [a.choice(letras + ["X"]) for _ in range(a.choice([1, 3, 8, 20, 40]))]
    ops = [x for x in ("/a", "/c", "/l", "/n", "/t", "/w", "/b", "/u", f"/{a.randrange(6)}", f"/lb{a.randrange(1, 14)}") if a.random() < (0.05 if x in ("/b", "/u") else 0.2)]
    fim = a.choice(["\r\n", "\r\n", "\n"]); cod = "utf-16-le" if "/u" in ops and a.random() < 0.8 else "cp850"
    for n, t in (("a", um), ("b", dois)): (raiz / f"sorteios/x{s}{n}").write_bytes((fim.join(t) + a.choice(["", fim])).encode(cod))
    return f"fc {' '.join(ops)} sorteios\\x{s}a sorteios\\x{s}b"
