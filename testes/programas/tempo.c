/* Datas, fusos e relógios. Os textos dos nomes não são comparados: no Windows vêm traduzidos. */
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
typedef unsigned char u8; typedef unsigned short u16; typedef unsigned u32; typedef unsigned long long u64; typedef long long i64;
typedef struct { u16 v[8]; } ST;
typedef struct { int dif; u16 n[32]; ST p; int dp; u16 nv[32]; ST ve; int dv; } TZ;
typedef struct { TZ t; u16 chave[128]; u8 sem; } DTZ;
#define API __declspec(dllimport)
API u32 GetLastError(void); API void SetLastError(u32); API int FileTimeToSystemTime(const u64 *, ST *); API int SystemTimeToFileTime(const ST *, u64 *);
API int FileTimeToLocalFileTime(const u64 *, u64 *); API int LocalFileTimeToFileTime(const u64 *, u64 *); API int CompareFileTime(const u64 *, const u64 *);
API int FileTimeToDosDateTime(const u64 *, u16 *, u16 *); API int DosDateTimeToFileTime(u16, u16, u64 *);
API int SystemTimeToTzSpecificLocalTime(const TZ *, const ST *, ST *); API int TzSpecificLocalTimeToSystemTime(const TZ *, const ST *, ST *);
API int SystemTimeToTzSpecificLocalTimeEx(const DTZ *, const ST *, ST *); API int TzSpecificLocalTimeToSystemTimeEx(const DTZ *, const ST *, ST *);
API u32 GetTimeZoneInformation(TZ *); API u32 GetDynamicTimeZoneInformation(DTZ *); API int GetTimeZoneInformationForYear(u16, DTZ *, TZ *);
API void GetSystemTime(ST *); API void GetLocalTime(ST *); API void GetSystemTimeAsFileTime(u64 *); API void GetSystemTimePreciseAsFileTime(u64 *);
API int SetSystemTime(const ST *); API int SetLocalTime(const ST *); API int GetSystemTimeAdjustment(u32 *, u32 *, int *); API int QueryUnbiasedInterruptTime(u64 *);
API int QueryPerformanceCounter(u64 *); API int QueryPerformanceFrequency(u64 *); API u32 GetTickCount(void); API u64 GetTickCount64(void); API void Sleep(u32);
API void *GetCurrentProcess(void); API void *GetCurrentThread(void); API int GetProcessTimes(void *, u64 *, u64 *, u64 *, u64 *); API int GetThreadTimes(void *, u64 *, u64 *, u64 *, u64 *);
#define TODOS(v) (int)(sizeof(v) / sizeof *(v))
#define V(x) do { SetLastError(0xabcd); i64 r_ = (i64)(x); u32 e_ = GetLastError(); printf("%s = %lld", #x, r_); if (e_ != 0xabcd) printf(" e%u", e_); printf("\n"); } while (0)
static const char *chaves[] = {
#include "fusos.h"
};
static u64 h; static void soma(const void *p, int n) { for (const u8 *b = p; n--; b++) h = (h ^ *b) * 0x100000001b3ull; }
static void st(const char *n, const ST *s) { printf("%s", n); for (int i = 0; i < 8; i++) printf(" %d", s->v[i]); }
static ST mk(int a, int m, int s, int d, int H, int M, int S, int ms) { ST r = {{(u16)a, (u16)m, (u16)s, (u16)d, (u16)H, (u16)M, (u16)S, (u16)ms}}; return r; }
static ST cheio(void) { ST r; memset(&r, 0x77, sizeof r); return r; }
#define DIA 864000000000ll

static void datas(void) {
    int ano = 0; h = 0;
    for (u64 d = 0; d < 183000; d++) { u64 t = d * DIA + d * 977777777ull % DIA, v = 0; ST s; int r = FileTimeToSystemTime(&t, &s); if (s.v[0] != ano) { if (ano) printf("%d %llx\n", ano, h); ano = s.v[0]; h = 0; } r += 2 * SystemTimeToFileTime(&s, &v); soma(&s, 16); soma(&v, 8); soma(&r, 4); }
    static const u64 x[] = {0, 1, 9999, 10000, DIA - 1, DIA, 0x7fffffffffffffff, 0x7ffffffffffffffe, 0x8000000000000000, 0xffffffffffffffff, 0x7fff35f4f06c58f0, 0x7fff35f4f06c7fff, 0x7fff35f4f06c8000, 0x7fff000000000000, 0x7fffffff00000000};
    for (int i = 0; i < TODOS(x); i++) { ST s = cheio(); u64 v = 7; SetLastError(0xabcd); int r = FileTimeToSystemTime(&x[i], &s); u32 e = GetLastError(); printf("%llx: %d e%x", x[i], r, e); st("", &s); r = SystemTimeToFileTime(&s, &v); printf(" volta %d %llx\n", r, v); }
    static const int g[][8] = {{1600, 12, 0, 31, 0, 0, 0, 0}, {1601, 1, 0, 1, 0, 0, 0, 0}, {30827, 12, 0, 31, 23, 59, 59, 999}, {30828, 1, 0, 1, 0, 0, 0, 0}, {30828, 9, 0, 14, 2, 48, 5, 477}, {30828, 9, 0, 14, 2, 48, 5, 478}, {30829, 1, 0, 1, 0, 0, 0, 0}, {65535, 1, 0, 1, 0, 0, 0, 0}, {2000, 0, 0, 1, 0, 0, 0, 0}, {2000, 13, 0, 1, 0, 0, 0, 0}, {2000, 2, 0, 29, 0, 0, 0, 0}, {2000, 2, 0, 30, 0, 0, 0, 0}, {1900, 2, 0, 29, 0, 0, 0, 0}, {2001, 2, 9, 28, 0, 0, 0, 0}, {2001, 4, 99, 31, 0, 0, 0, 0}, {2001, 4, 0, 0, 0, 0, 0, 0}, {2001, 4, 0, 1, 24, 0, 0, 0}, {2001, 4, 0, 1, 23, 60, 0, 0}, {2001, 4, 0, 1, 23, 59, 60, 0}, {2001, 4, 0, 1, 23, 59, 59, 1000}, {2001, 4, 65535, 1, 1, 1, 1, 1}, {0, 0, 0, 0, 0, 0, 0, 0}};
    for (int i = 0; i < TODOS(g); i++) { ST s; for (int j = 0; j < 8; j++) s.v[j] = (u16)g[i][j]; u64 v = 7; SetLastError(0xabcd); int r = SystemTimeToFileTime(&s, &v); printf("para %d-%d-%d: %d e%x %llx\n", g[i][0], g[i][1], g[i][3], r, GetLastError(), v); }
    static const u64 c[] = {0, 1, 0xffffffff, 0x100000000, 0x7fffffffffffffff, 0x8000000000000000, 0xffffffffffffffff};
    for (int i = 0; i < 7; i++) { for (int j = 0; j < 7; j++) printf(" %d", CompareFileTime(&c[i], &c[j])); printf("\n"); }
}
static void dos(void) {
    for (int a = 0; a < 128; a++) { h = 0; int certos = 0; for (int m = 0; m < 16; m++) for (int d = 0; d < 32; d++) { u16 dt = (u16)(a << 9 | m << 5 | d), hr = (u16)((a * 7 + m * 531 + d * 2221) & 0xffff), D = 7, H = 7; u64 t = 5; SetLastError(0xabcd); int r = DosDateTimeToFileTime(dt, hr, &t); u32 e = GetLastError(); certos += r; soma(&r, 4); soma(&e, 4); soma(&t, 8); if (r) { u32 k = (u32)(d * 1234567 % 25000000); t += k; r = FileTimeToDosDateTime(&t, &D, &H); soma(&r, 4); soma(&D, 2); soma(&H, 2); } } printf("%d %d %llx\n", 1980 + a, certos, h); }
    static const u16 hs[] = {0, 1, 29, 30, 31, 0x1e, 0x780, 0x760, 0xb800, 0xbf7d, 0xc000, 0xffff, 0xbf7e}; for (int i = 0; i < TODOS(hs); i++) { u64 t = 5; SetLastError(0xabcd); int r = DosDateTimeToFileTime(0x21, hs[i], &t); printf("hora %x: %d e%x %llx\n", hs[i], r, GetLastError(), t); }
    u64 b; ST s = mk(1980, 1, 0, 1, 0, 0, 0, 0), f = mk(2107, 12, 0, 31, 23, 59, 58, 0); SystemTimeToFileTime(&s, &b); u64 z; SystemTimeToFileTime(&f, &z);
    const u64 x[] = {0, b - 1, b - 10000000, b - 20000000, b - 19999999, b, b + 1, b + 9999999, b + 10000000, b + 10000001, b + 19999999, b + 20000000, b + 20000001, z - 1, z, z + 1, z + 10000000, z + 19999999, z + 20000000, 0x7fffffffffffffff, 0x8000000000000000, 0xffffffffffffffff};
    for (int i = 0; i < TODOS(x); i++) { u16 D = 7, H = 7; SetLastError(0xabcd); int r = FileTimeToDosDateTime(&x[i], &D, &H); printf("dos %llx: %d e%x %x %x\n", x[i], r, GetLastError(), D, H); }
}
static void por(DTZ *d, const char *c) { memset(d, 0, sizeof *d); for (int i = 0; c[i]; i++) d->chave[i] = (u8)c[i]; }
static void regra(const TZ *t) { printf(" %d %d %d", t->dif, t->dp, t->dv); st(" |", &t->p); st(" |", &t->ve); printf(" nomes %d %d\n", t->n[0] != 0, t->nv[0] != 0); }
/* as regras de cada ano; só mostra quando mudam */
static void anos(void) {
    for (int k = 0; k < TODOS(chaves); k++) { DTZ d; por(&d, chaves[k]); TZ antes; memset(&antes, 1, sizeof antes); printf("%s\n", chaves[k]); for (int a = 1995; a < 2045; a++) { TZ t; memset(&t, 0, sizeof t); int r = GetTimeZoneInformationForYear((u16)a, &d, &t); t.dif += r ? 0 : 99999; TZ c = t; memset(c.n, 0, 64); memset(c.nv, 0, 64); if (memcmp(&c, &antes, sizeof c)) { printf("%d %d", a, r); regra(&t); } antes = c; } }
    static const char *m[] = {"", "Nao existe", "utc", "UTC ", "e. south america standard time", "UTC\\", "America/Sao_Paulo"}; static const int as[] = {0, 1, 1600, 1601, 2020, 30827, 30828, 32767, 32768, 64536, 64537, 65535};
    for (int i = 0; i < TODOS(m); i++) { DTZ d; por(&d, m[i]); d.t.dif = 77; d.t.dp = 3; d.t.dv = -9; d.t.p = mk(0, 3, 0, 2, 2, 0, 0, 0); d.t.ve = mk(0, 9, 0, 2, 2, 0, 0, 0); for (int j = 0; j < TODOS(as); j++) { for (int s = 0; s < 2; s++) { d.sem = (u8)s; TZ t; memset(&t, 0, sizeof t); SetLastError(0xabcd); int r = GetTimeZoneInformationForYear((u16)as[j], &d, &t); printf("'%s' %d sem %d: %d e%x", m[i], as[j], s, r, GetLastError()); regra(&t); } } }
    DTZ d; por(&d, "Pacific Standard Time"); for (int s = 0; s < 3; s++) { d.sem = (u8)s; for (int a = 2004; a < 2010; a += 2) { TZ t; int r = GetTimeZoneInformationForYear((u16)a, &d, &t); printf("sem %d %d %d", s, a, r); regra(&t); } }
}
/* conversões de cada fuso, de hora em hora, em volta das mudanças e pelos séculos */
static void conv(const DTZ *d, const TZ *z, u64 t) { ST s, l = cheio(), v = cheio(); FileTimeToSystemTime(&t, &s); int r = d ? SystemTimeToTzSpecificLocalTimeEx(d, &s, &l) : SystemTimeToTzSpecificLocalTime(z, &s, &l); r += 2 * (d ? TzSpecificLocalTimeToSystemTimeEx(d, &s, &v) : TzSpecificLocalTimeToSystemTime(z, &s, &v)); soma(&r, 4); soma(&l, 16); soma(&v, 16); }
static void fusos(int parte) {
    ST s = mk(2003, 1, 0, 1, 0, 0, 0, 0); u64 b; SystemTimeToFileTime(&s, &b);
    for (int k = parte; k < TODOS(chaves); k += 6) { DTZ d; por(&d, chaves[k]); GetTimeZoneInformationForYear(2020, &d, &d.t); printf("%s", chaves[k]); h = 0; for (int i = 0; i < 25 * 8766 / 2; i++) { conv(&d, 0, b + i * (DIA / 12) + i % 60 * 600000000ull); if (i % 21915 == 21914) { printf(" %llx", h); h = 0; } } for (int i = 0; i < 183000; i += 4) conv(&d, 0, i * DIA + i * 977777777ull % DIA); printf(" %llx", h); h = 0; for (int i = 0; i < 183000; i += 9) conv(0, &d.t, i * DIA + i * 977777777ull % DIA); printf(" %llx\n", h); }
}
/* minuto a minuto em volta de uma mudança, com regras inventadas */
static void bordas(void) {
    static const struct { int dif, dp, dv, p[8], v[8]; } R[] = {
        {180, 0, -60, {0, 2, 0, 3, 0, 0, 0, 0}, {0, 10, 0, 3, 0, 0, 0, 0}}, {-60, 0, -60, {0, 10, 0, 5, 3, 0, 0, 0}, {0, 3, 0, 5, 2, 0, 0, 0}}, {0, 30, -30, {0, 10, 0, 5, 3, 0, 0, 0}, {0, 3, 0, 5, 2, 0, 0, 0}},
        {60, 0, 0, {0, 0, 0, 0, 0, 0, 0, 0}, {0, 0, 0, 0, 0, 0, 0, 0}}, {60, 15, -45, {0, 0, 0, 0, 0, 0, 0, 0}, {0, 0, 0, 0, 0, 0, 0, 0}}, {60, 0, -60, {0, 10, 0, 5, 3, 0, 0, 0}, {0, 0, 0, 0, 0, 0, 0, 0}}, {60, 0, -60, {0, 0, 0, 0, 0, 0, 0, 0}, {0, 3, 0, 5, 3, 0, 0, 0}},
        {60, 0, -60, {2021, 10, 0, 5, 3, 0, 0, 0}, {2021, 3, 0, 5, 3, 0, 0, 0}}, {60, 0, -60, {2021, 10, 0, 5, 3, 0, 0, 0}, {0, 3, 0, 5, 3, 0, 0, 0}}, {60, 0, -60, {0, 13, 0, 5, 3, 0, 0, 0}, {0, 3, 0, 5, 3, 0, 0, 0}}, {60, 0, -60, {0, 10, 7, 5, 3, 0, 0, 0}, {0, 3, 0, 5, 3, 0, 0, 0}}, {60, 0, -60, {0, 10, 0, 6, 3, 0, 0, 0}, {0, 3, 0, 5, 3, 0, 0, 0}}, {60, 0, -60, {0, 10, 0, 0, 3, 0, 0, 0}, {0, 3, 0, 5, 3, 0, 0, 0}}, {60, 0, -60, {0, 10, 0, 5, 24, 0, 0, 0}, {0, 3, 0, 5, 3, 0, 0, 0}},
        {60, 0, -60, {0, 3, 0, 5, 3, 0, 0, 0}, {0, 3, 0, 5, 3, 0, 0, 0}}, {60, 0, -60, {0, 8, 7, 1, 3, 0, 0, 0}, {0, 3, 8, 1, 3, 0, 0, 0}}, {60, 0, -60, {0, 8, 0, 1, 3, 0, 0, 0}, {0, 3, 100, 1, 3, 0, 0, 0}}, {60, 0, -60, {2021, 2, 0, 30, 3, 0, 0, 0}, {0, 3, 1, 1, 3, 0, 0, 0}}, {60, 0, -60, {2021, 8, 0, 9, 3, 0, 0, 0}, {40000, 3, 1, 1, 3, 0, 0, 0}}, {60, 0, -60, {0, 1, 1, 1, 0, 0, 0, 0}, {0, 12, 0, 5, 23, 59, 59, 999}}, {900, 0, -60, {0, 10, 0, 5, 3, 0, 0, 0}, {0, 1, 5, 1, 0, 0, 0, 0}}, {-840, 0, -60, {0, 1, 5, 1, 0, 0, 0, 0}, {0, 7, 5, 1, 0, 0, 0, 0}}, {100000, 0, 0, {0, 0, 0, 0, 0, 0, 0, 0}, {0, 0, 0, 0, 0, 0, 0, 0}}, {-100000, 5, 0, {0, 0, 0, 0, 0, 0, 0, 0}, {0, 0, 0, 0, 0, 0, 0, 0}}, {0, 0, 60, {0, 10, 0, 5, 3, 0, 0, 0}, {0, 3, 0, 5, 2, 0, 0, 0}},
    };
    ST i0 = mk(2020, 12, 0, 20, 0, 0, 0, 0); u64 b; SystemTimeToFileTime(&i0, &b);
    for (int k = 0; k < TODOS(R); k++) { TZ z; memset(&z, 0, sizeof z); z.dif = R[k].dif; z.dp = R[k].dp; z.dv = R[k].dv; for (int j = 0; j < 8; j++) { z.p.v[j] = (u16)R[k].p[j]; z.ve.v[j] = (u16)R[k].v[j]; }
        printf("regra %d\n", k); i64 antes[2] = {-1, -1}; int ra[2] = {9, 9};
        for (int m = 0; m < 400 * 1440; m += 5) for (int q = 0; q < 2; q++) { u64 t = b + m * 600000000ull, x = 0; ST s, r = cheio(); FileTimeToSystemTime(&t, &s); SetLastError(0xabcd); int c = q ? TzSpecificLocalTimeToSystemTime(&z, &s, &r) : SystemTimeToTzSpecificLocalTime(&z, &s, &r); u32 e = GetLastError(); if (c) SystemTimeToFileTime(&r, &x); i64 dif = c ? (i64)(x - t) / 600000000 : e; if (dif != antes[q] || c != ra[q]) { printf(" %s %d-%d %d:%d: %d %lld\n", q ? "utc" : "local", s.v[1], s.v[3], s.v[4], s.v[5], c, dif); antes[q] = dif; ra[q] = c; } } }
    TZ z; memset(&z, 0, sizeof z); z.dif = 180; static const int g[][8] = {{1601, 1, 0, 1, 0, 0, 0, 0}, {1601, 1, 3, 1, 2, 59, 59, 999}, {1601, 1, 0, 1, 3, 0, 0, 5}, {30827, 12, 0, 31, 23, 59, 59, 999}, {30828, 1, 0, 1, 1, 0, 0, 0}, {1600, 1, 0, 1, 1, 0, 0, 0}, {2001, 2, 0, 29, 1, 0, 0, 0}, {2001, 2, 0, 28, 25, 0, 0, 0}, {2001, 13, 0, 28, 5, 0, 0, 0}, {2001, 3, 99, 28, 5, 0, 0, 7}};
    for (int s = 0; s < 2; s++, z.dif = -180) for (int i = 0; i < TODOS(g); i++) { ST a, r = cheio(); for (int j = 0; j < 8; j++) a.v[j] = (u16)g[i][j]; SetLastError(0xabcd); int c = SystemTimeToTzSpecificLocalTime(&z, &a, &r); printf("%d %d-%d %d: %d e%x", z.dif, a.v[0], a.v[1], a.v[4], c, GetLastError()); st("", &r); r = cheio(); SetLastError(0xabcd); c = TzSpecificLocalTimeToSystemTime(&z, &a, &r); printf(" / %d e%x", c, GetLastError()); st("", &r); printf("\n"); }
    DTZ d; ST a = mk(2010, 1, 0, 5, 12, 0, 0, 0), r; por(&d, "Nao existe"); d.t.dif = 60; r = cheio(); V(SystemTimeToTzSpecificLocalTimeEx(&d, &a, &r)); st("", &r); printf("\n"); por(&d, ""); d.t.dif = 60; r = cheio(); V(SystemTimeToTzSpecificLocalTimeEx(&d, &a, &r)); st("", &r); printf("\n"); por(&d, "E. South America Standard Time"); for (int q = 0; q < 2; q++) { d.sem = (u8)q; r = cheio(); V(SystemTimeToTzSpecificLocalTimeEx(&d, &a, &r)); st("", &r); printf("\n"); r = cheio(); V(TzSpecificLocalTimeToSystemTimeEx(&d, &a, &r)); st("", &r); printf("\n"); }
}
/* o fuso da máquina */
static void local(void) {
    TZ t; DTZ d; memset(&t, 0, sizeof t); memset(&d, 0, sizeof d); V(GetTimeZoneInformation(&t)); regra(&t); V(GetDynamicTimeZoneInformation(&d)); regra(&d.t); printf("sem %d chave ", d.sem); for (int i = 0; d.chave[i]; i++) printf("%c", d.chave[i]); printf("\n");
    h = 0; for (int i = 0; i < 183000; i++) { u64 x = i * DIA + i * 977777777ull % DIA, a = 0, b = 0; ST s, r[4]; FileTimeToSystemTime(&x, &s); memset(r, 0, sizeof r); int c = FileTimeToLocalFileTime(&x, &a) + 2 * LocalFileTimeToFileTime(&x, &b) + 4 * SystemTimeToTzSpecificLocalTime(0, &s, r) + 8 * TzSpecificLocalTimeToSystemTime(0, &s, r + 1) + 16 * SystemTimeToTzSpecificLocalTimeEx(0, &s, r + 2) + 32 * TzSpecificLocalTimeToSystemTimeEx(0, &s, r + 3); soma(&c, 4); soma(&a, 8); soma(&b, 8); soma(r, sizeof r); if (i % 3650 == 3649) { printf("%d %llx\n", s.v[0], h); h = 0; } }
    static const int ys[] = {1990, 2005, 2010, 2016, 2019, 2026}; for (int i = 0; i < TODOS(ys); i++) { ST s = mk(ys[i], 1, 0, 10, 12, 0, 0, 0), r[4]; SystemTimeToTzSpecificLocalTime(0, &s, r); TzSpecificLocalTimeToSystemTime(0, &s, r + 1); SystemTimeToTzSpecificLocalTimeEx(0, &s, r + 2); TzSpecificLocalTimeToSystemTimeEx(0, &s, r + 3); printf("%d: %d %d %d %d\n", ys[i], r[0].v[4], r[1].v[4], r[2].v[4], r[3].v[4]); }
    for (int i = 0; i < 6; i++) { TZ z = t; if (i == 1) z.n[0] = 0; if (i == 2) z.nv[3]++; if (i == 3) z.dif++; if (i == 4) z.dp = 1; if (i == 5) z.ve.v[4] = 1; ST s = mk(2010, 1, 0, 5, 12, 0, 0, 0), r = cheio(), u = cheio(); SystemTimeToTzSpecificLocalTime(&z, &s, &r); TzSpecificLocalTimeToSystemTime(&z, &s, &u); printf("igual ao daqui %d: %d:%d %d:%d\n", i, r.v[4], r.v[5], u.v[4], u.v[5]); }
    for (int i = 0; i < 6; i++) { u64 x = i < 3 ? i * DIA / 2 : 0x7fff35f4f06c58f0 - (6 - i) * DIA * 200; ST s, r[4]; memset(r, 0, sizeof r); FileTimeToSystemTime(&x, &s); int c = SystemTimeToTzSpecificLocalTime(0, &s, r) + 2 * TzSpecificLocalTimeToSystemTime(0, &s, r + 1) + 4 * SystemTimeToTzSpecificLocalTimeEx(&d, &s, r + 2) + 8 * TzSpecificLocalTimeToSystemTimeEx(&d, &s, r + 3); printf("limite %d %d\n", s.v[0], c); }
    static const u64 x[] = {0, 1, 107999999999ull, 108000000000ull, 0x7fffffffffffffff, 0x7ffffff000000000, 0x8000000000000000, 0xffffffffffffffff}; for (int i = 0; i < TODOS(x); i++) { u64 v = 7; SetLastError(0xabcd); int r = FileTimeToLocalFileTime(&x[i], &v); printf("%llx: %d e%x %llx", x[i], r, GetLastError(), v); v = 7; SetLastError(0xabcd); r = LocalFileTimeToFileTime(&x[i], &v); printf(" / %d e%x %llx\n", r, GetLastError(), v); }
    ST s, l; u64 a, b, f, g; GetSystemTime(&s); GetLocalTime(&l); GetSystemTimeAsFileTime(&f); GetSystemTimePreciseAsFileTime(&g); SystemTimeToFileTime(&s, &a); SystemTimeToFileTime(&l, &b); printf("local %lld min; sistema %d preciso %d\n", ((i64)(b - a) + 50000000) / 600000000, f - a < 10000000, g - f < 10000000);
    ST m = mk(2001, 13, 0, 1, 0, 0, 0, 0); V(SetSystemTime(&m)); V(SetLocalTime(&m));
    u32 aj = 0, in = 0; int q = 9; V(GetSystemTimeAdjustment(&aj, &in, &q)); printf("%d %u %d\n", aj > in - in / 100 && aj < in + in / 100, in, q == 0 || q == 1); u64 fr = 0; V(QueryPerformanceFrequency(&fr)); printf("%llu\n", fr);
    u64 p0, p1, u0, u1, t0 = GetTickCount64(); u32 k0 = GetTickCount(); QueryPerformanceCounter(&p0); QueryUnbiasedInterruptTime(&u0); Sleep(200); QueryPerformanceCounter(&p1); QueryUnbiasedInterruptTime(&u1); u64 t1 = GetTickCount64(); printf("dormir: %d %d %d; contador e tique concordam %d\n", p1 - p0 > 1800000 && p1 - p0 < 9000000, u1 - u0 > 1700000 && u1 - u0 < 9000000, t1 - t0 > 170 && t1 - t0 < 900, (u32)t0 - k0 < 100 || k0 - (u32)t0 < 100); printf("ligado há mais que o contador: %d\n", (i64)(t1 - p1 / 10000) < 5000 && (i64)(t1 - p1 / 10000) > -5000);
    u64 w[4] = {7, 7, 7, 7}; for (volatile int i = 0; i < 200000000; i++) {} V(GetProcessTimes(GetCurrentProcess(), w, w + 1, w + 2, w + 3)); GetSystemTimeAsFileTime(&f); printf("criado %d fim %llu usou %d %d\n", f - w[0] < 100 * DIA / 864, w[1], w[3] > 100000, w[2] < 100000000); u64 y[4] = {7, 7, 7, 7}; V(GetThreadTimes(GetCurrentThread(), y, y + 1, y + 2, y + 3)); printf("%d fim %llu usou %d\n", y[0] >= w[0] && y[0] - w[0] < 100000000, y[1], y[3] > 100000); V(GetProcessTimes((void *)4, w, w + 1, w + 2, w + 3));
}
/* tempos de threads e processos que terminaram */
typedef struct { u32 cb; void *r[3]; u32 x[8]; u16 a, b; void *c, *e[3]; } SI; typedef struct { void *p, *t; u32 pid, tid; } PI;
API int CreateProcessA(const char *, char *, void *, void *, int, u32, void *, const char *, SI *, PI *); API void *CreateThread(void *, u64, u32 (*)(void *), void *, u32, u32 *); API u32 WaitForSingleObject(void *, u32); API int CloseHandle(void *);
API int GetSystemTimes(u64 *, u64 *, u64 *); API int QueryProcessCycleTime(void *, u64 *); API int QueryThreadCycleTime(void *, u64 *);
static u32 gastar(void *p) { (void)p; for (volatile int i = 0; i < 300000000; i++) {} return 5; }
static void ver(const char *n, u64 antes, const u64 *w) { u64 a; GetSystemTimeAsFileTime(&a); printf("%s: criado %d fim %d usou %d\n", n, w[0] + 1000000 > antes && w[0] < a + 1000000, w[1] ? w[1] >= w[0] && w[1] <= a + 1000000 : -1, w[2] + w[3] > 300000); }
static void fins(char *eu) {
    u64 antes, w[4], v[4], c = 0, d = 0; GetSystemTimeAsFileTime(&antes); void *t = CreateThread(0, 0, gastar, 0, 0, 0); Sleep(20); V(GetThreadTimes(t, v, v + 1, v + 2, v + 3)); printf("ainda %d\n", v[1] == 0); WaitForSingleObject(t, 0xffffffff); V(GetThreadTimes(t, w, w + 1, w + 2, w + 3)); ver("thread", antes, w); printf("mesma criação %d\n", v[0] == w[0]); V(QueryThreadCycleTime(t, &c)); printf("%d\n", c > 1000000); CloseHandle(t);
    V(QueryThreadCycleTime(GetCurrentThread(), &c)); gastar(0); QueryThreadCycleTime(GetCurrentThread(), &d); printf("%d\n", d > c + 1000000); V(QueryProcessCycleTime(GetCurrentProcess(), &d)); printf("%d\n", d > c);
    char linha[600]; snprintf(linha, 600, "\"%s\" gastar", eu); SI si; PI pi; memset(&si, 0, sizeof si); si.cb = 104; GetSystemTimeAsFileTime(&antes); printf("abriu %d\n", CreateProcessA(0, linha, 0, 0, 0, 0, 0, 0, &si, &pi)); V(GetProcessTimes(pi.p, v, v + 1, v + 2, v + 3)); WaitForSingleObject(pi.p, 0xffffffff); V(GetProcessTimes(pi.p, w, w + 1, w + 2, w + 3)); ver("processo", antes, w); printf("mesma criação %d\n", v[0] == w[0]); V(GetThreadTimes(pi.t, w, w + 1, w + 2, w + 3)); ver("principal", antes, w); V(QueryProcessCycleTime(pi.p, &c)); printf("%d\n", c > 1000000);
    V(GetProcessTimes(pi.t, w, w + 1, w + 2, w + 3)); V(GetThreadTimes(pi.p, w, w + 1, w + 2, w + 3)); V(GetThreadTimes((void *)4, w, w + 1, w + 2, w + 3)); V(GetSystemTimes(w, w + 1, w + 2)); printf("%d %d\n", w[1] >= w[0], w[2] > 0); V(GetSystemTimes(0, 0, w)); V(QueryProcessCycleTime((void *)4, &c));
}
int main(int argc, char **argv) {
    static char fora[1 << 16]; setvbuf(stdout, fora, _IOFBF, sizeof fora); if (argc < 2) return 2; char *m = argv[1];
    if (!strcmp(m, "datas")) datas(); if (!strcmp(m, "dos")) dos(); if (!strcmp(m, "anos")) anos(); if (!strcmp(m, "fusos")) fusos(argv[2][0] - '0'); if (!strcmp(m, "bordas")) bordas(); if (!strcmp(m, "local")) local(); if (!strcmp(m, "gastar")) return gastar(0); if (!strcmp(m, "fins")) fins(argv[0]);
    printf("fim\n"); return 0;
}
