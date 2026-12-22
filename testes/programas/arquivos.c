#include "arquivos.h"
/* Casos-limite de arquivos e caminhos. Roda numa pasta vazia; imprime tudo para comparar com o Windows. */
#define LER 0x80000000u
#define GRAVAR 0x40000000u
#define VER(expressao) do { SetLastError(4242); u64 v_ = (u64)(expressao); u32 e_ = GetLastError(); numero(#expressao, v_); numero("  erro", e_); } while (0)
#define VERBOOL(expressao) VER((expressao) != 0)
#define INVALIDO ((handle)-1)

static handle abrir(const u16 *nome, u32 acesso, u32 partilha, u32 modo, u32 opcoes) {
    return CreateFileW(nome, acesso, partilha, 0, modo, opcoes, 0);
}
/* Abre, mostra se deu certo e o erro, e fecha. */
#define TENTAR(nome, acesso, partilha, modo, opcoes) do { \
    SetLastError(4242); handle h_ = abrir(nome, acesso, partilha, modo, opcoes); u32 e_ = GetLastError(); \
    numero("abrir " #nome " " #acesso " " #partilha " " #modo " " #opcoes, h_ != INVALIDO); numero("  erro", e_); \
    if (h_ != INVALIDO) CloseHandle(h_); } while (0)
static void largo(const u16 *t) {
    char b[2];
    b[1] = 0;
    for (; *t; t++) {
        if (*t < 127) { b[0] = (char)*t; escrever(b); } else numero("\\u", *t);
    }
    escrever("\n");
}
static void criar(const u16 *nome, const char *texto) {
    u32 n;
    handle h = abrir(nome, GRAVAR, 0, 2, 0x80);
    if (h == INVALIDO) { numero("nao criou", GetLastError()); return; }
    WriteFile(h, texto, tamanho(texto), &n, 0);
    CloseHandle(h);
}
static void listar(const u16 *padrao) {
    static struct achado a;
    escrever("lista ");
    largo(padrao);
    SetLastError(4242);
    handle h = FindFirstFileExW(padrao, 1, &a, 0, 0, 0);
    if (h == INVALIDO) { numero("  erro", GetLastError()); return; }
    do {
        escrever("  ");
        numero(a.atributos & 0x10 ? "pasta" : "arquivo", a.atributos & 0x10 ? 0 : a.tamanho_baixo);
        escrever("  ");
        largo(a.nome);
    } while (FindNextFileW(h, &a));
    numero("  fim", GetLastError());
    numero("  fechou", FindClose(h) != 0);
}
/* Caminho completo, sem a parte da pasta atual, que é diferente em cada sistema. */
static void completo(const u16 *nome) {
    static u16 c[600], atual[600];
    u16 *final = (u16 *)1;
    SetLastError(4242);
    u32 n = GetFullPathNameW(nome, 600, c, &final), m = GetCurrentDirectoryW(600, atual), i = 0;
    escrever("completo [");
    largo(nome);
    while (i < m && c[i] == atual[i]) i++;
    if (i == m) { escrever("  <atual>"); largo(c + i); numero("  n", n - m); } else { escrever("  "); largo(c); }
    if (final) { escrever("  final "); largo(final); } else escrever("  sem final\n");
}

void inicio(void) {
    u32 n;
    long long p;
    char b[64];
    handle h, g;

    escrever("-- abrir\n");
    TENTAR(u"nada.txt", LER, 0, 3, 0);
    TENTAR(u"nada.txt", LER, 0, 5, 0);
    TENTAR(u"nada.txt", GRAVAR, 0, 5, 0);
    TENTAR(u"nao\\existe.txt", LER, 0, 3, 0);
    TENTAR(u"nao\\existe.txt", GRAVAR, 0, 2, 0);
    TENTAR(u"a.txt", GRAVAR, 0, 1, 0x80);
    TENTAR(u"a.txt", GRAVAR, 0, 1, 0x80);
    TENTAR(u"A.TXT", LER, 0, 3, 0);
    TENTAR(u"a.txt", GRAVAR, 0, 2, 0x80);
    TENTAR(u"a.txt", LER | GRAVAR, 0, 4, 0x80);
    TENTAR(u"b.txt", LER | GRAVAR, 0, 4, 0x80);
    TENTAR(u"a.txt", LER, 0, 5, 0);
    TENTAR(u"a.txt", GRAVAR, 0, 5, 0);
    TENTAR(u"a.txt", 0, 0, 3, 0);
    TENTAR(u"a.txt", LER, 0, 9, 0);
    TENTAR(u"a.txt", LER, 0, 0, 0);
    TENTAR(u"a.txt", LER, 8, 3, 0);
    TENTAR(u"", LER, 0, 3, 0);
    TENTAR(0, LER, 0, 3, 0);
    TENTAR(u".", LER, 0, 3, 0);
    TENTAR(u".", LER, 7, 3, 0x02000000);
    TENTAR(u"a.txt\\", LER, 0, 3, 0);
    TENTAR(u"a.txt\\b", LER, 0, 3, 0);
    TENTAR(u"a.txt.", LER, 0, 3, 0);
    TENTAR(u"a.txt  ", LER, 0, 3, 0);
    TENTAR(u" a.txt", LER, 0, 3, 0);
    TENTAR(u"./a.txt", LER, 0, 3, 0);
    TENTAR(u"nao\\..\\a.txt", LER, 0, 3, 0);
    TENTAR(u".\\\\a.txt", LER, 0, 3, 0);
    TENTAR(u"a*.txt", LER, 0, 3, 0);
    TENTAR(u"a?.txt", GRAVAR, 0, 2, 0);
    TENTAR(u"a<b", GRAVAR, 0, 2, 0);
    TENTAR(u"a|b", GRAVAR, 0, 2, 0);
    TENTAR(u"a\"b", GRAVAR, 0, 2, 0);
    TENTAR(u"a\tb", GRAVAR, 0, 2, 0);
    TENTAR(u"NUL", LER | GRAVAR, 0, 3, 0);
    TENTAR(u"nul", GRAVAR, 0, 2, 0);
    TENTAR(u"a\u00e7\u00e3o \u20ac.txt", GRAVAR, 0, 1, 0);
    TENTAR(u"A\u00c7\u00c3O \u20ac.TXT", LER, 0, 3, 0);
    VERBOOL(DeleteFileW(u"a\u00e7\u00e3o \u20ac.txt"));

    escrever("-- partilha\n");
    h = abrir(u"a.txt", LER, 0, 3, 0);
    TENTAR(u"a.txt", LER, 0, 3, 0);
    TENTAR(u"a.txt", LER, 7, 3, 0);
    TENTAR(u"a.txt", 0, 0, 3, 0);
    VERBOOL(DeleteFileW(u"a.txt"));
    VERBOOL(MoveFileExW(u"a.txt", u"z.txt", 0));
    CloseHandle(h);
    h = abrir(u"a.txt", LER, 1, 3, 0);
    TENTAR(u"a.txt", LER, 1, 3, 0);
    TENTAR(u"a.txt", LER, 0, 3, 0);
    TENTAR(u"a.txt", GRAVAR, 1, 3, 0);
    TENTAR(u"a.txt", GRAVAR, 3, 3, 0);
    CloseHandle(h);
    h = abrir(u"a.txt", GRAVAR, 3, 3, 0);
    TENTAR(u"a.txt", LER, 1, 3, 0);
    TENTAR(u"a.txt", LER, 3, 3, 0);
    VERBOOL(DeleteFileW(u"a.txt"));
    CloseHandle(h);
    h = abrir(u"b.txt", LER, 7, 3, 0);
    VERBOOL(MoveFileExW(u"b.txt", u"c.txt", 0));
    VERBOOL(DeleteFileW(u"c.txt"));
    VER(GetFileAttributesW(u"c.txt"));
    CloseHandle(h);
    VER(GetFileAttributesW(u"c.txt"));

    escrever("-- ler e gravar\n");
    h = abrir(u"d.bin", LER | GRAVAR, 0, 2, 0x80);
    VER(WriteFile(h, "0123456789", 10, &n, 0));
    numero("gravados", n);
    VER(ReadFile(h, b, 5, &n, 0));
    numero("lidos no fim", n);
    VER(SetFilePointerEx(h, 2, &p, 0));
    numero("posicao", p);
    VER(ReadFile(h, b, 3, &n, 0));
    b[n] = 0;
    escrever(b);
    numero(" lidos", n);
    VER(SetFilePointerEx(h, -1, &p, 1));
    numero("posicao", p);
    VER(SetFilePointerEx(h, -3, &p, 2));
    numero("posicao", p);
    VER(ReadFile(h, b, 50, &n, 0));
    numero("lidos", n);
    VER(SetFilePointerEx(h, -1, &p, 0));
    VER(SetFilePointerEx(h, -100, &p, 1));
    VER(SetFilePointerEx(h, 0, &p, 3));
    VER(SetFilePointerEx(h, 0, 0, 0));
    VER(SetFilePointerEx(h, 15, &p, 0));
    VER(GetFileSizeEx(h, &p));
    numero("tamanho", p);
    VER(WriteFile(h, "X", 1, &n, 0));
    VER(GetFileSizeEx(h, &p));
    numero("tamanho", p);
    SetFilePointerEx(h, 10, 0, 0);
    ReadFile(h, b, 6, &n, 0);
    numero("vao", b[0] | b[1] | b[2] | b[3] | b[4]);
    numero("depois do vao", b[5]);
    SetFilePointerEx(h, 4, 0, 0);
    VER(SetEndOfFile(h));
    GetFileSizeEx(h, &p);
    numero("tamanho", p);
    SetFilePointerEx(h, 8, 0, 0);
    VER(SetEndOfFile(h));
    GetFileSizeEx(h, &p);
    numero("tamanho", p);
    VER(FlushFileBuffers(h));
    VER(GetFileType(h));
    VER(WriteFile(h, "", 0, &n, 0));
    VER(CloseHandle(h));
    VER(CloseHandle(h));
    VER(ReadFile(h, b, 1, &n, 0));
    VER(GetFileSizeEx(h, &p));
    VER(SetFilePointerEx(h, 0, &p, 0));
    h = abrir(u"d.bin", LER, 0, 3, 0);
    VER(WriteFile(h, "x", 1, &n, 0));
    numero("gravados", n);
    VER(SetEndOfFile(h));
    VER(FlushFileBuffers(h));
    CloseHandle(h);
    h = abrir(u"d.bin", GRAVAR, 0, 3, 0);
    n = 99;
    VER(ReadFile(h, b, 1, &n, 0));
    numero("lidos", n);
    CloseHandle(h);
    h = abrir(u"d.bin", 4, 0, 3, 0); /* só acrescentar */
    SetFilePointerEx(h, 0, 0, 0);
    VER(WriteFile(h, "fim", 3, &n, 0));
    VER(GetFileSizeEx(h, &p));
    CloseHandle(h);
    h = abrir(u"d.bin", LER, 0, 3, 0);
    ReadFile(h, b, 60, &n, 0);
    numero("lidos", n);
    for (u32 i = 0; i < n; i++) numero(" ", (unsigned char)b[i]);
    CloseHandle(h);
    h = abrir(u"d.bin", 0, 0, 3, 0);
    VER(ReadFile(h, b, 1, &n, 0));
    VER(GetFileSizeEx(h, &p));
    CloseHandle(h);
    h = abrir(u"nul", LER | GRAVAR, 3, 3, 0);
    VER(GetFileType(h));
    VER(WriteFile(h, "abc", 3, &n, 0));
    numero("gravados", n);
    VER(ReadFile(h, b, 3, &n, 0));
    numero("lidos", n);
    CloseHandle(h);
    h = abrir(u"some.tmp", GRAVAR, 4, 1, 0x04000000);
    VERBOOL(GetFileAttributesW(u"some.tmp") != 0xffffffff);
    CloseHandle(h);
    VER(GetFileAttributesW(u"some.tmp"));
    g = GetStdHandle(SAIDA);
    VER(GetFileSizeEx((handle)0x7770, &p));
    h = abrir(u"desvio.txt", LER | GRAVAR, 3, 2, 0);
    VER(SetStdHandle(SAIDA, h));
    numero("trocou", GetStdHandle(SAIDA) == h);
    SetStdHandle(SAIDA, g);
    VER(SetStdHandle(5, h));
    GetFileSizeEx(h, &p);
    numero("desviado", p);
    CloseHandle(h);

    escrever("-- pastas\n");
    VER(CreateDirectoryW(u"pasta", 0));
    VER(CreateDirectoryW(u"PASTA", 0));
    VER(CreateDirectoryW(u"a.txt", 0));
    VER(CreateDirectoryW(u"x\\y", 0));
    VER(CreateDirectoryW(u"", 0));
    VER(CreateDirectoryW(u"pasta\\sub\\", 0));
    VER(CreateDirectoryW(u"p?", 0));
    criar(u"pasta\\um.txt", "um");
    TENTAR(u"pasta", LER, 7, 3, 0);
    TENTAR(u"pasta", GRAVAR, 7, 2, 0);
    TENTAR(u"pasta", LER, 7, 1, 0);
    TENTAR(u"pasta\\", GRAVAR, 7, 2, 0);
    TENTAR(u"pasta\\novo\\", GRAVAR, 7, 2, 0);
    TENTAR(u"pasta\\", LER, 7, 3, 0);
    TENTAR(u"pasta\\", LER, 7, 3, 0x02000000);
    TENTAR(u"pasta\\", GRAVAR, 7, 1, 0);
    TENTAR(u"pasta\\", GRAVAR, 7, 4, 0);
    TENTAR(u"pasta\\novo\\", GRAVAR, 7, 1, 0);
    TENTAR(u"pasta\\novo\\", GRAVAR, 7, 3, 0);
    TENTAR(u"pasta\\novo\\", GRAVAR, 7, 4, 0);
    TENTAR(u"pasta\\um.txt\\", GRAVAR, 7, 2, 0);
    TENTAR(u"pasta\\um.txt\\", GRAVAR, 7, 4, 0);
    TENTAR(u"nada\\novo\\", GRAVAR, 7, 2, 0);
    VER(DeleteFileW(u"pasta\\um.txt\\"));
    VER(DeleteFileW(u"a.txt\\b"));
    VER(RemoveDirectoryW(u"pasta"));
    VER(RemoveDirectoryW(u"nada"));
    VER(RemoveDirectoryW(u"nada\\nada"));
    VER(RemoveDirectoryW(u"a.txt"));
    VER(DeleteFileW(u"pasta"));
    VER(DeleteFileW(u"nada"));
    VER(DeleteFileW(u"nada\\nada"));
    VER(DeleteFileW(u"*"));
    VER(DeleteFileW(u""));
    VER(GetFileAttributesW(u"pasta") & 0x11);
    VER(GetFileAttributesW(u"a.txt") & 0x11);
    VER(GetFileAttributesW(u"nada"));
    VER(GetFileAttributesW(u"nada\\nada"));
    VER(GetFileAttributesW(u"a.txt\\nada"));
    VER(GetFileAttributesW(u"a.txt\\"));
    VER(GetFileAttributesW(u"pasta\\") & 0x11);
    VER(GetFileAttributesW(u""));
    VER(GetFileAttributesW(u"a*"));

    escrever("-- mover\n");
    criar(u"m1", "1");
    criar(u"m2", "22");
    VER(MoveFileExW(u"m1", u"m2", 0));
    VER(MoveFileExW(u"m1", u"m2", 1));
    VER(MoveFileExW(u"m1", u"m3", 0));
    VER(MoveFileExW(u"m2", u"M2", 0));
    listar(u"m*");
    VER(MoveFileExW(u"m2", u"nada\\m2", 0));
    VER(MoveFileExW(u"m2", u"pasta", 0));
    VER(MoveFileExW(u"m2", u"pasta", 1));
    VER(MoveFileExW(u"m2", u"m2", 0));
    VER(MoveFileExW(u"pasta", u"outra", 0));
    VER(MoveFileExW(u"outra", u"m2", 1));
    VER(GetFileAttributesW(u"m2") & 0x10); /* a pasta tomou o lugar do arquivo */
    VER(MoveFileExW(u"m2", u"pasta", 0));
    VER(MoveFileExW(u"pasta", u"pasta\\dentro", 0));
    VER(MoveFileExW(u"pasta", u"PASTA", 0));
    VER(MoveFileExW(u"PASTA", u"pasta", 0));
    CreateDirectoryW(u"vazia", 0);
    VER(MoveFileExW(u"vazia", u"pasta", 1));
    VER(MoveFileExW(u"pasta", u"vazia", 1));
    VER(MoveFileExW(u"b?", u"x", 0));
    VER(RemoveDirectoryW(u"vazia"));
    criar(u"m2", "22");

    escrever("-- so leitura\n");
    VER(SetFileAttributesW(u"m2", 1));
    VER(GetFileAttributesW(u"m2") & 0x11);
    TENTAR(u"m2", GRAVAR, 0, 3, 0);
    TENTAR(u"m2", GRAVAR, 0, 2, 0);
    TENTAR(u"m2", LER, 0, 3, 0);
    VER(DeleteFileW(u"m2"));
    VER(SetFileAttributesW(u"m2", 0x80));
    VER(DeleteFileW(u"m2"));
    VER(SetFileAttributesW(u"nada", 1));

    escrever("-- busca\n");
    criar(u"pasta\\Dois.TXT", "dois");
    criar(u"pasta\\tres.c", "tres!");
    criar(u"pasta\\sem_ponto", "");
    criar(u"pasta\\a.b.txt", "");
    criar(u"pasta\\_x", "");
    criar(u"pasta\\zz~1", "");
    listar(u"pasta\\*");
    listar(u"pasta\\*.*");
    listar(u"pasta\\*.txt");
    listar(u"pasta\\*.");
    listar(u"pasta\\???");
    listar(u"pasta\\????.*");
    listar(u"pasta\\dois.t?t");
    listar(u"pasta\\t*s*");
    listar(u"pasta\\???.txt");
    listar(u"pasta\\?.*");
    listar(u"pasta\\*b*");
    listar(u"pasta\\*o.???");
    listar(u"pasta\\*.b.*");
    listar(u"pasta\\*_*");
    listar(u".");
    listar(u"pasta\\UM.TXT");
    listar(u"pasta\\um.txt");
    listar(u"pasta\\");
    listar(u"pasta");
    listar(u"pasta\\nada*");
    listar(u"pasta\\sub\\*");
    listar(u"nada\\*");
    listar(u"a.txt\\*");
    listar(u"");
    listar(u"pas*\\*");
    VER(FindClose(INVALIDO));

    escrever("-- caminhos\n");
    completo(u"x");
    completo(u"x\\y\\..\\z");
    completo(u"x/y//z");
    completo(u".");
    completo(u".\\");
    completo(u"x.");
    completo(u"x. . ");
    completo(u"x.\\y");
    completo(u"x \\y");
    completo(u"...");
    completo(u"x\\...\\y");
    completo(u"C:\\a\\..\\..\\b");
    completo(u"x..\\y");
    completo(u"x...\\y");
    completo(u"x. .\\y");
    completo(u"x. \\y");
    completo(u"..a\\b");
    completo(u"x\\..");
    completo(u"x\\.");
    completo(u"x\\..\\");
    completo(u"x\\y..");
    completo(u"C:\\..");
    completo(u"C:/a//");
    completo(u"C:\\a\\ ");
    completo(u"nul.txt");
    completo(u"x\\com1");
    completo(u"x\\con");
    completo(u"nul. .");
    completo(u"nul:");
    completo(u"con.");
    completo(u"\\x");
    completo(u"nul ");
    completo(u"x\\nul");
    completo(u"con");
    completo(u"COM1");
    completo(u"com1.txt");
    completo(u"lpt9:");
    completo(u"aux.x\\y");
    completo(u"\\\\servidor");
    completo(u"\\\\servidor\\pasta");
    completo(u"c:/a/b/");
    completo(u"C:\\");
    completo(u"\\\\servidor\\pasta\\..\\..\\x");
    completo(u"\\\\?\\C:\\a\\..\\b.");
    completo(u"\\\\.\\C:\\a\\..\\b.");
    completo(u"nul");
    completo(u"C:\\x\\nul");
    completo(u"C:\\x\\com1.txt");
    completo(u"x*y");
    VER(GetFullPathNameW(u"C:\\abc", 0, 0, 0));
    u16 c[8];
    VER(GetFullPathNameW(u"C:\\abc", 6, c, 0));
    VER(GetFullPathNameW(u"C:\\abc", 7, c, 0));
    VER(GetFullPathNameW(u"", 7, c, 0));

    escrever("-- pasta atual\n");
    static u16 antes[600], depois[600];
    u32 tam = GetCurrentDirectoryW(600, antes);
    VERBOOL(GetCurrentDirectoryW(0, 0) == tam + 1);
    VERBOOL(GetCurrentDirectoryW(tam, depois) == tam + 1);
    VER(SetCurrentDirectoryW(u"PASTA"));
    numero("cresceu", GetCurrentDirectoryW(600, depois) - tam);
    largo(depois + tam);
    TENTAR(u"um.txt", LER, 0, 3, 0);
    VER(SetCurrentDirectoryW(u"nada"));
    VER(SetCurrentDirectoryW(u"um.txt"));
    VER(SetCurrentDirectoryW(u"..\\"));
    numero("voltou", GetCurrentDirectoryW(600, depois) == tam);
    escrever("-- fim\n");
    ExitProcess(0);
}
