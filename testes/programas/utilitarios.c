// Chama os utilitários pelo nome: no Windows são os dele; no Linux, os nossos (U06).
// Do canal de erro só importa se houve mensagem, e a ajuda não aparece: os textos são nossos.
#include <stdio.h>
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
int main(void) {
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
