# Cria volumes NTFS em arquivos comuns, com o ntfs-3g, e anota a soma de cada arquivo.
# Uso, como root no Linux: sh ntfs.sh <pasta de saída>
set -e
saida=$1
t=$(mktemp -d)
trap 'cd /; umount "$t/m" 2>/dev/null || true; rm -rf "$t"' EXIT
mkdir "$t/m"
for grupo in 4096 512; do
    truncate -s 48M "$t/v.img"
    mkntfs -q -Q -F -c $grupo -L Prova "$t/v.img" >/dev/null 2>&1
    ntfs-3g -o compression,windows_names,streams_interface=xattr "$t/v.img" "$t/m"
    cd "$t/m"
    mkdir -p "Pasta com acentuação/um/dois/três" cheia comprimida vazia
    printf 'pequeno' > pequeno.txt
    : > vazio.bin
    printf 'fundo' > "Pasta com acentuação/um/dois/três/Fundo ção.txt"
    head -c 3000001 /dev/urandom > grande.bin
    ln pequeno.txt "outro nome.txt"
    ln -s pequeno.txt atalho
    # O conteúdo principal não pode se misturar com os outros.
    python3 -c 'import os; os.setxattr("pequeno.txt", "user.outro", b"escondido")'
    i=0; while [ $i -lt 1500 ]; do echo $i > "cheia/Arquivo numero $i.txt"; i=$((i+1)); done
    # Com buraco no começo e no meio.
    printf fim | dd of=esparso.bin bs=1 seek=2000000 status=none
    printf meio | dd of=esparso.bin bs=1 seek=1000000 conv=notrunc status=none
    # Uma junção, como o Windows as guarda.
    mkdir juncao
    python3 - <<'P'
import os, struct
a, b = r"\??\C:\vazia".encode("utf-16-le"), r"C:\vazia".encode("utf-16-le")
nomes = a + b"\0\0" + b + b"\0\0"
d = struct.pack("<HHHH", 0, len(a), len(a) + 2, len(b)) + nomes
os.setxattr("juncao", "system.ntfs_reparse_data", struct.pack("<IHH", 0xA0000003, len(d), 0) + d)
P
    # Tudo que nasce aqui é comprimido.
    python3 -c 'import os; os.setxattr("comprimida", "system.ntfs_attrib_be", bytes([0, 0, 8, 16]))'
    i=0; while [ $i -lt 9000 ]; do echo "linha $i de um texto que se repete e se repete"; i=$((i+1)); done > comprimida/texto.txt
    head -c 300000 /dev/zero > comprimida/zeros.bin
    head -c 300000 /dev/urandom > comprimida/sorte.bin
    { head -c 100000 /dev/zero; head -c 70000 /dev/urandom; head -c 50000 comprimida/texto.txt; } > comprimida/mistura.bin
    # Em pedacinhos: a descrição não cabe em um registro só.
    # Um grupo com dados e um buraco, milhares de vezes.
    python3 - $grupo <<'P'
import os, sys
n = int(sys.argv[1])
with open("picado.bin", "wb", buffering=0) as f:
    for i in range(3000):
        f.seek(i * 2 * n)
        f.write(os.urandom(n))
P
    sync
    find . -type f -print0 | sort -z | xargs -0 sha256sum > "$t/somas"
    cd /
    umount "$t/m"
    ntfsinfo -F /picado.bin "$t/v.img" | grep -q ATTRIBUTE_LIST
    livres=$(ntfsinfo -m "$t/v.img" | sed -n 's/.*Free Clusters: \([0-9]*\).*/\1/p')
    echo $((livres * grupo)) > "$saida/ntfs-$grupo.livres"
    cp "$t/v.img" "$saida/ntfs-$grupo.img"; cp "$t/somas" "$saida/ntfs-$grupo.txt"
    echo "$grupo: $(wc -l < "$t/somas") arquivos, $livres grupos livres"
done
