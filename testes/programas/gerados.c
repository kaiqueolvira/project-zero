/* A família _spawn da biblioteca C: como procura o programa, junta os argumentos e devolve o código. */
#include <errno.h>
#include <io.h>
#include <process.h>
#include <fcntl.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <wchar.h>
#include <direct.h>
__declspec(dllimport) unsigned __stdcall GetModuleFileNameW(void *, wchar_t *, unsigned);
__declspec(dllimport) unsigned short *__stdcall GetCommandLineW(void);
#define VER(x) do { fflush(stdout); errno = 0; intptr_t r_ = (x); int e_ = errno; if (r_ > 4000) r_ = 4000; printf("%s = %d errno %d\n", #x, (int)r_, e_); fflush(stdout); } while (0)
static void calado(const wchar_t *a, const wchar_t *b, const wchar_t *c, unsigned d, uintptr_t e) { printf("  parametro invalido\n"); }
static void copiar(const wchar_t *de, const wchar_t *para) {
    static char b[1 << 20]; FILE *a = _wfopen(de, L"rb"), *c = _wfopen(para, L"wb"); size_t k = fread(b, 1, sizeof b, a);
    fwrite(b, 1, k, c); fclose(a); fclose(c);
}
int main(int n, char **v) {
    /* Só o primeiro abre outros; "z z" muda a posição dos argumentos do filho. */
    int quem = n > 2 && !strcmp(v[2], "filho"); v += quem; n -= quem;
    if (n > 1 && !strcmp(v[1], "filho")) {
        const wchar_t *l = wcsstr(GetCommandLineW(), L"filho");
        printf("  filho %d linha [%ls] zero <%s>", n, l, v[0]);
        for (int i = 2; i < n; i++) printf(" <%s>", v[i]);
        printf(" SO=%s TESTE=%d\n", getenv("SO_FILHO") ? getenv("SO_FILHO") : "-", getenv("PATH") != 0);
        if (n > 2 && !strcmp(v[2], "fd")) { int d = atoi(v[3]); long p = _lseek(d, 0, SEEK_CUR); int k = _write(d, "do filho\n", 9); printf("  fd %d escreveu %d errno %d\n", p >= 0, k, k < 0 ? errno : 0); }
        return n > 2 ? atoi(v[2]) : 7;
    }
    if (getenv("NETO")) { printf("  filho sem o nome %d <%s>\n", n, v[0]); return 9; }
    _putenv("NETO=1"); _set_invalid_parameter_handler(calado);
    wchar_t eu[600]; char u[1200]; GetModuleFileNameW(0, eu, 600); wcstombs(u, eu, 1200);
    _mkdir("sub"); copiar(eu, L"aqui.exe"); copiar(eu, L"sub\\la.exe"); copiar(eu, L"ponto.x.exe"); copiar(eu, L"troca.com"); copiar(eu, L"semext");
    FILE *t = fopen("texto.exe", "w"); fputs("nada", t); fclose(t);
    VER(_spawnl(_P_WAIT, u, "zero", "filho", "5", NULL));
    VER(_spawnl(_P_WAIT, "aqui.exe", "zero", "filho", "300", "com espaco", "", "asp\"as", "fim\\", NULL));
    VER(_spawnl(_P_WAIT, "aqui", "z z", "filho", NULL));
    VER(_spawnl(_P_WAIT, ".\\aqui", "x", "filho", "-1", NULL));
    VER(_spawnl(_P_WAIT, "ponto.x", "x", "filho", "1", NULL));
    VER(_spawnl(_P_WAIT, "ponto.x.exe", "x", "filho", "1", NULL));
    VER(_spawnl(_P_WAIT, "troca", "x", "filho", "2", NULL));
    VER(_spawnl(_P_WAIT, "semext", "x", "filho", "3", NULL));
    VER(_spawnl(_P_WAIT, "semext.", "x", "filho", "3", NULL));
    VER(_spawnl(_P_WAIT, "sub/la", "x", "filho", "4", NULL));
    VER(_spawnl(_P_WAIT, "la", "x", "filho", "4", NULL));
    VER(_spawnlp(_P_WAIT, "la", "x", "filho", "4", NULL));
    _putenv("PATH=C:\\nao;sub;C:\\"); VER(_spawnlp(_P_WAIT, "la", "x", "filho", "4", NULL));
    VER(_spawnlp(_P_WAIT, "aqui", "x", "filho", "4", NULL));
    VER(_spawnlp(_P_WAIT, ".\\la", "x", "filho", "4", NULL));
    VER(_spawnlp(_P_WAIT, "sub/la.exe", "x", "filho", "4", NULL));
    VER(_spawnl(_P_WAIT, "nao_ha", "x", NULL)); VER(_spawnl(_P_WAIT, "sub", "x", NULL)); VER(_spawnl(_P_WAIT, "nao\\ha", "x", NULL)); VER(_spawnl(_P_WAIT, "texto", "x", NULL));
    VER(_spawnl(9, "aqui", "x", NULL)); VER(_spawnl(_P_WAIT, NULL, "x", NULL)); VER(_spawnl(_P_WAIT, "", "x", NULL)); VER(_spawnl(_P_WAIT, "aqui", NULL)); VER(_spawnl(_P_WAIT, "aqui", "", NULL));
    const char *a[] = {"x", "filho", "8", "vetor", 0}, *vazio[] = {0}, *amb[] = {"SO_FILHO=sim", "NETO=1", 0}; const wchar_t *w[] = {L"x", L"filho", L"9", L"largo", 0}, *wamb[] = {L"SO_FILHO=largo", L"NETO=1", 0};
    VER(_spawnv(_P_WAIT, "aqui", a)); VER(_spawnv(_P_WAIT, "aqui", vazio)); VER(_spawnv(_P_WAIT, "aqui", NULL));
    VER(_spawnve(_P_WAIT, "aqui", a, amb)); VER(_spawnve(_P_WAIT, "aqui", a, NULL)); VER(_spawnve(_P_WAIT, "aqui", a, vazio)); VER(_spawnvp(_P_WAIT, "la", a)); VER(_spawnvpe(_P_WAIT, "la", a, amb));
    VER(_wspawnv(_P_WAIT, L"aqui", w)); VER(_wspawnve(_P_WAIT, L"aqui", w, wamb)); VER(_wspawnl(_P_WAIT, L"aqui", L"x", L"filho", L"6", NULL)); VER(_wspawnlp(_P_WAIT, L"la", L"x", L"filho", L"6", NULL));
    VER(_spawnle(_P_WAIT, "aqui", "x", "filho", "6", NULL, amb)); VER(_spawnlpe(_P_WAIT, "la", "x", "filho", "6", NULL, amb)); VER(_wspawnle(_P_WAIT, L"aqui", L"x", L"filho", L"6", NULL, wamb));
    // O pai grava tudo antes de abrir o filho e só escreve depois que ele termina.
    fflush(stdout); int s = 77; intptr_t p = _spawnl(_P_NOWAIT, "aqui", "x", "filho", "11", NULL);
    VER(_cwait(&s, p, 0) == p); printf("estado %d\n", s);
    s = 77; VER(_cwait(&s, p, 0)); printf("estado %d\n", s); s = 77; VER(_cwait(&s, 0, 0)); printf("estado %d\n", s); s = 77; VER(_cwait(&s, -1, 0)); printf("estado %d\n", s); s = 77; VER(_cwait(&s, 0x7654, 0)); printf("estado %d\n", s);
    fflush(stdout); p = _spawnl(_P_NOWAITO, "aqui", "x", "filho", "12", NULL); VER(_cwait(NULL, p, 1) == p);
    fflush(stdout); p = _spawnl(_P_NOWAIT, "aqui", "x", "filho", "-3", NULL); VER(_cwait(&s, p, 7) == p); printf("estado %x\n", s);
    VER(_spawnl(_P_DETACH, "nao_ha", "x", NULL));
    char num[2][12]; int d = _open("herda.txt", _O_CREAT | _O_RDWR, 0600), f = _open("nao.txt", _O_CREAT | _O_RDWR | _O_NOINHERIT, 0600);
    sprintf(num[0], "%d", d); sprintf(num[1], "%d", f);
    VER(_spawnl(_P_WAIT, "aqui", "x", "filho", "fd", num[0], NULL)); VER(_spawnl(_P_WAIT, "aqui", "x", "filho", "fd", num[1], NULL));
    printf("herda.txt tem %ld\n", _lseek(d, 0, SEEK_END)); _close(d); _close(f);
    if (n > 1) { VER(_execl("nao_ha", "x", NULL)); fflush(stdout); _execl("aqui", "x", "filho", "21", NULL); }
    return 3;
}
