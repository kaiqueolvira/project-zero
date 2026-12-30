"""Os 25 desenhos (viewBox 0 0 256 256). Cada peça é (cor, material, miolo SVG), de trás para a frente."""
import math

AMBAR = "#ffc552"

def _rgb(h): return [int(h[i:i + 2], 16) for i in (1, 3, 5)]
def mix(a, b, t): return "#" + "".join("%02x" % round(x + (y - x) * t) for x, y in zip(_rgb(a), _rgb(b)))

def r(x, y, w, h, rx=0): return f'<rect x="{x}" y="{y}" width="{w}" height="{h}" rx="{rx}"/>'
def c(x, y, q): return f'<circle cx="{x}" cy="{y}" r="{q}"/>'
def p(d, extra=""): return f'<path d="{d}"{extra}/>'
def t(d, w, junta="round"): return f'<path d="{d}" fill="none" stroke="#000" stroke-width="{w}" stroke-linecap="round" stroke-linejoin="{junta}"/>'
def g(tr, s): return f'<g transform="{tr}">{s}</g>'

def brilho(x, y, q):
    k = q * .24
    return p(f"M{x} {y-q}Q{x+k:.1f} {y-k:.1f} {x+q} {y}Q{x+k:.1f} {y+k:.1f} {x} {y+q}Q{x-k:.1f} {y+k:.1f} {x-q} {y}Q{x-k:.1f} {y-k:.1f} {x} {y-q}Z")

def estrela(x, y, q, n=5, dentro=.48):
    pts = [(x + (q if i % 2 == 0 else q * dentro) * math.sin(math.pi * i / n), y - (q if i % 2 == 0 else q * dentro) * math.cos(math.pi * i / n)) for i in range(2 * n)]
    return p("M" + "L".join(f"{a:.1f} {b:.1f}" for a, b in pts) + "Z", ' stroke="#000" stroke-width="8" stroke-linejoin="round"')

# id: (nome, cor antiga, cor nova)
APPS = {
    "superoffice": ("SuperOffice", None, "#2f5fe0"),
    "dados": ("Dados", "#0f6c5c", "#0f6c5c"),
    "bi": ("BI", "#8a6100", "#8a6100"),
    "apps": ("Aplicativos", "#6a2c91", "#6a2c91"),
    "fluxos": ("Fluxos", "#0b5cad", "#0b5cad"),
    "agentes": ("Agentes", "#0a6b74", "#0a6b74"),
    "texto": ("Texto", "#185abd", "#185abd"),
    "planilha": ("Planilha", "#107c41", "#107c41"),
    "slides": ("Slides", "#c43e1c", "#c43e1c"),
    "banco": ("Banco", "#a4373a", "#8a2846"),
    "publicador": ("Publicador", "#077568", "#557a00"),
    "diagramas": ("Diagramas", "#3955A3", "#3955a3"),
    "agenda": ("Agenda", "#0f6cbd", "#0f6cbd"),
    "arquivos": ("Arquivos", "#0f6cbd", "#0a7896"),
    "notas": ("Notas", "#6b4fa0", "#b05a00"),
    "tarefas": ("Tarefas", "#3b5bdb", "#3b5bdb"),
    "planos": ("Planos", "#31752f", "#31752f"),
    "assistente": ("Assistente", "#6b4fd8", "#6b4fd8"),
    "listas": ("Listas", "#a4262c", "#c62828"),
    "quadro": ("Quadro", "#0b6a6f", "#4a5a78"),
    "video": ("Vídeo", "#7a3fc9", "#7a3fc9"),
    "midia": ("Mídia", "#c2305a", "#c2305a"),
    "blocos": ("Blocos", "#6b4fbb", "#8f5426"),
    "estudio": ("Estúdio", "#a4378c", "#a4378c"),
    "historias": ("Histórias", "#0f7b5f", "#0f7b5f"),
}

def pecas(id):
    cor = APPS[id][2]
    F = mix(cor, "#000000", .12)            # fundo (escuro)
    V = mix(cor, "#ffffff", .20)            # viva
    M = mix(cor, "#ffffff", .48)            # média
    L = mix(cor, "#ffffff", .86)            # clara
    V = {"dados": "#1fb89c", "planilha": "#25b566", "banco": "#cf4570", "agentes": "#18a3b0", "planos": "#4fae49"}.get(id, V)
    B = ("#ffffff", "white")
    G, S = "gloss", "satin"
    A = AMBAR
    if id == "superoffice": return [
        ("#3a6cf0", G, t("M128 128H160A38 38 0 0 1 160 204H48", 66)),
        ("#4d9bff", G, t("M138 52H96A38 38 0 0 0 96 128H140", 66)),
        (A, G, c(214, 52, 35))]
    if id == "dados": return [
        (F, S, t("M140 60H202V130", 28)),
        (mix(V, "#ffffff", .72), S, r(6, 14, 152, 128, 24)),
        (V, G, p("M30 14H134A24 24 0 0 1 158 38V72H6V38A24 24 0 0 1 30 14Z")),
        (mix(V, "#ffffff", .72), S, r(86, 112, 164, 132, 24)),
        (V, G, p("M110 112H226A24 24 0 0 1 250 136V172H86V136A24 24 0 0 1 110 112Z")),
        (F, S, r(108, 194, 120, 22, 8)),
        (A, G, c(206, 60, 34))]
    if id == "bi": return [
        ("sun", G, p("M116 36A104 104 0 1 0 220 140H128A12 12 0 0 1 116 128Z")),
        ("#f08a24", G, p("M154 14A92 92 0 0 1 242 102C242 109 237 114 230 114H154C147 114 142 109 142 102V26C142 19 147 14 154 14Z"))]
    if id == "apps": return [
        (F, G, r(26, 10, 142, 236, 30)),
        (L, S, r(44, 38, 106, 172, 10)),
        (M, S, r(58, 54, 78, 40, 10)),
        ("#c25be8", G, r(106, 104, 138, 138, 36)),
        (*B, p("M163 132H187V161H216V185H187V214H163V185H134V161H163Z"))]
    if id == "fluxos": return [
        ("#2566c9", G, p("M56 38H132C178 38 204 66 204 110V148H138V118C138 108 132 104 122 104H56Z")),
        ("#37a0ff", G, p("M108 134H234C247 134 253 148 245 157L185 232C178 241 164 241 157 232L97 157C89 148 95 134 108 134Z")),
        ("amber", G, c(64, 71, 54))]
    if id == "agentes": return [
        (F, S, r(118, 40, 20, 50, 6) + r(6, 126, 40, 64, 18) + r(210, 126, 40, 64, 18)),
        (V, G, r(26, 76, 204, 160, 54)),
        (L, S, r(50, 108, 156, 84, 40)),
        (F, S, c(94, 150, 19) + c(162, 150, 19)),
        (A, G, c(128, 32, 25))]
    if id == "texto": return [
        ("#5b9bf5", S, r(66, 14, 160, 204, 22)),
        ("#2f7ff0", G, p("M50 40H138L192 94V222C192 234 182 244 170 244H50C38 244 28 234 28 222V62C28 50 38 40 50 40Z")),
        ("#bcd9ff", S, p("M138 40L192 94H156C146 94 138 86 138 76Z")),
        (*B, r(56, 116, 108, 22, 4) + r(56, 156, 108, 22, 4) + r(56, 196, 52, 22, 4)),
        (A, S, r(120, 188, 18, 38, 6))]
    if id == "planilha": return [
        (L, S, r(16, 24, 224, 208, 26)),
        (V, G, p("M42 24H214A26 26 0 0 1 240 50V82H16V50A26 26 0 0 1 42 24Z")),
        (mix(V, "#ffffff", .5), S, p("M16 82H84V232H42A26 26 0 0 1 16 206Z")),
        (cor, "flat", r(16, 150, 224, 8) + r(154, 82, 8, 150)),
        ("#149150", G, r(146, 140, 104, 72, 14))]
    if id == "slides": return [
        (F, S, t("M92 170L62 236M164 170L194 236", 22) + r(117, 8, 22, 40, 8)),
        ("#f0633a", G, r(12, 28, 232, 156, 24)),
        (*B, r(58, 112, 34, 44, 6) + r(111, 86, 34, 70, 6) + r(164, 58, 34, 98, 6))]
    if id == "banco":
        disco = lambda y: p(f"M30 {y}A98 34 0 0 1 226 {y}V{y+40}A98 34 0 0 1 30 {y+40}Z")
        return [(F, G, disco(174)), (V, G, disco(112)), ("#ec7d9c", G, disco(50)),
                (L, S, '<ellipse cx="128" cy="50" rx="76" ry="21"/>')]
    if id == "publicador": return [
        (F, S, g("rotate(-9 110 130)", r(26, 22, 156, 212, 18))),
        ("#8fbf1f", G, r(34, 14, 164, 226, 20)),
        (L, S, r(54, 36, 124, 84, 10)),
        (*B, r(54, 140, 84, 20, 5) + r(54, 176, 56, 20, 5)),
        ("#ff7a2e", G, estrela(184, 184, 62, 10, .78))]
    if id == "diagramas": return [
        (M, S, t("M128 70V122M62 170V122H196V170", 20)),
        ("#4f73d6", G, r(66, 12, 124, 76, 20)),
        ("#7fa0f2", G, r(146, 148, 100, 92, 22)),
        (A, G, p("M62 134L112 184Q120 192 112 200L70 240Q62 248 54 240L12 200Q4 192 12 184L54 142Q62 134 62 134Z"))]
    if id == "agenda": return [
        ("#0b4f9e", G, p("M42 40H214C228 40 238 50 238 64V130H18V64C18 50 28 40 42 40Z")),
        ("#e4f3ff", S, p("M18 96H238V212C238 226 228 236 214 236H42C28 236 18 226 18 212Z")),
        ("#35a4f4", G, p("M18 96H238V108C238 114 235 119 230 122L142 186C133 192 123 192 114 186L26 122C21 119 18 114 18 108Z")),
        ("#7fb4e8", S, p("M62 28A13 13 0 0 1 88 28V62A13 13 0 0 1 62 62ZM168 28A13 13 0 0 1 194 28V62A13 13 0 0 1 168 62Z"))]
    if id == "arquivos": return [
        (F, S, p("M36 26H98C106 26 112 29 117 35L132 54H214A22 22 0 0 1 236 76V190H14V48A22 22 0 0 1 36 26Z")),
        (L, S, r(38, 72, 172, 100, 10)),
        ("#22b4dc", G, p("M36 98H220A22 22 0 0 1 242 120V206A22 22 0 0 1 220 228H36A22 22 0 0 1 14 206V120A22 22 0 0 1 36 98Z")),
        (A, G, c(192, 186, 54)),
        (*B, t("M192 156V188L212 200", 16))]
    if id == "notas": return [
        ("#e2485c", S, r(190, 40, 56, 50, 12)), ("#3fae6a", S, r(190, 102, 56, 50, 12)), ("#3f8ee8", S, r(190, 164, 56, 50, 12)),
        ("#f5982a", G, r(22, 12, 196, 232, 26)),
        (F, S, p("M48 12H74V244H48A26 26 0 0 1 22 218V38A26 26 0 0 1 48 12Z")),
        (*B, r(100, 52, 90, 66, 12))]
    if id == "tarefas": return [
        ("#4f74f5", G, r(12, 32, 208, 208, 56)),
        (L, S, r(40, 60, 152, 152, 34)),
        (A, G, t("M82 128L124 168L222 48", 42))]
    if id == "planos": return [
        (V, G, r(10, 16, 74, 224, 20)), (V, G, r(92, 16, 74, 150, 20)), (V, G, r(174, 16, 74, 190, 20)),
        (*B, r(24, 36, 46, 44, 8) + r(24, 94, 46, 44, 8) + r(24, 152, 46, 44, 8) + r(106, 36, 46, 44, 8) + r(188, 36, 46, 44, 8)),
        (A, G, g("rotate(-10 164 160)", r(118, 126, 98, 72, 14)))]
    if id == "assistente": return [
        ("#8468f2", G, p("M62 30H178A50 50 0 0 1 228 80V138A50 50 0 0 1 178 188H124L76 232C68 239 56 234 56 223V188A50 50 0 0 1 12 138V80A50 50 0 0 1 62 30Z")),
        (*B, brilho(112, 110, 62)),
        (A, G, brilho(208, 52, 46))]
    if id == "listas": return [
        ("#e8484a", G, r(80, 18, 166, 60, 22)), ("#e8484a", G, r(80, 98, 166, 60, 22)), ("#e8484a", G, r(80, 178, 166, 60, 22)),
        ("#ff9c96", G, c(38, 48, 29)), (A, G, c(38, 128, 29)), ("#ff9c96", G, c(38, 208, 29))]
    if id == "quadro": return [
        ("#64769a", G, r(8, 22, 228, 184, 26)),
        ("#f3f6fb", S, r(28, 42, 188, 144, 12)),
        ("#e8447a", "flat", t("M54 140C64 74 92 74 96 112S130 148 146 84", 20)),
        (A, G, p("M150 126H234A14 14 0 0 1 248 140V204L208 244H150A14 14 0 0 1 136 230V140A14 14 0 0 1 150 126Z")),
        ("#ffe3a6", S, p("M248 204L208 244V216A12 12 0 0 1 220 204Z"))]
    if id == "video": return [
        (F, G, g("rotate(-12 24 90)", r(16, 34, 224, 50, 14))),
        (*B, g("rotate(-12 24 90)", p("M62 34H94L70 84H38ZM126 34H158L134 84H102ZM190 34H222L198 84H166Z"))),
        ("#9a5cf0", G, r(16, 90, 224, 148, 24)),
        (*B, p("M104 124Q104 112 115 118L169 154Q178 161 169 168L115 208Q104 214 104 202Z"))]
    if id == "midia": return [
        (M, S, g("rotate(12 150 120)", r(70, 16, 160, 160, 28))),
        ("#ee4d7c", G, r(14, 46, 190, 190, 38)),
        (*B, p("M82 92L164 76V174A25 25 0 1 1 144 150V112L102 120V190A25 25 0 1 1 82 166Z"))]
    if id == "blocos": return [
        ("#b8743c", G, r(10, 134, 114, 106, 20)), ("#96592a", G, r(132, 134, 114, 106, 20)),
        ("#f0a24a", G, r(71, 20, 114, 106, 20)),
        (L, S, c(128, 73, 21) + r(38, 166, 58, 16, 8) + r(38, 194, 40, 16, 8) + r(160, 166, 58, 42, 8))]
    if id == "estudio":
        losango = lambda y: p(f"M117 {y+4}Q128 {y-2} 139 {y+4}L238 {y+56}Q250 {y+63} 238 {y+70}L139 {y+122}Q128 {y+128} 117 {y+122}L18 {y+70}Q6 {y+63} 18 {y+56}Z")
        return [("#3f8ee8", G, losango(112)), (A, G, losango(66)), ("#d64fb8", G, losango(18))]
    if id == "historias": return [
        (F, S, g("rotate(-16 128 230)", r(56, 30, 136, 200, 22))),
        (M, S, g("rotate(16 128 230)", r(56, 30, 136, 200, 22))),
        ("#1fae88", G, r(50, 18, 156, 224, 26)),
        (*B, r(68, 36, 34, 14, 7) + r(111, 36, 34, 14, 7) + r(154, 36, 34, 14, 7)),
        (A, G, estrela(128, 144, 52))]
    raise KeyError(id)

def glifo(id):
    corpo = "\n".join(f'<g data-color="{a}" data-material="{b}">{s}</g>' for a, b, s in pecas(id))
    return f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 256 256">\n{corpo}\n</svg>\n'
