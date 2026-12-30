"""Confere docs/office/auditoria/<app>.tsv: colunas, estados, fontes e se cada prova existe mesmo no código e no teste."""
import sys, glob, collections, pathlib
R = pathlib.Path(__file__).resolve().parents[3]
le = lambda ps: '\n'.join(pathlib.Path(p).read_text(encoding='utf8', errors='ignore') for p in ps)
EST = ['existe', 'parcial', 'falta', '2fase', 'inviavel']
OFICIAL = ('microsoft.com', 'clipchamp.com', 'sway.com', 'sway.office.com', 'office.com', 'loop.cloud.microsoft', 'microsoft365.com', 'onenote.com')
def confere(app):
    g = lambda x: glob.glob(str(R / x), recursive=True)
    cen = app in ('slides', 'publicador', 'diagramas'); pastas = [f'crates/office/src/{app}/**/*', f'crates/office/src/{app}.rs', 'crates/office/src/comum.rs', 'crates/office/src/comum/**/*', f'crates/office/ui/{app}/**/*', 'crates/office/ui/comum/*', 'crates/core/ui/shared/so.js'] + (['crates/office/src/cena/**/*'] if cen else [])
    cod = le([p for x in pastas for p in g(x) if pathlib.Path(p).suffix in ('.rs', '.html', '.js', '.css')])
    tst = le(g(f'tests/office/{app}*.mjs') + ([p for q in ('util', 'teclas', 'mais') for p in g(f'tests/office/cena.{q}.mjs')] if cen else []) + (g('tests/office/calc.mjs') if app == 'planilha' else [])); erros = []; n = collections.Counter(); vistos = set()
    for i, l in enumerate((R / f'docs/office/auditoria/{app}.tsv').read_text(encoding='utf8').splitlines(), 1):
        if not l.strip(): continue
        c = l.split('\t'); c += [''] * (7 - len(c)) if len(c) >= 5 else []
        if len(c) != 7: erros.append(f'{i}: {len(c)} colunas'); continue
        c = [x.strip() for x in c]; area, f, e, d, u, pc, pt = c; n[e] += 1
        if e not in EST: erros.append(f'{i}: estado "{e}"')
        if (area, f) in vistos: erros.append(f'{i}: repetida "{f}"')
        vistos.add((area, f)); host = u.split('/')[2] if u.startswith('https://') and u.count('/') >= 2 else ''
        if not any(host == o or host.endswith('.' + o) for o in OFICIAL): erros.append(f'{i}: fonte não oficial "{u}"')
        if e in ('parcial', '2fase', 'inviavel') and len(d) < 5: erros.append(f'{i}: falta detalhe')
        if e in ('existe', 'parcial') and (len(pc) < 6 or pc not in cod): erros.append(f'{i}: prova de código não achada "{pc[:60]}"')
        if e == 'existe' and (len(pt) < 6 or pt not in tst): erros.append(f'{i}: prova de teste não achada "{pt[:60]}"')
    return n, erros
if __name__ == '__main__':
    sys.stdout.reconfigure(encoding='utf8')
    for a in sys.argv[1:]:
        n, e = confere(a); print(a, sum(n.values()), dict(n), f'{len(e)} erro(s)'); print('\n'.join(e[:60]))
