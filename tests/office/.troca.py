"""troca.py arquivo  < blocos: <<<<\nvelho\n====\nnovo\n>>>>  (cada velho precisa existir uma vez só; prefixo *<<<< troca todos)"""
import sys,re
sys.stdout.reconfigure(encoding='utf8'); sys.stdin.reconfigure(encoding='utf8')
p=sys.argv[1]; s=open(p,encoding='utf8',newline='').read(); crlf='\r\n' in s; s=s.replace('\r\n','\n'); err=0
for m in re.finditer(r'^(\*?)<<<<\n(.*?)\n====\n(.*?)\n?>>>>$',sys.stdin.read().replace('\r\n','\n'),re.S|re.M):
    v,n=m[2],m[3]; c=s.count(v)
    if c==0 or (c>1 and not m[1]): print(f'{c}x: {v[:110]!r}'); err=1; continue
    s=s.replace(v,n)
if err: sys.exit('nada gravado')
open(p,'w',encoding='utf8',newline='').write(s.replace('\n','\r\n') if crlf else s); print('ok',p)
