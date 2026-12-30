"""Glifos 3D da quarta leva (WordPad, Leitor de PDF, Scanner, Gravador de Passos e Tela sem Fio).
Mesma grade e peças de glifos_maktub.py.
Uso: python tools/glifos_quarta.py  -> assets/icons/maktub/glifos/<app>-1.svg
"""
import math

from glifos_maktub import SAIDA, circ, f, g, poli, rr, svg

G = {}
PAPEL = "#F4F6FB"
ESCURO = "#1E1E2E"


def faixa(p, q, l):
    """Barra reta de p até q com largura l."""
    (x0, y0), (x1, y1) = p, q
    n = math.hypot(x1 - x0, y1 - y0)
    dx, dy = (y1 - y0) / n * l / 2, -(x1 - x0) / n * l / 2
    return poli([(x0 + dx, y0 + dy), (x1 + dx, y1 + dy), (x1 - dx, y1 - dy), (x0 - dx, y0 - dy)])


# WordPad: folha com um A grande e linhas, e a caneta por cima.
letra_a = ("M74 132L102 52Q105 44 114 44Q123 44 126 52L154 132H130L125 116H103L98 132Z"
           "M109 97H119L114 80Z")
G["wordpad"] = svg(
    g("blue", "gloss", rr(20, 12, 184, 232, 26)),
    g(PAPEL, "gloss", rr(36, 28, 152, 200, 14)),
    g("blue", "gloss", letra_a),
    g("graphite", "gloss", rr(56, 150, 112, 15, 7.5), rr(56, 174, 88, 15, 7.5), rr(56, 198, 60, 15, 7.5)),
    g("peach", "gloss", faixa((226, 92), (158, 196), 36)),
    g("silver", "chrome", faixa((238, 73), (226, 92), 36)),
    g("graphite", "gloss", poli([(173.1, 205.8), (142.9, 186.2), (134, 233)])),
)

# Leitor de PDF: livro de folhas com marcador vermelho e lupa.
G["leitor-pdf"] = svg(
    g("red", "gloss", "M42 12H150L212 74V218A26 26 0 0 1 186 244H42A26 26 0 0 1 16 218V38A26 26 0 0 1 42 12Z"),
    g(PAPEL, "gloss", "M150 12L212 74H168A18 18 0 0 1 150 56Z"),
    g(PAPEL, "gloss", rr(42, 62, 84, 17, 8.5), rr(42, 94, 118, 17, 8.5), rr(42, 126, 66, 17, 8.5), rr(42, 158, 54, 17, 8.5)),
    g("graphite", "gloss", faixa((196, 200), (234, 238), 28)),
    g("silver", "chrome", circ(158, 166, 56)),
    g("sky", "gloss", circ(158, 166, 40)),
)

# Scanner: mesa com a tampa aberta, folha e o feixe de luz.
G["scanner"] = svg(
    g("graphite", "gloss", "M44 20H212A18 18 0 0 1 230 38V128H26V38A18 18 0 0 1 44 20Z"),
    g(PAPEL, "gloss", rr(58, 38, 140, 104, 8)),
    g("mauve", "gloss", rr(76, 56, 66, 14, 7), rr(76, 80, 104, 14, 7)),
    g("silver", "chrome", rr(10, 120, 236, 34, 14)),
    g("green", "gloss", rr(30, 128, 196, 17, 8.5)),
    g("lavender", "gloss", "M10 154H246V206A30 30 0 0 1 216 236H40A30 30 0 0 1 10 206Z"),
    g("graphite", "gloss", rr(40, 182, 104, 22, 11)),
    g("teal", "gloss", circ(204, 193, 17)),
)

# Gravador de Passos: três degraus com a seta do mouse e a luz de gravação.
G["gravador-de-passos"] = svg(
    g("sapphire", "gloss", rr(12, 172, 232, 70, 18)),
    g("sky", "gloss", rr(86, 104, 158, 78, 18)),
    g("teal", "gloss", rr(162, 36, 82, 78, 18)),
    g(PAPEL, "gloss", "M34 34L34 164Q34 174 42 167L70 142L90 186Q93 193 100 190L116 183Q122 180 119 173L99 130H136Q146 129 139 122L46 30Q34 20 34 34Z"),
    g("silver", "chrome", circ(203, 206, 34)),
    g("red", "gloss", circ(203, 206, 24)),
)


def onda(cx, cy, r, e, meio=48):
    a = math.radians(meio)
    s, c = math.sin(a), math.cos(a)
    i = r - e
    return (f"M{f(cx - r * s)} {f(cy - r * c)}A{f(r)} {f(r)} 0 0 1 {f(cx + r * s)} {f(cy - r * c)}"
            f"A{f(e / 2)} {f(e / 2)} 0 0 1 {f(cx + i * s)} {f(cy - i * c)}A{f(i)} {f(i)} 0 0 0 {f(cx - i * s)} {f(cy - i * c)}"
            f"A{f(e / 2)} {f(e / 2)} 0 0 1 {f(cx - r * s)} {f(cy - r * c)}Z")


# Tela sem Fio: tela grande com as ondas chegando.
G["tela-sem-fio"] = svg(
    g("silver", "chrome", "M100 186H156L164 226H92Z", regra="nonzero"),
    g("graphite", "gloss", rr(64, 218, 128, 24, 12)),
    g("graphite", "gloss", rr(8, 18, 240, 176, 28)),
    g("mauve", "gloss", rr(26, 36, 204, 140, 14)),
    g(PAPEL, "gloss", onda(128, 152, 100, 20), onda(128, 152, 64, 20), circ(128, 146, 17), regra="nonzero"),
)

if __name__ == "__main__":
    SAIDA.mkdir(parents=True, exist_ok=True)
    for nome, conteudo in G.items():
        (SAIDA / f"{nome}-1.svg").write_text(conteudo, encoding="utf-8")
    print(f"{len(G)} glifos em {SAIDA}")
