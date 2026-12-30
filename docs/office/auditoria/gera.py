"""Gera docs/office/<app>.md e PARIDADE.md a partir dos .tsv. O trecho a partir de "## Autoavaliação" é escrito à mão e fica."""
import pathlib, re, sys, collections
sys.stdout.reconfigure(encoding='utf8'); A = pathlib.Path(__file__).resolve().parent; D = A.parent
APPS = [('texto', 'Texto', 'Word'), ('planilha', 'Planilha', 'Excel'), ('slides', 'Slides', 'PowerPoint'), ('banco', 'Banco', 'Access'), ('publicador', 'Publicador', 'Publisher'), ('diagramas', 'Diagramas', 'Visio')]
MARCA = {'existe': '[x]', 'parcial': '[~]', 'falta': '[ ]', '2fase': '2ª fase', 'inviavel': 'inviável'}
quais = sys.argv[1:]; tab = []; decidir = []; tot = collections.Counter()
for a, nome, orig in APPS:
    f = A / f'{a}.tsv'
    if not f.exists(): continue
    L = [([c.strip() for c in l.split('\t')] + [''] * 7)[:7] for l in f.read_text(encoding='utf8').splitlines() if l.strip()]; L = [c for c in L if c[2] in MARCA]
    n = collections.Counter(c[2] for c in L); t = sum(n.values()); tot.update(n); loc = n['existe'] + n['parcial'] + n['falta']; pct = round(100 * n['existe'] / loc); nota = f"{10 * (n['existe'] + n['parcial'] / 2) / loc:.1f}".replace('.', ',')
    tab.append(f"| {nome} | {orig} | {t} | {n['existe']} | {n['parcial']} | {n['falta']} | {n['2fase']} | {n['inviavel']} | {pct}% | {nota} |"); decidir += [(nome, c[1], c[3]) for c in L if c[2] == 'inviavel']
    if quais and a not in quais: continue
    md = D / f'{a}.md'; velho = md.read_text(encoding='utf8') if md.exists() else ''; m = re.search(r'^## Autoavaliação[\s\S]*', velho, re.M); fim = m[0].rstrip() if m else '## Autoavaliação\nA escrever.'
    o = [f'# {nome} (equivale ao {orig})', '', f"**{t} funções do original: {n['existe']} existem com teste, {n['parcial']} em parte, {n['falta']} faltam, {n['2fase']} são 2ª fase e {n['inviavel']} são inviáveis.** Das que cabem numa máquina só, {pct}% estão prontas. Paridade medida: {nota} de 10 (pronta vale 1, em parte vale meio).", '', '`[x]` existe e tem teste do efeito · `[~]` em parte · `[ ]` falta · `2ª fase` só faz sentido em rede · `inviável` com motivo', f'Provas no código e no teste: `auditoria/{a}.tsv`. As páginas de support.microsoft.com recusam leitura automática (erro 403); nelas a fonte foi vista só pelo resumo da busca.', '']
    ar = {}; fo = {}
    for c in L: ar.setdefault(c[0], []).append(c)
    for x, cs in ar.items():
        o.append(f'## {x}'); o += [f'- {MARCA[c[2]]} {c[1]}' + (f': {c[3]}' if c[3] and c[2] != 'existe' else '') + f' [{fo.setdefault(c[4], len(fo) + 1)}]' for c in cs]; o.append('')
    o += ['## Fontes'] + [f'{k}. {u}' for u, k in fo.items()] + ['', fim, '']; md.write_text('\n'.join(o), encoding='utf8', newline='\n'); print(a, t, dict(n), f'{pct}%', nota)
T = sum(tot.values()); loc = tot['existe'] + tot['parcial'] + tot['falta']
o = ['# Paridade do grupo office', '', 'Contagem função por função contra a documentação oficial. "Pronto" considera só o que cabe numa máquina.', '', '| App | Original | Total | Existe | Em parte | Falta | 2ª fase | Inviável | Pronto | Nota |', '|---|---|---|---|---|---|---|---|---|---|'] + tab + [f"| **Total** | | **{T}** | {tot['existe']} | {tot['parcial']} | {tot['falta']} | {tot['2fase']} | {tot['inviavel']} | {round(100 * tot['existe'] / loc)}% | |", '', '## Para o dono decidir', '', '| App | Função | Motivo |', '|---|---|---|'] + [f"| {x} | {y} | {z.replace('|', '/')} |" for x, y, z in decidir] + ['']
(D / 'PARIDADE.md').write_text('\n'.join(o), encoding='utf8', newline='\n')
