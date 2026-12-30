"""Gera fluent/ui/phosphor.slint (nome -> caractere) a partir do selection.json do phosphor-icons/web.

Uso: python -I tools/gerar_phosphor.py <phosphor-web>/src/regular/selection.json
"""
import json
import sys
from pathlib import Path

j = json.load(open(sys.argv[1], encoding="utf-8"))
linhas = [
    "// Ícones Phosphor (MIT): nome -> caractere. Gerado por tools/gerar_phosphor.py.",
    "// Use com font-family Mk.icon (regular), Mk.icon-bold ou Mk.icon-fill: o código é o mesmo nos três pesos.",
    "export global Ph {",
]
vistos = set()
itens = []
for i in j["icons"]:
    cod = i["properties"]["code"]
    # Um ícone pode ter apelidos ("folder, folder-notch"): cada nome vira uma propriedade.
    for nome in i["properties"]["name"].split(","):
        nome = nome.strip()
        if nome[0].isdigit():
            nome = "n" + nome
        if nome and nome not in vistos:
            vistos.add(nome)
            itens.append((nome, cod))
for nome, cod in sorted(itens):
    linhas.append(f'    out property <string> {nome}: "\\u{{{cod:x}}}";')
linhas.append("}")
saida = Path(__file__).resolve().parent.parent / "fluent" / "ui" / "phosphor.slint"
saida.write_text("\n".join(linhas) + "\n", encoding="utf-8")
print(len(linhas) - 4, "ícones em", saida)
