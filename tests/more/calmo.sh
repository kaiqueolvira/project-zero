#!/bin/bash
# Roda, uma por vez, tudo o que ainda não passou, esperando a máquina aliviar antes de cada parte. Uso: bash tests/more/calmo.sh VOLTAS app...
{
cd "$(dirname "$0")/../.." || exit 1; v=$1; shift
livre() { for _ in $(seq 4); do a=$(date +%s%N); /usr/bin/true; b=$(date +%s%N); [ $(((b - a) / 1000000)) -lt 2500 ] && return; sleep 10; done; }
for n in $(seq "$v"); do f=0
  for app in "$@"; do for p in $(node tests/more/$app.mjs total | sed -n 's/^ *partes \(sem passar\|de antes da última mudança\): //p' | tr -d ','); do livre
    r=$(BX=90000 ESP=90000 LIM=${LIM:-580} timeout $((${LIM:-580} + 15)) node tests/more/$app.mjs $p < /dev/null 2>&1 | grep -v "memória livre\|^ *$" | tail -5)
    if echo "$r" | grep -q ": OK ·"; then echo "$(date +%H:%M) ok $app/$p"; else f=$((f + 1)); echo "$(date +%H:%M) FALHA $app/$p :: $(echo "$r" | tr '\n' ' ' | cut -c1-420)"; fi
  done; echo "$(date +%H:%M) volta $n $(node tests/more/$app.mjs total | tail -1)"; done
  [ $f = 0 ] && break
done; echo "$(date +%H:%M) FIM"; exit; }
