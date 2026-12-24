// Formatos (A06): datas, horas, durações, números, moedas e calendários de cada idioma.
#define WIN32_LEAN_AND_MEAN
#define _CRT_SECURE_NO_WARNINGS
#include <windows.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

static unsigned long long estado;
static unsigned sorte(unsigned n) { estado = estado * 6364136223846793005ull + 1442695040888963407ull; return (unsigned)(estado >> 33) % n; }
#define UM(...) (__VA_ARGS__)[sorte(sizeof(__VA_ARGS__) / sizeof *(__VA_ARGS__))]
#define VER(x) (SetLastError(0), r = (int)(x), printf("%d: %d %lu", __LINE__, r, GetLastError()))
#define DIZER(x) do { memset(b, 0xcc, sizeof b); VER(x); if (r) { printf(" "); por(b); } printf("\n"); } while (0)
#define DIZER_A(x) do { memset(a, 0xcc, sizeof a); VER(x); if (r) { printf(" "); bytes(a, r); } else printf("\n"); } while (0)

static WCHAR b[4000]; static char a[4000];
static void por(const WCHAR *t) { static char c[12000]; WideCharToMultiByte(CP_UTF8, 0, t, -1, c, sizeof c, NULL, NULL); for (char *d = c; *d; d++) if (*d == '\n') *d = '|'; fputs(c, stdout); }
static void bytes(const void *p, int n) { for (int i = 0; i < n; i++) printf("%02x", ((const unsigned char *)p)[i]); printf("\n"); }

static WCHAR nomes[1200][20]; static int quantos;
static BOOL CALLBACK guardar(LPWSTR n, DWORD f, LPARAM x) { (void)f; (void)x; wcscpy(nomes[quantos++], n); return TRUE; }
static const WCHAR *INVENTADOS[] = { L"en-SA", L"xx-YY", L"he-US", L"ar-XX", L"en-JP", L"pt-ZZ", L"xx", L"x-nada", L"fa-DE", L"de-Arab", L"he-Hebr-IL", L"th-Thai-US", L"ja-BR", L"!x-sys-default-locale" };
static const WCHAR *ESPECIAIS[] = { L"en-US", L"pt-BR", L"ja-JP", L"he-IL", L"fa-IR", L"ar-SA", L"ar-EG", L"ko-KR", L"th-TH", L"ru-RU", L"ca-ES", L"ff-Adlm-GN", L"hi-IN", L"km-KH", L"ug-CN", L"ja-JP_radstr" };
static const WCHAR *um_nome(void) { unsigned q = sorte(20); return q == 0 ? UM(INVENTADOS) : q < 7 ? UM(ESPECIAIS) : nomes[sorte(quantos)]; }

static void montar(WCHAR *m, const WCHAR **campos, int c, const WCHAR **entre, int e, int maior) {
    memset(m, 0, 300 * sizeof *m); for (int i = sorte(maior) + 1; i--;) wcscat(m, sorte(100) < 58 ? campos[sorte(c)] : entre[sorte(e)]);
}
#define MONTAR(m, c, e, maior) montar(m, c, sizeof c / sizeof *c, e, sizeof e / sizeof *e, maior)

static void datas(void) {
    static const WCHAR *C[] = { L"d", L"dd", L"ddd", L"dddd", L"M", L"MM", L"MMM", L"MMMM", L"y", L"yy", L"yyy", L"yyyy", L"yyyyy", L"g", L"gg" }, *E[] = { L" ", L"/", L"'x'", L"' '", L"年", L"'年'", L" de ", L"''", L"-", L"'", L"h", L"\x200f" };
    static const DWORD O[] = { 0, 4, 0x10, 0x20, 0x40, 0x44, 0x14, 0x40000000 }, T[] = { 0, 1, 2, 8 }; WCHAR m[300];
    for (int i = 0; i < 25000; i++) {
        const WCHAR *n = um_nome(); int sem = !sorte(3); DWORD o = UM(O) | (sem ? UM(T) : 0); MONTAR(m, C, E, 9);
        SYSTEMTIME t = { 0 }; t.wYear = (WORD)(sorte(2) ? 1860 + sorte(230) : sorte(2) ? 1600 + sorte(700) : 1601 + sorte(sorte(5) ? 8500 : 29300)); t.wMonth = (WORD)(sorte(100) ? 1 + sorte(12) : 13); t.wDay = (WORD)(1 + sorte(sorte(20) ? 28 : 32)); t.wDayOfWeek = (WORD)sorte(7);
        SetLastError(0); int r = GetDateFormatEx(n, o, &t, sem ? NULL : m, b, 300, NULL); printf("%d ", r); por(n); printf(" %lx %d-%d-%d [", o, t.wYear, t.wMonth, t.wDay); por(sem ? L"" : m); printf("] "); if (r) por(b); else printf("%lu", GetLastError()); printf("\n");
    }
}

static void horas(void) {
    static const WCHAR *C[] = { L"h", L"hh", L"hhh", L"H", L"HH", L"m", L"mm", L"s", L"ss", L"t", L"tt", L"ttt", L"tttt" }, *E[] = { L" ", L":", L"'q'", L"' '", L"z", L"'m'", L"''", L"  ", L"' q '", L"'", L"\x200f", L"时" }; WCHAR m[300];
    for (int i = 0; i < 30000; i++) {
        const WCHAR *n = sorte(2) ? L"en-US" : um_nome(); int sem = !sorte(5); DWORD o = sorte(16) | (sorte(9) ? 0 : 0x40000000); MONTAR(m, C, E, 10);
        SYSTEMTIME t = { 0 }; t.wHour = (WORD)sorte(sorte(30) ? 24 : 26); t.wMinute = (WORD)sorte(sorte(30) ? 60 : 62); t.wSecond = (WORD)sorte(sorte(30) ? 60 : 63); t.wMilliseconds = (WORD)sorte(1003);
        SetLastError(0); int r = GetTimeFormatEx(n, o, &t, sem ? NULL : m, b, 300); printf("%d ", r); por(n); printf(" %lx %d:%d:%d.%d [", o, t.wHour, t.wMinute, t.wSecond, t.wMilliseconds); por(sem ? L"" : m); printf("] "); if (r) por(b); else printf("%lu", GetLastError()); printf("\n");
    }
}

static void duracoes(void) {
    static const WCHAR *C[] = { L"d", L"dd", L"dddd", L"h", L"hh", L"H", L"HHH", L"m", L"mm", L"s", L"ss", L"f", L"ff", L"fff", L"fffffff", L"fffffffff", L"fffffffffff" }, *E[] = { L" ", L":", L"'q'", L"' '", L"z", L".", L"''", L"'", L"M" }; WCHAR m[300];
    for (int i = 0; i < 25000; i++) {
        const WCHAR *n = um_nome(); int sem = !sorte(12), data = !sorte(5); ULONGLONG q = ((ULONGLONG)sorte(0x7fffffff) << 33 ^ (ULONGLONG)sorte(0x7fffffff) << 3 ^ sorte(8)) >> sorte(60); MONTAR(m, C, E, 9);
        SYSTEMTIME t = { (WORD)sorte(3000), (WORD)sorte(14), (WORD)sorte(9), (WORD)sorte(sorte(3) ? 32 : 65536), (WORD)sorte(sorte(9) ? 24 : 65536), (WORD)sorte(sorte(9) ? 60 : 65536), (WORD)sorte(sorte(9) ? 60 : 65536), (WORD)sorte(sorte(9) ? 1000 : 65536) }; if (data && sorte(9)) q = 0;
        SetLastError(0); int r = GetDurationFormatEx(n, 0, data ? &t : NULL, q, sem ? NULL : m, b, 300); printf("%d ", r); por(n); printf(" %d %llu %d %d:%d:%d.%d [", data, q, t.wDay, t.wHour, t.wMinute, t.wSecond, t.wMilliseconds); por(sem ? L"" : m); printf("] "); if (r) por(b); else printf("%lu", GetLastError()); printf("\n");
    }
}

static void numeros(void) {
    static WCHAR *S[] = { L".", L",", L"", L" ", L"ab", L"abc", L"abcd", L"'", L"٣", L"5", L"-", L"’" }, *M[] = { L"$", L"R$", L"", L"€", L"abcde", L"abcdef", L"abcdefghijkl", L"abcdefghijklm", L"kr.", L"-", L"a1" };
    static const UINT G[] = { 0, 3, 32, 30, 1, 10, 100, 321, 302, 9999, 3020, 9, 90, 10000, 20, 3200 }; WCHAR v[80];
    for (int i = 0; i < 25000; i++) {
        const WCHAR *n = um_nome(); int p = 0; if (!sorte(2)) v[p++] = '-'; for (int k = sorte(sorte(4) ? 9 : 40); k--;) v[p++] = (WCHAR)('0' + (sorte(3) ? sorte(10) : 9 * sorte(2))); if (sorte(3)) { v[p++] = '.'; for (int k = sorte(12); k--;) v[p++] = (WCHAR)('0' + (sorte(3) ? sorte(10) : 9 * sorte(2))); } if (!sorte(60)) v[p++] = UM(L" +-.,e٣"); v[p] = 0;
        NUMBERFMTW f = { sorte(sorte(20) ? 10 : 12), sorte(sorte(20) ? 2 : 3), UM(G), UM(S), UM(S), sorte(sorte(20) ? 5 : 7) }; if (sorte(3)) { f.lpDecimalSep = L"."; f.lpThousandSep = L","; }
        CURRENCYFMTW c = { f.NumDigits, f.LeadingZero, f.Grouping, f.lpDecimalSep, f.lpThousandSep, sorte(sorte(20) ? 16 : 18), sorte(sorte(20) ? 4 : 6), UM(M) }; int sem = !sorte(4);
        SetLastError(0); int r = GetNumberFormatEx(n, 0, v, sem ? NULL : &f, b, 400); printf("%d ", r); por(n); printf(" %d ", sem); por(v); printf(" %u %u %u %u [", f.NumDigits, f.LeadingZero, f.Grouping, f.NegativeOrder); por(f.lpDecimalSep); printf("|"); por(f.lpThousandSep); printf("] "); if (r) por(b); else printf("%lu", GetLastError());
        SetLastError(0); r = GetCurrencyFormatEx(n, 0, v, sem ? NULL : &c, b, 400); printf(" // %d %u %u ", r, c.NegativeOrder, c.PositiveOrder); por(c.lpCurrencySymbol); printf(" "); if (r) por(b); else printf("%lu", GetLastError()); printf("\n");
    }
}

static int ditos, limite = 1000;
static BOOL CALLBACK texto_e_calendario(LPWSTR t, CALID c, LPWSTR res, LPARAM x) { printf("{%s%lu ", res ? "?" : "", c); por(t); printf(" %d}", (int)x); return ++ditos < limite; }
static BOOL CALLBACK data_extra(LPWSTR t, CALID c, LPARAM x) { printf("{%lu ", c); por(t); printf(" %d}", (int)x); return ++ditos < limite; }
static BOOL CALLBACK hora_extra(LPWSTR t, LPARAM x) { printf("{"); por(t); printf(" %d}", (int)x); return ++ditos < limite; }
static BOOL CALLBACK so_texto(LPWSTR t) { printf("{"); por(t); printf("}"); return ++ditos < limite; }
static BOOL CALLBACK com_calendario(LPWSTR t, CALID c) { printf("{%lu ", c); por(t); printf("}"); return ++ditos < limite; }
static BOOL CALLBACK so_bytes(LPSTR t) { for (; *t; t++) printf("%02x", (unsigned char)*t); printf(" "); return ++ditos < limite; }
static BOOL CALLBACK bytes_calendario(LPSTR t, CALID c) { printf("%lu:", c); return so_bytes(t); }

static void calendarios(int parte) {
    int r; for (int i = parte; i < quantos; i += 8) {
        const WCHAR *n = nomes[i]; printf("== "); por(n); printf("\n");
        for (CALTYPE t = 1; t <= 0x3e; t++) { ditos = 0; printf("%lx ", t); VER(EnumCalendarInfoExEx(texto_e_calendario, n, ENUM_ALL_CALENDARS, NULL, t, 7)); printf("\n"); }
        for (CALTYPE t = CAL_SMONTHNAME1; t < CAL_SYEARMONTH; t++) { printf("g%lx ", t); VER(EnumCalendarInfoExEx(texto_e_calendario, n, ENUM_ALL_CALENDARS, NULL, t | CAL_RETURN_GENITIVE_NAMES, 0)); printf("\n"); }
        for (CALID c = 0; c < 25; c++) for (CALTYPE t = 1; t <= 0x3e; t++) {
            DWORD v = 0; SetLastError(0); r = GetCalendarInfoEx(n, c, NULL, t, b, 200, NULL); if (!r) { if (t == 1) printf("%lu sem %lu\n", c, GetLastError()); continue; }
            printf("%lu %lx %d ", c, t, r); por(b); if (GetCalendarInfoEx(n, c, NULL, t | CAL_RETURN_NUMBER, NULL, 0, &v)) printf(" =%lu", v); printf("\n");
        }
        for (DWORD o = 0; o < 0x90; o = o < 4 ? o + 1 : o * 2) { ditos = 0; printf("d%lx ", o); VER(EnumDateFormatsExEx(data_extra, n, o, 5)); printf("\n"); }
        for (DWORD o = 0; o < 5; o++) { ditos = 0; printf("t%lx ", o); VER(EnumTimeFormatsEx(hora_extra, n, o, 6)); printf("\n"); }
    }
}

// As funções que recebem código, e as de bytes.
static void listas(void) {
    static const CALID Q[] = { 1, 1, 1, 2, 3, 5, 6, 7, 8, 22, 23, ENUM_ALL_CALENDARS }; static const DWORD O[] = { 0, 1, 2, 8, 0x80, 0, 2, 3, 0x40000000, 0x40000002, 0x80000000, 0x40000008 };
    for (int i = 0; i < 2500; i++) {
        LCID l = sorte(20) ? LocaleNameToLCID(um_nome(), LOCALE_ALLOW_NEUTRAL_NAMES) : sorte(0x500); DWORD p = 0; GetLocaleInfoW(l, LOCALE_IDEFAULTANSICODEPAGE | LOCALE_RETURN_NUMBER, (WCHAR *)&p, 2); if (l == 0x1000 || !p) l = 0x409; CALID q = UM(Q); CALTYPE t = (sorte(20) ? 1 + sorte(0x3e) : sorte(0x50)) | UM((DWORD[]){ 0, 0, 0, 0x40000000, 0x80000000, 0x10000000, 0x20000000, 0x100 }); DWORD o = UM(O); int r; limite = sorte(5) ? 1000 : 2;
        printf("%lx %lu %lx %lx %d\n", l, q, t, o, limite); DWORD v = 0;
        // A página do sistema é outra no nosso: em bytes, ela não entra. Nas listas, pedir um número também leva a ela.
        #define SEM(x) ((x) & ~0x40000000)
        #define LISTA(x) (ditos = 0, VER(x), printf("\n"))
        LISTA(EnumCalendarInfoW(so_texto, l, q, t)); LISTA(EnumCalendarInfoExW(com_calendario, l, q, t)); LISTA(EnumCalendarInfoA(so_bytes, l, q, SEM(t) & ~CAL_RETURN_NUMBER)); LISTA(EnumCalendarInfoExA(bytes_calendario, l, q, SEM(t) & ~CAL_RETURN_NUMBER));
        LISTA(EnumDateFormatsW(so_texto, l, o)); LISTA(EnumDateFormatsExW(com_calendario, l, o)); LISTA(EnumDateFormatsA(so_bytes, l, SEM(o))); LISTA(EnumDateFormatsExA(bytes_calendario, l, SEM(o)));
        LISTA(EnumTimeFormatsW(so_texto, l, o)); LISTA(EnumTimeFormatsA(so_bytes, l, SEM(o)));
        int cabe = sorte(3) ? 300 : sorte(12); DIZER(GetCalendarInfoW(l, q, t, b, cabe, NULL)); DIZER_A(GetCalendarInfoA(l, q, SEM(t), a, cabe, NULL)); if (!r && cabe) bytes(a, cabe < 12 ? cabe : 12);
        VER(GetCalendarInfoW(l, q, t, NULL, 0, &v)); printf(" %lu\n", v); VER(GetCalendarInfoA(l, q, SEM(t) | CAL_RETURN_NUMBER, NULL, 0, &v)); printf(" %lu\n", v);
        SYSTEMTIME d = { (WORD)(1900 + sorte(170)), (WORD)(1 + sorte(12)), 0, (WORD)(1 + sorte(28)), (WORD)sorte(24), (WORD)sorte(60), (WORD)sorte(60), 0 }; DWORD od = UM((DWORD[]){ 0, 1, 2, 4, 6, 8, 0x10, 0x20, 0x40, 0x40000002, 0x40000040, 0x80000001 }), oh = sorte(16) | UM((DWORD[]){ 0, 0, 0x40000000, 0x80000000, 0x10 });
        DIZER(GetDateFormatW(l, od, &d, NULL, b, cabe)); DIZER_A(GetDateFormatA(l, SEM(od), &d, NULL, a, cabe)); if (!r && cabe) bytes(a, cabe < 12 ? cabe : 12); DIZER_A(GetDateFormatA(l, SEM(od), &d, "ddd \xe9' \x80\xc7'MMMM", a, 300));
        DIZER(GetTimeFormatW(l, oh, &d, NULL, b, cabe)); DIZER_A(GetTimeFormatA(l, SEM(oh), &d, NULL, a, cabe)); DIZER_A(GetTimeFormatA(l, SEM(oh), &d, "tt'\xe9\x80\xc7'h:m", a, 300));
        DIZER(GetDurationFormat(l, oh & 0xf0000000, &d, 0, NULL, b, cabe));
        char vv[30]; sprintf(vv, "%d.%d", (int)sorte(2000000) - 1000000, sorte(1000)); WCHAR vw[30]; for (int k = 0; k < 30; k++) vw[k] = (unsigned char)vv[k]; DWORD on = UM((DWORD[]){ 0, 0, 0, 0x40000000, 0x80000000, 1 });
        NUMBERFMTA fa = { sorte(4), 1, 3, UM((char *[]){ ".", "\xe9", "\x80", "", "\x82\xa0" }), UM((char *[]){ ",", "\xc7", "", "abcd" }), sorte(5) }; CURRENCYFMTA ca = { fa.NumDigits, 1, 3, fa.lpDecimalSep, fa.lpThousandSep, sorte(16), sorte(4), UM((char *[]){ "$", "\x80\x80", "", "\xe9" "bcde", "\x82\xa0\x82\xa0" }) };
        DIZER(GetNumberFormatW(l, on, vw, NULL, b, cabe)); DIZER(GetCurrencyFormatW(l, on, vw, NULL, b, cabe)); DIZER_A(GetNumberFormatA(l, SEM(on), vv, NULL, a, cabe)); DIZER_A(GetCurrencyFormatA(l, SEM(on), vv, NULL, a, cabe)); DIZER_A(GetNumberFormatA(l, SEM(on), vv, &fa, a, 300)); DIZER_A(GetCurrencyFormatA(l, SEM(on), vv, &ca, a, 300));
    }
}

static void maus(void) {
    int r; DWORD v = 0; SYSTEMTIME t = { 2026, 12, 0, 4, 15, 7, 9, 45 }, m = { 2026, 13, 0, 4, 25, 7, 9, 45 }; static WCHAR longo[600];
    #define TAMANHOS(x) for (int c = -1; c < 13; c++) { memset(b, 0xcc, 40); printf("%d ", c); VER(x); printf(" "); bytes(b, 28); }
    TAMANHOS(GetDateFormatEx(L"en-US", 0, &t, NULL, b, c, NULL)) TAMANHOS(GetTimeFormatEx(L"en-US", 0, &t, NULL, b, c)) TAMANHOS(GetDurationFormatEx(L"en-US", 0, &t, 0, NULL, b, c)) TAMANHOS(GetNumberFormatEx(L"en-US", 0, L"1234.5", NULL, b, c)) TAMANHOS(GetCurrencyFormatEx(L"en-US", 0, L"1234.5", NULL, b, c)) TAMANHOS(GetCalendarInfoEx(L"ru-RU", 1, NULL, CAL_SMONTHNAME1, b, c, NULL))
    TAMANHOS(GetDateFormatEx(L"en-US", 0, &t, L"", b, c, NULL)) TAMANHOS(GetDurationFormatEx(L"en-US", 0, &t, 0, L"", b, c))
    TAMANHOS(GetDateFormatA(0x409, 0, &t, NULL, (char *)b, c)) TAMANHOS(GetTimeFormatA(0x409, 0, &t, NULL, (char *)b, c)) TAMANHOS(GetNumberFormatA(0x409, 0, "1234.5", NULL, (char *)b, c)) TAMANHOS(GetCurrencyFormatA(0x409, 0, "1234.5", NULL, (char *)b, c)) TAMANHOS(GetCalendarInfoA(0x409, 1, CAL_SMONTHNAME1, (char *)b, c, NULL)) TAMANHOS(GetDateFormatA(0x409, 0, &t, "", (char *)b, c)) TAMANHOS(GetDateFormatA(0x411, 2, &t, NULL, (char *)b, c)) TAMANHOS(GetCalendarInfoA(0x411, 3, CAL_SCALNAME, (char *)b, c, NULL))
    for (int n = 0; n < 3; n++) for (int o = 0; o < 34; o++) {
        const WCHAR *l = n == 1 ? L"!!" : n == 2 ? NULL : L"en-US"; DWORD f = o < 32 ? 1u << o : o == 32 ? 0 : 3; NUMBERFMTW nf = { 2, 1, 3, L".", L",", 1 }; CURRENCYFMTW cf = { 2, 1, 3, L".", L",", 1, 1, L"$" }; if (n == 1 && o > 9) break;
        printf("-- %d %lx\n", n, f); DIZER(GetDateFormatEx(l, f, &t, NULL, b, 99, NULL)); DIZER(GetDateFormatEx(l, f, &t, L"d MMM", b, 99, NULL)); DIZER(GetDateFormatEx(l, f, &m, NULL, b, 99, NULL)); DIZER(GetDateFormatEx(l, f, &t, NULL, b, -1, NULL)); DIZER(GetDateFormatEx(l, f, &t, NULL, b, 3, NULL)); DIZER(GetDateFormatEx(l, f, &t, NULL, b, 99, L"x"));
        DIZER(GetTimeFormatEx(l, f, &t, NULL, b, 99)); DIZER(GetTimeFormatEx(l, f, &t, L"h:mm:ss tt", b, 99)); DIZER(GetTimeFormatEx(l, f, &m, NULL, b, 99)); DIZER(GetTimeFormatEx(l, f, &t, NULL, NULL, 9)); DIZER(GetTimeFormatEx(l, f, &t, NULL, b, 3));
        DIZER(GetDurationFormatEx(l, f, &t, 0, NULL, b, 99)); DIZER(GetDurationFormatEx(l, f, &t, 5, NULL, b, 99)); DIZER(GetDurationFormatEx(l, f, NULL, 5, L"f", b, 99)); DIZER(GetDurationFormatEx(l, f, NULL, 5, L"f", NULL, 9));
        DIZER(GetNumberFormatEx(l, f, L"-1", NULL, b, 99)); DIZER(GetNumberFormatEx(l, f, L"-1", &nf, b, 99)); DIZER(GetNumberFormatEx(l, f, L"x", NULL, b, 99)); DIZER(GetNumberFormatEx(l, f, L"1", NULL, b, 2)); DIZER(GetCurrencyFormatEx(l, f, L"-1", NULL, b, 99)); DIZER(GetCurrencyFormatEx(l, f, L"-1", &cf, b, 99)); DIZER(GetCurrencyFormatEx(l, f, L"x", NULL, b, 99));
        ditos = 0; VER(EnumTimeFormatsEx(hora_extra, l, f, 0)); printf("\n"); VER(EnumTimeFormatsEx(NULL, l, f, 0)); printf("\n"); VER(EnumDateFormatsExEx(data_extra, l, f, 0)); printf("\n"); VER(EnumDateFormatsExEx(NULL, l, f, 0)); printf("\n");
        for (int q = 0; q < 3; q++) { CALID c = q == 0 ? 1 : q == 1 ? 99 : ENUM_ALL_CALENDARS; VER(EnumCalendarInfoExEx(texto_e_calendario, l, c, NULL, f | 1, 0)); printf("\n"); VER(EnumCalendarInfoExEx(texto_e_calendario, l, c, NULL, f, 0)); printf("\n"); VER(EnumCalendarInfoExEx(NULL, l, c, NULL, f, 0)); printf("\n"); VER(EnumCalendarInfoExEx(texto_e_calendario, l, c, L"x", f, 0)); printf("\n");
            for (int k = 0; k < 8; k++) { DIZER(GetCalendarInfoEx(l, c, k & 4 ? L"x" : NULL, f | 1, k & 1 ? b : NULL, k & 1 ? 99 : 0, k & 2 ? &v : NULL)); printf("%lu ", v); DIZER(GetCalendarInfoEx(l, c, NULL, f | 2, k & 1 ? b : NULL, k & 4 ? 99 : 0, k & 2 ? &v : NULL)); } }
    }
    for (int n = 250; n < 260; n++) { for (int i = 0; i < n; i++) longo[i] = 'x'; longo[n] = 0; VER(GetDateFormatEx(L"en-US", 0, &t, longo, b, 999, NULL)); VER(GetTimeFormatEx(L"en-US", 0, &t, longo, b, 999)); VER(GetDurationFormatEx(L"en-US", 0, &t, 0, longo, b, 999)); memcpy(longo, L"MMMM", 8); VER(GetDateFormatEx(L"en-US", 0, &t, longo, b, 999, NULL)); VER(GetDateFormatEx(L"en-US", 0, &t, longo, NULL, 0, NULL)); memcpy(longo, L"H:mt", 8); VER(GetTimeFormatEx(L"en-US", 0, &t, longo, b, 999)); longo[0] = longo[n - 1] = '\''; VER(GetDateFormatEx(L"en-US", 0, &t, longo, b, 999, NULL)); printf("\n"); }
    VER(GetDateFormatEx(L"en-US", 0, NULL, L"yyyy-MM-dd", b, 99, NULL)); VER(GetTimeFormatEx(L"en-US", 0, NULL, L"HH:mm", b, 99)); VER(GetDurationFormatEx(L"en-US", 0, NULL, 0, NULL, b, 99)); VER(GetNumberFormatEx(L"en-US", 0, NULL, NULL, b, 99)); VER(GetCurrencyFormatEx(L"en-US", 0, NULL, NULL, b, 99)); VER(GetNumberFormatA(0x409, 1, NULL, NULL, a, 99)); printf("\n");
    NUMBERFMTW nf = { 2, 1, 3, NULL, L",", 1 }; CURRENCYFMTW cf = { 2, 1, 3, L".", L",", 1, 1, NULL }; VER(GetNumberFormatEx(L"en-US", 0, L"1", &nf, b, 99)); nf.lpDecimalSep = L"."; nf.lpThousandSep = NULL; VER(GetNumberFormatEx(L"en-US", 0, L"1", &nf, b, 99)); VER(GetCurrencyFormatEx(L"en-US", 0, L"1", &cf, b, 99)); printf("\n");
    static const LCID L[] = { 0, 0x400, 0x800, 0xc00, 0x1000, 0x1400, 0x1800, 0x7f, 0x16, 0x416, 0x9999, 0x10407, 0x40411, 0x409 };
    for (int i = 0; i < 14; i++) { printf("%lx ", L[i]); DIZER(GetDateFormatW(L[i], 2, &t, NULL, b, 99)); DIZER(GetTimeFormatW(L[i], 0, &t, NULL, b, 99)); DIZER(GetCalendarInfoW(L[i], 1, 2, b, 99, NULL)); DIZER(GetNumberFormatW(L[i], 0, L"1234567.891", NULL, b, 99)); DIZER(GetCurrencyFormatW(L[i], 0, L"1234567.891", NULL, b, 99)); DIZER(GetDurationFormat(L[i], 0, &t, 0, NULL, b, 99)); }
    VER(EnumCalendarInfoW(NULL, 0x409, 1, 1)); VER(EnumCalendarInfoA(NULL, 0x409, 1, 0x100)); VER(EnumDateFormatsW(NULL, 0x409, 3)); VER(EnumDateFormatsA(NULL, 0x9999, 1)); VER(EnumTimeFormatsW(NULL, 0x409, 3)); VER(EnumTimeFormatsA(NULL, 0x409, 2)); printf("\n");
}

// Todos os idiomas com código, com os textos do próprio idioma, em bytes.
static void em_bytes(void) {
    int r; SYSTEMTIME t = { 2026, 12, 0, 4, 15, 7, 9, 45 };
    for (int i = 0; i < quantos; i++) {
        LCID l = LocaleNameToLCID(nomes[i], LOCALE_ALLOW_NEUTRAL_NAMES); if (l == 0x1000) continue; por(nomes[i]); printf("\n");
        DWORD p = 0; GetLocaleInfoW(l, LOCALE_IDEFAULTANSICODEPAGE | LOCALE_RETURN_NUMBER, (WCHAR *)&p, 2); /* A página do sistema é outra no nosso. */ if (p) { DWORD f = 0; DIZER_A(GetDateFormatA(l, f | DATE_LONGDATE, &t, NULL, a, 300)); DIZER_A(GetTimeFormatA(l, f, &t, "tt h:mm", a, 300)); DIZER_A(GetNumberFormatA(l, f, "-1234567.891", NULL, a, 300)); DIZER_A(GetCurrencyFormatA(l, f, "-1234567.891", NULL, a, 300)); DIZER_A(GetCalendarInfoA(l, 1, f | CAL_SCALNAME, a, 300, NULL)); DIZER_A(GetDateFormatA(l, f | DATE_AUTOLAYOUT, &t, "d/M MMM", a, 300)); DIZER_A(GetDateFormatA(l, f | DATE_RTLREADING, &t, NULL, a, 300)); }
    }
}

int main(int argc, char **argv) {
    SetConsoleOutputCP(CP_UTF8); const char *q = argc > 1 ? argv[1] : "maus"; int n = argc > 2 ? atoi(argv[2]) : 1; estado = (unsigned long long)n * 0x9e3779b97f4a7c15ull;
    EnumSystemLocalesEx(guardar, 0, 0, NULL); printf("%d\n", quantos);
    if (!strcmp(q, "maus")) maus(); else if (!strcmp(q, "bytes")) em_bytes(); else if (!strcmp(q, "calendarios")) calendarios(n); else if (!strcmp(q, "datas")) datas(); else if (!strcmp(q, "horas")) horas(); else if (!strcmp(q, "duracoes")) duracoes(); else if (!strcmp(q, "numeros")) numeros(); else if (!strcmp(q, "listas")) listas();
    return 0;
}
