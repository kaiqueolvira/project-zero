"""Atualiza linhas dos .tsv. Uso: marca.py <arquivo>, linhas "app|começo do nome|estado|nota|prova código|prova teste" (separador: tab)."""
import sys, pathlib
sys.stdout.reconfigure(encoding='utf8'); A = pathlib.Path(__file__).resolve().parent; T = {}
for i, l in enumerate(pathlib.Path(sys.argv[1]).read_text(encoding='utf8').splitlines(), 1):
    if not l.strip() or l[0] == '#': continue
    c = (l.split('\t') + [''] * 6)[:6]; app, nome, est, nota, pc, pt = c
    if app not in T: T[app] = [(x.split('\t') + [''] * 7)[:7] for x in (A / f'{app}.tsv').read_text(encoding='utf8').splitlines()]
    q = [r for r in T[app] if r[1] == nome] or [r for r in T[app] if r[1].startswith(nome)]
    if len(q) != 1: print(f'{i}: {len(q)} linhas para "{nome}"', [r[1] for r in q][:4]); continue
    r = q[0]; r[2] = est; r[3] = nota; r[5] = pc or r[5]; r[6] = pt or r[6]
for a, L in T.items(): (A / f'{a}.tsv').write_text('\n'.join('\t'.join(r) for r in L) + '\n', encoding='utf8', newline='\n')
