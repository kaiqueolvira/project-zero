// Atributos de arquivos e pastas (A01): o que é aceito, guardado, herdado e exigido.
#include <stdio.h>
#include <windows.h>
static DWORD le(const wchar_t *n) { DWORD a = GetFileAttributesW(n); return a; }
static void mostra(const char *o, BOOL r, const wchar_t *n) { DWORD e = r ? 0 : GetLastError(); printf("%s: %d %lu fica %lx\n", o, r, e, le(n)); }
static BOOL cria(const wchar_t *n, DWORD modo, DWORD atr, DWORD acesso) { HANDLE h = CreateFileW(n, acesso, 7, 0, modo, atr, 0); if (h == INVALID_HANDLE_VALUE) return 0; CloseHandle(h); return 1; }
static BOOL grava(const wchar_t *n, const char *t) { HANDLE h = CreateFileW(n, GENERIC_WRITE, 7, 0, OPEN_EXISTING, 0, 0); if (h == INVALID_HANDLE_VALUE) return 0; DWORD k; BOOL r = WriteFile(h, t, (DWORD)strlen(t), &k, 0); CloseHandle(h); return r; }
static void busca(const wchar_t *n) { WIN32_FIND_DATAW d; HANDLE h = FindFirstFileW(n, &d); if (h != INVALID_HANDLE_VALUE) { printf("  busca %lx", d.dwFileAttributes); FindClose(h); } WIN32_FILE_ATTRIBUTE_DATA x; if (GetFileAttributesExW(n, 0, &x)) printf(" ex %lx", x.dwFileAttributes); h = CreateFileW(n, 0, 7, 0, OPEN_EXISTING, FILE_FLAG_BACKUP_SEMANTICS, 0); BY_HANDLE_FILE_INFORMATION i; if (h != INVALID_HANDLE_VALUE && GetFileInformationByHandle(h, &i)) printf(" punho %lx", i.dwFileAttributes); CloseHandle(h); printf("\n"); }
int main(int n, char **arg) {
    (void)arg; HMODULE k = GetModuleHandleW(L"kernel32");
    // Procuradas pelo nome, para o programa abrir mesmo onde ainda faltam.
    BOOL(WINAPI *copiar)(LPCWSTR, LPCWSTR, BOOL) = (void *)GetProcAddress(k, "CopyFileW"); BOOL(WINAPI *porpunho)(HANDLE, FILE_INFO_BY_HANDLE_CLASS, LPVOID, DWORD) = (void *)GetProcAddress(k, "SetFileInformationByHandle");
   
    char o[80]; cria(L"f", CREATE_ALWAYS, 0, GENERIC_WRITE); CreateDirectoryW(L"p", 0); printf("novo %lx pasta %lx\n", le(L"f"), le(L"p"));
    // Cada bit, num arquivo e numa pasta.
    for (int i = 0; i < 32; i++) { if (i >= 14 && i != 17 && i < 28) continue; SetLastError(0); BOOL r = SetFileAttributesW(L"f", 1u << i); sprintf(o, "arquivo bit %d", i); mostra(o, r, L"f"); SetFileAttributesW(L"f", 128); r = SetFileAttributesW(L"p", 1u << i); sprintf(o, "pasta bit %d", i); mostra(o, r, L"p"); SetFileAttributesW(L"p", 128); }
    static const DWORD v[] = {0, 0x23, 0x27, 0x80, 0xa1, 0x90, 0x30, 0x10, 0x37, 0x2020, 0x20a0, 0x7, 0xffffffff};
    for (int i = 0; i < 13; i++) { SetLastError(0); BOOL r = SetFileAttributesW(L"f", v[i]); sprintf(o, "arquivo %lx", v[i]); mostra(o, r, L"f"); busca(L"f"); r = SetFileAttributesW(L"p", v[i]); sprintf(o, "pasta %lx", v[i]); mostra(o, r, L"p"); busca(L"p"); }
    SetFileAttributesW(L"f", 128); SetFileAttributesW(L"p", 128);
    // Na criação, e ao recriar um arquivo que já tem atributos.
    static const DWORD c[] = {0, 1, 2, 4, 0x20, 0x80, 0x10, 0x23, 0x100, 0x2000, 0x26};
    for (int i = 0; i < 11; i++) { DeleteFileW(L"n"); BOOL r = cria(L"n", CREATE_NEW, c[i], GENERIC_WRITE); sprintf(o, "criar %lx", c[i]); mostra(o, r, L"n"); SetFileAttributesW(L"n", 128); DeleteFileW(L"n"); }
    static const DWORD t[] = {0x80, 0x20, 1, 2, 4, 6, 0x26};
    for (int i = 0; i < 7; i++) for (int j = 0; j < 6; j++) for (int m = 0; m < 3; m++) {
        static const DWORD p[] = {0, 2, 4, 6, 0x80, 0x27}, modo[] = {CREATE_ALWAYS, TRUNCATE_EXISTING, OPEN_ALWAYS};
        SetFileAttributesW(L"n", 128); DeleteFileW(L"n"); cria(L"n", CREATE_NEW, 0, GENERIC_WRITE); SetFileAttributesW(L"n", t[i]);
        BOOL r = cria(L"n", modo[m], p[j], GENERIC_WRITE); sprintf(o, "tinha %lx pede %lx modo %d", t[i], p[j], m); mostra(o, r, L"n");
    }
    // Quem liga o arquivamento.
    SetFileAttributesW(L"f", 128); mostra("gravar", grava(L"f", "abc"), L"f"); SetFileAttributesW(L"f", 2); mostra("gravar oculto", grava(L"f", "abc"), L"f"); SetFileAttributesW(L"f", 128); mostra("gravar nada", grava(L"f", ""), L"f");
    mostra("abrir para gravar", cria(L"f", OPEN_EXISTING, 0, GENERIC_WRITE), L"f"); mostra("ler", cria(L"f", OPEN_EXISTING, 0, GENERIC_READ), L"f");
    HANDLE h = CreateFileW(L"f", GENERIC_WRITE, 7, 0, OPEN_EXISTING, 0, 0); SetFilePointer(h, 1, 0, 0); mostra("cortar", SetEndOfFile(h), L"f"); CloseHandle(h);
    SetFileAttributesW(L"f", 128); h = CreateFileW(L"f", GENERIC_WRITE, 7, 0, OPEN_EXISTING, 0, 0); FILETIME ft = {5, 30000000}; mostra("datar", SetFileTime(h, 0, 0, &ft), L"f"); CloseHandle(h);
    // Copiar, mover e apagar. A cópia só com o argumento `copiar`.
    int copia = n > 1;
    static const DWORD a[] = {0x80, 0x20, 1, 2, 4, 0x27, 0x2000, 0x100};
    for (int i = 0; i < 8; i++) { SetFileAttributesW(L"f", a[i]); SetFileAttributesW(L"g", 128); DeleteFileW(L"g"); if (copia) { sprintf(o, "copiar %lx", a[i]); mostra(o, copiar(L"f", L"g", 0), L"g"); sprintf(o, "copiar por cima %lx", a[i]); mostra(o, copiar(L"f", L"g", 0), L"g"); } SetFileAttributesW(L"g", 128); DeleteFileW(L"g"); SetFileAttributesW(L"f", a[i]); mostra("mover", MoveFileExW(L"f", L"g", 1), L"g"); mostra("voltar", MoveFileW(L"g", L"f"), L"f"); cria(L"g", CREATE_ALWAYS, 0, GENERIC_WRITE); SetFileAttributesW(L"g", a[i]); mostra("mover em cima dele", MoveFileExW(L"f", L"g", 1), L"g"); mostra("apagar", DeleteFileW(L"g"), L"g"); cria(L"f", CREATE_ALWAYS, 0, GENERIC_WRITE); SetFileAttributesW(L"f", 128); }
    static const DWORD q[] = {1, 2, 4, 0x27};
    for (int i = 0; i < 4; i++) { SetFileAttributesW(L"p", q[i]); sprintf(o, "dentro de %lx", q[i]); mostra(o, cria(L"p\\x", CREATE_ALWAYS, 0, GENERIC_WRITE), L"p\\x"); mostra("subpasta", CreateDirectoryW(L"p\\y", 0), L"p\\y"); DeleteFileW(L"p\\x"); RemoveDirectoryW(L"p\\y"); mostra("mover pasta", MoveFileW(L"p", L"p2"), L"p2"); MoveFileW(L"p2", L"p"); mostra("apagar pasta", RemoveDirectoryW(L"p"), L"p"); SetFileAttributesW(L"p", 128); RemoveDirectoryW(L"p"); CreateDirectoryW(L"p", 0); }
    // Pelo punho.
    FILE_BASIC_INFO b = {0}; h = CreateFileW(L"f", FILE_WRITE_ATTRIBUTES, 7, 0, OPEN_EXISTING, 0, 0);
    static const DWORD z[] = {2, 0, 0x80, 0x21, 0x10, 0x100}; for (int i = 0; i < 6; i++) { b.FileAttributes = z[i]; sprintf(o, "punho %lx", z[i]); mostra(o, porpunho(h, FileBasicInfo, &b, sizeof b), L"f"); } CloseHandle(h);
    // Acesso, tamanho e pastas.
    static const DWORD ac[] = {0, GENERIC_READ, GENERIC_WRITE, 0x100, GENERIC_ALL, 2, 4, 0x80, 0x02000000}; BYTE m[64] = {0}; m[32] = 2;
    for (int i = 0; i < 9; i++) { SetFileAttributesW(L"f", 128); h = CreateFileW(L"f", ac[i], 7, 0, OPEN_EXISTING, 0, 0); sprintf(o, "punho com %lx", ac[i]); mostra(o, porpunho(h, FileBasicInfo, m, 40), L"f"); CloseHandle(h); }
    static const DWORD tam[] = {0, 36, 39, 41, 64}; h = CreateFileW(L"f", 0x100, 7, 0, OPEN_EXISTING, 0, 0);
    for (int i = 0; i < 5; i++) { sprintf(o, "punho de %lu", tam[i]); mostra(o, porpunho(h, FileBasicInfo, m, tam[i]), L"f"); }
    mostra("punho nulo", porpunho(h, FileBasicInfo, NULL, 40), L"f"); mostra("classe 99", porpunho(h, 99, m, 40), L"f"); CloseHandle(h); SetFileAttributesW(L"f", 128);
    h = CreateFileW(L"p", 0x100, 7, 0, OPEN_EXISTING, FILE_FLAG_BACKUP_SEMANTICS, 0);
    static const DWORD y[] = {2, 0x12, 0x100, 0x10, 0x21, 0x80, 0}; for (int i = 0; i < 7; i++) { b.FileAttributes = y[i]; sprintf(o, "punho da pasta %lx", y[i]); mostra(o, porpunho(h, FileBasicInfo, &b, sizeof b), L"p"); } CloseHandle(h);
}
