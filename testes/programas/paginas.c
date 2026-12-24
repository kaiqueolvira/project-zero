// Páginas de código com estado (F10): opções, espaço curto e toda letra. Os sorteios maiores, com o porquê de cada
// diferença, ficam em testes/diferencial/paginas.py.
#define WIN32_LEAN_AND_MEAN
#include <windows.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

static const unsigned paginas[] = {50220, 50221, 50222, 50225, 50227, 50229, 52936, 54936, 55000, 55001, 55002, 55003, 55004, 57002, 57003, 57004, 57005, 57006, 57007, 57008, 57009, 57010, 57011, 65000};
#define QUANTAS (sizeof paginas / sizeof *paginas)
static WCHAR larga[400000], texto[65536]; static char curta[800000];
static unsigned long long estado, soma;
static unsigned sorte(unsigned n) { estado = estado * 6364136223846793005ull + 1442695040888963407ull; return (unsigned)(estado >> 33) % n; }
static void somar(const void *p, int n) { const unsigned char *b = p; for (int i = 0; i < n; i++) soma = (soma ^ b[i]) * 1099511628211ull; }

// Cada conta soma o retorno, o erro e tudo o que foi gravado, com o que ficou intocado.
static int ler(unsigned p, DWORD o, const char *b, int n, int cabe) {
    memset(larga, 0xcc, (cabe + 4) * 2); SetLastError(0);
    int r[2] = {MultiByteToWideChar(p, o, b, n, larga, cabe)}; r[1] = GetLastError(); somar(r, 8); somar(larga, (cabe + 4) * 2); return r[0];
}
static int escrever(unsigned p, DWORD o, const WCHAR *l, int n, int cabe) {
    memset(curta, 0xcc, cabe + 4); SetLastError(0);
    int r[2] = {WideCharToMultiByte(p, o, l, n, curta, cabe, NULL, NULL)}; r[1] = GetLastError(); somar(r, 8); somar(curta, cabe + 4); return r[0];
}
#define VER(x) (SetLastError(0), r = (x), printf("%u %d: %d %lu\n", p, __LINE__, r, GetLastError()))

static void maus(unsigned p) {
    int r; char c[16]; WCHAR l[16]; BOOL usou = 7; CPINFO i; CPINFOEXW x;
    memset(&i, 0xaa, sizeof i); VER(GetCPInfo(p, &i)); for (int k = 0; k < sizeof i; k++) printf(" %02x", ((unsigned char *)&i)[k]); printf("\n");
    memset(&x, 0xaa, sizeof x); VER(GetCPInfoExW(p, 0, &x)); printf(" %u %x\n", x.CodePage, x.UnicodeDefaultChar); VER(GetCPInfoExW(p, 1, &x)); VER(IsValidCodePage(p));
    VER(IsDBCSLeadByteEx(p, 0x81)); printf(" guias"); for (int c = 0; c < 256; c++) if (IsDBCSLeadByteEx(p, (BYTE)c)) printf(" %02x", c); printf("\n");
    VER(MultiByteToWideChar(p, 0, NULL, 1, l, 9)); VER(MultiByteToWideChar(p, 0, "a", 0, l, 9)); VER(MultiByteToWideChar(p, 0, "a", 1, NULL, 9)); VER(MultiByteToWideChar(p, 0, "a", 1, l, -1)); VER(MultiByteToWideChar(p, 0, "ab", -1, l, 9)); VER(MultiByteToWideChar(p, 0, "ab", -5, l, 9)); VER(MultiByteToWideChar(p, 0, "ab", -1, NULL, 0));
    VER(MultiByteToWideChar(p, 0, (char *)l, 2, l, 9)); VER(MultiByteToWideChar(p, 0x100, "", 0, l, 9)); VER(MultiByteToWideChar(p, 0x100, "a", 1, l, -1));
    VER(WideCharToMultiByte(p, 0, NULL, 1, c, 9, NULL, NULL)); VER(WideCharToMultiByte(p, 0, L"a", 0, c, 9, NULL, NULL)); VER(WideCharToMultiByte(p, 0, L"a", 1, NULL, 9, NULL, NULL)); VER(WideCharToMultiByte(p, 0, L"a", 1, c, -1, NULL, NULL)); VER(WideCharToMultiByte(p, 0, L"ab", -1, c, 9, NULL, NULL)); VER(WideCharToMultiByte(p, 0, L"ab", -1, NULL, 0, NULL, NULL)); VER(WideCharToMultiByte(p, 0, (WCHAR *)c, 2, c, 9, NULL, NULL));
    VER(WideCharToMultiByte(p, 0, L"a", 1, c, 9, "x", NULL)); VER(WideCharToMultiByte(p, 0, L"a", 1, c, 9, NULL, &usou)); VER(WideCharToMultiByte(p, 0x1000, L"a", 1, c, 9, "x", NULL)); printf(" %d\n", usou);
    for (int k = 0; k < 32; k++) { VER(MultiByteToWideChar(p, 1u << k, "a", 1, l, 9)); VER(WideCharToMultiByte(p, 1u << k, L"a", 1, c, 9, NULL, NULL)); }
    VER(MultiByteToWideChar(p, 9, "a", 1, l, 9)); VER(WideCharToMultiByte(p, 0x480, L"a", 1, c, 9, NULL, NULL));
}

// Toda letra e todo par de bytes, sozinhos, e tudo num texto só.
static void tudo(unsigned p) {
    int recusa = p == 54936 || p / 1000 == 55; for (int i = 0; i < 65536; i++) texto[i] = (WCHAR)i;
    for (int f = 0; f <= recusa; f++) {
        soma = 0; int certas = 0;
        for (int u = 0; u < 65536; u++) { certas += escrever(p, f * 0x80, texto + u, 1, 16) != 0; if (u % 0x1000 == 0xfff) printf("%u letra %x: %d %llx\n", p, u >> 12, certas, soma); }
        for (int k = 0; k < 65536; k++) { char b[2] = {(char)(k >> 8), (char)k}; certas += ler(p, f * 8, b, 2, 8) != 0; if (k % 0x1000 == 0xfff) printf("%u par %x: %d %llx\n", p, k >> 12, certas, soma); }
    }
    soma = 0; int n = escrever(p, 0, texto, 65536, sizeof curta - 4); printf("%u todas: %d %llx", p, n, soma); static char volta[800000]; memcpy(volta, curta, n);
    printf(" %d", ler(p, 0, volta, n, 390000)); printf(" %llx\n", soma);
}

static const char *pedacos[] = {"\x1b(B", "\x1b(J", "\x1b(I", "\x1b$@", "\x1b$B", "\x1b$(D", "\x1b$)A", "\x1b$)C", "\x1b$)G", "\x1b$*H", "\x0e", "\x0f", "\x1b", "~{", "~}", "~~", "~\n", "!!", "0!", "\xb0\xa1", "\x81\x30\x81\x30", "\x90\x30\x81\x30", "\xe3\x32\x9a\x35", "\xe3\x32\x9a\x36", "\x1b" "e", "\x1b\x1b", "\xe8", "\xe9", "\xef\x43", "\xef\x40", "\xf0\xb8", "\xb3", "\xc9", "+", "+AOE", "A6Q", "+2D3eAA", "-", "a", " ", "\x80", "\xff"};
static const WCHAR letras[] = {'a', 0, ' ', '~', '+', '-', 10, 0x80, 0xe1, 0x4e00, 0x3042, 0xff71, 0xff9e, 0x7e8a, 0x4e02, 0xac00, 0x20ac, 0xd83d, 0xde00, 0xf8d8, 0x94d, 0x9cd, 0x200c, 0x200d, 0x964, 0x915, 0x958, 0x995, 0xb15, 0xc15};
// O texto acaba em zero porque o Windows, nas páginas indianas, espia a letra depois do fim.
static void sorteio(int parte) {
    for (int k = 0; k < QUANTAS; k++) {
        unsigned p = paginas[k]; int recusa = p == 54936 || p / 1000 == 55; estado = p * 100ull + parte; soma = 0;
        for (int i = 0; i < 20000; i++) {
            int n = 0, quantos = 1 + sorte(12), cabe = sorte(3) ? 90 : sorte(16), f = recusa && sorte(2);
            if (sorte(2)) { char b[80]; while (quantos--) { const char *q = pedacos[sorte(sizeof pedacos / sizeof *pedacos)]; if (!sorte(9)) b[n++] = (char)sorte(256); else { int t = (int)strlen(q); memcpy(b + n, q, t); n += t; } } b[n] = 0; ler(p, f * 8, b, n, cabe); }
            else { WCHAR l[16]; while (quantos--) l[n++] = sorte(4) ? letras[sorte(sizeof letras / sizeof *letras)] : (WCHAR)sorte(65536); l[n] = 0; escrever(p, f * 0x80, l, n, cabe); }
            if (i % 1000 == 999) printf("%u %d: %llx\n", p, i, soma);
        }
    }
}

int main(int n, char **v) {
    const char *que = n > 1 ? v[1] : ""; int x = n > 2 ? atoi(v[2]) : 0;
    if (!strcmp(que, "maus")) for (int k = 0; k < QUANTAS; k++) maus(paginas[k]);
    if (!strcmp(que, "maus")) { unsigned p = 65001; int r; CPINFOEXW i; VER(GetCPInfoExW(p, 1, &i)); VER(IsDBCSLeadByteEx(42, 0x81)); VER(IsDBCSLeadByteEx(12345, 0x81)); VER(IsDBCSLeadByte(0x81)); }
    if (!strcmp(que, "tudo")) for (int k = x; k < QUANTAS; k += 4) tudo(paginas[k]);
    if (!strcmp(que, "sorteio")) sorteio(x);
    return 0;
}
