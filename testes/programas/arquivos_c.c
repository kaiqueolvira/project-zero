#include <direct.h>
#include <errno.h>
#include <io.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
/* Arquivos pela biblioteca C. Roda numa pasta vazia e recebe linhas pela entrada. */
static void mostrar(const char *nome, const char *modo) {
    FILE *f = fopen(nome, modo);
    if (!f) { printf("%s: errno %d\n", nome, errno); return; }
    int c, n = 0;
    printf("%s (%s):", nome, modo);
    while ((c = fgetc(f)) != EOF) { printf(" %02x", c); n++; }
    printf(" = %d, fim %d, erro %d\n", n, feof(f) != 0, ferror(f) != 0);
    fclose(f);
}
int main(void) {
    char linha[64];
    int linhas = 0;
    while (fgets(linha, sizeof linha, stdin)) {
        linha[strcspn(linha, "\n")] = 0;
        printf("entrada %d [%s]\n", ++linhas, linha);
    }
    printf("fim da entrada %d\n", feof(stdin) != 0);

    FILE *f = fopen("texto.txt", "w");
    if (!f) return 1;
    fprintf(f, "linha %d\nlinha %s\n", 1, "dois");
    fclose(f);
    mostrar("texto.txt", "r");
    mostrar("texto.txt", "rb");
    f = fopen("texto.txt", "a+");
    fputs("tres\n", f);
    rewind(f);
    while (fgets(linha, sizeof linha, f)) printf("> %s", linha);
    printf("posicao %ld\n", ftell(f));
    fclose(f);

    f = fopen("dados.bin", "w+b");
    unsigned soma = 0, lida = 0;
    for (int i = 0; i < 50000; i++) { int v = i * 2654435761u; soma += v; fwrite(&v, sizeof v, 1, f); }
    fseek(f, 0, SEEK_END);
    printf("tamanho %ld\n", ftell(f));
    fseek(f, 40000, SEEK_SET);
    int v;
    fread(&v, sizeof v, 1, f);
    printf("item %d\n", v == (int)(10000 * 2654435761u));
    rewind(f);
    while (fread(&v, sizeof v, 1, f) == 1) lida += v;
    printf("soma %d\n", soma == lida);
    fclose(f);

    mostrar("nao_existe.txt", "r");
    mostrar("nao\\existe.txt", "r");
    printf("mkdir %d", _mkdir("pasta"));
    printf(" de novo %d", _mkdir("pasta"));
    printf(" errno %d\n", errno);
    mostrar("pasta", "r");
    printf("rename %d\n", rename("texto.txt", "pasta/novo.txt"));
    mostrar("PASTA\\NOVO.TXT", "rb");
    printf("access %d %d\n", _access("pasta/novo.txt", 0), _access("texto.txt", 0));
    f = fopen("pasta/outro.log", "w");
    fclose(f);
    struct _finddata_t a;
    intptr_t h = _findfirst("pasta/*", &a);
    if (h != -1) {
        do printf("  %s %ld %s\n", a.name, (long)a.size, a.attrib & _A_SUBDIR ? "pasta" : "arquivo");
        while (_findnext(h, &a) == 0);
        _findclose(h);
    }
    printf("rmdir %d errno %d\n", _rmdir("pasta"), errno);
    printf("remove %d %d\n", remove("pasta/novo.txt"), remove("pasta/outro.log"));
    printf("rmdir %d\n", _rmdir("pasta"));
    printf("remove %d", remove("nada"));
    printf(" errno %d\n", errno);
    f = freopen("desvio.txt", "w", stdout);
    puts("isto vai para o arquivo");
    fclose(f);
    f = fopen("desvio.txt", "r");
    fgets(linha, sizeof linha, f);
    fprintf(stderr, "desviado: %s", linha);
    return 3;
}
