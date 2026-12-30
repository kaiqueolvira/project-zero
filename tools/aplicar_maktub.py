"""Gera os ícones glossy escolhidos (skill maktub-app-icon) em assets/icons/maktub/final.

Escolha de 19/12/2026: ilustração 3D (estilo object, sem ornamento) para todos, menos o
Media Player, que usa a placa com o play branco. A Captura usa o desenho da moldura com cursor.
Uso: python tools/aplicar_maktub.py [app ...]
Depois rode: python tools/icones.py --exportar [app ...]  (gera os .png e .ico a partir desta pasta).
"""
import subprocess
import sys
from pathlib import Path

RAIZ = Path(__file__).resolve().parent.parent
GLIFOS = RAIZ / "assets" / "icons" / "maktub" / "glifos"
FINAL = RAIZ / "assets" / "icons" / "maktub" / "final"
GLOSSY = Path.home() / ".claude" / "skills" / "maktub-app-icon" / "scripts" / "glossy.py"

ESCOLHA = {
    "relogio": ("relogio-1", ["--style", "object"]),
    "calculadora": ("calculadora-1", ["--style", "object"]),
    "bloco-de-notas": ("bloco-de-notas-1", ["--style", "object"]),
    "camera": ("camera-1", ["--style", "object"]),
    "captura": ("captura-2", ["--style", "object"]),
    "media-player": ("media-player-1-liso", ["--style", "tile", "--glyph", "white", "--accent", "pink"]),
    "notas-adesivas": ("notas-adesivas-1", ["--style", "object"]),
    # Segunda leva (tools/glifos_novos.py), no mesmo estilo.
    "lupa": ("lupa-1", ["--style", "object"]),
    "narrador": ("narrador-1", ["--style", "object"]),
    "teclado-virtual": ("teclado-virtual-1", ["--style", "object"]),
    "acesso-voz": ("acesso-voz-1", ["--style", "object"]),
    "legendas": ("legendas-1", ["--style", "object"]),
    "paint": ("paint-1", ["--style", "object"]),
    "executar": ("executar-1", ["--style", "object"]),
    "seguranca": ("seguranca-1", ["--style", "object"]),
    "firewall": ("firewall-1", ["--style", "object"]),
    "area-remota": ("area-remota-1", ["--style", "object"]),
    # Terceira leva (tools/glifos_terceira.py).
    "fotos": ("fotos-1", ["--style", "object"]),
    "gravador-de-som": ("gravador-de-som-1", ["--style", "object"]),
    "clima": ("clima-1", ["--style", "object"]),
    "noticias": ("noticias-1", ["--style", "object"]),
    "game-bar": ("game-bar-1", ["--style", "object"]),
    "mapa-caracteres": ("mapa-caracteres-1", ["--style", "object"]),
    # Quarta leva (tools/glifos_quarta.py).
    "wordpad": ("wordpad-1", ["--style", "object"]),
    "leitor-pdf": ("leitor-pdf-1", ["--style", "object"]),
    "scanner": ("scanner-1", ["--style", "object"]),
    "gravador-de-passos": ("gravador-de-passos-1", ["--style", "object"]),
    "tela-sem-fio": ("tela-sem-fio-1", ["--style", "object"]),
}

if __name__ == "__main__":
    FINAL.mkdir(parents=True, exist_ok=True)
    for app, (glifo, opcoes) in ESCOLHA.items():
        if sys.argv[1:] and app not in sys.argv[1:]:
            continue
        fonte = str(GLIFOS / f"{glifo}.svg")
        base = [sys.executable, str(GLOSSY), fonte, "--ornament", "none", *opcoes]
        subprocess.run([*base, "-o", str(FINAL / f"{app}.svg")], check=True, capture_output=True)
        subprocess.run([*base, "--small", "-o", str(FINAL / f"{app}-16.svg")], check=True, capture_output=True)
        print("ok", app)
