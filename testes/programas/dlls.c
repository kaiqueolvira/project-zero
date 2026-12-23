/* DLLs em arquivo: ligação, nomes, pastas, contagem, avisos e falhas. As DLLs vêm de dll.c. */
#include "dlls.h"
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <wchar.h>
#define L(x) (u16 *)(x)
#define W(x) (wchar_t *)(x)
#define VER(x) do { SetLastError(0); u32 r_ = (u32)(u64)(x), e_ = GetLastError(); printf("  %s = %x erro %u\n", #x, r_, e_); } while (0)
#define TEM(x) do { SetLastError(0); int r_ = (x) != 0; u32 e_ = GetLastError(); printf("  %s: %d erro %u\n", #x, r_, r_ ? 0 : e_); } while (0)
#define PEGAR(m, nome) ((int (*)())GetProcAddress(m, nome))
__declspec(dllimport) int soma(int a, int b);
__declspec(dllimport) int sete(void);
__declspec(dllimport) extern int valor, *aponta;
__declspec(dllimport) void estourar(u32 codigo);
__declspec(dllimport) int chamar(int (*f)(int), int v);
__declspec(dllexport) int do_programa(void) { return 11; }
static u16 eu[600], aqui[600];

/* Caminho do módulo a partir da pasta do programa (P) ou da atual (A). */
static void onde(handle m) {
    u16 p[600]; if (!GetModuleFileNameW(m, p, 600)) { printf("    sem caminho %u\n", GetLastError()); return; }
    size_t a = wcslen(W(aqui)), e = wcsrchr(W(eu), '\\') - W(eu);
    if (!_wcsnicmp(W(p), W(aqui), a)) printf("    em A%ls\n", W(p) + a); else if (!_wcsnicmp(W(p), W(eu), e)) printf("    em P%ls\n", W(p) + e); else printf("    fora\n");
}
static handle abrir(const wchar_t *nome, u32 opcoes) {
    /* A pasta de teste muda a cada execução, então não aparece na saída. */
    size_t a = wcslen(W(aqui)); int dentro = a && !wcsncmp(nome, W(aqui), a);
    printf("  abrir [%s%ls] %x\n", dentro ? "A" : "", dentro ? nome + a : nome, opcoes); SetLastError(0); handle m = LoadLibraryExW(L(nome), 0, opcoes); u32 e = GetLastError();
    if (m) onde(m); else printf("    erro %u\n", e);
    return m;
}
static void provar(const wchar_t *nome, u32 opcoes) { handle m = abrir(nome, opcoes); if (m) VER(FreeLibrary(m)); }
static void copiar(const wchar_t *de, const wchar_t *para) {
    static char t[65536]; u32 k, g; u16 p[600]; wcscpy(W(p), W(eu)); wcscpy(wcsrchr(W(p), '\\') + 1, de);
    handle a = CreateFileW(p, 0x80000000, 5, 0, 3, 0, 0), b = CreateFileW(L(para), 0x40000000, 0, 0, 2, 0, 0);
    while (ReadFile(a, t, sizeof t, &k, 0) && k) WriteFile(b, t, k, &g, 0);
    CloseHandle(a); CloseHandle(b);
}
static void gravar(const wchar_t *nome, const char *t, u32 n) { u32 k; handle h = CreateFileW(L(nome), 0x40000000, 0, 0, 2, 0, 0); WriteFile(h, t, n, &k, 0); CloseHandle(h); }

static void ligacao(void) {
    handle um = GetModuleHandleW(L(L"um.dll")), dois = GetModuleHandleW(L(L"DOIS"));
    printf("  soma %d sete %d valor %d aponta %d\n", soma(2, 3), sete(), valor, aponta == &valor); valor = 78; printf("  soma %d\n", soma(2, 3)); valor = 77;
    printf("  mesmo %d %d %d\n", GetProcAddress(um, "soma") == (void *)soma, GetProcAddress(um, "valor") == (void *)&valor, um != dois); onde(um); onde(dois);
    TEM(GetProcAddress(um, "sete")); printf("  numero %d\n", PEGAR(um, (char *)7)()); TEM(GetProcAddress(um, (char *)99)); TEM(GetProcAddress(um, (char *)0)); TEM(GetProcAddress(um, "Soma")); TEM(GetProcAddress(um, "")); TEM(GetProcAddress(um, "nada"));
    printf("  adiante %d ordinal %d\n", PEGAR(um, "adiante")(21), PEGAR(um, "por_numero")()); printf("  igual %d\n", GetProcAddress(um, "adiante") == GetProcAddress(dois, "dobro"));
    printf("  nucleo %d\n", PEGAR(um, "nucleo")() == (int)GetCurrentProcessId()); TEM(GetProcAddress(um, "quebrada")); TEM(GetProcAddress(um, "sem_casa")); TEM(GetProcAddress(um, "leva")); TEM(GetModuleHandleW(L(L"quatro")));
    printf("  programa %d\n", PEGAR(GetModuleHandleW(0), "do_programa")()); TEM(GetProcAddress(0, "do_programa")); TEM(GetProcAddress((handle)0x12340000, "x"));
    handle m = 0; TEM(GetModuleHandleExW(6, (u16 *)soma, &m)); printf("  dono %d\n", m == um); TEM(GetModuleHandleExW(6, (u16 *)&valor, &m)); printf("  dono %d\n", m == um); TEM(GetModuleHandleExW(6, (u16 *)16, &m)); printf("  nulo %d\n", m == 0);
    printf("  base %x\n", *(u16 *)um); u32 r = GetProcAddress(GetModuleHandleW(L(L"kernel32")), "Sleep") == (void *)Sleep; printf("  sleep %u\n", r);
    char a[600]; u32 n = GetModuleFileNameA(um, a, 600); printf("  caminho %d %s\n", n == strlen(a), strrchr(a, '\\')); TEM(GetModuleHandleA("um")); TEM(GetModuleHandleA("umm"));
    TEM(GetModuleHandleW(L(L"um."))); TEM(GetModuleHandleW(L(L"um.dll."))); TEM(GetModuleHandleW(L(L".\\um.dll"))); TEM(GetModuleHandleW(L(L"zzz\\um.dll"))); TEM(GetModuleHandleW(L(L"C:\\zzz\\um.dll"))); TEM(GetModuleHandleW(L(L"..\\um"))); TEM(GetModuleHandleW(L(L""))); TEM(GetModuleHandleW(L(L"dlls"))); TEM(GetModuleHandleW(L(L"dlls.exe")));
    u16 p[600]; GetModuleFileNameW(um, p, 600); TEM(GetModuleHandleW(p)); for (u16 *q = p; *q; q++) if (*q == '\\') *q = '/'; TEM(GetModuleHandleW(p)); p[wcslen(W(p)) - 4] = 0; TEM(GetModuleHandleW(p));
}
static void contagem(void) {
    handle a = abrir(L"tres.dll", 0), b = abrir(L"tres", 0); printf("  igual %d tres %d\n", a == b, PEGAR(a, "tres")()); handle q = GetModuleHandleW(L(L"quatro.dll"));
    VER(FreeLibrary(a)); TEM(GetModuleHandleW(L(L"tres.dll"))); VER(FreeLibrary(a)); TEM(GetModuleHandleW(L(L"tres.dll"))); TEM(GetModuleHandleW(L(L"quatro.dll"))); VER(FreeLibrary(a)); TEM(GetProcAddress(a, "tres")); TEM(GetModuleFileNameW(a, aqui + 500, 10));
    a = abrir(L"tres.dll", 0); q = abrir(L"quatro.dll", 0); VER(FreeLibrary(a)); TEM(GetModuleHandleW(L(L"quatro.dll"))); VER(FreeLibrary(q)); TEM(GetModuleHandleW(L(L"quatro.dll")));
    handle m; a = abrir(L"quatro.dll", 0); VER(GetModuleHandleExW(0, L(L"quatro.dll"), &m)); VER(FreeLibrary(a)); TEM(GetModuleHandleW(L(L"quatro.dll"))); VER(FreeLibrary(a)); TEM(GetModuleHandleW(L(L"quatro.dll")));
    a = abrir(L"quatro.dll", 0); VER(GetModuleHandleExW(1, L(L"quatro.dll"), &m)); VER(FreeLibrary(a)); VER(FreeLibrary(a)); VER(FreeLibrary(a)); TEM(GetModuleHandleW(L(L"quatro.dll")));
    VER(FreeLibrary(GetModuleHandleW(L(L"um.dll")))); VER(FreeLibrary(GetModuleHandleW(L(L"um.dll")))); TEM(GetModuleHandleW(L(L"um.dll"))); VER(FreeLibrary(GetModuleHandleW(0))); VER(FreeLibrary(GetModuleHandleW(L(L"kernel32")))); VER(FreeLibrary(0));
    a = abrir(L"dentro.dll", 0); VER(FreeLibrary(a)); a = abrir(L"ciclo_a.dll", 0); printf("  ciclo %d %d\n", PEGAR(a, "pelos_dois")(), PEGAR(GetModuleHandleW(L(L"ciclo_b")), "pelos_dois")()); VER(FreeLibrary(a)); TEM(GetModuleHandleW(L(L"ciclo_a"))); TEM(GetModuleHandleW(L(L"ciclo_b")));
}
static void nomes(void) {
    CreateDirectoryW(L(L"sub"), 0); CreateDirectoryW(L(L"pasta.dll"), 0); copiar(L"quatro.dll", L"sub\\nova.dll"); copiar(L"quatro.dll", L"sub\\semext"); copiar(L"quatro.dll", L"outra.xyz"); gravar(L"texto.dll", "isto nao e uma dll", 18); gravar(L"zerada.dll", "", 0); gravar(L"mz.dll", "MZ", 2);
    static const wchar_t *lista[] = {L"quatro", L"QUATRO.DLL", L"quatro.", L"quatro.dll.", L"quatro.xyz", L"nada", L"nada.dll", L"", L" quatro", L"quatro ", L"quatro.dll ", L".\\quatro.dll", L"sub\\nova.dll", L"sub/nova.dll", L"sub\\nova", L"sub\\semext", L"sub\\semext.", L"nova.dll", L"nova", L"outra.xyz", L"pasta.dll", L"pasta", L"texto.dll", L"zerada.dll", L"mz.dll", L"naoha\\x.dll", L"dlls.exe", L"dlls", L"x86.exe", L"sem_dll.exe", L"zzz\\um.dll", L"..\\um.dll", L"KERNEL32", L"kernel32.dll", L"api-ms-win-core-synch-l1-2-0.dll", L"api-ms-win-core-synch-l1-2-0"};
    for (int i = 0; i < 36; i++) { SetLastError(0); handle m = LoadLibraryW(L(lista[i])); u32 e = GetLastError(); printf("  [%ls] %d", lista[i], m != 0); if (m) { puts(""); if (i < 32) onde(m); FreeLibrary(m); } else printf(" erro %u\n", e); }
    VER(LoadLibraryW(0)); VER(LoadLibraryA(0)); TEM(LoadLibraryA("quatro")); TEM(LoadLibraryExA("quatro", 0, 0)); VER(FreeLibrary(GetModuleHandleW(L(L"quatro")))); VER(FreeLibrary(GetModuleHandleW(L(L"quatro"))));
    /* mesmo nome em pastas diferentes: são módulos diferentes */
    handle a = abrir(L"sub\\nova.dll", 0); copiar(L"quatro.dll", L"nova.dll"); handle b = abrir(L"nova.dll", 0); printf("  igual %d\n", a == b); u16 p[600]; swprintf(W(p), 600, L"%ls\\nova.dll", W(aqui)); SetLastError(0); handle d = LoadLibraryW(p); onde(d); printf("  igual %d\n", a == d); onde(GetModuleHandleW(L(L"nova")));
    FreeLibrary(a); FreeLibrary(b); onde(GetModuleHandleW(L(L"nova"))); FreeLibrary(d); TEM(GetModuleHandleW(L(L"nova")));
}
static u16 *inteiro(const wchar_t *nome) { static u16 p[4][600]; static int k; k = (k + 1) & 3; swprintf(W(p[k]), 600, L"%ls\\%ls", W(aqui), nome); return p[k]; }
static void pastas(void) {
    static const wchar_t *p[] = {L"p1", L"p2", L"p3"}; for (int i = 0; i < 3; i++) { wchar_t n[60]; CreateDirectoryW(L(p[i]), 0); swprintf(n, 60, L"%ls\\igual.dll", p[i]); copiar(L"quatro.dll", n); swprintf(n, 60, L"%ls\\so_%ls.dll", p[i], p[i]); copiar(L"quatro.dll", n); }
    copiar(L"quatro.dll", L"igual.dll"); copiar(L"quatro.dll", L"aqui.dll"); copiar(L"quatro.dll", L"um.dll"); copiar(L"quatro.dll", L"p1\\quatro.dll"); copiar(L"quatro.dll", L"quatro.dll"); copiar(L"mae.dll", L"p1\\mae.dll"); copiar(L"quatro.dll", L"p1\\filha.dll"); u16 g[600] = {0};
    provar(L"aqui", 0); provar(L"igual", 0); provar(L"quatro", 0); provar(L"um", 0); provar(L"so_p2", 0);
    SetEnvironmentVariableW(L(L"PATH"), inteiro(L"p2")); provar(L"so_p2", 0); provar(L"igual", 0);
    VER(GetDllDirectoryW(600, g)); VER(SetDllDirectoryW(L(L""))); VER(GetDllDirectoryW(600, g)); provar(L"aqui", 0); provar(L"igual", 0);
    VER(SetDllDirectoryW(inteiro(L"p1"))); printf("  volta %d\n", !wcscmp(W(inteiro(L"p1")), W((GetDllDirectoryW(600, g), g)))); VER(GetDllDirectoryW(3, g) == wcslen(W(inteiro(L"p1"))) + 1); provar(L"aqui", 0); provar(L"igual", 0); provar(L"quatro", 0); provar(L"so_p2", 0);
    VER(SetDllDirectoryW(L(L"p1"))); provar(L"so_p1", 0); VER(SetDllDirectoryW(L(L"naoha"))); VER(SetDllDirectoryW(0)); provar(L"aqui", 0);
    provar(W(inteiro(L"p1\\mae.dll")), 0); provar(W(inteiro(L"p1\\mae.dll")), 8); provar(W(inteiro(L"p1\\mae")), 8); provar(L"p1\\mae.dll", 8); provar(L"mae", 8); provar(W(inteiro(L"p1\\mae.dll")), 0x100); provar(W(inteiro(L"p1\\mae.dll")), 0x1100); provar(L"p1\\mae.dll", 0x100); provar(L"mae.dll", 0x100);
    provar(L"quatro", 0x200); provar(L"aqui", 0x200); provar(L"aqui", 0x1000); provar(L"so_p2", 0x1000); provar(L"quatro", 0x800); provar(L"quatro", 0x1000); provar(L"quatro", 0x208); provar(L"quatro", 0x80000000); provar(L"igual", 0x2000);
    provar(L"so_p3", 0x400); void *k = AddDllDirectory(inteiro(L"p3")); printf("  tem %d\n", k != 0); provar(L"so_p3", 0x400); provar(L"so_p3", 0x1000); provar(L"so_p3", 0); provar(L"igual", 0x400); TEM(AddDllDirectory(L(L"p2"))); TEM(AddDllDirectory(inteiro(L"naoha")));
    VER(SetDefaultDllDirectories(0)); VER(SetDefaultDllDirectories(0x100)); VER(SetDefaultDllDirectories(0x1000)); provar(L"aqui", 0); provar(L"so_p3", 0); provar(L"so_p2", 0); provar(L"quatro", 0); provar(L"p2\\so_p2.dll", 0); VER(RemoveDllDirectory(k)); provar(L"so_p3", 0);
}
static void modos(void) {
    handle m = abrir(L"tres.dll", 1); TEM(GetModuleHandleW(L(L"quatro"))); TEM(GetProcAddress(m, "tres")); handle n = abrir(L"tres.dll", 0); printf("  igual %d\n", n == m); TEM(GetModuleHandleW(L(L"quatro"))); VER(FreeLibrary(m)); VER(FreeLibrary(n)); TEM(GetModuleHandleW(L(L"tres")));
    static const u32 op[] = {2, 0x40, 0x20, 0x22}; for (int i = 0; i < 4; i++) {
        SetLastError(0); m = LoadLibraryExW(L(L"tres.dll"), 0, op[i]); printf("  opcoes %x: %d baixo %d erro %u\n", op[i], m != 0, (int)((u64)m & 3), m ? 0 : GetLastError()); if (!m) continue;
        printf("  assinatura %x\n", *(u16 *)((u64)m & ~3ull)); TEM(GetProcAddress(m, "tres")); TEM(GetModuleHandleW(L(L"tres"))); u16 p[600]; TEM(GetModuleFileNameW(m, p, 600)); VER(FreeLibrary(m)); }
    for (int i = 0; i < 32; i++) { SetLastError(0); m = LoadLibraryExW(L(L"dois.dll"), 0, 1u << i); printf("  bit %x: %d erro %u\n", 1u << i, m != 0, m ? 0 : GetLastError()); if (m) FreeLibrary(m); }
    VER(LoadLibraryExW(L(L"nada.dll"), 0, 2)); VER(LoadLibraryExW(L(L"tres.dll"), (handle)5, 0));
}
static void falhas(void) {
    provar(L"recusa.dll", 0); TEM(GetModuleHandleW(L(L"recusa"))); TEM(GetModuleHandleW(L(L"quatro"))); provar(L"semcasa.dll", 0); TEM(GetModuleHandleW(L(L"semcasa"))); provar(L"semfuncao.dll", 0); TEM(GetModuleHandleW(L(L"semfuncao"))); TEM(GetModuleHandleW(L(L"quatro")));
    static const wchar_t *p[] = {L"sem_dll", L"sem_funcao", L"recusada", L"explodida"}; for (int i = 0; i < 4; i++) {
        u16 n[600]; wcscpy(W(n), W(eu)); swprintf(wcsrchr(W(n), '\\') + 1, 60, L"%ls.exe", p[i]); struct inicio in = {sizeof in}; struct criado c; u32 r = 0; int k = CreateProcessW(n, 0, 0, 0, 1, 0, 0, 0, &in, &c); if (k) { WaitForSingleObject(c.processo, 60000); GetExitCodeProcess(c.processo, &r); } printf("  %ls %d %x\n", p[i], k, r); }
}
static void explode(void) {
    __try { abrir(L"explode.dll", 0); } __except (printf("  filtro %x\n", (u32)_exception_code()), 1) { puts("  pega"); }
    TEM(GetModuleHandleW(L(L"explode"))); provar(L"quatro.dll", 0); provar(L"explode.dll", 0);
}
static handle vai, foi; static int *(*vivo)(void);
static u32 corpo(void *p) { puts("  corpo"); return 3; }
static u32 espera(void *p) { WaitForSingleObject(vai, INFINITO); int *v = vivo(); printf("  antiga %d\n", *v); *v = 50; SetEvent(foi); WaitForSingleObject(vai, INFINITO); return 0; }
static u32 solta(void *p) { FreeLibraryAndExitThread(p, 9); }
static u32 juntar(handle h) { u32 r = 0; WaitForSingleObject(h, INFINITO); GetExitCodeThread(h, &r); CloseHandle(h); return r; }
static void threads(void) {
    printf("  codigo %u\n", juntar(CreateThread(0, 0, corpo, 0, 0, 0))); handle c = abrir(L"calada.dll", 0), t = abrir(L"comtls.dll", 0); printf("  codigo %u\n", juntar(CreateThread(0, 0, corpo, 0, 0, 0))); VER(DisableThreadLibraryCalls(t)); VER(DisableThreadLibraryCalls(0)); VER(DisableThreadLibraryCalls(GetModuleHandleW(L(L"dois")))); printf("  codigo %u\n", juntar(CreateThread(0, 0, corpo, 0, 0, 0)));
    FreeLibrary(c); FreeLibrary(t); vai = CreateEventW(0, 0, 0, 0); foi = CreateEventW(0, 0, 0, 0); handle h = CreateThread(0, 0, espera, 0, 0, 0); Sleep(50); t = abrir(L"comtls.dll", 0); vivo = (void *)GetProcAddress(t, "variavel"); int *v = vivo(); printf("  minha %d\n", *v); *v = 41;
    SetEvent(vai); WaitForSingleObject(foi, INFINITO); printf("  minha %d\n", *v); SetEvent(vai); juntar(h); FreeLibrary(t); t = abrir(L"comtls.dll", 0); vivo = (void *)GetProcAddress(t, "variavel"); printf("  de novo %d\n", *vivo());
    handle q = abrir(L"quatro.dll", 0); printf("  codigo %u\n", juntar(CreateThread(0, 0, solta, q, 0, 0))); TEM(GetModuleHandleW(L(L"quatro")));
}
static int volta(int v) { RaiseException(0xe0000002, 0, 0, 0); return v; }
static void excecao(void) {
    __try { estourar(0xe0000005); } __except (printf("  filtro %x\n", (u32)_exception_code()), 1) { puts("  pega"); }
    __try { chamar(volta, 5); } __except (1) { printf("  volta %x\n", (u32)_exception_code()); }
    for (int i = 0; i < 3; i++) { handle m = LoadLibraryW(L(L"quatro.dll")); __try { ((void (*)(void))0x1000)(); /* nunca existe nada aí */ } __except (1) { printf("  fora %x\n", (u32)_exception_code()); } FreeLibrary(m); }
}
static u32 encerra(void *p) { puts("  outra encerra"); ExitProcess(8); }
static void fim_noutra(void) { abrir(L"comtls.dll", 0); abrir(L"calada.dll", 0); CreateThread(0, 0, encerra, 0, 0, 0); Sleep(60000); }
static void ao_sair(void) { puts("  atexit"); }
static void fim_normal(void) { abrir(L"comtls.dll", 0); abrir(L"tres.dll", 0); atexit(ao_sair); }
/* Avisos do diretório TLS do programa e de Fls, em relação aos das DLLs. */
static int fala; static u32 indice;
/* Sem a biblioteca C, que no fim já não funciona. */
static void cru(const char *t, int n, const char *f) { char b[60]; int k = 0; u32 g; while (*t) b[k++] = *t++; b[k++] = (char)('0' + n); while (*f) b[k++] = *f++; b[k++] = '\n'; WriteFile(GetStdHandle(-11), b, k, &g, 0); }
static void no_tls(void *m, u32 motivo, void *r) {
    if (motivo == 1) fala = wcsstr(W(GetCommandLineW()), L"programa_tls") != 0;
    if (fala) cru("    <programa tls ", motivo, r ? " fixo>" : ">");
}
#pragma section(".CRT$XLD", read)
__declspec(allocate(".CRT$XLD")) void (*const aviso_tls)(void *, u32, void *) = no_tls;
#pragma comment(linker, "/include:_tls_used")
#pragma comment(linker, "/include:aviso_tls")
static void no_fls(void *p) { cru("    <fls ", (int)(u64)p, ">"); }
static u32 com_fls(void *p) { FlsSetValue(indice, (void *)2); puts("  corpo"); return 3; }
static void programa_tls(void) { indice = FlsAlloc(no_fls); FlsSetValue(indice, (void *)1); juntar(CreateThread(0, 0, com_fls, 0, 0, 0)); abrir(L"comtls.dll", 0); juntar(CreateThread(0, 0, com_fls, 0, 0, 0)); }
int main(int n, char **v) {
    setvbuf(stdout, 0, _IONBF, 0); GetModuleFileNameW(0, eu, 600); GetCurrentDirectoryW(600, aqui);
    static const struct { const char *nome; void (*f)(void); } partes[] = {{"ligacao", ligacao}, {"contagem", contagem}, {"nomes", nomes}, {"pastas", pastas}, {"modos", modos}, {"falhas", falhas}, {"threads", threads}, {"excecao", excecao}, {"fim_noutra", fim_noutra}, {"fim_normal", fim_normal}, {"explode", explode}, {"programa_tls", programa_tls}};
    for (int i = 0; n == 2 && i < 12; i++) if (!strcmp(v[1], partes[i].nome)) { puts(v[1]); partes[i].f(); return 8; }
    return 97;
}
