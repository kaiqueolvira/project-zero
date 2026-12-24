// Páginas de código, tipos e trocas de letra e normalização. Só usa as páginas que são uma tabela;
// as páginas padrão do sistema ficam de fora, porque mudam de máquina para máquina.
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <windows.h>

typedef unsigned long long u64;
static u64 soma;
static int ver; // com um argumento a mais, mostra as letras, para achar uma diferença
static void juntar(const void *p, int n) {
    for (int i = 0; i < n; i++) soma = (soma ^ ((const unsigned char *)p)[i]) * 1099511628211ull;
}
static void comecar(void) { soma = 14695981039346656037ull; }
static u64 estado;
static unsigned sorte(unsigned n) {
    estado = estado * 6364136223846793005ull + 1442695040888963407ull;
    return (unsigned)(estado >> 33) % n;
}
static WCHAR larga[400000], todas[65536], letras[200000];
static char curta[400000];

static int com_tabela(unsigned p) {
    return !(p >= 50220 && p <= 50229) && p != 52936 && p != 54936 && !(p >= 55000 && p <= 55004) && !(p >= 57002 && p <= 57011) && p < 65000 && IsValidCodePage(p);
}

// Cada conta soma o retorno, o erro e o que foi gravado.
static int alargar(unsigned p, DWORD o, const char *b, int n, int cabe) {
    memset(larga, 0xcc, (cabe + 4) * 2); SetLastError(0);
    int r = MultiByteToWideChar(p, o, b, n, larga, cabe), e = GetLastError();
    juntar(&r, 4); juntar(&e, 4); juntar(larga, (cabe + 4) * 2);
    return r;
}
static int estreitar(unsigned p, DWORD o, const WCHAR *l, int n, int cabe, const char *padrao) {
    BOOL usou = 7; memset(curta, 0xcc, cabe + 4); SetLastError(0);
    int r = WideCharToMultiByte(p, o, l, n, curta, cabe, padrao, &usou), e = GetLastError();
    juntar(&r, 4); juntar(&e, 4); juntar(&usou, 4); juntar(curta, cabe + 4);
    return r;
}

static void uma_pagina(unsigned p) {
    CPINFOEXW i; memset(&i, 0xcc, sizeof i);
    BOOL r = GetCPInfoExW(p, 0, &i); comecar(); juntar(&i, 18);
    printf("%u: %d maior %u padrao %x %u info %llx", p, r, i.MaxCharSize, i.UnicodeDefaultChar, i.CodePage, soma);
    comecar();
    for (DWORD o = 0; o < 18; o++)
        for (int b = 0; b < 256; b++) { char s[1] = {(char)b}; alargar(p, o, s, 1, 8); }
    printf(" sozinhos %llx", soma); comecar();
    for (int a = 128; a < 256; a++) {
        char s[2] = {(char)a}; if (i.MaxCharSize == 1) break;
        for (int b = 0; b < 256; b++) { s[1] = (char)b; alargar(p, 0, s, 2, 6); alargar(p, 8, s, 2, 6); alargar(p, 2, s, 2, 6); }
    }
    printf(" duplos %llx", soma);
    DWORD opcoes[] = {0, 0x400, 0x200, 0x210, 0x240, 0x600};
    for (int o = 0; o < 6; o++) {
        comecar(); for (int k = 0; k < 65536; k += 4096) estreitar(p, opcoes[o], todas + k, 4096, 20000, o & 1 ? "\x01" : NULL);
        printf(" %llx", soma);
    }
    printf("\n");
}

static const DWORD TROCAS[] = {2, 4, 0x100, 0x200, 0x800, 0x100000, 0x200000, 0x400000, 0x800000, 0x1000000, 0x2000000, 0x4000000};
static const WCHAR *IDIOMAS[] = {L"", L"pt-BR", L"tr-TR", L"az-Latn-AZ", L"en-US", NULL};

static int mapear(const WCHAR *idioma, DWORD o, const WCHAR *l, int n, int cabe) {
    memset(larga, 0xcc, (cabe + 4) * 2); SetLastError(0);
    int r = LCMapStringEx(idioma, o, l, n, larga, cabe, NULL, NULL, 0), e = GetLastError();
    juntar(&r, 4); juntar(&e, 4); juntar(larga, (cabe + 4) * 2);
    return r;
}
static int dobrar(DWORD o, const WCHAR *l, int n, int cabe) {
    memset(larga, 0xcc, (cabe + 4) * 2); SetLastError(0);
    int r = FoldStringW(o, l, n, larga, cabe), e = GetLastError();
    juntar(&r, 4); juntar(&e, 4); if (r) juntar(larga, r <= cabe ? r * 2 : 0); // depois do texto, o Windows deixa restos (D5)
    return r;
}

static void todas_as_letras(void) {
    int n = 0;
    for (unsigned c = 0x10000; c < 0x20000; c++)
        if ((c & 0xfffe) != 0xfffe) { letras[n++] = (WCHAR)(0xd7c0 + (c >> 10)); letras[n++] = (WCHAR)(0xdc00 | (c & 1023)); }
    for (DWORD t = 1; t <= 4; t *= 2) {
        comecar(); BOOL r = GetStringTypeW(t, todas, 65536, larga); juntar(larga, 131072);
        printf("tipo %lu: %d %llx", t, r, soma); GetStringTypeExW(0x409, t, letras, n, larga); juntar(larga, n * 2); printf(" %llx\n", soma);
    }
    for (int i = 0; i < 12; i++) {
        DWORD o = TROCAS[i] == 0x1000000 ? 0x1000100 : TROCAS[i];
        comecar(); for (int c = 0; c < 65536; c++) mapear(L"", o, todas + c, 1, 4);
        printf("troca %lx: %llx", o, soma); comecar(); int r = mapear(L"", o, letras, n, 200000); printf(" %d %llx\n", r, soma);
    }
    DWORD dobras[] = {0x10, 0x20, 0x40, 0x50, 0x80, 0x2000, 0x2010};
    for (int i = 0; i < 7; i++) {
        comecar(); for (int c = 0; c < 65536; c++) dobrar(dobras[i], todas + c, 1, 20);
        printf("dobra %lx: %llx", dobras[i], soma); comecar(); int r = dobrar(dobras[i], letras, n, 399000); printf(" %d %llx\n", r, soma);
    }
}

static void todas_as_opcoes(void) {
    static const WCHAR frase[] = {'A', 'b', 0xc1, 0x3042, 0x30ac, 0xff76, 0xff9e, 0xff21, 0x4e07, 0x842c, '-', 0x301, 'I', 'i', 0xd801, 0xdc28, 'q', 0xd835, 0xdc00, 'e'};
    for (int k = 0; k < 4096; k += 32) {
        comecar(); int certos = 0;
        for (int b = k; b < k + 32; b++) {
            DWORD o = 0; for (int i = 0; i < 12; i++) if (b >> i & 1) o |= TROCAS[i];
            int r = mapear(L"tr-TR", o, frase, 20, 60); certos += r != 0;
            if (ver && r) { printf("  %lx:", o); for (int i = 0; i < r; i++) printf(" %x", larga[i]); printf("\n"); }
        }
        printf("LCMap %d: %d %llx\n", k, certos, soma);
    }
    for (int k = 0; k < 0x4000; k += 0x200) {
        comecar(); int certos = 0; for (int o = k; o < k + 0x200; o++) certos += dobrar(o, frase, 20, 80) != 0;
        printf("Fold %x: %d %llx\n", k, certos, soma);
    }
    unsigned p[] = {1252, 932, 42, 65001};
    for (int i = 0; i < 4; i++) {
        comecar(); int a = 0, b = 0;
        for (int o = 0; o < 0x1000; o++) { a += alargar(p[i], o, "AbC", 3, 9) != 0; b += estreitar(p[i], o, L"AbC", 3, 9, NULL) != 0; }
        for (int j = 12; j < 32; j++) { alargar(p[i], 1u << j, "AbC", 3, 9); estreitar(p[i], 1u << j, L"AbC", 3, 9, NULL); }
        printf("pagina %u: %d %d %llx\n", p[i], a, b, soma);
    }
}

#define VER(x) (SetLastError(0), r = (x), printf("%d: %d %lu\n", __LINE__, r, GetLastError()))
static void maus(void) {
    int r; WCHAR l[8] = L"Ab\xe1"; char c[8] = "Ab\xe1"; WCHAR *lc = (WCHAR *)c; CPINFO i; CPINFOEXW x; BOOL usou = 5;
    VER(IsValidCodePage(42)); VER(IsValidCodePage(0)); VER(IsValidCodePage(1200)); VER(IsValidCodePage(12345)); VER(IsValidCodePage(65537)); VER(IsValidCodePage(1252));
    VER(GetCPInfo(1252, NULL)); VER(GetCPInfo(42, &i)); VER(GetCPInfo(12345, &i)); VER(GetCPInfo(2, &i)); VER(GetCPInfoExW(1252, 1, &x)); VER(GetCPInfoExW(12345, 1, &x)); VER(GetCPInfoExW(1252, 0, NULL));
    VER(MultiByteToWideChar(1252, 0, NULL, 2, larga, 9)); VER(MultiByteToWideChar(1252, 0, c, 0, larga, 9)); VER(MultiByteToWideChar(1252, 0, c, 2, NULL, 9)); VER(MultiByteToWideChar(1252, 0, c, 2, NULL, 0));
    VER(MultiByteToWideChar(1252, 0, c, 2, larga, -1)); VER(MultiByteToWideChar(1252, 0, c, -7, larga, 9)); VER(MultiByteToWideChar(12345, 99, c, 2, larga, 9)); VER(MultiByteToWideChar(1252, 0, c, 2, lc, 4)); VER(MultiByteToWideChar(2, 0, c, -1, larga, 9));
    VER(WideCharToMultiByte(1252, 0, NULL, 2, curta, 9, NULL, NULL)); VER(WideCharToMultiByte(1252, 0, l, 0, curta, 9, NULL, NULL)); VER(WideCharToMultiByte(1252, 0, l, 2, NULL, 9, NULL, NULL)); VER(WideCharToMultiByte(1252, 0, l, 2, NULL, 0, NULL, NULL));
    VER(WideCharToMultiByte(1252, 0, l, 2, curta, -1, NULL, NULL)); VER(WideCharToMultiByte(1252, 0, l, -7, curta, 9, NULL, NULL)); VER(WideCharToMultiByte(1252, 0, l, 2, (char *)l, 4, NULL, NULL)); VER(WideCharToMultiByte(1252, 0, l, 3, curta, 2, NULL, &usou)); VER(usou);
    VER(WideCharToMultiByte(42, 0, l, 2, curta, 9, "_", NULL)); VER(WideCharToMultiByte(42, 0, l, 2, curta, 9, NULL, &usou)); VER(WideCharToMultiByte(42, 0, L"\xf041\xf0ff\x1f", 3, curta, 9, NULL, NULL)); VER(WideCharToMultiByte(42, 0, L"\xf041\xf0ff\x1f", 3, curta, 2, NULL, NULL)); VER(WideCharToMultiByte(42, 0, L"\xf041", 1, curta, 9, "_", NULL)); VER(WideCharToMultiByte(42, 1, L"\xf041", 1, curta, 9, "_", NULL)); VER(MultiByteToWideChar(42, 0, "a\x1f\xff", 4, larga, 3)); VER(MultiByteToWideChar(42, 0, "a\x1f\xff", 4, larga, 4));
    VER(GetStringTypeW(1, NULL, 2, larga)); VER(GetStringTypeW(1, l, 0, larga)); VER(GetStringTypeW(1, l, 2, NULL)); VER(GetStringTypeW(1, l, 2, l)); VER(GetStringTypeW(3, l, 2, larga)); VER(GetStringTypeW(0, l, 2, larga)); VER(GetStringTypeW(3, l, 0, larga)); VER(GetStringTypeW(1, l, -9, larga)); VER(larga[3]);
    VER(LCMapStringW(0x409, 0x100, NULL, 2, larga, 9)); VER(LCMapStringW(0x409, 0x100, l, 0, larga, 9)); VER(LCMapStringW(0x409, 0x100, l, 2, NULL, 9)); VER(LCMapStringW(0x409, 0x100, l, 2, NULL, 0)); VER(LCMapStringW(0x409, 0x100, l, 3, larga, 2)); VER(larga[1]); VER(LCMapStringW(0x409, 0x100, l, -5, larga, 9)); VER(LCMapStringW(0x409, 0x100, l, 2, larga, -1)); VER(LCMapStringW(0x409, 0, l, 2, larga, 9)); VER(LCMapStringW(0x409, 0, l, 0, larga, 9)); VER(LCMapStringW(0x409, 0x80, l, 2, l, 9));
    DWORD lugar[] = {0x100, 0x200, 0x300, 0x1000100, 0x800, 0x100000, 0x200000, 0x400000, 0x800000, 0x2000000, 0x4000000, 2, 0x900};
    for (int k = 0; k < 13; k++) { wcscpy(l, L"Ab\xe1"); VER(LCMapStringW(0x409, lugar[k], l, 3, l, 8)); VER(l[1]); }
    VER(LCMapStringEx(L"isto nao existe", 0x100, l, 2, larga, 9, NULL, NULL, 0)); VER(LCMapStringEx(NULL, 0x100, l, 2, larga, 9, NULL, NULL, 0)); VER(LCMapStringEx(L"EN-us", 0x100, l, 2, larga, 9, NULL, NULL, 0));
    DWORD id[] = {0, 0x400, 0x800, 0x7f, 0x409, 0x41f, 0x42c, 0x416, 0x10407}; for (int k = 0; k < 9; k++) { VER(LCMapStringW(id[k], 0x1000100, L"I", 1, larga, 9)); VER(larga[0]); }
    VER(FoldStringW(0x10, NULL, 2, larga, 9)); VER(FoldStringW(0x10, l, 0, larga, 9)); VER(FoldStringW(0x10, l, 2, NULL, 9)); VER(FoldStringW(0x40, L"\xe1", 1, NULL, 0)); VER(FoldStringW(0x40, L"\xe1", 1, larga, 1)); VER(FoldStringW(0x10, l, 2, larga, -1)); VER(FoldStringW(0x10, l, -4, larga, 9)); VER(FoldStringW(0x10, l, 2, l, 8)); VER(FoldStringW(0, l, 0, larga, 9)); VER(FoldStringW(0x40, L"a\xd800", 2, larga, 9)); VER(FoldStringW(0x40, L"\xffff", 1, larga, 9)); VER(FoldStringW(0x80, L"a\xd800", 2, larga, 9));
}

// Letras que se combinam entre si, para o sorteio encontrar os casos difíceis.
static WCHAR letra(void) {
    static const WCHAR boas[] = L"AaBbEeIiOoUu'- 01\x301\x300\x302\x303\x308\x323\x327\x328\x30a\x309\x345\x334\x3099\x309a\xc1\xe1\xe2\xc7\x1ea1\x1c4\x1c5\x1c6\xdf\x130\x131\x391\x3b1\x3c5\x1f00\x1100\x1112\x1161\x1175\x11a8\x11c2\xac00\xac01\xd7a3\x304b\x306f\x30cf\x30ab\xff76\xff8a\xff9e\xff9f\xfb01\x2460\xbd\xb2\x4e00\x4e07\x842c\xff21\xff1f\xd801\xdc00\xdc28\xd835\xdc01\x915\x93c\x94d";
    switch (sorte(8)) {
    case 0: return (WCHAR)sorte(65536);
    case 1: return (WCHAR)(1 + sorte(0x500));
    case 2: return (WCHAR)(0x300 + sorte(0x70));
    default: return boas[sorte(sizeof boas / 2 - 1)];
    }
}
static void mostrar(int de_letras, int cabe, const WCHAR *l, int n, const char *padrao) {
    if (!ver) return;
    printf("  de"); for (int i = 0; i < n; i++) printf(" %x", l[i]);
    printf(" cabe %d padrao %s:", cabe, padrao ? padrao : "-");
    for (int i = 0; i < cabe + 4 && i < 40; i++) if (de_letras) printf(" %x", larga[i]); else printf(" %x", (unsigned char)curta[i]);
    printf("\n");
}
static void sortear(unsigned semente) {
    static const unsigned paginas[] = {437, 850, 874, 932, 936, 949, 950, 1250, 1251, 1252, 1253, 1255, 1258, 1361, 10001, 10005, 10021, 20261, 20269, 20932, 28592, 37, 65001};
    static const char *padroes[] = {NULL, NULL, "_", "?", "\x81" "E", "\xc1", ""};
    estado = semente * 7919ull + 13; WCHAR l[24]; char c[24];
    for (int k = 0; k < (ver ? 6000 : 40000); k++) {
        int n = 1 + sorte(12), que = sorte(4); DWORD o = 0; comecar();
        for (int i = 0; i < n; i++) l[i] = letra();
        if (k % 100 == 0) printf("bloco %d\n", k / 100);
        if (que == 0) {
            unsigned p = paginas[sorte(23)]; if (sorte(2)) for (int i = 0; i < n; i++) c[i] = (char)sorte(256); else for (int i = 0; i < n; i++) c[i] = (char)(sorte(3) ? 129 + sorte(126) : sorte(128));
            o = sorte(16); int cabe = sorte(4) ? 40 : 1 + sorte(12), r = alargar(p, o, c, n, cabe); printf("%d MB %u %lx %d %llx\n", k, p, o, r, soma);
            for (int i = 0; i < n; i++) l[i] = (unsigned char)c[i]; mostrar(1, cabe, l, n, NULL);
        } else if (que == 1) {
            unsigned p = paginas[sorte(23)]; if (sorte(3)) o = 0x200 | sorte(8) << 4; if (!sorte(3)) o |= 0x400; if (!sorte(8)) o |= 0x80;
            const char *padrao = padroes[sorte(7)]; int cabe = sorte(4) ? 60 : 1 + sorte(12);
            // Aqui o Windows pode gravar além do espaço dado (D6 da spec): sem aperto, os dois são iguais.
            if ((o & 0x250) == 0x240 && padrao) cabe = 60;
            int r = estreitar(p, o, l, n, cabe, padrao); printf("%d WC %u %lx %d %llx\n", k, p, o, r, soma); mostrar(0, cabe, l, n, padrao);
        } else if (que == 2) {
            int quantas = 1 + sorte(3); for (int i = 0; i < quantas; i++) o |= TROCAS[sorte(12)];
            const WCHAR *idioma = IDIOMAS[sorte(6)]; int cabe = sorte(4) ? 60 : 1 + sorte(12), r = mapear(idioma, o, l, n, cabe); printf("%d LC %lx %d %llx\n", k, o, r, soma); mostrar(1, cabe, l, n, NULL);
        } else {
            static const DWORD dobras[] = {0x10, 0x20, 0x40, 0x50, 0x80, 0x90, 0xa0, 0xc0, 0x2000, 0x2010, 0x2080, 0x30, 0xd0, 0x2090};
            o = dobras[sorte(14)]; int cabe = sorte(4) ? 80 : 1 + sorte(12), r = dobrar(o, l, n, cabe); printf("%d FS %lx %d %llx\n", k, o, r, soma); mostrar(1, cabe, l, n, NULL);
        }
    }
}

// Cada letra seguida de cada sinal, na largura cheia e na volta com os acentos juntados.
static void composicao(void) {
    static const WCHAR sinais[] = {0x300, 0x301, 0x303, 0x308, 0x323, 0x327, 0x335, 0x338, 0x340, 0x344, 0x345, 0x93c, 0x1161, 0x11a8, 0x3099, 0x309b, 0x309c, 0xff9e, 0xff9f, 0x314f, 0xffc2, 0x62};
    for (int s = 0; s < 22; s++) {
        comecar(); int certos = 0;
        for (int k = 0; k < 65536; k += 4096) {
            for (int i = 0; i < 4096; i++) { letras[i * 3] = todas[k + i]; letras[i * 3 + 1] = sinais[s]; letras[i * 3 + 2] = 1; }
            certos += mapear(L"", 0x800000, letras, 12288, 20000); certos += estreitar(1252, 0x200, letras, 12288, 30000, NULL); certos += estreitar(949, 0x600, letras, 12288, 30000, NULL);
        }
        printf("sinal %x: %d %llx\n", sinais[s], certos, soma);
    }
    // Todas as sequências curtas de começos, meios e fins de palavra.
    static const WCHAR partes[] = {'A', 'b', ' ', '1', '\'', 0x131, 0x301, 0x1c5, 0x130, 0x4e00, 0x2170, 0x24d0, 0x3c2, 'I', 'i', 0xd801, 0xdc28};
    DWORD opcoes[] = {0x300, 0x1000300, 0x800300, 0x400300};
    for (int o = 0; o < 4; o++) for (int i = 0; i < 17; i++) {
        comecar(); for (int k = 0; k < 17 * 17 * 17; k++) { WCHAR l[4] = {partes[i], partes[k % 17], partes[k / 17 % 17], partes[k / 289]}; mapear(k & 1 ? L"tr-TR" : L"", opcoes[o], l, 4, 12); mapear(k & 1 ? L"" : L"tr-TR", opcoes[o], l, 3, 12); }
        printf("palavras %lx %x: %llx\n", opcoes[o], partes[i], soma);
    }
}

int main(int n, char **v) {
    for (int i = 0; i < 65536; i++) todas[i] = (WCHAR)i;
    const char *que = n > 1 ? v[1] : ""; unsigned x = n > 2 ? atoi(v[2]) : 0; ver = n > 3;
    if (!strcmp(que, "paginas")) { for (unsigned p = 0, i = 0; p < 65536; p++) if (com_tabela(p) && i++ % 4 == x) uma_pagina(p); }
    if (!strcmp(que, "letras")) todas_as_letras();
    if (!strcmp(que, "opcoes")) todas_as_opcoes();
    if (!strcmp(que, "maus")) maus();
    if (!strcmp(que, "composicao")) composicao();
    if (!strcmp(que, "sorteio")) sortear(x);
    return 0;
}
