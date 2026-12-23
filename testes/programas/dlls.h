/* Módulos. Declarações escritas a partir da documentação pública. */
#pragma once
#include "processos.h"
API handle LoadLibraryW(const u16 *nome);
API handle LoadLibraryA(const char *nome);
API handle LoadLibraryExW(const u16 *nome, handle h, u32 opcoes);
API handle LoadLibraryExA(const char *nome, handle h, u32 opcoes);
API int FreeLibrary(handle m);
API __declspec(noreturn) void FreeLibraryAndExitThread(handle m, u32 codigo);
API void *GetProcAddress(handle m, const char *nome);
API handle GetModuleHandleW(const u16 *nome);
API handle GetModuleHandleA(const char *nome);
API int GetModuleHandleExW(u32 opcoes, const u16 *nome, handle *m);
API int GetModuleHandleExA(u32 opcoes, const char *nome, handle *m);
API u32 GetModuleFileNameA(handle m, char *p, u32 n);
API int SetDllDirectoryW(const u16 *pasta);
API u32 GetDllDirectoryW(u32 n, u16 *p);
API void *AddDllDirectory(const u16 *pasta);
API int RemoveDllDirectory(void *id);
API int SetDefaultDllDirectories(u32 opcoes);
API int DisableThreadLibraryCalls(handle m);
API int SetCurrentDirectoryW(const u16 *pasta);
API u32 FlsAlloc(void (*f)(void *));
API int FlsSetValue(u32 i, void *p);
