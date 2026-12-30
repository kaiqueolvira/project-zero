# Espera até haver memória livre (GB, padrão 3) por no máximo 40 min: outras compilações do computador passam na frente.
q=${1:-3}; for i in $(seq 240); do m=$(awk '/MemFree/{print int($2/1048576)}' /proc/meminfo); [ "$m" -ge "$q" ] && { echo "memória livre: ${m} GB"; exit 0; }; sleep 10; done; echo "sem memória livre"; exit 1
