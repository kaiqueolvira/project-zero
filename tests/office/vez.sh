# Uma compilação ou uma parte de teste por vez, entre todas as frentes do grupo office.
# Uso: vez.sh compila [frente]   compila (debug) e mostra só erros
#      vez.sh testa <parte>…     roda as partes em sequência (ex.: banco.regras), soltando a vez entre uma e outra
#      vez.sh junto <n> <parte>… roda n partes por vez (mesma vez, sem compilação no meio)
#      vez.sh publica            publica a cópia estável (tools/estavel.sh office)
#      vez.sh unidade [filtro]   testes de unidade em Rust
#      vez.sh app <app>          roda o app inteiro (node <app>.mjs), saída em saida/completo-<app>.txt
# Rode em segundo plano: pode ter de esperar a vez das outras frentes.
cd C:/Users/Kaiqu/Desktop/Claude/pessoal/superoffice || exit 1
T=target/office/.vez
F=target/office/.fila; mkdir -p $F target/office
# Fila por ordem de chegada: só tenta quem tem a senha mais antiga entre os vivos.
pega() { local S p f q d; S=$F/${FURA:-}$(date +%s%N)-$$; : > $S; while :; do
    p=; for f in $(ls $F | sort); do q=${f##*-}; if kill -0 "$q" 2>/dev/null; then p=$q; break; else rm -f "$F/$f"; fi; done
    if [ "$p" = "$$" ] && mkdir $T 2>/dev/null; then break; fi
    d=$(cat $T/pid 2>/dev/null); if [ -n "$d" ] && ! kill -0 "$d" 2>/dev/null; then sleep 1; [ "$(cat $T/pid 2>/dev/null)" = "$d" ] && rm -rf $T; fi; sleep 2; done; echo $$ > $T/pid; rm -f $S; }
solta() { [ "$(cat $T/pid 2>/dev/null)" = "$$" ] && rm -rf $T; }
# O binário abre? (mcp com entrada vazia: não cria janela)
abre() { target/office/debug/so-office.exe mcp texto --data target/office/.abre </dev/null >/dev/null 2>&1; r=$?; [ $r = 0 ]; }
trap 'solta; rm -f $F/*-$$' EXIT
case $1 in
compila) shift; for i in $(seq 40); do pedi=$(date +%s); pega
  # Se outra frente começou uma compilação depois deste pedido, ela já incluiu esta edição: usa o resultado dela.
  if [ "$(cat $F/../.ult-ini 2>/dev/null || echo 0)" -gt "$pedi" ]; then r=$(cat $F/../.ult-r); o=$(cat $F/../.ult-o); else date +%s > $F/../.ult-ini.n; o=$(CARGO_TARGET_DIR=target/office cargo build --offline -j 2 -p so-office --message-format short 2>&1); r=$?; echo "$o" > $F/../.ult-o; echo $r > $F/../.ult-r; mv $F/../.ult-ini.n $F/../.ult-ini; fi; solta; e=$(echo "$o" | grep -E "^error|: error|Finished" | head -40)
  # Com o nome da frente (ex.: compila texto), erro só nos arquivos das outras não conta: espera elas terminarem a edição e tenta de novo.
  if [ $r != 0 ] && [ -n "$1" ] && echo "$e" | grep -q 'src.' && ! echo "$e" | grep -E 'src.' | grep -qE "$1|comum\.rs|lib\.rs"; then sleep 45; continue; fi; break; done; echo "$e"; echo "FIM compila ($r)";;
testa) shift; for p in "$@"; do pega; (cd tests/office; node $p.mjs > saida/t-$p.txt 2>&1); solta; echo "== $p: $(grep -v 'sem teste' tests/office/saida/t-$p.txt | head -c 1500)"; done; echo FIM;;
junto) shift; N=$1; shift; pega; printf '%s\n' "$@" | xargs -P $N -I@ sh -c 'cd tests/office; node @.mjs > saida/t-@.txt 2>&1; echo "== @: $(grep -v "^    at" saida/t-@.txt | tail -1 | cut -c1-200)"'; solta; echo FIM;;
publica) FURA=0; while [ "$(cat $F/../.ult-r 2>/dev/null)" != 0 ] && [ -z "$2" ]; do sleep 3; done; pega; if abre; then bash tools/estavel.sh office; else echo 'o executável não abre: nada publicado'; fi; solta; echo FIM;;
unidade) shift; pega; CARGO_TARGET_DIR=target/office cargo test --offline -j 2 -p so-office --lib "$@" 2>&1 | grep -E '^test |^error|: error|panicked|left:|right:|test result' | grep -v '\.\.\. ok' | cut -c1-400 | head -60; solta; echo FIM;;
app) pega; (cd tests/office; node $2.mjs > saida/completo-$2.txt 2>&1); solta; tail -c 1500 tests/office/saida/completo-$2.txt; echo FIM;;
esac
