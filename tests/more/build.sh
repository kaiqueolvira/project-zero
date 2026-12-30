#!/usr/bin/env bash
# Compila o grupo em target/more. Os testes usam a cópia em target/more/teste, para compilar e testar ao mesmo tempo.
{
cd "$(dirname "$0")/../.." || exit 1
CARGO_TARGET_DIR=target/more cargo build --offline -j 2 -p so-more 2>&1 | awk '/^error/{e=1} /^warning/{e=0} e||/Finished|could not compile/' | head -${1:-60}
mkdir -p target/more/teste
cd target/more/teste && rm -f velho-*.exe 2>/dev/null
# O exe em uso por um teste pode ser renomeado, mas não sobrescrito.
[ -f so-more.exe ] && mv so-more.exe "velho-$$.exe"
cp ../debug/so-more.exe so-more.exe && echo copiado
exit; }
