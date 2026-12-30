#!/bin/bash
# Roda todas as partes de um app em grupos pequenos e no fim soma. Uso: bash tests/more/tudo.sh agenda
cd "$(dirname "$0")/../.." || exit 1; app=$1; shift
partes=${*:-$(grep -hoE "^ *[a-z_0-9]+: async" $(ls tests/more/$app.mjs tests/more/$app/*.mjs 2>/dev/null) | tr -d ' :' | sed 's/async//' | sort -u) pecas}
echo $partes | xargs -n 5 | while read -r g; do bash tests/more/roda.sh $app $g < /dev/null 2>&1 | grep -v "memória livre"; done
node tests/more/$app.mjs total
