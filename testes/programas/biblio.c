/* O que a comparação por sorteio não cobre: ordenação, disco, idioma, ambiente, memória e fluxos abertos por nome. */
#include <direct.h>
#include <errno.h>
#include <float.h>
#include <process.h>
#include <io.h>
#include <fcntl.h>
#include <locale.h>
#include <malloc.h>
#include <math.h>
#include <search.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/stat.h>
#include <sys/utime.h>
#include <time.h>
#include <wchar.h>
#define I(x) do { errno = 0; long long r_ = (long long)(x); printf("  %s = %lld errno %d\n", #x, r_, errno); } while (0)
#define T(x) do { errno = 0; const char *r_ = (x); printf("  %s = %s errno %d\n", #x, r_ ? r_ : "nulo", errno); } while (0)
static void calado(const wchar_t *a, const wchar_t *b, const wchar_t *c, unsigned d, uintptr_t e) { printf("  parametro invalido\n"); }
static int chamadas;
static int cresce(const void *a, const void *b) { chamadas++; return *(const int *)a - *(const int *)b; }
static int por_dezena(const void *a, const void *b) { return *(const int *)a / 10 - *(const int *)b / 10; }
static unsigned pedidos;
static int anota(const void *a, const void *b) { int x = *(const int *)a, y = *(const int *)b; pedidos = pedidos * 31 + x * 100 + y; return x / 10 - y / 10; }
static int com_ctx(void *c, const void *a, const void *b) { ++*(int *)c; return *(const int *)b - *(const int *)a; }
static void ordenar(void) {
    puts("ordem"); int v[200], x = 1;
    for (int n = 0; n < 200; n += n < 12 ? 1 : 37) {
        for (int i = 0; i < n; i++) v[i] = (x = x * 1103515245 + 12345) >> 16 & 255;
        qsort(v, n, 4, cresce); int certo = 1; for (int i = 1; i < n; i++) certo &= v[i - 1] <= v[i]; printf("  %d %d", n, certo);
    }
    puts(""); int k = 0; int w[9] = {5, 3, 9, 1, 7, 3, 8, 2, 6}; qsort_s(w, 9, 4, com_ctx, &k); for (int i = 0; i < 9; i++) printf(" %d", w[i]); printf(" ctx %d\n", k > 0);
    int s[] = {1, 3, 5, 7, 9, 11}; for (int i = 0; i < 13; i++) { int *p = bsearch(&i, s, 6, 4, cresce); printf(" %d", p ? (int)(p - s) : -1); } puts("");
    unsigned n = 6; int novo = 4; int g[8] = {1, 3, 5, 7, 9, 11}; int *p = _lfind(&novo, g, &n, 4, cresce); printf("  lfind %d", p ? 1 : 0); p = _lsearch(&novo, g, &n, 4, cresce); printf(" lsearch %d %u %d\n", (int)(p - g), n, g[6]);
    int m[] = {31, 12, 35, 18, 11, 39}; qsort(m, 6, 4, por_dezena); for (int i = 0; i < 6; i++) printf(" %d", m[i] / 10); puts("");
    // A ordem dos iguais e a sequência das comparações.
    for (int n = 2; n < 120; n += n < 24 ? 1 : 19) {
        for (int i = 0; i < n; i++) v[i] = ((x = x * 1103515245 + 12345) >> 16 & 7) * 10 + i % 10;
        pedidos = 0; qsort(v, n, 4, anota); printf("  %d %08x", n, pedidos); for (int i = 0; i < n && n < 24; i++) printf(" %d", v[i]); puts("");
    }
    I(abs(-5)); I(labs(-7)); I(_abs64(-9)); div_t d = div(-17, 5); ldiv_t l = ldiv(17, -5); lldiv_t q = lldiv(-17, -5); printf("  div %d %d %ld %ld %lld %lld\n", d.quot, d.rem, l.quot, l.rem, q.quot, q.rem);
    srand(1); for (int i = 0; i < 6; i++) printf(" %d", rand()); srand(12345); for (int i = 0; i < 6; i++) printf(" %d", rand()); puts("");
    printf("  %x %x %llx %x %x %llx\n", _rotl(0x80000001, 4), _rotr(0x80000001, 4), _rotl64(0x8000000000000001, 4), _byteswap_ushort(0x1234), (unsigned)_byteswap_ulong(0x12345678), _byteswap_uint64(0x123456789abcdef0));
    char t[] = "abcdef"; _swab(t, t, 6); printf("  %s\n", t); errno = 0; qsort_s(NULL, 3, 4, com_ctx, 0); printf("  qsort_s nulo errno %d\n", errno); I(bsearch_s(NULL, NULL, 1, 4, com_ctx, 0) != 0);
}
static void mostrar(const char *n) {
    struct _stat64 s; memset(&s, 0x55, sizeof s); errno = 0; int r = _stat64(n, &s);
    if (r) printf("  stat [%s] %d errno %d\n", n, r, errno); else printf("  stat [%s] modo %o tam %lld ligacoes %d dev %d %d ino %d uid %d gid %d\n", n, s.st_mode, s.st_mode & _S_IFDIR ? 0 : s.st_size, s.st_nlink, s.st_dev, s.st_rdev, s.st_ino, s.st_uid, s.st_gid);
}
static void disco(void) {
    puts("disco"); FILE *f;
    I(_mkdir("pasta")); I(_mkdir("pasta")); I(_mkdir("nao\\ha")); I(_mkdir("")); I(_rmdir("nao")); I(_chdir("nao")); I(_chdir("pasta"));
    char b[600]; T(strrchr(_getcwd(b, 600), '\\')); I(_getcwd(b, 3) != 0); I(_chdir("..")); I(_getdrive()); I(_chdrive(3)); I(_chdrive(40)); T(_getdcwd(3, b, 600) ? "ok" : 0);
    f = fopen("pasta\\um.txt", "wb"); fputs("12345", f); fclose(f); f = fopen("pasta\\dois.exe", "wb"); fclose(f);
    mostrar("pasta\\um.txt"); mostrar("pasta"); mostrar("pasta\\"); mostrar("pasta/dois.exe"); mostrar("nada"); mostrar(""); mostrar("."); mostrar("C:\\"); mostrar("pasta\\*"); mostrar("nul");
    I(_access("pasta\\um.txt", 0)); I(_access("pasta\\um.txt", 6)); I(_access("nada", 0)); I(_access("pasta", 2)); I(_access("pasta", 9)); I(_chmod("pasta\\um.txt", _S_IREAD)); I(_access("pasta\\um.txt", 2)); mostrar("pasta\\um.txt"); I(fopen("pasta\\um.txt", "r+") != 0); I(remove("pasta\\um.txt")); I(_chmod("pasta\\um.txt", _S_IREAD | _S_IWRITE)); I(_chmod("nada", 0)); I(_chmod("nada", 7));
    struct _utimbuf u = {1000000000, 1100000000}; I(_utime("pasta\\um.txt", &u)); struct _stat s; _stat("pasta\\um.txt", &s); printf("  tempos %lld %lld\n", (long long)s.st_atime, (long long)s.st_mtime); I(_utime("nada", &u));
    I(rename("pasta\\um.txt", "pasta\\tres.txt")); I(rename("pasta\\um.txt", "x")); I(rename("pasta\\tres.txt", "pasta\\dois.exe")); I(rename("pasta\\tres.txt", "nao\\ha"));
    struct _finddata_t d; intptr_t h = _findfirst("pasta\\*.*", &d); do printf("  achou %s atrib %x tam %lu\n", d.name, d.attrib & ~0x20, d.attrib & 16 ? 0 : d.size); while (!_findnext(h, &d)); printf("  errno %d\n", errno); I(_findclose(h)); I(_findfirst("nada*", &d)); I(_findfirst("nao\\x", &d)); I(_findnext(-1, &d)); I(_findclose(-1));
    I(_unlink("pasta")); I(_unlink("nada")); I(remove("pasta\\tres.txt")); I(_rmdir("pasta")); I(_unlink("pasta\\dois.exe")); I(_rmdir("pasta"));
    static const char *c[] = {"a", "a\\..\\b", ".", "..\\x", "\\x\\y", "c:\\a\\.\\b\\..\\c", "c:/a//b", "a.", "a ", "\\\\s\\p\\x", "", "nul", "C:"};
    for (int i = 0; i < 13; i++) { char *p = _fullpath(b, c[i], 600), *g = _getcwd(0, 0); size_t n = strlen(g); while (n && g[n - 1] != '\\') n--; printf("  full [%s] ", c[i]); if (!p) printf("nulo %d\n", errno); else if (!strncmp(p, g, n)) printf("~%s\n", p + n); else puts(p); free(g); }
    I(_fullpath(b, "abc", 3) != 0);
    static const char *q[] = {"c:\\pasta\\nome.ext", "nome", ".oculto", "a.b.c", "c:nome", "\\\\s\\p\\n.e", "pasta/", "", "x:\\"};
    for (int i = 0; i < 9; i++) { char dr[3], di[256], n[256], e[256], j[600]; _splitpath(q[i], dr, di, n, e); _makepath(j, dr, di, n, e); printf("  [%s] [%s] [%s] [%s] [%s] -> [%s]\n", q[i], dr, di, n, e, j); }
    char m[2][4]; _makepath(b, "d", "a/b", "n", "e"); T(b); _makepath(b, 0, "a\\", "n", ".e"); T(b); I(_makepath_s(b, 5, "c", "abc", "n", "e")); I(_splitpath_s("c:\\abcdef\\n.e", m[0], 4, m[1], 4, 0, 0, 0, 0)); I(_splitpath_s("c:\\n.e", m[0], 1, 0, 0, 0, 0, 0, 0));
    char tm[] = "abXXXXXX", ts[] = "abXXXXX"; T(_mktemp(tm) ? "ok" : 0); T(_mktemp(ts) ? "ok" : 0); I(_mktemp_s(b, 3)); T(tmpnam(b) ? "ok" : 0); f = tmpfile(); I(f != 0); if (f) { fputs("xyz", f); rewind(f); T(fgets(b, 9, f)); fclose(f); }
    f = fopen("proc.txt", "w"); fclose(f); _searchenv("proc.txt", "PATH", b); I(b[0] != 0); _searchenv("nao_ha.txt", "PATH", b); I(b[0]); remove("proc.txt");
}
static void idioma(void) {
    puts("idioma"); static const char *n[] = {"", "C", "POSIX", "en-US", "pt-BR", "xx-YY", ".UTF8", ".1252", "C.UTF-8", "en-US.UTF-8", "LC_CTYPE=pt-BR", "en-US.99999"};
    T(setlocale(LC_ALL, 0));
    for (int i = 1; i < 3; i++) T(setlocale(LC_ALL, n[i])); T(setlocale(9, "C")); T(setlocale(LC_CTYPE, "en-US.UTF-8")); T(setlocale(LC_ALL, 0)); T(setlocale(LC_ALL, setlocale(LC_ALL, 0))); T(setlocale(LC_NUMERIC, "nada-NADA")); T(setlocale(LC_ALL, "C"));
    struct lconv *l = localeconv(); printf("  [%s][%s][%s] %d %d [%s][%s] %d %d\n", l->decimal_point, l->thousands_sep, l->grouping, l->int_frac_digits, l->p_sign_posn, l->currency_symbol, l->positive_sign, l->frac_digits, l->n_cs_precedes);
    setlocale(LC_CTYPE, ".UTF8"); I(MB_CUR_MAX); wchar_t w[9]; I(mbstowcs(w, "a\xc3\xa9\xe2\x82\xac", 9)); printf("  %x %x %x\n", w[0], w[1], w[2]); I(mblen("\xe2\x82\xac", 3)); I(mblen("\xe2\x82", 2)); I(mbtowc(w, "\xff", 1)); char b[9]; I(wctomb(b, 0x20ac)); I(wcstombs(b, L"\xe9", 9)); setlocale(LC_CTYPE, "C"); I(MB_CUR_MAX); I(mbtowc(w, "\xe9", 1)); I(wctomb(b, 0x20ac)); I(wctomb(b, 0xe9));
}
static void resto(void) {
    puts("resto"); I(_putenv("A_B=1")); T(getenv("a_b")); I(_putenv("A_B=")); T(getenv("A_B")); I(_putenv("semigual")); I(_putenv_s("Q", "7")); size_t n; char b[8]; I(getenv_s(&n, b, 8, "Q")); I(n); I(getenv_s(&n, b, 1, "Q")); char *p; I(_dupenv_s(&p, &n, "Q")); T(p); free(p);
    p = malloc(10); I(_msize(p)); p = realloc(p, 100); I(_msize(p)); I(_expand(p, 50) != 0); free(p); p = calloc(3, 5); I(_msize(p)); I(p[14]); free(p); I(calloc((size_t)-1, 3) != 0); I(malloc((size_t)-1) != 0); p = _aligned_malloc(100, 64); I((size_t)p % 64); I(_aligned_msize(p, 64, 0)); _aligned_free(p); I(_heapchk()); I(_aligned_malloc(8, 3) != 0); p = _recalloc(0, 4, 4); I(_msize(p)); free(p);
    for (int i = -1; i < 45; i += 7) printf("  %d %s\n", i, strerror(i)); char e[60]; I(strerror_s(e, 6, 2)); T(e); errno = 2; T(_strerror("eu")); errno = 13; perror("aviso");
    FILE *f = fopen("a.txt", "w+"); I(f != 0); I(fprintf(f, "%d %s\n", 42, "oi")); I(fflush(f)); rewind(f); int k; char s[9]; I(fscanf(f, "%d %8s", &k, s)); printf("  %d %s\n", k, s); I(fgetc(f)); I(fgetc(f)); I(feof(f)); fclose(f); I(fopen("a.txt", "q") != 0); I(fopen("nao\\ha", "r") != 0); FILE *g; I(fopen_s(&g, "nada", "r")); I(freopen("a.txt", "a", stderr) != 0); fputs("mais", stderr); fclose(stderr); f = fopen("a.txt", "r"); while (fgets(s, 9, f)) printf("  [%s]\n", s); fclose(f); remove("a.txt");
    I(_fcloseall()); I(_getpid() > 0); I(_umask(0)); I(_umask(0777)); clock_t c = clock(); I(c >= 0); time_t t = time(0); I(t > 1700000000);
    double y, z = modf(-3.25, &y); printf("  %g %g\n", z, y); printf("  %.17g %.17g %.17g\n", sqrt(2), floor(-0.5), fabs(-1.5)); printf("  %d %d\n", _fpclass(-0.0), _finite(1e308));
}
int main(void) { _set_invalid_parameter_handler(calado); setvbuf(stdout, 0, _IOFBF, 1 << 16); ordenar(); disco(); idioma(); resto(); return 0; }
