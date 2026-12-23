/* Programa que não deve chegar a executar: depende de DLL ausente, sem a função ou que recusa. */
#include "apis.h"
__declspec(dllimport) int ninguem(void);
void inicio(void) { escrever("nao deveria aparecer\n"); ExitProcess(ninguem()); }
