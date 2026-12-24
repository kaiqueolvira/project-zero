// NaN dos dois tipos e sinais em todas as funções de um e dois argumentos. Com -DDUPLA, as versões de 64 bits.
#include <stdio.h>
#include <string.h>
#include <windows.h>

static const char *um[] = {"sinf","cosf","tanf","asinf","acosf","atanf","sinhf","coshf","tanhf","asinhf","acoshf","atanhf","expf","exp2f","expm1f","logf","log10f","log2f","log1pf","sqrtf","cbrtf","erff","erfcf","tgammaf","lgammaf","ceilf","floorf","truncf","roundf","rintf","nearbyintf","logbf"}, *dois[] = {"powf","fmodf","remainderf","atan2f","_hypotf","copysignf","fdimf","fmaxf","fminf","nextafterf"};
#ifdef DUPLA
#define float double
#define unsigned unsigned long long
#define F1(x) (((unsigned)((x) >> 31) << 63) | (((x) & 0x7f800000) == 0x7f800000 ? 0x7ffULL << 52 | (unsigned)((x) & 0x7fffff) << 29 : (x) == 0 || (x) == 0x80000000 ? 0 : ((unsigned)(((x) >> 23 & 0xff) + 896) << 52 | (unsigned)((x) & 0x7fffff) << 29)))
#else
#define F1(x) (x)
#endif
static volatile UINT xs[] = {0x7f800001,0xff800001,0x7fa00009,0xffbfffff,0x7fc00009,0xffc00009,0x3f800000,0xbf800000,0,0x80000000,0x40000000,0x40400000,0xc0400000,0x3f000000,0x7f800000,0xff800000};
typedef float (*A)(float); typedef float (*F)(float, float);
int main(int n, char **v) { HMODULE m = LoadLibraryA(v[1]); void (*limpa)(void) = (void *)GetProcAddress(m, "_clearfp"); UINT (*st)(void) = (void *)GetProcAddress(m, "_statusfp"); int *(*en)(void) = (void *)GetProcAddress(m, "_errno");
  for (int k = 0; k < 42; k++) { char nome[20]; strcpy(nome, k < 32 ? um[k] : dois[k - 32]); if (sizeof(float) == 8) nome[strlen(nome) - 1] = 0; void *p = GetProcAddress(m, nome); if (!p) { printf("%s falta\n", nome); continue; }
    for (int i = 0; i < 16; i++) for (int j = 0; j < (k < 32 ? 1 : 16); j++) { float a, b, r; UINT x0 = xs[i], y0 = xs[j]; unsigned x = F1(x0), y = F1(y0), z; if ((x0 & 0x7fffffff) <= 0x7f800000 && (k < 32 || (y0 & 0x7fffffff) <= 0x7f800000)) continue;
      memcpy(&a, &x, sizeof a); memcpy(&b, &y, sizeof b); limpa(); *en() = 0; r = k < 32 ? ((A)p)(a) : ((F)p)(a, b); UINT s = st(); int e = *en(); memcpy(&z, &r, sizeof r); if (k < 32) y = 0; printf("%s %llx %llx = %llx errno %d avisos %x\n", nome, (ULONGLONG)x, (ULONGLONG)y, (ULONGLONG)z, e, s & 0x1c); } } }
