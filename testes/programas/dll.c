/* Fonte única das DLLs de teste; EU diz qual está sendo compilada. Sem biblioteca C. */
#include "apis.h"
API int DisableThreadLibraryCalls(void *m);
API handle LoadLibraryExW(const unsigned short *nome, handle h, u32 opcoes);
API int FreeLibrary(handle m);
API void RaiseException(u32 codigo, u32 opcoes, u32 n, void *p);
#define SAI __declspec(dllexport)
int _fltused;
unsigned _tls_index; /* o que a biblioteca C faria para as variáveis por thread */
__declspec(allocate(".tls")) char _tls_start = 0;
#pragma section(".tls$ZZZ", read, write)
__declspec(allocate(".tls$ZZZ")) char _tls_end = 0;
#pragma section(".CRT$XLA", read)
#pragma section(".CRT$XLB", read)
#pragma section(".CRT$XLZ", read)
typedef void (*aviso)(void *, u32, void *);
__declspec(allocate(".CRT$XLA")) aviso _tls_a = 0;
__declspec(allocate(".CRT$XLZ")) aviso _tls_z = 0;
static void contar(const char *que, u32 motivo, void *reservado) {
    char b[80]; int n = 0; const char *p[] = {"    <", EU, que, motivo == 1 ? "entra" : motivo == 0 ? "sai" : motivo == 2 ? "thread entra" : "thread sai", reservado ? " fixo>\n" : ">\n"};
    for (int i = 0; i < 5; i++) for (const char *q = p[i]; *q; q++) b[n++] = *q;
    b[n] = 0; escrever(b);
}
#ifdef COM_TLS
static void no_tls(void *m, u32 motivo, void *r) { contar(" tls ", motivo, r); }
__declspec(allocate(".CRT$XLB")) aviso _tls_b = no_tls;
const struct { unsigned long long a, b; void *c, *d; u32 e, f; } _tls_used = {(unsigned long long)&_tls_start + 0, (unsigned long long)&_tls_end, &_tls_index, &_tls_a + 1, 0, 0};
__declspec(thread) int por_thread = 40;
SAI int *variavel(void) { return &por_thread; }
#endif
#ifdef COM_DOIS
__declspec(dllimport) int dobro(int);
#endif
#ifdef COM_QUATRO
__declspec(dllimport) int quatro(void);
#endif
#ifdef DOIS
SAI int dobro(int a) { return a * 2; }
SAI int quinto(void) { return 5; }
#endif
#ifdef UM
SAI int valor = 77;
SAI int *aponta = &valor; /* precisa de relocação */
SAI int soma(int a, int b) { return dobro(a) / 2 + b + valor - 77; }
SAI int sete(void) { return 7; }
SAI void estourar(u32 codigo) { RaiseException(codigo, 0, 0, 0); }
SAI int chamar(int (*f)(int), int v) { int volatile r = f(v); return r + 1; }
#endif
#ifdef TRES
SAI int tres(void) { return dobro(1) + quatro() - 3; }
#endif
#ifdef QUATRO
SAI int quatro(void) { return 4; }
#endif
#ifdef CICLO
__declspec(dllimport) int OUTRO(void);
SAI int ESTE(void) { return 1; }
SAI int pelos_dois(void) { return ESTE() * 10 + OUTRO(); }
#endif
#ifdef SEM_CASA
__declspec(dllimport) int ninguem(void);
SAI int tentar(void) { return ninguem(); }
#endif
int __stdcall inicio(void *m, u32 motivo, void *reservado) {
    contar(" ", motivo, reservado);
#ifdef CALADA
    if (motivo == 1 && !DisableThreadLibraryCalls(m)) escrever("    nao calou\n");
#endif
#ifdef RECUSA
    if (motivo == 1) return 0;
#endif
#ifdef EXPLODE
    if (motivo == 1) RaiseException(0xe0000001, 0, 0, 0);
#endif
#ifdef DENTRO
    static handle h; if (motivo == 1) { h = LoadLibraryExW(L"quatro.dll", 0, 0); numero("    dentro", h != 0); } else if (!motivo && !reservado) FreeLibrary(h);
#endif
    return 1;
}
