#include "excecoes.h"
#include <excpt.h>
#include <setjmp.h>
#include <signal.h>
#include <stdio.h>
#include <string.h>
/* O clang só protege chamadas dentro de __try, então as faltas ficam em funções separadas. */
_Static_assert(sizeof(struct contexto) == 1232, "contexto");
_Static_assert(offsetof(struct contexto, r) == 0x78 && offsetof(struct contexto, xmm) == 0x1a0, "contexto");
static volatile int zero;
static _Alignas(4096) volatile u8 pagina[4096];
static struct registro visto;

LONGE static void lancar(u32 codigo, u32 opcoes) { RaiseException(codigo, opcoes, 0, 0); }
LONGE static int ler(volatile int *p) { return *p; }
LONGE static void gravar(volatile int *p, int v) { *p = v; }
LONGE static void dividir(int a) { zero = a / zero; }
LONGE static void executar(void *p) { void (*volatile f)(void) = p; f(); zero = 0; }
LONGE static void ilegal(void) { __asm__ volatile("ud2"); }
LONGE static void privilegiada(void) { __asm__ volatile("hlt"); }
LONGE static void parada(void) { __asm__ volatile("int3; nop"); }
LONGE static void torto(void) { _Alignas(16) char b[32]; __asm__ volatile("movaps 1(%0), %%xmm0" :: "r"(b) : "xmm0"); }
LONGE static void estouro_inteiro(void) { __asm__ volatile("movl $0x80000000, %%eax; cltd; movl $-1, %%ecx; idivl %%ecx" ::: "eax", "ecx", "edx"); }
LONGE static void nao_canonico(void) { __asm__ volatile("movq $0x1234567812345678, %%rax; movb (%%rax), %%al" ::: "rax"); }
LONGE static void passo(void) { __asm__ volatile("pushfq; orl $0x100, (%%rsp); popfq; nop; nop" ::: "cc", "memory"); }

LONGE static void flutuante(u32 mascara, double a, double b) {
    __asm__ volatile("ldmxcsr %0; divsd %2, %1; mulsd %1, %1" : "+m"(mascara), "+x"(a) : "x"(b));
}
LONGE static void dividir_memoria(int i) {
    static volatile int v[4] = {3, 0, 0, 7};
    __asm__ volatile("movl $1, %%eax; cltd; idivl 4(%0,%1,4)" :: "r"(v), "r"((u64)i) : "eax", "edx", "cc");
}

/* O operando é dh; rsi tem o mesmo número dele. */
LONGE static void dividir_alto(u32 dh, u32 rsi) {
    __asm__ volatile("movl %0, %%edx; movl %1, %%esi; movl $0x7000, %%eax; divb %%dh" :: "r"(dh << 8), "r"(rsi) : "eax", "edx", "rsi", "cc");
}

static int guardar(struct _EXCEPTION_POINTERS *e, int resposta) {
    visto = *((struct ponteiros *)e)->r;
    return resposta;
}
static void mostrar(const char *nome) {
    printf("%s: %08x opcoes %x anterior %d parametros %u", nome, visto.codigo, visto.opcoes, visto.anterior != 0, visto.quantos);
    for (u32 i = 0; i < visto.quantos && i < 15; i++) {
        u64 v = visto.info[i];
        if (v - (u64)pagina < 4096) printf(" pagina+%x", (int)(v - (u64)pagina)); else printf(" %llx", v);
    }
    puts("");
}
#define PEGAR(nome, corpo) \
    __try { corpo; puts("nao lancou"); } \
    __except (guardar(GetExceptionInformation(), 1)) { mostrar(nome); }

static void faltas(void) {
    u32 antiga;
    PEGAR("ler nulo", ler(0));
    PEGAR("gravar nulo", gravar((int *)16, 1));
    PEGAR("ler longe", ler((int *)0x7ffff0000000));
    PEGAR("executar nulo", executar(0));
    PEGAR("executar dados", executar((void *)pagina));
    PEGAR("nao canonico", nao_canonico());
    PEGAR("dividir", dividir(5));
    PEGAR("estouro inteiro", estouro_inteiro());
    PEGAR("memoria", dividir_memoria(1));
    for (int i = 0; i < 4; i++) PEGAR("byte alto", dividir_alto(i & 1, i >> 1));
    static const u32 mascaras[] = {0x1f00, 0x1d80, 0x1b80, 0x1780};
    for (int i = 0; i < 4; i++) PEGAR("flutuante", flutuante(mascaras[i], i == 1 ? 1 : i == 2 ? 1e300 : i == 3 ? 1e-300 : 0, i == 1 ? 0 : i == 0 ? 0 : 1));
    PEGAR("ilegal", ilegal());
    PEGAR("privilegiada", privilegiada());
    PEGAR("parada", parada());
    PEGAR("torto", torto());
    PEGAR("passo", passo());
    pagina[0] = 9;
    VirtualProtect((void *)pagina, 4096, 2, &antiga);
    PEGAR("gravar protegida", gravar((int *)(pagina + 8), 1));
    printf("lida %d\n", pagina[0]);
    VirtualProtect((void *)pagina, 4096, 1, &antiga);
    PEGAR("ler protegida", ler((int *)(pagina + 4092)));
    VirtualProtect((void *)pagina, 4096, 4, &antiga);
}

static void parametros(void) {
    u64 v[20];
    for (int i = 0; i < 20; i++) v[i] = i * 3;
    static const u32 codigos[] = {0, 1, 0xe0000001, 0x10000000, 0xf0000001, 0xc0000005, 0x80000003};
    for (int i = 0; i < 7; i++) PEGAR("codigo", lancar(codigos[i], 0));
    static const u32 opcoes[] = {1, 2, 4, 8, 0x10, 0x20, 0x40, 0x80, 0xffffffff};
    for (int i = 0; i < 9; i++) PEGAR("opcoes", lancar(0xe0000002, opcoes[i]));
    PEGAR("tres", RaiseException(0xe0000003, 0, 3, v));
    PEGAR("vinte", RaiseException(0xe0000003, 0, 20, v));
    PEGAR("sem lista", RaiseException(0xe0000003, 0, 3, 0));
    SetLastError(77);
    PEGAR("erro", lancar(0xe0000004, 0));
}

/* Ordem de filtros, finais e blocos. */
static int filtro(const char *nome, int resposta) { printf("  filtro %s\n", nome); return resposta; }
LONGE static void fundo(int modo) {
    __try {
        __try {
            if (modo) lancar(0xe0000010 + modo, 0);
            puts("  fim normal");
        } __finally { printf("  final 1, anormal %d\n", _abnormal_termination()); }
    } __except (filtro("de dentro", modo == 1)) { puts("  pegou dentro"); }
}
LONGE static void meio(int modo) {
    __try { fundo(modo); } __finally { printf("  final 2, anormal %d\n", _abnormal_termination()); }
    puts("  depois do meio");
}
static void ordem(void) {
    for (int modo = 0; modo < 3; modo++) {
        printf("ordem %d\n", modo);
        __try { meio(modo); }
        __except (filtro("de fora", 1)) { printf("  pegou fora %x\n", (u32)GetExceptionCode()); }
    }
}
LONGE static int sair_do_try(int n) {
    for (int i = 0; i < 5; i++) {
        __try { if (i == n) return i * 10; if (i == 3) break; }
        __finally { printf("  final volta %d anormal %d\n", i, _abnormal_termination()); }
    }
    return -1;
}

/* Exceção dentro de filtro e dentro de final. */
/* O Windows volta a chamar este filtro para a exceção nova, por isso o limite. */
LONGE static int filtro_ruim(int limite, struct _EXCEPTION_POINTERS *e, int resposta) {
    static int vezes;
    struct registro *r = ((struct ponteiros *)e)->r;
    if (!limite) { vezes = 0; return 0; }
    printf("  filtro %x opcoes %x\n", r->codigo, r->opcoes);
    if (vezes++ < limite) lancar(0xe0000020 + vezes, 0);
    return resposta;
}
LONGE static int filtro_protegido(void) {
    __try { lancar(0xe0000021, 0); } __except (1) { puts("  resolvido no filtro"); }
    return 1;
}
LONGE static void final_lanca(void) {
    __try { __try { lancar(0xe0000022, 0); } __finally { puts("  final vai lancar"); lancar(0xe0000023, 0); } }
    __finally { puts("  final de cima"); }
}
LONGE static void final_protegido(void) {
    __try { lancar(0xe0000024, 0); }
    __finally {
        __try { lancar(0xe0000025, 0); } __except (1) { puts("  resolvido no final"); }
    }
}
static void aninhadas(void) {
    puts("filtro que lanca");
    for (int i = 0; i < 2; i++) {
        filtro_ruim(0, 0, 0);
        __try { __try { lancar(0xe000001f, 0); } __except (filtro_ruim(2, GetExceptionInformation(), i)) { printf("  dentro %x\n", (u32)GetExceptionCode()); } }
        __except (guardar(GetExceptionInformation(), 1)) { mostrar("  fora"); }
    }
    puts("filtro com protecao");
    __try { lancar(0xe000001f, 0); } __except (filtro_protegido()) { printf("  codigo %x\n", (u32)GetExceptionCode()); }
    puts("final que lanca");
    __try { final_lanca(); } __except (guardar(GetExceptionInformation(), 1)) { mostrar("  fora"); }
    puts("final com protecao");
    __try { final_protegido(); } __except (guardar(GetExceptionInformation(), 1)) { mostrar("  fora"); }
    puts("dentro do bloco");
    __try { __try { lancar(0xe0000026, 0); } __except (1) { lancar(0xe0000027, 0); } }
    __except (guardar(GetExceptionInformation(), 1)) { mostrar("  fora"); }
}

/* Continuar depois da exceção. */
static int consertar(struct _EXCEPTION_POINTERS *e) {
    struct ponteiros *p = (struct ponteiros *)e;
    u32 antiga;
    printf("  conserta %x\n", p->r->codigo);
    if (p->r->codigo == 0xc0000005) VirtualProtect((void *)pagina, 4096, 4, &antiga);
    if (p->r->codigo == 0x80000003) { printf("  em int3 %d\n", *(u8 *)p->c->rip == 0xcc); p->c->rip++; }
    if (p->r->codigo == 0xc0000094) p->c->r[1] = 0;
    return -1;
}
LONGE static u64 dividir_por(u64 b) {
    u64 q;
    __asm__ volatile("movl $100, %%eax; xorl %%edx, %%edx; divl %k1" : "=&a"(q) : "r"(b) : "edx", "cc");
    return q;
}
static int trocar(struct _EXCEPTION_POINTERS *e) {
    struct ponteiros *p = (struct ponteiros *)e;
    for (int i = 0; i < 16; i++) if (i != 4 && p->c->r[i] == 0 && i != 2) p->c->r[i] = 5;
    return -1;
}
LONGE static double preservar(double a) {
    register double x __asm__("xmm9") = a;
    __asm__ volatile("int3" : "+x"(x));
    return x;
}
static void continuar(void) {
    u32 antiga;
    puts("continuar");
    VirtualProtect((void *)pagina, 4096, 2, &antiga);
    __try { gravar((int *)pagina, 1234); printf("  gravou %d\n", *(volatile int *)pagina); }
    __except (consertar(GetExceptionInformation())) { puts("  errado"); }
    __try { parada(); puts("  passou da parada"); } __except (consertar(GetExceptionInformation())) { puts("  errado"); }
    __try { printf("  xmm %g\n", preservar(2.5)); } __except (consertar(GetExceptionInformation())) { puts("  errado"); }
    __try { printf("  quociente %llu\n", dividir_por(0)); } __except (trocar(GetExceptionInformation())) { puts("  errado"); }
    __try { lancar(0xe0000030, 0); puts("  voltou do RaiseException"); } __except (-1) { puts("  errado"); }
    __try { __try { lancar(0xe0000031, 1); puts("  errado"); } __except (GetExceptionCode() == 0xe0000031 ? -1 : 0) { puts("  errado"); } }
    __except (guardar(GetExceptionInformation(), 1)) { mostrar("  nao continuavel"); }
}

/* Vetores. */
static long vetor_a(struct ponteiros *p) { printf("  vetor a %x\n", p->r->codigo); return 0; }
static long vetor_b(struct ponteiros *p) { printf("  vetor b %x\n", p->r->codigo); return p->r->codigo == 0xe0000041 ? -1 : 0; }
static long seguinte(struct ponteiros *p) { printf("  continuacao %x\n", p->r->codigo); return 0; }
static void vetores(void) {
    puts("vetores");
    void *a = AddVectoredExceptionHandler(0, vetor_a), *b = AddVectoredExceptionHandler(0, vetor_b), *c = AddVectoredContinueHandler(1, seguinte);
    __try { lancar(0xe0000040, 0); } __except (filtro("comum", 1)) { puts("  bloco"); }
    __try { lancar(0xe0000041, 0); puts("  seguiu"); } __except (filtro("comum", 1)) { puts("  errado"); }
    __try { lancar(0xe0000042, 0); puts("  seguiu"); } __except (filtro("comum", -1)) { puts("  errado"); }
    printf("  remover %u\n", RemoveVectoredExceptionHandler(a));
    a = AddVectoredExceptionHandler(1, vetor_a);
    __try { lancar(0xe0000043, 0); } __except (1) { puts("  bloco"); }
    printf("  remover %u %u %u\n", RemoveVectoredExceptionHandler(a), RemoveVectoredExceptionHandler(b), RemoveVectoredContinueHandler(c));
    SetLastError(0);
    printf("  de novo %u erro %u\n", RemoveVectoredExceptionHandler(a), GetLastError());
}

/* Saltos e sinais. */
static jmp_buf volta;
LONGE static void saltar(int n) {
    __try { if (n) saltar(n - 1); else longjmp(volta, 5); }
    __finally { printf("  final no salto %d anormal %d\n", n, _abnormal_termination()); }
}
static void sinal(int s) { printf("  sinal %d\n", s); longjmp(volta, 9); }
static void saltos(void) {
    puts("saltos");
    int r = setjmp(volta);
    if (!r) saltar(2); else printf("  voltou %d\n", r);
    signal(SIGFPE, SIG_DFL);
    r = setjmp(volta);
    if (!r) { signal(SIGABRT, sinal); raise(SIGABRT); } else printf("  voltou %d\n", r);
}

LONGE static int descer(int n) { volatile char b[3000]; b[0] = (char)n; return descer(n + 1) + b[0]; }
static void pilha(void) { __try { descer(0); } __except (guardar(GetExceptionInformation(), 1)) { puts("estourou"); } }

static void capturar(void) {
    struct contexto c;
    volatile int voltas = 0;
    memset(&c, 0xaa, sizeof c);
    RtlCaptureContext(&c);
    if (!voltas) {
        void *base;
        printf("capturar %x segmentos %d rsp %d rip %d\n", c.opcoes, c.segmentos[0] != 0xaaaa,
               c.r[4] - (u64)&c < 0x1000 || (u64)&c - c.r[4] < 0x1000, RtlPcToFileHeader((void *)c.rip, &base) == base && base);
        printf("de fora %d\n", RtlPcToFileHeader((void *)16, &base) == 0 && !base);
    }
    if (voltas++ < 3) RtlRestoreContext(&c, 0);
    printf("voltas %d\n", voltas);
}

int main(void) {
    setvbuf(stdout, 0, _IONBF, 0);
    faltas();
    parametros();
    ordem();
    for (int i = 0; i < 5; i += 2) printf("sair %d\n", sair_do_try(i));
    aninhadas();
    continuar();
    vetores();
    saltos();
    capturar();
    pilha();
    printf("pilha codigo %x parametros %u %llx\n", visto.codigo, visto.quantos, visto.info[0]);
    return 5;
}
