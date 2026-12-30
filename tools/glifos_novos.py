"""Glifos 3D dos dez apps da segunda leva (Lupa, Paint, Segurança...). Mesma grade e peças de
glifos_maktub.py. Uso: python tools/glifos_novos.py  -> assets/icons/maktub/glifos/<app>-1.svg
"""
import math

from glifos_maktub import SAIDA, capsula, circ, f, g, poli, rr, svg

G = {}

# Lupa: aro de metal, lente azul e cabo.
G["lupa"] = svg(
    g("graphite", "gloss", capsula(178, 178, 222, 222, 38)),
    g("silver", "chrome", capsula(160, 160, 184, 184, 24)),
    g("silver", "chrome", circ(104, 104, 88), circ(104, 104, 66)),
    g("sky", "jelly", circ(104, 104, 67)),
    g("#FFFFFF", "gloss", rr(70, 95, 68, 18, 9), rr(95, 70, 18, 68, 9), regra="nonzero"),
)


# Narrador: alto-falante com ondas.
def onda(r, w, ab=42):
    a = math.radians(ab)
    cx, cy = 128, 128
    e, i = r + w / 2, r - w / 2
    c, s = math.cos(a), math.sin(a)
    m = w / 2
    return (f"M{f(cx + e * c)} {f(cy - e * s)}A{f(e)} {f(e)} 0 0 1 {f(cx + e * c)} {f(cy + e * s)}"
            f"A{f(m)} {f(m)} 0 0 1 {f(cx + i * c)} {f(cy + i * s)}A{f(i)} {f(i)} 0 0 0 {f(cx + i * c)} {f(cy - i * s)}"
            f"A{f(m)} {f(m)} 0 0 1 {f(cx + e * c)} {f(cy - e * s)}Z")


G["narrador"] = svg(
    g("graphite", "gloss", rr(16, 84, 74, 88, 20)),
    g("blue", "gloss", "M70 88L128 38Q146 24 146 48V208Q146 232 128 218L70 168Z"),
    g("peach", "gloss", onda(56, 20), onda(94, 20)),
)

# Teclado Virtual: corpo escuro, teclas claras e uma colorida.
teclas = [rr(38 + c * 37, 80 + l * 36, 29, 28, 8) for l in range(2) for c in range(5) if (l, c) != (1, 4)]
G["teclado-virtual"] = svg(
    g("graphite", "gloss", rr(14, 54, 228, 150, 28)),
    g("#F4F6FB", "gloss", *teclas, rr(75, 152, 103, 28, 8), rr(38, 152, 29, 28, 8)),
    g("mauve", "gloss", rr(186, 116, 29, 64, 8)),
)

# Acesso de Voz: microfone de mesa.
G["acesso-voz"] = svg(
    g("silver", "chrome", rr(74, 216, 108, 22, 11), rr(117, 180, 22, 46, 6),
      "M48 116a11 11 0 0 1 22 0v10a58 58 0 0 0 116 0v-10a11 11 0 0 1 22 0v10a80 80 0 0 1-160 0z", regra="nonzero"),
    g("graphite", "gloss", rr(82, 16, 92, 154, 46)),
    g("teal", "gloss", "M82 104H174V124A46 46 0 0 1 82 124Z"),
    g("#F4F6FB", "gloss", *[rr(104, y, 48, 11, 5.5) for y in (46, 66, 86)]),
)

# Legendas ao Vivo: balão com duas linhas de legenda.
G["legendas"] = svg(
    g("teal", "gloss", "M48 34H208A32 32 0 0 1 240 66V156A32 32 0 0 1 208 188H128L82 226Q68 236 68 218V188H48"
      "A32 32 0 0 1 16 156V66A32 32 0 0 1 48 34Z"),
    g("#FFFFFF", "gloss", rr(46, 74, 100, 22, 11), rr(158, 74, 52, 22, 11), rr(46, 120, 52, 22, 11)),
    g("#1E1E2E", "gloss", rr(110, 120, 100, 22, 11)),
)

# Paint: paleta de madeira com tintas e pincel.
paleta = ("M118 36C56 36 14 78 14 130C14 184 58 224 112 224C136 224 142 208 134 192C124 172 138 158 160 158H188"
          "C216 158 230 142 230 118C230 70 182 36 118 36Z")


def pincel(t, s):
    a = math.radians(-52)
    ux, uy = math.cos(a), math.sin(a)
    return 128 + ux * t - uy * s, 214 + uy * t + ux * s


G["paint"] = svg(
    g("#E9B27C", "gloss", paleta),
    g("red", "gloss", circ(66, 116, 19)),
    g("sun", "gloss", circ(102, 76, 19)),
    g("green", "gloss", circ(154, 74, 19)),
    g("blue", "gloss", circ(66, 168, 19)),
    g("graphite", "gloss", poli([pincel(84, -12), pincel(84, 12), pincel(196, 8), pincel(196, -8)])),
    g("silver", "chrome", poli([pincel(52, -14), pincel(52, 14), pincel(86, 13), pincel(86, -13)])),
    g("mauve", "gloss", "M{} {}Q{} {} {} {}L{} {}Q{} {} {} {}Z".format(
        *[f(v) for p in (pincel(0, 0), pincel(16, -24), pincel(54, -14), pincel(54, 14), pincel(16, 24), pincel(0, 0)) for v in p])),
)

# Executar: janela de terminal com o prompt.
G["executar"] = svg(
    g("graphite", "gloss", rr(18, 32, 220, 192, 30)),
    g("mauve", "gloss", "M48 32H208A30 30 0 0 1 238 62V80H18V62A30 30 0 0 1 48 32Z"),
    g("#FFFFFF", "flat", circ(48, 57, 9), circ(76, 57, 9), circ(104, 57, 9)),
    g("green", "gloss", capsula(62, 118, 98, 150, 22), capsula(98, 150, 62, 182, 22), regra="nonzero"),
    g("#FFFFFF", "gloss", rr(118, 172, 76, 21, 10)),
)

# Segurança: escudo de duas metades com o visto.
escudo = "M128 14Q172 44 222 46Q232 47 232 58V122C232 184 188 224 128 244C68 224 24 184 24 122V58Q24 47 34 46Q84 44 128 14Z"
dentro = "M128 40Q168 64 208 67V122C208 170 176 200 128 218C80 200 48 170 48 122V67Q88 64 128 40Z"
G["seguranca"] = svg(
    g("silver", "chrome", escudo, dentro),
    g("blue", "gloss", dentro),
    g("#FFFFFF", "gloss", capsula(88, 130, 116, 158, 24), capsula(116, 158, 170, 100, 24), regra="nonzero"),
)

# Firewall: muro de tijolos com a chama na frente.
tij = []
for l in range(4):
    y = 44 + l * 46
    xs = [(18, 68), (94, 68), (170, 68)] if l % 2 == 0 else [(18, 30), (56, 68), (132, 68), (208, 30)]
    tij += [rr(x, y, w, 38, 8) for x, w in xs]
G["firewall"] = svg(
    g("maroon", "gloss", *tij),
    g("peach", "gloss", "M134 78C140 112 186 128 186 178C186 214 160 238 128 238C96 238 70 214 70 180C70 154 86 142 92 122"
      "C104 130 108 142 110 150C126 134 134 108 134 78Z"),
    g("sun", "gloss", "M130 158C136 178 154 184 154 204C154 220 142 230 128 230C114 230 102 220 102 204C102 188 124 180 130 158Z"),
)

# Área Remota: monitor com as duas setas da conexão.
G["area-remota"] = svg(
    g("silver", "chrome", rr(104, 186, 48, 34, 4), rr(68, 212, 120, 22, 11), regra="nonzero"),
    g("graphite", "gloss", rr(14, 28, 228, 166, 26)),
    g("sapphire", "gloss", rr(32, 46, 192, 130, 12)),
    g("#FFFFFF", "gloss", capsula(70, 78, 104, 111, 20), capsula(104, 111, 70, 144, 20),
      capsula(186, 78, 152, 111, 20), capsula(152, 111, 186, 144, 20), regra="nonzero"),
)

if __name__ == "__main__":
    SAIDA.mkdir(parents=True, exist_ok=True)
    for nome, conteudo in G.items():
        (SAIDA / f"{nome}-1.svg").write_text(conteudo, encoding="utf-8")
    print(f"{len(G)} glifos em {SAIDA}")
