// Idiomas (A06): nomes, códigos, listas e os dados de cada um.
#define WIN32_LEAN_AND_MEAN
#define _CRT_SECURE_NO_WARNINGS
#include <windows.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

static unsigned long long estado;
static unsigned sorte(unsigned n) { estado = estado * 6364136223846793005ull + 1442695040888963407ull; return (unsigned)(estado >> 33) % n; }
#define VER(x) (SetLastError(0), r = (int)(x), printf("%d: %d %lu\n", __LINE__, r, GetLastError()))
#define FABRICA LOCALE_NOUSEROVERRIDE

static void por(const WCHAR *t) { char b[2000]; WideCharToMultiByte(CP_UTF8, 0, t, -1, b, 2000, NULL, NULL); for (char *c = b; *c; c++) if (*c == '\n') *c = '|'; fputs(b, stdout); }
static void bytes(const void *p, int n) { for (int i = 0; i < n; i++) printf("%02x", ((const unsigned char *)p)[i]); printf("\n"); }

// Todos os dados de um idioma; `pai` diz quais não vale a pena repetir.
static void dados(const WCHAR *nome) {
    static WCHAR a[600]; WCHAR pai[90] = L""; static WCHAR b[600]; printf("== "); por(nome); printf(" %d %lx %lx\n", IsValidLocaleName(nome), LocaleNameToLCID(nome, 0), LocaleNameToLCID(nome, LOCALE_ALLOW_NEUTRAL_NAMES));
    GetLocaleInfoEx(nome, LOCALE_SPARENT, pai, 90);
    for (int t = 0; t < 0x1018; t = t == 0x83 ? 0x666 : t == 0x666 ? 0x999 : t == 0x999 ? 0x1000 : t + 1) {
        SetLastError(0); int r = GetLocaleInfoEx(nome, t | FABRICA, a, 600); DWORD n = 0; int k = GetLocaleInfoEx(nome, t | LOCALE_RETURN_NUMBER, (WCHAR *)&n, 2);
        if (!r) { if (GetLastError() != 1004) printf("%x erro %lu\n", t, GetLastError()); continue; }
        if (t == LOCALE_FONTSIGNATURE) { printf("%x %d ", t, r); bytes(a, 32); continue; }
        int m = t >= 0x38 && t < 0x50 && GetLocaleInfoEx(nome, t | LOCALE_RETURN_GENITIVE_NAMES, b, 600) && wcscmp(a, b);
        int igual = *nome && GetLocaleInfoEx(pai, t | FABRICA, b + 300, 300) && !wcscmp(a, b + 300);
        if (igual && !m && !k) continue;
        printf("%x %d ", t, r); por(a); if (k) printf(" =%d %lu", k, n); if (m) { printf(" / "); por(b); } printf("\n");
    }
    int r = ResolveLocaleName(nome, a, 90); printf("resolve %d ", r); por(r ? a : L"-"); printf("\n");
}

static int parte, vez;
static BOOL CALLBACK um(LPWSTR n, DWORD f, LPARAM x) { if (vez++ % 8 == parte) { printf("%lu %d\n", f, (int)x); dados(n); } return TRUE; }
static void nomes(int qual) { parte = qual; printf("%d\n", EnumSystemLocalesEx(um, 0, 5, NULL)); }

static int quantos, limite;
static BOOL CALLBACK so_nome(LPWSTR n, DWORD f, LPARAM x) { quantos++; if (x) { por(n); printf(" %lu;", f); } return quantos < limite; }
static BOOL CALLBACK codigo_w(LPWSTR n) { por(n); printf(" "); return ++quantos < limite; }
static BOOL CALLBACK codigo_a(LPSTR n) { printf("%s ", n); return ++quantos < limite; }
static void listas(void) {
    int r; limite = 5000;
    for (DWORD f = 0; f < 0x48; f++) { quantos = 0; VER(EnumSystemLocalesEx(so_nome, f, f == 0 || f == 0x24, NULL)); printf(" %d\n", quantos); }
    for (DWORD f = 0; f < 18; f++) { quantos = 0; VER(EnumSystemLocalesW(codigo_w, f)); quantos = 0; VER(EnumSystemLocalesA(codigo_a, f)); }
    limite = 3; quantos = 0; VER(EnumSystemLocalesEx(so_nome, 0, 1, NULL)); quantos = 0; VER(EnumSystemLocalesW(codigo_w, 1)); quantos = 0; VER(EnumSystemLocalesA(codigo_a, 4));
    VER(EnumSystemLocalesEx(NULL, 0, 0, NULL)); VER(EnumSystemLocalesEx(NULL, 8, 0, NULL)); VER(EnumSystemLocalesEx(so_nome, 0, 0, &r)); VER(EnumSystemLocalesEx(so_nome, 8, 0, &r)); VER(EnumSystemLocalesW(NULL, 1)); VER(EnumSystemLocalesA(NULL, 9));
}

static void codigos(void) {
    WCHAR a[90], b[90];
    for (DWORD i = 0; i < 0x60000; i++) {
        int x = LCIDToLocaleName(i, a, 90, 0), y = LCIDToLocaleName(i, b, 90, LOCALE_ALLOW_NEUTRAL_NAMES), v = IsValidLocale(i, 1), w = IsValidLocale(i, 2), z = IsValidLocale(i, 0); DWORD c = ConvertDefaultLocale(i);
        if (!x && !y && !v && !w && !z && c == i) continue;
        // O 0x1000 varia com os nomes já usados; quem o testa é a parte "maus".
        if (i == 0x1000) continue;
        printf("%lx %d %d %d %d %d %lx ", i, x, y, v, w, z, c); por(x ? a : L"-"); printf(" "); por(y ? b : L"-"); int r = GetLocaleInfoW(i, LOCALE_SNAME, a, 90); printf(" %d ", r); por(r ? a : L"-"); r = GetLocaleInfoW(i, LOCALE_ILANGUAGE, a, 90); printf(" "); por(r ? a : L"-"); printf("\n");
    }
}

static void maus(void) {
    int r; WCHAR a[300]; char *b = (char *)a;
#define SUJO memset(a, 0xcc, sizeof a)
#define COM(x) (SUJO, VER(x), bytes(a, 28))
    COM(LCIDToLocaleName(0x1000, a, 90, 0)); VER(IsValidLocale(0x1000, 1)); COM(GetLocaleInfoEx(L"en-BR", 0x5c, a, 90)); COM(LCIDToLocaleName(0x1000, a, 90, 0)); COM(GetLocaleInfoW(0x1000, 1, a, 90)); VER(LocaleNameToLCID(L"aa", 0)); COM(LCIDToLocaleName(0x1000, a, 90, 0)); VER(ConvertDefaultLocale(0x1000));
    int tam[] = {0, 1, 2, 4, 5, 6, 7, 90, -1};
    for (int i = 0; i < 9; i++) { int n = tam[i]; COM(LCIDToLocaleName(0x416, a, n, 0)); COM(LCIDToLocaleName(0x9999, a, n, 0)); COM(ResolveLocaleName(L"pt", a, n)); COM(ResolveLocaleName(L"xx", a, n)); COM(GetUserDefaultLocaleName(a, n)); COM(GetSystemDefaultLocaleName(a, n)); COM(GetLocaleInfoEx(L"pt-BR", 0x5c, a, n)); COM(GetLocaleInfoW(0x416, 0x5c, a, n)); COM(GetLocaleInfoA(0x416, 0x5c, b, n)); COM(GetLocaleInfoA(0x416, 0x20000005, b, n)); COM(GetLocaleInfoEx(L"pt-BR", 0x20000005, a, n)); COM(GetLocaleInfoEx(L"pt-BR", 0x9999, a, n)); COM(GetLocaleInfoEx(L"!!", 0x9999, a, n)); }
    VER(LCIDToLocaleName(0x416, NULL, 0, 0)); VER(LCIDToLocaleName(0x416, NULL, 5, 0)); VER(ResolveLocaleName(L"pt", NULL, 0)); VER(ResolveLocaleName(NULL, NULL, 0)); VER(GetLocaleInfoEx(NULL, 0x5c, NULL, 0)); VER(GetLocaleInfoEx(L"pt", 0x5c, NULL, 5)); VER(GetLocaleInfoA(0x416, 0x58, NULL, 0)); COM(GetLocaleInfoA(0x416, 0x58, b, 31)); COM(GetLocaleInfoW(0x416, 0x58, a, 15));
    for (int i = 0; i < 32; i++) { DWORD o = 1u << i; COM(GetLocaleInfoEx(L"ru", o | 0x3a, a, 90)); COM(GetLocaleInfoEx(L"ru", o | 0x20000005, a, 90)); VER(LocaleNameToLCID(L"pt", o)); COM(LCIDToLocaleName(0x16, a, 90, o)); }
    for (int t = 0; t < 0x3000; t++) if (t != 2) { r = GetLocaleInfoEx(L"pt-BR", t | FABRICA, NULL, 0); int k = GetLocaleInfoEx(L"pt-BR", t | 0x20000000, NULL, 0), c = GetLocaleInfoA(0x409, t, NULL, 0), d = GetLocaleInfoA(0x409, t | 0x20000000, NULL, 0); if (r || k || c || d) printf("%x %d %d %d %d\n", t, r, k, c, d); }
    DWORD ids[] = {0x416, 0x411, 0x439, 0x401, 0x419, 0x804, 0x404, 0x412, 0x41e, 0x42a, 0x408, 0x40d, 0x41f, 0x455, 0x10407, 0x7f, 4, 0, 0x400, 0x800, 0xc00};
    // Só os que têm página própria: a do sistema muda com a máquina. O nome traduzido usa sempre a do sistema.
    for (int i = 0; i < 21; i++) for (int t = 0; t < 0x82; t++) if (t != 0x58) { SUJO; if (!(r = GetLocaleInfoA(ids[i], t | FABRICA, b, 300))) continue; DWORD p; GetLocaleInfoW(ids[i], 0x20001004, (WCHAR *)&p, 2); if (!p) continue; printf("%lx %x ", ids[i], t); if (t != 2) { bytes(b, r); continue; } WCHAR l[300]; char c[300]; GetLocaleInfoW(ids[i], 2 | FABRICA, l, 300); int k = WideCharToMultiByte(CP_ACP, 0, l, -1, c, 300, NULL, NULL); printf("%d\n", k == r && !memcmp(b, c, r)); }
    const WCHAR *n[] = {NULL, L"", L"!x-sys-default-locale", L"!X-SYS-DEFAULT-LOCALE", L"!!", L"e", L"x", L"i", L"x-", L"x-a", L"X-A", L"x_ab", L"-", L"--", L"en--US", L"-en", L"en-US-", L"pt-B", L"pt-BRA", L"123", L"e1-US", L"english", L"en-USA-x", L"en-u", L"en.US", L"en us", L"en\xe9", L"en_US", L"en_BR", L"xx_yy", L"xx-YY_ab", L"xx_YY-ab", L"xx-Latn_YY", L"xx_Latn-YY", L"xx-a_bc", L"xx_a-bc", L"xx-Latn-a", L"xx-Latn_a-b", L"pt-BR_x", L"de-DE_phoneb_x", L"de-DE-phoneb", L"de_DE_phoneb", L"es-ES_tradnl", L"en-US-abcdefgh", L"en-US-abcdefghi", L"x-abcdefghi", L"xx-Ab1d", L"xx-12", L"xx-123", L"en-1-a", L"en-a-1", L"en-US-1", L"sr-Latn", L"prs-AF", L"prs-IR", L"ckb-IQ", L"ckb-Arab-IQ", L"qut-GT", L"quz-BO", L"qu-BO", L"pt\xff2d" L"BR"};
    for (int i = 0; i < sizeof n / sizeof *n; i++) { printf("%d ", i); if (n[i]) por(n[i]); printf("\n"); VER(IsValidLocaleName(n[i])); VER(LocaleNameToLCID(n[i], 0)); COM(ResolveLocaleName(n[i], a, 90)); COM(GetLocaleInfoEx(n[i], 0x5c, a, 90)); COM(GetLocaleInfoEx(n[i], 0x6d, a, 90)); }
    for (int i = 83; i < 87; i++) { WCHAR g[100] = L"en-US"; for (int k = 5; k < i; k++) g[k] = k % 3 == 2 ? '-' : 'a'; g[i] = 0; if (g[i - 1] == '-') g[i - 1] = 0; printf("%d\n", (int)wcslen(g)); VER(IsValidLocaleName(g)); VER(LocaleNameToLCID(g, 0)); COM(ResolveLocaleName(g, a, 90)); }
#define F(f) VER(f())
    F(GetUserDefaultLCID); F(GetSystemDefaultLCID); F(GetUserDefaultLangID); F(GetSystemDefaultLangID); F(GetUserDefaultUILanguage); F(GetSystemDefaultUILanguage); F(GetThreadLocale); F(GetThreadUILanguage);
    DWORD novos[] = {0x409, 9, 0x9999, 0, 0x411, 0x400, 0x10407, 0x20407, 0x800, 0x7f, 0xc00, 0x501, 0x1000, 0x1400, 0x7804, 0x416};
    for (int i = 0; i < 16; i++) { VER(SetThreadLocale(novos[i])); F(GetThreadLocale); VER(SetThreadUILanguage((LANGID)novos[i])); F(GetThreadUILanguage); COM(GetLocaleInfoEx(L"de-DE", 0x6f, a, 90)); }
}

static void tela(void) {
    WCHAR a[90];
    for (int i = 0; i < 0x10000; i++) {
        SetThreadUILanguage(i & 1 ? 0x409 : 0x416); SetLastError(0); LANGID r = SetThreadUILanguage((LANGID)i); DWORD e = GetLastError(); if (e == 2 && r == (i & 1 ? 0x409 : 0x416)) continue;
        GetLocaleInfoEx(L"de-DE", LOCALE_SLOCALIZEDLANGUAGENAME, a, 90); printf("%x %x %lu %x ", i, r, e, GetThreadUILanguage()); por(a); printf("\n");
    }
}

// Nomes inventados, com pedaços que existem e que não existem.
static void sorteio(int semente) {
    estado = semente; const char *l[] = {"pt", "en", "sr", "zh", "ar", "x", "i", "xx", "prs", "ckb", "ku", "qu", "qut", "ha", "kk", "ig", "az", "uz", "mn", "nb", "no", "es", "de", "ja", "he", "ff", "yi", "ks", "sd", "pa", "tzm", "zgh", "la", "wo", "bs", "iu", "hi", "ko", "abc", "zzz", "a", "abcd"};
    const char *e[] = {"Latn", "Cyrl", "Arab", "Hans", "Hant", "Hebr", "Mong", "Tfng", "Deva", "Zzzz", "Mero", "Adlm", "Guru", "foo", "Ab1d"}, *g[] = {"BR", "US", "RS", "CN", "TW", "HK", "IV", "419", "001", "150", "AF", "IN", "MA", "ZZ", "DE", "ES", "GB", "999", "AA", "XK", "NG", "SN", "abcde"}, *x[] = {"x", "a", "abc", "phoneb", "1", "abcdefgh", "x-abc", "a-b-c", "valencia", "tradnl"};
    for (int k = 0; k < 120; k++) {
        char b[200]; WCHAR w[200]; strcpy(b, l[sorte(42)]);
#define JUNTA(v, n) (strcat(b, sorte(12) ? "-" : "_"), strcat(b, v[sorte(n)]))
        if (sorte(5) < 2) JUNTA(e, 15);
        if (sorte(4)) JUNTA(g, 23);
        if (!sorte(4)) JUNTA(x, 10);
        int c = sorte(4); for (int i = 0; (w[i] = (unsigned char)b[i]); i++) if (c == 1) w[i] = (WCHAR)tolower(b[i]); else if (c == 2 && sorte(2)) w[i] = (WCHAR)toupper(b[i]);
        dados(w);
    }
}

int main(int n, char **v) {
    if (n < 2) return 1;
    int q = n > 2 ? atoi(v[2]) : 0;
    if (n > 3) printf("%d\n", SetThreadUILanguage((LANGID)strtoul(v[3], 0, 16)));
    if (!strcmp(v[1], "maus")) maus(); else if (!strcmp(v[1], "tela")) tela(); else if (!strcmp(v[1], "listas")) listas(); else if (!strcmp(v[1], "codigos")) codigos(); else if (!strcmp(v[1], "nomes")) nomes(q); else if (!strcmp(v[1], "sorteio")) sorteio(q); else return 1;
    return 0;
}
