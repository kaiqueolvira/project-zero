#!/usr/bin/env bash
# Publica a versão estável de um grupo (compila e passou nos testes) para o programa único. Uso: bash tools/estavel.sh power|office|more
cd "$(dirname "$0")/.." || exit 1; g="$1"; case "$g" in power|office|more) ;; *) echo "grupo?"; exit 1;; esac
# Só publica se o código compila exatamente como está.
CARGO_TARGET_DIR="target/$g" cargo build -q -j 5 -p "so-$g" --message-format short 2>&1 | grep -E 'error'; [ "${PIPESTATUS[0]}" = 0 ] || { echo "não compila: nada publicado"; exit 1; }
# Compilar não basta: o executável tem de abrir e responder.
node tools/abre.mjs "target/$g/debug/so-$g.exe" || { echo "não abre: nada publicado"; exit 1; }
d="target/estavel/$g"; n="$d.novo.$$"; mkdir -p "$n" && tar cf - -C "crates/$g" . | tar xf - -C "$n" || exit 1
[ -d "$d" ] && mv "$d" "$d.velho.$$"; mv "$n" "$d" && rm -rf "target/estavel/$g".velho.*; date +"%d/%m %H:%M" > "target/estavel/$g.txt"; echo "publicado: $g"
