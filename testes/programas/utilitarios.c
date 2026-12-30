// Chama os utilitários pelo nome: no Windows são os dele; no Linux, os nossos (U06).
// Do canal de erro só importa se houve mensagem, e a ajuda não aparece: os textos são nossos.
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <windows.h>
static HANDLE abre(const wchar_t *n, DWORD acesso, DWORD modo) {
    SECURITY_ATTRIBUTES s = {sizeof s, NULL, TRUE};
    return CreateFileW(n, acesso, FILE_SHARE_READ | FILE_SHARE_WRITE, &s, modo, 0, NULL);
}
static void grava(const wchar_t *n, const void *b, DWORD t) {
    HANDLE h = abre(n, GENERIC_WRITE, CREATE_ALWAYS); DWORD k; WriteFile(h, b, t, &k, NULL); CloseHandle(h);
}
static char lido[200000];
static DWORD le(const wchar_t *n) {
    HANDLE h = abre(n, GENERIC_READ, OPEN_EXISTING); DWORD k = 0; ReadFile(h, lido, sizeof lido - 1, &k, NULL); CloseHandle(h); lido[k] = 0; return k;
}
static BOOL cria(const wchar_t *linha, HANDLE e, HANDLE s, HANDLE r, PROCESS_INFORMATION *p) {
    wchar_t l[200]; wcscpy(l, linha); STARTUPINFOW i = {sizeof i}; i.dwFlags = STARTF_USESTDHANDLES; i.hStdInput = e; i.hStdOutput = s; i.hStdError = r;
    return CreateProcessW(NULL, l, NULL, NULL, TRUE, CREATE_NO_WINDOW, NULL, NULL, &i, p);
}
// Os nomes que o `where` cita entre aspas.
static void citados(DWORD n) {
    lido[n] = 0;
    for (char *a = strchr(lido, '"'), *f; a && (f = strchr(a + 1, '"')); a = strchr(f + 1, '"')) printf("citou %.*s\n", (int)(f - a - 1), a + 1);
}
// A pasta do teste muda de um sistema para o outro: vira `@`.
static DWORD sem_a_pasta(DWORD n) {
    char aqui[300]; WCHAR w[300]; GetCurrentDirectoryW(300, w); size_t t = WideCharToMultiByte(CP_ACP, 0, w, -1, aqui, 300, NULL, NULL) - 1;
    for (char *a; (a = strstr(lido, aqui)) && strlen(lido) == n;) { *a = '@'; memmove(a + 1, a + t, lido + n - a - t + 1); n -= (DWORD)t - 1; }
    return n;
}
static void roda(const wchar_t *linha) {
    HANDLE e = abre(L"entrada.bin", GENERIC_READ, OPEN_EXISTING), s = abre(L"saida.bin", GENERIC_WRITE, CREATE_ALWAYS), r = abre(L"erro.bin", GENERIC_WRITE, CREATE_ALWAYS);
    PROCESS_INFORMATION p; DWORD c = 0;
    printf("> %ls\n", linha);
    if (!cria(linha, e, s, r, &p)) { printf("nao criou %lu\n", GetLastError()); return; }
    WaitForSingleObject(p.hProcess, INFINITE); GetExitCodeProcess(p.hProcess, &c); CloseHandle(p.hProcess); CloseHandle(p.hThread);
    CloseHandle(e); CloseHandle(s); CloseHandle(r);
    DWORD falou = le(L"erro.bin"), n = le(L"saida.bin"); unsigned soma = 0;
    printf("codigo %lu, erro %d\n", c, falou > 0);
    if (falou && c < 2 && !wcsncmp(linha, L"where", 5)) citados(falou = le(L"erro.bin")), n = le(L"saida.bin");
    if (wcsstr(linha, L"/?") || wcsstr(linha, L"/t")) { printf("mostrou %d\n", n > 0); return; }
    if (!wcscmp(linha, L"where")) return;
    if (!wcscmp(linha, L"hostname")) { char o[300]; DWORD k = 298; GetComputerNameExA(ComputerNameDnsHostname, o, &k); strcat(o, "\r\n"); printf("certo %d\n", !strcmp(o, lido)); return; }
    n = sem_a_pasta(n);
    if (n < 700) for (DWORD i = 0; i < n; i++) if (lido[i] == 0) printf("\\0"); else if (lido[i] == 13) printf("\\r"); else putchar(lido[i]);
    else { for (DWORD i = 0; i < n; i++) soma = soma * 31 + (unsigned char)lido[i]; printf("%lu bytes, soma %08x\n", n, soma); }
}
// As linhas saem assim que chegam, sem esperar o fim da entrada.
static void aos_poucos(void) {
    SECURITY_ATTRIBUTES a = {sizeof a, NULL, TRUE}; HANDLE le1, esc1, le2, esc2; DWORD k; PROCESS_INFORMATION p; char b[100];
    CreatePipe(&le1, &esc1, &a, 0); CreatePipe(&le2, &esc2, &a, 0); SetHandleInformation(esc1, HANDLE_FLAG_INHERIT, 0); SetHandleInformation(le2, HANDLE_FLAG_INHERIT, 0);
    puts("aos poucos"); if (!cria(L"find \"um\"", le1, esc2, esc2, &p)) { puts("nao criou"); return; }
    CloseHandle(le1); CloseHandle(esc2);
    WriteFile(esc1, "um\r\ndois\r\nnenh", 14, &k, NULL); k = 0; ReadFile(le2, b, 99, &k, NULL); b[k] = 0; printf("primeira %s", b);
    WriteFile(esc1, "um outro\r\nx", 11, &k, NULL); k = 0; ReadFile(le2, b, 99, &k, NULL); b[k] = 0; printf("segunda %s", b);
    CloseHandle(esc1); k = 0; printf("fim %d\n", ReadFile(le2, b, 99, &k, NULL)); WaitForSingleObject(p.hProcess, INFINITE); GetExitCodeProcess(p.hProcess, &k); printf("codigo %lu\n", k);
}
#define ARQ(n, t) grava(n, t, sizeof t - 1)
// Dos avisos do `attrib` e do `tree` fica só o nome citado; do cabeçalho do `tree`, nada.
static void roda_pastas(const wchar_t *linha) {
    HANDLE e = abre(L"entrada.bin", GENERIC_READ, OPEN_EXISTING), s = abre(L"saida.bin", GENERIC_WRITE, CREATE_ALWAYS); PROCESS_INFORMATION p; DWORD c = 0; int n = 0, arvore = !wcsncmp(linha, L"tree.com", 4);
    printf("> %ls\n", linha); if (!cria(linha, e, s, s, &p)) { printf("nao criou %lu\n", GetLastError()); return; }
    WaitForSingleObject(p.hProcess, INFINITE); GetExitCodeProcess(p.hProcess, &c); CloseHandle(p.hProcess); CloseHandle(p.hThread); CloseHandle(e); CloseHandle(s); printf("codigo %lu\n", c);
    DWORD tem = le(L"saida.bin"); if (wcsstr(linha, L"/?")) { printf("mostrou %d\n", tem > 100); return; } sem_a_pasta(tem);
    // A página do sistema é a 1252 aqui e a UTF-8 no Basculante: iguala os traços.
    static const char *de[] = {"\u2500", "\u2502", "\u251c", "\u2514", "\xa6"}, para[] = "-!++!";
    for (int i = 0; i < 5; i++) for (char *a; (a = strstr(lido, de[i]));) { *a = para[i]; memmove(a + 1, a + strlen(de[i]), strlen(a + strlen(de[i])) + 1); }
    char grande[300]; WCHAR w[300]; GetCurrentDirectoryW(300, w); for (WCHAR *c = w; *c; c++) if (*c >= 'a' && *c <= 'z') *c -= 32; WideCharToMultiByte(CP_ACP, 0, w, -1, grande, 300, NULL, NULL);
    for (char *l = strtok(lido, "\n"); l; l = strtok(NULL, "\n"), n++) {
        char *a = strstr(l, " - "); size_t t = strlen(l); if (t && l[t - 1] == '\r') l[t - 1] = 0; char *g = strstr(l, grande); if (!g) g = strstr(l, grande + 2);
        if (g) printf("aqui%s\n", g + strlen(g == strstr(l, grande) ? grande : grande + 2)); else if (a) printf("aviso%s\n", a + 2); else if (arvore && n < 2) continue; else if (t > 2 && l[t - 2] == '-') puts("aviso"); else if ((*l == 'N' && strstr(l, " pastas ")) || strstr(l, "subpastas") || strstr(l, "folders here")) puts("sem pastas"); else printf("|%s|\n", l);
    }
}
static void pastas(void) {
    static const wchar_t *m[] = {L"t\\a.txt", L"t\\b.txt", L"t\\sub", L"t\\sub\\c.txt", L"t\\oculta", L"t\\sub\\fundo\\e.log"}; static const DWORD v[] = {32, 0x23, 0, 0x24, 2, 128};
    static const wchar_t *l[] = {L"attrib", L"attrib /s", L"attrib /s /d", L"attrib /d", L"attrib a.txt", L"attrib nada", L"attrib nada\\x", L"attrib oculta", L"attrib sub\\* /s /d", L"attrib *.txt /s", L"attrib +r", L"attrib +r /s /d", L"attrib -r -h b.txt", L"attrib +h +s sub", L"attrib +i /s", L"attrib -a a.txt", L"attrib +x +o a.txt",
        L"attrib +p +u a.txt", L"attrib +r -r a.txt", L"attrib +r +r a.txt", L"attrib +z a.txt", L"attrib a b", L"attrib /s /s", L"attrib /?", L"attrib \"com esp\"", L"attrib \"com esp\\*\"", L"attrib \"a", L"attrib -h oculta /s /d", L"attrib -s -h -r /s /d", L"attrib nul", L"attrib \\", L"attrib .",
        L"tree.com", L"tree.com /f", L"tree.com /a", L"tree.com /f /a", L"tree.com sub", L"tree.com sub\\fundo /f", L"tree.com oculta /f", L"tree.com nada", L"tree.com /x", L"tree.com a b", L"tree.com /f/a", L"tree.com /?", L"tree.com \"com esp\" /f", L"tree.com nul", L"tree.com vazia", L"tree.com ..\\t /a", L"tree.com X:"};
    CreateDirectoryW(L"t", NULL); CreateDirectoryW(L"t\\sub", NULL); CreateDirectoryW(L"t\\sub\\fundo", NULL); CreateDirectoryW(L"t\\oculta", NULL); CreateDirectoryW(L"t\\oculta\\k", NULL); CreateDirectoryW(L"t\\com esp", NULL); CreateDirectoryW(L"t\\vazia", NULL); CreateDirectoryW(L"t\\Zeta", NULL);
    ARQ(L"t\\a.txt", "1"); ARQ(L"t\\b.txt", "1"); ARQ(L"t\\sub\\c.txt", "1"); ARQ(L"t\\sub\\fundo\\e.log", "1"); ARQ(L"t\\sub\\fundo\\d.txt", "1"); ARQ(L"t\\oculta\\h.txt", "1"); ARQ(L"t\\com esp\\i j.txt", "1"); ARQ(L"t\\Zeta\\z.txt", "1"); ARQ(L"t\\entrada.bin", ""); SetFileAttributesW(L"t\\entrada.bin", 128);
    WCHAR volta[300]; GetCurrentDirectoryW(300, volta);
    for (int i = 0; i < sizeof l / sizeof *l; i++) {
        for (int j = 0; j < 6; j++) SetFileAttributesW(m[j], v[j]);
        SetCurrentDirectoryW(L"t"); roda_pastas(l[i]); SetFileAttributesW(L"entrada.bin", 128); SetFileAttributesW(L"saida.bin", 128); SetCurrentDirectoryW(volta);
        if (wcsstr(l[i], L"+") || wcsstr(l[i], L"-")) { for (int j = 0; j < 6; j++) printf(" %lx", GetFileAttributesW(m[j])); puts(""); }
    }
}
// Do `comp` e do `fc` ficam os lugares, os valores e as linhas dos arquivos, que aqui começam com minúscula; as frases são nossas.
static void roda_pares(const wchar_t *linha) {
    HANDLE e = abre(L"entrada.bin", GENERIC_READ, OPEN_EXISTING), s = abre(L"saida.bin", GENERIC_WRITE, CREATE_ALWAYS), r = abre(L"erro.bin", GENERIC_WRITE, CREATE_ALWAYS); PROCESS_INFORMATION p; DWORD c = 0;
    printf("> %ls\n", linha); if (!cria(linha, e, s, r, &p)) { printf("nao criou %lu\n", GetLastError()); return; }
    WaitForSingleObject(p.hProcess, INFINITE); GetExitCodeProcess(p.hProcess, &c); CloseHandle(p.hProcess); CloseHandle(p.hThread); CloseHandle(e); CloseHandle(s); CloseHandle(r);
    DWORD falou = le(L"erro.bin"), t = le(L"saida.bin"); printf("codigo %lu, erro %d\n", c, falou > 0); if (wcsstr(linha, L"/?")) { printf("mostrou %d\n", t > 100); return; }
    for (char *l = lido, *f; *l; l = f + 1) {
        f = strchr(l, 10); if (!f) f = l + strlen(l) - 1; else *f = 0; if (f > l && f[-1] == 13) f[-1] = 0;
        char *q = strstr(l, " OFFSET "); if (!q) q = strstr(l, " LINE "); if (!q && (q = strstr(l, " = ")) && q > l) q--;
        if (q) printf(" %s\n", q); else if (*l >= 'A' && *l <= 'Z' || !strncmp(l, "10 ", 3)) puts("frase"); else if (!strncmp(l, "que ", 4) || !strncmp(l, "os c", 4) || !strncmp(l, "the ", 4)) puts("resto da frase"); else puts(l);
    }
}
static void pares(void) {
    static const wchar_t *l[] = {L"comp a.txt a2.txt", L"comp a.txt b.txt /m", L"comp a.txt b.txt /m /d", L"comp a.txt b.txt /m /a /l", L"comp a.txt c.txt /m", L"comp a.txt c.txt /m /n=2", L"comp a.txt c.txt /m /n=9", L"comp a.txt G.txt /c /m", L"comp x.bin y.bin /m", L"comp nada a.txt", L"comp a.txt nada /m",
        L"comp a*.txt b*.txt /m", L"comp *.txt p /m", L"comp p a.txt /m", L"comp a.txt nada* /m", L"comp a.txt", L"comp", L"comp a.txt b.txt /x", L"comp a b c", L"comp /?", L"comp a.txt b.txt /n", L"comp v.txt v.txt /m", L"comp a.txt nul /m",
        L"fc a.txt a2.txt", L"fc a.txt b.txt", L"fc /n a.txt b.txt", L"fc /b a.txt b.txt", L"fc /b a.txt c.txt", L"fc a.txt c.txt", L"fc l1.txt l2.txt", L"fc /a /n l1.txt l2.txt", L"fc /lb3 l1.txt l2.txt", L"fc /1 l1.txt l2.txt", L"fc /5 l1.txt l2.txt", L"fc /c a.txt G.txt", L"fc a.txt G.txt", L"fc x.bin y.bin",
        L"fc t1.txt t2.txt", L"fc /t t1.txt t2.txt", L"fc /w t1.txt t3.txt", L"fc /u u1.txt u2.txt", L"fc nada a.txt", L"fc a.txt nada", L"fc a*.txt p\\*.txt", L"fc a?.txt b?.txt", L"fc", L"fc /x a.txt b.txt", L"fc /b /n a.txt b.txt", L"fc /?", L"fc v.txt a.txt", L"fc a.txt nul"};
    static char g[3000]; *g = 0; ARQ(L"entrada.bin", "n\r\n"); CreateDirectoryW(L"p", NULL);
    ARQ(L"a.txt", "um\r\ndois\r\ntres\r\n"); ARQ(L"a2.txt", "um\r\ndois\r\ntres\r\n"); ARQ(L"b.txt", "um\r\ndoiz\r\ntres\r\n"); ARQ(L"c.txt", "um\r\ndois\r\ntres\r\nquatro\r\n"); ARQ(L"G.txt", "UM\r\nDOIS\r\nTRES\r\n"); ARQ(L"v.txt", "");
    ARQ(L"p\\a.txt", "um\r\ndois\r\ntres\r\n"); ARQ(L"p\\b.txt", "outro\r\n"); ARQ(L"x.bin", "\1\2\3\4\5\6\7\x08\x09\x0a\x0b\x0c"); ARQ(L"y.bin", "\x31\x32\3\x34\x35\x36\x37\x38\x39\x40\x41\x42");
    ARQ(L"t1.txt", "um\tdois\r\n\r\nfim"); ARQ(L"t2.txt", "um      dois\r\n\r\nfim\r\n"); ARQ(L"t3.txt", " um dois  \r\nfim\r\n"); grava(L"u1.txt", L"\xfeffum\r\ndois\r\n", 20); grava(L"u2.txt", L"\xfeffum\r\ndoiz\r\n", 20);
    for (int i = 1; i <= 30; i++) sprintf(g + strlen(g), "l%d\r\n", i); grava(L"l1.txt", g, (DWORD)strlen(g));
    *g = 0; for (int i = 1; i <= 30; i++) if (i != 5 && i != 20) sprintf(g + strlen(g), i == 11 || i == 12 || i == 28 ? "muda %d\r\n" : "l%d\r\n", i); grava(L"l2.txt", g, (DWORD)strlen(g));
    for (int i = 0; i < sizeof l / sizeof *l; i++) roda_pares(l[i]);
}
// Do `replace` ficam o código, os nomes citados (que aqui começam com letra minúscula, sem a pasta) e a árvore no fim; do `timeout`, só o código e onde ele falou.
static void roda_troca(const wchar_t *linha) {
    static const wchar_t *m[] = {L"d\\a.txt", L"d\\b.txt", L"d\\g.txt", L"d\\f\\a.txt"};
    CreateDirectoryW(L"o", NULL); CreateDirectoryW(L"d", NULL); CreateDirectoryW(L"d\\f", NULL); for (int i = 0; i < 4; i++) { SetFileAttributesW(m[i], 128); DeleteFileW(m[i]); }
    ARQ(L"o\\a.txt", "novo a"); ARQ(L"o\\b.txt", "novo b"); ARQ(L"o\\g.txt", "novo g"); ARQ(m[0], "velho a"); ARQ(m[1], "velho b"); ARQ(m[3], "velho fa"); SetFileAttributesW(m[1], 1);
    HANDLE e = abre(L"entrada.bin", GENERIC_READ, OPEN_EXISTING), s = abre(L"saida.bin", GENERIC_WRITE, CREATE_ALWAYS), r = abre(L"erro.bin", GENERIC_WRITE, CREATE_ALWAYS); PROCESS_INFORMATION p; DWORD c = 0;
    printf("> %ls\n", linha); if (!cria(linha, e, s, r, &p)) { printf("nao criou %lu\n", GetLastError()); return; }
    WaitForSingleObject(p.hProcess, INFINITE); GetExitCodeProcess(p.hProcess, &c); CloseHandle(p.hProcess); CloseHandle(p.hThread); CloseHandle(e); CloseHandle(s); CloseHandle(r);
    DWORD falou = le(L"erro.bin"), t = le(L"saida.bin"); printf("codigo %lu, saida %d, erro %d\n", c, t > 0, falou > 0); if (linha[0] == 't' || wcsstr(linha, L"/?")) return;
    for (char *l = lido, *f; *l; l = f + 1) { f = strchr(l, 10); if (!f) f = l + strlen(l) - 1; char *q = strstr(l, ".txt"); if (q && q < f) { while (q > l && q[-1] != 92) q--; printf(" %.5s\n", q); } }
    for (int i = 0; i < 4; i++) { DWORD a = GetFileAttributesW(m[i]); printf(" %lx", a); if (a != ~0u) { le(m[i]); printf(" %s", lido); } } puts("");
}
static void trocas(void) {
    static const wchar_t *l[] = {L"replace o\\a.txt d", L"replace o\\*.txt d", L"replace o\\*.txt d /r", L"replace o\\*.txt d /a", L"replace o\\a.txt d /s", L"replace o\\*.txt d /p /r", L"replace o\\*.txt d /a/p", L"replace o\\a.txt d /w", L"replace o\\a.txt d /u", L"replace o d", L"replace nada\\a.txt d", L"replace o\\a.txt nada",
        L"replace o\\nada.txt d", L"replace", L"replace /a", L"replace /?", L"replace o\\a.txt d /a /s", L"replace o\\a.txt d /x", L"replace o\\a.txt d /rr", L"replace o\\a.txt d e", L"replace o\\a.txt o",
        L"timeout", L"timeout /?", L"timeout /t", L"timeout 5", L"timeout /t 5", L"timeout /t 5 /nobreak", L"timeout /t 100000", L"timeout /t -2", L"timeout x", L"timeout 1 2", L"timeout /x", L"timeout /nobreak"};
    ARQ(L"entrada.bin", "x\r\ns\r\nn\r\n"); for (int i = 0; i < sizeof l / sizeof *l; i++) roda_troca(l[i]);
}
// Percorre uma pasta: mostra tudo o que há nela, ou apaga.
static void percorre(const wchar_t *pasta, BOOL apaga) {
    wchar_t m[300], c[300]; WIN32_FIND_DATAW a; swprintf(m, 300, L"%ls\\*", pasta); HANDLE h = FindFirstFileW(m, &a); if (h == INVALID_HANDLE_VALUE) return;
    do {
        if (!wcscmp(a.cFileName, L".") || !wcscmp(a.cFileName, L"..")) continue;
        swprintf(c, 300, L"%ls\\%ls", pasta, a.cFileName); BOOL dentro = a.dwFileAttributes & 16; if (!apaga) { printf(" %ls %lx", c, a.dwFileAttributes & 0x27); if (!dentro) { le(c); printf(" %s", lido); } puts(""); }
        if (dentro) percorre(c, apaga); else if (apaga) { SetFileAttributesW(c, 128); DeleteFileW(c); }
    } while (FindNextFileW(h, &a));
    FindClose(h); if (apaga) { SetFileAttributesW(pasta, 128); RemoveDirectoryW(pasta); }
}
static void arquivo(const wchar_t *n, const char *t, WORD ano, DWORD marcas) {
    SYSTEMTIME d = {ano, 6, 0, 15, 12}; FILETIME f; SystemTimeToFileTime(&d, &f); grava(n, t, (DWORD)strlen(t)); HANDLE h = abre(n, GENERIC_WRITE, OPEN_EXISTING); SetFileTime(h, NULL, NULL, &f); CloseHandle(h); SetFileAttributesW(n, marcas);
}
// Do `xcopy` ficam o código, os caminhos de origem mostrados, a contagem e a árvore no fim.
static void roda_xcopy(const wchar_t *linha, const char *respostas) {
    static const wchar_t *p[] = {L"o", L"o\\s", L"o\\s\\t", L"o\\v", L"d", L"w"}; percorre(L"o", TRUE); percorre(L"d", TRUE); percorre(L"w", TRUE); percorre(L"n", TRUE); DeleteFileW(L"n"); for (int i = 0; i < 6; i++) CreateDirectoryW(p[i], NULL);
    arquivo(L"o\\a.txt", "novo a", 2010, 32); arquivo(L"o\\b.txt", "novo b", 2010, 33); arquivo(L"o\\h.txt", "novo h", 2010, 34); arquivo(L"o\\l.log", "novo l", 2012, 128); arquivo(L"o\\s\\c.txt", "novo c", 2010, 32); arquivo(L"o\\s\\t\\d.log", "novo d", 2010, 32);
    arquivo(L"d\\a.txt", "velho a", 2001, 32); arquivo(L"d\\b.txt", "velho b", 2020, 33); grava(L"entrada.bin", respostas, (DWORD)strlen(respostas));
    HANDLE e = abre(L"entrada.bin", GENERIC_READ, OPEN_EXISTING), s = abre(L"saida.bin", GENERIC_WRITE, CREATE_ALWAYS), r = abre(L"erro.bin", GENERIC_WRITE, CREATE_ALWAYS); PROCESS_INFORMATION q; DWORD c = 0;
    printf("> %ls < %s\n", linha, respostas); if (!cria(linha, e, s, r, &q)) { printf("nao criou %lu\n", GetLastError()); return; }
    WaitForSingleObject(q.hProcess, INFINITE); GetExitCodeProcess(q.hProcess, &c); CloseHandle(q.hProcess); CloseHandle(q.hThread); CloseHandle(e); CloseHandle(s); CloseHandle(r);
    DWORD falou = le(L"erro.bin"); sem_a_pasta(le(L"saida.bin")); printf("codigo %lu, erro %d\n", c, falou > 0); if (wcsstr(linha, L"/?")) return;
    for (char *l = strtok(lido, "\r\n"); l; l = strtok(NULL, "\r\n")) if (!strncmp(l, "o\\", 2) || !strncmp(l, "@\\o", 3)) puts(l); else if (*l >= '0' && *l <= '9') printf("%d copiados\n", atoi(l));
    percorre(L"d", FALSE); percorre(L"w", FALSE); percorre(L"n", FALSE); if (wcsstr(linha, L"/m")) percorre(L"o", FALSE);
}
// O `more` mostra cada linha assim que ela chega.
static void more_aos_poucos(void) {
    SECURITY_ATTRIBUTES a = {sizeof a, NULL, TRUE}; HANDLE le1, esc1, le2, esc2; DWORD k, t = 0; PROCESS_INFORMATION p; char b[200];
    CreatePipe(&le1, &esc1, &a, 0); CreatePipe(&le2, &esc2, &a, 0); SetHandleInformation(esc1, HANDLE_FLAG_INHERIT, 0); SetHandleInformation(le2, HANDLE_FLAG_INHERIT, 0);
    puts("more aos poucos"); if (!cria(L"more.com /T4", le1, esc2, esc2, &p)) { puts("nao criou"); return; }
    CloseHandle(le1); CloseHandle(esc2); WriteFile(esc1, "um\tx\r\ndois\r\nnenh", 16, &k, NULL);
    while (t < 13 && ReadFile(le2, b + t, 199 - t, &k, NULL)) t += k; b[t] = 0; printf("%lu:%s", t, b);
    WriteFile(esc1, "um\n\ny\r\n", 7, &k, NULL); CloseHandle(esc1); t = 0; while (t < 199 && ReadFile(le2, b + t, 199 - t, &k, NULL)) t += k; b[t] = 0; printf("%lu:%s", t, b);
    WaitForSingleObject(p.hProcess, INFINITE); GetExitCodeProcess(p.hProcess, &k); printf("codigo %lu\n", k);
}
static void copias(BOOL xis) {
    static const wchar_t *m[] = {L"more.com l.txt", L"more.com +2 l.txt", L"more.com /s l.txt", L"more.com /s /T4 l.txt", L"more.com /T0 l.txt", L"more.com u16.txt", L"more.com nada", L"more.com /?", L"more.com .", L"more.com +2-1 /E l.txt", L"more.com vazio.txt", L"more.com /s +1", L"more.com z.txt", L"more.com nul", L"more.com /p z.txt"};
    static const struct { const wchar_t *l; const char *r; } x[] = {{L"xcopy o w", ""}, {L"xcopy o w /s", ""}, {L"xcopy o w /e /h", ""}, {L"xcopy o w /s/k", ""}, {L"xcopy o\\*.txt d", "yn"}, {L"xcopy o\\*.txt d", "xt"}, {L"xcopy o\\*.txt d", "y"}, {L"xcopy o d /y", ""}, {L"xcopy o d /y /r /f", ""}, {L"xcopy o d /y /c /s", ""}, {L"xcopy o d /d /y", ""}, {L"xcopy o d /u /y /r", ""},
        {L"xcopy o w /d:06-20-2010", ""}, {L"xcopy o w /d:20-06-2010", ""}, {L"xcopy o w /t", ""}, {L"xcopy o w /t /e", ""}, {L"xcopy o w /l /s", ""}, {L"xcopy o w /q", ""}, {L"xcopy o w /a /s", ""}, {L"xcopy o w /m /s", ""}, {L"xcopy o w /p", "ynyn"}, {L"xcopy o w /w", "k"}, {L"xcopy o w /w", ""}, {L"xcopy o n", "d"}, {L"xcopy o n", "xf"}, {L"xcopy o n /i /s", ""}, {L"xcopy o\\a.txt n /-i", ""}, {L"xcopy o\\a.txt n\\", ""}, {L"xcopy o\\a.txt n\\m\\k", "d"},
        {L"xcopy o\\*.txt w\\*.bak /s", ""}, {L"xcopy o w /exclude:l.txt /s", ""}, {L"xcopy o w /exclude:nada", ""}, {L"xcopy o\\nada.txt w", ""}, {L"xcopy o\\*.zzz w", ""}, {L"xcopy o o", ""}, {L"xcopy o o\\s /s", ""}, {L"xcopy", ""}, {L"xcopy a b c", ""}, {L"xcopy o w /zz", ""}, {L"xcopy o w /s /s", ""}, {L"xcopy /?", ""}, {L"xcopy \"o w", ""}, {L"xcopy nul w", ""}, {L"xcopy o\\s/s w", ""}, {L"xcopy o\\\\s w /s", ""}};
    ARQ(L"l.txt", ".log\r\n\t \r\n\r\nc.txt\tz\r\n\x0c" "fim"); ARQ(L"z.txt", "a\0b\r\r\nc\n"); ARQ(L"vazio.txt", ""); ARQ(L"entrada.bin", "um\r\n \r\n\r\ndois\r\n"); grava(L"u16.txt", L"\xfeffum\r\ndois\r\n", 20);
    if (!xis) { for (int i = 0; i < sizeof m / sizeof *m; i++) roda(m[i]); more_aos_poucos(); return; }
    for (int i = 0; i < sizeof x / sizeof *x; i++) roda_xcopy(x[i].l, x[i].r);
}
int main(int n, char **v) {
    if (n > 1 && v[1][0] == 'c') { copias(TRUE); return 0; }
    if (n > 1 && v[1][0] == 'm') { copias(FALSE); return 0; }
    if (n > 1 && v[1][0] == 't') { trocas(); return 0; }
    if (n > 1 && v[1][1] == 'a' && v[1][2] == 'r') { pares(); return 0; }
    if (n > 1) { ARQ(L"entrada.bin", ""); pastas(); return 0; }
    (void)v;
    static char g[60000]; int t = 0; unsigned x = 7;
    ARQ(L"a.txt", "um\r\ndois\r\nTres um\r\n\r\nquatro"); ARQ(L"b.txt", "UM\nx\ty\nz um\r\num\r"); ARQ(L"vazio.txt", ""); ARQ(L"n.txt", "b\na\r\nc\rd\n");
    ARQ(L"s.txt", "banana\r\nAbacate\r\nabacate\r\n10\r\n9\r\n\r\nzebra\r\nBanana\r\na b\r\na-b\r\nab"); grava(L"u16.txt", L"\xfeffum\r\ndois\r\noutro um\r\n", 40);
    memset(g, 'q', 5000); strcpy(g + 5000, "a\r\nb"); grava(L"longa.txt", g, 5004); ARQ(L"entrada.bin", "um E\r\nb\r\na um\r\nB");
    for (int i = 0; i < 6000; i++) { int n = (x = x * 1103515245 + 12345) >> 16 & 7; while (n--) g[t++] = "abcABC -"[(x = x * 1103515245 + 12345) >> 16 & 7]; g[t++] = 13; g[t++] = 10; }
    grava(L"muitas.txt", g, t);
    static const wchar_t *l[] = {
        L"find \"um\" a.txt",
        L"find \"UM\" a.txt",
        L"find /i \"UM\" a.txt b.txt",
        L"find /v /n \"um\" a.txt",
        L"find /c \"um\" *.txt",
        L"find \"um\" nao.txt a.txt",
        L"find \"um\" *.zzz",
        L"find \"um",
        L"find /x \"um\"",
        L"find \"um\"",
        L"find /v /c /n \"a\"",
        L"find \"u\"\"m\" a.txt",
        L"find \"\" a.txt",
        L"find /v \"\" vazio.txt",
        L"find \"um\" u16.txt",
        L"find /n \"b\" longa.txt",
        L"find \"um\" nao\\*",
        L"find \"um\" \"a.txt\"",
        L"find \"um\" .",
        L"find \"um\" nul",
        L"find",
        L"find /?",
        L"find.exe \"um\" a.txt",
        L"sort s.txt",
        L"sort /r s.txt",
        L"sort /+2 s.txt",
        L"sort /unique s.txt",
        L"sort /c s.txt",
        L"sort /l C s.txt",
        L"sort /u n.txt",
        L"sort u16.txt",
        L"sort /r",
        L"sort /+3 /r s.txt",
        L"sort s.txt /o o.txt",
        L"sort o.txt",
        L"sort nao.txt",
        L"sort /x",
        L"sort /?",
        L"sort longa.txt",
        L"sort /rec 8000 longa.txt",
        L"sort vazio.txt",
        L"sort /uniq /l C /u s.txt",
        L"sort muitas.txt",
        L"sort /uniq muitas.txt",
        L"hostname", L"hostname /?", L"hostname x",
        L"where", L"where /?", L"where a.txt", L"where x", L"where x nada", L"where nada", L"where $VAR:x", L"where $NAO:x a.txt", L"where P1;p2:x", L"where p1:*", L"where p2:*.", L"where p2:sem?",
        L"where /r . x a.txt", L"where /r P1 *.exe", L"where /r nao x", L"where /f /r p1 a.txt", L"where /q x", L"where /q nada", L"where /t x", L"where \"p1: x\"", L"where p1:", L"where /z", L"where x x.exe", L"where -h",
        L"where p1/dentro:?", L"where /r . /r . x", L"where C:\\x"
    };
    CreateDirectoryW(L"p1", NULL); CreateDirectoryW(L"p1\\dentro", NULL); CreateDirectoryW(L"p2", NULL);
    ARQ(L"p1\\x.exe", "1"); ARQ(L"p1\\X.bat", "2"); ARQ(L"p1\\a.txt", "3"); ARQ(L"p1\\dentro\\x.com", "4"); ARQ(L"p1\\dentro\\y", "5"); ARQ(L"p2\\Sem", "6"); ARQ(L"p2\\x.cmd", "7");
    SetEnvironmentVariableW(L"PATH", L"p1;p2;P1;nao"); SetEnvironmentVariableW(L"VAR", L"p2;p1"); SetEnvironmentVariableW(L"PATHEXT", L".COM;.EXE;.BAT;.CMD");
    for (int i = 0; i < sizeof l / sizeof *l; i++) roda(l[i]);
    aos_poucos();
}
