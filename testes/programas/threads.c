#include "threads.h"
#include <excpt.h>
#include <process.h>
#include <stdio.h>
#include <string.h>
#pragma comment(lib, "synchronization")
#define ERRO(x) do { SetLastError(0); u32 r_ = (u32)(u64)(x), e_ = GetLastError(); printf("  " #x " = %x erro %u\n", r_, e_); } while (0)
static volatile long avisos[4];
static char ordem[20]; static volatile int anotar;
static void __stdcall aviso(void *m, unsigned long motivo, void *r) { (void)m; (void)r; if (motivo == 3 && anotar) strcat(ordem, "T"); if (motivo < 4) _InterlockedIncrement(&avisos[motivo]); }
#pragma section(".CRT$XLC", long, read)
__declspec(allocate(".CRT$XLC")) void (__stdcall *const registro_do_aviso)(void *, unsigned long, void *) = aviso;
#pragma comment(linker, "/include:_tls_used")
#pragma comment(linker, "/include:registro_do_aviso")
static __declspec(thread) int propria = 5;
static __declspec(thread) _Alignas(64) char alinhada[100];

static u32 identificador;
static u32 basica(void *p) { identificador = GetCurrentThreadId(); propria += 3; return (u32)(u64)p + propria + ((u64)alinhada % 64 != 0) * 1000; }
static u32 dormir(void *p) { Sleep((u32)(u64)p); return 77; }
static void bem_fundo(int n) { if (n) bem_fundo(n - 1); else ExitThread(0x123); }
static u32 sai_no_fundo(void *p) { (void)p; bem_fundo(5); return 1; }
static u32 pilha_grande(void *p) { volatile char b[600000]; memset((char *)b, 1, sizeof b); return b[(u64)p] + 1; }
static u32 espera_evento(void *p) { return WaitForSingleObject((handle)p, 20000); }
static handle nova(u32 (*f)(void *), void *p) { return CreateThread(0, 0, f, p, 0, 0); }
static u32 terminar(handle h) { u32 c = 0; WaitForSingleObject(h, 20000); GetExitCodeThread(h, &c); CloseHandle(h); return c; }

static void basicas(void) {
    puts("basicas");
    u32 id = 0, c = 0;
    handle h = CreateThread(0, 0, basica, (void *)100, 0, &id);
    printf("  espera %x", WaitForSingleObject(h, INFINITO));
    printf(" codigo %d %u id %d %d minha %d\n", GetExitCodeThread(h, &c), c, id == identificador, GetThreadId(h) == id, propria);
    printf("  de novo %x fechar %d\n", WaitForSingleObject(h, 0), CloseHandle(h));
    ERRO(WaitForSingleObject(h, 0));
    ERRO(GetExitCodeThread(h, &c));
    ERRO(CloseHandle(h));
    h = nova(dormir, (void *)100);
    printf("  rodando %x", WaitForSingleObject(h, 0));
    GetExitCodeThread(h, &c);
    printf(" codigo %u depois %u\n", c, terminar(h));
    printf("  no fundo %x pilha %u\n", terminar(nova(sai_no_fundo, 0)), terminar(nova(pilha_grande, (void *)5)));
    h = CreateThread(0, 0, basica, 0, 4, &id);
    printf("  suspensa %x", WaitForSingleObject(h, 30));
    printf(" suspender %u", SuspendThread(h));
    printf(" retomar %u", ResumeThread(h));
    printf(" ainda %x", WaitForSingleObject(h, 30));
    printf(" retomar %u", ResumeThread(h));
    printf(" fim %x", WaitForSingleObject(h, 20000));
    SetLastError(0);
    printf(" retomar %x\n", ResumeThread(h));
    CloseHandle(h);
    printf("  prioridade %d", GetThreadPriority(GetCurrentThread()));
    printf(" %d %d", SetThreadPriority(GetCurrentThread(), 2), GetThreadPriority(GetCurrentThread()));
    SetThreadPriority(GetCurrentThread(), 0);
    ERRO(SetThreadPriority(GetCurrentThread(), 50));
    GetExitCodeThread(GetCurrentThread(), &c);
    printf("  eu %u %d %x\n", c, GetThreadId(GetCurrentThread()) == GetCurrentThreadId(), WaitForSingleObject(GetCurrentThread(), 10));
    handle outro = 0;
    printf("  duplicar %d", DuplicateHandle(GetCurrentProcess(), GetCurrentThread(), GetCurrentProcess(), &outro, 0, 0, 2));
    printf(" %d %d\n", outro != GetCurrentThread(), GetThreadId(outro) == GetCurrentThreadId());
    CloseHandle(outro);
    h = OpenThread(0x100000, 0, GetCurrentThreadId());
    printf("  abrir %d %x\n", h != 0, WaitForSingleObject(h, 0));
    CloseHandle(h);
    ERRO(OpenThread(0x100000, 0, 3));
    ERRO(CreateThread(0, 0, 0, 0, 4, 0) != 0);
    printf("  avisos %ld %ld %ld\n", avisos[1], (long)(avisos[2] > 3), avisos[2] - avisos[3]);
}

static void eventos(void) {
    puts("eventos");
    handle a = CreateEventW(0, 0, 0, 0), m = CreateEventW(0, 1, 1, 0);
    printf("  automatico %x %d %d %x %x\n", WaitForSingleObject(a, 0), SetEvent(a), SetEvent(a), WaitForSingleObject(a, 0), WaitForSingleObject(a, 0));
    printf("  manual %x %x %d %x\n", WaitForSingleObject(m, 0), WaitForSingleObject(m, 0), ResetEvent(m), WaitForSingleObject(m, 5));
    handle t[3];
    for (int i = 0; i < 3; i++) t[i] = nova(espera_evento, a);
    Sleep(50);
    SetEvent(a);
    Sleep(100);
    int prontas = 0;
    for (int i = 0; i < 3; i++) prontas += WaitForSingleObject(t[i], 0) == 0;
    printf("  acordou %d", prontas);
    SetEvent(a); Sleep(100); SetEvent(a);
    printf(" todas %x\n", WaitForMultipleObjects(3, t, 1, 20000));
    for (int i = 0; i < 3; i++) CloseHandle(t[i]);
    handle n = CreateEventW(0, 1, 0, u"evento-basculante");
    SetLastError(0);
    handle o = CreateEventW(0, 0, 1, u"evento-basculante");
    printf("  nome %d erro %u mesmo %d", o != 0, GetLastError(), o == n);
    SetEvent(o);
    printf(" visto %x %x\n", WaitForSingleObject(n, 0), WaitForSingleObject(n, 0));
    ERRO(OpenEventW(2, 0, u"evento-basculante") != 0);
    ERRO(OpenEventW(2, 0, u"Evento-Basculante") != 0);
    ERRO(OpenEventW(2, 0, u"nao existe"));
    ERRO(CreateMutexW(0, 0, u"evento-basculante"));
    ERRO(CreateEventW(0, 0, 0, u"a\\b"));
    ERRO(SetEvent(0));
    ERRO(SetEvent(GetCurrentThread()));
    ERRO(ReleaseMutex(a));
    CloseHandle(a); CloseHandle(m); CloseHandle(n); CloseHandle(o);
}

static u32 pega_e_larga(void *p) { return WaitForSingleObject(p, 20000); }
static u32 solta_alheio(void *p) { SetLastError(0); return ReleaseMutex(p) * 1000 + GetLastError(); }
static void mutexes(void) {
    puts("mutex");
    handle m = CreateMutexW(0, 1, 0);
    printf("  de novo %x solta %d", WaitForSingleObject(m, 0), ReleaseMutex(m));
    printf(" alheio %u", terminar(nova(solta_alheio, m)));
    printf(" solta %d", ReleaseMutex(m));
    ERRO(ReleaseMutex(m));
    printf("  pega %x", terminar(nova(pega_e_larga, m)));
    printf(" abandonado %x depois %x", WaitForSingleObject(m, 1000), WaitForSingleObject(m, 0));
    printf(" soltas %d %d\n", ReleaseMutex(m), ReleaseMutex(m));
    CloseHandle(m);
    handle s = CreateSemaphoreW(0, 1, 3, 0);
    long antes = -1;
    printf("semaforo\n  %x %x", WaitForSingleObject(s, 0), WaitForSingleObject(s, 0));
    printf(" libera %d", ReleaseSemaphore(s, 2, &antes)); printf(" antes %ld\n", antes);
    ERRO(ReleaseSemaphore(s, 2, &antes)); printf("  antes %ld\n", antes);
    ERRO(ReleaseSemaphore(s, 0, 0)); ERRO(ReleaseSemaphore(s, -1, 0)); ERRO(ReleaseSemaphore(s, 1, &antes)); printf("  antes %ld\n", antes);
    ERRO(CreateSemaphoreW(0, 4, 3, 0)); ERRO(CreateSemaphoreW(0, 0, 0, 0)); ERRO(CreateSemaphoreW(0, -1, 1, 0));
    CloseHandle(s);
}

static void varias(void) {
    puts("varias");
    handle h[70];
    for (int i = 0; i < 70; i++) h[i] = CreateEventW(0, 0, 0, 0);
    ERRO(WaitForMultipleObjects(0, h, 0, 0)); ERRO(WaitForMultipleObjects(65, h, 0, 0));
    ERRO(WaitForMultipleObjects(64, h, 0, 10));
    SetEvent(h[40]); SetEvent(h[7]);
    ERRO(WaitForMultipleObjects(64, h, 0, 0)); ERRO(WaitForMultipleObjects(64, h, 0, 0)); ERRO(WaitForMultipleObjects(64, h, 0, 0));
    SetEvent(h[0]); SetEvent(h[1]);
    ERRO(WaitForMultipleObjects(3, h, 1, 10));
    printf("  nao consumiu %x\n", WaitForSingleObject(h[0], 0));
    SetEvent(h[0]); SetEvent(h[2]);
    ERRO(WaitForMultipleObjects(3, h, 1, 10));
    printf("  consumiu %x\n", WaitForMultipleObjects(3, h, 0, 0));
    handle iguais[2] = {h[0], h[0]};
    ERRO(WaitForMultipleObjects(2, iguais, 1, 0)); ERRO(WaitForMultipleObjects(2, iguais, 0, 0));
    handle ruim[2] = {h[0], (handle)0x7ffffff0};
    ERRO(WaitForMultipleObjects(2, ruim, 0, 0)); ERRO(WaitForSingleObject(0, 0));
    handle m = CreateMutexW(0, 0, 0), dois[2] = {h[0], m};
    terminar(nova(pega_e_larga, m));
    ERRO(WaitForMultipleObjects(2, dois, 0, 0)); ReleaseMutex(m);
    terminar(nova(pega_e_larga, m)); SetEvent(h[0]);
    ERRO(WaitForMultipleObjects(2, dois, 1, 0)); ReleaseMutex(m);
    ERRO(SignalObjectAndWait(h[5], h[5], 0, 0)); ERRO(SignalObjectAndWait(h[5], h[6], 10, 0));
    for (int i = 0; i < 70; i++) CloseHandle(h[i]);
    CloseHandle(m);
}

/* Disputas: o total só dá certo se as travas funcionarem. */
static struct secao secao; static void *srw, *variavel; static long total; static handle largada;
static u32 disputa_secao(void *p) { WaitForSingleObject(largada, 20000); for (int i = 0; i < 20000; i++) { EnterCriticalSection(&secao); EnterCriticalSection(&secao); total += (long)(u64)p; LeaveCriticalSection(&secao); LeaveCriticalSection(&secao); } return 0; }
static u32 disputa_srw(void *p) {
    long soma = 0;
    WaitForSingleObject(largada, 20000);
    for (int i = 0; i < 20000; i++) if (i % 4) { AcquireSRWLockShared(&srw); soma += total & 1; ReleaseSRWLockShared(&srw); } else { AcquireSRWLockExclusive(&srw); total++; total += (long)(u64)p; ReleaseSRWLockExclusive(&srw); }
    return (u32)soma;
}
static long correr(u32 (*f)(void *), void *p) {
    handle t[4];
    total = 0; ResetEvent(largada);
    for (int i = 0; i < 4; i++) t[i] = nova(f, p);
    SetEvent(largada);
    for (int i = 0; i < 4; i++) terminar(t[i]);
    return total;
}
static u32 tentar_secao(void *p) { (void)p; int r = TryEnterCriticalSection(&secao); if (r) LeaveCriticalSection(&secao); return r; }
static u32 tentar_srw(void *p) { (void)p; u32 e = TryAcquireSRWLockExclusive(&srw), s; if (e) ReleaseSRWLockExclusive(&srw); s = TryAcquireSRWLockShared(&srw); if (s) ReleaseSRWLockShared(&srw); return e * 10 + s; }
static void travas(void) {
    puts("travas");
    largada = CreateEventW(0, 1, 0, 0);
    InitializeCriticalSection(&secao);
    printf("  nova %d %d %d\n", secao.trava, secao.recursao, secao.dono == 0);
    EnterCriticalSection(&secao); EnterCriticalSection(&secao);
    printf("  dentro %d %d outra %u\n", secao.recursao, (u32)(u64)secao.dono == GetCurrentThreadId(), terminar(nova(tentar_secao, 0)));
    LeaveCriticalSection(&secao); LeaveCriticalSection(&secao);
    printf("  livre %d %d outra %u\n", secao.trava, secao.recursao, terminar(nova(tentar_secao, 0)));
    printf("  disputa %ld\n", correr(disputa_secao, (void *)3));
    DeleteCriticalSection(&secao);
    InitializeSRWLock(&srw);
    printf("  srw livre %u", terminar(nova(tentar_srw, 0)));
    AcquireSRWLockShared(&srw); printf(" partilhada %u", terminar(nova(tentar_srw, 0))); ReleaseSRWLockShared(&srw);
    AcquireSRWLockExclusive(&srw); printf(" exclusiva %u", terminar(nova(tentar_srw, 0))); ReleaseSRWLockExclusive(&srw);
    printf(" zero %d disputa %ld\n", srw == 0, correr(disputa_srw, (void *)1));
}

static int fila, consumidos;
static u32 consumir(void *p) {
    int meus = 0;
    for (;;) {
        if (p) EnterCriticalSection(&secao); else AcquireSRWLockExclusive(&srw);
        while (!fila) if (p) SleepConditionVariableCS(&variavel, &secao, INFINITO); else SleepConditionVariableSRW(&variavel, &srw, INFINITO, 0);
        int fim = fila < 0;
        if (!fim) { fila--; consumidos++; meus++; }
        if (p) LeaveCriticalSection(&secao); else ReleaseSRWLockExclusive(&srw);
        if (fim) return (u32)meus;
    }
}
static volatile long palavra;
static u32 espera_palavra(void *p) { long zero = 0; (void)p; while (!palavra) WaitOnAddress(&palavra, &zero, 4, INFINITO); return (u32)palavra; }
static long vezes;
static int uma_vez(void **o, void *p, void **c) { (void)o; Sleep(20); vezes++; *c = p; return 1; }
static int falha(void **o, void *p, void **c) { (void)o; (void)p; (void)c; vezes++; return 0; }
static void *unica;
static u32 inicia(void *p) { void *c = 0; (void)p; return InitOnceExecuteOnce(&unica, uma_vez, (void *)0x40, &c) * 1000 + (u32)(u64)c; }
static void condicoes(void) {
    puts("condicoes");
    InitializeCriticalSection(&secao);
    for (int modo = 0; modo < 2; modo++) {
        handle t[3]; int soma = 0;
        fila = consumidos = 0;
        for (int i = 0; i < 3; i++) t[i] = nova(consumir, (void *)(u64)modo);
        for (int i = 0; i < 300; i++) {
            if (modo) EnterCriticalSection(&secao); else AcquireSRWLockExclusive(&srw);
            fila++;
            if (modo) LeaveCriticalSection(&secao); else ReleaseSRWLockExclusive(&srw);
            WakeConditionVariable(&variavel);
        }
        for (int pronto = 0; !pronto; Sleep(1)) {
            if (modo) EnterCriticalSection(&secao); else AcquireSRWLockExclusive(&srw);
            if (!fila) { fila = -1; pronto = 1; }
            if (modo) LeaveCriticalSection(&secao); else ReleaseSRWLockExclusive(&srw);
            WakeAllConditionVariable(&variavel);
        }
        for (int i = 0; i < 3; i++) soma += terminar(t[i]);
        printf("  modo %d consumidos %d %d\n", modo, consumidos, soma);
    }
    EnterCriticalSection(&secao);
    ERRO(SleepConditionVariableCS(&variavel, &secao, 10));
    printf("  ainda minha %d\n", secao.recursao);
    LeaveCriticalSection(&secao);
    AcquireSRWLockShared(&srw);
    ERRO(SleepConditionVariableSRW(&variavel, &srw, 10, 1));
    ReleaseSRWLockShared(&srw);
    long zero = 0; u8 um = 1;
    ERRO(WaitOnAddress(&palavra, &zero, 4, 10)); ERRO(WaitOnAddress(&palavra, &um, 1, 10)); ERRO(WaitOnAddress(&palavra, &zero, 3, 10));
    handle t[3];
    for (int i = 0; i < 3; i++) t[i] = nova(espera_palavra, 0);
    Sleep(30); palavra = 6; WakeByAddressAll((void *)&palavra);
    printf("  acordadas %u", terminar(t[0])); printf(" %u", terminar(t[1])); printf(" %u\n", terminar(t[2]));
    for (int i = 0; i < 3; i++) t[i] = nova(inicia, 0);
    printf("  uma vez %u", terminar(t[0])); printf(" %u", terminar(t[1])); printf(" %u vezes %ld\n", terminar(t[2]), vezes);
    void *o = 0, *c = 0; int pendente = 7;
    ERRO(InitOnceExecuteOnce(&o, falha, 0, 0)); ERRO(InitOnceBeginInitialize(&o, 1, &pendente, 0));
    printf("  pendente %d", pendente); printf(" %d", InitOnceBeginInitialize(&o, 0, &pendente, 0)); printf(" %d\n", pendente);
    ERRO(InitOnceComplete(&o, 0, (void *)3)); ERRO(InitOnceComplete(&o, 0, (void *)0x80));
    ERRO(InitOnceBeginInitialize(&o, 0, &pendente, &c)); printf("  pendente %d contexto %x\n", pendente, (u32)(u64)c);
    ERRO(InitOnceComplete(&o, 0, 0));
}

static u32 indice, fibra; static volatile long chamados;
static void ao_fim(void *v) { if (anotar) strcat(ordem, "F"); _InterlockedExchangeAdd(&chamados, (long)(u64)v); }
static u32 valores(void *p) {
    u32 antes = TlsGetValue(indice) == 0 && FlsGetValue(fibra) == 0;
    TlsSetValue(indice, p); FlsSetValue(fibra, p); Sleep(10);
    return antes * 100 + (TlsGetValue(indice) == p) * 10 + (FlsGetValue(fibra) == p);
}
LONGE static u32 ler(volatile u32 *p) { return *p; }
/* Valores de uma thread viva quando outra solta os índices. */
static u32 presa(void *p) { TlsSetValue(indice, (void *)5); FlsSetValue(fibra, (void *)20000); WaitForSingleObject(p, 20000); return (u32)(u64)TlsGetValue(indice) * 10 + (FlsGetValue(fibra) == 0); }
static u32 protegida(void *p) { __try { return ler(p); } __except (GetExceptionCode() == 0xc0000005) { return 55; } }
static u32 estoura(void *p) { volatile char b[4000]; b[0] = 1; return estoura(p) + b[0]; }
static u32 estouro(void *p) { __try { return estoura(p); } __except (GetExceptionCode() == 0xc00000fd) { return 66; } }
static unsigned __stdcall da_biblioteca(void *p) { char t[20]; strcpy(t, "a-b"); strtok(t, "-"); Sleep(5); _endthreadex((unsigned)(u64)p + (unsigned)strlen(strtok(0, "-"))); return 0; }
static void por_thread(void) {
    puts("por thread");
    indice = TlsAlloc(); fibra = FlsAlloc(ao_fim);
    TlsSetValue(indice, (void *)9); FlsSetValue(fibra, (void *)1000);
    handle t[3]; u32 r[3];
    for (int i = 0; i < 3; i++) t[i] = nova(valores, (void *)(u64)(i + 1));
    for (int i = 0; i < 3; i++) r[i] = terminar(t[i]);
    printf("  %u %u %u meu %d chamados %ld\n", r[0], r[1], r[2], (int)(u64)TlsGetValue(indice), chamados);
    anotar = 1; terminar(nova(valores, (void *)8)); anotar = 0;
    printf("  ordem no fim %s chamados %ld\n", ordem, chamados);
    handle parada = CreateEventW(0, 1, 0, 0); t[0] = nova(presa, parada); Sleep(50);
    FlsFree(fibra); printf("  depois de soltar %ld\n", chamados); TlsFree(indice);
    printf("  mesmo indice %d\n", TlsAlloc() == indice); SetEvent(parada); printf("  na outra %u\n", terminar(t[0]));
    CloseHandle(parada);
    for (int i = 0; i < 3; i++) t[i] = nova(i == 1 ? estouro : protegida, 0);
    printf("  excecoes %u", terminar(t[0])); printf(" %u", terminar(t[1])); printf(" %u\n", terminar(t[2]));
    printf("  biblioteca %u\n", terminar((handle)_beginthreadex(0, 0, da_biblioteca, (void *)41, 0, 0)));
}

static void relogio(void) {
    puts("relogio");
    u64 a = GetTickCount64(); Sleep(60); u64 b = GetTickCount64();
    printf("  passou %d %d ex %x %d\n", b - a >= 40, b - a < 5000, SleepEx(1, 0), GetTickCount() - (u32)b < 5000);
    handle e = CreateEventW(0, 0, 0, 0);
    a = GetTickCount64(); WaitForSingleObject(e, 60); b = GetTickCount64();
    printf("  prazo %d %d\n", b - a >= 40, b - a < 5000);
    long soma = 0;
    for (int i = 0; i < 300; i++) soma += terminar(nova(basica, 0));
    printf("  muitas %ld avisos %ld\n", soma, avisos[2] - avisos[3]);
}
int main(void) {
    setvbuf(stdout, 0, _IONBF, 0);
    basicas(); eventos(); mutexes(); varias(); travas(); condicoes(); por_thread(); relogio();
    return 6;
}
