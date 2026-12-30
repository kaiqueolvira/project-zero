#!/bin/bash
# Repete, uma por vez, as partes que ainda não passaram. Uso: bash tests/more/faltam.sh app...
cd "$(dirname "$0")/../.." || exit 1
for app in "$@"; do for p in $(node tests/more/$app.mjs total | sed -n 's/^ *partes sem passar: //p' | tr -d ','); do BX=30000 ESP=30000 LIM=170 bash tests/more/roda.sh $app $p < /dev/null 2>&1 | grep -v "memória livre"; done; node tests/more/$app.mjs total; done
