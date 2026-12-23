/* Heap, Global e Local. Declarações escritas a partir da documentação pública. */
#pragma once
#include "threads.h"
API handle HeapCreate(u32 opcoes, u64 inicial, u64 maximo);
API int HeapDestroy(handle h);
API void *HeapAlloc(handle h, u32 opcoes, u64 n);
API void *HeapReAlloc(handle h, u32 opcoes, void *p, u64 n);
API int HeapFree(handle h, u32 opcoes, void *p);
API u64 HeapSize(handle h, u32 opcoes, const void *p);
API int HeapValidate(handle h, u32 opcoes, const void *p);
API u64 HeapCompact(handle h, u32 opcoes);
API int HeapLock(handle h);
API int HeapUnlock(handle h);
struct item { u8 *dado; u32 tamanho; u8 custo, regiao; uint16_t marcas; union { struct { handle h; u32 r[3]; } bloco; struct { u32 usado, livre; void *primeiro, *ultimo; } trecho; }; };
API int HeapWalk(handle h, struct item *i);
API int HeapSetInformation(handle h, int classe, void *dado, u64 n);
API int HeapQueryInformation(handle h, int classe, void *dado, u64 n, u64 *usado);
API handle GetProcessHeap(void);
API u32 GetProcessHeaps(u32 n, handle *h);
API void *GlobalAlloc(u32 opcoes, u64 n);
API void *GlobalReAlloc(void *h, u64 n, u32 opcoes);
API void *GlobalFree(void *h);
API void *GlobalLock(void *h);
API int GlobalUnlock(void *h);
API u64 GlobalSize(void *h);
API u32 GlobalFlags(void *h);
API void *GlobalHandle(const void *p);
API void *LocalAlloc(u32 opcoes, u64 n);
API void *LocalReAlloc(void *h, u64 n, u32 opcoes);
API void *LocalFree(void *h);
API void *LocalLock(void *h);
API int LocalUnlock(void *h);
API u64 LocalSize(void *h);
API u32 LocalFlags(void *h);
API void *LocalHandle(const void *p);
