# ensaia a1+a2+a3 numa cópia de src, sem tocar na árvore
import shutil,os,re,subprocess,sys
S="C:/Users/Kaiqu/Desktop/Claude/pessoal/superoffice/docs/power/_fonte/aplicativos/"; R="C:/Users/Kaiqu/Desktop/Claude/pessoal/superoffice/crates/power/"; D="C:/Users/Kaiqu/AppData/Local/Temp/claude/s/557789732813/scratchpad/ensaio2/"
os.makedirs(D+'src',exist_ok=True); shutil.copytree(R+'src',D+'src',dirs_exist_ok=True); shutil.copy(R+'Cargo.toml',D); shutil.copytree(R+'ui/apps',D+'ui/apps',dirs_exist_ok=True)
for a in ['a1','cat','a2','a3','a4']:
    t=open(S+a+'.py',encoding='utf8').read().replace(R,D).replace(R[:-1]+"'",D[:-1]+"'"); open(S+'_'+a+'.py','w',encoding='utf8').write(t)
    r=subprocess.run([sys.executable,'-X','utf8',S+'_'+a+'.py','--faz'],capture_output=True,text=True,encoding='utf8'); print(a,r.stdout[-200:],r.stderr[-500:])
    if r.returncode: break
