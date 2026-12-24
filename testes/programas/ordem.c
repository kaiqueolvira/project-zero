// Ordem dos textos (F10): comparação, chave, busca e versões das tabelas. Os sorteios grandes, letra
// por letra, ficam em testes/diferencial/ordem.py; aqui o que conta são as funções em si.
#define WIN32_LEAN_AND_MEAN
#define _CRT_SECURE_NO_WARNINGS
#include <windows.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

static unsigned long long estado;
static unsigned sorte(unsigned n) { estado = estado * 6364136223846793005ull + 1442695040888963407ull; return (unsigned)(estado >> 33) % n; }
#define VER(x) (SetLastError(0), r = (int)(x), printf("%d: %d %lu\n", __LINE__, r, GetLastError()))
#define N 0, NULL, NULL, 0

static void bytes(const unsigned char *b, int n) { for (int i = 0; i < n; i++) printf(" %02x", b[i]); printf("\n"); }

static void maus(void) {
    int r, n = -9; WCHAR l[20] = L"abc"; unsigned char b[64]; const WCHAR *a = L"a", *c = L"b";
#define EX(nome, o, x, nx, y, ny) VER(CompareStringEx(nome, o, x, nx, y, ny, NULL, NULL, 0))
    EX(L"", 0, NULL, -1, a, -1); EX(L"", 0, a, -1, NULL, -1); EX(L"", 0, a, 0, a, 0); EX(L"", 0, a, 0, a, 1); EX(L"", 0, a, -5, c, -1); EX(L"", 0, a, 2, a, -1); EX(L"", 0, L"a\0b", 3, a, 1); EX(L"", 0x10000000, L"a\0b", 3, a, 1);
    EX(NULL, 0, a, -1, c, -1); EX(LOCALE_NAME_SYSTEM_DEFAULT, 0, a, -1, c, -1); EX(L"zz-abc", 0, a, -1, a, -1); EX(L"!!", 0, a, -1, a, -1); EX(L"xx-YY", 0, a, -1, c, -1); EX(L"e", 0, a, -1, c, -1);
    for (int i = 0; i < 32; i++) EX(L"", 1u << i, a, -1, c, -1);
    EX(L"", 0x11, a, -1, c, -1); EX(L"", 0x22, a, -1, c, -1); EX(L"", 0x21, a, -1, c, -1); EX(L"", 0x12, a, -1, c, -1);
    DWORD ids[] = {0, 0x400, 0x800, 0xc00, 0x7f, 0x1000, 0x409, 0x419, 0x10407, 0x50407, 0x9999, 9, 0x1234567};
    for (int i = 0; i < 13; i++) { VER(CompareStringW(ids[i], 0, a, -1, L"B", -1)); VER(CompareStringA(ids[i], 0, "a", -1, "B", -1)); VER(LCMapStringW(ids[i], LCMAP_SORTKEY, a, 1, (WCHAR *)b, 64)); }
    VER(CompareStringA(0x409, 0, NULL, -1, "a", -1)); VER(CompareStringA(0x409, 0, "a", 0, "a", 0)); VER(CompareStringA(0x409, 0x40, "a", 1, "a", 1)); VER(CompareStringA(0x409, 1, "\xe1", 1, "\xc1", 1)); VER(CompareStringA(0x419, 1, "\xb8", 1, "\xa8", 1)); VER(CompareStringA(0x411, 0x20000, "\x82\x81", 2, "a", 1)); VER(CompareStringA(0x409, 0x40000001, "a", 1, "A", 1));
    const char *p[] = {"a", "B", "A", "co-op", "coop", "cot", "coat", "", NULL, "a1", "a10", "a2"};
    for (int i = 0; i < 12; i++) for (int j = 0; j < 12; j++) {
        WCHAR x[8], y[8]; if (p[i]) for (int k = 0; !k || x[k - 1]; k++) x[k] = p[i][k]; if (p[j]) for (int k = 0; !k || y[k - 1]; k++) y[k] = p[j][k];
        const WCHAR *w = p[i] ? x : NULL, *z = p[j] ? y : NULL;
        printf("%s %s: %d %d %d %d\n", p[i] ? p[i] : "-", p[j] ? p[j] : "-", lstrcmpA(p[i], p[j]), lstrcmpiA(p[i], p[j]), lstrcmpW(w, z), lstrcmpiW(w, z));
    }
#define OR(x, nx, y, ny, i) VER(CompareStringOrdinal(x, nx, y, ny, i))
    OR(a, -1, L"B", -1, 0); OR(a, -1, L"B", -1, 1); OR(a, -1, L"A", -1, 1); OR(a, -1, L"A", -1, 2); OR(L"\xe9", -1, L"\xc9", -1, 1); OR(NULL, -1, a, -1, 0); OR(a, 0, a, 0, 0); OR(a, -2, a, -1, 0); OR(a, -1, L"ab", -1, 0); OR(L"\xdf", 1, L"\x1e9e", 1, 1); OR(L"\x131", 1, L"I", 1, 1); OR(L"\xd801\xdc28", 2, L"\xd801\xdc00", 2, 1);
    DWORD onde[] = {0, FIND_FROMSTART, FIND_FROMEND, FIND_STARTSWITH, FIND_ENDSWITH, FIND_FROMSTART | FIND_FROMEND, FIND_FROMSTART | FIND_STARTSWITH, 1u << 24};
    const WCHAR *t = L"abAB ab-\xe1 abc", *v[] = {L"ab", L"", L"AB", L"abc", L"a", L"\xe1", L"zz", L"-", L"abAB ab-\xe1 abcd"};
    for (int i = 0; i < 8; i++) for (int j = 0; j < 9; j++) {
        VER(FindStringOrdinal(onde[i], t, -1, v[j], -1, j & 1)); n = -9; VER(FindNLSStringEx(L"", onde[i] | (j & 1), t, -1, v[j], -1, &n, NULL, NULL, 0)); printf(" n %d\n", n);
        VER(FindNLSString(0x409, onde[i] | (j & 1 ? NORM_IGNORENONSPACE : NORM_IGNORESYMBOLS), t, -1, v[j], -1, &n)); printf(" n %d\n", n);
    }
#define FN(o, x, nx, y, ny) VER(FindNLSStringEx(L"", o, x, nx, y, ny, NULL, NULL, NULL, 0)), VER(FindStringOrdinal(o, x, nx, y, ny, 0))
    FN(FIND_FROMSTART, NULL, -1, a, -1); FN(FIND_FROMSTART, a, -1, NULL, -1); FN(FIND_FROMSTART, a, 0, a, -1); FN(FIND_FROMSTART, a, -1, a, 0); FN(FIND_FROMSTART, a, -2, a, -1); FN(FIND_FROMEND, a, 0, a, 0); VER(FindNLSString(0x9999, FIND_FROMSTART, a, -1, a, -1, NULL)); VER(FindStringOrdinal(FIND_FROMSTART, a, -1, a, -1, 5));
    for (int i = 0; i < 32; i++) VER(FindNLSStringEx(L"", FIND_FROMSTART | 1u << i, a, -1, a, -1, NULL, NULL, NULL, 0));
    // Chave: opções, espaço e bytes trocados.
#define CHAVE(o, x, nx, cb) (memset(b, 0xaa, 64), VER(LCMapStringEx(L"", LCMAP_SORTKEY | (o), x, nx, (WCHAR *)b, cb, NULL, NULL, 0)), bytes(b, 40))
    for (int i = 0; i < 32; i++) CHAVE(1u << i, a, 1, 64);
    CHAVE(0x11, a, 1, 64); CHAVE(0x22, a, 1, 64); CHAVE(0, a, 0, 64); CHAVE(0, a, -7, 64); CHAVE(0, a, 1, -1); CHAVE(0, L"a\0b", 3, 64); CHAVE(0, L"", -1, 64);
    for (int cb = 0; cb < 34; cb++) { CHAVE(0, L"\xc1\x30ab-b", -1, cb); CHAVE(0, L"a-b", -1, cb); CHAVE(0, L"\x304b\x30ac\xff76\x3005'\x30fc", -1, cb); CHAVE(2, L"\x304b\x30ac\xff76\x3005'\x30fc", -1, cb); }
    CHAVE(LCMAP_BYTEREV, L"abc", 3, 64); CHAVE(LCMAP_BYTEREV, L"\xc1" L"b", 2, 12); CHAVE(LCMAP_BYTEREV, L"\xc1" L"b", 2, 0); CHAVE(LCMAP_BYTEREV, L"\xc1" L"b", 2, 9);
    VER(LCMapStringEx(L"", LCMAP_SORTKEY, a, 1, NULL, 20, NULL, NULL, 0)); VER(LCMapStringEx(L"", LCMAP_SORTKEY, l, 3, l, 40, NULL, NULL, 0)); VER(LCMapStringEx(L"", LCMAP_SORTHANDLE, a, 1, (WCHAR *)b, 8, NULL, NULL, 0)); VER(LCMapStringEx(L"", LCMAP_HASH | LCMAP_BYTEREV, a, 1, (WCHAR *)b, 5, NULL, NULL, 0));
    // Alça de ordem: um número qualquer, que no Windows muda até de uma chamada para outra.
#define ALCA(nome, o, x, cb) (LCMapStringEx(nome, LCMAP_SORTHANDLE | (o), x, 0, (WCHAR *)b, cb, NULL, NULL, 0))
    n = ALCA(L"pt-PT", 0, NULL, 8); r = *(long long *)b == n; printf("alca %d %d %d\n", n != 0, r, ALCA(L"sv-SE", 0, NULL, 8) == n);
    VER(ALCA(L"pt-PT", 0, NULL, 4)); VER(ALCA(L"pt-PT", 0, NULL, 16)); VER(ALCA(L"pt-PT", 1, NULL, 8)); VER(ALCA(L"pt-PT", 0, a, 8)); VER(ALCA(L"!!", 0, NULL, 8));
    // Resumo: o número é outro, mas textos iguais dão números iguais.
#define RESUMO(o, x) (LCMapStringEx(L"", LCMAP_HASH | (o), x, -1, (WCHAR *)b, 4, NULL, NULL, 0))
    printf("resumo %d %d %d %d\n", RESUMO(0, L"a") == RESUMO(0, L"a"), RESUMO(0, L"a") == RESUMO(0, L"A"), RESUMO(1, L"a") == RESUMO(1, L"A"), RESUMO(0, L"\xe1") == RESUMO(0, L"a\x301"));
    VER(LCMapStringEx(L"", LCMAP_HASH, a, 1, (WCHAR *)b, 0, NULL, NULL, 0)); VER(LCMapStringEx(L"", LCMAP_HASH, a, 1, (WCHAR *)b, 5, NULL, NULL, 0)); VER(LCMapStringEx(L"", LCMAP_HASH | LCMAP_SORTKEY, a, 1, (WCHAR *)b, 4, NULL, NULL, 0)); VER(LCMapStringEx(L"", LCMAP_HASH | 0x40, a, 1, (WCHAR *)b, 4, NULL, NULL, 0)); VER(LCMapStringEx(L"", LCMAP_HASH | LCMAP_BYTEREV, a, 1, (WCHAR *)b, 4, NULL, NULL, 0));
}

static const WCHAR *nomes[] = {L"", L"en", L"en-US", L"pt-BR", L"fr-FR", L"de-DE_phoneb", L"de-DE-phoneb", L"xx", L"xx-YY", L"fr-XX", L"fr-Latn-XX", L"zz-abc", L"EN-us", L"en_US", L"e", L"fr-", L"hu-HU_technl", L"hu-HU_foo", L"qqq-Latn-BR", L"zh-Hans", L"zh-Hans-XX", L"zh-Hant-XX", L"x-IV_mathan", L"da-XX", L"sv", L"es", L"es-ES_tradnl", L"es-ES", L"zz-ab", L"zz-a", L"zz-12", L"zz-123", L"zz-1234", L"zz-abcd", L"zz-abcde", L"zzzz", L"zz-Abcd-ab", L"zz-ab-Abcd", L"zz-ab_x", L"zz-ab_xxxxxxxx", L"zz-ab_xxxxxxxxx", L"x-ab", L"x-a", L"x", L"i-ab", L"ab-x-cd", L"1a", L"zz--ab", L"-zz", L"zz ab", L"zz-\xe9", L"en-US-u-co-phonebk", L"zz-Latn-123", L"zz-Latn-abc", L"zz-Lat1", L"zz-abc-ab", L"de_phoneb", L"ab-cd-ef-gh", L"sr-Latn", L"de-DE_phoneb-x", L"es-ES_tradnl-ab", L"hu-HU_technl-ab"};
static void versoes(void) {
    int r; NLSVERSIONINFOEX v; NLSVERSIONINFO w; DWORD tamanhos[] = {0, 12, 16, 20, 28, 31, 32, 33};
#define MOSTRAR() (printf(" %lx %lx %lx", v.dwNLSVersion, v.dwDefinedVersion, v.dwEffectiveId), bytes((unsigned char *)&v.guidCustomVersion, 16))
    for (int i = 0; i < sizeof nomes / sizeof *nomes; i++) { memset(&v, 0, sizeof v); v.dwNLSVersionInfoSize = 32; VER(GetNLSVersionEx(1, nomes[i], &v)); if (r) MOSTRAR(); }
    for (int i = 0; i < 8; i++) { memset(&v, 0xaa, sizeof v); v.dwNLSVersionInfoSize = tamanhos[i]; VER(GetNLSVersionEx(1, L"pt-BR", &v)); MOSTRAR(); }
    VER(GetNLSVersionEx(0, L"pt-BR", &v)); VER(GetNLSVersionEx(2, L"pt-BR", &v)); w.dwNLSVersionInfoSize = 12; VER(GetNLSVersion(1, 0x9999, &w)); VER(GetNLSVersion(2, 0x409, &w)); VER(GetNLSVersion(1, 0x409, &w)); printf("%lx %lx\n", w.dwNLSVersion, w.dwDefinedVersion);
    // Os quatro códigos que querem dizer "o idioma da pessoa" dependem da máquina.
    for (DWORD id = 1; id < 0x80000; id++) if (id != 0x400 && id != 0x800 && id != 0xc00) { v.dwNLSVersionInfoSize = 32; if (GetNLSVersion(1, id, (NLSVERSIONINFO *)&v)) printf("%lx: %lx %x\n", id, v.dwEffectiveId, v.guidCustomVersion.Data1); }
    int antes = -1; for (DWORD x = 0; x < 0x100000; x += 0x10) { memset(&v, 0, sizeof v); v.dwNLSVersionInfoSize = 32; v.dwNLSVersion = v.dwDefinedVersion = x; r = IsValidNLSVersion(1, L"en-US", &v); if (r != antes) printf("%lx %x %d\n", x, r, IsNLSDefinedString(1, 0, (NLSVERSIONINFO *)&v, L"a", 1)); antes = r; }
    v.dwNLSVersionInfoSize = 32; VER(GetNLSVersionEx(1, L"en-US", &v)); VER(IsValidNLSVersion(1, L"fr-FR", &v)); v.guidCustomVersion.Data1 = 99; VER(IsValidNLSVersion(1, L"fr-FR", &v)); v.guidCustomVersion.Data1 = 0; VER(IsValidNLSVersion(1, L"fr-FR", &v)); v.guidCustomVersion.Data1 = 1; v.guidCustomVersion.Data2 = 1; VER(IsValidNLSVersion(1, L"fr-FR", &v));
    v.guidCustomVersion.Data2 = 0x57ee; VER(IsValidNLSVersion(2, L"en-US", &v)); VER(IsValidNLSVersion(1, L"zz-abc", &v)); v.dwNLSVersionInfoSize = 20; VER(IsValidNLSVersion(1, L"en-US", &v)); v.dwNLSVersionInfoSize = 32;
#define DEF(s, n) VER(IsNLSDefinedString(1, 0, (NLSVERSIONINFO *)&v, s, n))
    DEF(L"a", 1); DEF(L"a", -1); DEF(L"a", 0); DEF(NULL, 1); DEF(L"a\xd800", 2); DEF(L"\xd801\xdc00", 2); DEF(L"\xdc00\xd800", 2); DEF(L"\xd8bf\xdfff", 2); DEF(L"\xd8c0\xdc00", 2); DEF(L"\xdb40\xdd01", 2); VER(IsNLSDefinedString(2, 0, (NLSVERSIONINFO *)&v, L"a", 1)); VER(IsNLSDefinedString(1, 1, (NLSVERSIONINFO *)&v, L"a", 1));
    for (unsigned u = 0, antes = 2; u < 65536; u++) { WCHAR l = (WCHAR)u; unsigned d = IsNLSDefinedString(1, 0, (NLSVERSIONINFO *)&v, &l, 1); if (d != antes) printf("%x %d\n", u, d); antes = d; }
}

// Textos de verdade de cada idioma: ordenados, procurados uns nos outros, e a chave de cada um.
static const WCHAR *palavras[] = {
    L"\x61\xe7\xe3o", L"acao", L"A\xc7\xc3O", L"avi\xe3o", L"aviao", L"\xe1gua", L"agua", L"\xc1gua", L"caf\xe9", L"cafe\x301", L"cafe", L"Caf\xe9s", L"co-op", L"coop", L"CO-OP", L"cote", L"cot\xe9", L"c\xf4te", L"c\xf4t\xe9", L"d'\x61gua", L"d\x2019\xe1gua",
    L"arquivo1.txt", L"arquivo2.txt", L"arquivo10.txt", L"arquivo 10.txt", L"arquivo_10.txt", L"arquivo-010.txt", L"Arquivo.TXT", L"nova pasta", L"Nova pasta (2)", L"Nova pasta (10)", L"$100", L"100%", L"1/2", L"\xbd", L"2\xb2", L"C#", L"C++", L"c", L"cz", L"ch", L"chleb", L"cukr", L"\x10d" L"aj", L"hora", L"llama", L"luz", L"lz",
    L"stra\xdfe", L"strasse", L"Stra\xdf" L"e", L"\xc4pfel", L"Apfel", L"Aepfel", L"\xf6l", L"oel", L"zebra", L"\xe5ngstr\xf6m", L"\xe6ble", L"\xf8re", L"aalborg", L"\xdeor", L"cs\xe1rda", L"ccsa", L"dzsungel", L"ggyek", L"sz\xf3", L"ssz\xe1", L"zsir", L"\x130stanbul", L"\x131rmak", L"istanbul", L"IRMAK",
    L"\x41c\x43e\x441\x43a\x432\x430", L"\x43c\x43e\x441\x43a\x432\x430", L"\x451\x436", L"\x435\x436", L"\x438\x439", L"\x456\x436\x430\x43a", L"\x391\x3b8\x3ae\x3bd\x3b1", L"\x3b1\x3b8\x3b7\x3bd\x3b1", L"\x3c3\x3bf\x3c6\x3cc\x3c2", L"\x5e9\x5dc\x5d5\x5dd", L"\x627\x644\x639\x631\x628\x64a\x629", L"\x627\x644\x639\x64e\x631\x64e\x628",
    L"\x915\x94d\x937", L"\x915\x916", L"\x939\x93f\x928\x94d\x926\x940", L"\xe40\xe01\xe48", L"\xe01\xe48\xe2d", L"\xe44\xe17\xe22", L"\xe08\xe31\xe19\xe17\xe23\xe4c", L"\x304b\x306a", L"\x30ab\x30ca", L"\xff76\xff85", L"\x304c\x306a", L"\x30ab\x30fc\x30c9", L"\x30ab\x3042\x30c9", L"\x4eba\x3005", L"\x4eba\x4eba", L"\x6771\x4eac", L"\x4eac\x90fd", L"\x5317\x4eac", L"\x4e2d\x56fd", L"\x4e2d\x570b", L"\x4e00", L"\x4e01",
    L"\xd55c\xad6d", L"\xd55c", L"\x1112\x1161\x11ab", L"\xac00\xb098\xb2e4", L"\x3131", L"\xd83d\xde00", L"\xd83d\xde01", L"\xd840\xdc00", L"\xfb01m", L"fim", L"\x2460", L"\x216b", L"xii", L"a\0b", L"\x200d" L"ab", L"\x1ea5m", L"a\x302\x301m", L"\x1ea1m"};
static const WCHAR *idiomas[] = {L"", L"en-US", L"pt-BR", L"fr-FR", L"de-DE", L"de-DE_phoneb", L"es-ES", L"es-ES_tradnl", L"sv-SE", L"da-DK", L"nb-NO", L"fi-FI", L"is-IS", L"pl-PL", L"cs-CZ", L"sk-SK", L"hr-HR", L"hu-HU", L"hu-HU_technl", L"ro-RO", L"tr-TR", L"az-Latn-AZ", L"lt-LT", L"lv-LV", L"et-EE", L"vi-VN", L"ru-RU", L"uk-UA", L"kk-KZ", L"el-GR", L"he-IL", L"ar-SA", L"fa-IR", L"ur-PK", L"hi-IN", L"bn-BD", L"th-TH", L"lo-LA", L"km-KH", L"ka-GE", L"ka-GE_modern", L"ko-KR", L"ja-JP", L"ja-JP_radstr", L"zh-CN", L"zh-CN_stroke", L"zh-TW", L"zh-TW_pronun", L"zh-HK_radstr", L"zz-ZZ"};
#define PALAVRAS (sizeof palavras / sizeof *palavras)
static void textos(int parte) {
    DWORD opcoes[] = {0, 1, 2, 4, 8, 0x1000, 0x10, 0x20, 0x30, 0x30000, 0x30003, 0x8000001};
    for (int k = parte; k < sizeof idiomas / sizeof *idiomas; k += 8) for (int o = 0; o < 12; o++) {
        printf("%ls %lx\n", idiomas[k], opcoes[o]);
        for (int i = 0; i < PALAVRAS; i++) {
            unsigned char b[200]; int n = LCMapStringEx(idiomas[k], LCMAP_SORTKEY | opcoes[o], palavras[i], -1, (WCHAR *)b, 200, NULL, NULL, 0); printf("%d", i); bytes(b, n);
            for (int j = 0; j < PALAVRAS; j++) printf("%d", CompareStringEx(idiomas[k], opcoes[o], palavras[i], -1, palavras[j], -1, NULL, NULL, 0)); printf("\n");
            if (!(opcoes[o] & 0x1008)) for (int j = 0; j < PALAVRAS; j++) for (int f = 0; f < 2; f++) { int m = 0, r = FindNLSStringEx(idiomas[k], (f ? FIND_FROMEND : FIND_FROMSTART) | opcoes[o], palavras[i], -1, palavras[j], -1, &m, NULL, NULL, 0); if (r >= 0) printf(" %d:%d,%d", j, r, m); }
            printf("\n");
        }
    }
}

int main(int n, char **v) {
    const char *que = n > 1 ? v[1] : ""; int x = n > 2 ? atoi(v[2]) : 0;
    if (!strcmp(que, "maus")) maus();
    if (!strcmp(que, "versoes")) versoes();
    if (!strcmp(que, "textos")) textos(x);
    return 0;
}
