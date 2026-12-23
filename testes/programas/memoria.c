/* Memória virtual: casos escolhidos. O sorteio fica em memoria_sorteio.c. */
#include "memoria.h"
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
#define EU ((handle)-1)
static void q(void *p) { struct regiao r; memset(&r, 0, sizeof r); u64 n = VirtualQuery(p, &r, sizeof r);
    printf("  [%llx] %d: inicio %llx dono %llx original %x parte %x tamanho %llx estado %x protecao %x tipo %x\n", (unsigned long long)rel((u64)p), (int)n, (unsigned long long)rel((u64)r.inicio), (unsigned long long)rel((u64)r.dono), r.original, r.parte, r.estado == 0x10000 ? 0ull : (unsigned long long)r.n, r.estado, r.protecao, r.tipo); }
static u32 v;
/* em funções à parte: o clang só vê exceção que sai de uma chamada */
static LONGE u8 LER(const volatile u8 *p) { return *p; }
static LONGE u64 LER8(const volatile void *p) { return *(const volatile u64 *)p; }
static LONGE u8 GRAVAR(volatile u8 *p, u8 x) { return *p = x; }

static void alocar(void) {
    B(base = VirtualAlloc(0, 1, 0x3000, 4)); V((u64)base & 0xffff); q(base); q(base + 4095); q(base + 4096); V(LER(base + 4095)); V(GRAVAR(base, 7)); V(LER(base + 4096));
    V(VirtualFree(base, 1, 0x8000)); V(VirtualFree(base, 0, 0x8000)); V(LER(base)); V(VirtualFree(base, 0, 0x8000)); q(base);
    /* garante vizinhos livres: o Windows às vezes põe algo dele logo depois */
    u8 *folga = VirtualAlloc(0, 0x100000, 0x2000, 4); VirtualFree(folga, 0, 0x8000);
    base = 0; B(base = VirtualAlloc(folga, 0x25001, 0x2000, 4)); q(base); V(LER(base)); V(GRAVAR(base, 1)); q(base + 0x25000); q(base + 0x26000);
    V(VirtualAlloc(base + 0x1234, 0x1001, 0x1000, 2)); q(base); q(base + 0x1000); q(base + 0x4000); V(LER(base + 0x1fff)); V(GRAVAR(base + 0x1000, 1));
    V(VirtualAlloc(base + 0x1000, 0x3000, 0x1000, 4)); q(base + 0x1000); V(GRAVAR(base + 0x1000, 9)); V(VirtualAlloc(base + 0x1000, 0x1000, 0x1000, 4)); V(LER(base + 0x1000));
    V(VirtualAlloc(base, 0x26000, 0x1000, 4)); V(VirtualAlloc(base, 0x26001, 0x1000, 4)); V(VirtualAlloc(base, 0x30000, 0x1000, 4)); q(base);
    V(VirtualAlloc(base, 0x1000, 0x2000, 4)); V(VirtualAlloc(base + 0x30000, 0x1000, 0x1000, 4)); V(VirtualAlloc(base + 0x10000, 0x1000, 0x3000, 4));
    V(VirtualFree(base + 0x3000, 0x2000, 0x4000)); q(base); q(base + 0x3000); q(base + 0x5000); V(VirtualFree(base + 0x3000, 0x2000, 0x4000)); V(VirtualFree(base + 0x1000, 0, 0x4000)); V(VirtualFree(base + 1, 0, 0x4000)); V(VirtualFree(base, 0x27000, 0x4000));
    V(VirtualFree(base, 0, 0x4000)); q(base); V(VirtualFree(base, 0, 0xc000)); V(VirtualFree(base, 0, 0)); V(VirtualFree(base, 0, 1)); V(VirtualFree(base + 0x1000, 0, 0x8000)); V(VirtualFree(base + 1, 0, 0x8000)); V(VirtualFree(base, 0, 0x8000));
    V(VirtualFree(0, 0, 0x8000)); V(VirtualFree(0, 0, 0x4000)); V(VirtualFree((void *)0x7ffffffff000, 0, 0x8000)); V(VirtualFree((void *)-4096, 0, 0x8000)); V(VirtualFree((void *)0x7fffffff0000, 0x1000, 0x4000));
    base = 0;
    static const u32 T[] = {0, 1, 0x1000, 0x2000, 0x3000, 0x4000, 0x5000, 0x8000, 0x80000, 0x81000, 0x1000000, 0x100000, 0x101000, 0x102000, 0x103000, 0x200000, 0x202000, 0x203000, 0x201000, 0x400000, 0x402000, 0x403000, 0x20001000, 0x20003000, 0x3001, 0x3100, 0x10003000, 0x40003000, 0x80003000, 0x800000, 0x803000, 0x13000, 0x23000, 0x43000};
    for (int i = 0; i < sizeof T / 4; i++) { SetLastError(ERRO_LIMPO); void *p = VirtualAlloc(0, 0x1000, T[i], 4); printf("tipo %x: %d erro %d\n", T[i], p != 0, (int)GetLastError()); if (p) { q(p == 0 ? 0 : (base = p)); base = 0; VirtualFree(p, 0, 0x8000); } }
    for (u32 pr = 0; pr < 0x100; pr++) { SetLastError(ERRO_LIMPO); void *p = VirtualAlloc(0, 0x1000, 0x3000, pr); if (p || GetLastError() != 87) printf("prot %x: %d erro %d\n", pr, p != 0, (int)GetLastError()); if (p) { base = p; q(p); V(LER(p)); V(GRAVAR(p, 0xc3)); base = 0; VirtualFree(p, 0, 0x8000); } }
    static const u32 P[] = {0x101, 0x102, 0x104, 0x108, 0x110, 0x140, 0x201, 0x202, 0x204, 0x220, 0x240, 0x304, 0x401, 0x402, 0x404, 0x440, 0x504, 0x604, 0x804, 0x1004, 0x10004, 0x40000004, 0x40000040, 0x80000004, 0x20000040, 0x100, 0x200, 0x400};
    for (int i = 0; i < sizeof P / 4; i++) for (int t = 0x2000; t < 0x3001; t += 0x1000) { SetLastError(ERRO_LIMPO); void *p = VirtualAlloc(0, 0x1000, t, P[i]); printf("prot %x tipo %x: %d erro %d\n", P[i], t, p != 0, (int)GetLastError()); if (p) { base = p; q(p); base = 0; VirtualFree(p, 0, 0x8000); } }
    V(VirtualAlloc(0, 0, 0x3000, 4)); V(VirtualAlloc(0, -1, 0x3000, 4)); V(VirtualAlloc(0, 1ull << 47, 0x2000, 4)); V(VirtualAlloc(0, 1ull << 46, 0x3000, 4)); V(VirtualAlloc(0, 1ull << 48, 0x2000, 4));
    V(VirtualAlloc((void *)1, 1, 0x3000, 4)); V(VirtualAlloc((void *)0x1000, 1, 0x3000, 4)); V(VirtualAlloc((void *)0xffff, 1, 0x3000, 4)); V(VirtualAlloc((void *)0x7fffffff0000, 0x1000, 0x3000, 4)); V(VirtualAlloc((void *)0x7ffffffe0000, 0x20000, 0x3000, 4)); V(VirtualAlloc((void *)0x800000000000, 0x1000, 0x3000, 4)); V(VirtualAlloc((void *)-65536, 0x1000, 0x3000, 4));
    base = 0; B(base = VirtualAlloc((void *)0x300012345, 0x1000, 0x2000, 4)); V(base); q(base); V(VirtualAlloc(base + 0x10000 - 1, 0x1000, 0x2000, 4)); V(VirtualFree(base, 0, 0x8000)); base = 0;
    { u8 *p = 0; B(p = VirtualAlloc(0, 1ull << 40, 0x2000, 1)); struct regiao r; VirtualQuery(p, &r, sizeof r); V(r.n); V(VirtualFree(p, 0, 0x8000)); }
}
static void proteger(void) {
    u8 *p = base = VirtualAlloc(0, 0x10000, 0x2000, 4); VirtualAlloc(p, 0x8000, 0x1000, 4);
    v = 0; V(VirtualProtect(p, 1, 2, &v)); V(v); q(p); q(p + 0x1000); V(GRAVAR(p, 1)); V(LER(p)); V(VirtualProtect(p + 0xfff, 2, 1, &v)); V(v); q(p); V(LER(p)); V(LER(p + 0x1000));
    v = 9; V(VirtualProtect(p + 0x7000, 0x1001, 2, &v)); V(v); q(p + 0x7000); v = 9; V(VirtualProtect(p + 0x9000, 1, 2, &v)); V(v); v = 9; V(VirtualProtect(p, 0, 2, &v)); V(v); v = 9; V(VirtualProtect(p, 1, 0, &v)); V(v); V(VirtualProtect(p, 1, 3, &v)); V(v); V(VirtualProtect(p, 1, 2, 0)); q(p);
    v = 9; V(VirtualProtect(p, 1, 8, &v)); V(v); V(VirtualProtect(p, 1, 0x80, &v)); V(v); V(VirtualProtect(p, 1, 0x104, &v)); V(v); q(p); V(VirtualProtect(p, 1, 0x204, &v)); V(v); q(p); V(VirtualProtect(p, 1, 0x404, &v)); V(v); q(p); V(VirtualProtect(p, 1, 4, &v)); V(v); V(VirtualProtect(p, 1, 0x40000040, &v)); V(v); q(p); V(VirtualProtect(p, 1, 0x101, &v)); V(v);
    v = 9; V(VirtualProtect(0, 1, 4, &v)); V(v); V(VirtualProtect((void *)0x7fffffff0000, 1, 4, &v)); V(v); V(VirtualProtect((void *)0x800000000000, 1, 4, &v)); V(v); V(VirtualProtect(p, -1, 4, &v)); V(v); V(VirtualProtect(p, 1, 4, (u32 *)16)); V(VirtualProtectEx(EU, p, 1, 0x20, &v)); V(v); V(VirtualProtectEx(0, p, 1, 0x20, &v)); V(VirtualProtectEx((handle)0x1234, p, 1, 0x20, &v));
    /* executar */
    V(VirtualProtect(p, 0x1000, 0x40, &v)); p[0] = 0xb8; p[1] = 42; p[2] = p[3] = p[4] = 0; p[5] = 0xc3; V(FlushInstructionCache(EU, p, 6)); V(FlushInstructionCache(EU, 0, 0)); V(FlushInstructionCache(0, p, 6)); V(FlushInstructionCache(EU, (void *)16, 6)); V(((int (*)(void))p)()); V(VirtualProtect(p, 0x1000, 0x10, &v)); V(((int (*)(void))p)()); V(LER(p)); V(VirtualProtect(p, 0x1000, 4, &v)); V(((int (*)(void))p)());
    V(VirtualFree(p, 0, 0x8000)); base = 0;
}
static void consultar(void) {
    struct regiao r; u8 *p = base = VirtualAlloc(0, 0x4000, 0x3000, 4);
    V(VirtualQuery(p, &r, 47)); V(VirtualQuery(p, &r, 48)); V(VirtualQuery(p, &r, 100)); V(VirtualQuery(p, 0, 48)); V(VirtualQuery(p, (void *)16, 48)); V(VirtualQueryEx(EU, p, &r, 48)); V(VirtualQueryEx(0, p, &r, 48));
    V(VirtualQuery(0, &r, 48)); q(0); V(VirtualQuery((void *)0x7ffffffeffff, &r, 48)); q((void *)0x7ffffffeffff); V(VirtualQuery((void *)0x7fffffff0000, &r, 48)); V(VirtualQuery((void *)0x7fffffffffff, &r, 48)); V(VirtualQuery((void *)0x800000000000, &r, 48)); V(VirtualQuery((void *)-1, &r, 48));
    V(VirtualLock(p, 0x1000)); V(VirtualLock(p, 0x5000)); V(VirtualUnlock(p, 0x1000)); V(VirtualUnlock(p, 0x1000)); V(VirtualLock(p, 0)); V(VirtualLock(0, 1)); V(VirtualUnlock(0, 1));
    /* a própria pilha, do começo ao fim: reservada, guarda e em uso; onde uma acaba e outra começa varia */
    u8 local; VirtualQuery(&local, &r, sizeof r); u8 *dono = r.dono; for (u8 *w = dono; VirtualQuery(w, &r, sizeof r) && r.dono == dono; w += r.n) printf("pilha: original %x estado %x protecao %x tipo %x contem %d\n", r.original, r.estado, r.protecao, r.tipo, &local >= r.inicio && &local < r.inicio + r.n);
    VirtualQuery((void *)consultar, &r, sizeof r); V(r.protecao); V(r.tipo); V(r.original);
    /* reservas do sistema: anda por tudo, só confere se fecha */
    u64 a = 0, n = 0; int certo = 1; while (VirtualQuery((void *)a, &r, sizeof r)) { certo &= (u64)r.inicio == a && r.n && !(r.n & 4095); a += r.n; n++; } V(certo); V(n > 10); V(a >= 0x7fffffff0000 - 0x1000);
}
static void guarda(void) {
    u8 *p = base = VirtualAlloc(0, 0x10000, 0x3000, 0x104); q(p); V(LER(p + 5)); q(p); V(LER(p + 5)); q(p + 0x1000); V(GRAVAR(p + 0x1007, 1)); V(GRAVAR(p + 0x1007, 1)); q(p); V(VirtualProtect(p, 0x3000, 0x102, &v)); V(v); V(GRAVAR(p, 1)); V(GRAVAR(p, 1)); V(((int (*)(void))(p + 0x1000))()); V(((int (*)(void))(p + 0x1000))());
    /* através de funções do sistema: a guarda não vira exceção */
    u8 b[16]; u64 n = 7; V(VirtualProtect(p, 0x10000, 0x104, &v)); V(ReadProcessMemory(EU, p, b, 16, &n)); V(n); q(p); V(LER(p)); V(IsBadReadPtr(p + 0x2000, 1)); V(IsBadReadPtr(p + 0x2000, 1)); V(LER(p + 0x2000));
    V(VirtualProtect(p + 0x4000, 0x2000, 0x140, &v)); V(LER8(p + 0x4ffc)); V(LER8(p + 0x4ffc)); V(LER8(p + 0x4ffc));
}
static void copiar(void) {
    u8 *p = base = VirtualAlloc(0, 0x10000, 0x2000, 4); VirtualAlloc(p, 0x3000, 0x1000, 4); u8 b[0x3000]; u64 n; memset(p, 5, 0x3000); VirtualProtect(p + 0x2000, 1, 2, &v);
#define R(e) do { n = 0x77; V(e); printf("  n %llx\n", (unsigned long long)n); } while (0)
    R(ReadProcessMemory(EU, p, b, 100, &n)); R(ReadProcessMemory(EU, p + 0x2ff0, b, 100, &n)); R(ReadProcessMemory(EU, p + 0x3000, b, 100, &n)); R(ReadProcessMemory(EU, 0, b, 100, &n)); R(ReadProcessMemory(EU, p, b, 0, &n)); R(ReadProcessMemory(EU, 0, b, 0, &n)); R(ReadProcessMemory(EU, p, b, 1, 0)); R(ReadProcessMemory(EU, p, 0, 10, &n)); R(ReadProcessMemory(EU, p, p + 0x2000, 10, &n)); R(ReadProcessMemory(0, p, b, 1, &n)); R(ReadProcessMemory((handle)0x1234, p, b, 1, &n)); R(ReadProcessMemory(EU, (void *)-16, b, 1, &n)); R(ReadProcessMemory(EU, p, b, 1ull << 48, &n));
    R(WriteProcessMemory(EU, p, b, 100, &n)); R(WriteProcessMemory(EU, p + 0x2000, b, 100, &n)); q(p + 0x2000); R(WriteProcessMemory(EU, p + 0x1ff0, b, 100, &n)); R(WriteProcessMemory(EU, p + 0x3000, b, 100, &n)); R(WriteProcessMemory(EU, p, 0, 10, &n)); R(WriteProcessMemory(EU, p, b, 0, &n)); R(WriteProcessMemory(0, p, b, 1, &n)); R(WriteProcessMemory(EU, p, b, 1, 0)); R(WriteProcessMemory(EU, 0, b, 1, &n));
    VirtualProtect(p, 0x1000, 0x20, &v); b[0] = 0x99; R(WriteProcessMemory(EU, p, b, 10, &n)); V(LER(p)); q(p); VirtualProtect(p, 0x1000, 1, &v); R(WriteProcessMemory(EU, p, b, 10, &n)); R(ReadProcessMemory(EU, p, b, 10, &n)); VirtualProtect(p, 0x1000, 0x10, &v); R(ReadProcessMemory(EU, p, b, 10, &n)); R(WriteProcessMemory(EU, p, b, 10, &n));
    { u8 *f = (u8 *)copiar; R(WriteProcessMemory(EU, f, f, 4, &n)); struct regiao r; VirtualQuery(f, &r, sizeof r); V(r.protecao); }
}
static void maus(void) {
    u8 *p = base = VirtualAlloc(0, 0x10000, 0x2000, 4); VirtualAlloc(p, 0x3000, 0x1000, 4); VirtualProtect(p + 0x1000, 0x1000, 2, &v); VirtualProtect(p + 0x2000, 0x1000, 1, &v); memset(p, 'a', 0x1000);
    V(IsBadReadPtr(p, 0x2000)); V(IsBadReadPtr(p, 0x2001)); V(IsBadReadPtr(p + 0x3000, 1)); V(IsBadReadPtr(p + 0x3000, 0)); V(IsBadReadPtr(0, 0)); V(IsBadReadPtr(0, 1)); V(IsBadReadPtr(p, -1)); V(IsBadReadPtr((void *)-1, 1)); V(IsBadReadPtr((void *)-1, 2));
    V(IsBadWritePtr(p, 0x1000)); V(IsBadWritePtr(p, 0x1001)); V(IsBadWritePtr(p + 0x1000, 0)); V(IsBadWritePtr(0, 1)); V(LER(p)); V(IsBadCodePtr(p)); V(IsBadCodePtr(p + 0x2000)); V(IsBadCodePtr(0)); V(IsBadCodePtr((void *)maus));
    V(IsBadStringPtrA((char *)p, 5000)); V(IsBadStringPtrA((char *)p, 100000)); V(IsBadStringPtrA((char *)p + 0x2000, 1)); V(IsBadStringPtrA((char *)p + 0x2000, 0)); V(IsBadStringPtrA("abc", -1)); V(IsBadStringPtrA(0, 1)); V(IsBadStringPtrW((u16 *)(p + 0x1ffe), 1)); V(IsBadStringPtrW((u16 *)p, 100)); V(IsBadStringPtrW((u16 *)p, 5000)); V(IsBadStringPtrW(0, 0));
}
static void info(void) {
    struct memoria m; memset(&m, 0xff, sizeof m); m.n = 64; V(GlobalMemoryStatusEx(&m)); V(m.n); V(m.uso <= 100); V(m.total > m.livre && m.livre); V(m.total_pagina >= m.livre_pagina && m.livre_pagina); V(m.total_virtual); V(m.livre_virtual < m.total_virtual); V(m.estendido); V(m.uso == (m.total - m.livre) * 100 / m.total);
    m.n = 63; V(GlobalMemoryStatusEx(&m)); m.n = 65; V(GlobalMemoryStatusEx(&m)); m.n = 0; V(GlobalMemoryStatusEx(&m)); V(GlobalMemoryStatusEx(0)); V(GetLargePageMinimum());
    u8 a[48], b[48]; GetSystemInfo(a); GetNativeSystemInfo(b); V(memcmp(a, b, 48)); u64 kb = 0; V(GetPhysicallyInstalledSystemMemory(&kb)); m.n = 64; GlobalMemoryStatusEx(&m); V(kb * 1024 >= m.total); V(GetPhysicallyInstalledSystemMemory(0));
}
int main(int c, char **a) {
    static char fora[1 << 16]; setvbuf(stdout, fora, c > 2 ? _IONBF : _IOFBF, sizeof fora);
    static const struct { const char *nome; void (*f)(void); } M[] = {{"alocar", alocar}, {"proteger", proteger}, {"consultar", consultar}, {"guarda", guarda}, {"copiar", copiar}, {"maus", maus}, {"info", info}};
    for (int i = 0; i < 7; i++) if (c > 1 && !strcmp(a[1], M[i].nome)) M[i].f();
    puts("fim"); return 0;
}
