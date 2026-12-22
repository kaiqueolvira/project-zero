"""Exporta chaves reais, reimporta numa chave de teste e compara o Windows com o `lerreg`.

As chaves de origem são só lidas. A cópia vai para HKCU\\Software\\BasculanteTeste, apagada no fim.
"""
import pathlib, subprocess, sys, tempfile
import registro
from reg_windows import K, LER

CHAVES = sys.argv[1:] or [r"HKEY_CURRENT_USER\Control Panel", r"HKEY_LOCAL_MACHINE\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Fonts",
    r"HKEY_LOCAL_MACHINE\SYSTEM\CurrentControlSet\Control\Nls", r"HKEY_LOCAL_MACHINE\SYSTEM\CurrentControlSet\Services\Tcpip",
    r"HKEY_LOCAL_MACHINE\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall", r"HKEY_LOCAL_MACHINE\SOFTWARE\Microsoft\Windows\CurrentVersion\Policies"]
ruim = 0
with tempfile.TemporaryDirectory() as d:
    a = pathlib.Path(d) / "e.reg"
    try:
        for k in CHAVES:
            if subprocess.run(["reg", "export", k, str(a), "/y"], capture_output=True).returncode:
                print("sem acesso:", k); continue
            a.write_bytes(a.read_bytes().decode("utf-16").replace("\r\n[" + k, "\r\n[" + K).encode("utf-16"))
            subprocess.run(["reg", "delete", K, "/f"], capture_output=True)
            subprocess.run(["reg", "import", str(a)], capture_output=True)
            real = set(registro.linhas(K))
            nosso = {l for l in subprocess.run([LER, str(a)], capture_output=True).stdout.decode().split("\n") if l.startswith(registro.esc(K))}
            ruim += len(real ^ nosso)
            print(f"{len(real)} itens, {len(real ^ nosso)} divergentes: {k}")
    finally:
        subprocess.run(["reg", "delete", K, "/f"], capture_output=True)
sys.exit(ruim != 0)
