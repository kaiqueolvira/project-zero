/* Arquivos mapeados na memória. */
#include "mapas.h"
#include <excpt.h>
#include <stdio.h>
#include <string.h>
#define ERRO_LIMPO 0xabcd
static u32 cod, op, nn; static u64 inf[2]; static u8 *base;
static int filtro(struct ponteiros *p) { cod = p->r->codigo; op = p->r->opcoes; nn = p->r->quantos; inf[0] = p->r->info[0]; inf[1] = p->r->info[1]; return 1; }
static u64 rel(u64 v) { return base && v - (u64)base < (1 << 24) ? 0xba5e000000000000ull + (v - (u64)base) : v; }
static void mostra(const char *t, u64 v) { u32 e = GetLastError(); printf("%s = %llx", t, (unsigned long long)rel(v)); if (e != ERRO_LIMPO) printf(" erro %u", e); if (cod) { printf(" exceção %x op %x n %u", cod, op, nn); if (nn) printf(" [%llx %llx]", (unsigned long long)inf[0], (unsigned long long)rel(inf[1])); } puts(""); }
#define V(e) do { u64 v_ = 0; cod = 0; SetLastError(ERRO_LIMPO); __try { v_ = (u64)(e); } __except (filtro((struct ponteiros *)GetExceptionInformation())) { } mostra(#e, v_); } while (0)
#define B(e) V((e) != 0)
#define NADA ((handle)-1)
#define L(t) ((const u16 *)(t))
static void q(void *p) { struct regiao r; memset(&r, 0, sizeof r); u64 n = VirtualQuery(p, &r, sizeof r);
    printf("  [%llx] %d: inicio %llx dono %llx original %x tamanho %llx estado %x protecao %x tipo %x\n", (unsigned long long)rel((u64)p), (int)n, (unsigned long long)rel((u64)r.inicio), (unsigned long long)rel((u64)r.dono), r.original, r.estado == 0x10000 ? 0ull : (unsigned long long)r.n, r.estado, r.protecao, r.tipo); }
static LONGE u8 LER(const volatile u8 *p) { return *p; }
static LONGE u8 GRAVAR(volatile u8 *p, u8 x) { return *p = x; }
static u64 tam(handle f) { u64 n = 0; GetFileSizeEx(f, &n); return n; }
static u8 no_arquivo(handle f, long onde) { u8 b = 0xee; u32 n; SetFilePointer(f, onde, 0, 0); ReadFile(f, &b, 1, &n, 0); return n ? b : 0xee; }
static handle novo(const u16 *nome, u32 acesso, u32 n) { handle f = CreateFileW(nome, 0xc0000000, 7, 0, 2, 0x80, 0); u8 b[4096]; for (u32 i = 0; i < 4096; i++) b[i] = (u8)(i / 16 + 1); for (u32 k; n; n -= k) { k = n < 4096 ? n : 4096; u32 g; WriteFile(f, b, k, &g, 0); } if (acesso == 0xc0000000) return f; CloseHandle(f); return CreateFileW(nome, acesso, 7, 0, 3, 0x80, 0); }
static void memoria_(void) {
    handle m; B(m = CreateFileMappingW(NADA, 0, 4, 0, 0x12345, 0)); B(base = MapViewOfFile(m, 6, 0, 0, 0)); q(base); V((u64)base & 0xffff); V(LER(base)); V(GRAVAR(base + 0x12fff, 5)); q(base); V(LER(base + 0x13000)); q(base + 0x13000);
    u8 *b2; B(b2 = MapViewOfFile(m, 4, 0, 0x10000, 0)); V(LER(b2 + 0x2fff)); { u8 *b1 = base; base = b2; V(GRAVAR(b2, 1)); base = b1; } GRAVAR(base + 0x10000, 77); V(LER(b2)); V(VirtualFree(base, 0, 0x8000)); V(VirtualFree(base, 0x1000, 0x4000)); { u8 *b1 = base; base = b2; V(UnmapViewOfFile(b2 + 0x1234)); V(LER(b2)); V(UnmapViewOfFile(b2)); base = b1; } V(UnmapViewOfFile(0));
    V(CloseHandle(m)); V(LER(base + 0x10000)); V(FlushViewOfFile(base, 0)); V(FlushViewOfFile(base + 1, 5)); V(FlushViewOfFile(base, 0x14000)); V(FlushViewOfFile(0, 0)); V(UnmapViewOfFile(base)); V(LER(base)); V(FlushViewOfFile(base, 0)); { void *p = VirtualAlloc(0, 1, 0x3000, 4); V(UnmapViewOfFile(p)); V(FlushViewOfFile(p, 0)); } base = 0;
    V(CreateFileMappingW(NADA, 0, 4, 0, 0, 0)); V(CreateFileMappingW(NADA, 0, 0, 0, 10, 0)); B(CreateFileMappingW(0, 0, 4, 0, 10, 0)); V(CreateFileMappingW((handle)0x1234, 0, 4, 0, 10, 0)); V(CreateFileMappingW(NADA, 0, 4, 0x7fffffff, 0, 0));
    static const u32 P[] = {1, 2, 4, 8, 0x10, 0x20, 0x40, 0x80, 3, 0x104, 0x204, 0x404, 0x8000004, 0x4000004, 0xc000004, 0x1000002, 0x1000004, 0x11000002, 0x10000004, 0x18000004, 0x40000004, 0x80000004, 0x800004, 0x400004, 0x2000004, 0x20000004};
    for (int i = 0; i < sizeof P / 4; i++) { SetLastError(ERRO_LIMPO); m = CreateFileMappingW(NADA, 0, P[i], 0, 0x3000, 0); printf("prot %x: %d erro %u\n", P[i], m != 0, GetLastError()); if (!m) continue;
        for (u32 a = 0; a < 64; a++) { SetLastError(ERRO_LIMPO); base = MapViewOfFile(m, a, 0, 0, 0); if (base) { printf(" acesso %x erro %u", a, GetLastError()); q(base); UnmapViewOfFile(base); } else printf(" acesso %x: 0 erro %u\n", a, GetLastError()); base = 0; }
        CloseHandle(m); }
    m = CreateFileMappingW(NADA, 0, 4, 0, 0x30000, 0); base = 0; V(MapViewOfFile(m, 2, 0, 0x1000, 0)); V(MapViewOfFile(m, 2, 0, 0x30000, 0)); V(MapViewOfFile(m, 2, 0, 0x40000, 0)); V(MapViewOfFile(m, 2, 0, 0x20000, 0x10001)); V(MapViewOfFile(m, 2, 1, 0, 0)); V(MapViewOfFile(m, 2, 0, 0, 0x30001)); V(MapViewOfFile(m, 2, 0, 0, -1)); V(MapViewOfFile(0, 2, 0, 0, 0)); V(MapViewOfFile(NADA, 2, 0, 0, 0));
    B(base = MapViewOfFile(m, 2, 0, 0, 0x1001)); q(base); UnmapViewOfFile(base); base = 0; V(MapViewOfFileEx(m, 2, 0, 0, 0, (void *)0x310000000)); q((void *)0x310000000); V(MapViewOfFileEx(m, 2, 0, 0, 0, (void *)0x310010000)); V(MapViewOfFileEx(m, 2, 0, 0, 0, (void *)0x310001000)); V(MapViewOfFileEx(m, 2, 0, 0, 0, (void *)0x311001000)); V(MapViewOfFileEx(m, 2, 0, 0, 0, (void *)0x1000)); V(UnmapViewOfFile((void *)0x310000000)); CloseHandle(m);
    /* reservado: só existe depois de VirtualAlloc */
    m = CreateFileMappingW(NADA, 0, 0x4000004, 0, 0x20000, 0); base = MapViewOfFile(m, 2, 0, 0, 0); b2 = MapViewOfFile(m, 2, 0, 0, 0); q(base); V(LER(base)); V(VirtualAlloc(base + 0x1000, 0x2000, 0x1000, 4)); q(base); q(base + 0x1000); q(base + 0x3000); GRAVAR(base + 0x1000, 9); V(LER(b2 + 0x1000)); V(VirtualFree(base + 0x1000, 0x1000, 0x4000)); V(VirtualAlloc(base, 0x1000, 0x2000, 4)); V(VirtualAlloc(base, 0x21000, 0x1000, 4)); V(VirtualAlloc(base, 0x1000, 0x1000, 2)); q(base); UnmapViewOfFile(b2); UnmapViewOfFile(base); CloseHandle(m); base = 0;
}
static void proteger_(void) {
    u32 v; handle m = CreateFileMappingW(NADA, 0, 0x40, 0, 0x4000, 0);
    static const u32 A[] = {1, 2, 4, 6, 0x24, 0x26, 0x25, 0x21}, P[] = {1, 2, 4, 8, 0x10, 0x20, 0x40, 0x80, 0x102, 0x104, 0x108};
    for (int i = 0; i < 8; i++) for (int j = 0; j < 11; j++) { base = MapViewOfFile(m, A[i], 0, 0, 0); if (!base) { printf("sem vista %x\n", A[i]); break; } v = 0; SetLastError(ERRO_LIMPO); int r = VirtualProtect(base, 0x1000, P[j], &v); printf("vista %x prot %x: %d erro %u antes %x", A[i], P[j], r, GetLastError(), v); q(base); UnmapViewOfFile(base); }
    /* cópia: a página muda de proteção ao ser gravada */
    base = MapViewOfFile(m, 1, 0, 0, 0); u8 *o = MapViewOfFile(m, 2, 0, 0, 0); q(base); V(LER(base)); q(base); V(GRAVAR(base + 0x1000, 3)); q(base); q(base + 0x1000); q(base + 0x2000); V(LER(o + 0x1000)); V(GRAVAR(o + 0x1000, 4)); V(LER(base + 0x1000)); V(GRAVAR(o + 0x2000, 6)); V(LER(base + 0x2000)); V(VirtualProtect(base, 0x4000, 2, &v)); V(v); q(base); V(VirtualProtect(base, 0x4000, 8, &v)); q(base); q(base + 0x1000); V(LER(base + 0x1000)); u8 z[4]; u64 n; V(WriteProcessMemory(NADA, base, "abc", 3, &n)); q(base); (void)z;
}
static void arquivo(void) {
    const u16 *nome = L(L"m.bin"); handle f = novo(nome, 0xc0000000, 5000), m, g; u64 n;
    B(m = CreateFileMappingW(f, 0, 4, 0, 0, 0)); B(base = MapViewOfFile(m, 6, 0, 0, 0)); q(base); V(LER(base)); V(LER(base + 4999)); V(LER(base + 5000)); V(LER(base + 8191)); V(LER(base + 8192)); V(GRAVAR(base + 10, 99)); V(no_arquivo(f, 10)); V(GRAVAR(base + 6000, 99)); V(FlushViewOfFile(base, 0)); V(tam(f)); { u8 b = 55; u32 k; SetFilePointer(f, 20, 0, 0); WriteFile(f, &b, 1, &k, 0); } V(LER(base + 20));
    SetFilePointer(f, 100, 0, 0); V(SetEndOfFile(f)); SetFilePointer(f, 100000, 0, 0); V(SetEndOfFile(f)); V(tam(f)); V(DeleteFileW(nome)); V(CloseHandle(m)); V(CloseHandle(f)); V(LER(base + 10)); V(UnmapViewOfFile(base)); base = 0; V(DeleteFileW(nome));
    f = novo(nome, 0xc0000000, 100); B(m = CreateFileMappingW(f, 0, 4, 0, 0x5000, 0)); V(tam(f)); V(no_arquivo(f, 101)); V(no_arquivo(f, 99)); B(base = MapViewOfFile(m, 2, 0, 0, 0)); q(base); UnmapViewOfFile(base); CloseHandle(m); base = 0; B(m = CreateFileMappingW(f, 0, 4, 0, 0x100, 0)); V(MapViewOfFile(m, 2, 0, 0, 0x1001)); B(base = MapViewOfFile(m, 2, 0, 0, 0)); q(base); UnmapViewOfFile(base); CloseHandle(m); base = 0; V(tam(f)); CloseHandle(f);
    f = novo(nome, 0xc0000000, 0); V(CreateFileMappingW(f, 0, 4, 0, 0, 0)); V(CreateFileMappingW(f, 0, 2, 0, 10, 0)); B(m = CreateFileMappingW(f, 0, 4, 0, 10, 0)); V(tam(f)); CloseHandle(m); CloseHandle(f);
    static const u32 AC[] = {0x80000000, 0x40000000, 0xc0000000, 0xa0000000, 0xe0000000, 0}, P[] = {1, 2, 4, 8, 0x10, 0x20, 0x40, 0x80, 0x8000002, 0x4000004, 0x10000002};
    for (int i = 0; i < 6; i++) { f = novo(nome, AC[i], 5000); for (int j = 0; j < 11; j++) for (u32 t = 0; t < 9001; t += 4500) { SetLastError(ERRO_LIMPO); m = CreateFileMappingW(f, 0, P[j], 0, t, 0); printf("arquivo %x prot %x tam %u: %d erro %u, arquivo com %u\n", AC[i], P[j], t, m != 0, GetLastError(), (u32)tam(f));
        if (m && !t) { static const u32 A[] = {0, 1, 2, 4, 6, 0x20, 0x21, 0x22, 0x24, 0x26, 0xf001f}; for (int k = 0; k < 11; k++) { SetLastError(ERRO_LIMPO); base = MapViewOfFile(m, A[k], 0, 0, 0); printf(" acesso %x", A[k]); if (base) { q(base); UnmapViewOfFile(base); } else printf(": 0 erro %u\n", GetLastError()); base = 0; } }
        if (m) CloseHandle(m); if (t) { CloseHandle(f); f = novo(nome, AC[i], 5000); } } CloseHandle(f); }
    f = novo(nome, 0xc0000000, 200000); m = CreateFileMappingW(f, 0, 4, 0, 0, 0); CloseHandle(f); B(base = MapViewOfFile(m, 2, 0, 0x10000, 0x11000)); q(base); GRAVAR(base, 42); g = CreateFileW(nome, 0x80000000, 7, 0, 3, 0x80, 0); V(no_arquivo(g, 0x10000)); u8 *c; c = MapViewOfFile(m, 1, 0, 0, 0); GRAVAR(c + 0x10000, 43); V(LER(base)); V(no_arquivo(g, 0x10000)); V(FlushViewOfFile(c, 0)); V(no_arquivo(g, 0x10000)); V(ReadProcessMemory(NADA, base, &n, 8, 0)); UnmapViewOfFile(c); UnmapViewOfFile(base); CloseHandle(m); CloseHandle(g); V(DeleteFileW(nome));
}
static void nomes(void) {
    handle a, b, c; B(a = CreateFileMappingW(NADA, 0, 4, 0, 0x2000, L(L"nosso_mapa"))); B(b = CreateFileMappingW(NADA, 0, 2, 0, 0x9000, L(L"nosso_mapa"))); u8 *p = MapViewOfFile(a, 2, 0, 0, 0), *r = MapViewOfFile(b, 2, 0, 0, 0); V(r != 0); if (p && r) { GRAVAR(p, 8); V(LER(r)); } 
    B(c = OpenFileMappingW(4, 0, L(L"nosso_mapa"))); V(MapViewOfFile(c, 2, 0, 0, 0)); B(MapViewOfFile(c, 4, 0, 0, 0)); B(MapViewOfFile(c, 1, 0, 0, 0)); CloseHandle(c); B(c = OpenFileMappingW(2, 0, L(L"nosso_mapa"))); B(MapViewOfFile(c, 4, 0, 0, 0)); B(MapViewOfFile(c, 2, 0, 0, 0)); CloseHandle(c); V(OpenFileMappingW(4, 0, L(L"Nosso_mapa"))); V(OpenFileMappingW(4, 0, L(L"nao_ha"))); V(OpenFileMappingW(4, 0, 0)); V(OpenFileMappingA(4, 0, "")); B(c = OpenFileMappingA(0xf001f, 0, "nosso_mapa")); CloseHandle(c); B(c = OpenFileMappingA(0, 0, "nosso_mapa"));
    B(c = CreateFileMappingA(NADA, 0, 4, 0, 10, "Local\\nosso_mapa")); CloseHandle(c); V(CreateEventW(0, 0, 0, L(L"nosso_mapa"))); B(c = CreateEventW(0, 0, 0, L(L"nosso_evento"))); V(CreateFileMappingW(NADA, 0, 4, 0, 10, L(L"nosso_evento"))); V(OpenFileMappingW(4, 0, L(L"nosso_evento"))); V(CreateFileMappingW(NADA, 0, 4, 0, 10, L(L"a\\b")));
    CloseHandle(a); CloseHandle(b); V(OpenFileMappingW(4, 0, L(L"nosso_mapa"))); V(WaitForSingleObject(CreateFileMappingW(NADA, 0, 4, 0, 10, 0), 0)); handle d; a = CreateFileMappingW(NADA, 0, 4, 0, 10, 0); V(DuplicateHandle(NADA, a, NADA, &d, 0, 0, 2)); CloseHandle(a); B(MapViewOfFile(d, 2, 0, 0, 0)); V(CloseHandle(d)); V(CloseHandle(d));
}
static void ponteiro(void) {
    const u16 *nome = L(L"p.bin"); handle f = novo(nome, 0xc0000000, 5000); long a;
#define P(d, h, m) do { a = h; V(SetFilePointer(f, d, &a, m)); V((u32)a); V(SetFilePointer(f, 0, 0, 1)); } while (0)
    V(SetFilePointer(f, 10, 0, 0)); V(SetFilePointer(f, 10, 0, 1)); V(SetFilePointer(f, -30, 0, 1)); V(SetFilePointer(f, -1, 0, 2)); V(SetFilePointer(f, 0, 0, 3)); V(SetFilePointer(f, -1, 0, 0)); V(SetFilePointer(f, 0x7fffffff, 0, 0)); V(SetFilePointer(f, 0x7fffffff, 0, 1)); V(SetFilePointer(f, 1, 0, 1)); V(SetFilePointer(f, 1, 0, 1)); V(SetFilePointer(f, 0, 0, 1));
    P(5, 0, 0); P(-1, 0, 0); P(0, 1, 0); P(-1, 1, 0); P(1, 0, 1); P(-1, -1, 1); P(0, -5, 0); P(0, 3, 0); P(0, 0, 9); V(SetFilePointer(0, 0, 0, 0)); a = 7; V(SetFilePointer(0, 0, &a, 0)); V(a); { handle e = CreateEventW(0, 0, 0, 0); V(SetFilePointer(e, 0, 0, 0)); }
    CloseHandle(f); DeleteFileW(nome);
}
/* limites, tamanhos, opções e o que um arquivo mapeado não deixa fazer */
static void limites(void) {
    static const u32 P[] = {0x48000004, 0x14000004, 0x58000004, 0x28000004, 0x44000004, 0x88000004, 0x18000008, 0x48000040, 0x18000040, 0x1c000004, 0x8000000, 0x4000000, 0x8400004, 0x8800004, 0xa000004}; handle m, f, g; u32 k, v;
    for (int i = 0; i < 15; i++) { SetLastError(ERRO_LIMPO); m = CreateFileMappingW(NADA, 0, P[i], 0, 0x3000, 0); printf("mapa %x: %d erro %u\n", P[i], m != 0, GetLastError()); if (!m) continue; for (u32 a = 1; a < 3; a++) { SetLastError(ERRO_LIMPO); base = MapViewOfFile(m, a, 0, 0, 0); printf(" vista %x erro %u", a, GetLastError()); q(base); if (base) { V(VirtualProtect(base, 1, 2, &v)); V(v); q(base); UnmapViewOfFile(base); } } base = 0; CloseHandle(m); }
    static const u64 T[] = {1ull << 41, 1ull << 44, 1ull << 46, 1ull << 48, 1ull << 62, 1ull << 63}; for (int i = 0; i < 6; i++) for (int j = 0; j < 2; j++) { SetLastError(ERRO_LIMPO); m = CreateFileMappingW(NADA, 0, j ? 0x4000004 : 4, (u32)(T[i] >> 32), 0, 0); printf("tam %llx %s: %d erro %u\n", (unsigned long long)T[i], j ? "aos poucos" : "de uma vez", m != 0, GetLastError()); CloseHandle(m); }
    m = CreateFileMappingW(NADA, 0, 4, 0, 0x1800, 0); static const u64 T2[] = {0x1800, 0x1801, 0x2000, 0x2001, 0x10000, 1ull << 40, 1ull << 46, 1ull << 47, 1ull << 48, -4096ull}; for (int i = 0; i < 10; i++) { SetLastError(ERRO_LIMPO); u8 *z = base = MapViewOfFile(m, 2, 0, 0, T2[i]); printf("vista tam %llx: %d erro %u", (unsigned long long)T2[i], z != 0, GetLastError()); q(z); if (z) UnmapViewOfFile(z); } base = 0;
    V(MapViewOfFileEx(m, 2, 0, 0, 0, (void *)0x7fffffff0000)); V(MapViewOfFileEx(m, 2, 0, 0, 0, (void *)0x800000000000)); V(MapViewOfFileEx(m, 2, 0, 0, 0, (void *)-65536)); V(MapViewOfFileEx(m, 2, 0, 0, 0, (void *)0x8000)); base = MapViewOfFile(m, 2, 0, 0, 0); V(VirtualAlloc(base, 0x1000, 0x1000, 2)); q(base); V(VirtualAlloc(base, 0x1000, 0x1000, 0x40)); V(VirtualAlloc(base, 0x1000, 0x80000, 4)); V(VirtualAlloc(base, 0x1000, 0x3000, 4)); UnmapViewOfFile(base); base = 0; CloseHandle(m);
#define T_(pos) do { SetFilePointer(f, pos, 0, 0); V(SetEndOfFile(f)); V(tam(f)); } while (0)
    const u16 *nome = L(L"n.bin"); f = novo(nome, 0xc0000000, 20000); m = CreateFileMappingW(f, 0, 2, 0, 0, 0); T_(19999); T_(20000); T_(20001); T_(4096); T_(20480); T_(20470); CloseHandle(m); m = CreateFileMappingW(f, 0, 2, 0, 5000, 0); u8 *b = MapViewOfFile(m, 4, 0, 0, 0); T_(8192); T_(4999); CloseHandle(m); T_(4999); V(CreateFileW(nome, 0xc0000000, 7, 0, 2, 0x80, 0)); V(CreateFileW(nome, 0xc0000000, 7, 0, 5, 0x80, 0)); UnmapViewOfFile(b); T_(4999); m = CreateFileMappingW(f, 0, 8, 0, 0, 0); T_(100); b = MapViewOfFile(m, 1, 0, 0, 0); CloseHandle(m); T_(100); UnmapViewOfFile(b); T_(100);
    { handle e = CreateEventW(0, 0, 0, 0), d = CreateFileW(L(L"."), 0x80000000, 7, 0, 3, 0x02000000, 0); V(CreateFileMappingW(e, 0, 4, 0, 10, 0)); V(MapViewOfFile(f, 2, 0, 0, 0)); V(MapViewOfFile(e, 2, 0, 0, 0)); V(CreateFileMappingW(d, 0, 2, 0, 10, 0)); g = CreateFileW(L(L"NUL"), 0xc0000000, 7, 0, 3, 0, 0); V(CreateFileMappingW(g, 0, 2, 0, 10, 0)); m = CreateFileMappingW(NADA, 0, 4, 0, 10, 0); V(SetEvent(m)); u32 l; V(ReadFile(m, &l, 4, &k, 0)); V(GetFileType(m)); } CloseHandle(f); DeleteFileW(nome);
    /* páginas do próprio programa: de dados são cópia até a primeira escrita */
    static u8 dado[0x6000]; u8 *x = base = (u8 *)(((u64)dado + 4095) & ~4095ull); struct regiao r; static const u32 D[] = {1, 2, 4, 8, 0x10, 0x20, 0x40, 0x80, 0x102, 0x104, 0x108, 0x110, 0x140, 0x180, 0x204, 0x404, 3};
#define X(t, p) do { VirtualQuery(p, &r, sizeof r); printf("%s: original %x protecao %x tipo %x estado %x\n", t, r.original, r.protecao, r.tipo, r.estado); } while (0)
    X("intacta", x); GRAVAR(x + 0x1000, 1); X("intacta", x); X("escrita", x + 0x1000); X("codigo", limites); for (int j = 0; j < 2; j++) for (int i = 0; i < 17; i++) { u8 *p = x + j * 0x1000; v = 0x77; SetLastError(ERRO_LIMPO); int ok = VirtualProtect(p, 1, D[i], &v); printf("pagina %d prot %x: %d erro %u antes %x ", j, D[i], ok, GetLastError(), v); X("fica", p); VirtualProtect(p, 1, 4, &v); X(" volta", p); }
    V(VirtualProtect(x + 0x2000, 1, 0x104, &v)); V(LER(x + 0x2000)); X("guarda lida", x + 0x2000); V(GRAVAR(x + 0x2000, 1)); X("e escrita", x + 0x2000); r.dono = 0; VirtualQuery((void *)limites, &r, sizeof r); u8 *im = r.dono; base = 0; V(VirtualFree(im, 0, 0x8000)); V(VirtualFree(im, 4096, 0x4000)); V(VirtualAlloc(im, 4096, 0x1000, 4)); V(VirtualAlloc(im, 4096, 0x80000, 4)); V(VirtualAlloc(im, 4096, 0x3000, 4)); V(FlushViewOfFile(im, 0));
}
int main(int c, char **a) {
    static char fora[1 << 16]; setvbuf(stdout, fora, c > 2 ? _IONBF : _IOFBF, sizeof fora);
    static const struct { const char *nome; void (*f)(void); } M[] = {{"memoria", memoria_}, {"proteger", proteger_}, {"arquivo", arquivo}, {"nomes", nomes}, {"ponteiro", ponteiro}, {"limites", limites}};
    for (int i = 0; i < 6; i++) if (c > 1 && !strcmp(a[1], M[i].nome)) M[i].f();
    puts("fim"); return 0;
}
