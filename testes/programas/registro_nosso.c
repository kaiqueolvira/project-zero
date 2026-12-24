/* Registro do sistema: o que fica entre execuções e o que processos simultâneos veem.
   Escreve em HKEY_CURRENT_USER, por isso só roda no nosso sistema: no Windows, para antes de tudo. */
#include "registro.h"
#include <process.h>
#define CHAVE L"Software\\Teste"
static HK C;
static HK sub(WS n, u32 o) { HK k = 0; u32 r = RegCreateKeyExW(C, n, 0, 0, o, TUDO, 0, &k, 0); if (r) { printf("criar: %u\n", r); exit(4); } return k; }
static u32 conta(HK k, int valores) { u32 a = 0, b = 0; RegQueryInfoKeyW(k, 0, 0, 0, &a, 0, 0, &b, 0, 0, 0, 0); return valores ? b : a; }
int main(int n, char **a) {
    wchar_t w[40] = L""; u32 q = 80, i; HK k; const char *m = n > 1 ? a[1] : "";
    if (RegGetValueW(RAIZ(2), L"SOFTWARE\\Microsoft\\Windows NT\\CurrentVersion", L"ProductName", 2, 0, w, &q) || wcscmp(w, L"Basculante")) { printf("este teste nao roda aqui\n"); return 3; }
    V(RegCreateKeyExW(CU, CHAVE, 0, 0, 0, TUDO, 0, &C, 0));
    if (!strcmp(m, "gravar")) {
        k = sub(L"fixa", 0); V(RegSetValueExW(k, L"texto", 0, 1, L"dado", 10)); V(RegCreateKeyExW(C, L"some", 0, L"Classe", 1, TUDO, 0, &k, 0)); V(RegSetValueExW(k, L"v", 0, 4, "abcd", 4));
        RegCloseKey(sub(L"velha", 0)); V(RegRenameKey(C, L"velha", L"nova")); RegCloseKey(sub(L"apagada", 0)); V(RegDeleteKeyW(C, L"apagada")); V(RegCopyTreeW(C, L"fixa", sub(L"copia", 0)));
        V(RegSetKeyValueW(CU, L"Software\\Classes\\.teste", 0, 1, L"meu", 8)); V(RegCreateKeyExW(RAIZ(2), L"SOFTWARE\\Teste", 0, 0, 0, TUDO, 0, &k, 0)); V(RegCreateKeyExW(RAIZ(0), L".outro", 0, 0, 0, TUDO, 0, &k, 0)); V(RegDeleteKeyW(RAIZ(2), L"SOFTWARE\\Microsoft")); V(RegFlushKey(C));
    } else if (!strcmp(m, "ler")) {
        lista(C, 0); q = 80; V(RegGetValueW(RAIZ(0), L".teste", 0, 2, 0, w, &q)); printf("%ls\n", w); q = 80; V(RegGetValueW(RAIZ(0), L".txt", 0, 2, 0, w, &q)); printf("%ls\n", w);
    } else if (!strcmp(m, "disputa")) { /* cada processo grava o que é seu e disputa um contador de chaves */
        int eu = atoi(a[2]); k = sub(L"disputa", 0); int novas = 0;
        for (i = 0; i < 300; i++) { u32 d = 0, e; HK f; swprintf(w, 40, L"%d_%u", eu, i); e = RegSetValueExW(k, w, 0, 4, (u8 *)&i, 4); if (e) { printf("gravar %u: %u\n", i, e); return 5; }
            swprintf(w, 40, L"c%u", i); e = RegCreateKeyExW(k, w, 0, 0, 0, TUDO, 0, &f, &d); if (e) { printf("disputar %u: %u\n", i, e); return 5; } novas += d == 1; RegCloseKey(f);
            if (i % 3 == 0) { swprintf(w, 40, L"t%d", eu); f = 0; RegCreateKeyExW(k, w, 0, 0, 0, TUDO, 0, &f, 0); RegCloseKey(f); e = RegDeleteKeyW(k, w); if (e) { printf("apagar %u: %u\n", i, e); return 5; } } }
        printf("novas %d\n", novas);
    } else if (!strcmp(m, "conferir")) {
        k = sub(L"disputa", 0); printf("valores %u chaves %u\n", conta(k, 1), conta(k, 0)); u32 certos = 0;
        for (int p = 0; p < atoi(a[2]); p++) for (i = 0; i < 300; i++) { u32 v = 9999; q = 4; swprintf(w, 40, L"%d_%u", p, i); certos += !RegQueryValueExW(k, w, 0, 0, (u8 *)&v, &q) && v == i; } printf("certos %u\n", certos);
    } else if (!strcmp(m, "apagada")) { /* o outro processo apaga a chave que este tem aberta */
        k = sub(L"alheia", 0); fflush(stdout); printf("filho %d\n", (int)_spawnl(_P_WAIT, a[0], "filho", "apagar", NULL)); V(RegSetValueExW(k, L"v", 0, 4, "abcd", 4)); V(RegOpenKeyExW(C, L"alheia", 0, LER, &k)); V(RegDeleteTreeW(C, L"disputa"));
    } else if (!strcmp(m, "apagar")) V(RegDeleteKeyW(C, L"alheia"));
    printf("fim\n"); return 0;
}
