#include "sistema.h"
/* Casos-limite das funções que a biblioteca C usa. Imprime tudo, para comparar com o Windows. */

/* Variáveis por thread sem biblioteca C: o diretório TLS é montado aqui. */
static void chamada_tls(void *imagem, u32 motivo, void *nada);
typedef void (*retorno_tls)(void *, u32, void *);
struct diretorio_tls { u64 inicio, fim, indice, retornos; u32 zeros, opcoes; };
u32 _tls_index = 77;
__declspec(allocate(".tls")) __attribute__((used)) char _tls_start = 0;
__declspec(allocate(".tls$ZZZ")) __attribute__((used)) char _tls_end = 0;
__declspec(allocate(".CRT$XLA")) __attribute__((used)) retorno_tls lista_inicio[] = {chamada_tls, chamada_tls, 0};
__declspec(allocate(".rdata$T")) __attribute__((used)) const struct diretorio_tls _tls_used = {
    (u64)&_tls_start, (u64)&_tls_end, (u64)&_tls_index, (u64)lista_inicio, 64, 0};
static __declspec(thread) int por_thread = 1234;
static __declspec(thread) const char *texto_por_thread = "texto\n";
static __declspec(thread) _Alignas(64) int alinhada = 9;

static int chamadas;
static _Alignas(4096) volatile unsigned char paginas[3 * 4096] = {1};
static const _Alignas(4096) unsigned char fixas[4096] = {3};
static void chamada_tls(void *imagem, u32 motivo, void *nada) {
    if (motivo > 1) return; /* threads internas do sistema variam */
    numero("tls motivo", motivo);
    numero("tls variavel", por_thread);
    numero("tls imagem certa", imagem == GetModuleHandleW(0));
    numero("tls reservado nulo", nada == 0);
    por_thread += 1;
    chamadas++;
}
static void sair_fls(void *v) { numero("fls retorno", (u64)v); }

#define VER(expressao) do { SetLastError(4242); u64 v_ = (u64)(expressao); u32 e_ = GetLastError(); numero(#expressao, v_); numero("  erro", e_); } while (0)
#define VERBOOL(expressao) VER((expressao) != 0)

static u32 sorte = 1;
static u32 sortear(void) { sorte = sorte * 1103515245u + 12345u; return sorte >> 16; }
static void utf8(const unsigned char *b, int n, u32 opcoes) {
    u16 w[64];
    SetLastError(4242);
    int r = MultiByteToWideChar(65001, opcoes, (const char *)b, n, w, 64);
    numero("u8->16", r);
    if (!r) numero("  erro", GetLastError());
    for (int i = 0; i < r; i++) numero(" ", w[i]);
}
static void utf16(const u16 *w, int n, u32 opcoes) {
    unsigned char b[128];
    SetLastError(4242);
    int r = WideCharToMultiByte(65001, opcoes, w, n, (char *)b, 128, 0, 0);
    numero("u16->8", r);
    if (!r) numero("  erro", GetLastError());
    for (int i = 0; i < r; i++) numero(" ", b[i]);
}

void inicio(void) {
    handle heap = GetProcessHeap(), m = 0;
    numero("chamadas tls antes da entrada", chamadas);
    numero("indice tls", _tls_index);
    numero("por thread", por_thread);
    escrever(texto_por_thread);
    numero("alinhada", alinhada);
    numero("alinhamento", (u64)&alinhada % 64);

    escrever("-- tls dinamica\n");
    u32 a = TlsAlloc(), b = TlsAlloc();
    numero("indices diferentes", a != b);
    VER(TlsGetValue(a));
    VER(TlsSetValue(a, (void *)5));
    VER(TlsGetValue(a));
    VER(TlsFree(a));
    VER(TlsFree(a));
    VER(TlsGetValue(b));
    VER(TlsGetValue(5000));
    VER(TlsSetValue(5000, 0));
    u32 f = FlsAlloc(sair_fls), g = FlsAlloc(0), h = FlsAlloc(sair_fls), z = FlsAlloc(sair_fls);
    VER(FlsGetValue(f));
    VER(FlsSetValue(f, (void *)0x11));
    VER(FlsGetValue(f));
    VER(FlsFree(f));
    VER(FlsFree(f));
    VER(FlsGetValue(f));
    VER(FlsSetValue(f, 0));
    VER(FlsSetValue(g, (void *)0x22));
    VER(FlsFree(g));
    VER(FlsSetValue(h, (void *)0x33)); /* fica para o fim do processo */
    VER(FlsSetValue(z, 0));
    VER(FlsGetValue(900000));
    VER(FlsGetValue(0xffffffff));

    escrever("-- heap\n");
    unsigned char *p = HeapAlloc(heap, 8, 100);
    u32 soma = 0;
    for (int i = 0; i < 100; i++) soma += p[i];
    numero("zerado", soma);
    numero("alinhado", (u64)p % 16);
    VER(HeapSize(heap, 0, p));
    for (int i = 0; i < 100; i++) p[i] = (unsigned char)i;
    p = HeapReAlloc(heap, 8, p, 5000);
    soma = 0;
    for (int i = 0; i < 5000; i++) soma += p[i];
    numero("mantido e zerado", soma);
    VER(HeapSize(heap, 0, p));
    VERBOOL(HeapReAlloc(heap, 16, p, 50) == p);
    VER(HeapSize(heap, 0, p));
    VER(HeapReAlloc(heap, 16, p, 50000000));
    VERBOOL(HeapFree(heap, 0, p));
    VERBOOL(HeapFree(heap, 0, 0));
    void *vazio = HeapAlloc(heap, 0, 0);
    numero("vazio nao nulo", vazio != 0);
    VER(HeapSize(heap, 0, vazio));
    VERBOOL(HeapFree(heap, 0, vazio));
    VER(HeapAlloc(heap, 0, 0x7ffffffffffffff0ull));
    VER(HeapReAlloc(heap, 0, 0, 10));

    escrever("-- modulos\n");
    u16 k1[] = u"kernel32.dll", k2[] = u"KERNEL32", nao[] = u"nao-existe.dll", ponto[] = u"kernel32.", caminho[600];
    VERBOOL(GetModuleHandleW(0) != 0);
    numero("cabecalho", *(u16 *)GetModuleHandleW(0));
    VERBOOL(GetModuleHandleW(k1) == GetModuleHandleW(k2));
    VERBOOL(GetModuleHandleW(k1));
    VERBOOL(GetModuleHandleW(ponto));
    VER(GetModuleHandleW(nao));
    VER(GetModuleHandleExW(0, nao, &m));
    numero("saida", (u64)m);
    VER(GetModuleHandleExW(0, k1, &m));
    VERBOOL(m == GetModuleHandleW(k1));
    VER(GetModuleHandleExW(6, (u16 *)&inicio, &m));
    VERBOOL(m == GetModuleHandleW(0));
    VER(GetModuleHandleExW(6, (u16 *)16, &m));
    VER(GetModuleHandleExW(3, k1, &m));
    VER(GetModuleHandleExW(0, k1, 0));
    VER(LoadLibraryExW(nao, 0, 0));
    VER(LoadLibraryExW(nao, 0, 0x800));
    VERBOOL(LoadLibraryExW(k1, 0, 0x800) == GetModuleHandleW(k1));
    VERBOOL(FreeLibrary(GetModuleHandleW(k1)));
    VERBOOL(GetProcAddress(GetModuleHandleW(k1), "HeapAlloc"));
    VER(GetProcAddress(GetModuleHandleW(k1), "heapalloc"));
    VER(GetProcAddress(GetModuleHandleW(k1), "NaoExisteMesmo"));
    VER(GetProcAddress(GetModuleHandleW(0), "NaoExisteMesmo"));
    u32 n = GetModuleFileNameW(0, caminho, 600);
    numero("caminho", n > 11 && caminho[n] == 0 && caminho[n - 11] == 's' && caminho[n - 1] == 'e');
    VER(GetModuleFileNameW(0, caminho, 4));
    numero("cortado", caminho[3]);
    VER(GetModuleFileNameW(0, caminho, 0));

    escrever("-- protecao\n");
#define PROTEGER(p, n, nova) do { velha = 0x999; VERBOOL(VirtualProtect((void *)(p), n, nova, &velha)); /* 8 é página de dados ainda não escrita: nós só temos 4 */ \
    numero("  velha", velha == 8 ? 4 : velha); } while (0)
    u32 velha;
    PROTEGER(fixas, 100, 4);
    *(volatile unsigned char *)fixas = 8;
    numero("gravou", *(volatile unsigned char *)fixas);
    PROTEGER(fixas, 100, 2);
    PROTEGER(&inicio, 1, 0x20);
    PROTEGER(paginas + 4096 + 5000, 1, 2);
    PROTEGER(paginas + 4096, 4096, 2);
    PROTEGER(paginas + 4095, 2, 4);
    PROTEGER(paginas + 4096, 2, 1);
    PROTEGER(paginas + 4096, 2, 4);
    paginas[4096] = 5;
    PROTEGER(paginas + 4096, 0, 4);
    PROTEGER(paginas + 4096, 1, 0);
    PROTEGER(paginas + 4096, 1, 6);
    PROTEGER(paginas + 4096, 1, 0x40);
    PROTEGER(paginas + 4096, 1, 4);
    PROTEGER(16, 1, 4);
    VERBOOL(VirtualProtect((void *)paginas, 1, 2, 0));
    PROTEGER(paginas, 1, 4);

    escrever("-- consulta\n");
    struct { u64 inicio, dono; u32 original, parte; u64 tamanho; u32 estado, protecao, tipo, sobra; } r;
    u64 base = (u64)GetModuleHandleW(0);
#define CONSULTAR(p, com_tamanho) do { u64 onde = (u64)(p); numero("consulta", (u32)VirtualQuery((void *)onde, &r, sizeof r)); numero("  pagina", r.inicio == (onde & ~4095ull)); \
    numero("  do programa", r.dono == base); numero("  original", r.original); numero("  estado", r.estado); numero("  protecao", r.protecao == 8 ? 4 : r.protecao); numero("  tipo", r.tipo); \
    if (com_tamanho) numero("  tamanho", (u32)r.tamanho); } while (0)
    CONSULTAR(base, 1); CONSULTAR(base + 100, 1); CONSULTAR(&inicio, 1); CONSULTAR("texto", 1); CONSULTAR(paginas, 0);
    PROTEGER(paginas + 4096, 1, 2); CONSULTAR(paginas + 4096, 1); PROTEGER(paginas + 4096, 1, 1); CONSULTAR(paginas + 5000, 1); PROTEGER(paginas + 4096, 1, 4);
    CONSULTAR(&r, 0); CONSULTAR(HeapAlloc(GetProcessHeap(), 0, 10), 0);
    r.dono = 5; r.original = 5; VERBOOL(VirtualQuery((void *)16, &r, sizeof r)); numero("  estado", r.estado); numero("  protecao", r.protecao); numero("  tipo", r.tipo); numero("  dono", (u32)r.dono); numero("  original", r.original); numero("  inicio", (u32)r.inicio);
    VER(VirtualQuery(&inicio, &r, sizeof r - 1)); VER(VirtualQuery(&inicio, &r, 100)); VER(VirtualQuery(&inicio, 0, sizeof r)); VER(VirtualQuery((void *)~0ull, &r, sizeof r)); VER(VirtualQuery((void *)0x800000000000ull, &r, sizeof r)); VER(VirtualQuery((void *)0x7ffffffeffffull, &r, sizeof r)); VER(VirtualQuery((void *)0x7fffffff0000ull, &r, sizeof r));
    struct { u16 tipo, nada; u32 pagina; u64 menor, maior, mascara; u32 quantos, modelo, passo; u16 nivel, revisao; } maquina;
    GetSystemInfo(&maquina); u32 bits = 0; for (u64 b = maquina.mascara; b; b &= b - 1) bits++;
    numero("tipo", maquina.tipo); numero("pagina", maquina.pagina); numero("menor", (u32)maquina.menor); numero("maior", maquina.maior == 0x7ffffffeffffull); numero("quantos", bits == maquina.quantos && bits > 0);
    numero("modelo", maquina.modelo); numero("passo", maquina.passo); numero("nivel", maquina.nivel); numero("revisao", maquina.revisao);

    escrever("-- diversos\n");
    _Alignas(16) u64 secao[5], lista[2] = {1, 2}, t1, t2, info[13];
    VER(InitializeCriticalSectionAndSpinCount(secao, 4000));
    EnterCriticalSection(secao); EnterCriticalSection(secao);
    numero("dono", secao[2] == GetCurrentThreadId());
    numero("recursao", ((u32 *)secao)[3]);
    LeaveCriticalSection(secao); LeaveCriticalSection(secao);
    numero("dono", secao[2]);
    numero("recursao", ((u32 *)secao)[3]);
    DeleteCriticalSection(secao);
    InitializeSListHead(lista);
    numero("lista", lista[0] | lista[1]);
    numero("ponteiro codificado estavel", EncodePointer(&m) == EncodePointer(&m) && EncodePointer(&m) != EncodePointer(&n));
    GetStartupInfoW(info);
    numero("tamanho", (u32)info[0]);
    VER(GetFileType((handle)-1));
    VER(GetFileType((handle)0x7770));
    VER(CloseHandle((handle)0x7770));
    VER(CloseHandle(0));
    VER(GetConsoleMode(GetStdHandle(SAIDA), &n));
    VER(GetCurrentProcess());
    numero("ids", GetCurrentProcessId() && GetCurrentThreadId());
    GetSystemTimeAsFileTime(&t1);
    numero("depois de 2026", t1 > 134116992000000000ull && t1 < 150000000000000000ull);
    VER(QueryPerformanceCounter(&t1));
    QueryPerformanceCounter(&t2);
    numero("relogio nao volta", t2 >= t1);
    VER(SetUnhandledExceptionFilter(&inicio));
    VERBOOL(SetUnhandledExceptionFilter(0) == &inicio);
    VER(SetUnhandledExceptionFilter(0));
    VER(IsProcessorFeaturePresent(10));
    VER(IsProcessorFeaturePresent(23));
    VER(IsProcessorFeaturePresent(9999));
    VER(IsDebuggerPresent());

    escrever("-- texto\n");
    unsigned char cp[24];
    for (int i = 0; i < 24; i++) cp[i] = 0xee;
    VER(GetCPInfo(65001, cp));
    for (int i = 0; i < 20; i++) numero(" ", cp[i]);
    VER(GetCPInfo(12345, cp));
    VER(IsValidCodePage(65001));
    VER(IsValidCodePage(12345));
    VER(IsValidCodePage(0));
    u16 w[8] = {0};
    char s[8] = {0};
    VER(MultiByteToWideChar(65001, 0, "abc", -1, 0, 0));
    VER(MultiByteToWideChar(65001, 0, "abc", 2, w, 8));
    VER(MultiByteToWideChar(65001, 0, "abc", -1, w, 2));
    numero("parcial", w[1]);
    VER(MultiByteToWideChar(65001, 0, "abc", 0, w, 8));
    VER(MultiByteToWideChar(65001, 0, 0, 3, w, 8));
    VER(MultiByteToWideChar(65001, 0, "abc", 3, 0, 8));
    VER(MultiByteToWideChar(65001, 0, "abc", 3, w, -1));
    VER(MultiByteToWideChar(65001, 0, "abc", -5, w, 8));
    VER(MultiByteToWideChar(65001, 1, "abc", 3, w, 8));
    VER(MultiByteToWideChar(65001, 0x40, "abc", 3, w, 8));
    VER(MultiByteToWideChar(12345, 0, "abc", 3, w, 8));
    VER(WideCharToMultiByte(65001, 0, u"ab\u00e7", -1, 0, 0, 0, 0));
    VER(WideCharToMultiByte(65001, 0, u"ab\u00e7", -1, s, 3, 0, 0));
    numero("parcial", (unsigned char)s[0]);
    VER(WideCharToMultiByte(65001, 0, u"ab\u00e7", 0, s, 8, 0, 0));
    VER(WideCharToMultiByte(65001, 0, u"ab", 2, s, 8, "?", 0));
    int usou = 5;
    VER(WideCharToMultiByte(65001, 0, u"ab", 2, s, 8, 0, &usou));
    numero("usou", usou);
    VER(WideCharToMultiByte(65001, 0x400, u"ab", 2, s, 8, 0, 0));
    VER(WideCharToMultiByte(65001, 0x80, u"ab", 2, s, 8, 0, 0));
    VER(WideCharToMultiByte(12345, 0, u"ab", 2, s, 8, 0, 0));

    static const unsigned char pecas[] = {0x41, 0x7f, 0x80, 0xbf, 0xc0, 0xc2, 0xc3, 0xdf, 0xe0, 0xa0, 0x9f, 0xe2, 0xed, 0xef, 0xf0, 0x90, 0x8f, 0xf4, 0xf5, 0xff, 0};
    static const u16 pecas16[] = {0x41, 0x7f, 0x80, 0x7ff, 0x800, 0xd7ff, 0xd800, 0xdbff, 0xdc00, 0xdfff, 0xe000, 0xfffd, 0xffff, 0};
    for (int volta = 0; volta < 400; volta++) {
        unsigned char e[12];
        u16 x[8];
        int q = 1 + sortear() % 12, r = 1 + sortear() % 8;
        for (int i = 0; i < q; i++) e[i] = pecas[sortear() % sizeof pecas];
        for (int i = 0; i < r; i++) x[i] = pecas16[sortear() % 14];
        utf8(e, q, volta % 4 == 0 ? 8 : 0);
        utf16(x, r, volta % 4 == 0 ? 0x80 : 0);
    }
    escrever("-- fim\n");
    ExitProcess(9);
}
