/* Tabela de GlobalReAlloc e LocalReAlloc: cada estado do bloco contra cada opção e tamanho. */
#include "heap.h"
#include <stdio.h>
int main(void) {
    static const u32 A[] = {0, 2, 0x102, 0x202, 0x402, 0x802, 0xf02, 0x2002, 0x1002, 0x4002, 0x3000, 0x2f02, 0x100};
    static const u32 R[] = {0, 2, 0x40, 0x42, 0x10, 0x20, 0x72, 0x80, 0x82, 0xc2, 0x90, 0x100, 0x102, 0x200, 0x202, 0x400, 0x402, 0x800, 0x802, 0xf02, 0x180, 0x182, 0x280, 0x282, 0x482, 0x882, 0xf80, 0xf82, 0x1002, 0x2000, 0x2002, 0x4002, 0x2080, 0x2082, 0x1082, 0x4082, 0x8000, 0x8082, 0x81, 0x84, 0x88, 1, 4, 8, 0x2182};
    static char fora[1 << 16]; setvbuf(stdout, fora, _IOFBF, sizeof fora);
    for (int f = 0; f < 2; f++) for (u32 a = 0; a < sizeof A / 4; a++) for (int vazio = 0; vazio < 2; vazio++) for (int t = 0; t < 2; t++) {
        if (f && A[a] >= 0x1000) continue;
        if (!(A[a] & 2) && t) continue;
        if (vazio && t) continue;
        for (int g = 0; g < 2; g++) for (u32 r = 0; r < sizeof R / 4; r++) for (u32 n = 0; n < 41; n += 20) {
            if (!(A[a] & 2) && !(R[r] & 0x82)) continue; /* e até encolher, em bloco fixo */
            if (n == 40 && (!(R[r] & 2) || t)) continue; /* crescer sem poder mudar de lugar depende de sorte */
            u64 antes = vazio ? 0 : 30; void *h = f ? LocalAlloc(A[a], antes) : GlobalAlloc(A[a], antes), *q, *d;
            if (!h) { printf("alloc falhou\n"); continue; }
            if (vazio && !(A[a] & 2) && n) { f ? LocalFree(h) : GlobalFree(h); continue; }
            if (t) GlobalLock(h);
            SetLastError(0xabcd); q = g ? LocalReAlloc(h, n, R[r]) : GlobalReAlloc(h, n, R[r]); u32 e = GetLastError();
            printf("%c%x%s%s %c%x n%u: %s", f ? 'L' : 'G', A[a], vazio ? " vazio" : "", t ? " travado" : "", g ? 'L' : 'G', R[r], n, !q ? "nulo" : !((u64)h & 8) && ((u64)q & 8) ? "novo handle" : (u64)h & 8 ? q == h ? "mesmo" : "outro" : "fixo");
            if (e != 0xabcd) printf(" e%u", e);
            if (!q) q = h;
            /* essa marca é ao acaso no bloco fixo que vira móvel */
            u32 ignora = !((u64)h & 8) && ((u64)q & 8) ? 0x2000 : 0;
            d = GlobalLock(q); printf(" tam %d G%x L%x dado %d\n", (int)GlobalSize(q), GlobalFlags(q) & ~ignora, LocalFlags(q), d != 0); GlobalFree(q);
        }
    }
    fflush(stdout); ExitProcess(0);
}
