"""Refaz os ícones do SuperOffice. Uso: python gerar.py [id ...]   (sem id: todos)
Só desenha de novo o PNG cujo SVG mudou. Um navegador invisível, um PNG por vez."""
import hashlib, json, re, subprocess, sys, tempfile
from pathlib import Path
sys.dont_write_bytecode = True
AQUI = Path(__file__).resolve().parent
sys.path[:0] = [str(AQUI), str(Path.home() / ".claude/skills/maktub-app-icon/scripts")]
import glossy, render_png
from desenhos import APPS, glifo
from PIL import Image, ImageDraw, ImageFont
RAIZ = AQUI.parent
TAM = (256, 64, 48, 32, 16)
TMP = Path(tempfile.gettempdir()) / "superoffice-icones"; TMP.mkdir(exist_ok=True)
marca = TMP / "feitos.json"
feitos = json.loads(marca.read_text()) if marca.exists() else {}
ids = sys.argv[1:] or list(APPS)
jobs, novos = [], {}
for i in ids:
    pasta = RAIZ / i; pasta.mkdir(exist_ok=True)
    (pasta / "glifo.svg").write_text(glifo(i), encoding="utf-8")
    def pele(peq):
        s = glossy.build(str(pasta / "glifo.svg"), style="object", title=APPS[i][0],
                         glyph_scale=1.08 if peq else .98, small=peq)
        if peq:  # até 32 px: sem sombra de chão, desenho maior
            s = re.sub(r'<ellipse [^>]*filter="url\(#soft\)"/>', "", s)
        # ids únicos por ícone: vários SVG podem conviver na mesma página
        s = re.sub(r'\bid="', f'id="{i}-', s); return s.replace("url(#", f"url(#{i}-")
    grande, pequeno = pele(False), pele(True)
    (pasta / "icone.svg").write_text(grande, encoding="utf-8")
    sp = TMP / f"{i}-pequeno.svg"; sp.write_text(pequeno, encoding="utf-8")
    for t in TAM:
        fonte = pequeno if t <= 32 else grande
        png = pasta / f"{t}.png"; k = f"{i}/{t}"; h = hashlib.sha1(fonte.encode()).hexdigest()
        if feitos.get(k) != h or not png.exists():
            jobs.append(dict(svg=str(sp if t <= 32 else pasta / "icone.svg"), png=str(png), size=t)); novos[k] = h
if jobs:
    (TMP / "jobs.json").write_text(json.dumps(jobs))
    subprocess.run(["node", str(AQUI / "render.mjs"), str(TMP / "jobs.json")], check=True)
    feitos.update(novos); marca.write_text(json.dumps(feitos))
for i in ids:
    render_png.write_ico([str(RAIZ / i / f"{t}.png") for t in sorted(TAM)], str(RAIZ / i / "app.ico"))
print(len(jobs), "PNGs desenhados")

# folha com todos
if all((RAIZ / i / "16.png").exists() for i in APPS):
    f = lambda n, b=False: ImageFont.truetype("segoeuib.ttf" if b else "segoeui.ttf", n)
    CW, CH, N = 272, 188, 5
    im = Image.new("RGBA", (N * CW + 12, 5 * CH + 12), "#F3F4F7"); d = ImageDraw.Draw(im)
    z = Image.new("RGBA", (13 * 116, 4 * 116), "#fff")
    for n, i in enumerate(APPS):
        x, y = 12 + n % N * CW, 12 + n // N * CH
        d.rounded_rectangle((x, y, x + CW - 12, y + CH - 12), 14, fill="#fff")
        d.rounded_rectangle((x + 200, y, x + CW - 12, y + CH - 12), 14, fill="#20222B"); d.rectangle((x + 200, y, x + 214, y + CH - 12), fill="#20222B")
        pg = {t: Image.open(RAIZ / i / f"{t}.png").convert("RGBA") for t in TAM}
        im.alpha_composite(pg[256].resize((128, 128), Image.LANCZOS), (x + 6, y + 8))
        d.text((x + 70, y + 154), APPS[i][0], fill="#1b1d26", font=f(17, True), anchor="mm")
        for t, yy in ((48, 16), (32, 82), (16, 134)):
            for cx in (168, 230): im.alpha_composite(pg[t], (x + cx - t // 2, y + yy))
        for k, t in enumerate((16, 32)): z.alpha_composite(pg[t].resize((112, 112), 0), (n % 13 * 116, (n // 13 * 2 + k) * 116))
    im.convert("RGB").save(RAIZ / "folha.png"); z.convert("RGB").save(TMP / "zoom.png")
