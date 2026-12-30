"""Quantos comandos (botões e menus) de cada app algum teste acionou de verdade. Uso: python tools/cobertura.py [app]  (com app, lista os nunca acionados)"""
import glob, json, os, sys, datetime
os.chdir(os.path.join(os.path.dirname(os.path.abspath(__file__)), '..'))
sys.stdout.reconfigure(encoding='utf-8'); T = [0, 0]
for g in ('more', 'office', 'power'):
    for d in sorted(glob.glob(f'tests/{g}/saida/*/')):
        a = os.path.basename(d.rstrip('/\\')); novo = (0, []); ac = {}; ruins = 0
        for f in glob.glob(d + '*.json'):
            try: j = json.load(open(f, encoding='utf-8'))
            except Exception: ruins += 1; continue
            if not isinstance(j, dict): continue
            j = {'todos': j.get('todos') or j.get('all') or [], 'acionados': j.get('acionados') or j.get('feitos') or j.get('fired') or []}
            if not j['todos']: continue
            t = os.path.getmtime(f)
            if t > novo[0]: novo = (t, j['todos'])
            for c in j.get('acionados', []): ac[c] = max(ac.get(c, 0), t)
        todos = set(novo[1]); 
        if not todos: print(f'{g:7}{a:12} sem registro'); continue
        ok = todos & set(ac); T[0] += len(ok); T[1] += len(todos)
        if len(sys.argv) > 1:
            if a == sys.argv[1]: print('\n'.join(sorted(todos - ok)))
            continue
        dia = datetime.datetime.now().timestamp() - 86400
        print(f'{g:7}{a:12}{len(ok):5}/{len(todos):<5}{100 * len(ok) // len(todos):4}%  nas últimas 24h: {sum(ac[c] > dia for c in ok):5}  registros ruins: {ruins}')
if len(sys.argv) < 2: print(f'total {T[0]}/{T[1]} {100 * T[0] / T[1]:.1f}%')
