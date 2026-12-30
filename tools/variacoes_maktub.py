"""7 variações glossy por app (skill maktub-app-icon), uma folha de receitas por app.

Uso: python tools/variacoes_maktub.py [app ...]
  -> assets/icons/maktub/variacoes-<app>.png  (ícone grande + 64/32/16 px reais)
"""
import subprocess
import sys
from pathlib import Path

RAIZ = Path(__file__).resolve().parent.parent
GLIFOS = RAIZ / "assets" / "icons" / "maktub" / "glifos"
SKILL = Path.home() / ".claude" / "skills" / "maktub-app-icon" / "scripts"

# app: (cor principal, cor do adesivo, receita extra da 7ª variação)
APPS = {
    "relogio": ("mauve", "lavender", "3 | style=tile, shape=seal, texture=rays, accent=mauve"),
    "calculadora": ("sapphire", "peach", "3 | style=tile, shape=seal, texture=rays, accent=sapphire"),
    "bloco-de-notas": ("blue", "sky", "3-liso | style=tile, glyph_mode=white, texture=noise, accent=blue"),
    "camera": ("teal", "green", "3 | style=tile, texture=scene, accent=sky, ground=green, glyph_scale=0.9"),
    "captura": ("peach", "maroon", "2 | style=tile, texture=lines, accent=peach"),
    "media-player": ("pink", "red", "1-liso | style=tile, glyph_mode=white, shape=seal, texture=rays, accent=pink"),
    "notas-adesivas": ("yellow", "peach", "1 | style=tile, dark=true, accent=yellow"),
}

# Placa da 1ª variação quando o desenho tem a cor do app (senão some na placa).
PLACA_1 = {"media-player": "1-liso | style=tile, glyph_mode=white, accent=pink",
           "notas-adesivas": "1 | style=tile, accent=sky"}

ROTULOS = ["1 · placa", "2 · ilustração 3D", "3 · orbe", "4 · adesivo", "5 · selo de metal", "6 · gel + reflexo",
           "7 · especial"]


def receitas(app):
    cor, adesivo, extra = APPS[app]
    gl = lambda n, liso=False: str(GLIFOS / f"{app}-{n}{'-liso' if liso else ''}.svg")
    lista = [
        f"{gl(1)} | style=tile, accent={cor}" if app not in PLACA_1 else None,
        f"{gl(1)} | style=object, ornament=swoosh",
        f"{gl(2)} | style=orb, bezel=metal, accent={cor}",
        f"{gl(2, True)} | style=tile, glyph_mode=sticker, gloss=none, accent={adesivo}",
        f"{gl(3)} | style=badge, accent=graphite",
        f"{gl(3, True)} | style=object, glyph_mode=jelly, ornament=reflection",
    ]
    def de_texto(t):
        n, resto = t.split(" | ", 1)
        return f"{GLIFOS / f'{app}-{n}.svg'} | {resto}"
    if app in PLACA_1:
        lista[0] = de_texto(PLACA_1[app])
    lista.append(de_texto(extra))
    return lista


if __name__ == "__main__":
    for app in sys.argv[1:] or APPS:
        saida = RAIZ / "assets" / "icons" / "maktub" / f"variacoes-{app}.png"
        subprocess.run([sys.executable, str(SKILL / "recipe_sheet.py"), "-o", str(saida), "--cols", "4",
                        *receitas(app), "--labels", *ROTULOS], check=True)
        print("ok", saida)
