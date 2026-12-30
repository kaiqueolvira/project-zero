"""Casos do `xcopy` para utilitarios.py, cada um numa árvore nova.

Caso: `xcopy argumentos ## respostas %% variável COPYCMD`. `@` é a pasta do teste e `~`, ENTER.
As respostas vêm por um cano ou, começando por `<`, de um arquivo.
"""
import ctypes, os, pathlib, random, re, shutil, subprocess, tempfile
AQUI = pathlib.Path(__file__).resolve().parent
CASOS = ["xcopy " + l for l in (AQUI / "utilitarios_xcopy.txt").read_text(encoding="utf-8").splitlines() if l]
# nome: conteúdo, atributos, dias depois de 1/1/2020
ARVORE = {
    "o/a.txt": ("novo a", 0x20, 0), "o/b.txt": ("novo b", 0x20, 10), "o/ro.txt": ("novo ro", 0x21, 0), "o/semarq.log": ("log", 0x80, 0), "o/hid.txt": ("hid", 0x22, 0), "o/sis.txt": ("sis", 0x24, 0),
    "o/sub/x.txt": ("x", 0x20, 5), "o/sub/fundo/y.txt": ("y", 0x20, 0), "o/sub/z.log": ("z", 0x80, 0), "o/com esp/i j.txt": ("ij", 0x20, 0), "o/oculta/k.txt": ("k", 0x20, 0),
    "d/a.txt": ("velho a", 0x20, -5), "d/b.txt": ("velho b", 0x20, 20), "d/ro.txt": ("velho ro", 0x21, -5), "d/so.txt": ("so", 0x20, 0), "solto.txt": ("solto", 0x20, 0),
    "ex.txt": ("sub\\\r\n.log\r\n", 0x20, 0), "ex2.txt": ("b.txt", 0x20, 0), "exv.txt": ("", 0x20, 0),
}
PASTAS = ["o/vazia", "o/vazia2/v3", "v"]
# O texto do Windows e o nosso viram a mesma marca (regra 1 do projeto): só se compara o que é dito, e quando.
SAIDA = [
    (r" (?:especifica um nome de arquivo\r\nou de diretório no destino\r\n\(F = arquivo, D = diretório\)\? |não existe\. É um arquivo ou uma pasta\r\n\(F = arquivo, D = pasta\)\? )", "<F/D>"),
    (r"(?:Substituir|Trocar) (.*?)\? \((?:sim/não/todos)\): ", r"<TROCA \1>"), (r"(\d+)(?: arquivo\(s\) copiado\(s\)| copiados)\r\n", r"<\1 COPIADOS>"), (r"(\d+)(?: arquivo\(s\)| seriam copiados)\r\n", r"<\1 A COPIAR>"),
    (r"(?:Pressione qualquer tecla quando estiver pronto para começar a copiar arquivo\(s\)|Aperte uma tecla para começar)", "<TECLA>"),
]
ERRO = [
    (r"(?:Acesso negado\r\n|Erro na criação do arquivo - [^\r]*\r\n\r\n)?Não (?:foi possível criar o diretório|consigo criar a pasta) - ", "<CRIAR>"), (r"(?:Erro na criação do arquivo - A sintaxe do nome[^\r]*\r\n|Nome de arquivo inválido)", "<NOME>"), (r"(?:Caminho inválido|Esse caminho não serve)", "<CAMINHO>"),
    (r"Acesso negado", "<NEGADO>"), (r"Arquivo não encontrado +- ", "<FALTA>"), (r"(?:Parâmetro inválido|Opção inválida|Opção desconhecida) - ", "<OPCAO>"), (r"(?:Número de parâmetros inválido|É preciso uma origem[^\r]*)", "<QUANTOS>"),
    (r"(?:O arquivo não pode ser copiado sobre si mesmo|Origem e destino são o mesmo arquivo)", "<MESMO>"), (r"(?:Não é possível fazer uma cópia cíclica|O destino fica dentro da origem)", "<CICLO>"),
    (r"(?:Especificação de unidade inválida|Lugar inválido)", "<LUGAR>"), (r"(?:Erro de Análise|Falta fechar as aspas)", "<ASPAS>"), (r"(?:Não é possível ler o arquivo|Não consigo ler): (.*?)(?:\r\n)+", r"<LISTA \1>"),
]
MARCA = ctypes.windll.kernel32.SetFileAttributesW


def rodar(pasta, exe, caso):
    linha, _, resto = caso.partition(" ## "); resto, _, variavel = (resto if resto else "").partition(" %% ")
    if not resto and " %% " in linha: linha, _, variavel = linha.partition(" %% ")
    base = tempfile.mkdtemp(dir=pasta); raiz = pathlib.Path(base, "t")
    for n, (c, a, dias) in ARVORE.items():
        f = raiz / n; f.parent.mkdir(parents=True, exist_ok=True); f.write_bytes(c.encode()); t = 1577880000 + dias * 86400; os.utime(f, (t, t)); MARCA(str(f), a)
    for n in PASTAS: (raiz / n).mkdir(parents=True)
    MARCA(str(raiz / "o/oculta"), 2)
    ambiente = {k: v for k, v in os.environ.items() if k != "COPYCMD"}
    if variavel: ambiente["COPYCMD"] = variavel
    entrada = {"input": resto.replace("~", "\r\n").encode("cp1252")}
    if resto[:1] == "<": (pathlib.Path(base) / "entrada").write_bytes(entrada["input"][1:]); entrada = {"stdin": open(pathlib.Path(base) / "entrada", "rb")}
    try: r = subprocess.run(linha.replace("@", str(raiz)), executable=str(exe / "xcopy.exe"), cwd=raiz, **entrada, capture_output=True, timeout=60, env=ambiente, creationflags=0x08000000); r = r.returncode, r.stdout, r.stderr
    except subprocess.TimeoutExpired: r = exe.name, b"", b"passou de 60 s"
    if "stdin" in entrada: entrada["stdin"].close()
    def texto(b, trocas):
        t = re.sub(re.escape(str(raiz)), "@", b.decode("cp1252", "backslashreplace"), flags=re.I)
        for de, para in trocas: t = re.sub(de, para, t)
        return "<AJUDA>" if t.count("\n") > 25 and "/EXCLUDE" in t else t
    ficou = []
    for f in sorted(raiz.rglob("*")):
        a = ctypes.windll.kernel32.GetFileAttributesW(str(f)); n = f.relative_to(raiz).as_posix()
        dias = round((f.stat().st_mtime - 1577880000) / 86400, 3)
        ficou.append(f"{n}/={a & 0x27:x}" if f.is_dir() else f"{n}={f.read_bytes().decode()},{a:x},{dias if abs(dias) < 99 else 'agora'}")
        MARCA(str(f), 0x80)
    shutil.rmtree(base, ignore_errors=True)
    return r[0], texto(r[1], SAIDA), texto(r[2], ERRO), "; ".join(ficou)


def sorteio(s):
    a = random.Random(s)
    de = a.choice(["o", "o", "o", "o\\*", "o\\*.txt", "o\\a.txt", "o\\sub", "o\\ro.txt", "o\\?.txt", "o\\*.log", "o\\hid.txt", "solto.txt", "o\\", '"o\\com esp"', "o\\vazia2", "d", "@\\o", "O\\SUB\\..", "o\\b*", ".\\o", "*.txt", "o\\nada", "o\\oculta"])
    para = a.choice(["v", "v", "v", "d", "d", "d", "novo", "novo", "novo\\", "v\\n1\\n2", "d\\*.bak", "v\\x*", "v\\?z.*", "d\\a.txt", "@\\v", "o\\sub", "o", "", "."])
    ops = [x for x in ("/s", "/e", "/i", "/y", "/r", "/h", "/k", "/q", "/f", "/l", "/a", "/m", "/u", "/d", "/t", "/c", "/p", "/-y", "/-i", "/n", "/w") if a.random() < 0.13]
    if a.random() < 0.08: ops.append(a.choice(["/d:01-05-2020", "/d:1/11/20", "/d:12-31-2019", "/exclude:ex.txt", "/exclude:ex2.txt+ex.txt", "/exclude:exv.txt", "/exclude:nada", "/x", "/zz", "/s", "/d:13-1-2020"]))
    partes = [de] + ([para] if para else []); meio = [a.randrange(len(partes) + 1) for _ in ops]
    linha = " ".join(sum(([*[o for o, m in zip(ops, meio) if m == i], *partes[i:i + 1]] for i in range(len(partes) + 1)), []))
    respostas = "".join(a.choice("yyynntfdfdxs~") for _ in range(a.choice([0, 2, 6, 20, 40])))
    return f"xcopy {linha} ## {a.choice(['', '<'])}{respostas}" + (" %% /y" if a.random() < 0.05 else "")
