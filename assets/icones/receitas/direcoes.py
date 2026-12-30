"""Folha com as 3 direções de estilo (Texto, Agenda e Fluxos). Uso: python direcoes.py <pasta temporária> <folha.png>"""
import json, subprocess, sys
from pathlib import Path
sys.dont_write_bytecode = True
sys.path.insert(0, str(Path.home() / ".claude/skills/maktub-app-icon/scripts"))
import glossy
from PIL import Image, ImageDraw, ImageFont
AQUI = Path(__file__).parent
TMP = Path(sys.argv[1]); TMP.mkdir(parents=True, exist_ok=True)
APPS = [("texto", "Texto", "#185abd"), ("agenda", "Agenda", "#0f6cbd"), ("fluxos", "Fluxos", "#0b5cad")]
DIRS = [("a", "A · Placa", "símbolo branco na placa colorida", dict(style="tile"), dict(glyph_scale=.70)),
        ("b", "B · Objeto em camadas", "sem placa: a forma é o ícone", dict(style="object"), dict(glyph_scale=1.0)),
        ("c", "C · Selo", "aro de metal com o objeto vazando", dict(style="badge", glyph_scale=.86), dict(glyph_scale=1.0))]
G = 208
jobs = []
for d, _, _, kw, pq in DIRS:
    for a, _, cor in APPS:
        for t in (G, 64, 32, 16):
            peq = t <= 32
            svg = glossy.build(str(AQUI / f"direcoes/{d}-{a}.svg"), top=glossy.shade(cor, .22), bottom=cor,
                               **{**kw, **(pq if peq else {}), "small": peq})
            s = TMP / f"{d}-{a}-{t}.svg"; s.write_text(svg, encoding="utf-8")
            jobs.append(dict(svg=str(s), png=str(s.with_suffix(".png")), size=t))
(TMP / "jobs.json").write_text(json.dumps(jobs))
subprocess.run(["node", str(AQUI / "render.mjs"), str(TMP / "jobs.json")], check=True)
f = lambda n, b=False: ImageFont.truetype("segoeuib.ttf" if b else "segoeui.ttf", n)
CW, RH, X0, Y0 = 400, 260, 110, 96
im = Image.new("RGBA", (X0 + CW * 3 + 10, Y0 + RH * 3 + 10), "#F3F4F7"); dr = ImageDraw.Draw(im)
for i, (d, nome, desc, *_ ) in enumerate(DIRS):
    x = X0 + i * CW
    dr.text((x + 8, 18), nome, fill="#1b1d26", font=f(26, True)); dr.text((x + 8, 54), desc, fill="#5a5f70", font=f(17))
    for j, (a, an, _) in enumerate(APPS):
        y = Y0 + j * RH
        if i == 0: dr.text((14, y + 100), an, fill="#1b1d26", font=f(22, True))
        dr.rounded_rectangle((x, y, x + CW - 14, y + RH - 14), 16, fill="#FFFFFF")
        dr.rounded_rectangle((x + 308, y, x + CW - 14, y + RH - 14), 16, fill="#20222B")
        dr.rectangle((x + 308, y, x + 324, y + RH - 14), fill="#20222B")
        im.alpha_composite(Image.open(TMP / f"{d}-{a}-{G}.png").convert("RGBA"), (x + 6, y + 19))
        for t, yy in ((64, 24), (32, 122), (16, 188)):
            p = Image.open(TMP / f"{d}-{a}-{t}.png").convert("RGBA")
            for cx in (262, 347): im.alpha_composite(p, (x + cx - t // 2, y + yy))
im.convert("RGB").save(sys.argv[2])
z = Image.new("RGB", (9 * 170, 340), "#fff")
for n, (d, a) in enumerate((d[0], a[0]) for d in DIRS for a in APPS):
    for k, t in enumerate((16, 32)):
        p = Image.open(TMP / f"{d}-{a}-{t}.png").convert("RGBA").resize((160, 160), 0); z.paste(p, (n * 170, k * 170), p)
z.save(TMP / "zoom.png")
