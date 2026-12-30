#!/usr/bin/env bash
# Confere os tipos dos apps novos sem tocar em crates/more. Uso: ensaio.sh midia blocos quadro historias video estudio
cd "$(dirname "$0")/../../.." || exit 1
R=$(pwd -W); E=target/more/ensaio; N=docs/more/novo; mkdir -p $E/more
cp -r crates/more/src crates/more/ui crates/more/Cargo.toml $E/more/
sed -e 's#members = .*#members = ["more"]#' -e '/^exclude/d' -e "s#\"vendor/#\"$R/vendor/#" Cargo.toml > $E/Cargo.toml; cp Cargo.lock $E/
sed -i "s#\.\./core#$R/crates/core#" $E/more/Cargo.toml
bash $N/instala.sh $E/more "$@"
[ -n "$CORREIO" ] && python -X utf8 $N/agenda_correio.py $E/more
sed -i "s#../core/ui#$R/crates/core/ui#" $E/more/src/*.rs
CARGO_TARGET_DIR=target/more cargo ${ACAO:-check} --manifest-path $E/Cargo.toml --message-format short -j 2 -p so-more ${ARGS} 2>&1 | grep -vE '^ *(Compiling|Checking|Blocking|Adding|Locking|Updating)|warning' | head -${LIN:-120}
