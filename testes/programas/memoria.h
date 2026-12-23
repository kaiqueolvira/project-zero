/* Memória virtual, arquivos mapeados e leitura entre processos. Declarações escritas a partir da documentação pública. */
#pragma once
#include "threads.h"
API void *VirtualAlloc(void *onde, u64 n, u32 tipo, u32 protecao);
API void *VirtualAllocEx(handle p, void *onde, u64 n, u32 tipo, u32 protecao);
API int VirtualFree(void *onde, u64 n, u32 tipo);
API int VirtualFreeEx(handle p, void *onde, u64 n, u32 tipo);
API int VirtualProtectEx(handle p, void *onde, u64 n, u32 nova, u32 *antiga);
struct regiao { u8 *inicio, *dono; u32 original; u16 parte; u64 n; u32 estado, protecao, tipo; };
API u64 VirtualQuery(const void *onde, struct regiao *r, u64 n);
API u64 VirtualQueryEx(handle p, const void *onde, struct regiao *r, u64 n);
API int VirtualLock(void *onde, u64 n);
API int VirtualUnlock(void *onde, u64 n);
API int FlushInstructionCache(handle p, const void *onde, u64 n);
API int ReadProcessMemory(handle p, const void *de, void *para, u64 n, u64 *lidos);
API int WriteProcessMemory(handle p, void *para, const void *de, u64 n, u64 *gravados);
API int IsBadReadPtr(const void *p, u64 n);
API int IsBadWritePtr(void *p, u64 n);
API int IsBadCodePtr(const void *p);
API int IsBadStringPtrA(const char *p, u64 n);
API int IsBadStringPtrW(const u16 *p, u64 n);
struct memoria { u32 n, uso; u64 total, livre, total_pagina, livre_pagina, total_virtual, livre_virtual, estendido; };
API int GlobalMemoryStatusEx(struct memoria *m);
API u64 GetLargePageMinimum(void);
API void GetSystemInfo(void *s);
API void GetNativeSystemInfo(void *s);
API int GetPhysicallyInstalledSystemMemory(u64 *kb);
