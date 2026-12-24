/* Funções do registro, declaradas a partir da documentação pública. */
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <wchar.h>
typedef unsigned char u8; typedef unsigned short u16; typedef unsigned u32; typedef unsigned long long u64; typedef long long i64;
typedef const wchar_t *WS; typedef const char *AS; typedef struct chave *HK;
typedef struct { wchar_t *nome; u32 tamanho; u64 onde; u32 tipo; } VW;
#define API __declspec(dllimport)
API u32 RegCloseKey(HK); API u32 RegConnectRegistryW(WS, HK, HK *); API u32 RegCopyTreeW(HK, WS, HK); API u32 RegFlushKey(HK); API u32 RegOverridePredefKey(HK, HK); API u32 RegDisablePredefinedCache(void);
API u32 RegCreateKeyA(HK, AS, HK *); API u32 RegCreateKeyW(HK, WS, HK *); API u32 RegOpenKeyA(HK, AS, HK *); API u32 RegOpenKeyW(HK, WS, HK *); API u32 RegOpenCurrentUser(u32, HK *);
API u32 RegCreateKeyExA(HK, AS, u32, AS, u32, u32, void *, HK *, u32 *); API u32 RegCreateKeyExW(HK, WS, u32, WS, u32, u32, void *, HK *, u32 *);
API u32 RegOpenKeyExA(HK, AS, u32, u32, HK *); API u32 RegOpenKeyExW(HK, WS, u32, u32, HK *); API u32 RegLoadAppKeyA(AS, HK *, u32, u32, u32); API u32 RegLoadAppKeyW(WS, HK *, u32, u32, u32);
API u32 RegDeleteKeyA(HK, AS); API u32 RegDeleteKeyW(HK, WS); API u32 RegDeleteKeyExA(HK, AS, u32, u32); API u32 RegDeleteKeyExW(HK, WS, u32, u32); API u32 RegDeleteTreeA(HK, AS); API u32 RegDeleteTreeW(HK, WS);
API u32 RegDeleteValueA(HK, AS); API u32 RegDeleteValueW(HK, WS); API u32 RegDeleteKeyValueA(HK, AS, AS); API u32 RegDeleteKeyValueW(HK, WS, WS); API u32 RegRenameKey(HK, WS, WS);
API u32 RegEnumKeyA(HK, u32, char *, u32); API u32 RegEnumKeyW(HK, u32, wchar_t *, u32); API u32 RegEnumKeyExA(HK, u32, char *, u32 *, u32 *, char *, u32 *, u64 *); API u32 RegEnumKeyExW(HK, u32, wchar_t *, u32 *, u32 *, wchar_t *, u32 *, u64 *);
API u32 RegEnumValueA(HK, u32, char *, u32 *, u32 *, u32 *, void *, u32 *); API u32 RegEnumValueW(HK, u32, wchar_t *, u32 *, u32 *, u32 *, void *, u32 *);
API u32 RegGetValueA(HK, AS, AS, u32, u32 *, void *, u32 *); API u32 RegGetValueW(HK, WS, WS, u32, u32 *, void *, u32 *); API u32 RegNotifyChangeKeyValue(HK, int, u32, void *, int);
API u32 RegQueryInfoKeyA(HK, char *, u32 *, u32 *, u32 *, u32 *, u32 *, u32 *, u32 *, u32 *, u32 *, u64 *); API u32 RegQueryInfoKeyW(HK, wchar_t *, u32 *, u32 *, u32 *, u32 *, u32 *, u32 *, u32 *, u32 *, u32 *, u64 *);
API u32 RegQueryMultipleValuesW(HK, VW *, u32, void *, u32 *); API u32 RegQueryValueA(HK, AS, char *, int *); API u32 RegQueryValueW(HK, WS, wchar_t *, int *);
API u32 RegQueryValueExA(HK, AS, u32 *, u32 *, void *, u32 *); API u32 RegQueryValueExW(HK, WS, u32 *, u32 *, void *, u32 *); API u32 RegSetValueA(HK, AS, u32, AS, u32); API u32 RegSetValueW(HK, WS, u32, WS, u32);
API u32 RegSetValueExA(HK, AS, u32, u32, const void *, u32); API u32 RegSetValueExW(HK, WS, u32, u32, const void *, u32); API u32 RegSetKeyValueA(HK, AS, AS, u32, const void *, u32); API u32 RegSetKeyValueW(HK, WS, WS, u32, const void *, u32);
API int CloseHandle(void *); API int ResetEvent(void *); API u32 GetLastError(void); API void SetLastError(u32); API void *CreateEventW(void *, int, int, WS); API u32 WaitForSingleObject(void *, u32); API int SetEnvironmentVariableA(AS, AS);
API int DuplicateHandle(void *, void *, void *, void *, u32, int, u32); API void *GetCurrentProcess(void); API void Sleep(u32); API int DeleteFileA(AS); API void GetSystemTimeAsFileTime(u64 *);
#define RAIZ(n) ((HK)(i64)(int)(0x80000000u + (n)))
#define CU RAIZ(1)
#define TUDO 0xf003f
#define LER 0x20019
#define TODOS(v) (int)(sizeof(v) / sizeof *(v))
/* chama, mostra o texto da chamada e o resultado, e acusa mudança no último erro */
#define V(x) do { SetLastError(0xabcd); u32 r_ = (x); u32 e_ = GetLastError(); printf("%s = %u", #x, r_); if (e_ != 0xabcd) printf(" e%u", e_); printf("\n"); } while (0)
static void bytes(const void *p, u32 n) { const u8 *b = p; for (u32 i = 0; i < n; i++) printf("%02x", b[i]); }
static void letras(const wchar_t *t, u32 n) { for (u32 i = 0; i < n; i++) if (t[i] > 32 && t[i] < 127) printf("%c", t[i]); else printf("{%x}", t[i]); }
static void lista(HK h, int nivel) { /* tudo o que há dentro de uma chave */
    for (u32 i = 0;; i++) { static wchar_t n[17000]; static u8 d[70000]; u32 t = 17000, tp = 0, td = sizeof d; memset(d, 0xcc, 64); u32 r = RegEnumValueW(h, i, n, &t, 0, &tp, d, &td); if (r) { if (r != 259) printf("%*svalor %u: erro %u\n", nivel, "", i, r); break; }
        printf("%*s= ", nivel, ""); letras(n, t); printf(" t%x %u ", tp, td); bytes(d, td < 40 ? td : 40); printf("\n"); }
    for (u32 i = 0;; i++) { wchar_t n[300], c[100]; u32 t = 300, tc = 100; u32 r = RegEnumKeyExW(h, i, n, &t, 0, c, &tc, 0); if (r) { if (r != 259) printf("%*schave %u: erro %u\n", nivel, "", i, r); break; }
        printf("%*s[", nivel, ""); letras(n, t); printf("] "); letras(c, tc); printf("\n"); HK f; n[t] = 0; if ((r = RegOpenKeyExW(h, n, 0, LER, &f))) printf("%*sabrir: %u\n", nivel, "", r); else { lista(f, nivel + 2); RegCloseKey(f); } }
}
