/* Tabela de como fica a proteção de uma página conforme a da reserva, a que ela tinha e a pedida, e do que acontece ao
   gravar em página de guarda. */
#include "memoria.h"
#include <excpt.h>
#include <stdio.h>
#define P protecao_de
static __declspec(noinline) void GR(volatile u8 *x) { *x = 0xc3; }
static u32 protecao_de(u8 *p) { struct regiao r; VirtualQuery(p, &r, 48); return r.protecao; }
static void tabela(void) { static u32 O[]={1,2,4,0x10,0x20,0x40,0x102,0x104,0x110,0x120,0x140,0x202,0x204,0x210,0x220,0x240,0x302,0x320,0x402,0x404,0x40000040}; static u32 N[]={1,2,4,0x10,0x20,0x40,0x102,0x104,0x110,0x120,0x140,0x202,0x204,0x240,0x402,0x404}; u32 v;
 #define NO 21
 for(int o=0;o<NO;o++){ printf("reserva %x\n da:",O[o]); u8*x; for(int n=0;n<16;n++){ x=VirtualAlloc(0,0x3000,0x2000,O[o]); if(!x){printf(" x%u",GetLastError());continue;} SetLastError(0); int k=VirtualAlloc(x,0x1000,0x1000,N[n])!=0; printf(" %x>%x",N[n],k?P(x):GetLastError()); VirtualFree(x,0,0x8000);}
  for(int d=0;d<3;d++){ static u32 D[]={4,0x104,0x120}; printf("\n troca de %x:",D[d]); for(int n=0;n<16;n++){ x=VirtualAlloc(0,0x3000,0x2000,O[o]); if(!x)continue; if(!VirtualAlloc(x,0x1000,0x1000,D[d])) {printf(" -"); VirtualFree(x,0,0x8000); continue;} v=0x77; SetLastError(0); int k=VirtualProtect(x,0x1000,N[n],&v); printf(" %x>%x",N[n],k?P(x):GetLastError()); if(!k)printf("(%x)",v); VirtualFree(x,0,0x8000);} }
  printf("\n vazia:"); x=VirtualAlloc(0,0x3000,0x2000,O[o]); if(x)for(int n=0;n<16;n++){ v=0x77; SetLastError(0); VirtualProtect(x,0x1000,N[n],&v); printf(" %x>%x(%x)",N[n],GetLastError(),v);} if(x)VirtualFree(x,0,0x8000);
  printf("\n grava em guarda:"); for(int m=0;m<4;m++){ static u32 M[]={0x102,0x110,0x120,0x104}; for(int j=0;j<3;j++){ x=VirtualAlloc(0,0x3000,0x2000,O[o]); if(!x)continue; if(j==0)VirtualAlloc(x,0x3000,0x1000,M[m]); else {VirtualAlloc(x,0x3000,0x1000,4); if(j==2)GR(x); VirtualProtect(x,0x3000,M[m],&v);} u32 c=0; __try{GR(x);}__except(c=GetExceptionCode(),1){} printf(" %x/%d>%x(%x)",M[m],j,c&0xf0000000,P(x)); VirtualFree(x,0,0x8000);} } puts("");}
 puts("junto"); for(int o=0;o<NO;o++){ u8*x=VirtualAlloc(0,0x3000,0x3000,O[o]); if(!x)continue; printf(" %x>%x",O[o],P(x)); u32 c=0; __try{GR(x);}__except(c=GetExceptionCode(),1){} printf(" %x(%x)\n",c,P(x)); }
}
static void sem_acesso(void) { static u32 O[]={1,4,0x104,0x110},D[]={1,2,4,0x104,0x120,0x40}; u32 v;
 for(int o=0;o<4;o++)for(int d=0;d<6;d++)for(int j=0;j<2;j++)for(int h=0;h<4;h++)for(int u=0;u<2;u++){ u8*x=VirtualAlloc(0,0x3000,j?0x3000:0x2000,O[o]); if(!j)VirtualAlloc(x,0x3000,0x1000,D[d]);
  if(h&1)VirtualProtect(x,0x3000,1,&v); if(h&2){VirtualProtect(x,0x3000,4,&v);*x=1;VirtualProtect(x,0x3000,h&1?1:D[d],&v);} u32 a=P(x); if(u)VirtualAlloc(x,0x1000,0x1000,0x402); else VirtualProtect(x,0x1000,0x402,&v); printf("%x %x %d%d%d: %x>%x\n",O[o],D[d],j,h,u,a,P(x)); VirtualFree(x,0,0x8000);}}
int main(void) { static char fora[1 << 16]; setvbuf(stdout, fora, _IOFBF, sizeof fora); tabela(); sem_acesso(); return 0; }
