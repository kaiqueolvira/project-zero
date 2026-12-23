/* Um programa que abre outro (ele mesmo) e lê a saída dele. Imprime só o que não varia. */
#include "processos.h"
#include <fcntl.h>
#include <io.h>
#include <process.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <wchar.h>
#define L(x) (u16 *)(x)
#define W(x) (wchar_t *)(x)
#define VER(x) do { SetLastError(0); u32 r_ = (u32)(u64)(x), e_ = GetLastError(); printf("  %s = %x erro %u\n", #x, r_, e_); } while (0)
static u16 eu[600];
static struct criado c;
static struct seguranca herdavel = {sizeof herdavel, 0, 1};

static void largo(const char *nome, const u16 *t) { printf("  %s [", nome); for (; t && *t; t++) if (*t < 127) putchar(*t); else printf("\\%x", *t); puts("]"); }
static void variavel(const u16 *nome) {
    u16 v[300] = {0}; SetLastError(0); u32 n = GetEnvironmentVariableW(nome, v, 300), e = GetLastError();
    printf("  %ls %u erro %u", W(nome), n, e); largo("", v);
}
/* `texto` são os argumentos; o programa é sempre este. */
static int abrir(const wchar_t *texto, struct inicio *i, int herda, u32 opcoes, void *amb, const u16 *pasta) {
    u16 linha[1200]; swprintf(W(linha), 1200, L"\"%ls\" %ls", W(eu), texto);
    static struct inicio vazio = {sizeof vazio}; memset(&c, 0, sizeof c);
    SetLastError(0);
    return CreateProcessW(0, linha, 0, 0, herda, opcoes, amb, pasta, i ? i : &vazio, &c);
}
static u32 terminar(void) {
    u32 r = 0; u32 e = WaitForSingleObject(c.processo, 60000);
    if (e) printf("  espera %x\n", e);
    GetExitCodeProcess(c.processo, &r); CloseHandle(c.processo); CloseHandle(c.thread); return r;
}
/* Abre com a saída num pipe e mostra o que veio, linha por linha. */
static void capturar(const wchar_t *texto, u32 opcoes, void *amb, const u16 *pasta, const char *entrada) {
    handle l, g, el = 0, eg = 0; static char b[100000]; u32 n, total = 0;
    CreatePipe(&l, &g, &herdavel, 0); SetHandleInformation(l, 1, 0);
    CreatePipe(&el, &eg, &herdavel, 0); SetHandleInformation(eg, 1, 0);
    struct inicio i = {sizeof i}; i.opcoes = 0x100; i.entrada = el; i.saida = i.erro = g;
    int r = abrir(texto, &i, 1, opcoes, amb, pasta);
    if (!r) printf("  falhou %u\n", GetLastError());
    CloseHandle(g); CloseHandle(el);
    if (entrada) WriteFile(eg, entrada, (u32)strlen(entrada), &n, 0);
    CloseHandle(eg);
    while (ReadFile(l, b + total, sizeof b - 1 - total, &n, 0)) total += n;
    u32 e = GetLastError(); b[total] = 0; CloseHandle(l);
    for (char *p = b; *p; ) { size_t k = strcspn(p, "\r\n"); printf("  | %.*s\n", (int)k, p); p += k; p += strspn(p, "\r\n"); }
    printf("  fim %u", e); printf(" codigo %x\n", r ? terminar() : 0);
}

static int filho(int n, char **v) {
    if (!strcmp(v[1], "codigo")) ExitProcess(strtoul(v[2], 0, 16));
    if (!strcmp(v[1], "devolve")) return (int)strtoul(v[2], 0, 16);
    if (!strcmp(v[1], "args")) { for (int i = 1; i < n; i++) printf("%d <%s>\n", i, v[i]); fprintf(stderr, "no erro\n"); return 5; }
    if (!strcmp(v[1], "larga")) { largo("fim da linha", GetCommandLineW() + wcslen(W(GetCommandLineW())) - 9); return 5; }
    if (!strcmp(v[1], "diz")) { printf("  filho diz %s\n", v[2]); return 0; }
    if (!strcmp(v[1], "maiusculas")) { int k; while ((k = getchar()) != EOF) putchar(k >= 'a' && k <= 'z' ? k - 32 : k); return 0; }
    if (!strcmp(v[1], "ambiente")) { for (int i = 2; i < n; i++) { u16 w[80]; swprintf(W(w), 80, L"%hs", v[i]); variavel(w); } SetEnvironmentVariableW(L(L"SO_DO_FILHO"), L(L"1")); return 0; }
    if (!strcmp(v[1], "bloco")) { u16 *b = GetEnvironmentStringsW(); for (u16 *p = b; *p; p += wcslen(W(p)) + 1) largo("item", p); FreeEnvironmentStringsW(b); return 0; }
    if (!strcmp(v[1], "pasta")) { u16 p[600]; GetCurrentDirectoryW(600, p); wchar_t *u = wcsrchr(W(p), '\\'); printf("em %ls\n", u); return 0; }
    if (!strcmp(v[1], "dorme")) { Sleep(60000); return 1; }
    if (!strcmp(v[1], "cai")) { *(volatile int *)0 = 1; }
    if (!strcmp(v[1], "divide")) RaiseException(0xe0001234, 0, 0, 0);
    if (!strcmp(v[1], "abort")) { __fastfail(5); }
    if (!strcmp(v[1], "solta")) { CreateThread(0, 0, (void *)ExitProcess, (void *)0x77, 0, 0); ExitThread(3); }
    if (!strcmp(v[1], "handle")) { /* número do handle herdado, ou não */
        handle h = (handle)strtoull(v[2], 0, 16); u32 k = 0, o = 9; SetLastError(0); int r = WriteFile(h, "oi", 2, &k, 0); u32 e = GetLastError();
        int g = GetHandleInformation(h, &o); return r ? 0x1000 + g * 0x100 + o * 0x10 + (e == 0) : 0; /* sem acesso, o número pode ser de outra coisa */
    }
    if (!strcmp(v[1], "inicio")) {
        struct inicio i; GetStartupInfoW(&i);
        printf("tamanho %u opcoes %x mostrar %u posicao %u %u %u %u colunas %u %u cor %u n2 %u", i.tamanho, i.opcoes, i.mostrar, i.x, i.y, i.larg, i.alt, i.colunas, i.linhas, i.cor, i.n2);
        for (int k = 0; k < i.n2; k++) printf(" %02x", i.r2[k]);
        printf("\nr1 %d", i.r1 && *i.r1); int igual = i.titulo && !wcscmp(W(i.titulo), W(eu)); printf(" titulo proprio %d", igual); if (!igual) largo("titulo", i.titulo);
        printf("handles iguais %d %d %d\n", i.entrada == GetStdHandle(-10), i.saida == GetStdHandle(-11), i.erro == GetStdHandle(-12)); return 0;
    }
    if (!strcmp(v[1], "muito")) { static char b[1000]; memset(b, 'x', 1000); _setmode(1, _O_BINARY); for (int i = 0; i < 300; i++) fwrite(b, 1, 1000, stdout); return 0; }
    if (!strcmp(v[1], "neto")) { abrir(L"args do neto", 0, 1, 0, 0, 0); return (int)terminar() + 0x10; }
    if (!strcmp(v[1], "linha")) { u16 *l = GetCommandLineW(); size_t k = wcslen(W(eu)); int a = *l == '"'; printf("aspas %d caminho %d", a, !_wcsnicmp(W(l) + a, W(eu), k)); largo("resto", l + k + a * 2); return 0; }
    return 99;
}

static void basico(void) {
    puts("basico");
    u32 r = 0; printf("  abrir %d", abrir(L"codigo 12345678", 0, 0, 0, 0, 0));
    printf(" ids %d %d %d", c.id == GetProcessId(c.processo), c.id_thread == GetThreadId(c.thread), c.id != GetCurrentProcessId());
    printf(" espera %x", WaitForSingleObject(c.processo, 60000)); printf(" thread %x", WaitForSingleObject(c.thread, 60000));
    printf(" sai %d", GetExitCodeProcess(c.processo, &r)); printf(" %x", r); GetExitCodeThread(c.thread, &r); printf(" thread %x\n", r);
    VER(GetExitCodeProcess(c.thread, &r)); VER(GetExitCodeThread(c.processo, &r)); VER(TerminateProcess(c.processo, 5)); VER(ResumeThread(c.thread));
    CloseHandle(c.processo); CloseHandle(c.thread);
    static const wchar_t *casos[] = {L"devolve 0", L"devolve ffffffff", L"cai", L"divide", L"abort", L"neto"};
    for (int i = 0; i < 6; i++) { int k = abrir(casos[i], 0, 0, 0, 0, 0); printf("  %ls %d", casos[i], k); printf(" %x\n", terminar()); }
    abrir(L"solta", 0, 0, 0, 0, 0); printf("  solta %x\n", terminar());
    abrir(L"dorme", 0, 0, 0, 0, 0); GetExitCodeProcess(c.processo, &r); printf("  vivo %x %u", WaitForSingleObject(c.processo, 20), r);
    handle outro = OpenProcess(0x1fffff, 0, c.id); printf(" aberto %d %d", outro != 0, GetProcessId(outro) == c.id);
    printf(" encerrar %d", TerminateProcess(outro, 0xabcd1234)); CloseHandle(outro); printf(" %x\n", terminar());
    VER(OpenProcess(0x1fffff, 0, 3)); VER(GetProcessId(0));
    GetExitCodeProcess(GetCurrentProcess(), &r); printf("  eu %u %d %x\n", r, GetProcessId(GetCurrentProcess()) == GetCurrentProcessId(), WaitForSingleObject(GetCurrentProcess(), 5));
    handle d = 0; printf("  real %d", DuplicateHandle(GetCurrentProcess(), GetCurrentProcess(), GetCurrentProcess(), &d, 0, 0, 2)); printf(" %d %d\n", d != GetCurrentProcess(), GetProcessId(d) == GetCurrentProcessId()); CloseHandle(d);
}
static void suspenso(void) {
    puts("suspenso");
    u32 r; abrir(L"codigo 21", 0, 0, 4, 0, 0); printf("  espera %x", WaitForSingleObject(c.processo, 200));
    GetExitCodeThread(c.thread, &r); printf(" %u suspender %u", r, SuspendThread(c.thread)); printf(" retomar %u", ResumeThread(c.thread)); printf(" %x", WaitForSingleObject(c.processo, 50));
    printf(" retomar %u", ResumeThread(c.thread)); printf(" sai %x\n", terminar());
    abrir(L"codigo 21", 0, 0, 4, 0, 0); TerminateProcess(c.processo, 9); printf("  morto antes %x\n", terminar());
}
static void linhas(void) {
    puts("linhas");
    capturar(L"args um \"dois tres\" \"a\\\"b\" fim\\\\ \"\"", 0, 0, 0, 0);
    capturar(L"linha  dois  espacos ", 0, 0, 0, 0);
    capturar(L"maiusculas", 0, 0, 0, "texto de entrada\nsegunda linha");
    capturar(L"neto", 0, 0, 0, 0);
    capturar(L"larga \u00e7\u00e3o", 0, 0, 0, 0);
    char a[1400]; snprintf(a, sizeof a, "\"%ls\" codigo 31", W(eu)); struct inicio i = {sizeof i};
    printf("  curta %d", CreateProcessA(0, a, 0, 0, 0, 0, 0, 0, &i, &c)); printf(" %x\n", terminar());
}
static int tentar(const wchar_t *app, const wchar_t *linha, const wchar_t *pasta) {
    u16 l[1300]; if (linha) wcscpy(W(l), linha); struct inicio i = {sizeof i}; SetLastError(0);
    int r = CreateProcessW(L(app), linha ? l : 0, 0, 0, 0, 0, 0, L(pasta), &i, &c); u32 e = GetLastError(); u32 s = r ? terminar() : 0;
    SetLastError(r ? 0 : e); /* depois de sucesso, oscila */ return r * 0x10000 + (int)s;
}
static void gravar(const wchar_t *nome, const char *t, u32 n) { u32 k; handle h = CreateFileW(L(nome), 0x40000000, 0, 0, 2, 0, 0); WriteFile(h, t, n, &k, 0); CloseHandle(h); }
static void copiar(const wchar_t *para) {
    static char t[65536]; u32 k, g; handle a = CreateFileW(eu, 0x80000000, 1, 0, 3, 0, 0), b = CreateFileW(L(para), 0x40000000, 0, 0, 2, 0, 0);
    while (ReadFile(a, t, sizeof t, &k, 0) && k) WriteFile(b, t, k, &g, 0);
    CloseHandle(a); CloseHandle(b);
}
static void espacos(void) { /* como a linha chega ao filho */
    CreateDirectoryW(L(L"com espaco"), 0); copiar(L"com espaco\\p.exe"); copiar(L"um dois.exe"); copiar(L"sem.exe"); SetEnvironmentVariableW(L(L"BASC_INTEIRA"), L(L"1"));
    static const wchar_t *linhas[] = {L"com espaco\\p a b", L"com espaco\\p.exe a  \"b c\"", L"com espaco\\p", L"com espaco\\p\ta", L"um dois tres", L"um  dois tres", L"um dois", L"um dois.exe  x", L"sem a b", L"sem", L"sem\ta", L"sem.exe ", L"\"sem\"a b", L"\"um dois\" x", L"\"um dois", L".\\um dois x", L"./um dois x"};
    for (int i = 0; i < 17; i++) { u16 l[100]; wcscpy(W(l), linhas[i]); largo("pedida", l); VER(tentar(0, linhas[i], 0)); }
    VER(tentar(L"um dois.exe", L"um dois.exe x", 0)); VER(tentar(L"um dois.exe", 0, 0)); SetEnvironmentVariableW(L(L"BASC_INTEIRA"), 0);
}
static void procura(void) {
    puts("procura");
    wchar_t b[1300], semext[600]; wcscpy(semext, W(eu)); semext[wcslen(semext) - 4] = 0;
    gravar(L"vazio.exe", "", 0); gravar(L"texto.exe", "isto nao e um programa, mesmo com o nome", 40); gravar(L"mz.exe", "MZ", 2); CreateDirectoryW(L(L"pasta.exe"), 0); CreateDirectoryW(L(L"dentro"), 0); gravar(L"dentro\\texto.exe", "nada", 4);
    VER(tentar(0, L"processos.exe codigo 41", 0)); VER(tentar(0, L"processos codigo 42", 0)); VER(tentar(0, L"PROCESSOS codigo 43", 0)); VER(tentar(0, L"\"processos\" codigo 44", 0));
    swprintf(b, 1300, L"%ls codigo 45", W(eu)); VER(tentar(0, b, 0));
    swprintf(b, 1300, L"\"%ls\" codigo 46", semext); VER(tentar(0, b, 0));
    VER(tentar(W(eu), L"x codigo 47", 0)); VER(tentar(semext, L"x codigo 48", 0)); VER(tentar(W(eu), 0, 0)); VER(tentar(L"processos.exe", L"x codigo 49", 0));
    VER(tentar(0, L"  processos codigo 4a", 0)); VER(tentar(0, L"processos. codigo 4b", 0)); VER(tentar(0, L"\"processos\"codigo 4c", 0));
    VER(tentar(0, L"naoexiste", 0)); VER(tentar(0, L"naoexiste\\x.exe", 0)); VER(tentar(L"naoexiste.exe", 0, 0)); VER(tentar(L"nao\\existe.exe", 0, 0)); VER(tentar(0, L"", 0)); VER(tentar(L"", L"", 0)); VER(tentar(0, L"\"\"", 0)); VER(tentar(0, L" ", 0));
    static char longo[4096] = "MZ"; gravar(L"longo.exe", longo, 4096); gravar(L"nota.txt", "texto", 5); VER(tentar(0, L"longo", 0)); VER(tentar(0, L"nota.txt", 0)); VER(tentar(0, L"nota", 0)); VER(tentar(L"nota.txt", 0, 0));
    static const wchar_t *f[] = {L"dentro\\vazio.exe", L"dentro\\um.exe", L"dentro\\mz.exe", L"dentro\\sessenta.exe", L"dentro\\z.exe", L"dentro\\cem.exe"}; static const u32 t[] = {0, 1, 2, 60, 64, 100}; static char m[2][100] = {{"MZ"}, {"XY"}};
    for (int k = 0; k < 12; k++) { gravar(f[k % 6], m[k / 6], t[k % 6]); VER(tentar(f[k % 6], 0, 0)); }
    VER(tentar(0, L"vazio", 0)); VER(tentar(0, L"texto", 0)); VER(tentar(0, L"mz", 0)); VER(tentar(0, L"pasta", 0)); VER(tentar(L"pasta.exe", 0, 0)); VER(tentar(L"dentro", 0, 0)); VER(tentar(0, L"dentro\\texto", 0)); VER(tentar(L"nul", 0, 0)); VER(tentar(0, L"a<b", 0));
    SetEnvironmentVariableW(L(L"BASC_LINHA"), L(L"1")); VER(tentar(W(eu), 0, 0)); swprintf(b, 1300, L"\"%ls\"", W(eu)); VER(tentar(W(eu), L"", 0)); SetEnvironmentVariableW(L(L"BASC_LINHA"), 0);
    SetEnvironmentVariableW(L(L"Path"), L(L"C:\\naoexiste;dentro;")); VER(tentar(0, L"cem", 0)); VER(tentar(0, L"cem.exe", 0));
    SetEnvironmentVariableW(L(L"NoDefaultCurrentDirectoryInExePath"), L(L"1")); VER(tentar(0, L"mz", 0)); VER(tentar(0, L".\\mz", 0)); SetEnvironmentVariableW(L(L"NoDefaultCurrentDirectoryInExePath"), 0);
    VER(tentar(0, L"processos codigo 4d", L"naoexiste")); VER(tentar(0, L"processos codigo 4e", L"texto.exe")); VER(tentar(0, L"processos codigo 4f", L"dentro")); VER(tentar(0, L"processos codigo 50", L"")); VER(tentar(0, L"processos codigo 51", L"dentro\\"));
    capturar(L"pasta", 0, 0, L(L"dentro"), 0); capturar(L"pasta", 0, 0, 0, 0);
    struct inicio i = {sizeof i}; VER(CreateProcessW(0, 0, 0, 0, 0, 0, 0, 0, &i, &c));
    espacos();
}
static void heranca(void) {
    puts("heranca");
    u32 o = 9; wchar_t t[80]; handle s = CreateFileW(L(L"a.txt"), 0xc0000000, 7, 0, 2, 0, 0), h = CreateFileW(L(L"b.txt"), 0xc0000000, 7, &herdavel, 2, 0, 0);
    GetHandleInformation(s, &o); printf("  comum %u", o); GetHandleInformation(h, &o); printf(" herdavel %u\n", o);
    VER(SetHandleInformation(0, 1, 1)); VER(GetHandleInformation((handle)0x7ffffff0, &o)); VER(SetHandleInformation(s, 4, 4)); VER(SetHandleInformation(s, 0, 7));
    for (int k = 0; k < 8; k++) {
        handle x = k & 1 ? h : s; if (k == 4) SetHandleInformation(s, 1, 1); if (k == 6) SetHandleInformation(h, 1, 0);
        swprintf(t, 80, L"handle %llx", (u64)x); abrir(t, 0, k & 2 ? 0 : 1, 0, 0, 0); printf("  %d: %x\n", k, terminar());
    }
    handle d; DuplicateHandle(GetCurrentProcess(), s, GetCurrentProcess(), &d, 0, 1, 2); GetHandleInformation(d, &o); printf("  duplicado %u", o); CloseHandle(d);
    DuplicateHandle(GetCurrentProcess(), h, GetCurrentProcess(), &d, 0, 0, 2); GetHandleInformation(d, &o); printf(" %u", o); CloseHandle(d);
    SetHandleInformation(s, 2, 2); GetHandleInformation(s, &o); printf(" protegido %u", o); SetLastError(0); printf(" fechar %d", CloseHandle(s)); printf(" %u\n", GetLastError()); SetHandleInformation(s, 2, 0);
    /* Só os da lista, mesmo que os outros sejam herdáveis. */
    SetHandleInformation(h, 1, 1); SetHandleInformation(s, 1, 1); u64 n = 0; SetLastError(0); int r = InitializeProcThreadAttributeList(0, 1, 0, &n); printf("  lista %d", r); printf(" %u %d\n", GetLastError(), n > 0);
    void *lista = malloc(n); VER(InitializeProcThreadAttributeList(lista, 1, 0, &n)); VER(UpdateProcThreadAttribute(lista, 0, 0x20002, &h, 8, 0, 0)); VER(UpdateProcThreadAttribute(lista, 0, 0x20002, &h, 8, 0, 0));
    struct inicio_ex e = {{sizeof e}, lista};
    for (int k = 0; k < 2; k++) { swprintf(t, 80, L"handle %llx", (u64)(k ? h : s)); abrir(t, &e.i, 1, 0x80000, 0, 0); printf("  na lista %d: %x\n", k, terminar()); }
    abrir(L"codigo 5", &e.i, 0, 0x80000, 0, 0); printf("  sem herdar %u", GetLastError()); printf("\n"); if (c.processo) terminar();
    DeleteProcThreadAttributeList(lista); free(lista);
    CloseHandle(s); CloseHandle(h);
}
static void padroes(void) {
    puts("padroes");
    abrir(L"diz sem_herdar", 0, 0, 0, 0, 0); terminar(); abrir(L"diz herdando", 0, 1, 0, 0, 0); terminar();
    handle h = CreateFileW(L(L"saida.txt"), 0xc0000000, 7, 0, 2, 0, 0), antes = GetStdHandle(-11); u32 n; char b[100] = {0};
    SetStdHandle(-11, h); abrir(L"diz trocado", 0, 0, 0, 0, 0); terminar(); abrir(L"diz trocado_herdando", 0, 1, 0, 0, 0); terminar(); SetStdHandle(-11, antes); CloseHandle(h);
    h = CreateFileW(L(L"saida.txt"), 0x80000000, 7, 0, 3, 0, 0); ReadFile(h, b, 99, &n, 0); printf("  no arquivo %u [%s]\n", n, b); CloseHandle(h);
    struct inicio i = {sizeof i}; i.opcoes = 0x100; i.saida = antes; abrir(L"diz handles_sem_herdar", &i, 0, 0, 0, 0); terminar();
    capturar(L"inicio", 0, 0, 0, 0);
    i = (struct inicio){sizeof i}; i.opcoes = 0x101 | 4; i.mostrar = 7; i.x = 11; i.y = 12; i.larg = 13; i.cor = 14; i.titulo = L(L"meu titulo"); i.n2 = 6; i.r2 = (u8 *)"\0\0\0\0ab"; i.saida = i.erro = antes; abrir(L"inicio", &i, 1, 0, 0, 0); terminar();
    abrir(L"inicio", 0, 1, 0, 0, 0); terminar();
}
static void ambiente(void) {
    puts("ambiente");
    VER(SetEnvironmentVariableW(L(L"BASC_A"), L(L"um"))); VER(SetEnvironmentVariableW(L(L"basc_a"), L(L"dois"))); variavel(L(L"Basc_A")); VER(SetEnvironmentVariableW(L(L"BASC_V"), L(L""))); variavel(L(L"BASC_V"));
    VER(SetEnvironmentVariableW(L(L"BASC_V"), 0)); VER(SetEnvironmentVariableW(L(L"BASC_V"), 0)); variavel(L(L"BASC_V")); VER(SetEnvironmentVariableW(L(L"A=B"), L(L"1"))); VER(SetEnvironmentVariableW(L(L"=B"), L(L"1"))); variavel(L(L"=B")); VER(SetEnvironmentVariableW(L(L""), L(L"1")));
    SetEnvironmentVariableW(L(L"BASC_X"), L(L"valor \u00e7")); SetEnvironmentVariableW(L(L"BASC_Y"), L(L"%BASC_X%")); u16 p[50] = {7, 7, 7, 7, 7, 7, 7, 7}; char a[50] = "zzzzzzz";
    VER(GetEnvironmentVariableW(L(L"BASC_A"), p, 4)); printf("  %x\n", p[0]); VER(GetEnvironmentVariableW(L(L"BASC_A"), p, 5)); VER(GetEnvironmentVariableW(L(L"BASC_A"), 0, 0)); VER(GetEnvironmentVariableA("BASC_A", a, 50)); printf("  [%s]\n", a); VER(SetEnvironmentVariableA("BASC_B", "curto")); variavel(L(L"BASC_B"));
    static const wchar_t *ex[] = {L"", L"a%BASC_A%b", L"%BASC_NADA%", L"%%", L"100%", L"%BASC_A", L"%BASC_Y%", L"%basc_a%%BASC_A%", L"%BASC_NADA%BASC_A%"};
    for (int i = 0; i < 9; i++) { u16 s[100] = {0}; SetLastError(0); u32 n = ExpandEnvironmentStringsW(L(ex[i]), s, 100); printf("  %u erro %u", n, GetLastError()); largo("", s); }
    p[0] = 7; VER(ExpandEnvironmentStringsW(L(L"%BASC_A%"), p, 3)); printf("  %x\n", p[0]); VER(ExpandEnvironmentStringsW(L(L"%BASC_A%"), 0, 0));
    capturar(L"ambiente BASC_A basc_x SO_DO_PAI", 0, 0, 0, 0); variavel(L(L"SO_DO_FILHO"));
    capturar(L"bloco", 0x400, L"b=2\0A=1\0=C:=C:\\x\0c=\0\0", 0, 0); capturar(L"bloco", 0x400, L"a=1\0sem\0\0", 0, 0); capturar(L"bloco", 0x400, L"a=1\0=\0A=2\0b==\0\0", 0, 0); capturar(L"bloco", 0x400, L"\0\0", 0, 0); capturar(L"bloco", 0, "zz=1\0yy=2\0\0", 0, 0);
    capturar(L"ambiente a B sem c", 0x400, L"b=2\0A=1\0c=\0\0", 0, 0);
    int ordem = 1, achei = 0; u16 *b = GetEnvironmentStringsW(); for (u16 *q = b, *ant = 0; *q; ant = q, q += wcslen(W(q)) + 1) { if (!_wcsnicmp(W(q), L"BASC_", 5)) { largo("item", q); achei++; if (_wcsnicmp(W(ant), W(q), 6) > 0) ordem = 0; } } printf("  meus %d em ordem %d\n", achei, ordem); FreeEnvironmentStringsW(b);
    _putenv("BASC_C=do c"); variavel(L(L"BASC_C")); printf("  getenv %s\n", getenv("BASC_C"));
}
static u32 WINAPI grava_depois(void *h) { u32 n; Sleep(50); WriteFile(h, "tarde", 5, &n, 0); return n; }
static void pipes(void) {
    puts("pipes");
    handle l, g; u32 n = 9, ha = 9, r = 9; char b[64] = {0}; VER(CreatePipe(&l, &g, 0, 0)); printf("  tipos %u %u\n", GetFileType(l), GetFileType(g)); GetHandleInformation(l, &n); printf("  herda %u\n", n);
    VER(PeekNamedPipe(l, b, 10, &n, &ha, &r)); printf("  %u %u %u\n", n, ha, r); VER(WriteFile(g, "abcdef", 6, &n, 0)); VER(WriteFile(g, "gh", 2, &n, 0));
    VER(PeekNamedPipe(l, b, 4, &n, &ha, &r)); printf("  %u %u %u %.4s\n", n, ha, r, b); VER(PeekNamedPipe(l, 0, 0, 0, &ha, 0)); printf("  %u\n", ha); VER(PeekNamedPipe(g, 0, 0, 0, &ha, 0));
    VER(ReadFile(l, b, 3, &n, 0)); printf("  %u %.3s\n", n, b); VER(ReadFile(l, b, 60, &n, 0)); printf("  %u %.*s\n", n, n, b);
    VER(ReadFile(g, b, 3, &n, 0)); VER(WriteFile(l, b, 3, &n, 0));
    handle t = CreateThread(0, 0, grava_depois, g, 0, 0); VER(ReadFile(l, b, 60, &n, 0)); printf("  %u %.*s\n", n, n, b); WaitForSingleObject(t, 60000); CloseHandle(t);
    WriteFile(g, "resto", 5, &n, 0); CloseHandle(g); VER(PeekNamedPipe(l, 0, 0, 0, &ha, 0)); printf("  %u\n", ha); VER(ReadFile(l, b, 60, &n, 0)); printf("  %u\n", n); VER(ReadFile(l, b, 60, &n, 0)); printf("  %u\n", n); VER(PeekNamedPipe(l, 0, 0, 0, &ha, 0)); CloseHandle(l);
    CreatePipe(&l, &g, 0, 100); CloseHandle(l); VER(WriteFile(g, "x", 1, &n, 0)); printf("  %u\n", n); CloseHandle(g); VER(PeekNamedPipe(0, 0, 0, 0, 0, 0));
    /* Muito mais do que cabe no pipe. */
    CreatePipe(&l, &g, &herdavel, 0); SetHandleInformation(l, 1, 0); struct inicio i = {sizeof i}; i.opcoes = 0x100; i.saida = g; abrir(L"muito", &i, 1, 0, 0, 0); CloseHandle(g); u32 total = 0; static char m[7000]; while (ReadFile(l, m, sizeof m, &n, 0)) total += n; CloseHandle(l); printf("  muito %u", total); printf(" %x\n", terminar());
}
static void biblioteca(void) {
    puts("biblioteca"); fflush(stdout);
    char nome[700], aspas[704]; snprintf(nome, 700, "%ls", W(eu)); snprintf(aspas, 704, "\"%s\"", nome);
    printf("  spawn %d", (int)_spawnl(_P_WAIT, nome, aspas, "devolve", "19", NULL)); printf(" ausente %d\n", (int)_spawnl(_P_WAIT, "naoexiste.exe", "x", NULL));
    int p[2]; char b[200] = {0}; _pipe(p, 512, _O_NOINHERIT | _O_BINARY); int antes = _dup(1); _dup2(p[1], 1); _close(p[1]);
    intptr_t f = _spawnl(_P_NOWAIT, nome, aspas, "args", "pela", "biblioteca", NULL); _dup2(antes, 1); _close(antes); int s = 0, n, k = 0; while ((n = _read(p[0], b + k, 199 - k)) > 0) k += n;
    _cwait(&s, f, 0); for (char *q = b; *q; q++) if (*q == '\r') memmove(q, q + 1, strlen(q)); printf("  %d %d [%s]\n", s, k, b);
}
int main(int n, char **v) {
    setvbuf(stdout, 0, _IONBF, 0); GetModuleFileNameW(0, eu, 600);
    static const struct { const char *nome; void (*f)(void); } partes[] = {{"basico", basico}, {"suspenso", suspenso}, {"linhas", linhas}, {"procura", procura}, {"heranca", heranca}, {"padroes", padroes}, {"ambiente", ambiente}, {"pipes", pipes}, {"biblioteca", biblioteca}};
    if (GetEnvironmentVariableW(L(L"BASC_INTEIRA"), 0, 0)) { largo("linha", GetCommandLineW()); return 7; }
    if (GetEnvironmentVariableW(L(L"BASC_LINHA"), 0, 0)) { SetEnvironmentVariableW(L(L"BASC_LINHA"), 0); u16 *l = GetCommandLineW(); int a = *l == '"'; printf("  linha %d %d %d\n", n, (int)(wcslen(W(l)) - wcslen(W(eu))), a); return 0; }
    if (n != 3 || strcmp(v[1], "parte")) return n > 1 ? filho(n, v) : 98;
    for (int i = 0; i < 9; i++) if (!strcmp(v[2], partes[i].nome)) { partes[i].f(); return 8; }
    return 97;
}
