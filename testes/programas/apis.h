/* Declarações escritas a partir da documentação pública. */
typedef unsigned int u32;
typedef void *handle;
#define API __declspec(dllimport)
API __declspec(noreturn) void ExitProcess(u32 codigo);
API u32 GetLastError(void);
API void SetLastError(u32 erro);
API handle GetStdHandle(u32 qual);
API int WriteFile(handle h, const void *dados, u32 tamanho, u32 *gravados, void *sobreposto);

#define SAIDA ((u32)-11)
#define ERRO ((u32)-12)

static u32 tamanho(const char *t) {
    u32 n = 0;
    while (t[n]) n++;
    return n;
}

static void escrever(const char *t) {
    u32 n;
    WriteFile(GetStdHandle(SAIDA), t, tamanho(t), &n, 0);
}

static void numero(const char *rotulo, unsigned long long v) {
    char b[24];
    int i = 23;
    b[i] = 0;
    do { b[--i] = "0123456789abcdef"[v & 15]; v >>= 4; } while (v);
    escrever(rotulo);
    escrever("=");
    escrever(b + i);
    escrever("\n");
}
