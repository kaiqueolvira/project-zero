// Copiar arquivos com CopyFile e CopyFileEx: nomes, erros, datas, partilha e o aviso de andamento.
#include <stdio.h>
#include <string.h>
#include <windows.h>
static BOOL cria(const WCHAR *n, DWORD tam, char c) {
    HANDLE h = CreateFileW(n, GENERIC_WRITE, 7, 0, CREATE_ALWAYS, 0, 0); DWORD k; static char b[70000]; memset(b, c, sizeof b); BOOL r = h != INVALID_HANDLE_VALUE;
    while (r && tam) { DWORD p = tam < sizeof b ? tam : sizeof b; WriteFile(h, b, p, &k, 0); tam -= p; } CloseHandle(h); return r;
}
static void ve(const WCHAR *n) {
    HANDLE h = CreateFileW(n, GENERIC_READ, 7, 0, OPEN_EXISTING, 0, 0); if (h == INVALID_HANDLE_VALUE) { printf(" [%ls: %lu]", n, GetLastError()); return; }
    char c = '-'; DWORD k; ReadFile(h, &c, 1, &k, 0); FILETIME f; GetFileTime(h, 0, 0, &f); printf(" [%ls: %lu bytes de %c, attr %lx, data %d]", n, GetFileSize(h, 0), c, GetFileAttributesW(n), f.dwHighDateTime == 30000000); CloseHandle(h);
}
static void data(const WCHAR *n) { HANDLE h = CreateFileW(n, GENERIC_WRITE, 7, 0, OPEN_EXISTING, 0, 0); FILETIME f = {0, 30000000}; SetFileTime(h, 0, 0, &f); CloseHandle(h); }
static void novo(void) { SetFileAttributesW(L"a", 128); SetFileAttributesW(L"b", 128); DeleteFileW(L"b"); DeleteFileW(L"c"); cria(L"a", 5, 'a'); data(L"a"); }
static void copia(const char *o, const WCHAR *de, const WCHAR *para, BOOL existe) {
    SetLastError(77); BOOL r = CopyFileW(de, para, existe); printf("%s: %d %lu", o, r, r ? 0 : GetLastError()); ve(L"a"); ve(L"b"); puts("");
}
static int chamadas, para_em, com; static DWORD devolve;
static DWORD CALLBACK andou(LARGE_INTEGER t, LARGE_INTEGER f, LARGE_INTEGER ts, LARGE_INTEGER fs, DWORD s, DWORD motivo, HANDLE a, HANDLE b, LPVOID d) {
    if (++chamadas < 5) printf("  andou total %lld feito %lld parte %lld %lld fluxo %lu motivo %lu punhos %d %d dado %d\n", t.QuadPart, chamadas > 1 && f.QuadPart < t.QuadPart ? -1 : f.QuadPart, ts.QuadPart, chamadas > 1 && fs.QuadPart < ts.QuadPart ? -1 : fs.QuadPart, s, motivo, a != 0 && a != INVALID_HANDLE_VALUE, b != 0 && b != INVALID_HANDLE_VALUE, d == &com);
    return chamadas == para_em ? devolve : PROGRESS_CONTINUE;
}
static void ex(const char *o, DWORD tam, DWORD opcoes, int onde, DWORD r, LPBOOL para) {
    novo(); cria(L"a", tam, 'a'); data(L"a"); chamadas = 0; para_em = onde; devolve = r; SetLastError(77); BOOL f = CopyFileExW(L"a", L"b", andou, &com, para, opcoes);
    printf("%s: %d %lu", o, f, f ? 0 : GetLastError()); ve(L"b"); puts("");
}
int main(void) {
    setvbuf(stdout, 0, _IONBF, 0);
    CreateDirectoryW(L"p", 0); CreateDirectoryW(L"p\\q", 0); novo();
    copia("comum", L"a", L"b", 0); cria(L"b", 9, 'b'); copia("sobre maior", L"a", L"b", 0); copia("sem trocar", L"a", L"b", 1); novo(); copia("sem trocar, novo", L"a", L"b", 1);
    novo(); copia("em si mesmo", L"a", L"a", 0); copia("em si mesmo sem trocar", L"a", L"a", 1); copia("em si com outra caixa", L"a", L"A", 0); copia("em si por outro caminho", L"a", L".\\p\\..\\a", 0);
    static const WCHAR *m[][2] = {{L"nada", L"b"}, {L"nada\\x", L"b"}, {L"a", L"nada\\x"}, {L"a", L"p"}, {L"a", L"p\\"}, {L"p", L"b"}, {L"p\\", L"b"}, {L"a", L""}, {L"", L"b"}, {L"a", L"b?"}, {L"a*", L"b"}, {L"a\\", L"b"}, {L"a", L"b\\"}, {L"a", L"nul"}, {L"nul", L"b"}, {L"a", L"b."}, {L"a ", L"b"}, {L"a\\x", L"b"}, {L"a", L"a\\x"}, {L"nada", L"nada2\\x"}, {L"p", L"p2"}, {L"a", L"X:\\b"}, {L"a", L"p\\b"}};
    for (int i = 0; i < 23; i++) for (int j = 0; j < 2; j++) { char o[200]; novo(); sprintf(o, "%ls para %ls, %d", m[i][0] ? m[i][0] : L"nulo", m[i][1] ? m[i][1] : L"nulo", j); copia(o, m[i][0], m[i][1], j); }
    novo(); printf("ANSI %d", CopyFileA("a", "b", 0)); ve(L"b"); printf(" %d %lu\n", CopyFileA("a", "b", 1), GetLastError()); novo(); cria(L"a", 0, 'a'); copia("vazio", L"a", L"b", 0); novo(); cria(L"a", 200000, 'z'); copia("grande", L"a", L"b", 0);
    // Partilha da origem e do destino.
    static const DWORD ac[] = {GENERIC_READ, GENERIC_WRITE, DELETE, 0};
    for (int i = 0; i < 4; i++) for (int s = 0; s < 8; s++) {
        novo(); cria(L"b", 2, 'b'); char o[90]; HANDLE h = CreateFileW(L"a", ac[i], s, 0, OPEN_EXISTING, 0, 0); SetLastError(77); BOOL r = CopyFileW(L"a", L"b", 0); printf("origem aberta %lx %d: %d %lu; ", ac[i], s, r, r ? 0 : GetLastError()); CloseHandle(h);
        h = CreateFileW(L"b", ac[i], s, 0, OPEN_EXISTING, 0, 0); SetLastError(77); r = CopyFileW(L"a", L"b", 0); sprintf(o, "destino aberto: %d %lu", r, r ? 0 : GetLastError()); CloseHandle(h); puts(o);
    }
    // Andamento.
    BOOL parar = 0; ex("andamento", 5, 0, 0, 0, NULL); ex("vazio", 0, 0, 0, 0, NULL); ex("grande", 3000000, 0, 0, 0, &parar); printf("mais de uma %d\n", chamadas > 1);
    static const DWORD rs[] = {PROGRESS_CANCEL, PROGRESS_STOP, PROGRESS_QUIET, 9}; for (int i = 0; i < 4; i++) for (int j = 1; j < 3; j++) { char o[40]; sprintf(o, "devolve %lu na %d", rs[i], j); ex(o, 5, 0, j, rs[i], NULL); }
    for (int i = 0; i < 4; i++) for (int j = 1; j < 5; j++) { char o[40]; sprintf(o, "grande devolve %lu na %d", rs[i], j); ex(o, 3000000, 0, j, rs[i], NULL); printf("chamadas %d\n", chamadas); HANDLE h = CreateFileW(L"b", GENERIC_READ, 7, 0, OPEN_EXISTING, 0, 0); static char t[3000000]; DWORD k = 0, z = 0; ReadFile(h, t, sizeof t, &k, 0); CloseHandle(h); while (z < k && t[z] == 'a') z++; printf("gravou %lu de %lu\n", z, k); }
    parar = 1; ex("ja parado", 5, 0, 0, 0, &parar); for (int i = 0; i < 32; i++) { char o[40]; sprintf(o, "opcao %lx", 1ul << i); ex(o, 5, 1ul << i, 3, 0, NULL); }
}
