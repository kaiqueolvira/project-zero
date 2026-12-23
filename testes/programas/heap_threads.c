/* Várias threads alocam, realocam e liberam ao mesmo tempo, trocando blocos entre si, no heap do processo, num
   heap novo e pelos handles móveis. Cada bloco leva um padrão que é conferido antes de mudar ou sumir.
   Uso: heap_threads [threads] [voltas] */
#include "heap.h"
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#define LUGARES 512
static handle h[2]; static void *volatile troca[3][LUGARES]; static u32 voltas = 60000; static volatile long erros, feitos;
/* o tamanho pedido fica no próprio bloco */
struct cab { u32 n, semente; };
static void encher(u8 *p, u32 n, u32 s) { struct cab c = {n, s}; memcpy(p, &c, 8); for (u32 i = 8; i < n; i++) p[i] = (u8)(s + i * 7); }
static int certo(const u8 *p, u32 ate) { struct cab c; memcpy(&c, p, 8); if (c.n < 8 || c.n > 3000000) return 0; for (u32 i = 8; i < c.n && i < ate; i++) if (p[i] != (u8)(c.semente + i * 7)) return 0; return 1; }
static void erro(const char *o) { if (__atomic_add_fetch(&erros, 1, __ATOMIC_SEQ_CST) < 5) printf("erro: %s\n", o); }
static u32 __stdcall trabalhar(void *a) {
    u64 s = (u64)a * 7919 + 1;
#define SORTE(n) ((s = s * 6364136223846793005ull + 1), (u32)(s >> 33) % (n))
    for (u32 k = 0; k < voltas; k++) {
        u32 qual = SORTE(3), i = SORTE(LUGARES), n = SORTE(40) ? 8 + SORTE(600) : SORTE(20) ? 8 + SORTE(40000) : 1040000 + SORTE(100000), sm = SORTE(1 << 30);
        void *velho = __atomic_exchange_n(&troca[qual][i], 0, __ATOMIC_ACQ_REL), *novo = 0;
        if (qual < 2) {
            if (velho) {
                u32 t = ((struct cab *)velho)->n;
                if (HeapSize(h[qual], 0, velho) != t) erro("tamanho"); if (!certo(velho, ~0u)) erro("conteúdo");
                if (SORTE(3) == 0) { novo = HeapReAlloc(h[qual], 0, velho, n); if (!novo) { erro("realocar"); continue; } if (n >= 8 && !certo(novo, n < t ? n : t)) erro("conteúdo depois de realocar"); }
                else if (!HeapFree(h[qual], 0, velho)) erro("liberar");
            }
            if (!novo) { int z = SORTE(2); novo = HeapAlloc(h[qual], z ? 8 : 0, n); if (!novo) { erro("alocar"); continue; } if (z) for (u32 j = 0; j < n; j++) if (((u8 *)novo)[j]) { erro("zerado"); break; } }
            encher(novo, n, sm);
        } else {
            if (velho) {
                u8 *p = GlobalLock(velho); if (!p) { erro("travar"); continue; }
                if (GlobalHandle(p) != velho) erro("handle"); if (!certo(p, ~0u)) erro("conteúdo do móvel"); if (GlobalSize(velho) != ((struct cab *)p)->n) erro("tamanho do móvel");
                u32 t = ((struct cab *)p)->n; if (GlobalUnlock(velho)) erro("destravar");
                if (SORTE(2)) { if (GlobalReAlloc(velho, n, 2) != velho) { erro("realocar móvel"); continue; } novo = velho; p = GlobalLock(novo); if (!certo(p, n < t ? n : t)) erro("conteúdo do móvel depois"); GlobalUnlock(novo); }
                else if (GlobalFree(velho)) erro("liberar móvel");
            }
            if (!novo && !(novo = GlobalAlloc(2, n))) { erro("alocar móvel"); continue; }
            encher(GlobalLock(novo), n, sm); GlobalUnlock(novo);
        }
        novo = __atomic_exchange_n(&troca[qual][i], novo, __ATOMIC_ACQ_REL);
        if (novo) qual < 2 ? (void)HeapFree(h[qual], 0, novo) : (void)GlobalFree(novo);
        if (k % 10000 == 0 && !HeapValidate(h[qual % 2], 0, 0)) erro("heap inválido");
    }
    __atomic_add_fetch(&feitos, 1, __ATOMIC_SEQ_CST); return 0;
}
int main(int c, char **v) {
    u32 n = c > 1 ? atoi(v[1]) : 8; handle t[64]; if (c > 2) voltas = atoi(v[2]);
    h[0] = GetProcessHeap(); h[1] = HeapCreate(0, 0, 0);
    for (u32 i = 0; i < n; i++) t[i] = CreateThread(0, 0, trabalhar, (void *)(u64)(i + 1), 0, 0);
    for (u32 i = 0; i < n; i++) WaitForSingleObject(t[i], ~0u);
    for (int q = 0; q < 3; q++) for (int i = 0; i < LUGARES; i++) if (troca[q][i]) {
        if (q < 2) { if (!certo(troca[q][i], ~0u)) erro("conteúdo no fim"); HeapFree(h[q], 0, troca[q][i]); } else GlobalFree(troca[q][i]);
    }
    /* no heap que só nós usamos, não pode sobrar nenhum bloco em uso */
    struct item it = {0}; u32 sobrou = 0; while (HeapWalk(h[1], &it)) sobrou += (it.marcas & 4) != 0;
    int a = HeapValidate(h[0], 0, 0), b = HeapValidate(h[1], 0, 0), d = HeapDestroy(h[1]);
    printf("%ld threads, %ld erros, válidos %d %d, sobraram %u, destruir %d\n", feitos, erros, a, b, sobrou, d);
    return 0;
}
