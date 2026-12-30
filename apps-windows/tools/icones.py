"""Gera os ícones dos apps (direção "C · Sólido": silhueta cheia, detalhe vazado).

Grade 256×256, cantos de raio 36, detalhes vazados com 20 px. Cada app tem uma cor
sólida. Para 16 px há um desenho simplificado quando o normal embola.

Os ícones em uso são os do Fluent 2 em assets/icons/fluent2/<app>.svg; quando um
app tem arquivo lá, ele é usado em todos os tamanhos. Os desenhos "Sólido" abaixo
ficam como alternativa (e reserva para quem não tiver arquivo Fluent 2).

Uso: python tools/icones.py [--exportar [app ...]]
  → assets/icons/svg/*.svg (desenhos Sólido); com --exportar, também
    assets/icons/<app>.png (256) e <app>.ico (16 a 256)
"""
from pathlib import Path

RAIZ = Path(__file__).resolve().parent.parent
SAIDA = RAIZ / "assets" / "icons" / "svg"
FLUENT2 = RAIZ / "assets" / "icons" / "fluent2"
MAKTUB = RAIZ / "assets" / "icons" / "maktub" / "final"  # glossy escolhido (tools/aplicar_maktub.py)

CORES = {
    "relogio": "#7A4FE0",        # violeta
    "calculadora": "#5B7A99",    # ardósia
    "bloco-de-notas": "#0F6CBD", # azul Fluent
    "camera": "#0B8A7E",         # verde-azulado
    "captura": "#E0581C",        # laranja
    "media-player": "#C82E6E",   # framboesa
    "notas-adesivas": "#E3A200", # amarelo-ouro
}


def circulo(cx, cy, r):
    """Círculo como dois arcos (fecha bem com evenodd)."""
    return f"M{cx - r} {cy}A{r} {r} 0 1 0 {cx + r} {cy}A{r} {r} 0 1 0 {cx - r} {cy}Z"


def ret(x, y, w, h, r=0):
    """Retângulo arredondado como caminho."""
    if r == 0:
        return f"M{x} {y}H{x + w}V{y + h}H{x}Z"
    return (
        f"M{x + r} {y}H{x + w - r}A{r} {r} 0 0 1 {x + w} {y + r}V{y + h - r}"
        f"A{r} {r} 0 0 1 {x + w - r} {y + h}H{x + r}A{r} {r} 0 0 1 {x} {y + h - r}"
        f"V{y + r}A{r} {r} 0 0 1 {x + r} {y}Z"
    )


def svg(cor, *caminhos, regra="evenodd"):
    corpo = "".join(f'<path fill-rule="{regra}" d="{c}"/>' for c in caminhos)
    return f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 256 256" fill="{cor}">{corpo}</svg>\n'


def icones():
    c = CORES
    out = {}

    # Relógio: disco cheio, ponteiros vazados (10h10 → ponteiro curto a 60°).
    ponteiros = "M118 70A10 10 0 0 1 138 70V122L168 139.3A10 10 0 0 1 158 156.6L124 137A12 12 0 0 1 118 127Z"
    out["relogio"] = svg(c["relogio"], circulo(128, 128, 108) + ponteiros)
    ponteiros16 = "M114 60A14 14 0 0 1 142 60V120L172 137.3A14 14 0 0 1 158 161.6L122 141A14 14 0 0 1 114 128Z"
    out["relogio-16"] = svg(c["relogio"], circulo(128, 128, 116) + ponteiros16)

    # Calculadora: corpo em pé, visor e 2×3 teclas vazados.
    teclas = "".join(ret(x, y, 36, 28, 10) for y in (118, 158, 198) for x in (76, 144) if not (x == 144 and y == 198))
    igual = ret(144, 198, 36, 28, 10)
    out["calculadora"] = svg(c["calculadora"], ret(48, 16, 160, 224, 36) + ret(76, 44, 104, 50, 12) + teclas + igual)
    teclas16 = "".join(ret(x, y, 44, 40, 12) for y in (128, 184) for x in (72, 140))
    out["calculadora-16"] = svg(c["calculadora"], ret(40, 12, 176, 232, 40) + ret(72, 40, 112, 60, 14) + teclas16)

    # Bloco de Notas: folha com o canto superior direito cortado e linhas vazadas.
    folha = "M84 16H156L212 72V204A36 36 0 0 1 176 240H84A36 36 0 0 1 48 204V52A36 36 0 0 1 84 16Z"
    linhas = ret(80, 104, 96, 20, 10) + ret(80, 144, 96, 20, 10) + ret(80, 184, 60, 20, 10)
    out["bloco-de-notas"] = svg(c["bloco-de-notas"], folha + linhas)
    linhas16 = ret(76, 112, 104, 28, 14) + ret(76, 172, 72, 28, 14)
    out["bloco-de-notas-16"] = svg(c["bloco-de-notas"], folha + linhas16)

    # Câmera: corpo com visor em cima, lente vazada com miolo cheio.
    corpo = (
        "M56 64H84L96.7 42A16 16 0 0 1 110.6 34H145.4A16 16 0 0 1 159.3 42L172 64H200"
        "A36 36 0 0 1 236 100V188A36 36 0 0 1 200 224H56A36 36 0 0 1 20 188V100A36 36 0 0 1 56 64Z"
    )
    out["camera"] = svg(c["camera"], corpo + circulo(128, 144, 56) + circulo(128, 144, 30))
    out["camera-16"] = svg(c["camera"], corpo + circulo(128, 144, 60))

    # Ferramenta de Captura: marca de recorte (dois "L" encaixados), cheia.
    l1 = ret(40, 16, 36, 168, 16) + ret(40, 152, 200, 36, 16)
    l2 = ret(16, 68, 200, 36, 16) + ret(180, 68, 36, 172, 16)
    out["captura"] = svg(c["captura"], l1, l2, regra="nonzero")
    l1b = ret(36, 12, 44, 176, 20) + ret(36, 148, 208, 44, 20)
    l2b = ret(12, 64, 208, 44, 20) + ret(176, 64, 44, 180, 20)
    out["captura-16"] = svg(c["captura"], l1b, l2b, regra="nonzero")

    # Media Player: disco cheio com "play" arredondado vazado (centro óptico deslocado à direita).
    play = "M108 82.6A10 10 0 0 1 123 74L183 119.3A10 10 0 0 1 183 136.7L123 182A10 10 0 0 1 108 173.4Z"
    out["media-player"] = svg(c["media-player"], circulo(128, 128, 108) + play)
    play16 = "M100 72A14 14 0 0 1 121 60L190 116A14 14 0 0 1 190 140L121 196A14 14 0 0 1 100 184Z"
    out["media-player-16"] = svg(c["media-player"], circulo(128, 128, 116) + play16)

    # Notas Autoadesivas: quadrado com a ponta inferior direita levantada (cheia, separada por um vão).
    bloco = "M56 24H200A32 32 0 0 1 232 56V156H180A24 24 0 0 0 156 180V232H56A32 32 0 0 1 24 200V56A32 32 0 0 1 56 24Z"
    ponta = "M176 180H232L176 236Z"
    out["notas-adesivas"] = svg(c["notas-adesivas"], bloco, ponta, regra="nonzero")
    out["notas-adesivas-16"] = out["notas-adesivas"]
    return out




def enquadrar(png, tamanho, folga=0.04):
    """Corta a margem transparente (sombra fraca incluída) e centraliza num quadrado.

    Sem isso o desenho fica pequeno na barra de tarefas: os estilos 3D deixam muita
    margem em volta para a sombra no chão.
    """
    from PIL import Image
    im = Image.open(png).convert("RGBA")
    caixa = im.getchannel("A").point(lambda v: 255 if v > 40 else 0).getbbox() or (0, 0, *im.size)
    im = im.crop(caixa)
    lado = round(max(im.size) / (1 - 2 * folga))
    quadro = Image.new("RGBA", (lado, lado), (0, 0, 0, 0))
    quadro.paste(im, ((lado - im.width) // 2, (lado - im.height) // 2))
    return quadro.resize((tamanho, tamanho), Image.LANCZOS)


# Apps que só têm o desenho glossy (sem reserva "Sólido").
SO_MAKTUB = ["lupa", "narrador", "teclado-virtual", "acesso-voz", "legendas", "paint", "executar", "seguranca",
             "firewall", "area-remota", "fotos", "gravador-de-som", "clima", "noticias", "game-bar", "mapa-caracteres", "wordpad", "leitor-pdf", "scanner", "gravador-de-passos", "tela-sem-fio"]


def exportar(so=()):
    """Renderiza cada fonte grande (render_png.py da skill), enquadra e monta os .ico."""
    import io
    import struct
    import subprocess
    import sys

    render = Path.home() / ".claude/skills/logo-design/scripts/render_png.py"
    tmp = SAIDA / "png"
    tmp.mkdir(exist_ok=True)
    destino = RAIZ / "assets" / "icons"
    tamanhos = [16, 20, 24, 32, 40, 48, 64, 256]
    for nome in [*CORES, *SO_MAKTUB]:
        if so and nome not in so:
            continue
        f2 = FLUENT2 / f"{nome}.svg"
        mk = MAKTUB / f"{nome}.svg"
        if mk.exists():
            fontes = {"pequena": MAKTUB / f"{nome}-16.svg", "grande": mk}
        elif f2.exists():
            fontes = {"pequena": f2, "grande": f2}
        else:
            fontes = {"pequena": SAIDA / f"{nome}-16.svg", "grande": SAIDA / f"{nome}.svg"}
        renders = {}
        for chave, fonte in fontes.items():
            arq = tmp / f"{nome}-{chave}.png"
            subprocess.run([sys.executable, str(render), str(fonte), "-o", str(arq), "--size", "1024"],
                           check=True, capture_output=True)
            renders[chave] = arq
        pngs = []
        for t in tamanhos:
            im = enquadrar(renders["pequena" if t <= 32 else "grande"], t, folga=0.02 if t <= 32 else 0.04)
            buf = io.BytesIO()
            im.save(buf, "PNG")
            pngs.append((t, buf.getvalue()))
        # PNG grande para a janela do Slint.
        enquadrar(renders["grande"], 256).save(destino / f"{nome}.png")
        # ICO com entradas PNG (aceito pelo Windows desde o Vista).
        cab = struct.pack("<HHH", 0, 1, len(pngs))
        dirs, dados = b"", b""
        off = 6 + 16 * len(pngs)
        for t, b in pngs:
            dirs += struct.pack("<BBBBHHII", t % 256, t % 256, 0, 0, 1, 32, len(b), off + len(dados))
            dados += b
        (destino / f"{nome}.ico").write_bytes(cab + dirs + dados)
        print("ico", nome)


if __name__ == "__main__":
    import sys as _sys

    SAIDA.mkdir(parents=True, exist_ok=True)
    for nome, conteudo in icones().items():
        (SAIDA / f"{nome}.svg").write_text(conteudo, encoding="utf-8")
    print("SVGs em", SAIDA)
    if "--exportar" in _sys.argv:
        exportar([a for a in _sys.argv[1:] if not a.startswith("-")])
