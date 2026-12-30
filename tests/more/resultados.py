"""Põe nos documentos o resultado real da última rodada. Uso: python resultados.py <pasta com app.txt>"""
import re, sys, pathlib
linhas = []
for a in 'notas tarefas planos agenda listas quadro blocos historias estudio video midia arquivos assistente'.split():
    f = pathlib.Path(sys.argv[1]) / (a + '.txt'); t = f.read_text(encoding='utf8') if f.exists() else ''
    m = re.findall(a + r': (OK|FALHOU) · (\d+/\d+) partes · (\d+/\d+) comandos', t)
    if not m: print(a, 'sem resultado'); continue
    e, p, c = m[-1]; n, d = c.split('/'); ok = e == 'OK' and n == d
    r = f'{c} comandos, {p} partes' + ('' if ok else ' (com falha)')
    q = pathlib.Path('docs/more') / (a + '.md'); s = q.read_text(encoding='utf8')
    s = re.sub(r'(último resultado: \*\*)[^*]*(\*\*)', lambda k: k[1] + r + k[2], s, count=1); q.write_text(s, encoding='utf8', newline='\n')
    linhas.append(f"| {a} | {'pronto' if ok else 'com falha'} | {c} |"); print(a, r)
q = pathlib.Path('docs/more/ANDAMENTO.md'); s = q.read_text(encoding='utf8')
s = re.sub(r'(\|---\|---\|---\|\n)(?:\|.*\n)*', lambda k: k[1] + '\n'.join(linhas) + '\n', s); q.write_text(s, encoding='utf8', newline='\n')
