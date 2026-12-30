"""Glifos (grade 256) para os ícones glossy da skill maktub-app-icon: 3 conceitos por app.

Cada glifo é um SVG em camadas (data-color / data-material), de trás para a frente.
Uso: python tools/glifos_maktub.py  -> assets/icons/maktub/glifos/<app>-<n>.svg
"""
import math
import re
from pathlib import Path

SAIDA = Path(__file__).resolve().parent.parent / "assets" / "icons" / "maktub" / "glifos"


def f(v):
    return f"{v:.1f}".rstrip("0").rstrip(".")


def circ(cx, cy, r):
    return f"M{f(cx - r)} {f(cy)}a{f(r)} {f(r)} 0 1 0 {f(2 * r)} 0a{f(r)} {f(r)} 0 1 0 {f(-2 * r)} 0Z"


def rr(x, y, w, h, r):
    return (f"M{f(x + r)} {f(y)}H{f(x + w - r)}A{f(r)} {f(r)} 0 0 1 {f(x + w)} {f(y + r)}V{f(y + h - r)}"
            f"A{f(r)} {f(r)} 0 0 1 {f(x + w - r)} {f(y + h)}H{f(x + r)}A{f(r)} {f(r)} 0 0 1 {f(x)} {f(y + h - r)}"
            f"V{f(y + r)}A{f(r)} {f(r)} 0 0 1 {f(x + r)} {f(y)}Z")


def capsula(x1, y1, x2, y2, w):
    """Traço grosso de ponta redonda como forma cheia."""
    dx, dy = x2 - x1, y2 - y1
    n = math.hypot(dx, dy) or 1
    px, py = -dy / n * w / 2, dx / n * w / 2
    r = w / 2
    return (f"M{f(x1 + px)} {f(y1 + py)}L{f(x2 + px)} {f(y2 + py)}A{f(r)} {f(r)} 0 0 0 {f(x2 - px)} {f(y2 - py)}"
            f"L{f(x1 - px)} {f(y1 - py)}A{f(r)} {f(r)} 0 0 0 {f(x1 + px)} {f(y1 + py)}Z")


def poli(pts):
    return "M" + "L".join(f"{f(x)} {f(y)}" for x, y in pts) + "Z"


def girar(pts, ang, cx, cy):
    a = math.radians(ang)
    c, s = math.cos(a), math.sin(a)
    return [(cx + (x - cx) * c - (y - cy) * s, cy + (x - cx) * s + (y - cy) * c) for x, y in pts]


def ret_pts(x, y, w, h):
    return [(x, y), (x + w, y), (x + w, y + h), (x, y + h)]


def g(cor, mat, *paths, regra="evenodd"):
    """Peça; "evenodd" faz furos (aros), "nonzero" une formas que se cruzam."""
    return f'<g data-color="{cor}" data-material="{mat}"><path fill-rule="{regra}" d="{"".join(paths)}"/></g>'


def svg(*camadas):
    return '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 256 256">\n' + "\n".join(camadas) + "\n</svg>\n"


def ponteiros(cx, cy, cor="#45475A"):
    return g(cor, "gloss", capsula(cx, cy, cx, cy - 52, 16), capsula(cx, cy, cx + 40, cy + 22, 14), regra="nonzero")


G = {}

# Relógio ---------------------------------------------------------------------------------
G["relogio-1"] = svg(  # relógio de parede
    g("mauve", "gloss", circ(128, 128, 106), circ(128, 128, 84)),
    g("#F4F1FB", "gloss", circ(128, 128, 84)),
    ponteiros(128, 128),
    g("peach", "gloss", circ(128, 128, 12)),
)
G["relogio-2"] = svg(  # cronômetro
    g("mauve", "gloss", circ(128, 146, 90), circ(128, 146, 66), rr(108, 26, 40, 22, 8), rr(118, 44, 20, 16, 4),
      capsula(186, 70, 200, 56, 20)),
    g("peach", "gloss", capsula(128, 146, 128, 98, 18), circ(128, 146, 13), regra="nonzero"),
)
G["relogio-3"] = svg(  # despertador
    g("peach", "gloss", circ(68, 68, 32), circ(188, 68, 32), capsula(84, 206, 66, 232, 20), capsula(172, 206, 190, 232, 20)),
    g("mauve", "gloss", circ(128, 140, 86)),
    g("#F4F1FB", "gloss", circ(128, 140, 64)),
    g("#45475A", "gloss", capsula(128, 140, 128, 98, 14), capsula(128, 140, 158, 158, 12), regra="nonzero"),
)

# Calculadora -----------------------------------------------------------------------------
teclas = "".join(rr(70 + c * 42, 110 + l * 40, 32, 30, 9) for l in range(3) for c in range(3) if (l, c) != (2, 2))
G["calculadora-1"] = svg(  # calculadora de mesa
    g("graphite", "gloss", rr(50, 22, 156, 214, 30)),
    g("lime", "gloss", rr(68, 42, 120, 50, 12)),
    g("#F4F6FB", "gloss", teclas),
    g("peach", "gloss", rr(154, 190, 32, 30, 9)),
)
x_ = lambda cx, cy, t: capsula(cx - t, cy - t, cx + t, cy + t, 14) + capsula(cx - t, cy + t, cx + t, cy - t, 14)
G["calculadora-2"] = svg(  # quatro teclas de operação
    g("sapphire", "gloss", rr(26, 26, 98, 98, 24), rr(132, 26, 98, 98, 24), rr(26, 132, 98, 98, 24)),
    g("peach", "gloss", rr(132, 132, 98, 98, 24)),
    g("#FFFFFF", "gloss", rr(53, 68, 44, 14, 7), rr(68, 53, 14, 44, 7), rr(159, 68, 44, 14, 7),
      capsula(60, 165, 90, 195, 14), capsula(60, 195, 90, 165, 14), rr(159, 166, 44, 13, 6.5), rr(159, 185, 44, 13, 6.5), regra="nonzero"),
)
G["calculadora-3"] = svg(  # "=" gigante com + em cima
    g("sapphire", "gloss", rr(40, 132, 176, 34, 17), rr(40, 186, 176, 34, 17)),
    g("peach", "gloss", rr(70, 64, 116, 32, 16), rr(112, 22, 32, 116, 16), regra="nonzero"),
)

# Bloco de Notas --------------------------------------------------------------------------
G["bloco-de-notas-1"] = svg(  # caderno de espiral
    g("#FFFFFF", "gloss", rr(52, 42, 152, 194, 20)),
    g("blue", "flat", rr(78, 100, 100, 12, 6), rr(78, 132, 100, 12, 6), rr(78, 164, 100, 12, 6), rr(78, 196, 60, 12, 6)),
    g("silver", "chrome", *[capsula(82 + i * 31, 24, 82 + i * 31, 62, 16) for i in range(4)]),
)
ang = math.atan2(-120, 96)
ux, uy = math.cos(ang), math.sin(ang)
px, py = -uy, ux
def ponto(t, s):  # t ao longo do lápis (0 = ponta), s de lado
    return (112 + ux * t + px * s, 210 + uy * t + py * s)
G["bloco-de-notas-2"] = svg(  # folha + lápis
    g("#FFFFFF", "gloss", rr(36, 28, 146, 186, 18)),
    g("blue", "flat", rr(58, 70, 100, 11, 5.5), rr(58, 100, 100, 11, 5.5), rr(58, 130, 70, 11, 5.5)),
    g("yellow", "gloss", poli([ponto(40, -18), ponto(150, -18), ponto(150, 18), ponto(40, 18)])),
    g("pink", "gloss", poli([ponto(150, -18), ponto(172, -18), ponto(172, 18), ponto(150, 18)])),
    g("#F2D6A2", "gloss", poli([ponto(0, 0), ponto(40, -18), ponto(40, 18)])),
    g("#45475A", "gloss", poli([ponto(0, 0), ponto(13, -6), ponto(13, 6)])),
)
G["bloco-de-notas-3"] = svg(  # documento com canto dobrado
    g("blue", "gloss", "M62 24H158L206 72V216Q206 232 190 232H66Q50 232 50 216V40Q50 24 66 24Z",
      rr(76, 112, 104, 14, 7), rr(76, 144, 104, 14, 7), rr(76, 176, 66, 14, 7)),
    g("sky", "gloss", "M158 24L206 72H174Q158 72 158 56Z"),
)

# Câmera ----------------------------------------------------------------------------------
G["camera-1"] = svg(  # câmera fotográfica
    g("graphite", "gloss", "M96 50h64l14 22h32c14 0 26 12 26 26v100c0 14-12 26-26 26H50c-14 0-26-12-26-26V98c0-14 12-26 26-26h32z"),
    g("silver", "chrome", circ(128, 146, 54)),
    g("teal", "jelly", circ(128, 146, 38)),
    g("peach", "gloss", rr(184, 90, 28, 14, 7)),
)
G["camera-2"] = svg(  # lente vista de frente
    g("silver", "chrome", circ(128, 128, 108), circ(128, 128, 82)),
    g("teal", "jelly", circ(128, 128, 82)),
    g("#1E1E2E", "gloss", circ(128, 128, 38)),
    g("#FFFFFF", "flat", circ(104, 100, 13)),
)
G["camera-3"] = svg(  # foto instantânea
    g("#FFFFFF", "gloss", rr(42, 30, 172, 196, 14)),
    g("sky", "flat", rr(58, 46, 140, 124, 6)),
    g("yellow", "gloss", circ(162, 84, 18)),
    g("green", "satin", "M58 146Q104 104 198 136V164Q198 170 192 170H64Q58 170 58 164Z"),
)

# Ferramenta de Captura -------------------------------------------------------------------
def lamina(ponta, cabo):
    (x1, y1), (x2, y2) = ponta, cabo
    dx, dy = x2 - x1, y2 - y1
    n = math.hypot(dx, dy)
    qx, qy = -dy / n, dx / n
    return poli([(x1, y1), (x2 + qx * 12, y2 + qy * 12), (x2 - qx * 12, y2 - qy * 12)])
G["captura-1"] = svg(  # tesoura
    g("silver", "chrome", lamina((70, 26), (164, 172)), lamina((186, 26), (92, 172)), regra="nonzero"),
    g("peach", "gloss", circ(84, 196, 38), circ(84, 196, 20), circ(172, 196, 38), circ(172, 196, 20)),
    g("graphite", "gloss", circ(128, 112, 9)),
)
canto = lambda x, y, sx, sy: capsula(x, y, x + 52 * sx, y, 22) + capsula(x, y, x, y + 52 * sy, 22)
G["captura-2"] = svg(  # moldura de recorte + cursor
    g("peach", "gloss", canto(38, 38, 1, 1), canto(218, 38, -1, 1), canto(38, 218, 1, -1), canto(218, 218, -1, -1), regra="nonzero"),
    g("#45475A", "gloss", "M104 90L176 122L146 136L170 174L154 182L130 144L108 166Z"),
)
G["captura-3"] = svg(  # monitor com seleção
    g("graphite", "gloss", rr(22, 40, 212, 148, 18), rr(108, 186, 40, 22, 4), rr(72, 204, 112, 18, 9)),
    g("sky", "flat", rr(38, 56, 180, 116, 8)),
    g("peach", "gloss", rr(84, 78, 104, 72, 6), rr(96, 90, 80, 48, 2)),
)

# Media Player ----------------------------------------------------------------------------
G["media-player-1"] = svg(  # play
    g("pink", "gloss", "M88 56c0-14 15-22 27-15l106 72c11 7 11 23 0 30L115 215c-12 7-27-1-27-15z"),
)
G["media-player-2"] = svg(  # disco + botão play
    g("silver", "chrome", circ(112, 112, 92), circ(112, 112, 14)),
    g("mauve", "gloss", circ(112, 112, 36), circ(112, 112, 14)),
    g("red", "gloss", circ(178, 178, 58)),
    g("#FFFFFF", "gloss", "M162 152c0-6 6-9 11-6l36 25c5 3 5 11 0 14l-36 25c-5 3-11 0-11-6z"),
)
barra = girar(ret_pts(34, 62, 188, 34), -12, 34, 96)
listras = "".join(poli(girar([(60 + i * 44, 62), (84 + i * 44, 62), (64 + i * 44, 96), (40 + i * 44, 96)], -12, 34, 96))
                  for i in range(4))
G["media-player-3"] = svg(  # claquete
    g("graphite", "gloss", rr(34, 104, 188, 120, 16)),
    g("graphite", "gloss", poli(barra)),
    g("#FFFFFF", "flat", listras),
    g("pink", "gloss", "M110 138c0-7 7-11 13-7l44 28c6 4 6 12 0 16l-44 28c-6 4-13 0-13-7z"),
)

# Notas Autoadesivas ----------------------------------------------------------------------
G["notas-adesivas-1"] = svg(  # nota com canto dobrado
    g("yellow", "gloss", "M58 36H198Q220 36 220 58V166L166 220H58Q36 220 36 198V58Q36 36 58 36Z"),
    g("amber", "gloss", "M220 166L166 220V184Q166 166 184 166Z"),
    g("#B07A1E", "flat", rr(66, 82, 124, 13, 6.5), rr(66, 114, 92, 13, 6.5)),
)
G["notas-adesivas-2"] = svg(  # pilha de notas
    g("peach", "gloss", poli(girar(ret_pts(52, 40, 160, 160), 10, 132, 120))),
    g("sky", "gloss", poli(girar(ret_pts(44, 52, 160, 160), -6, 124, 132))),
    g("yellow", "gloss", rr(40, 68, 168, 164, 14)),
    g("#B07A1E", "flat", rr(66, 112, 116, 13, 6.5), rr(66, 144, 84, 13, 6.5)),
)
G["notas-adesivas-3"] = svg(  # nota com alfinete
    g("yellow", "gloss", poli(girar(ret_pts(44, 60, 168, 168), -5, 128, 144))),
    g("#B07A1E", "flat", poli(girar(ret_pts(70, 132, 116, 13), -5, 128, 144)), poli(girar(ret_pts(70, 164, 84, 13), -5, 128, 144))),
    g("silver", "chrome", capsula(128, 70, 128, 104, 8)),
    g("red", "gloss", circ(128, 52, 28)),
)


if __name__ == "__main__":
    SAIDA.mkdir(parents=True, exist_ok=True)
    for nome, conteudo in G.items():
        (SAIDA / f"{nome}.svg").write_text(conteudo, encoding="utf-8")
        # Versão sem material por peça: aí o material da receita (adesivo, gel...) vale para todas.
        liso = re.sub(r' data-material="[^"]*"', "", conteudo)
        (SAIDA / f"{nome}-liso.svg").write_text(liso, encoding="utf-8")
    print(f"{len(G)} glifos em {SAIDA}")
