// Nome do computador (U06, R39 a R41) e caminhos com os nomes verdadeiros (A01).
#include <stdio.h>
#include <string.h>
#include <wchar.h>
#include <windows.h>
// O nome muda de um sistema para o outro: aqui saem só tamanhos comparados e pedaços.
static void nomes(void) {
    WCHAR certo[8][300]; DWORD t[8];
    for (int i = 0; i < 8; i++) { t[i] = 300; int r = GetComputerNameExW(i, certo[i], &t[i]); printf("tipo %d: %d, tamanho certo %d, vazio %d\n", i, r, t[i] == wcslen(certo[i]), !t[i]); }
    printf("antigo cabe em 15 %d, maiusculo %d\n", t[0] <= 15, !wcscmp(certo[0], _wcsupr(_wcsdup(certo[0]))));
    for (int i = -1; i < 9; i++) for (int j = 0; j < 7; j++) {
        DWORD base = i >= 0 && i < 8 ? t[i] : 5, v[] = {0, 1, 3, base, base + 1, base + 2, 300}, n = v[j]; WCHAR w[301]; char a[301]; if (j == 2 && base < 3) continue;
        w[0] = '?'; w[1] = 0; SetLastError(77); int r = GetComputerNameExW(i, w, &n); printf("%d/%d W %d erro %lu pede %d comeco %d", i, j, r, r ? 0 : GetLastError(), (int)(n - base), w[0] == '?' ? 1 : w[0] ? 2 : 0);
        n = v[j]; a[0] = '?'; a[1] = 0; SetLastError(77); r = GetComputerNameExA(i, a, &n); printf(" | A %d erro %lu pede %d comeco %d\n", r, r ? 0 : GetLastError(), (int)(n - base), a[0] == '?' ? 1 : a[0] ? 2 : 0);
    }
    for (int i = 0; i < 8; i++) { DWORD n = 0; SetLastError(77); int r = GetComputerNameExW(i, NULL, &n); printf("nulo %d: %d %lu %d", i, r, GetLastError(), (int)(n - t[i])); n = 3; SetLastError(77); r = GetComputerNameExA(i, NULL, &n); printf(" com 3: %d %lu %lu\n", r, GetLastError(), n); }
    for (int j = 0; j < 5; j++) {
        DWORD v[] = {0, 1, t[0], t[0] + 1, 300}, n = v[j]; WCHAR w[301] = L"?"; char a[301] = "?";
        SetLastError(77); int r = GetComputerNameW(w, &n); printf("velha W %d erro %lu certo %d", r, r ? 0 : GetLastError(), n == t[0] + !r);
        n = v[j]; SetLastError(77); r = GetComputerNameA(a, &n); printf(" A %d erro %lu certo %d %c\n", r, r ? 0 : GetLastError(), n == t[0] + !r, r ? '-' : a[0]);
    }
}
static WCHAR aqui[300]; static size_t naqui;
static void longo(const WCHAR *n) {
    WCHAR s[600] = L"????????"; SetLastError(77); DWORD r = GetLongPathNameW(n, s, 600); DWORD e = GetLastError(); s[599] = 0;
    SetLastError(0); DWORD a = GetFileAttributesW(n); printf("(%lu) ", a == INVALID_FILE_ATTRIBUTES ? GetLastError() : 0);
    printf("[%ls] ", wcsncmp(n, aqui, naqui) ? n : n + naqui);
    if (!r) printf("0 erro %lu %ls\n", e, s); else if (!wcsncmp(s, aqui, naqui)) printf("~%ls %d\n", s + naqui, r == wcslen(s)); else printf("%ls %d\n", s, r == wcslen(s));
}
static void cria(const WCHAR *n) { if (wcschr(n, '.') || wcschr(n, '!')) CloseHandle(CreateFileW(n, GENERIC_WRITE, 0, 0, CREATE_ALWAYS, 0, 0)); else CreateDirectoryW(n, NULL); }
static void longos(void) {
    GetCurrentDirectoryW(300, aqui); naqui = wcslen(aqui);
    static const WCHAR *c[] = {L"SubA", L"SubA\\Fundo Grande", L"SubA\\Fundo Grande\\Um.Txt", L"SubA\\Curto.Txt", L"SubA\\Nome.Longo", L"SubA\\Dois.Tres.Txt", L"SubA\\OitoLetr.Abc", L"SubA\\NoveLetra.Abc", L"SubA\\OitoLetr.Abcd", L"SubA\\Um Dois.Txt", L"SubA\\Mais+Um.Txt", L"SubA\\Ponto.", L"SubA\\\x00c7\x00e3o.Txt", L"SubA\\A_b-C!", L"SubA\\.Pon", L"SubA\\A[1].Txt", L"SubA\\A,b.Txt", L"SubA\\A;b.Txt", L"SubA\\A=b.Txt", L"SubA\\A~1.Txt"};
    for (int i = 0; i < 20; i++) cria(c[i]);
    for (int i = 0; i < 20; i++) { WCHAR m[100]; wcscpy(m, c[i]); if (i != 12) _wcsupr(m); longo(m); }
    static const WCHAR *o[] = {L"", L".", L"..", L"suba\\", L"suba\\\\", L"suba/curto.txt", L"suba\\.\\curto.txt", L"suba\\..\\suba", L".\\suba", L"nada", L"nada\\x", L"suba\\curto.txt\\x", L"suba\\nada", L"suba\\nada.longo.x", L"c:\\", L"C:\\", L"c:", L"\\", L"suba\\curto.txt ", L"suba.", L"suba\\*", L"suba\\curto?txt", L"nul", L"suba\\nul", L"c:\\nada", L"\\\\?\\C:\\", L"suba\\curto.txt\\", L"suba\\fundo grande\\nada", L"SUBA\\\\CURTO.TXT", L"SUBA\\ ", L"x:\\nada", L" suba"};
    for (int i = 0; i < 32; i++) longo(o[i]);
    static const WCHAR *mais[] = {L"SUBA\\\x00c7\x00c3O.TXT", L"SUBA.\\CURTO.TXT", L"SUBA \\CURTO.TXT", L"SUBA ", L"SUBA\\CURTO.", L"SUBA\\CURTO.TXT.", L"SUBA\\CURTO.TXT..", L"SUBA\\PONTO", L"SUBA\\PONTO..", L"SUBA\\PONTO ", L"SUBA\\PONTO. ", L"SUBA\\...", L"SUBA\\. ", L"...", L"C:SUBA", L"c:SUBA\\CURTO.TXT", L"C:.", L"C:..\\", L"\\\\.\\C:", L"C:\\WINDOWS\\SYSTEM32\\", L"C:/WINDOWS//SYSTEM32", L"\\\\?\\C:\\WINDOWS\\SYSTEM32", L"NUL", L"SUBA\\NUL", L"CON", L"SUBA/", L"SUBA//", L"SUBA\\CURTO.TXT/", L"\\\\", L"//", L"\\\\?\\", L"SUBA\\A_B-C!\\", L"SUBA\\..\\..", L"SUBA\\NADA\\..\\CURTO.TXT", L"NADA\\..\\SUBA", L"SUBA\\CURTO.TXT\\..", L"SUBA\\CURTO.TXT\\..\\CURTO.TXT", L"SUBA\\OITOLETRA", L"SUBA:", L":", L"SUBA\\CURTO.TXT:", L"SUBA\\CURTO.TXT:X"};
    for (int i = 0; i < (int)(sizeof mais / sizeof *mais); i++) longo(mais[i]);
    static const WCHAR *ap[] = {L"nul", L"con", L"aux", L"com9", L"lpt1", L"prn", L"\\\\.\\nul", L"\\\\.\\con", L"\\\\.\\C:", L"\\\\?\\C:", L"\\\\.\\", L"\\\\?\\", L"\\\\", L"\\\\a", L"\\\\a\\", L"suba\\nul", L"nul.", L"con:", L"conin$", L"CONOUT$", L"\\\\?\\con", L"\\\\?\\nul", L"suba:x", L"nada:x", L"nada\\y:x"};
    for (int i = 0; i < (int)(sizeof ap / sizeof *ap); i++) { DWORD b[9]; SetLastError(0); DWORD a = GetFileAttributesW(ap[i]), e = GetLastError(); SetLastError(0); int r = GetFileAttributesExW(ap[i], 0, b); printf("%ls: %lx %lu, ex %d %lu\n", ap[i], a, e, r, GetLastError()); }
    WCHAR t[700]; swprintf(t, 700, L"%ls\\SUBA\\CURTO.TXT", aqui); longo(t);
    for (int n = 0; n < 18; n++) { WCHAR s[40]; wmemset(s, '?', 39); s[39] = 0; SetLastError(77); DWORD r = GetLongPathNameW(L"SUBA\\CURTO.TXT", s, n); printf("cabe %d: %lu %lu %ls\n", n, r, GetLastError(), s); }
    WCHAR m[] = L"SUBA\\CURTO.TXT"; DWORD r = GetLongPathNameW(m, m, 15); printf("no mesmo lugar %lu %ls\n", r, m); SetLastError(77); r = GetLongPathNameW(NULL, t, 9); printf("nulo %lu %lu\n", r, GetLastError());
    r = GetLongPathNameW(L"SUBA", NULL, 0); printf("sem destino %lu\n", r);
    char a[60]; r = GetLongPathNameA("SUBA\\CURTO.TXT", a, 60); printf("A %lu %s\n", r, r ? a : ""); r = GetLongPathNameA("SUBA\\CURTO.TXT", a, 5); printf("A curto %lu\n", r);
}
// Dados do volume. O número de série e as opções mudam de um disco para o outro.
static void volume(void) {
    static const WCHAR *r[] = {L"C:\\", L"c:\\", L"C:", L"C:/", NULL, L"", L"\\", L"C:\\Windows\\System32", L"C:\\Windows\\System32\\", L"C:\\nada\\", L"C:\\nada", L"X:\\", L"\\\\?\\C:\\", L".", L"nul", L"\\\\.\\C:\\", L"C:\\nada\\x\\"};
    for (int i = 0; i < 17 + 7; i++) {
        static const int t[][2] = {{1, 100}, {0, 100}, {100, 0}, {100, 4}, {100, 5}, {100, 1}, {100, 2}}; int a = i < 17 ? 100 : t[i - 17][0], b = i < 17 ? 100 : t[i - 17][1];
        WCHAR n[101] = L"??", f[101] = L"??"; DWORD s = 7, m = 7, o = 7; SetLastError(77); int d = GetVolumeInformationW(i < 17 ? r[i] : L"C:\\", a ? n : NULL, a, &s, &m, &o, b ? f : NULL, b);
        printf("%ls %d %d: %d %lu nome %d serie %d maior %lu opcoes %d tipo %ls\n", i < 17 ? r[i] ? r[i] : L"nulo" : L"C:\\", a, b, d, d ? 0 : GetLastError(), n[0] == '?', s != 7, m, o == 7 ? 7 : (int)(o & 6), f);
    }
    printf("tudo nulo %d\n", GetVolumeInformationW(L"C:\\", NULL, 0, NULL, NULL, NULL, NULL, 0));
}
int main(int n, char **v) {
    SetConsoleOutputCP(65001);
    if (n > 1 && !strcmp(v[1], "longos")) longos(); else if (n > 1 && !strcmp(v[1], "volume")) volume(); else nomes();
}
