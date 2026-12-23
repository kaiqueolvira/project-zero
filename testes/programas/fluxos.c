/* Sorteia leituras, gravações e devoluções no mesmo fluxo, inclusive em ordem que a norma não define. */
#include <stdio.h>
#include <io.h>
#include <string.h>
int main(){ static const char*m[]={"r+b","a+b","w+","r+","a+","w+b","r","rb"}; static const int bs[]={0,2,4,-1,16}; static char g[60];
 const char*op="cCgGrRtfwuUsS5"; int tam=(int)strlen(op);
 FILE*f=0; f=fopen("sorteio.txt","wb"); fwrite("ab\ncdefghijk\nlmnopqrstuvwxyz",1,29,f); fclose(f);
 for(int i=0;i<8;i++)for(int b=0;b<5;b++){ f=fopen("sorteio.txt",m[i]); if(bs[b]>0)setvbuf(f,0,_IOFBF,bs[b]); if(bs[b]==-1)setvbuf(f,0,_IONBF,0);
  unsigned s=i*7+b+5551; for(int t=0;t<300;t++){ rewind(f); if(bs[b]!=0||1)fseek(f,0,2); fseek(f,(t%5)*7,0); printf("%s b%d:%ld",m[i],bs[b],_filelength(_fileno(f)));
   for(int k=0;k<6;k++){ s=s*1103515245u+12345; char c=op[(s>>16)%tam]; int r=0; 
    switch(c){case'c':r=fgetc(f);break;case'C':fgetc(f);r=fgetc(f);break;case'g':r=fgets(g,30,f)!=0;break;case'G':r=fgets(g,3,f)!=0;break;case'r':r=fread(g,1,7,f);break;case'R':r=fread(g,1,50,f);break;case't':r=ftell(f);break;case'f':r=fflush(f);break;
     case'w':if(i>5){r=-7;break;}r=fputc('w',f);break;case'u':r=ungetc('u',f);break;case'U':ungetc('v',f);r=ungetc('V',f);break;case's':r=fseek(f,0,1);break;case'S':r=fseek(f,1,1);break;case'5':clearerr(f);break;}
    printf(" %c%d%s",c,r,ferror(f)?"!":feof(f)?".":""); }
   puts(""); if((i<6)){ clearerr(f); rewind(f); fflush(f); _chsize(_fileno(f),29); fseek(f,0,0); }
  } fclose(f);} return 0;}
