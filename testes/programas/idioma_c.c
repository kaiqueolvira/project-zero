/* Classes, caixa, conversões e leitura de texto num idioma, dito no argumento; ou os nomes que a `setlocale` aceita.
   As tabelas longas saem resumidas, um número a cada bloco. */
#include <ctype.h>
#include <errno.h>
#include <locale.h>
#include <mbctype.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <wchar.h>
#include <wctype.h>
_ACRTIMP int __cdecl ___mb_cur_max_func(void);
static unsigned conta;
static void soma(long long v) { conta = (conta ^ (unsigned)v ^ (unsigned)(v >> 32)) * 16777619u; }
static void resumo(const char *nome, int bloco) { printf(" %s%d:%08x", nome, bloco, conta); conta = 2166136261u; }
static void calado(const wchar_t *a, const wchar_t *b, const wchar_t *c, unsigned d, uintptr_t e) { printf(" <invalido>"); }
static void bytes(const void *p, int n) { for (int i = 0; i < n; i++) printf("%02x", ((const unsigned char *)p)[i]); }
static void letras(const wchar_t *p, int n) { for (int i = 0; i < n; i++) printf("%x ", p[i]); }

static void classes(void) {
    static const int m[] = {_UPPER, _LOWER, _DIGIT, _SPACE, _PUNCT, _CONTROL, _BLANK, _HEX, _ALPHA, _LEADBYTE, 0xffff};
    conta = 2166136261u;
    for (int c = -1; c < 256; c++) {
        for (int i = 0; i < 11; i++) soma(_isctype(c, m[i]));
        soma(!!isalpha(c) | !!isupper(c) << 1 | !!islower(c) << 2 | !!isdigit(c) << 3 | !!isspace(c) << 4 | !!ispunct(c) << 5 | !!isalnum(c) << 6 | !!isprint(c) << 7 | !!isgraph(c) << 8 | !!iscntrl(c) << 9 | !!isblank(c) << 10 | !!__iscsym(c) << 11 | !!__iscsymf(c) << 12);
        soma(toupper(c)); soma(tolower(c));
        if ((c & 31) == 31) resumo("b", c >> 5);
    }
    puts("");
    for (int c = 0; c < 65536; c++) {
        soma(!!iswalpha(c) | !!iswupper(c) << 1 | !!iswlower(c) << 2 | !!iswdigit(c) << 3 | !!iswspace(c) << 4 | !!iswpunct(c) << 5 | !!iswalnum(c) << 6 | !!iswprint(c) << 7 | !!iswgraph(c) << 8 | !!iswcntrl(c) << 9 | !!iswblank(c) << 10 | !!iswxdigit(c) << 11);
        soma(towupper(c)); soma(towlower(c));
        if ((c & 2047) == 2047) resumo("l", c >> 11);
    }
    puts("");
}
static void conversoes(void) {
    printf("maximo %d\n", ___mb_cur_max_func());
    for (int c = 0; c < 65536; c++) {
        char b[8] = "wwwwwww"; errno = 0;
        soma(wctomb(b, (wchar_t)c)); soma(errno); soma(b[0]); soma(b[1]); soma(b[2]);
        errno = 0; soma(wctob((wchar_t)c));
        if ((c & 4095) == 4095) resumo("c", c >> 12);
    }
    puts("");
    for (int a = 0; a < 256; a++) {
        for (int b = 0; b < 256; b += 5) {
            char t[4] = {(char)a, (char)b, 'A', 0}; wchar_t w = 0x7777, v[6] = {0};
            mbtowc(NULL, NULL, 0); errno = 0; soma(mbtowc(&w, t, 3)); soma(errno); soma(w);
            errno = 0; soma(mblen(t, 2)); mbtowc(NULL, NULL, 0);
            errno = 0; soma((int)mbstowcs(v, t, 5)); soma(errno); for (int i = 0; i < 5; i++) soma(v[i]);
        }
        soma(btowc(a));
        if ((a & 31) == 31) resumo("m", a >> 5);
    }
    puts("");
    static const wchar_t *largos[] = {L"abc", L"\u00e9a", L"a\u20acb", L"\u0101", L"\u0416x", L"a\u3042b", L"\U0001f600"};
    for (int i = 0; i < 7; i++) {
        char b[16] = "wwwwwwwwwwwwwww"; errno = 0; int r = (int)wcstombs(b, largos[i], 12);
        printf("%d %d ", r, errno); bytes(b, 12); errno = 0; r = snprintf(b, 16, "%ls|%lc", largos[i], largos[i][0]); printf(" / %d %d ", r, errno); if (r > 0) bytes(b, r);
        int q = 77; memset(b, 'w', 16); errno = 0; r = wctomb_s(&q, b, 8, largos[i][0]); printf(" / %d %d ", r, q); bytes(b, 9); puts("");
    }
}
static void textos(void) {
    static const char *t[] = {"AbZ", "a\xe9z", "A\xc9Z", "A\xc3\x89Z\xc3\xa9", "\xb1\xbf x", "a\x82\xa0""B", "\x83\x9f\x83\xbf", "\xff\xdf", "\xd2""a", "a\xc3"};
    for (int i = 0; i < 10; i++) {
        char b[16] = {0}; errno = 0; strcpy(b, t[i]); int r = _strupr_s(b, 16); printf("%d %d ", r, errno); bytes(b, 7);
        errno = 0; strcpy(b, t[i]); r = _strlwr_s(b, 16); printf(" %d %d ", r, errno); bytes(b, 7); puts("");
        for (int j = 0; j < 10; j++) printf("%d,%d,%d ", _stricmp(t[i], t[j]), _strnicmp(t[i], t[j], 2), _memicmp(t[i], t[j], 3)); puts("");
    }
    for (int c = 128; c < 65536; c++) {
        wchar_t w[2] = {(wchar_t)c, 0}; soma(_wcsicmp(w, L"\x01")); _wcsupr(w); soma(w[0]); w[0] = (wchar_t)c; _wcslwr(w); soma(w[0]);
        if ((c & 4095) == 4095) resumo("i", c >> 12);
    }
    puts("");
}
static void leitura(void) {
    static const unsigned zeros[] = {0x30, 0x660, 0x6f0, 0x966, 0xe50, 0x1810, 0xff10, 0x7c0, 0xb2, 0x2460};
    for (int i = 0; i < 10; i++) {
        wchar_t t[] = {0x3000, zeros[i] + 1, zeros[i] + 2, '.', zeros[i] + 5, 'e', zeros[i] + 1, 0}, *f; int n = -1; double d = -1;
        printf("%x: %ld", zeros[i], wcstol(t, &f, 10)); printf(" %d", (int)(f - t)); printf(" %g", wcstod(t, &f)); printf(" %d", (int)(f - t));
        int r = swscanf(t, L"%d", &n); printf(" %d %d", r, n); r = swscanf(t, L"%lf", &d); printf(" %d %g\n", r, d);
    }
    static const char *curtos[] = {"\xa0""5", "\x85""5", "a\xa0""b", "a\x80", "a\xe9""b", "a\xc3\xa9""b", "\x82\xa0x", "\xc3"};
    for (int i = 0; i < 8; i++) {
        int n = -1; wchar_t w[8] = {0}; char *f; errno = 0;
        printf("%ld", strtol(curtos[i], &f, 10)); printf(" %d", (int)(f - curtos[i])); int r = sscanf(curtos[i], "%d", &n); printf(" %d %d", r, n);
        errno = 0; r = sscanf(curtos[i], "%7ls", w); printf(" %d %d ", r, errno); letras(w, 5);
        memset(w, 0, 16); errno = 0; r = swprintf(w, 8, L"%hs", curtos[i]); printf(" %d ", r); if (r > 0) letras(w, 5); puts("");
    }
    static const wchar_t *largos[] = {L"a\u00e9", L"\u20acx", L"\u3042b", L"a\u0101"};
    for (int i = 0; i < 4; i++) { char b[12]; memset(b, 'w', 12); errno = 0; int r = swscanf(largos[i], L"%hs", b); printf("%d %d ", r, errno); bytes(b, 7); puts(""); }
}
static void arquivos(void) {
    static const wchar_t *grava[] = {L"a\u00e9b", L"a\u20acb", L"a\u0101b", L"a\u3042b", L"\u0394\u03b1", L"a\U0001f600b"};
    static const char *le[] = {"a\xe9""b\nc", "a\x80""b", "a\xff""b", "a\xc3\xa9""b", "a\x82\xa0""b", "a\x82", "\x82\nb", "a\x82\x01""b", "a\xf0\x9f\x98\x80""b", "a\xe2\x82\xac""b", "a\xe2", "a\xe2\x82", "a\xc3", "\xc3""b"};
    for (int i = 0; i < 6; i++) {
        FILE *f = fopen("a.txt", "w"); errno = 0; printf("%d", fputws(grava[i], f)); printf(" %d", errno); for (int k = 0; grava[i][k]; k++) printf(" %x", fputwc(grava[i][k], f)); fclose(f);
        char b[32]; f = fopen("a.txt", "rb"); int n = (int)fread(b, 1, 32, f); fclose(f); printf(" "); bytes(b, n); puts("");
    }
    for (int i = 0; i < 14; i++) {
        FILE *f = fopen("a.txt", "wb"); fwrite(le[i], 1, strlen(le[i]), f); fclose(f);
        f = fopen("a.txt", "r"); wchar_t b[12] = {0}; errno = 0; int r = !!fgetws(b, 10, f); printf("%d %d %d ", r, errno, ferror(f)); letras(b, 6); fclose(f);
        f = fopen("a.txt", "r"); errno = 0; for (int k = 0; k < 6; k++) printf(" %x", fgetwc(f)); printf(" %d %d\n", errno, !!feof(f)); fclose(f);
    }
    remove("a.txt");
}
static void nomes(void) {
    static const char *t[] = {"C", "pt-BR", "pt_BR", "hi-IN", "ka-GE", "sr-Latn-RS", "en-US.1252", "pt-BR.utf8", "pt-BR.65001", "polish", "Polish_Poland", "POLISH_poland.852", "german", "german-swiss", "deu", "enu_GBR", "french_brazil", "norwegian_sjm", "malay_india",
        "chinese", "chinese_hkg", "chinese-traditional", "japanese", "usa", "english_us.850", "english_nz", "english_xx", "xx_Brazil", "_Brazil", "russian.1251", "russian.99999", "russian.0", "russian.65000", "ptb.OCP", "polish.ACP", "ptb.", "portuguese.", "ptb.utf8", "luo", "asu_tza", "bengali", "bengali_finland", "english_kna", "zz-ZZ", "xx", "POSIX", "C.utf8", "LC_CTYPE=polish;LC_TIME=C"};
    for (int i = 0; i < (int)(sizeof t / sizeof *t); i++) {
        setlocale(LC_ALL, "C"); const char *r = setlocale(LC_ALL, t[i]); printf("%s = %s %u\n", t[i], r ? r : "nulo", ___lc_codepage_func());
    }
    setlocale(LC_ALL, "C"); printf("%s\n", setlocale(LC_TIME, "russian")); printf("%s\n", setlocale(LC_ALL, NULL)); wprintf(L"%ls\n", _wsetlocale(LC_CTYPE, L"japanese")); printf("%s\n", setlocale(LC_ALL, NULL));
}
int main(int n, char **v) {
    _set_invalid_parameter_handler(calado); conta = 2166136261u;
    if (n < 2) { nomes(); return 0; }
    const char *r = setlocale(LC_ALL, v[1]); printf("%s\n", r ? r : "nulo"); if (!r) return 1;
    setlocale(LC_NUMERIC, "C");  /* a vírgula decimal ainda não segue o idioma */
    classes(); conversoes(); textos(); leitura(); arquivos(); return 0;
}
