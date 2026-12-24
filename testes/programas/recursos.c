/* Procura, leitura e listagem dos recursos do próprio programa, por número, por nome e por idioma. */
#include "memoria.h"
#include <stdio.h>
#include <string.h>
typedef __INT64_TYPE__ i64; typedef unsigned short W;
#define API __declspec(dllimport)
API void *FindResourceW(void *, const W *, const W *); API void *FindResourceA(void *, const char *, const char *); API void *FindResourceExW(void *, const W *, const W *, W); API void *FindResourceExA(void *, const char *, const char *, W);
API void *LoadResource(void *, void *); API void *LockResource(void *); API u32 SizeofResource(void *, void *); API int FreeResource(void *); API void *GetModuleHandleW(const W *);
API void *LoadLibraryExW(const W *, void *, u32); API int FreeLibrary(void *); API u32 GetModuleFileNameW(void *, W *, u32);
typedef int (*FT)(void *, void *, i64); typedef int (*FN)(void *, const void *, void *, i64); typedef int (*FI)(void *, const void *, const void *, W, i64);
API int EnumResourceTypesW(void *, FT, i64); API int EnumResourceTypesA(void *, FT, i64); API int EnumResourceTypesExW(void *, FT, i64, u32, W); API int EnumResourceNamesW(void *, const W *, FN, i64); API int EnumResourceNamesA(void *, const char *, FN, i64);
API int EnumResourceNamesExW(void *, const W *, FN, i64, u32, W); API int EnumResourceLanguagesW(void *, const W *, const W *, FI, i64); API int EnumResourceLanguagesA(void *, const char *, const char *, FI, i64); API int EnumResourceLanguagesExW(void *, const W *, const W *, FI, i64, u32, W);
#define L(x) ((const W *)L##x)
#define N(x) ((const W *)(u64)(x))
#define NA(x) ((const char *)(u64)(x))
static u8 *eu; static int vezes, parar;
static void texto(const void *q, int largo) { if ((u64)q < 0x10000) { printf(" %d", (int)(u64)q); return; } printf(" \""); for (int i = 0;; i++) { u32 c = largo ? ((const W *)q)[i] : ((const u8 *)q)[i]; if (!c) break; if (c >= 32 && c < 127) printf("%c", (char)c); else { if (largo) printf("<%x>", c); else if (i == 0 || ((const u8 *)q)[i - 1] < 127) printf("<acento>"); } } printf("\""); }
static void ver(const char *nome, void *m, void *r) { u32 e = GetLastError(); printf("%s:", nome); if (!r) { printf(" nada e%u\n", e); return; }
    if (e != 0xabcd) printf(" e%u", e); SetLastError(0xabcd); void *d = LoadResource(m, r); u32 n = SizeofResource(m, r); u8 *t = LockResource(d); printf(" n %u %s \"", n, t == d ? "igual" : "outro"); for (u32 i = 0; i < n && i < 40; i++) if (t[i] >= 32 && t[i] < 127) printf("%c", t[i]); else printf("<%x>", t[i]); printf("\" livra %d", FreeResource(d)); e = GetLastError(); if (e != 0xabcd) printf(" e%u", e); printf("\n"); }
#define F(m, r) do { void *q_; SetLastError(0xabcd); q_ = r; ver(#r, m, q_); } while (0)
#define V(x) do { SetLastError(0xabcd); i64 r_ = (i64)(x); u32 e_ = GetLastError(); printf("%s = %lld", #x, (long long)r_); if (e_ != 0xabcd) printf(" e%u", e_); printf("\n"); } while (0)
static int tipo(void *m, void *t, i64 l) { printf("  tipo %s", m == eu ? "eu" : m ? "outro" : "nulo"); texto(t, (int)l & 1); printf("\n"); vezes++; return !(parar && vezes >= parar); }
static int nome(void *m, const void *t, void *n, i64 l) { printf("  nome %s", m == eu ? "eu" : m ? "outro" : "nulo"); texto(t, (int)l & 1); texto(n, (int)l & 1); printf("\n"); vezes++; return !(parar && vezes >= parar); }
static int idioma(void *m, const void *t, const void *n, W i, i64 l) { printf("  idioma %s", m == eu ? "eu" : m ? "outro" : "nulo"); texto(t, (int)l & 1); texto(n, (int)l & 1); printf(" %x\n", i); vezes++; return !(parar && vezes >= parar); }
static int com_erro(void *m, const void *t, void *n, i64 l) { (void)m, (void)t, (void)n, (void)l; SetLastError(77); return 0; }
static int conta_tipo(void *m, void *t, i64 l) { (void)m, (void)t, (void)l; vezes++; return 1; }
static int conta_nome(void *m, const void *t, void *n, i64 l) { (void)m, (void)t, (void)n, (void)l; vezes++; return 1; }
static int conta_idioma(void *m, const void *t, const void *n, W i, i64 l) { (void)m, (void)t, (void)n, (void)i, (void)l; vezes++; return 1; }
static void procurar(void *m) {
    static const W I[] = {0, 0x400, 0x800, 0x409, 0x809, 9, 0x416, 0x816, 0x16, 0x40c, 0x407, 7, 0xc, 0x411, 0x7f, 0xffff};
    for (int n = 0; n <= 37; n = n == 5 ? 20 : n + 1) for (int i = 0; i < 16; i++) { char s[40]; sprintf(s, "%d idioma %x", n, I[i]); SetLastError(0xabcd); void *r = FindResourceExW(m, N(10), N(n), I[i]); ver(s, m, r); }
    F(m, FindResourceW(m, N(2), N(10))); F(m, FindResourceW(m, N(4), N(10))); F(m, FindResourceW(m, N(99), N(10))); F(m, FindResourceW(m, N(1), N(99))); F(m, FindResourceW(m, N(0), N(0)));
    F(m, FindResourceW(m, L("NOME"), N(10))); F(m, FindResourceW(m, L("nome"), N(10))); F(m, FindResourceW(m, L("NoMe"), N(10))); F(m, FindResourceW(m, L("NOM"), N(10))); F(m, FindResourceW(m, L("AÇÃO"), N(10))); F(m, FindResourceW(m, L("ação"), N(10))); F(m, FindResourceW(m, L(""), N(10))); F(m, FindResourceW(m, L("VAZIO"), N(10)));
    F(m, FindResourceW(m, L("#2"), N(10))); F(m, FindResourceW(m, L("#2"), L("#10"))); F(m, FindResourceW(m, L("#0002"), N(10))); F(m, FindResourceW(m, L("# 2"), N(10))); F(m, FindResourceW(m, L("#2x"), N(10))); F(m, FindResourceW(m, L("#"), N(10))); F(m, FindResourceW(m, L("#0x2"), N(10))); F(m, FindResourceW(m, L("#65538"), N(10))); F(m, FindResourceW(m, L("#-1"), N(10))); F(m, FindResourceW(m, L("#NOME"), N(10))); F(m, FindResourceW(m, L("#99"), N(10))); F(m, FindResourceW(m, L("minusculo"), N(10))); F(m, FindResourceW(m, L("7"), N(10))); F(m, FindResourceW(m, L("#65535"), N(10))); F(m, FindResourceW(m, L("#65536"), N(10))); F(m, FindResourceW(m, L("#0"), N(10))); F(m, FindResourceW(m, L("#4294967298"), N(10))); F(m, FindResourceW(m, L("#+2"), N(10)));
    F(m, FindResourceW(m, N(1), L("TIPO"))); F(m, FindResourceW(m, N(1), L("tipo"))); F(m, FindResourceW(m, L("NOME"), L("Tipo"))); F(m, FindResourceW(m, N(7), N(300))); F(m, FindResourceW(m, N(300), N(7777))); F(m, FindResourceW(m, N(1), N(6))); F(m, FindResourceW(m, N(2), N(6))); F(m, FindResourceW(m, N(3), N(6))); F(m, FindResourceW(m, N(1), L("NADA")));
    F(m, FindResourceA(m, NA(2), NA(10))); F(m, FindResourceA(m, "NOME", NA(10))); F(m, FindResourceA(m, "nome", "#10")); F(m, FindResourceA(m, "#2", NA(10))); F(m, FindResourceA(m, "NADA", NA(10))); F(m, FindResourceExA(m, NA(10), NA(1), 0x409)); F(m, FindResourceExA(m, "tipo", "nome", 0)); F(m, FindResourceExA(m, NA(10), NA(1), 0x411));
}
#define T(x) do { vezes = 0; V(x); printf("  vezes %d\n", vezes); } while (0)
static void listar(void *m) {
    T(EnumResourceTypesW(m, tipo, 1)); T(EnumResourceTypesA(m, tipo, 0)); T(EnumResourceNamesW(m, N(10), nome, 1)); T(EnumResourceNamesA(m, NA(10), nome, 0)); T(EnumResourceNamesW(m, L("tipo"), nome, 1)); T(EnumResourceNamesA(m, "Tipo", nome, 0)); T(EnumResourceNamesW(m, L("#10"), nome, 1)); T(EnumResourceNamesW(m, N(300), nome, 1)); T(EnumResourceNamesW(m, N(6), nome, 1)); T(EnumResourceNamesW(m, N(99), nome, 1)); T(EnumResourceNamesW(m, L("NADA"), nome, 1));
    for (int n = 0; n <= 5; n++) T(EnumResourceLanguagesW(m, N(10), N(n), idioma, 1)); T(EnumResourceLanguagesW(m, N(10), L("nome"), idioma, 1)); T(EnumResourceLanguagesA(m, "tipo", "nome", idioma, 0)); T(EnumResourceLanguagesW(m, N(99), N(1), idioma, 1)); T(EnumResourceLanguagesW(m, L("#10"), L("#1"), idioma, 1));
    parar = 2; T(EnumResourceTypesW(m, tipo, 1)); T(EnumResourceNamesW(m, N(10), nome, 1)); T(EnumResourceLanguagesW(m, N(10), N(1), idioma, 1)); parar = 0; T(EnumResourceNamesW(m, N(10), com_erro, 1));
    for (u32 o = 0; o <= 0x20; o = o ? o * 2 : 1) { T(EnumResourceNamesExW(m, N(300), nome, 1, o, 0)); T(EnumResourceTypesExW(m, tipo, 1, o, 0)); T(EnumResourceLanguagesExW(m, N(10), N(5), idioma, 1, o, 0)); } T(EnumResourceNamesExW(m, N(300), nome, 1, 1, 0x409)); T(EnumResourceLanguagesExW(m, N(10), N(5), idioma, 1, 1, 0x409)); T(EnumResourceTypesW(m, 0, 1)); T(EnumResourceNamesW(m, N(10), 0, 1));
}
/* Os idiomas que querem dizer "o do usuário" seguem as línguas preferidas da thread e do processo. */
API int SetThreadPreferredUILanguages(u32, const W *, u32 *); API int SetProcessPreferredUILanguages(u32, const W *, u32 *);
static void linguas(void) {
    static const W *const T_[] = {L("fr-FR\0"), L("fr-CA\0"), L("ja-JP\0de-DE\0"), L("de-DE\0fr-FR\0"), L("pt-PT\0"), L("en-GB\0"), L("ko-KR\0"), L("en\0"), L("fr\0"), L("de-DE_phoneb\0"), L("x-IV_mathan\0"), L("aa\0ja-JP\0"), L("sr-Latn-RS\0en-US\0"), L("ar-SA\0ja-JP\0")};
    static const W I[] = {0, 0x400, 0x800, 0x409, 0x80c, 0xc00, 0x1000, 0x1400, 0x2000, 0x5000, 0xfc00, 0x7f}; u32 n;
    for (int k = 0; k < 42; k++) {
        SetThreadPreferredUILanguages(1, 0, &n); SetThreadPreferredUILanguages(0, 0, &n); SetProcessPreferredUILanguages(0, 0, &n);
        if (k < 28) SetThreadPreferredUILanguages(8, T_[k % 14], &n); if (k >= 28) SetProcessPreferredUILanguages(8, T_[k % 14], &n); if (k >= 14 && k < 28) SetThreadPreferredUILanguages(0x100, 0, &n);
        for (int r = 0; r <= 37; r = r == 5 ? 20 : r + 1) for (int i = 0; i < 12; i++) { char s[40]; sprintf(s, "%d: %d idioma %x", k, r, I[i]); SetLastError(0xabcd); void *x = FindResourceExW(0, N(10), N(r), I[i]); ver(s, 0, x); }
    }
}
int main(int c, char **a) {
    static char fora[1 << 16]; setvbuf(stdout, fora, _IOFBF, sizeof fora); eu = GetModuleHandleW(0); const char *q = c > 1 ? a[1] : "";
    if (!strcmp(q, "procurar")) procurar(0);
    if (!strcmp(q, "modulo")) procurar(eu);
    if (!strcmp(q, "linguas")) linguas();
    if (!strcmp(q, "listar")) { listar(0); puts("eu"); listar(eu); }
    if (!strcmp(q, "dados")) { static const u32 O[] = {2, 0x20, 0x40, 0x22}; for (int i = 0; i < 4; i++) { SetLastError(0xabcd); eu = LoadLibraryExW(L("so_recursos.dll"), 0, O[i]); printf("opções %x: %d resto %d\n", O[i], eu != 0, (int)((u64)eu & 3)); procurar(eu); listar(eu); void *r = FindResourceW(eu, N(1), N(10)); u32 *x = (u32 *)r; V((u8 *)x > eu && (u8 *)x < eu + 0x10000); V(x[1]); V(LoadResource(eu, r) != 0); V(FreeLibrary(eu)); F(eu, FindResourceW(eu, N(1), N(10))); }
        SetLastError(0xabcd); eu = LoadLibraryExW(L("so_recursos.dll"), 0, 0); printf("carregada: %d\n", eu != 0); F(eu, FindResourceW(eu, L("nome"), N(10))); T(EnumResourceTypesW(eu, tipo, 1)); W cam[300]; GetModuleFileNameW(0, cam, 300); V(LoadLibraryExW(cam, 0, 2) == GetModuleHandleW(0)); }
    if (!strcmp(q, "opcoes")) { void *ms[] = {LoadLibraryExW(L("so_recursos.dll"), 0, 2), 0, LoadLibraryExW(L("um.dll"), 0, 0), (void *)0x1230000, LoadLibraryExW(L("tres.dll"), 0, 2)}; static const W I[] = {0, 0x409, 0x7777}; for (int k = 0; k < 5; k++) for (u32 o = 0; o < 0x43; o++) for (int i = 0; i < 3; i++) { printf("%d %x %x:", k, o, I[i]);
#define M(x) do { vezes = 0; SetLastError(0xabcd); int r_ = x; printf(" %d/%d/%u", r_, vezes, GetLastError()); } while (0)
        M(EnumResourceTypesExW(ms[k], conta_tipo, 0, o, I[i])); M(EnumResourceNamesExW(ms[k], N(10), conta_nome, 0, o, I[i])); M(EnumResourceLanguagesExW(ms[k], N(10), N(5), conta_idioma, 0, o, I[i])); printf("\n"); }
        for (int k = 0; k < 5; k++) { V(EnumResourceTypesW(ms[k], 0, 0)); V(EnumResourceNamesW(ms[k], N(10), 0, 0)); V(EnumResourceNamesW(ms[k], N(99), 0, 0)); V(EnumResourceLanguagesW(ms[k], N(10), N(5), 0, 0)); V(EnumResourceLanguagesW(ms[k], N(10), N(99), 0, 0)); T(EnumResourceLanguagesW(ms[k], N(10), N(5), idioma, 1)); T(EnumResourceLanguagesW(ms[k], N(99), N(5), idioma, 1)); T(EnumResourceLanguagesA(ms[k], "#10", "#5", idioma, 0)); T(EnumResourceLanguagesA(ms[k], "Tipo", "nome", idioma, 0)); T(EnumResourceNamesA(ms[k], "#300", nome, 0)); T(EnumResourceNamesW(ms[k], L("#"), nome, 1)); T(EnumResourceNamesW(ms[k], L("#70000"), nome, 1)); T(EnumResourceLanguagesW(ms[k], N(10), L("#"), idioma, 1)); T(EnumResourceLanguagesW(ms[k], L("#"), N(1), idioma, 1)); F(ms[k], FindResourceW(ms[k], N(1), L("#"))); F(ms[k], FindResourceW(ms[k], L("#"), N(99))); } }
    if (!strcmp(q, "maus")) {
        void *m = GetModuleHandleW(L("kernel32.dll")), *um = LoadLibraryExW(L("um.dll"), 0, 0); V(um != 0); F(um, FindResourceW(um, N(1), N(10))); T(EnumResourceTypesW(um, tipo, 1)); T(EnumResourceNamesW(um, N(10), nome, 1)); T(EnumResourceLanguagesW(um, N(10), N(1), idioma, 1)); (void)m;
        void *r = FindResourceExW(0, N(10), N(1), 0x409); V(LoadResource(0, 0)); V(SizeofResource(0, 0)); V(LockResource(0)); V(FreeResource(0)); V(FreeResource(eu)); V(LockResource((void *)5)); V(LoadResource(eu, r) == LoadResource(0, r)); V(SizeofResource(eu, r)); V((u64)r > (u64)eu && (u64)r < (u64)eu + 0x100000);
        V(((u32 *)r)[1]); V(((u32 *)r)[0] == (u8 *)LoadResource(0, r) - eu); V(((u32 *)r)[2]); V(((u32 *)r)[3]); struct regiao g; VirtualQuery(LoadResource(0, r), &g, sizeof g); V(g.protecao);
        F(0, FindResourceW((void *)0x1230000, N(1), N(10))); F(0, FindResourceW((void *)(eu + 0x1000), N(1), N(10))); T(EnumResourceTypesW((void *)0x1230000, tipo, 1)); T(EnumResourceNamesW((void *)0x1230000, N(10), nome, 1));
    }
    puts("fim"); fflush(stdout); return 0;
}
