/* Como um programa em C termina: ordem do que roda no fim, códigos, sinais e threads. */
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <signal.h>
#include <process.h>
#include <io.h>
typedef unsigned long DWORD; typedef void *HANDLE;
#define API(r) __declspec(dllimport) r __stdcall
API(void) ExitProcess(unsigned); API(DWORD) WaitForSingleObject(HANDLE, DWORD); API(int) GetExitCodeThread(HANDLE, DWORD *);
static void a1(void){printf("a1\n");} static void a2(void){printf("a2\n");} static void q1(void){puts("q1");fflush(stdout);}
static int __cdecl o1(void){puts("o1");return 0;}
static void sig(int s){printf("sinal %d\n",s);fflush(stdout);}
static void sair(int s){printf("sair no sinal %d\n",s);fflush(stdout);_exit(9);}
static unsigned __stdcall th(void*p){printf("t %d\n",*(int*)p);_endthreadex(5);return 1;}
static void __cdecl th2(void*p){printf("t2 %s\n",(char*)p);}
int main(int c,char**v){
  setvbuf(stdout,0,_IOFBF,4096);
  const char*m=c>1?v[1]:"";
  atexit(a1);atexit(a2);_onexit(o1);at_quick_exit(q1);
  printf("inicio %s\n",m);
  if(!strcmp(m,"exit"))exit(300); if(!strcmp(m,"_exit"))_exit(4); if(!strcmp(m,"quick"))quick_exit(5); if(!strcmp(m,"processo"))ExitProcess(6);
  if(!strcmp(m,"abort")){fflush(stdout);abort();} if(!strcmp(m,"abort3")){_set_abort_behavior(0,3);abort();} if(!strcmp(m,"abortsig")){signal(SIGABRT,sig);abort();}
  if(!strcmp(m,"raise"))raise(SIGTERM); if(!strcmp(m,"raise2")){signal(SIGTERM,sig);raise(SIGTERM);printf("%d\n",signal(SIGTERM,SIG_DFL)==SIG_DFL);raise(SIGFPE);}
  if(!strcmp(m,"segv")){signal(SIGSEGV,sair);*(volatile int*)8=1;} if(!strcmp(m,"segvdfl")){fflush(stdout);*(volatile int*)8=1;} if(!strcmp(m,"ign")){signal(SIGTERM,SIG_IGN);raise(SIGTERM);puts("ok");}
  if(!strcmp(m,"fpe")){signal(SIGFPE,sair);volatile int z=0;printf("%d\n",1/z);}
  if(!strcmp(m,"thread")){int x=7;HANDLE h=(HANDLE)_beginthreadex(0,0,th,&x,0,0);WaitForSingleObject(h,-1);DWORD k;GetExitCodeThread(h,&k);printf("%lu\n",k);HANDLE g=(HANDLE)_beginthreadex(0,0,(unsigned(__stdcall*)(void*))th2,"oi",0,0);WaitForSingleObject(g,-1);}
  if(!strcmp(m,"cexit")){_cexit();puts("depois");}
  if(!strcmp(m,"inval")){fflush(stdout);printf("%d\n",_close(77));}
  if(!strcmp(m,"args"))for(int i=1;i<c;i++)printf("[%s]\n",v[i]);
  printf("fim\n");return 7;}
