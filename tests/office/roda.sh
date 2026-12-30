# Compila e, se der certo, roda as partes de teste pedidas, duas por vez. Uso: roda.sh planilha.edicao planilha.dados …
cd C:/Users/Kaiqu/Desktop/Claude/pessoal/superoffice; mkdir -p tests/office/saida
if [ "$SEM" = "" ]; then CARGO_TARGET_DIR=target/office cargo build -j 5 -p so-office --message-format short > tests/office/saida/build.txt 2>&1 || { grep "error" tests/office/saida/build.txt | cut -c1-300 | head -${N:-60}; exit 1; }; echo "compilou $(date +%T)"; fi
cd tests/office; i=0; for p in "$@"; do node $p.mjs > saida/t-$p.txt 2>&1 & i=$((i+1)); [ $((i % ${P:-2})) = 0 ] && wait; done; wait
for p in "$@"; do grep -v "sem teste" saida/t-$p.txt | cut -c1-1100; done
