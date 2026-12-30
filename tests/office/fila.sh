# Fila de testes em segundo plano: no máximo dois por vez, e o segundo só com memória livre de sobra (navegador sem memória cai e falseia o teste).
cd C:/Users/Kaiqu/Desktop/Claude/pessoal/superoffice/tests/office; livre() { node -p "Math.round(require('os').freemem()/1e8)"; }
for p in "$@"; do while [ $(jobs -rp | wc -l) -ge 2 ] || { [ $(jobs -rp | wc -l) -ge 1 ] && [ $(livre) -lt 32 ]; }; do sleep 1; done; (node $p.mjs > saida/t-$p.txt 2>&1; echo "== $p: $(grep -v 'sem teste' saida/t-$p.txt | head -c 1000)") & sleep 4; done; wait; echo FIM
