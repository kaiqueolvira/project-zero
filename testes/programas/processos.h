/* Processos, pipes e ambiente. Declarações escritas a partir da documentação pública. */
#pragma once
#include "threads.h"
struct seguranca { u32 tamanho; void *descritor; int herda; };
struct inicio { u32 tamanho; u16 *r1, *mesa, *titulo; u32 x, y, larg, alt, colunas, linhas, cor, opcoes; u16 mostrar, n2; u8 *r2; handle entrada, saida, erro; };
struct inicio_ex { struct inicio i; void *lista; };
struct criado { handle processo, thread; u32 id, id_thread; };
API int CreateProcessW(const u16 *app, u16 *linha, void *sp, void *st, int herda, u32 opcoes, void *amb, const u16 *pasta, struct inicio *i, struct criado *c);
API int CreateProcessA(const char *app, char *linha, void *sp, void *st, int herda, u32 opcoes, void *amb, const char *pasta, void *i, struct criado *c);
API void GetStartupInfoW(struct inicio *i);
API int GetExitCodeProcess(handle h, u32 *codigo);
API int TerminateProcess(handle h, u32 codigo);
API handle OpenProcess(u32 acesso, int herda, u32 id);
API u32 GetProcessId(handle h);
API u32 GetCurrentProcessId(void);
API int CreatePipe(handle *ler, handle *gravar, struct seguranca *s, u32 n);
API int PeekNamedPipe(handle h, void *p, u32 n, u32 *lidos, u32 *ha, u32 *resto);
API int ReadFile(handle h, void *p, u32 n, u32 *feito, void *o);
API int WriteFile(handle h, const void *p, u32 n, u32 *feito, void *o);
API handle CreateFileW(const u16 *nome, u32 acesso, u32 partilha, void *s, u32 modo, u32 opcoes, handle m);
API u32 GetFileType(handle h);
API handle GetStdHandle(u32 qual);
API int SetStdHandle(u32 qual, handle h);
API int SetHandleInformation(handle h, u32 mascara, u32 opcoes);
API int GetHandleInformation(handle h, u32 *opcoes);
API u32 GetEnvironmentVariableW(const u16 *nome, u16 *p, u32 n);
API u32 GetEnvironmentVariableA(const char *nome, char *p, u32 n);
API int SetEnvironmentVariableW(const u16 *nome, const u16 *valor);
API int SetEnvironmentVariableA(const char *nome, const char *valor);
API u32 ExpandEnvironmentStringsW(const u16 *de, u16 *para, u32 n);
API u16 *GetEnvironmentStringsW(void);
API int FreeEnvironmentStringsW(u16 *b);
API u16 *GetCommandLineW(void);
API u32 GetModuleFileNameW(handle m, u16 *p, u32 n);
API u32 GetCurrentDirectoryW(u32 n, u16 *p);
API int CreateDirectoryW(const u16 *nome, void *s);
API int InitializeProcThreadAttributeList(void *lista, u32 n, u32 opcoes, u64 *tamanho);
API int UpdateProcThreadAttribute(void *lista, u32 opcoes, u64 qual, void *valor, u64 tamanho, void *antigo, u64 *volta);
API void DeleteProcThreadAttributeList(void *lista);
