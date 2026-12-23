/* Lista de módulos do processo, dados e nomes de cada um. Só mostra os que existem nos dois sistemas. */
#include "memoria.h"
#include <stdio.h>
#include <string.h>
typedef unsigned short W; typedef __INT64_TYPE__ i64;
#define API __declspec(dllimport)
struct dados_modulo { u8 *base; u32 tamanho; u8 *entrada; };
API int K32EnumProcessModules(void *, void **, u32, u32 *); API int K32EnumProcessModulesEx(void *, void **, u32, u32 *, u32); API int K32GetModuleInformation(void *, void *, struct dados_modulo *, u32);
API u32 K32GetModuleBaseNameW(void *, void *, W *, u32); API u32 K32GetModuleBaseNameA(void *, void *, char *, u32); API u32 K32GetModuleFileNameExW(void *, void *, W *, u32); API u32 K32GetModuleFileNameExA(void *, void *, char *, u32);
API void *GetModuleHandleW(const W *); API void *LoadLibraryExW(const W *, void *, u32); API int FreeLibrary(void *); API u32 GetModuleFileNameW(void *, W *, u32); API u32 GetModuleFileNameA(void *, char *, u32); API void *OpenProcess(u32, int, u32); API u32 GetCurrentProcessId(void); API void *CreateEventW(void *, int, int, const W *); API int CloseHandle(void *);
#define L(x) ((const W *)L##x)
#define P ((void *)-1)
static u8 *eu, *k, *um, *dois;
static const char *quem(void *p) { return !p ? "0" : p == eu ? "EU" : p == k ? "K32" : p == um ? "UM" : p == dois ? "DOIS" : "?"; }
static void letras(const void *t, int largo, int n) { printf("\""); for (int i = 0; i < n; i++) { u32 c = largo ? ((const W *)t)[i] : ((const u8 *)t)[i]; if (!c) { printf("|"); } else printf("%c", c < 127 ? (char)c : '?'); } printf("\""); }
static void fim(u32 e) { if (e != 0xabcd) printf(" e%u", e); printf("\n"); }
#define V(x) do { SetLastError(0xabcd); i64 r_ = (i64)(x); u32 e_ = GetLastError(); printf("%s = %lld", #x, (long long)r_); fim(e_); } while (0)
#define VN(x, t, largo, n) do { memset(t, '#', sizeof t); if (largo) for (int i_ = 0; i_ < (int)(sizeof t / 2); i_++) ((W *)t)[i_] = '#'; SetLastError(0xabcd); u32 r_ = x; u32 e_ = GetLastError(); printf("%s = %d ", #x, (int)r_); letras(t, largo, n); fim(e_); } while (0)
int main(void) {
    static char fora[1 << 16]; setvbuf(stdout, fora, _IOFBF, sizeof fora); void *m[400]; W w[600]; char a[600]; u32 n, id = GetCurrentProcessId(); struct dados_modulo d;
    eu = GetModuleHandleW(0); k = GetModuleHandleW(L("kernel32.dll")); um = LoadLibraryExW(L("um.dll"), 0, 0); dois = GetModuleHandleW(L("dois.dll"));
    void *hs[] = {P, 0, (void *)0x1234, OpenProcess(0x1000, 0, id), OpenProcess(0x410, 0, id), OpenProcess(0x400, 0, id), OpenProcess(0x10, 0, id), OpenProcess(0x1010, 0, id), OpenProcess(0x1f0000, 0, id), CreateEventW(0, 0, 0, 0)};
    for (int h = 0; h < 10; h++) { printf("processo %d\n", h); n = 77; m[0] = 0; V(K32EnumProcessModules(hs[h], m, sizeof m, &n)); printf("  %s %d\n", quem(m[0]), n > 8 && n != 77); memset(&d, 0, sizeof d); V(K32GetModuleInformation(hs[h], um, &d, sizeof d)); printf("  %s %x\n", quem(d.base), d.tamanho); VN(K32GetModuleBaseNameW(hs[h], um, w, 300), w, 1, 8); VN(K32GetModuleBaseNameA(hs[h], um, a, 0), a, 0, 8); w[0] = 0; SetLastError(0xabcd); printf(" caminho %d", K32GetModuleFileNameExW(hs[h], um, w, 300) != 0); fim(GetLastError()); }
    for (u32 c = 0; c <= 24; c++) { memset(m, 0x55, sizeof m); n = 77; SetLastError(0xabcd); int r = K32EnumProcessModules(P, m, c, &n); printf("cabe %u: %d %s %s falta %d", c, r, quem(m[0]), (u64)m[1] == 0x5555555555555555 ? "intacto" : "escrito", n > 24); fim(GetLastError()); }
    V(K32EnumProcessModules(P, 0, 0, &n)); V(K32EnumProcessModules(P, m, sizeof m, 0)); V(K32EnumProcessModules(P, 0, 8, &n)); V(n % 8);
    for (u32 f = 0; f < 10; f++) { n = 77; memset(m, 0, sizeof m); SetLastError(0xabcd); int r = K32EnumProcessModulesEx(P, m, sizeof m, &n, f); printf("filtro %u: %d %s", f, r, n == 77 ? "igual" : n == 0 ? "zero" : "tem"); fim(GetLastError()); }
    K32EnumProcessModules(P, m, sizeof m, &n); printf("ordem:"); for (u32 i = 0; i < n / 8; i++) if (*quem(m[i]) != '?') printf(" %s", quem(m[i])); puts("");
    void *q[] = {0, eu, um, um + 1, um + 0x1000, (void *)0x1234, (void *)-1, k};
    for (int j = 0; j < 8; j++) { printf("módulo %d\n", j); memset(&d, 0x55, sizeof d); V(K32GetModuleInformation(P, q[j], &d, sizeof d)); if (j > 2 && j < 7) printf("  %s %x %d\n", quem(d.base), d.tamanho, (u64)d.entrada == 0x5555555555555555); else if (q[j] != k) printf("  %s tamanho %x entrada %llx\n", quem(d.base), d.tamanho, (unsigned long long)(d.entrada - (q[j] ? (u8 *)q[j] : eu))); else printf("  %s %d\n", quem(d.base), d.tamanho > 0);
        VN(K32GetModuleBaseNameW(P, q[j], w, 300), w, 1, 16); VN(K32GetModuleBaseNameA(P, q[j], a, 300), a, 0, j > 2 && j < 7 ? 0 : 16); if (j < 3) { W c[600]; char ca[600]; int t = GetModuleFileNameW(q[j], c, 300), r = K32GetModuleFileNameExW(P, q[j], w, 300); GetModuleFileNameA(q[j], ca, 300); printf("  mesmo %d %d", r == t, !memcmp(c, w, 2 * t + 2)); r = K32GetModuleFileNameExA(P, q[j], a, 300); printf(" %d %d\n", r == t, !memcmp(ca, a, t + 1)); } else { SetLastError(0xabcd); printf("  %d", K32GetModuleFileNameExW(P, q[j], w, 300) != 0); fim(GetLastError()); } }
    for (u32 s = 0; s <= 25; s++) { memset(&d, 0x55, sizeof d); SetLastError(0xabcd); int r = K32GetModuleInformation(P, um, &d, s); printf("tamanho %u: %d %s", s, r, quem(d.base)); fim(GetLastError()); }
    for (u32 c = 0; c <= 9; c++) { VN(K32GetModuleBaseNameW(P, um, w, c), w, 1, 9); VN(K32GetModuleBaseNameA(P, um, a, c), a, 0, 9); VN(K32GetModuleBaseNameW(P, 0, w, c), w, 1, 9); }
    for (int j = 0; j < 3; j++) { int t = GetModuleFileNameW(q[j], w, 300); static const int D[] = {-1000, -999, -998, -997, -2, -1, 0, 1, 2, 3}; for (int i = 0; i < 10; i++) { int c = D[i] < -900 ? D[i] + 1000 : t + D[i];
        memset(w, '#', sizeof w); SetLastError(0xabcd); int r = K32GetModuleFileNameExW(P, q[j], w, c); u32 e = GetLastError(); printf("caminho %d %d: %d zero %d", j, D[i], r - c, c ? w[c - 1] == 0 : -1); fim(e); memset(a, '#', sizeof a); SetLastError(0xabcd); r = K32GetModuleFileNameExA(P, q[j], a, c); e = GetLastError(); printf(" curto: %d zero %d", r - c, c ? a[c - 1] == 0 : -1); fim(e); } }
    W c[600]; GetModuleFileNameW(um, c, 300); static const u32 O[] = {2, 0x20, 0x40, 0x22}; for (int i = 0; i < 4; i++) { u8 *x = LoadLibraryExW(c, 0, O[i]), *y = LoadLibraryExW(L("um.dll"), 0, O[i]), *z = LoadLibraryExW(L("tres.dll"), 0, O[i]); printf("dados %x: %s %s %d", O[i], quem(x), quem(y), (int)((u64)z & 3)); printf(" %d", K32GetModuleInformation(P, z, &d, sizeof d)); FreeLibrary(x); FreeLibrary(y); printf(" %d\n", FreeLibrary(z)); }
    LoadLibraryExW(c, 0, 2); V(FreeLibrary(um)); V(GetModuleHandleW(L("um.dll")) == um); V(FreeLibrary(um)); V(GetModuleHandleW(L("um.dll"))); V(K32GetModuleInformation(P, um, &d, sizeof d)); fflush(stdout); return 0;
}
