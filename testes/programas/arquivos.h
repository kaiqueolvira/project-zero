/* Funções de arquivo. Declarações escritas a partir da documentação pública. */
#include "sistema.h"
struct achado { u32 atributos; u32 tempos[6]; u32 tamanho_alto, tamanho_baixo, reservado[2]; u16 nome[260]; u16 curto[14]; u32 folga[2]; };
API handle CreateFileW(const u16 *nome, u32 acesso, u32 partilha, void *nada, u32 modo, u32 opcoes, handle modelo);
API int ReadFile(handle h, void *dados, u32 n, u32 *lidos, void *sobreposto);
API int SetFilePointerEx(handle h, long long distancia, long long *nova, u32 origem);
API int GetFileSizeEx(handle h, long long *tamanho);
API int SetEndOfFile(handle h);
API int FlushFileBuffers(handle h);
API int DeleteFileW(const u16 *nome);
API int CreateDirectoryW(const u16 *nome, void *nada);
API int RemoveDirectoryW(const u16 *nome);
API int MoveFileExW(const u16 *de, const u16 *para, u32 opcoes);
API u32 GetFileAttributesW(const u16 *nome);
API int SetFileAttributesW(const u16 *nome, u32 atributos);
API u32 GetFullPathNameW(const u16 *nome, u32 cabe, u16 *para, u16 **final);
API u32 GetCurrentDirectoryW(u32 cabe, u16 *para);
API int SetCurrentDirectoryW(const u16 *nome);
API handle FindFirstFileExW(const u16 *padrao, u32 nivel, struct achado *a, u32 modo, void *nada, u32 opcoes);
API int FindNextFileW(handle h, struct achado *a);
API int FindClose(handle h);
API int SetStdHandle(u32 qual, handle h);
