"""Gera crates/dlls/kernel32/src/fusos.rs e testes/programas/fusos.h. Só roda no Windows.
Uso: python ferramentas/fusos.py

As regras de cada fuso são medidas chamando a API pública (EnumDynamicTimeZoneInformation e
GetTimeZoneInformationForYear). A ligação entre os nomes da IANA e os do Windows vem do CLDR, pela
API pública do ICU. Os nomes por extenso, que são textos da Microsoft, não são lidos.
"""
import ctypes as c, pathlib
from ctypes import wintypes as w
RAIZ = pathlib.Path(__file__).resolve().parents[1]
class Dinamico(c.Structure):
    _fields_ = [("dif", c.c_long), ("n", c.c_wchar * 32), ("p", c.c_ushort * 8), ("dp", c.c_long), ("nv", c.c_wchar * 32), ("v", c.c_ushort * 8), ("dv", c.c_long), ("chave", c.c_wchar * 128), ("sem", c.c_ubyte)]
class Fuso(c.Structure): _fields_ = Dinamico._fields_[:7]
advapi, kernel, icu = c.WinDLL("advapi32"), c.WinDLL("kernel32"), c.CDLL("icu.dll")
icu.ucal_openTimeZones.restype = c.c_void_p
icu.uenum_unext.restype, icu.uenum_unext.argtypes = c.c_wchar_p, [c.c_void_p] * 3
icu.ucal_getTZDataVersion.restype = c.c_char_p
# Fusos que o CLDR do Windows não liga ou que mudaram depois dele, conferidos com os dados da IANA.
EXTRAS = {"America/Ciudad_Juarez": "Mountain Standard Time", "America/Chihuahua": "Central Standard Time (Mexico)", "America/Ojinaga": "Central Standard Time", "America/Scoresbysund": "Greenland Standard Time", "America/Yellowknife": "Alberta Standard Time", "Canada/Mountain": "Alberta Standard Time", "Canada/Pacific": "British Columbia Standard Time", "Canada/Central": "Manitoba Standard Time", "Antarctica/Casey": "W. Australia Standard Time", "Asia/Almaty": "West Asia Standard Time", "Asia/Qostanay": "West Asia Standard Time", "America/Coyhaique": "Magallanes Standard Time", "America/Edmonton": "Alberta Standard Time", "America/Vancouver": "British Columbia Standard Time", "America/Winnipeg": "Manitoba Standard Time", "CET": "W. Europe Standard Time", "MET": "W. Europe Standard Time", "EET": "FLE Standard Time", "WET": "GMT Standard Time"}

def regra(f): return f"r({f.dif}, {f.dp}, {f.dv}, {list(f.p)}, {list(f.v)})"
def fusos():
    i, d = 0, Dinamico()
    while advapi.EnumDynamicTimeZoneInformation(i, c.byref(d)) == 0:
        chave, anos, antes = d.chave, [], None
        # O primeiro ano vale para todos os anteriores, e o último, para os seguintes.
        for ano in range(1995, 2060):
            f = Fuso()
            assert kernel.GetTimeZoneInformationForYear(ano, c.byref(d), c.byref(f))
            if regra(f) != antes: anos.append(f"({ano if anos else 0}, {regra(f)})")
            antes = regra(f)
        d.sem = 1; f = Fuso()
        assert kernel.GetTimeZoneInformationForYear(2020, c.byref(d), c.byref(f))
        yield chave, regra(f), anos
        i, d = i + 1, Dinamico()
def nomes():
    e = c.c_int(0); lista = icu.ucal_openTimeZones(c.byref(e))
    while (n := icu.uenum_unext(lista, None, c.byref(e))) is not None:
        b = c.create_unicode_buffer(128); icu.ucal_getWindowsTimeZoneID(n, -1, b, 128, c.byref(c.c_int(0)))
        if b.value: yield n, b.value

todos = sorted(fusos(), key=lambda f: f[0].lower())
onde = {f[0]: i for i, f in enumerate(todos)}
ligados = {**dict(nomes()), **EXTRAS}
versao = icu.ucal_getTZDataVersion(c.byref(c.c_int(0))).decode()
s = f"""//! Gerado por `ferramentas/fusos.py`; não edite. Regras medidas pela API pública do Windows; ligação
//! com os nomes da IANA segundo o CLDR (dados {versao}, © Unicode, Inc., licença Unicode-3.0).

use crate::tempo::{{Fuso, Regra}};

const fn r(dif: i32, padrao: i32, verao: i32, volta: [u16; 8], entra: [u16; 8]) -> Regra {{
    Regra {{
        dif,
        padrao,
        verao,
        volta,
        entra,
    }}
}}

/// Em ordem alfabética, sem diferença entre maiúsculas e minúsculas.
#[rustfmt::skip]
pub static FUSOS: [Fuso; {len(todos)}] = [
"""
s += "".join(f'    Fuso {{ chave: "{k}", fixa: {f}, anos: &[\n' + "".join(f"        {a},\n" for a in anos) + "    ] },\n" for k, f, anos in todos)
s += f"""];

/// Nome da IANA e posição em `FUSOS`, em ordem alfabética.
#[rustfmt::skip]
pub static NOMES: [(&str, u8); {len(ligados)}] = [
"""
s += "".join(f'    ("{n}", {onde[k]}),\n' for n, k in sorted(ligados.items())) + "];\n"
(RAIZ / "crates/dlls/kernel32/src/fusos.rs").write_text(s, encoding="utf8", newline="\n")
(RAIZ / "testes/programas/fusos.h").write_text("/* Gerado por ferramentas/fusos.py: chaves dos fusos do Windows. */\n" + "".join(f'"{k}",\n' for k in onde), encoding="utf8", newline="\n")
print(len(todos), "fusos,", sum(len(f[2]) for f in todos), "regras,", len(ligados), "nomes")
