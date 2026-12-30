#!/usr/bin/env bash
# Roda um teste. O limite (90 s; mude com LIM=) está no util.mjs.
cd "$(dirname "$0")/../.."; node "tests/more/$1.mjs" "${@:2}" 2>&1 | grep --line-buffered -vE '^\s*$|Call log'; exit 0
