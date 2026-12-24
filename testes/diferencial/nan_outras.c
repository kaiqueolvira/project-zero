// NaN nas funções matemáticas com inteiros, ponteiros ou três argumentos.
#include <stdio.h>
#include <string.h>
#include <windows.h>
typedef unsigned long long U; typedef double D; typedef float F;
static const UINT xs[] = {0x7f800001,0xff800001,0x7fa00009,0xffbfffff,0x7fc00009,0xffc00009,0xffc00000,0x3f800000,0,0xc0400000,0x7f800000,0xff800000};
static int nan_(UINT x) { return (x & 0x7fffffff) > 0x7f800000; }
static F f(UINT x) { F r; memcpy(&r, &x, 4); return r; }
static D d(UINT x) { U u = (U)(x >> 31) << 63; UINT e = x >> 23 & 0xff; if (e == 0xff) u |= 0x7ffULL << 52; else if (e) u |= (U)(e + 896) << 52; u |= (U)(x & 0x7fffff) << 29; D r; memcpy(&r, &u, 8); return r; }
static HMODULE m; static void (*limpa)(void); static UINT (*st)(void); static int *(*en)(void);
static void sai(const char *n, UINT x, UINT y, UINT z, void *r, int t, void *r2, int t2) { UINT s = st() & 0x1c; int e = *en(); U a = 0, b = 0; memcpy(&a, r, t); if (r2) memcpy(&b, r2, t2); printf("%s %x %x %x = %llx %llx errno %d avisos %x\n", n, x, y, z, a, b, e, s); }
#define P(T, n) T = (void *)GetProcAddress(m, n); if (!p) printf("%s falta\n", n); else
#define ZERA limpa(); *en() = 0
#define X for (int i = 0; i < 12; i++)
#define Y for (int j = 0; j < 12; j++)
#define Z for (int k = 0; k < 12; k++)
int main(int c, char **v) { m = LoadLibraryA(v[1]); limpa = (void *)GetProcAddress(m, "_clearfp"); st = (void *)GetProcAddress(m, "_statusfp"); en = (void *)GetProcAddress(m, "_errno");
  const char *ns[] = {"scalbn", "ldexp", "scalbln", "_scalb"}, *nd[] = {"_j0","_j1","_y0","_y1","_logb","lgammal","fabs"}, *ni[] = {"ilogb","lround","lrint","_fpclass","_isnan","_finite","_dclass"}, *nl[] = {"llround","llrint"}, *nif[] = {"ilogbf","lroundf","lrintf","_fdclass"}, *nn[] = {"_nextafter","nexttoward","_copysign","hypot"};
  for (int q = 0; q < 3; q++) { P(D (*p)(D, long), ns[q]) X if (nan_(xs[i])) { D a = d(xs[i]); ZERA; D r = p(a, 3); sai(ns[q], xs[i], 3, 0, &r, 8, 0, 0); } }
  { P(F (*p)(F, int), "scalbnf") X if (nan_(xs[i])) { F a = f(xs[i]); ZERA; F r = p(a, 3); sai("scalbnf", xs[i], 3, 0, &r, 4, 0, 0); } }
  for (int q = 0; q < 7; q++) { P(D (*p)(D), nd[q]) X if (nan_(xs[i])) { D a = d(xs[i]); ZERA; D r = p(a); sai(nd[q], xs[i], 0, 0, &r, 8, 0, 0); } }
  for (int q = 0; q < 7; q++) { P(int (*p)(D), ni[q]) X if (nan_(xs[i])) { D a = d(xs[i]); ZERA; int r = p(a); if (q > 5) r &= 0xffff; sai(ni[q], xs[i], 0, 0, &r, 4, 0, 0); } }
  for (int q = 0; q < 2; q++) { P(U (*p)(D), nl[q]) X if (nan_(xs[i])) { D a = d(xs[i]); ZERA; U r = p(a); sai(nl[q], xs[i], 0, 0, &r, 8, 0, 0); } }
  for (int q = 0; q < 4; q++) { P(int (*p)(F), nif[q]) X if (nan_(xs[i])) { F a = f(xs[i]); ZERA; int r = p(a); if (q > 2) r &= 0xffff; sai(nif[q], xs[i], 0, 0, &r, 4, 0, 0); } }
  for (int q = 0; q < 4; q++) { P(D (*p)(D, D), nn[q]) X Y if (nan_(xs[i]) || nan_(xs[j])) { D a = d(xs[i]), b = d(xs[j]); ZERA; D r = p(a, b); sai(nn[q], xs[i], xs[j], 0, &r, 8, 0, 0); } }
  { P(F (*p)(F, D), "nexttowardf") X Y if (nan_(xs[i]) || nan_(xs[j])) { F a = f(xs[i]); D b = d(xs[j]); ZERA; F r = p(a, b); sai("nexttowardf", xs[i], xs[j], 0, &r, 4, 0, 0); } }
  { P(D (*p)(D, int *), "frexp") X if (nan_(xs[i])) { D a = d(xs[i]); int e = 77; ZERA; D r = p(a, &e); sai("frexp", xs[i], 0, 0, &r, 8, &e, 4); } }
  { P(D (*p)(D, D *), "modf") X if (nan_(xs[i])) { D a = d(xs[i]), e = 77; ZERA; D r = p(a, &e); sai("modf", xs[i], 0, 0, &r, 8, &e, 8); } }
  { P(F (*p)(F, F *), "modff") X if (nan_(xs[i])) { F a = f(xs[i]), e = 77; ZERA; F r = p(a, &e); sai("modff", xs[i], 0, 0, &r, 4, &e, 4); } }
  { P(D (*p)(D, D, int *), "remquo") X Y if (nan_(xs[i]) || nan_(xs[j])) { D a = d(xs[i]), b = d(xs[j]); int e = 77; ZERA; D r = p(a, b, &e); sai("remquo", xs[i], xs[j], 0, &r, 8, &e, 4); } }
  { P(F (*p)(F, F, int *), "remquof") X Y if (nan_(xs[i]) || nan_(xs[j])) { F a = f(xs[i]), b = f(xs[j]); int e = 77; ZERA; F r = p(a, b, &e); sai("remquof", xs[i], xs[j], 0, &r, 4, &e, 4); } }
  { P(D (*p)(D, D, D), "fma") X Y Z if (nan_(xs[i]) || nan_(xs[j]) || nan_(xs[k])) { D a = d(xs[i]), b = d(xs[j]), g = d(xs[k]); ZERA; D r = p(a, b, g); sai("fma", xs[i], xs[j], xs[k], &r, 8, 0, 0); } }
  { P(F (*p)(F, F, F), "fmaf") X Y Z if (nan_(xs[i]) || nan_(xs[j]) || nan_(xs[k])) { F a = f(xs[i]), b = f(xs[j]), g = f(xs[k]); ZERA; F r = p(a, b, g); sai("fmaf", xs[i], xs[j], xs[k], &r, 4, 0, 0); } }
  { P(F (*p)(F), "_logbf") X if (nan_(xs[i])) { F a = f(xs[i]); ZERA; F r = p(a); sai("_logbf", xs[i], 0, 0, &r, 4, 0, 0); } }
  const char *nf[] = {"_nextafterf", "_copysignf", "_hypotf"};
  for (int q = 0; q < 3; q++) { P(F (*p)(F, F), nf[q]) X Y if (nan_(xs[i]) || nan_(xs[j])) { F a = f(xs[i]), b = f(xs[j]); ZERA; F r = p(a, b); sai(nf[q], xs[i], xs[j], 0, &r, 4, 0, 0); } }
  { P(D (*p)(int, D), "_jn") X if (nan_(xs[i])) { D a = d(xs[i]); ZERA; D r = p(3, a); sai("_jn", xs[i], 0, 0, &r, 8, 0, 0); } }
  { P(D (*p)(int, D), "_yn") X if (nan_(xs[i])) { D a = d(xs[i]); ZERA; D r = p(3, a); sai("_yn", xs[i], 0, 0, &r, 8, 0, 0); } }
}
