# Roda main(inputs) numa pasta própria: sem rede, sem outros programas e sem os arquivos da pessoa.
import sys, os, json, io, site, traceback, base64, ctypes, datetime
D = os.path.normcase(os.path.realpath(os.getcwd()))
_N = lambda p: os.path.normcase(os.path.realpath(p))
_W = os.environ.get('SYSTEMROOT', 'C:\\Windows')
for _p in [site.getusersitepackages()]:
    if os.path.isdir(_p) and _p not in sys.path: sys.path.append(_p)
_LE = [D] + [_N(p) for p in {sys.prefix, sys.base_prefix, os.path.dirname(os.__file__), *site.getsitepackages(), site.getusersitepackages(), os.path.join(_W, 'Fonts')}]
def _em(p, l):
    if isinstance(p, int): return True
    p = os.fsdecode(p) if p is not None else D
    if p.lower() in ('nul', os.devnull): return True
    q = _N(p); return any(q == r or q.startswith(r.rstrip('\\/') + os.sep) for r in l)
_MUDA = {'os.remove', 'os.rename', 'os.mkdir', 'os.rmdir', 'os.link', 'os.symlink', 'os.truncate', 'os.utime', 'os.chmod', 'os.chdir', 'shutil.rmtree', 'shutil.move', 'shutil.copyfile', 'shutil.copytree'}
_NAO = ('socket.', 'subprocess.', 'os.system', 'os.exec', 'os.spawn', 'os.posix_spawn', 'os.startfile', 'os.kill', 'os.fork', 'webbrowser.', 'winreg.CreateKey', 'winreg.SetValue', 'winreg.DeleteKey', 'winreg.DeleteValue', 'winreg.SaveKey', 'winreg.LoadKey', 'ctypes.call_function', 'ctypes.cdata', 'urllib.', 'ftplib.', 'smtplib.', 'http.client.', '_winapi.CreateProcess', '_winapi.OpenProcess', '_winapi.TerminateProcess', '_winapi.CreateJunction', '_winapi.CreateFile', '_winapi.CreateNamedPipe', 'msvcrt.')
_vez = [False]
def _guarda(ev, a):
    if _vez[0]: return
    _vez[0] = True
    try:
        m = None
        if ev == 'open':
            p, modo, fl = a; esc = (isinstance(modo, str) and any(c in modo for c in 'wax+')) or (modo is None and isinstance(fl, int) and fl & (os.O_WRONLY | os.O_RDWR | os.O_CREAT | os.O_TRUNC | os.O_APPEND))
            if not _em(p, [D] if esc else _LE): m = 'O código só alcança os arquivos da própria pasta'
        elif ev in ('os.listdir', 'os.scandir'):
            if not _em(a[0], _LE): m = 'O código só alcança os arquivos da própria pasta'
        elif ev in _MUDA:
            if not all(_em(x, [D]) for x in a if isinstance(x, (str, bytes, os.PathLike))): m = 'O código só alcança os arquivos da própria pasta'
        elif ev == 'ctypes.dlopen':
            n = a[0]
            if n and not _em(n, _LE): m = 'O código não pode abrir bibliotecas do Windows'
        elif ev.startswith(_NAO): m = 'O código roda sem rede e sem abrir programas'
    finally: _vez[0] = False
    if m: raise PermissionError(m)
def _conv(x):
    if hasattr(x, 'to_dict'):
        try: return x.to_dict('records')
        except TypeError: return x.to_dict()
    if hasattr(x, 'tolist'): return x.tolist()
    if hasattr(x, 'item'): return x.item()
    if isinstance(x, (datetime.date, datetime.time)): return x.isoformat()
    if isinstance(x, (set, frozenset, tuple)): return list(x)
    if isinstance(x, (bytes, bytearray)): return {'$content-type': 'application/octet-stream', '$content': base64.b64encode(x).decode()}
    return str(x)
_ent = json.load(open('entradas.json', encoding='utf-8')); _src = open('codigo.py', encoding='utf-8').read()
class _Saida(io.StringIO):
    def write(self, s):
        if self.tell() < 100000: super().write(s)
        return len(s)
_out = _Saida(); sys.stdout = sys.stderr = _out; _r = {}
sys.addaudithook(_guarda)
try:
    _g = {'__name__': 'codigo'}
    exec(compile(_src, 'codigo.py', 'exec'), _g)
    if not callable(_g.get('main')): raise NameError('escreva a função main(inputs)')
    _r['resultado'] = json.loads(json.dumps(_g['main'](_ent), default=_conv, ensure_ascii=False))
except BaseException as e:
    ln = getattr(e, 'lineno', None) if isinstance(e, SyntaxError) else next((f.lineno for f in reversed(traceback.extract_tb(e.__traceback__)) if f.filename == 'codigo.py'), None)
    _r = {'erro': f"{type(e).__name__}: {e}" + (f' (linha {ln})' if ln else '')}
_r['saida'] = _out.getvalue()
with open('resultado.json', 'w', encoding='utf-8') as f: json.dump(_r, f, ensure_ascii=False)
