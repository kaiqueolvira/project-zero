"""Refaz a tabela do ANDAMENTO.md com o que os testes gravaram e com a paridade das tabelas .tsv."""
import pathlib, re, subprocess, sys
sys.path.insert(0, str(pathlib.Path(__file__).parent)); from confere import confere
sys.stdout.reconfigure(encoding='utf8')
D = pathlib.Path(__file__).resolve().parents[1]; R = D.parents[1]; o = ['| App | Testes | Comandos testados | Paridade | Falta | Em parte | 2ª fase |', '|---|---|---|---|---|---|---|']
for a in 'notas tarefas planos agenda listas quadro blocos historias estudio video midia arquivos assistente'.split():
    s = subprocess.run(['node', f'tests/more/{a}.mjs', 'total'], cwd=R, capture_output=True, text=True, encoding='utf8').stdout; m = re.findall(r'(\w+) · (\d+/\d+) partes · (\d+/\d+)', s)
    n, _ = confere(a); l = n['existe'] + n['parcial'] + n['falta']; x = m[-1] if m else ('?', '?', '?')
    o.append(f'| {a} | {x[1]} {"passou" if x[0] == "OK" else "incompleto"} | {x[2]} | {n["existe"]}/{l} ({100 * n["existe"] // l if l else 0}%) | {n["falta"]} | {n["parcial"]} | {n["2fase"]} |')
f = D / 'ANDAMENTO.md'; t = f.read_text(encoding='utf8'); t = re.sub(r'\| App \|[^\n]*\n(\|[^\n]*\n)+', lambda _: '\n'.join(o) + '\n', t, count=1); f.write_text(t, encoding='utf8', newline='\n'); print('\n'.join(o))
