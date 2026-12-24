"""Casos do `replace` para utilitarios.py: cada um roda numa árvore nova, e o que fica no disco também se compara."""
import ctypes, os, pathlib, random, re, subprocess, tempfile
AQUI = pathlib.Path(__file__).resolve().parent
CASOS = [l for l in (AQUI / "utilitarios_troca.txt").read_text(encoding="utf-8").splitlines() if l]
# nome: conteúdo, hora e atributos
ARVORE = {
    "o/a.txt": ("novo a", 2000, 32), "o/b.txt": ("novo b", 1000, 32), "o/c.txt": ("novo c", 2000, 32), "o/i.txt": ("novo i", 1500, 32), "o/R.log": ("novo r", 2000, 33), "o/h.log": ("novo h", 2000, 34), "o/s/a.txt": ("fundo", 2000, 32), "o/sem": ("novo sem", 2000, 0x80),
    "d/a.txt": ("velho", 1500, 32), "d/b.txt": ("velho", 1500, 32), "d/i.txt": ("velho", 1500, 32), "d/z.txt": ("z", 1500, 32), "d/s/a.txt": ("velho", 1500, 32), "d/s/t/c.txt": ("velho", 1500, 32), "d/r.log": ("velho", 1500, 32), "d/x/b.txt": ("velho", 1500, 32),
    "g/a.txt": ("so le", 1500, 33), "g/b.txt": ("velho", 1500, 32), "g/s/c.txt": ("so le", 2500, 33), "k/a.txt": ("oculto", 1500, 34), "k/b.txt": ("sistema", 1500, 36), "v/": 0, "com esp/a.txt": ("velho", 1500, 32), "e/a.txt/": 0, "a.txt": ("raiz", 1200, 32), "ç/ã.txt": ("velho", 1500, 32), "o/ã.txt": ("novo ã", 2000, 32),
}
SINAIS = [(re.compile(w.encode("cp1252"), re.M), re.compile(n.encode("cp1252"), re.M), s) for w, n, s in [
    (r"^Nenhum arquivo (subs|adic)titu.do|^Nenhum arquivo (adic)ionado|^Nenhum arquivo (subs)titu.do", r"^Nada foi (subs)tituído|^Nada foi (adic)ionado", b"<ZERO>"), (r"Substituindo (?=@)", "Troca (?=@)", b"<SUB>"), (r"Adicionando (?=@)", "Novo (?=@)", b"<ADD>"),
    (r"^(\d+) arquivo\(s\) subst.*(?=\r)", r"^Trocados: (\d+)(?=\r)", rb"<N \1>"), (r"^(\d+) arquivo\(s\) adic.*(?=\r)", r"^Novos: (\d+)(?=\r)", rb"<N \1>"), (r"Deseja substituir (.*?)\? \(S/N\) ", r"Trocar (.*?)\? \(S/N\) ", rb"<P \1>"), (r"Deseja adicionar (.*?)\? \(S/N\) ", r"Incluir (.*?)\? \(S/N\) ", rb"<P \1>"),
    (r"^Pressione .*(?=\r)", "^Aperte .*(?=\r)", b"<TECLA>"), (r"^Caminho de .*(?=\r)", "^Falta .*(?=\r)", b"<FALTA>"), (r"^Nenhum arquivo encontrado - ", "^Arquivo não encontrado - ", b"<NAO>"), (r"^Caminho n.o enc.* - ", "^Pasta não encontrada - ", b"<PASTA>"), (r"^Op..o inv.lida - ", "^Opção desconhecida - ", b"<OPC>"),
    (r"^Combina..o .*(?=\r)", "^Essas opções .*(?=\r)", b"<JUNTAS>"), (r"^Acesso negado - ", "^Sem acesso - ", b"<NEGADO>"), (r"^Erro Estendido (\d+)", r"^Erro (\d+)", rb"<ERRO \1>")]]


def rodar(pasta, exe, linha):
    dica = ctypes.windll.kernel32
    linha, _, entrada = linha.partition(" ## "); nome, _, args = linha.partition(" ")
    arquivo = entrada[:1] == "@"; entrada = entrada.lstrip("@").replace("~", "\r\n").encode("cp850"); canal = {"input": entrada}
    with tempfile.TemporaryDirectory(dir=pasta, ignore_cleanup_errors=True) as unica, tempfile.TemporaryFile() as f:
        raiz = pathlib.Path(unica, "arvore")
        for n, v in ARVORE.items():
            p = raiz / n; p.parent.mkdir(parents=True, exist_ok=True)
            if n[-1] == "/": p.mkdir(parents=True); continue
            p.write_text(v[0], encoding="cp1252"); os.utime(p, (1.7e9 + v[1],) * 2); dica.SetFileAttributesW(str(p), v[2])
        if arquivo: f.write(entrada); f.seek(0); canal = {"stdin": f}
        try: r = subprocess.run(linha, executable=str(exe / f"{nome}.exe"), cwd=raiz, capture_output=True, timeout=20, creationflags=0x08000000, **canal); r = r.returncode, r.stdout, r.stderr
        except subprocess.TimeoutExpired: r = "PAROU", b"", b""
        todos = sorted(raiz.rglob("*")); ficou = {}
        for p in todos:
            n = str(p.relative_to(raiz)).replace("\\", "/"); a = dica.GetFileAttributesW(str(p))
            if p.is_file():
                e = (p.read_text(encoding="cp1252"), round(p.stat().st_mtime - 1.7e9), a)
                if e != tuple(ARVORE.get(n, ())): ficou[n] = e
            elif n + "/" not in ARVORE and not any(k.startswith(n + "/") for k in ARVORE): ficou[n] = a
            dica.SetFileAttributesW(str(p), 128)
        nosso = "System32" not in str(exe)
        def limpo(b):
            for pg in ("cp850", "cp1252"): b = b.replace(str(raiz).encode(pg), b"@")
            for s in SINAIS: b = s[nosso].sub(s[2], b)
            return b"<AJUDA>" if "/?" in args and len(b) > 300 else b
        return r[0], limpo(r[1]), limpo(r[2]), str(ficou).encode()


def sorteio_replace(s):
    a = random.Random(s)
    de = a.choice(["o\\*.txt", "o\\*.txt", "o\\*", "o\\a.txt", "o\\?.log", "o\\*.log", "o", "o\\", "o\\nada", "nada\\x", "o\\s\\*", "a.txt", "*.txt", "o\\sem", "*", "o\\*.*", '"o\\a.txt"', "o\\b.txt", "nul", "g\\*.txt", "k\\*", "o\\ã.txt", "v\\*"])
    para = a.choice(["d", "d", "d", "g", "k", "v", "e", ".", "d\\", "d\\s", '"com esp"', "nada", "d\\a.txt", "", "D", "d\\..", "o", "ç", "d\\."])
    ops = [a.choice(["/a", "/p", "/r", "/s", "/w", "/u"]) for _ in range(a.choice([0, 0, 1, 1, 2, 3]))]
    if a.random() < 0.15: ops.append(a.choice(["/x", "/pr", "/ap", "/aa", "/ru", "/S", "/", "/r/s", "/rx", "/xr", "/rpr", "x", "-r", "-pr", "-a/r", "/r-p", "-x", "-", "/?", "/us"]))
    partes = [x for x in (de, para) if x]
    for o in ops: partes.insert(a.choice([len(partes)] * 3 + [0, 1]), o)
    ent = "".join(a.choice(["s", "n", "s", "n", "S", "N", "sim", "nao", "x", "", " s", "y"]) + "~" for _ in range(a.choice([0, 1, 3, 6, 9])))
    if a.random() < 0.3 and ent: ent = ent[:-1]
    return "replace " + " ".join(partes) + " ## " + a.choice(["", "@"]) + ent
