/* Sorteia operações Global, Local e Heap sobre os mesmos blocos. Crescer sem poder mudar de lugar depende
   de sorte, então não é sorteado. Uso: moveis semente. */
#include "heap.h"
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#define N 12
static struct { void *h; u8 *dado; u64 n; u8 marca; u32 ignora; } v[N];
static u64 s; static u32 sorte(u32 n) { s = s * 6364136223846793005ull + 1; return (u32)(s >> 33) % n; }
static const char *nome(const void *p) {
    static char b[24]; if (!p) return "0";
    for (int i = 0; i < N; i++) { if (v[i].h == p) { sprintf(b, "h%d", i); return b; } if (v[i].dado == p) { sprintf(b, "d%d", i); return b; } }
    sprintf(b, "?%d", (int)((u64)p & 15)); return b;
}
/* Medido: um bloco fixo que vira móvel ganha a marca 0x2000 em metade das vezes, ao acaso. */
static u32 marcas(int i, int l, void *p) { u32 x = l ? LocalFlags(p) : GlobalFlags(p); return x == 0x8000 ? x : x & ~v[i].ignora; }
static u32 opcoes(void) { static const u32 T[] = {0, 2, 0x40, 0x42, 0x100, 0x102, 0x202, 0x402, 0x802, 0xf02, 0xf00, 0x12, 0x22, 0x10, 0x20, 0x72, 0x342, 0x1002, 0x2002, 0x4002, 0x3000, 0x8002, 1, 4, 8, 0x82, 0x80}; return T[sorte(3) ? sorte(10) : sorte(27)]; }
static void encher(int i, int l) {
    v[i].n = l ? LocalSize(v[i].h) : GlobalSize(v[i].h); v[i].dado = 0;
    void *d = l ? LocalLock(v[i].h) : GlobalLock(v[i].h);
    if (d != v[i].h) l ? LocalUnlock(v[i].h) : GlobalUnlock(v[i].h);
    if (d) { v[i].dado = d; v[i].marca = (u8)sorte(256); memset(d, v[i].marca, v[i].n); }
}
int main(int c, char **a) {
    s = c > 1 ? strtoull(a[1], 0, 10) * 977 + 5 : 5; handle ph = GetProcessHeap(); static char fora[1 << 16]; setvbuf(stdout, fora, c > 2 ? _IONBF : _IOFBF, sizeof fora);
    for (int k = 0; k < 6000; k++) {
        int i = sorte(N), l = sorte(2), op = sorte(12); u32 f = opcoes(); u64 n = sorte(5) ? sorte(300) : sorte(3) ? 0 : sorte(5000);
        if (!v[i].h) op = 0; else if (op == 0) op = 1 + sorte(11);
        void *h = v[i].h, *d = v[i].dado && v[i].dado != h && sorte(4) == 0 ? v[i].dado : h, *r; u32 e; u64 x;
        /* os dados de um móvel no lugar do handle, só onde o Windows aceita */
        SetLastError(0xabcd);
#define F(nome) (l ? Local##nome : Global##nome)
#define FIM_(...) do { e = GetLastError(); printf("%d %c%d ", k, l ? 'L' : 'G', i); printf(__VA_ARGS__); if (e != 0xabcd) printf(" e%u", e); putchar('\n'); } while (0)
        switch (op) {
        case 0: r = F(Alloc)(f, n); e = GetLastError(); printf("%d %c%d alloc %x %llu: %d resto %d", k, l ? 'L' : 'G', i, f, (unsigned long long)n, r != 0, r ? (int)((u64)r & 15) : 0); if (e != 0xabcd) printf(" e%u", e);
            if (r) { v[i].h = r; v[i].ignora = 0; if (f & 0x40) { u64 t = F(Size)(r); u8 *p = F(Lock)(r); int z = 1; for (u64 j = 0; j < t; j++) z &= !p[j]; if (p != r) F(Unlock)(r); printf(" zerado %d", z); } encher(i, l); printf(" tam %llu fl %x", (unsigned long long)v[i].n, marcas(i, l, r)); } putchar('\n'); break;
        case 1: if (sorte(3)) { x = F(Size)(d); FIM_("size %llu", (unsigned long long)x); break; } r = F(Free)(h); v[i].h = 0; v[i].dado = 0; FIM_("free %d", r != 0); break;
        case 2: x = F(Size)(d); FIM_("size %s %llu", nome(d), (unsigned long long)x); break;
        case 3: x = marcas(i, l, d); FIM_("flags %s %llx", nome(d), (unsigned long long)x); break;
        case 4: r = F(Lock)(d); FIM_("lock %s = %s", nome(d), nome(r)); break;
        case 5: case 6: x = F(Unlock)(d); FIM_("unlock %s = %llu", nome(d), (unsigned long long)x); break;
        case 7: if (!v[i].dado) break; r = F(Handle)(v[i].dado); /* com o handle do móvel, o Windows cai */ FIM_("handle %s", nome(r)); break;
        case 8: case 9: case 10: {
            u64 antes = v[i].n; u8 *p; int certo = 1; u32 g = sorte(2) ? 2 : 0; g |= sorte(3) ? 0 : 0x40; if (sorte(4) == 0) g = f & 0xf72; if (sorte(3) == 0) g = f | 0x80;
            /* sem poder mudar de lugar, só encolhe; o bloco fixo, nem isso */
            if (!(g & 2) || (F(Flags)(h) & 0xff)) if (!(g & 0x80) && n > antes) n = antes;
            if (h == v[i].dado && !(g & 0x82)) g |= 2;
            u32 fl = marcas(i, l, h); SetLastError(0xabcd); r = F(ReAlloc)(h, n, g); e = GetLastError(); u64 t = r ? F(Size)(r) : 0;
            printf("%d %c%d realloc %x (era %x, %llu) %llu: ", k, l ? 'L' : 'G', i, g, fl, (unsigned long long)antes, (unsigned long long)n); if (e != 0xabcd) printf("e%u ", e);
            if (!r) { printf("nulo\n"); break; }
            if ((u64)h & 8) printf("mesmo %d ", r == h); else printf("resto %d ", (int)((u64)r & 15));
            if (!((u64)h & 8) && ((u64)r & 8)) v[i].ignora = 0x2000;
            v[i].h = r; v[i].dado = 0; SetLastError(0xabcd); p = F(Lock)(r); if (p != r && p) F(Unlock)(r); for (u64 j = 0; p && j < t && j < antes; j++) certo &= p[j] == v[i].marca; if (p && (g & 0x40)) for (u64 j = antes; j < t; j++) certo &= !p[j];
            printf("tam %llu conteúdo %d fl %x\n", (unsigned long long)t, certo, marcas(i, l, r)); if (certo) encher(i, l); break; }
        case 11: if (!v[i].dado) break; if (sorte(2)) { x = HeapSize(ph, 0, v[i].dado); FIM_("heapsize %llu", (unsigned long long)x); } else { x = HeapValidate(ph, 0, v[i].dado); FIM_("valida %llu", (unsigned long long)x); } break;
        }
    }
    printf("fim %d\n", HeapValidate(ph, 0, 0)); fflush(stdout); ExitProcess(0);
}
