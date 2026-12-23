"""Gera `crates/formatos/src/maiusculas.rs`: a maiúscula de cada letra, medida no Windows pela
função pública `RtlUpcaseUnicodeChar`. Só roda no Windows. Uso: python maiusculas.py
"""
import ctypes, pathlib
f = ctypes.WinDLL("ntdll").RtlUpcaseUnicodeChar; f.argtypes = [ctypes.c_wchar]; f.restype = ctypes.c_wchar
pares = [(i, (ord(f(chr(i))) - i) & 0xFFFF) for i in range(65536) if ord(f(chr(i))) != i]
trechos = []  # começo, fim, passo e quanto somar
for i, soma in pares:
    if trechos:
        t = trechos[-1]; passo = i - t[1]
        if t[3] == soma and passo <= 2 and (t[0] == t[1] or passo == t[2]): t[1], t[2] = i, passo; continue
    trechos.append([i, i, 1, soma])
linhas = "".join(f"    (0x{a:04x}, 0x{b:04x}, {p}, 0x{s:04x}),\n" for a, b, p, s in trechos)
pathlib.Path(__file__).resolve().parents[1].joinpath("crates/formatos/src/maiusculas.rs").write_text(f'''//! Maiúsculas como o Windows as usa em nomes: uma unidade de 16 bits por vez, sem idioma.
//! Tabela gerada por `ferramentas/maiusculas.py`; não edite à mão.

/// Primeira letra, última, passo entre elas e quanto somar.
const TRECHOS: [(u16, u16, u16, u16); {len(trechos)}] = [
{linhas}];

pub fn maiuscula(letra: u16) -> u16 {{
    let i = TRECHOS.partition_point(|t| t.1 < letra);
    match TRECHOS.get(i) {{
        Some((de, _, passo, soma)) if letra >= *de && (letra - de).is_multiple_of(*passo) => {{
            letra.wrapping_add(*soma)
        }}
        _ => letra,
    }}
}}
''', encoding="utf-8", newline="\n")
print(len(pares), "letras em", len(trechos), "trechos")
