# Roda as células Python da pasta, na ordem, com as mesmas variáveis entre elas. Entrada e saída em JSON.
import sys, json, ast, io, re, base64, math, datetime, traceback
sys.path[:] = [p for p in sys.path if p]
_ent = json.loads(sys.stdin.buffer.read().decode('utf-8')); _sai = sys.stdout.buffer; _res = []; _g = {'__name__': '__planilha__'}
def _tabela(m, headers):
    try: import pandas as pd
    except ImportError: return m
    if headers: return pd.DataFrame(m[1:], columns=[str(c) for c in m[0]])
    return pd.DataFrame(m)
def _faz_xl(refs, vals):
    d = dict(zip(refs, vals))
    def xl(ref, headers=False, **k):
        v = d[ref.strip()]
        return _tabela(v, headers) if isinstance(v, list) else v
    return xl
_D0 = datetime.datetime(1899, 12, 30)
def _um(v):
    if v is None or type(v).__name__ in ('NAType', 'NaTType'): return None
    if hasattr(v, 'to_pydatetime'): v = v.to_pydatetime()
    if hasattr(v, 'item') and not isinstance(v, (str, bytes)):
        try: v = v.item()
        except Exception: pass
    if isinstance(v, bool): return v
    if isinstance(v, (int, float)): return {'num': str(v)} if isinstance(v, float) and not math.isfinite(v) else float(v)
    if isinstance(v, datetime.datetime): return (v.replace(tzinfo=None) - _D0).total_seconds() / 86400
    if isinstance(v, datetime.date): return (datetime.datetime(v.year, v.month, v.day) - _D0).days
    return str(v)[:32767]
def _js(v):
    if hasattr(v, 'get_figure') and not hasattr(v, 'savefig'): v = v.get_figure()
    if hasattr(v, 'savefig'):
        b = io.BytesIO(); v.savefig(b, format='png', bbox_inches='tight'); return {'img': 'data:image/png;base64,' + base64.b64encode(b.getvalue()).decode()}
    n = type(v).__name__
    if n == 'Series': v = v.to_frame()
    if n in ('DataFrame', 'Series'):
        if type(v.index).__name__ != 'RangeIndex': v = v.reset_index()
        cab = [] if type(v.columns).__name__ == 'RangeIndex' else [[_um(c) for c in v.columns]]
        return cab + [[_um(c) for c in l] for l in v.itertuples(index=False, name=None)]
    if n == 'ndarray': v = v.tolist()
    if isinstance(v, dict): return [[_um(a), _um(b)] for a, b in v.items()]
    if isinstance(v, (list, tuple, set, range)):
        v = list(v); return [[_um(c) for c in l] if isinstance(l, (list, tuple)) else [_um(l)] for l in v] if v else None
    return _um(v)
for _c in _ent:
    sys.stdout = io.StringIO()
    try:
        _refs = list(dict.fromkeys(r.strip() for r in re.findall(r'''\bxl\(\s*["']([^"']+)["']''', _c['codigo'])))
        _g['xl'] = _faz_xl(_refs, _c['entradas']); _a = ast.parse(_c['codigo'], 'célula'); _u = _a.body.pop() if _a.body and isinstance(_a.body[-1], ast.Expr) else None
        exec(compile(_a, 'célula', 'exec'), _g); _v = eval(compile(ast.Expression(_u.value), 'célula', 'eval'), _g) if _u else None
        _v = _js(_v) if _v is not None else sys.stdout.getvalue().rstrip('\n'); _res.append('' if _v is None else _v)
    except BaseException as e: _res.append({'erro': f'{type(e).__name__}: {e}'[:500]})
_sai.write(b'\x1e' + json.dumps(_res).encode()); _sai.flush()
