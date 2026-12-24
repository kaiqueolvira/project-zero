# Muda volumes NTFS com o nosso código e confere com o ntfs-3g. Só arquivos comuns.
# Uso, como root no WSL: sh ntfs_gravar.sh <pasta de trabalho> <ntfs_gravar.exe>
set -e
export LC_ALL=C.UTF-8
aqui=$(cd "$(dirname "$0")" && pwd)
exe=$(realpath "$2")
mkdir -p "$1"; cd "$1"
t=$(mktemp -d)
trap 'cd /; umount "$t/m" 2>/dev/null || true; rm -rf "$t"' EXIT
mkdir "$t/m"
for grupo in 4096 512 8192; do
    truncate -s 48M "$t/v"
    mkntfs -q -Q -F -c $grupo -L Prova "$t/v" >/dev/null 2>&1
    ntfs-3g "$t/v" "$t/m"
    echo oi > "$t/m/a.txt"; echo comprido > "$t/m/nome comprido.txt"; mkdir "$t/m/d"
    i=0; while [ $i -lt 100 ]; do echo $i > "$t/m/d/arquivo numero $i"; i=$((i+1)); done
    umount "$t/m"
    cp "$t/v" antes.img
    for corte in 0 1; do
        "$exe" antes.img depois.img $((grupo + corte)) $corte
        cp depois.img "$t/x"
        # Só olha, sem consertar; o próprio ntfs-3g não pode achar nada a dizer.
        ntfsfix -n "$t/x" > "$t/fix" 2>&1 || { cat "$t/fix"; exit 1; }
        ntfs-3g -o ro "$t/x" "$t/m"
        python3 "$aqui/ntfs_gravar.py" "$t/m" depois.img.certo
        umount "$t/m"
        livres=$(ntfsinfo -m "$t/x" | sed -n 's/.*Free Clusters: \([0-9]*\).*/\1/p')
        [ "$livres" = "$(tail -n 1 depois.img.certo | cut -d' ' -f1)" ]
        # E ele precisa conseguir continuar dali.
        ntfs-3g "$t/x" "$t/m"
        python3 "$aqui/ntfs_gravar.py" "$t/m" depois.img.certo mudar
        umount "$t/m"
        echo "$grupo, corte $corte: igual, $livres grupos livres"
    done
done
