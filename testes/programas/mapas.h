/* Arquivos mapeados. Declarações escritas a partir da documentação pública. */
#pragma once
#include "memoria.h"
API u32 GetFileType(handle h);
API handle CreateFileMappingW(handle arquivo, void *s, u32 protecao, u32 alto, u32 baixo, const u16 *nome);
API handle CreateFileMappingA(handle arquivo, void *s, u32 protecao, u32 alto, u32 baixo, const char *nome);
API handle OpenFileMappingW(u32 acesso, int herda, const u16 *nome);
API handle OpenFileMappingA(u32 acesso, int herda, const char *nome);
API void *MapViewOfFile(handle m, u32 acesso, u32 alto, u32 baixo, u64 n);
API void *MapViewOfFileEx(handle m, u32 acesso, u32 alto, u32 baixo, u64 n, void *onde);
API int UnmapViewOfFile(const void *p);
API int FlushViewOfFile(const void *p, u64 n);
API handle CreateFileW(const u16 *nome, u32 acesso, u32 partilha, void *nada, u32 modo, u32 opcoes, handle modelo);
API int ReadFile(handle h, void *b, u32 n, u32 *lidos, void *s);
API int WriteFile(handle h, const void *b, u32 n, u32 *gravados, void *s);
API u32 SetFilePointer(handle h, long n, long *alto, u32 modo);
API int SetEndOfFile(handle h);
API int GetFileSizeEx(handle h, u64 *n);
API int DeleteFileW(const u16 *nome);
