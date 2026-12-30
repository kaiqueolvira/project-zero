"""Mostra as linhas de um estado: python lista.py <estado> <app>..."""
import sys, pathlib
sys.stdout.reconfigure(encoding='utf8')
for a in sys.argv[2:]:
    for i, l in enumerate((pathlib.Path(__file__).parent / f'{a}.tsv').read_text(encoding='utf8').splitlines(), 1):
        c = l.split('\t')
        if c[2] == sys.argv[1]: print(a, i, c[0], '|', c[1], '|', c[3][:260])
