/* Finais que derrubam o processo: importam a saída e o código. */
#include "threads.h"
#include <excpt.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
static long filtro(struct ponteiros *p) { printf("filtro final %x\n", p->r->codigo); fflush(stdout); return 1; }
static long continua(struct ponteiros *p) { printf("continua %x\n", p->r->codigo); fflush(stdout); return p->r->codigo == 0xe0000001 ? -1 : 0; }
static long calado(struct ponteiros *p) { (void)p; return 1; }
static void despedida(void) { puts("atexit"); }
LONGE static int ler(volatile int *p) { return *p; }
LONGE static int descer(int n) { volatile char b[3000]; b[0] = (char)n; return descer(n + 1) + b[0]; }
static u32 WINAPI cai(void *p) { (void)p; __try { ler(0); } __finally { puts("final na thread"); fflush(stdout); } return 1; }
static u32 WINAPI sai(void *p) { Sleep(30); puts((char *)p); fflush(stdout); ExitProcess(21); }
static u32 WINAPI eterna(void *p) { (void)p; for (;;) Sleep(10); }
static void abrir(u32 (WINAPI *f)(void *)) { CreateThread(0, 0, f, "da outra", 0, 0); }
int main(int argc, char **argv) {
    const char *m = argc > 1 ? argv[1] : "";
    atexit(despedida);
    puts(m);
    fflush(stdout);
#define E(nome) if (!strcmp(m, nome))
    E("acesso") return ler(0);
    E("codigo") RaiseException(0xe0000155, 0, 0, 0);
    E("filtro") { SetUnhandledExceptionFilter(filtro); ler(0); }
    E("continua") { SetUnhandledExceptionFilter(continua); RaiseException(0xe0000001, 0, 0, 0); puts("seguiu"); fflush(stdout); RaiseException(0xe0000002, 0, 0, 0); }
    E("troca") { void *a = SetUnhandledExceptionFilter(filtro); printf("%d %d\n", SetUnhandledExceptionFilter(calado) == (void *)filtro, a != 0); fflush(stdout); ler(0); }
    E("abort") abort();
    E("rapida") __asm__ volatile("movl $5, %%ecx; int $0x29" ::: "ecx");
    E("pilha") return descer(0);
    E("ilegal") __asm__ volatile("ud2");
    E("parada") __asm__ volatile("int3");
    E("no_final") { __try { ler(0); } __finally { puts("final"); fflush(stdout); } }
    E("sair") { __try { ExitProcess(66); } __finally { puts("errado"); } }
    E("em_thread") { abrir(cai); Sleep(20000); }
    E("sair_em_thread") { abrir(sai); Sleep(20000); }
    E("principal_sai") { abrir(sai); ExitThread(4); }
    E("thread_esquecida") { abrir(eterna); Sleep(30); return 12; }
    return 3;
}
