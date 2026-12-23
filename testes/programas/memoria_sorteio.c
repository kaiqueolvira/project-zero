/* Sorteia VirtualAlloc, VirtualFree, VirtualProtect, acessos e consultas em uma faixa de endereços livre nos dois
   sistemas, e mostra o mapa inteiro de tempos em tempos. Uso: memoria_sorteio semente */
#include "memoria.h"
#include <excpt.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#define FAIXA ((u8 *)0x300000000ull)
#define TAMANHO 0x180000ull
static u64 s; static u32 sorte(u32 n) { s = s * 6364136223846793005ull + 1; return (u32)(s >> 33) % n; }
static u32 cod; static u64 inf[2];
static int filtro(struct ponteiros *p) { cod = p->r->codigo; inf[0] = p->r->info[0]; inf[1] = p->r->info[1]; return 1; }
static LONGE u64 ler(u8 *p) { return *(volatile u64 *)p; }
static LONGE u64 gravar(u8 *p, u64 x) { *(volatile u64 *)p = x; return x; }
static u64 rel(const void *p) { return p ? (u64)((const u8 *)p - FAIXA) : 0xffffffff; }
static void mapa(void) {
    struct regiao r; for (u8 *p = FAIXA; p < FAIXA + TAMANHO; p = r.inicio + r.n) { if (!VirtualQuery(p, &r, sizeof r)) { puts("consulta falhou"); break; }
        u64 fim = rel(r.inicio) + r.n; if (fim > TAMANHO) fim = TAMANHO; printf(" %llx-%llx %llx %x %x %x %x\n", (unsigned long long)rel(r.inicio), (unsigned long long)fim, (unsigned long long)rel(r.dono), r.original, r.estado, r.protecao, r.tipo); }
}
int main(int c, char **a) {
    static char fora[1 << 16]; setvbuf(stdout, fora, c > 2 ? _IONBF : _IOFBF, sizeof fora); s = (c > 1 ? strtoull(a[1], 0, 10) : 1) * 7919 + 3;
    static const u32 P[] = {4, 4, 4, 2, 0x40, 0x20, 0x10, 1, 0x104, 0x102, 0x140, 0x120, 0x110, 0x204, 0x404, 8, 0x80, 0, 3, 0x101, 0x40000040, 0x40000020, 0x202, 0x402, 0x440, 0x240};
    static const u32 T[] = {0x2000, 0x3000, 0x1000, 0x1000, 0x1000, 0x3000, 0x80000, 0x2000, 0x3000, 0x103000, 0x202000, 0x4000, 0x203000, 0x1000000, 0x81000};
    for (int k = 0; k < 4000; k++) {
        /* começos perto do começo de um bloco de 64 KB, para acertar mais */
        u8 *p = FAIXA + sorte(TAMANHO >> 16) * 0x10000; if (sorte(3)) p += sorte(16) * 0x1000; if (sorte(8) == 0) p += sorte(0x1000);
        u64 n = sorte(4) ? sorte(12) * 0x1000 : sorte(3) ? sorte(0x30000) : sorte(40) * 0x4000; u32 e; if (p + n > FAIXA + TAMANHO) n = FAIXA + TAMANHO - p;
        u32 op = sorte(16), prot = P[sorte(4) ? sorte(13) : sorte(26)]; cod = 0; SetLastError(0xabcd);
#define FIM_(...) do { e = GetLastError(); printf("%d ", k); printf(__VA_ARGS__); if (e != 0xabcd) printf(" e%u", e); if (cod) printf(" x%x %llx %llx", cod, (unsigned long long)inf[0], (unsigned long long)rel((void *)inf[1])); putchar('\n'); } while (0)
        if (op < 6) { u32 t = T[sorte(3) ? sorte(6) : sorte(15)]; if (t == 0x1000 && op < 4) { struct regiao r; if (VirtualQuery(p, &r, sizeof r) && r.estado == 0x2000 && rel(p) + n > rel(r.inicio) + r.n) n = r.inicio + r.n - p; SetLastError(0xabcd); }
            void *r = VirtualAlloc(p, n, t, prot); FIM_("aloca %llx %llx %x %x: %llx", (unsigned long long)rel(p), (unsigned long long)n, t, prot, (unsigned long long)rel(r)); }
        else if (op < 9) { u32 t = sorte(3) ? 0x4000 : 0x8000; if (t == 0x8000 && sorte(5)) n = 0; if (t == 0x8000 && sorte(6)) p = (u8 *)((u64)p & ~0xffffull); int r = VirtualFree(p, n, t); FIM_("solta %llx %llx %x: %d", (unsigned long long)rel(p), (unsigned long long)n, t, r); }
        else if (op < 12) { u32 v = 0x77; if (sorte(3)) { struct regiao r; if (VirtualQuery(p, &r, sizeof r) && rel(p) + n > rel(r.inicio) + r.n) n = r.inicio + r.n - p; SetLastError(0xabcd); } int r = VirtualProtect(p, n, prot, &v); FIM_("protege %llx %llx %x: %d %x", (unsigned long long)rel(p), (unsigned long long)n, prot, r, v); }
        else if (op < 14) { u64 x = 0; if (sorte(2)) p = (u8 *)((u64)p & ~0xfffull); __try { x = ler(p); } __except (filtro((struct ponteiros *)GetExceptionInformation())) { } FIM_("lê %llx: %llx", (unsigned long long)rel(p), (unsigned long long)x); }
        else if (op == 14) { u64 x = 0; p = (u8 *)((u64)p & ~0xfffull); __try { x = gravar(p, 0xc3c0c74800000000ull + k); } __except (filtro((struct ponteiros *)GetExceptionInformation())) { } FIM_("grava %llx: %llx", (unsigned long long)rel(p), (unsigned long long)x); }
        else { struct regiao r; memset(&r, 0, sizeof r); u64 q = VirtualQuery(p, &r, sizeof r); u64 fim = rel(r.inicio) + r.n; FIM_("consulta %llx: %d %llx-%llx %llx %x %x %x %x", (unsigned long long)rel(p), (int)q, (unsigned long long)rel(r.inicio), (unsigned long long)(fim > TAMANHO ? TAMANHO : fim), (unsigned long long)rel(r.dono), r.original, r.estado, r.protecao, r.tipo); }
        if (k % 100 == 99) mapa();
    }
    fflush(stdout); return 0;
}
