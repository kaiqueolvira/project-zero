"""Gera sistema/ucrtbase/src/mat_tabelas.rs: constantes da matemática, calculadas aqui com frações exatas.
Uso: python ferramentas/tabelas_mat.py
"""
import pathlib
from fractions import Fraction as F
BITS = 1600
UM = 1 << BITS
def arctan_inv(n):  # atan(1/n) em ponto fixo
    s = t = UM // n; k = 1; sinal = -1
    while t: t //= n * n; k += 2; s += sinal * (t // k); sinal = -sinal
    return s
PI = F(4 * (4 * arctan_inv(5) - arctan_inv(239)), UM)
def atanh_inv(n):
    s = t = UM // n; k = 1
    while t: t //= n * n; k += 2; s += t // k
    return s
LN2 = F(2 * atanh_inv(3), UM); LN10 = 3 * LN2 + F(2 * atanh_inv(9), UM)  # 10 = 8 * 5/4
def raiz(x): 
    import math
    return F(math.isqrt(int(x * UM * UM)), UM)
def ln(x):  # x entre 1 e 2
    z = (x - 1) / (x + 1); z = F(int(z * UM), UM); s = t = z; k = 1; q = F(int(z * z * UM), UM)
    while abs(t) > F(1, 1 << 200): t = F(int(t * q * UM), UM); k += 2; s += t / k; s = F(int(s * UM), UM)
    return 2 * s
def bernoulli(n):
    a = [0] * (n + 1)
    for m in range(n + 1):
        a[m] = F(1, m + 1)
        for j in range(m, 0, -1): a[j - 1] = j * (a[j - 1] - a[j])
    return a[0]
def zeta(s, n=60):  # Euler-Maclaurin
    r = sum(F(1, k**s) for k in range(1, n)) + F(1, (s - 1) * n**(s - 1)) + F(1, 2 * n**s); t = F(s, 1)
    for j in range(1, 14):
        r += bernoulli(2 * j) * t / _fat(2 * j) / n**(s + 2 * j - 1); t *= (s + 2 * j - 1) * (s + 2 * j)
    return r
def _fat(n):
    r = 1
    for i in range(2, n + 1): r *= i
    return r
def gama(n=40):  # constante de Euler
    r = sum(F(1, k) for k in range(1, n)) + F(1, 2 * n)
    for j in range(1, 14): r += bernoulli(2 * j) / (2 * j) / n**(2 * j)
    # subtrai ln(40) = 3 ln2 + ln 5, com ln 5 = ln 10 - ln 2
    return r - (3 * LN2 + LN10 - LN2)
def dd(x): a = float(x); b = float(x - F(a)); return f"D({a!r}, {b!r})"
def lista(nome, v): return f"pub static {nome}: [D; {len(v)}] = [\n" + "".join(f"    {dd(x)},\n" for x in v) + "];\n"
def main():
    t = "//! Constantes da matemática. Gerado por `ferramentas/tabelas_mat.py`: não editar.\n#![allow(clippy::excessive_precision, clippy::approx_constant, clippy::unreadable_literal)]\nuse super::mat::D;\n\n"
    lnpi = ln(PI / 2) + LN2
    for n, x in (("PI", PI), ("MEIO_PI", PI / 2), ("LN2", LN2), ("INV_LN2", 1 / LN2), ("INV_LN10", 1 / LN10), ("INV_RAIZ_PI", 1 / raiz(PI)), ("MEIO_LN_2PI", (LN2 + lnpi) / 2), ("LN_PI", lnpi), ("GAMA", gama())): t += f"pub const {n}: D = {dd(x)};\n"
    t += "/// `1/n!`\n" + lista("INV_FAT", [F(1, _fat(n)) for n in range(32)])
    t += "/// `1/(2n+1)`\n" + lista("INV_IMPAR", [F(1, 2 * n + 1) for n in range(24)])
    t += "/// `B(2k) / (2k (2k-1))`, da série de Stirling.\n" + lista("STIRLING", [bernoulli(2 * k) / (2 * k * (2 * k - 1)) for k in range(1, 17)])
    t += "/// `zeta(k+2) / (k+2)`\n" + lista("ZETA", [zeta(k) / k for k in range(2, 20)])
    n = 22; v = int((2 / PI) * (1 << 64 * n)); t += f"/// Os bits de `2/pi` depois da vírgula.\npub static DOIS_SOBRE_PI: [u64; {n}] = [\n" + "".join(f"    {v >> 64 * (n - 1 - i) & 2**64 - 1:#x},\n" for i in range(n)) + "];\n"
    p = pathlib.Path(__file__).resolve().parents[1] / "sistema/ucrtbase/src/mat_tabelas.rs"; p.write_text(t, encoding="utf-8", newline="\n"); print(gama().__float__(), float(zeta(2)), float(lnpi))
main()
