/* Ordem, números, dinheiro e datas do idioma dito no argumento. */
#define _CRT_SECURE_NO_WARNINGS
#include <errno.h>
#include <locale.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <time.h>
#include <wchar.h>

static void larga(const wchar_t *t) { for (; *t; t++) printf(*t >= 32 && *t < 127 ? "%c" : "<%x>", *t); }
static void curta(const char *t) { for (; *t; t++) printf(*t >= 32 && *t < 127 ? "%c" : "<%02x>", (unsigned char)*t); }

static void ordem(void) {
    static const wchar_t *p[] = {L"", L"a", L"A", L"b", L"\u00e1", L"\u00c1", L"\u00e4", L"a-b", L"ab", L"co-op", L"coop", L"ch", L"cz", L"ll", L"\u00f1", L"n", L"\u00df", L"ss", L"\u0131", L"i", L"I", L"\u00e9", L"'", L"a b", L"a\u0301", L"\u0436", L"\u0416", L"\u3042", L"\u30a2", L"\u4e2d", L"\u00ad", L"a\u00ad", L"1", L"10", L"\u0660"};
    enum { N = sizeof p / sizeof *p };
    for (int i = 0; i < N; i++) {
        for (int k = 0; k < N; k++) printf("%c%c%c%c", "<=>"[(wcscoll(p[i], p[k]) > 0) - (wcscoll(p[i], p[k]) < 0) + 1], "<=>"[(_wcsicoll(p[i], p[k]) > 0) - (_wcsicoll(p[i], p[k]) < 0) + 1], "<=>"[(_wcsncoll(p[i], p[k], 1) > 0) - (_wcsncoll(p[i], p[k], 1) < 0) + 1], "<=>"[(_wcsnicoll(p[i], p[k], 2) > 0) - (_wcsnicoll(p[i], p[k], 2) < 0) + 1]);
        wchar_t c[300]; size_t n = wcsxfrm(c, p[i], 300); printf(" %zu ", n); for (size_t k = 0; k < n; k++) printf("%02x", c[k]); puts("");
    }
    static const char *b[] = {"", "a", "B", "\xe1", "\xc1", "\xc3\xa1", "\x82\xa0", "\xb3", "z", "\x81"};
    for (int i = 0; i < 10; i++) {
        for (int k = 0; k < 10; k++) { errno = 0; printf("%d,%d,%d ", strcoll(b[i], b[k]), _stricoll(b[i], b[k]), errno); }
        char c[300]; errno = 0; size_t n = strxfrm(c, b[i], 300); printf("%zu %d %zu\n", n, errno, strxfrm(c, b[i], 2));
    }
}
static void numeros(void) {
    struct lconv *l = localeconv();
    char *c[] = {l->decimal_point, l->thousands_sep, l->int_curr_symbol, l->currency_symbol, l->mon_decimal_point, l->mon_thousands_sep, l->positive_sign, l->negative_sign, l->grouping, l->mon_grouping};
    wchar_t *w[] = {l->_W_decimal_point, l->_W_thousands_sep, l->_W_int_curr_symbol, l->_W_currency_symbol, l->_W_mon_decimal_point, l->_W_mon_thousands_sep, l->_W_positive_sign, l->_W_negative_sign};
    for (int i = 0; i < 10; i++) { printf("["); curta(c[i]); printf("] "); }
    for (int i = 0; i < 8; i++) { printf("["); larga(w[i]); printf("] "); }
    printf("%d %d %d %d %d %d %d %d\n", l->int_frac_digits, l->frac_digits, l->p_cs_precedes, l->p_sep_by_space, l->n_cs_precedes, l->n_sep_by_space, l->p_sign_posn, l->n_sign_posn);
    printf("%.2f|%g|%e|%a|%#.0f|%010.3f\n", 1234.5, 2.5, 3.5, 1.5, 7.0, -1.25);
    wprintf(L"%.2f|%g|%#.0f\n", 1234.5, 2.5, 7.0);
    static const char *t[] = {"1.5x", "1,5x", "1/5x", ".5", ",5", "0x1.8", "0x1,8", "1.000,5", "1e2"};
    static const wchar_t *tl[] = {L"1.5x", L"1,5x", L"1/5x", L".5", L",5", L"0x1.8", L"0x1,8", L"1.000,5", L"1e2"};
    for (int i = 0; i < 9; i++) {
        char *f; wchar_t *g; double a = strtod(t[i], &f), b = wcstod(tl[i], &g), d = -1; int n = -1, r = sscanf(t[i], "%lf%n", &d, &n); float e = -1; int s = swscanf(tl[i], L"%f", &e);
        printf("%d %d %d %d | %d %d %d %d %d\n", (int)(a * 1000), (int)(f - t[i]), (int)(b * 1000), (int)(g - tl[i]), r, (int)(d * 1000), n, s, (int)(e * 1000));
    }
}
static void datas(void) {
    static const int d[][9] = {{7, 5, 14, 3, 1, 126, 2, 33, 0}, {0, 0, 0, 31, 11, 99, 5, 364, 0}, {59, 30, 9, 29, 8, 124, 0, 272, 0}, {1, 2, 23, 5, 4, 100, 5, 125, 0}, {1, 2, 12, 31, 1, 126, 5, 125, 0}, {1, 2, 3, 4, 5, -400, 6, 154, 0}, {61, 2, 24, 4, 12, 126, 6, 154, 0}, {1, 2, 3, 1, 0, 8100, 3, 0, 0}};
    static const wchar_t *m[] = {L"%x", L"%X", L"%c", L"%#x", L"%#c", L"%r", L"%a|%A|%b|%B|%p", L"%G-%V %D %T"};
    for (int i = 0; i < 8; i++) {
        struct tm t; memcpy(&t, d[i], sizeof t);
        for (int k = 0; k < 8; k++) {
            wchar_t b[200] = L"*"; char c[400] = "*", q[20]; errno = 0; size_t n = wcsftime(b, 200, m[k], &t); printf("%zu %d ", n, errno); larga(b);
            for (int j = 0; ; j++) { q[j] = (char)m[k][j]; if (!q[j]) break; }
            errno = 0; n = strftime(c, 400, q, &t); printf(" | %zu %d ", n, errno); curta(c); printf(" | %zu\n", wcsftime(b, 9, m[k], &t));
        }
    }
    for (int m = 0; m < 12; m++) { struct tm t = {1, 2, 13, 5 + m, m, 124, m % 7, m * 30}; wchar_t b[200]; wcsftime(b, 200, L"%#x|%b|%B|%a|%A", &t); larga(b); puts(""); }
}
static void nada(const wchar_t *a, const wchar_t *b, const wchar_t *c, unsigned d, uintptr_t e) { (void)a; (void)b; (void)c; (void)d; (void)e; }
int main(int n, char **v) {
    _set_invalid_parameter_handler(nada);
    const char *r = setlocale(LC_ALL, n > 1 ? v[1] : "C"); if (!r) return 1;
    puts(r); ordem(); numeros(); datas();
    setlocale(LC_ALL, "C"); setlocale(LC_CTYPE, "en-US");  /* a página ANSI daqui é outra (E1) */
    setlocale(LC_NUMERIC, v[n - 1]); setlocale(LC_TIME, v[n - 1]); numeros(); datas(); return 0;
}
