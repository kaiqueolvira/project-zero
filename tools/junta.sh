#!/usr/bin/env bash
# Monta o programa único a partir de uma cópia do código, sem depender de quem está editando. Uso: bash tools/junta.sh PASTA_DA_COPIA
cd "$(dirname "$0")/.." || exit 1; F="$1"; R="$(pwd -W 2>/dev/null || pwd)"; [ -n "$F" ] || { echo "diga a pasta da cópia"; exit 1; }
mkdir -p "$F"; tar cf - Cargo.toml Cargo.lock vendor crates | tar xf - -C "$F" || exit 1
# Grupo com versão estável publicada (tools/estavel.sh) entra por ela.
for g in power office more; do if [ -d "target/estavel/$g" ]; then rm -rf "$F/crates/$g"; mkdir -p "$F/crates/$g"; tar cf - -C "target/estavel/$g" . | tar xf - -C "$F/crates/$g"; echo "$g: estável de $(cat "target/estavel/$g.txt")"; else echo "$g: código atual"; fi; done
# SO_OFFICE=PASTA usa outra cópia do office enquanto ele não publica uma estável.
if [ -n "$SO_OFFICE" ]; then rm -rf "$F/crates/office"; mkdir -p "$F/crates/office"; tar cf - -C "$SO_OFFICE" . | tar xf - -C "$F/crates/office" || exit 1; echo "office: cópia de $SO_OFFICE"; fi
# Otimização leve só no nosso código: os três grupos juntos em otimização cheia pedem 7 GB e travam a máquina. SO_CHEIO=1 usa a cheia.
LEVE=(); [ -n "$SO_CHEIO" ] || for g in power office more; do LEVE+=(--config "profile.release.package.so-$g.opt-level=1"); done
cd "$F" && CARGO_TARGET_DIR="$R/target/superoffice" cargo build --release -j ${SO_J:-2} "${LEVE[@]}" -p superoffice --message-format short 2>&1 | grep -E 'error|Finished'; exit "${PIPESTATUS[0]}"
