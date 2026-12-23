/* Heap: criação, blocos, erros, percurso, Global e Local. Os modos que corrompem derrubam o processo. */
#include "heap.h"
#include <excpt.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#define ERRO_LIMPO 0xabcd
/* Mostra o valor, o erro anotado (- se não mexeu) e a exceção que saiu. */
static u32 cod;
static void mostra(const char *t, u64 v) { u32 e = GetLastError(); printf("%s = %llx", t, (unsigned long long)v); if (e != ERRO_LIMPO) printf(" erro %u", e); if (cod) printf(" exceção %x", cod); puts(""); fflush(stdout); }
#define V(e) do { u64 v_ = 0; cod = 0; SetLastError(ERRO_LIMPO); __try { v_ = (u64)(e); } __except (cod = GetExceptionCode(), 1) { } mostra(#e, v_); } while (0)
#define B(e) V((e) != 0)
#define TETO 0x7ffffffffffffff0ull
static handle ph;
static int zerado(const u8 *p, u64 n) { while (n--) if (*p++) return 0; return 1; }
static u32 WINAPI prende(void *h) { HeapLock(h); Sleep(150); HeapUnlock(h); return 0; }

static void criar(void) {
    handle h = 0; void *p = 0;
    B(h = HeapCreate(0, 0, 0)); V(((u64)h & 0xffff)); V(HeapDestroy(h));
    B(h = HeapCreate(1, 0, 0)); B(p = HeapAlloc(h, 0, 10)); V(HeapFree(h, 0, p)); V(HeapDestroy(h));
    B(h = HeapCreate(4, 0, 0)); V(HeapAlloc(h, 0, TETO)); V(HeapAlloc(h, 0, 1ull << 46)); V(HeapDestroy(h));
    B(h = HeapCreate(0x40000, 0, 0)); B(HeapDestroy(h));
    B(h = HeapCreate(0xfff00000, 0, 0)); if (h) V(HeapDestroy(h));
    B(h = HeapCreate(0, 0x10000, 0x1000)); if (h) V(HeapDestroy(h));
    B(h = HeapCreate(0, TETO, 0)); B(h = HeapCreate(0, 0, TETO));
    B(h = HeapCreate(0, 0x1000, 0x100000));
    B(p = HeapAlloc(h, 0, 0x1000)); B(p = HeapAlloc(h, 0, 0x7f000)); V(HeapAlloc(h, 0, 0x7fff8)); V(HeapAlloc(h, 0, 0x80000)); V(HeapAlloc(h, 0, 0x200000));
    { int n = 0; while (HeapAlloc(h, 0, 1000)) n++; printf("cabem de 1000: %d\n", n / 100); V(GetLastError()); }
    V(HeapReAlloc(h, 0, p, 0x7ff00)); V(HeapDestroy(h));
    { handle v[64]; u32 n = GetProcessHeaps(64, v), i, achou = 0; for (i = 0; i < n; i++) achou += v[i] == GetProcessHeap(); V(achou); V(v[0] == GetProcessHeap());
      B(h = HeapCreate(0, 0, 0)); V(GetProcessHeaps(64, v) - n); V(v[n] == h); V(GetProcessHeaps(0, 0) - n); v[0] = 0; V(GetProcessHeaps(1, v) - n); V(v[0] == GetProcessHeap()); V(HeapDestroy(h)); V(GetProcessHeaps(64, v) - n); }
}
static void blocos(void) {
    handle h = HeapCreate(0, 0, 0); u8 *p = 0, *q = 0; u64 n;
    static const u64 T[] = {0, 1, 8, 15, 16, 17, 24, 100, 1000, 4096, 16376, 16384, 65536, 0x7f000, 0x80000, 0x100000, 5000000};
    for (int i = 0; i < 17; i++) { n = T[i]; p = HeapAlloc(h, 8, n); printf("%llu: alinhado %d zerado %d tamanho %llu valida %d", (unsigned long long)n, !((u64)p & 15), zerado(p, n), (unsigned long long)HeapSize(h, 0, p), HeapValidate(h, 0, p)); memset(p, 1, n); q = HeapReAlloc(h, 8, p, n + 100); fflush(stdout); printf(" cresce %d %d %llu", !q ? -1 : q[n] == 0 && zerado(q + n, 100), n ? q[n - 1] : 1, (unsigned long long)HeapSize(h, 0, q)); q = HeapReAlloc(h, 0, q, n / 2); printf(" encolhe %llu ", (unsigned long long)HeapSize(h, 0, q)); fflush(stdout); printf("solta %d\n", HeapFree(h, 0, q)); fflush(stdout); }
    p = HeapAlloc(h, 0, 100); HeapAlloc(h, 0, 100); /* o vizinho não deixa crescer no lugar */
    V(HeapReAlloc(h, 16, p, 50) == p); V(HeapSize(h, 0, p)); V(HeapReAlloc(h, 16, p, 100000)); V(HeapSize(h, 0, p)); V(HeapReAlloc(h, 0, p, TETO)); V(HeapReAlloc(h, 4, p, TETO)); V(HeapSize(h, 0, p));
    B(p = HeapReAlloc(h, 0, p, 0)); V(HeapSize(h, 0, p)); V(HeapFree(h, 0, p));
    V(HeapReAlloc(h, 0, 0, 10)); V(HeapReAlloc(h, 4, 0, 10)); V(HeapFree(h, 0, 0)); V(HeapValidate(h, 0, 0)); 
    V(HeapAlloc(h, 0, TETO)); V(HeapAlloc(h, 4, TETO)); V(HeapAlloc(h, 0, ~0ull)); V(HeapAlloc(h, 0, ~0ull - 15)); V(HeapAlloc(h, 0, 1ull << 47)); V(HeapAlloc(h, 0, 1ull << 46));
    B(p = HeapAlloc(h, 0xffff0000, 10)); V(HeapAlloc(h, 1, 10) != 0); V(HeapAlloc(h, 0x10, 10) != 0); V(HeapAlloc(h, 0xff0, 10) != 0);
    V(HeapCompact(h, 0) > 1000); V(HeapLock(h)); V(HeapLock(h)); V(HeapUnlock(h)); V(HeapUnlock(h)); V(HeapValidate(h, 0, 0));
    { u64 t; handle a = CreateThread(0, 0, prende, h, 0, 0); Sleep(40); t = GetTickCount64(); p = HeapAlloc(h, 0, 5); t = GetTickCount64() - t; printf("esperou a trava: %d\n", t > 60); WaitForSingleObject(a, INFINITO); a = CreateThread(0, 0, prende, h, 0, 0); Sleep(40); t = GetTickCount64(); p = HeapAlloc(h, 1, 5); t = GetTickCount64() - t; printf("sem trava: %d\n", t > 60); WaitForSingleObject(a, INFINITO); }
    { handle s = HeapCreate(1, 0, 0); V(HeapLock(s)); V(HeapUnlock(s)); V(HeapDestroy(s)); }
    { u32 c = 99; u64 u = 99; HeapDestroy(h); h = HeapCreate(0, 0, 0); V(HeapQueryInformation(ph, 0, &c, 4, &u)); printf("%u\n", c); V(HeapQueryInformation(h, 0, &c, 4, &u)); printf("%u %llu\n", c, (unsigned long long)u); V(HeapQueryInformation(h, 0, &c, 3, &u)); V(u); V(HeapQueryInformation(h, 0, 0, 0, &u)); V(HeapQueryInformation(h, 7, &c, 4, &u)); V(HeapQueryInformation(h, 1, &c, 4, &u)); V(HeapQueryInformation(h, 0, &c, 4, 0));
      c = 2; V(HeapSetInformation(h, 0, &c, 4)); c = 0; V(HeapSetInformation(h, 0, &c, 4)); c = 1; V(HeapSetInformation(h, 0, &c, 4)); c = 3; V(HeapSetInformation(h, 0, &c, 4)); V(HeapSetInformation(h, 0, &c, 2)); V(HeapSetInformation(h, 0, 0, 4)); V(HeapSetInformation(0, 1, 0, 0)); V(HeapSetInformation(h, 1, 0, 0)); V(HeapSetInformation(h, 1, &c, 4)); V(HeapSetInformation(h, 9, &c, 4)); c = 77; HeapQueryInformation(h, 0, &c, 4, 0); V(c);
      { struct { u32 v, r; } o = {1, 0}; V(HeapSetInformation(h, 3, &o, 8)); V(HeapSetInformation(0, 3, &o, 8)); o.v = 2; V(HeapSetInformation(h, 3, &o, 8)); V(HeapSetInformation(h, 3, &o, 4)); }
      { handle s = HeapCreate(1, 0, 0); c = 2; V(HeapSetInformation(s, 0, &c, 4)); c = 77; HeapQueryInformation(s, 0, &c, 4, 0); V(c); HeapDestroy(s); s = HeapCreate(0, 0, 0x100000); c = 2; V(HeapSetInformation(s, 0, &c, 4)); c = 77; HeapQueryInformation(s, 0, &c, 4, 0); V(c); HeapDestroy(s); } }
    V(HeapDestroy(h));
}
static void andar(void) {
    handle h = HeapCreate(0, 0, 0); void *p[5]; struct item i; int n = 0, meus = 0, regioes = 0, marcas = 0; u64 soma = 0;
    for (int k = 0; k < 5; k++) p[k] = HeapAlloc(h, 0, 100 + k); HeapFree(h, 0, p[2]);
    memset(&i, 0, sizeof i); V(HeapLock(h));
    for (;;) { SetLastError(ERRO_LIMPO); if (!HeapWalk(h, &i)) break; n++; if (i.marcas & 1) regioes++; if (i.marcas & 4) { marcas |= i.marcas; for (int k = 0; k < 5; k++) if (i.dado == p[k]) { meus++; soma += i.tamanho; } } }
    V(GetLastError()); V(n > 5); V(meus); V(soma); V(regioes); V(marcas); V(HeapUnlock(h));
    i.dado = 0; i.marcas = 0; V(HeapWalk(h, &i)); V(i.marcas); V(i.regiao); V(i.trecho.usado > 0); V(i.trecho.primeiro > (void *)i.dado); V(i.dado == (u8 *)h); V(HeapWalk(h, 0));
    V(HeapDestroy(h));
}
#define FAMILIA(N, letra) static void N##s(void) { \
    void *g = 0, *q = 0; u8 *p = 0; \
    B(g = N##Alloc(0, 100)); N##Alloc(0, 100); V((u64)g & 15); V(N##Size(g)); V(N##Flags(g)); V(N##Lock(g) == g); V(N##Unlock(g)); V(N##Handle(g) == g); V(HeapSize(ph, 0, g)); V(HeapValidate(ph, 0, g)); \
    V(N##ReAlloc(g, 200000, 0)); B(q = N##ReAlloc(g, 200000, 2)); if (q) g = q; V(N##Size(g)); V(N##Free(g)); \
    B(g = N##Alloc(0x40, 0)); V(N##Size(g)); V(N##Free(g)); V(N##Free(0)); \
    B(g = N##Alloc(0x42, 100)); V((u64)g & 15); V(N##Size(g)); V(N##Flags(g)); B(p = N##Lock(g)); V(p != g); V((u64)p & 15); V(zerado(p, 100)); V(N##Flags(g)); V(N##Lock(g) == p); V(N##Flags(g)); V(N##Handle(p) == g); V(*(void **)g == p); \
    V(N##Unlock(g)); V(N##Unlock(g)); V(N##Unlock(g)); V(N##Flags(g)); V(HeapSize(ph, 0, p)); \
    V(N##ReAlloc(g, 5000, 0x40) == g); V(N##Size(g)); p = N##Lock(g); V(zerado(p, 5000)); V(N##ReAlloc(g, 90000, 2) == g); V(N##Size(g)); V(N##Unlock(g)); p = N##Lock(g); V(N##Size(p)); V(N##Flags(p)); V(N##Unlock(p)); V(N##Free(g)); \
    B(g = N##Alloc(2, 0)); V(N##Size(g)); V(N##Flags(g)); V(N##Lock(g)); V(N##Unlock(g)); V(N##ReAlloc(g, 30, 2) == g); V(N##Size(g)); V(N##Flags(g)); V(N##ReAlloc(g, 0, 2) == g); V(N##Size(g)); V(N##Flags(g)); V(N##Free(g)); \
    B(g = N##Alloc(0x102, 64)); V(N##Flags(g)); V(N##ReAlloc(g, 0, 0x82) == g); V(N##Flags(g)); V(N##Free(g)); \
    B(g = N##Alloc(0xf02, 64)); if (g) { V(N##Flags(g)); V(N##ReAlloc(g, 0, 0x180) == g); V(N##Flags(g)); V(N##Free(g)); } \
    B(g = N##Alloc(0, 64)); B(q = N##ReAlloc(g, 0, 0x82)); V(q != g); V(N##Flags(q) & 0xdfff); V(N##Size(q)); V(N##Free(q)); \
    V(N##Alloc(0, TETO)); V(N##Alloc(2, TETO)); V(N##Alloc(2, 1ull << 46)); B(g = N##Alloc(0x7ffd, 10)); if (g) V(N##Free(g)); B(g = N##Alloc(0x8000, 10)); B(g = N##Alloc(0x10000, 10)); \
    V(N##Size(0)); V(N##Flags(0)); V(N##Lock(0)); V(N##Unlock(0)); V(N##Handle(0)); V(N##ReAlloc(0, 10, 0)); V(N##ReAlloc(0, 10, 2)); \
    g = N##Alloc(2, 10); N##Free(g); V(N##Size(g)); V(N##Flags(g)); V(N##Lock(g)); V(N##Unlock(g)); V(N##ReAlloc(g, 5, 2)); V(N##Free(g) == g); \
    g = N##Alloc(2, 10); N##Lock(g); V(N##Free(g)); g = N##Alloc(2, 10); for (int i = 0; i < 300; i++) p = N##Lock(g); V(N##Flags(g)); V(p != 0); for (int i = 0; i < 254; i++) N##Unlock(g); V(N##Unlock(g)); V(N##Unlock(g)); V(N##Unlock(g)); V(N##Free(g)); }
FAMILIA(Global, G)
FAMILIA(Local, L)

static long final(struct ponteiros *p) { printf("filtro final %x %d\n", p->r->codigo, p->r->opcoes); fflush(stdout); return 1; }
static long vigia(struct ponteiros *p) { printf("vigia %x\n", p->r->codigo); fflush(stdout); return 0; }
static long seguir(struct ponteiros *p) { printf("vigia %x opções %x\n", p->r->codigo, p->r->opcoes); fflush(stdout); return -1; }
static void estragar(const char *m) {
    handle h = HeapCreate(0, 0, 0); u8 *p = 0, *q = 0; void *v[40]; u64 z[8] = {0};
    if (strstr(m, "_nao")) V(HeapSetInformation(0, 1, 0, 0));
    if (strstr(m, "_filtro")) { SetUnhandledExceptionFilter(final); AddVectoredExceptionHandler(1, vigia); }
    for (int i = 0; i < 4; i++) v[i] = HeapAlloc(h, 0, 100); p = v[1];
#define E(nome) if (!strncmp(m, nome, strlen(nome)))
    E("dobro") { V(HeapFree(h, 0, p)); V(HeapFree(h, 0, p)); }
    E("meio") { V(HeapValidate(h, 0, p + 16)); V(HeapFree(h, 0, p + 16)); }
    E("torto") V(HeapFree(h, 0, p + 1));
    E("de_fora") { V(HeapValidate(h, 0, z + 4)); V(HeapFree(h, 0, (void *)((u64)(z + 4) & ~15ull))); }
    E("de_outro") { q = HeapAlloc(ph, 0, 100); V(HeapValidate(h, 0, q)); } /* liberar derruba, mas o código varia no Windows */
    /* O próximo bloco começa a uma distância que muda de um sistema para outro: estraga até o começo dele. */
    E("vizinho") { q = v[2]; memset(p, 0x41, (u64)(q - p)); V(HeapFree(h, 0, q)); }
    E("passou") { q = v[2]; memset(p, 0x41, (u64)(q - p)); V(HeapFree(h, 0, p)); }
    E("valida") { q = v[2]; memset(p, 0x41, (u64)(q - p)); V(HeapValidate(h, 0, q)); }
    E("depois") { q = HeapAlloc(h, 0, 3000); V(HeapFree(h, 0, q)); V(HeapSize(h, 0, q)); }
    E("antes") { memset(p - 16, 0x41, 16); V(HeapValidate(h, 0, p)); V(HeapFree(h, 0, p)); }
    E("raspao") { p[100] = 7; V(HeapValidate(h, 0, p)); V(HeapFree(h, 0, p)); }
    E("realoca") { V(HeapFree(h, 0, p)); V(HeapValidate(h, 0, p)); V(HeapReAlloc(h, 0, p, 300)); }
    E("segue") { AddVectoredExceptionHandler(1, seguir); V(HeapFree(h, 0, p)); V(HeapFree(h, 0, p)); }
    E("grande") { q = HeapAlloc(h, 0, 3000000); V(HeapFree(h, 0, q)); V(HeapFree(h, 0, q)); }
    E("heap_nulo") V(HeapAlloc(0, 0, 10));
    E("heap_solto") { V(HeapDestroy(h)); V(HeapAlloc(h, 0, 10)); }
    E("destroi_dobro") { V(HeapDestroy(h)); V(HeapDestroy(h)); }
    E("destroi_processo") { V(HeapDestroy(ph)); V(HeapAlloc(ph, 0, 10) != 0); }
    E("destroi_nulo") V(HeapDestroy(0));
    E("global") { q = GlobalAlloc(0, 10); V(GlobalFree(q)); V(GlobalFree(q)); }
    E("handle_meio") { handle g = GlobalAlloc(2, 100); V(GlobalHandle((u8 *)GlobalLock(g) + 8) == g); }
    E("handle_do_handle") V(GlobalHandle(GlobalAlloc(2, 100)));
    E("c_dobro") { void *(*volatile a)(size_t) = malloc; void (*volatile f)(void *) = free; q = a(50); f(q); f(q); }
    puts("fim");
}
int main(int argc, char **argv) {
    const char *m = argc > 1 ? argv[1] : ""; ph = GetProcessHeap(); setvbuf(stdout, 0, _IOFBF, 4096); puts(m); fflush(stdout);
    if (!strcmp(m, "criar")) criar(); else if (!strcmp(m, "blocos")) blocos(); else if (!strcmp(m, "andar")) andar(); else if (!strcmp(m, "global_")) Globals(); else if (!strcmp(m, "local_")) Locals(); else estragar(m);
    fflush(stdout); return 0;
}
