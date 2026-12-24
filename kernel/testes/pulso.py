"""Mede no Windows, só com funções públicas, o que um programa ganha ao pedir um pulso mais curto (K01).

Uso: python testes/pulso.py
"""

import ctypes
import subprocess
import sys
import time

mm, k = ctypes.WinDLL("winmm"), ctypes.WinDLL("kernel32")
# Acima dos outros programas do computador, para eles não entrarem na conta.
k.GetCurrentProcess.restype = k.GetCurrentThread.restype = ctypes.c_void_p
k.SetPriorityClass(ctypes.c_void_p(k.GetCurrentProcess()), 0x80)
k.SetThreadPriority(ctypes.c_void_p(k.GetCurrentThread()), 15)


def esperas(ms, vezes=24):
    """Menor, mediana e maior duração de `Sleep(ms)`, em milissegundos."""
    v = []
    for i in range(vezes):
        # Começa em pontos diferentes do pulso.
        ate = time.perf_counter() + (i * 7 % 16) / 1000
        while time.perf_counter() < ate:
            pass
        a = time.perf_counter()
        k.Sleep(ms)
        v.append((time.perf_counter() - a) * 1000)
    v.sort()
    return " ".join(f"{x:.2f}" for x in (v[0], v[vezes // 2], v[-1]))


def passos(funcao):
    """Passo mediano, em ms, com que um contador do Windows anda durante um quarto de segundo."""
    v, fim = [funcao()], time.perf_counter() + 0.25
    while time.perf_counter() < fim:
        if (n := funcao()) != v[-1]:
            v.append(n)
    d = sorted(b - a for a, b in zip(v, v[1:]))
    return d[len(d) // 2]


def respostas():
    """O que as funções respondem a pedidos bons, repetidos, trocados e sem par."""
    a, f = mm.timeBeginPeriod, mm.timeEndPeriod
    print("pedir 0, 1, 16, 17, 1000, 1000000, 1000001:", [a(n) for n in (0, 1, 16, 17, 1000, 1000000, 1000001)])
    print("desistir dos mesmos:", [f(n) for n in (0, 1, 16, 17, 1000, 1000000, 1000001)])
    print("desistir de 1 sem ter pedido:", f(1))
    print("pedir 5 e desistir de 6:", a(5), f(6), "e de 5:", f(5))
    print("pedir 1 duas vezes:", a(1), a(1), "espera de 1 ms depois de desistir de uma:", f(1), esperas(1), "e da outra:", f(1), esperas(1))


if __name__ == "__main__":
    if sys.argv[1:] == ["filho"]:
        print("  outro programa, que não pediu nada, Sleep(1):", esperas(1))
        sys.exit()
    sys.stdout.reconfigure(encoding="utf-8")
    respostas()
    for pedido in (None, 1, 2, 3, 5, 8, 10, 15, 16, 20):
        if pedido:
            mm.timeBeginPeriod(pedido)
        print(f"pedido {pedido}:", *(f"Sleep({ms}) {esperas(ms)};" for ms in (1, 5)), flush=True)
        if pedido in (None, 1):
            print(f"  passo de GetTickCount {passos(k.GetTickCount)} ms, de timeGetTime {passos(mm.timeGetTime)} ms")
        if pedido == 1:
            subprocess.run([sys.executable, "-X", "utf8", __file__, "filho"], check=True)
        if pedido:
            mm.timeEndPeriod(pedido)
