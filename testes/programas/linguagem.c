#include <ctype.h>
#include <errno.h>
#include <locale.h>
#include <math.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <time.h>
#include <wchar.h>
/* Exercita a biblioteca C por cima da nossa kernel32. */
static __declspec(thread) int por_thread = 7;
static __declspec(thread) char zerado[300];

static int comparar(const void *a, const void *b) {
    int x = *(const int *)a, y = *(const int *)b;
    return (x > y) - (x < y);
}
static void despedida(void) { puts("atexit"); }
static void primeira(void) { puts("atexit, registrada antes"); }

int main(int argc, char **argv) {
    atexit(primeira);
    atexit(despedida);
    printf("argumentos: %d\n", argc - 1);
    for (int i = 1; i < argc; i++) printf("  [%s]\n", argv[i]);

    const wchar_t *v = _wgetenv(L"BASCULANTE_TESTE");
    printf("ambiente:");
    for (; v && *v; v++) printf(" %x", *v);
    printf("\nausente: %d\n", getenv("BASCULANTE_AUSENTE") == NULL);

    printf("%d %u %lld %x %05d|%-6s|%6s|%c|%%\n", -42, 42u, 1234567890123LL, 0xbeef, 42, "esq", "dir", 'z');
    printf("%f %.3e %g %.10f %a\n", 3.14159, 123456.789, 0.0001, sqrt(2.0), 1.5);
    printf("%g %g %g\n", INFINITY, -INFINITY, pow(2, 0.5));
    printf("%.17g %.0f\n", 0.1, 1e22);
    char texto[32];
    printf("%d", snprintf(texto, sizeof texto, "%s-%d", "texto comprido demais para caber aqui", 99));
    printf(" [%s]\n", texto);

    int lista[] = {5, 3, 9, -1, 0, 7};
    qsort(lista, 6, sizeof *lista, comparar);
    for (int i = 0; i < 6; i++) printf("%d ", lista[i]);
    puts("");

    uint32_t soma = 0, sorte = 1;
    unsigned char *blocos[200] = {0};
    size_t tamanhos[200] = {0};
    for (int volta = 0; volta < 20000; volta++) {
        sorte = sorte * 1103515245u + 12345u;
        int i = (sorte >> 16) % 200;
        size_t n = (sorte >> 8) % 5000 + 1;
        for (size_t k = 0; k < tamanhos[i]; k += 97) soma += blocos[i][k] == (unsigned char)i;
        blocos[i] = volta % 3 ? realloc(blocos[i], n) : (free(blocos[i]), malloc(n));
        if (!blocos[i]) return 1;
        memset(blocos[i], i, n);
        tamanhos[i] = n;
    }
    for (int i = 0; i < 200; i++) free(blocos[i]);
    printf("memoria: %u\n", soma);

    char *fim;
    long numero = strtol("123abc", &fim, 10);
    printf("%ld %s %g\n", numero, fim, strtod("2.5e3", NULL));
    errno = 0;
    strtol("99999999999999", NULL, 10);
    printf("errno %d\n", errno == ERANGE);
    printf("%d %d %d\n", isalpha('a') != 0, isdigit('x') != 0, toupper('q'));
    printf("%s\n", setlocale(LC_ALL, NULL));
    time_t t = 86400 * 365;
    char data[40];
    strftime(data, sizeof data, "%Y-%m-%d %H:%M:%S", gmtime(&t));
    puts(data);
    printf("relogio %d\n", time(NULL) > 1790000000 && clock() >= 0);

    int z = 0;
    for (int i = 0; i < 300; i++) z += zerado[i];
    printf("por thread %d %d\n", por_thread++, z);
    printf("por thread %d\n", por_thread);
    fputs("isto vai para o erro\n", stderr);
    printf("sem quebra no fim");
    exit(70000);
}
