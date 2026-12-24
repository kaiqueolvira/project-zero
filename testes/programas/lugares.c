// Lugares do mundo, línguas preferidas da tela e VerLanguageName (A06).
#define WIN32_LEAN_AND_MEAN
#include <windows.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

static unsigned long long estado;
static unsigned sorte(unsigned n) { estado = estado * 6364136223846793005ull + 1442695040888963407ull; return (unsigned)(estado >> 33) % n; }
#define VER(x) (SetLastError(0), r = (int)(x), printf("%d: %d %lu\n", __LINE__, r, GetLastError()))
#define SUJO memset(a, 0xcc, sizeof a)
#define COM(x) (SUJO, VER(x), bytes(a, 32))
static void por(const WCHAR *t) { char b[2000]; WideCharToMultiByte(CP_UTF8, 0, t, -1, b, 2000, NULL, NULL); fputs(b, stdout); }
static void bytes(const void *p, int n) { for (int i = 0; i < n; i++) printf("%02x", ((const unsigned char *)p)[i]); printf("\n"); }
static void tela(const WCHAR *l) { WCHAR d[20] = L""; ULONG n = 0; wcscpy(d, l); d[wcslen(l) + 1] = 0; printf("tela %d\n", SetThreadPreferredUILanguages(8, d, &n)); }

static int quantos, limite = 1 << 30;
static BOOL CALLBACK numero(GEOID g) { printf("%ld ", g); return ++quantos < limite; }
static BOOL CALLBACK nome(PWSTR n, LPARAM x) { por(n); printf(x ? "/%d " : " ", (int)x); return ++quantos < limite; }

static void lugares(void) {
    int r; static WCHAR a[300]; char b[900]; static const WCHAR *L[] = { L"pt-BR", L"en-US", L"en-GB", L"pt-PT", L"ja-JP" };
    for (int i = 0; i < 5; i++) {
        tela(L[i]);
        for (int g = -3; g < 1200000; g++) {
            if (!GetGeoInfoW(g, 4, a, 300, 0)) continue;
            printf("%d", g); for (int t = 0; t < 20; t++) { SetLastError(0); r = GetGeoInfoW(g, t, a, 300, 0); printf("|%d,%lu ", r, GetLastError()); if (r) por(a); } printf("\n");
        }
    }
    for (int c1 = 'A'; c1 <= 'Z'; c1++) for (int c2 = 'A'; c2 <= 'Z'; c2++) { WCHAR n[3] = { (WCHAR)c1, (WCHAR)c2, 0 }; if (!GetGeoInfoEx(n, 18, a, 300)) continue; por(n); for (int t = 0; t < 20; t++) { SetLastError(0); r = GetGeoInfoEx(n, t, a, 300); printf("|%d,%lu ", r, GetLastError()); if (r) por(a); } printf("\n"); }
    for (int i = 0; i < 1000; i++) { WCHAR n[4]; swprintf(n, 4, L"%03d", i); if (GetGeoInfoEx(n, 18, a, 300)) { por(n); printf(" "); por(a); GetGeoInfoEx(n, 13, a, 300); printf(" "); por(a); printf("\n"); } }
    for (int l = 0; l < 0x10000; l++) for (int t = 6; t < 8; t++) if (l != 0x1000 && (r = GetGeoInfoW(32, t, a, 300, (LANGID)l))) { printf("%x %d ", l, r); por(a); printf("\n"); }
    for (int g = 0; g < 400; g++) for (int t = 1; t < 19; t++) if ((r = GetGeoInfoA(g, t, NULL, 0, 0x409)) && GetGeoInfoA(g, t, b, 900, 0x409)) { WCHAR w[300]; GetGeoInfoW(g, t, w, 300, 0x409); char c[900]; int k = WideCharToMultiByte(CP_ACP, 0, w, -1, c, 900, NULL, NULL); printf("%d", k == r && !strcmp(b, c)); }
    printf("\n");
}

static void grupos(void) {
    int r; static const DWORD C[] = { 0, 14, 16, 1, 13, 15, 17, 99 };
    for (int i = 0; i < 8; i++) { VER(EnumSystemGeoID(C[i], 0, numero)); VER(EnumSystemGeoNames(C[i], nome, i)); VER(EnumSystemGeoID(C[i], 0, NULL)); VER(EnumSystemGeoNames(C[i], NULL, 0)); VER(EnumSystemGeoID(C[i], -1, numero)); VER(EnumSystemGeoID(C[i], 39070, numero)); VER(GetUserGeoID(C[i])); }
    WCHAR a[9]; for (int g = 0; g < 50000; g++) if (GetGeoInfoW(g, 4, a, 9, 0)) for (int c = 0; c < 3; c++) { quantos = 0; EnumSystemGeoID(C[c], g, numero); if (quantos) printf("de %d,%d\n", g, c); }
    limite = 3; quantos = 0; VER(EnumSystemGeoID(0, 0, numero)); quantos = 0; VER(EnumSystemGeoNames(0, nome, -7));
}

static void maus(void) {
    int r; WCHAR a[100]; char *b = (char *)a;
    int tam[] = { 0, 1, 2, 3, 4, 7, 8, 99, -1 }; GEOID ids[] = { 32, 39070, 0, 1, -1, 99999, 309 }; int tipos[] = { 0, 1, 2, 4, 6, 7, 8, 10, 11, 13, 18, 19, 99, -1 };
    for (int i = 0; i < 9; i++) { int n = tam[i]; for (int k = 0; k < 7; k++) for (int t = 0; t < 14; t++) { if (tipos[t] == 8 && k) continue; COM(GetGeoInfoW(ids[k], tipos[t], a, n, 0x409)); COM(GetGeoInfoA(ids[k], tipos[t], b, n, 0x409)); } COM(GetUserDefaultGeoName(a, n)); }
    const WCHAR *n[] = { NULL, L"", L"br", L"bR", L"XX", L"xx", L"001", L"1", L"USA", L"076", L"ZZ", L"UK", L"EU", L"BR ", L"419", L"SJ", L"CS", L"AN", L"XK", L"\xff22\xff32" };
    for (int i = 0; i < 20; i++) for (int t = 0; t < 14; t++) { COM(GetGeoInfoEx((PWSTR)n[i], tipos[t], a, 99)); COM(GetGeoInfoEx((PWSTR)n[i], tipos[t], a, 2)); VER(GetGeoInfoEx((PWSTR)n[i], tipos[t], NULL, 0)); VER(GetGeoInfoEx((PWSTR)n[i], tipos[t], NULL, 9)); VER(GetGeoInfoEx((PWSTR)n[i], tipos[t], a, -1)); }
    for (int i = 0; i < 14; i++) { VER(GetGeoInfoW(32, tipos[i], NULL, 0, 0)); VER(GetGeoInfoW(32, tipos[i], NULL, 9, 0)); VER(GetGeoInfoW(32, tipos[i], a, 99, 0x9999)); VER(GetGeoInfoA(32, tipos[i], NULL, 9, 0)); VER(GetGeoInfoA(32, tipos[i], NULL, 0, 0x9999)); VER(GetGeoInfoW(1, tipos[i], a, 99, 0x9999)); VER(GetGeoInfoW(-1, tipos[i], a, 99, 0x9999)); }
    VER(GetUserDefaultGeoName(NULL, 0)); VER(GetUserDefaultGeoName(NULL, 9));
}

static void versoes(void) {
    int r; WCHAR a[200]; char *b = (char *)a; static const WCHAR *L[] = { L"pt-BR", L"en-US", L"fr-FR" };
    for (int i = 0; i < 3; i++) { tela(L[i]); for (int c = 0; c < 0x10000; c++) { WCHAR z[200]; VerLanguageNameW(0, z, 200); r = VerLanguageNameW(c, a, 200); if (!c || wcscmp(a, z)) { printf("%x %d ", c, r); por(a); printf("\n"); } } }
    tela(L"en-US"); // a versão de bytes usa a página do sistema, que muda com a máquina: só textos em ASCII
    DWORD c[] = { 0, 7, 0x409, 0x400, 0x800, 0x9999, 0x10409, 0x20c0a, 0xffff0407 };
    for (int i = 0; i < 9; i++) { for (int n = 0; n < 9; n++) { COM(VerLanguageNameW(c[i], a, n)); if (n && c[i] != 0x800) COM(VerLanguageNameA(c[i], b, n)); } VER(VerLanguageNameW(c[i], NULL, 0)); VER(VerLanguageNameW(c[i], NULL, 5)); VER(VerLanguageNameA(c[i], NULL, 0)); VER(VerLanguageNameA(c[i], NULL, 5)); COM(VerLanguageNameA(c[i], b, 0)); }
}

typedef BOOL(WINAPI *Ler)(DWORD, PULONG, PZZWSTR, PULONG);
static void uma(Ler f, DWORD o) {
    static WCHAR b[4000]; ULONG n = 99, c = 4000; memset(b, 0xcc, 200); SetLastError(0); BOOL r = f(o, &n, b, &c); printf("%lx: %d %lu %lu %lu ", o, r, GetLastError(), n, c);
    if (r) for (WCHAR *p = b; p < b + c; p += wcslen(p) + 1) { por(p); printf(","); } printf("\n");
}
// Listas de textos separados por vírgula; a vírgula vira o zero.
static WCHAR *lista(const WCHAR *t) { static WCHAR b[2000]; wcscpy(b, t); b[wcslen(t) + 1] = 0; for (WCHAR *p = b; *p; p++) if (*p == ',') *p = 0; return b; }
static BOOL CALLBACK lingua_w(LPWSTR n, LONG_PTR x) { por(n); printf("/%d ", (int)x); return ++quantos < limite; }
static BOOL CALLBACK lingua_a(LPSTR n, LONG_PTR x) { printf("%s/%d ", n, (int)x); return ++quantos < limite; }

static void opcoes(void) {
    int r; WCHAR a[100]; ULONG n, c, t;
    static const Ler F[] = { GetThreadPreferredUILanguages, GetProcessPreferredUILanguages, GetUserPreferredUILanguages, GetSystemPreferredUILanguages };
    for (int volta = 0; volta < 2; volta++) {
        for (int f = 0; f < 4; f++) {
            for (DWORD o = 0; o < 0x480; o++) uma(F[f], o);
            for (int bit = 11; bit < 32; bit++) uma(F[f], 1u << bit);
            for (int k = 0; k < 24; k++) { n = 99; c = k; COM(F[f](8, &n, a, &c)); printf("%lu %lu\n", n, c); n = 99; c = k; COM(F[f](4, &n, NULL, &c)); printf("%lu %lu\n", n, c); }
            if (f < 3) VER(F[f](8, &n, a, NULL)); VER(F[f](0x999, &n, a, NULL)); if (f < 2) { c = 90; VER(F[f](8, NULL, a, &c)); printf("%lu\n", c); }
        }
        n = 99; VER(SetThreadPreferredUILanguages(8, lista(L"fr-FR,ja-JP,en-US"), &n)); printf("%lu\n", n); n = 99; VER(SetProcessPreferredUILanguages(8, lista(L"de-DE,pt-BR"), &n)); printf("%lu\n", n);
    }
    for (DWORD o = 0; o < 0x400; o++) for (int com = 0; com < 2; com++) { n = 99; int x = SetThreadPreferredUILanguages(o, com ? lista(L"ar-SA,0409") : NULL, &n), e = GetLastError(); if (x) { printf("%lx %d %lu ", o, com, n); uma(GetThreadPreferredUILanguages, 8); } else if (e != 87) printf("%lx %d erro %d\n", o, com, e); n = 99; x = SetProcessPreferredUILanguages(o, com ? lista(L"ko-KR,0407") : NULL, &n); e = GetLastError(); if (x) { printf("%lx %d %lu ", o, com, n); uma(GetProcessPreferredUILanguages, 8); } else if (e != 87) printf("%lx %d erro %d\n", o, com, e); }
    SetThreadPreferredUILanguages(1, NULL, NULL); VER(SetThreadPreferredUILanguages(8, lista(L"xx-XX,!!"), &n)); VER(SetThreadPreferredUILanguages(8, lista(L"de-DE"), NULL)); VER(SetProcessPreferredUILanguages(8, lista(L"de-DE"), NULL)); VER(SetProcessPreferredUILanguages(8, L"\0", &n)); VER(SetProcessPreferredUILanguages(0, NULL, NULL)); VER(SetThreadPreferredUILanguages(0, NULL, NULL));
    static const WCHAR *codigos[] = { L"0400,0409", L"0409,0400", L"9999,0409", L"1800", L"1c00", L"1400", L"2000", L"4c00", L"5000", L"-1", L" 0409", L"+0409", L"0409zz", L"1000,0409", L"7f", L"0800,9999", L"9999,0800", L"", L"409", L"10407", L"0x409", L"0000", L"FFFF", L"5001", L"zzzz", L"en-US", L"0c00", L"9", L"16,416,9,409,c,40c", L"501", L"7804", L"4", L"123456789" };
    for (int i = 0; i < 33; i++) { n = 99; VER(SetThreadPreferredUILanguages(4, lista(codigos[i]), &n)); printf("%lu ", n); uma(GetThreadPreferredUILanguages, 0x48); }
    static const WCHAR *ns[] = { L"x-IV_mathan", L"x-IV_mathan,de", L"prs", L"en_US", L"EN-us,en-US", L"zh-Hant-TW", L"de-DE_phoneb", L"de-DE-phoneb", L"es-ES_tradnl", L"x-abc", L"en-US-x-abc", L"en-BR", L"en-001", L"aa,ak", L"!x-sys-default-locale", L"0409", L"xx,yy,zz,aa-DJ,de,fr,it,es,ru,pt", L"en-USA", L"sr-Latn-CS", L"ja-JP_radstr,ja-JP" };
    for (int i = 0; i < 20; i++) { n = 99; VER(SetThreadPreferredUILanguages(8, lista(ns[i]), &n)); printf("%lu ", n); uma(GetThreadPreferredUILanguages, 0x48); uma(GetThreadPreferredUILanguages, 0x44); uma(GetThreadPreferredUILanguages, 0x18); printf("%x\n", GetThreadUILanguage()); }
    for (int i = 0; i < 20; i++) { n = 99; VER(SetProcessPreferredUILanguages(8, lista(ns[i]), &n)); printf("%lu ", n); uma(GetProcessPreferredUILanguages, 8); uma(GetProcessPreferredUILanguages, 4); uma(GetThreadPreferredUILanguages, 0); for (int k = 0; k < 9; k++) { c = k; COM(GetProcessPreferredUILanguages(8, &n, a, &c)); } } SetProcessPreferredUILanguages(0, NULL, NULL);
    SetThreadPreferredUILanguages(0, NULL, NULL);
    for (DWORD o = 0; o < 0x400; o++) { SetLastError(0); r = EnumUILanguagesW(lingua_w, o, o); if (r) printf("%lx\n", o); else if (GetLastError() != 1004) printf("%lx %lu\n", o, GetLastError()); r = EnumUILanguagesA(lingua_a, o, -1); if (r) printf("%lx\n", o); }
    limite = 1; quantos = 0; VER(EnumUILanguagesW(lingua_w, 8, 0)); quantos = 0; VER(EnumUILanguagesA(lingua_a, 4, 0)); VER(EnumUILanguagesW(NULL, 0, 0)); VER(EnumUILanguagesW(NULL, 0xc, 0)); VER(EnumUILanguagesA(NULL, 0, 0));
    static const WCHAR *is[] = { L"pt-BR", L"en-US", L"pt-BR,en-US", L"en-US,pt-BR", L"fr-FR", L"pt", L"en", L"fr-FR,pt-BR", L"pt-BR,fr-FR", L"xx", L"pt-BR,xx", L"xx,pt-BR", L"", L"pt-br", L"x-IV_mathan", L"0416", L"0409", L"0416,0409", L"0407", L"9999", L"0400", L"7f", L"pt-BR,pt-BR", L"en-US,en-US", L"pt-BR,en-US,fr-FR", L"0416,9999", L"pt-BR,en-US,xx", L"en-US,xx", L"en-US,en-US", L"fr-FR,xx", L"xx,xx,xx", L"pt-BR,x-IV_mathan", L"0800,0409", L"0c00", L"1000", L"0000", L"0416,0000", L"pt-BR,pt", L" 0416", L"416", L"00416", L"0409x", L"0416,0x1", L"0416, 1", L"0416,-1", L"e" };
    for (int i = 0; i < 46; i++) for (DWORD o = 0; o < 0x14; o += 4) for (int k = -1; k < 9; k++) { c = k < 0 ? 0 : k; t = 0x77; COM(GetUILanguageInfo(o, lista(is[i]), k < 0 ? NULL : a, &c, &t)); por(is[i]); printf(" %lx %d: %lu %lx\n", o, k, c, t); }
    c = 90; VER(GetUILanguageInfo(8, NULL, a, &c, &t)); printf("%lu\n", c); c = 90; VER(GetUILanguageInfo(8, lista(L"pt-BR"), a, &c, NULL)); printf("%lu\n", c); VER(GetUILanguageInfo(8, lista(L"pt-BR"), NULL, NULL, &t)); printf("%lx\n", t); c = 9; t = 7; VER(GetUILanguageInfo(8, lista(L"pt-BR"), NULL, &c, &t)); printf("%lu %lx\n", c, t);
}

static WCHAR nomes[1000][20];
static BOOL CALLBACK guardar(LPWSTR n, DWORD f, LPARAM x) { if (*n) wcscpy(nomes[quantos++], n); return TRUE; }
static DWORD WINAPI outra(void *p) { uma(GetThreadPreferredUILanguages, 0x48); uma(GetThreadPreferredUILanguages, 0x38); return 0; }

// Mexe nas listas ao acaso e olha tudo o que muda com elas.
static void sorteio(void) {
    WCHAR b[2000], a[200]; EnumSystemLocalesEx(guardar, 0, 0, NULL); int total = quantos; printf("%d\n", total);
    static const WCHAR *comuns[] = { L"pt-BR", L"en-US", L"pt", L"en", L"ja-JP", L"zh-TW", L"ar-DZ", L"fr", L"en-GB", L"pt-PT", L"xx", L"de-DE_phoneb" };
    for (int i = 0; i < 4000; i++) {
        int q = sorte(8); ULONG n = 99; int r = 0; WCHAR *p = b; SetLastError(0);
        if (q < 5) { for (int k = sorte(q < 3 ? 7 : 6) + (q < 3); k; k--) { int s = sorte(3); wcscpy(p, s ? nomes[sorte(total)] : comuns[sorte(12)]); if (q == 2 || q == 4) { LCID l = LocaleNameToLCID(p, LOCALE_ALLOW_NEUTRAL_NAMES); if (l == 0x1000) l = 0x409; swprintf(p, 9, L"%04lX", l & 0xffff); } p += wcslen(p) + 1; } p[0] = p[1] = 0; for (WCHAR *k = b; *k; k += wcslen(k) + 1) { printf(" "); por(k); } printf("\n"); r = (q < 3 ? SetThreadPreferredUILanguages : SetProcessPreferredUILanguages)(q == 2 || q == 4 ? 4 : 8, b, &n); }
        else if (q == 5) { static const DWORD f[] = { 1, 0x100, 0x200, 0x108, 0x204, 1 }; static const UINT p[] = { 850, 437, 1252, 65001 }; if (!sorte(3)) { SetConsoleOutputCP(p[sorte(4)]); SetLastError(0); } r = SetThreadPreferredUILanguages(f[sorte(6)], NULL, sorte(3) ? NULL : &n); }
        else if (q == 6) r = SetThreadPreferredUILanguages(0, NULL, &n);
        else { LCID l = LocaleNameToLCID(nomes[sorte(total)], LOCALE_ALLOW_NEUTRAL_NAMES); r = SetThreadUILanguage((LANGID)(l == 0x1000 || !sorte(3) ? 0 : l)); }
        printf("%d %d %d %lu %lu\n", i, q, r, GetLastError(), n);
        static const DWORD o[] = { 8, 4, 0x18, 0x28, 0x38, 0x48, 0x44, 0x34, 0x108 }; for (int k = 0; k < 3; k++) uma(GetThreadPreferredUILanguages, o[sorte(9)]); uma(GetProcessPreferredUILanguages, 8);
        GetGeoInfoW(32, 8, a, 200, 0); printf("%x ", GetThreadUILanguage()); por(a); VerLanguageNameW(7, a, 200); printf(" "); por(a); GetLocaleInfoEx(L"de", 2, a, 200); printf(" "); por(a); printf("\n");
        if (i % 97 == 0) { HANDLE t = CreateThread(NULL, 0, outra, NULL, 0, NULL); WaitForSingleObject(t, INFINITE); CloseHandle(t); }
    }
    SetConsoleOutputCP(CP_UTF8);
}

// Cada língua sozinha, com cada filtro.
static void uma_a_uma(void) {
    WCHAR b[99]; EnumSystemLocalesEx(guardar, 0, 0, NULL); int total = quantos; static const DWORD f[] = { 1, 0x100, 0x200 };
    for (int k = 0; k < 3; k++) { SetThreadPreferredUILanguages(f[k], NULL, NULL); for (int i = 0; i < total; i++) { ULONG n = 99; wcscpy(b, nomes[i]); b[wcslen(b) + 1] = 0; int r = SetThreadPreferredUILanguages(8, b, &n); printf("%d %lu ", r, n); por(b); printf("\n"); uma(GetThreadPreferredUILanguages, 0x48); uma(GetThreadPreferredUILanguages, 0x14); uma(GetThreadPreferredUILanguages, 0x18); } }
}

int main(int argc, char **argv) {
    SetConsoleOutputCP(CP_UTF8); const char *q = argc > 1 ? argv[1] : "maus"; int n = argc > 2 ? atoi(argv[2]) : 1; estado = (unsigned long long)n * 0x9e3779b97f4a7c15ull;
    if (!strcmp(q, "maus")) maus(); else if (!strcmp(q, "tudo")) lugares(); else if (!strcmp(q, "grupos")) grupos(); else if (!strcmp(q, "versoes")) versoes(); else if (!strcmp(q, "opcoes")) opcoes(); else if (!strcmp(q, "linguas")) uma_a_uma(); else if (!strcmp(q, "sorteio")) sorteio();
    return 0;
}
