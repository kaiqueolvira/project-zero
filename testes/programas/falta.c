#include "apis.h"
API int FuncaoQueNaoExiste(void);
API int OutraQueNaoExiste(void);
void inicio(void) {
    escrever("nao deveria aparecer\n");
    ExitProcess(FuncaoQueNaoExiste() + OutraQueNaoExiste());
}
