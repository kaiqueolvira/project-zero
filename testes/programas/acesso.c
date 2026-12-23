/* Que permissão do handle de processo cada função de memória e de módulos exige. */
#include "memoria.h"
#include <stdio.h>
#define API __declspec(dllimport)
struct dados_modulo { u8 *base; u32 tamanho; u8 *entrada; };
API int K32EnumProcessModules(void *, void **, u32, u32 *); API int K32GetModuleInformation(void *, void *, struct dados_modulo *, u32); API u32 K32GetModuleBaseNameW(void *, void *, unsigned short *, u32); API u32 K32GetModuleFileNameExW(void *, void *, unsigned short *, u32);
API void *OpenProcess(u32, int, u32); API u32 GetCurrentProcessId(void); API int CloseHandle(void *); API int DuplicateHandle(void *, void *, void *, void **, u32, int, u32); API void *GetModuleHandleW(const unsigned short *);
static int certo; static u32 erro;
#define Q(nome, x) do { SetLastError(0xabcd); certo = (x) != 0; erro = GetLastError(); printf(" %s %d", nome, certo); if (erro != 0xabcd) printf("/%u", erro); } while (0)
static void provar(void *h) {
    static u8 a[8], b[8]; u64 n; u32 v; struct regiao r; void *m[4]; struct dados_modulo d; unsigned short w[300]; u8 *p = VirtualAlloc(0, 0x10000, 0x3000, 4);
    u8 *x; Q("aloca", x = VirtualAllocEx(h, 0, 0x1000, 0x3000, 4)); Q("solta", VirtualFreeEx(h, p, 0x1000, 0x4000)); VirtualAlloc(p, 0x1000, 0x1000, 4); Q("protege", VirtualProtectEx(h, p, 0x1000, 2, &v)); Q("consulta", VirtualQueryEx(h, p, &r, sizeof r)); Q("le", ReadProcessMemory(h, a, b, 8, &n)); Q("grava", WriteProcessMemory(h, b, a, 8, &n)); Q("grava protegida", WriteProcessMemory(h, p, a, 8, &n));
    Q("enumera", K32EnumProcessModules(h, m, sizeof m, &v)); Q("info", K32GetModuleInformation(h, 0, &d, sizeof d)); Q("nome", K32GetModuleBaseNameW(h, 0, w, 300)); Q("caminho0", K32GetModuleFileNameExW(h, 0, w, 300)); Q("caminho", K32GetModuleFileNameExW(h, GetModuleHandleW(0), w, 300)); printf("\n"); VirtualFree(p, 0, 0x8000); if (x) VirtualFree(x, 0, 0x8000);
}
int main(void) {
    static char fora[1 << 16]; setvbuf(stdout, fora, _IOFBF, sizeof fora); u32 id = GetCurrentProcessId(); void *eu = (void *)-1, *h, *g;
    static const u32 A[] = {0, 1, 2, 4, 8, 0x10, 0x20, 0x40, 0x80, 0x100, 0x200, 0x400, 0x800, 0x1000, 0x2000, 0x10000, 0x100000, 0x18, 0x28, 0x30, 0x38, 0x410, 0x1010, 0x408, 0x1008, 0x438, 0x1fffff, 0x1f0fff, 0x2000000, 0x80000000, 0x40000000, 0x20000000, 0x10000000, 0xc0000000};
    for (int i = 0; i < (int)(sizeof A / 4); i++) { SetLastError(0xabcd); h = OpenProcess(A[i], 0, id); printf("%x: %d", A[i], h != 0); if (!h) { printf(" e%u\n", GetLastError()); continue; } provar(h); CloseHandle(h); }
    static const u32 D[] = {0, 0x10, 0x410, 0x438, 0x1fffff}; for (int i = 0; i < 5; i++) for (int o = 0; o < 4; o += 2) for (int j = 0; j < 3; j++) { void *de = j == 0 ? eu : OpenProcess(j == 1 ? 0x410 : 0x1000, 0, id); g = 0; SetLastError(0xabcd); int r = DuplicateHandle(eu, de, eu, &g, D[i], 0, o); printf("copia %x %d %d: %d", D[i], o, j, r); if (!r) { printf(" e%u\n", GetLastError()); continue; } provar(g); CloseHandle(g); }
    printf("zero:"); provar(0); fflush(stdout); return 0;
}
