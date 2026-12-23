/* Exceções estruturadas. Declarações escritas a partir da documentação pública. */
#pragma once
#include <stddef.h>
#include <stdint.h>
#ifdef __cplusplus
extern "C" {
#endif
typedef uint32_t u32; typedef uint64_t u64; typedef uint8_t u8; typedef uint16_t u16;
#define API __declspec(dllimport)
#define LONGE __declspec(noinline)
struct registro { u32 codigo, opcoes; struct registro *anterior; void *endereco; u32 quantos; u32 folga; u64 info[15]; };
/* Registradores x64: rax rcx rdx rbx rsp rbp rsi rdi r8..r15, nesta ordem. */
struct contexto {
    u64 casa[6]; u32 opcoes, mxcsr; u16 segmentos[6]; u32 bandeiras; u64 depuracao[6];
    u64 r[16]; u64 rip; _Alignas(16) u8 flutuante[160]; u64 xmm[16][2]; u8 resto[96]; u64 vetor[26][2]; u64 controle[6];
};
struct _EXCEPTION_POINTERS;
struct ponteiros { struct registro *r; struct contexto *c; };
struct funcao { u32 inicio, fim, dados; };
API void RaiseException(u32 codigo, u32 opcoes, u32 quantos, const u64 *info);
API void *AddVectoredExceptionHandler(u32 primeiro, long (*f)(struct ponteiros *));
API u32 RemoveVectoredExceptionHandler(void *h);
API void *AddVectoredContinueHandler(u32 primeiro, long (*f)(struct ponteiros *));
API u32 RemoveVectoredContinueHandler(void *h);
API void *SetUnhandledExceptionFilter(long (*f)(struct ponteiros *));
API long UnhandledExceptionFilter(struct ponteiros *p);
API void RtlCaptureContext(struct contexto *c);
API void RtlRestoreContext(struct contexto *c, struct registro *r);
API struct funcao *RtlLookupFunctionEntry(u64 rip, u64 *base, void *historico);
API void *RtlVirtualUnwind(u32 tipo, u64 base, u64 rip, struct funcao *f, struct contexto *c, void **dados, u64 *quadro, void *ponteiros);
#ifdef NOSSO  /* para testar a nossa versão no próprio Windows */
void *nosso_sair(u32 tipo, u64 base, u64 rip, struct funcao *f, struct contexto *c, void **dados, u64 *quadro, void *ponteiros);
#define RtlVirtualUnwind nosso_sair
#endif
API void *RtlPcToFileHeader(void *rip, void **base);
API int VirtualProtect(void *onde, u64 n, u32 nova, u32 *antiga);
API u32 GetLastError(void);
API void SetLastError(u32 e);
#ifdef __cplusplus
}
#endif
