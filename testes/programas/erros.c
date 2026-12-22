#include "apis.h"
/* Dados com ponteiros exigem relocação; vetor sem valor inicial exige memória zerada. */
static const char *volatile textos[] = {"um\n", "dois\n", "tres\n"};
static volatile unsigned char zerado[20000];

void inicio(void) {
    u32 n = 99, soma = 0;
    for (int i = 0; i < 3; i++) escrever(textos[i]);
    for (int i = 0; i < 20000; i++) soma += zerado[i];
    numero("zerado", soma);
    SetLastError(1234);
    numero("ultimo", GetLastError());
    numero("padrao invalido", (unsigned long long)GetStdHandle(5));
    numero("erro", GetLastError());
    SetLastError(0);
    numero("gravar em -1", WriteFile((handle)-1, "x", 1, &n, 0));
    numero("erro", GetLastError());
    numero("gravados", n);
    SetLastError(0);
    n = 99;
    numero("gravar em 0", WriteFile(0, "x", 1, &n, 0));
    numero("erro", GetLastError());
    numero("gravados", n);
    SetLastError(77);
    n = 99;
    numero("gravar nada", WriteFile(GetStdHandle(SAIDA), "", 0, &n, 0));
    numero("gravados", n);
    SetLastError(77);
    WriteFile(GetStdHandle(SAIDA), "ok\n", 3, &n, 0);
    numero("sucesso preserva erro", GetLastError());
    WriteFile(GetStdHandle(ERRO), "no erro\n", 8, &n, 0);
    ExitProcess(300);
}
