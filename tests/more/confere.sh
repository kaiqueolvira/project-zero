#!/usr/bin/env bash
# Só confere os erros de compilação do grupo, sem gerar o exe (bem mais rápido que build.sh).
cd "$(dirname "$0")/../.." && CARGO_TARGET_DIR=target/more cargo check -j 5 -p so-more 2>&1 | awk '/^error/{e=1} /^warning/{e=0} e||/Finished|could not compile/' | head -${1:-120} | cut -c1-260
