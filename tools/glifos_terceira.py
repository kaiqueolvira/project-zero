"""Glifos 3D da terceira leva (Fotos, Gravador de Som, Clima, Notícias, Game Bar e Mapa de
Caracteres). Mesma grade e peças de glifos_maktub.py.
Uso: python tools/glifos_terceira.py  -> assets/icons/maktub/glifos/<app>-1.svg
"""
import math

from glifos_maktub import SAIDA, capsula, circ, f, g, poli, rr, svg

G = {}


def girado(cx, cy, w, h, ang):
    """Cartão inclinado (cantos retos; o bisel da pele arredonda)."""
    a = math.radians(ang)
    c, s = math.cos(a), math.sin(a)
    return poli([(cx + x * c - y * s, cy + x * s + y * c) for x, y in
                 ((-w / 2, -h / 2), (w / 2, -h / 2), (w / 2, h / 2), (-w / 2, h / 2))])


# Fotos: duas fotos impressas, a da frente com sol e morros.
G["fotos"] = svg(
    g("mauve", "gloss", girado(150, 112, 168, 150, 14)),
    g("#F4F6FB", "gloss", rr(16, 52, 194, 184, 18)),
    g("sky", "gloss", rr(34, 70, 158, 124, 8)),
    g("peach", "gloss", circ(150, 102, 18)),
    g("teal", "gloss", "M34 170L78 118Q84 111 90 118L148 194H42A8 8 0 0 1 34 186Z"),
    g("green", "gloss", "M92 194L134 146Q140 139 146 146L192 192V186A8 8 0 0 1 184 194Z"),
)

# Gravador de Som: gravador de mão, com a onda no visor e o botão vermelho.
barras = [(82, 26), (101, 50), (120, 74), (139, 44), (158, 62), (177, 24)]
G["gravador-de-som"] = svg(
    g("silver", "chrome", rr(66, 10, 34, 40, 12), rr(156, 10, 34, 40, 12), regra="nonzero"),
    g("graphite", "gloss", rr(44, 28, 168, 216, 34)),
    g("#1E1E2E", "gloss", rr(62, 48, 132, 96, 14)),
    g("teal", "gloss", *[rr(x - 5.5, 96 - h / 2, 11, h, 5.5) for x, h in barras]),
    g("silver", "chrome", circ(128, 194, 38)),
    g("red", "gloss", circ(128, 194, 27)),
)

# Clima: sol liso atrás da nuvem, com três gotas.
nuvem = ("M70 176A46 46 0 0 1 66 84.4A62 62 0 0 1 182 76A50 50 0 0 1 192 176Z")


def gota(x, y, r):
    return (f"M{f(x + r * .5)} {f(y - r * 2)}Q{f(x + r * 1.1)} {f(y - r * .6)} {f(x + r)} {f(y)}"
            f"A{f(r)} {f(r)} 0 1 1 {f(x - r)} {f(y - r * .3)}Q{f(x - r * .7)} {f(y - r)} {f(x + r * .5)} {f(y - r * 2)}Z")


G["clima"] = svg(
    g("peach", "gloss", circ(178, 74, 56)),
    g("#F4F6FB", "gloss", nuvem),
    g("blue", "gloss", gota(78, 214, 15), gota(130, 226, 15), gota(182, 214, 15), regra="nonzero"),
)

# Notícias: jornal dobrado, com manchete vermelha, foto e linhas.
G["noticias"] = svg(
    g("silver", "chrome", "M196 78H222A20 20 0 0 1 242 98V198A28 28 0 0 1 214 226H176Z"),
    g("#F4F6FB", "gloss", "M34 26H186A20 20 0 0 1 206 46V198Q206 216 214 226H42A28 28 0 0 1 14 198V46A20 20 0 0 1 34 26Z"),
    g("red", "gloss", rr(36, 50, 148, 36, 8)),
    g("sapphire", "gloss", rr(36, 104, 68, 64, 8)),
    g("graphite", "gloss", rr(120, 106, 64, 15, 7.5), rr(120, 130, 64, 15, 7.5), rr(120, 154, 44, 15, 7.5), rr(36, 186, 148, 15, 7.5)),
)

# Game Bar: controle de jogo.
corpo = ("M78 62H178C214 62 230 92 238 132L247 184C252 216 218 230 200 206L176 174H80L56 206C38 230 4 216 9 184"
         "L18 132C26 92 42 62 78 62Z")
G["game-bar"] = svg(
    g("graphite", "gloss", rr(56, 44, 52, 40, 14), rr(148, 44, 52, 40, 14), regra="nonzero"),
    g("lavender", "gloss", corpo),
    g("graphite", "gloss", rr(48, 104, 64, 22, 7), rr(69, 83, 22, 64, 7), regra="nonzero"),
    g("green", "gloss", circ(176, 137, 13)),
    g("red", "gloss", circ(198, 115, 13)),
    g("blue", "gloss", circ(154, 115, 13)),
    g("peach", "gloss", circ(176, 93, 13)),
)


# Mapa de Caracteres: teclas de vidro com a letra Ω em destaque.
def omega(cx, cy, r, e):
    a = math.radians(58)
    ex, ey = cx + r * math.cos(a), cy + r * math.sin(a)
    ix, iy = cx + (r - e) * math.cos(a), cy + (r - e) * math.sin(a)
    base = ey + e * 1.05
    return (f"M{f(ix)} {f(iy)}A{f(r - e)} {f(r - e)} 0 1 0 {f(2 * cx - ix)} {f(iy)}V{f(base)}H{f(cx - r)}V{f(base - e)}"
            f"H{f(2 * cx - ex)}L{f(2 * cx - ex)} {f(ey)}A{f(r)} {f(r)} 0 1 1 {f(ex)} {f(ey)}V{f(base - e)}H{f(cx + r)}V{f(base)}H{f(ix)}Z")


G["mapa-caracteres"] = svg(
    g("mauve", "gloss", rr(14, 14, 70, 70, 16)),
    g("teal", "gloss", rr(93, 14, 70, 70, 16)),
    g("peach", "gloss", rr(172, 14, 70, 70, 16)),
    g("sapphire", "gloss", rr(14, 93, 70, 70, 16)),
    g("green", "gloss", rr(14, 172, 70, 70, 16)),
    g("#F4F6FB", "gloss", rr(80, 80, 164, 164, 30)),
    g("graphite", "gloss", omega(162, 152, 52, 21)),
)

if __name__ == "__main__":
    SAIDA.mkdir(parents=True, exist_ok=True)
    for nome, conteudo in G.items():
        (SAIDA / f"{nome}-1.svg").write_text(conteudo, encoding="utf-8")
    print(f"{len(G)} glifos em {SAIDA}")
