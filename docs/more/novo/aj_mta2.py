import re
B='crates/more/src/'
def le(p): return open(B+p,encoding='utf8').read()
def gr(p,t): open(B+p,'w',encoding='utf8',newline='\n').write(t)
t=le('base.rs')
if 'fn com_vivo' not in t: t=t.rstrip('\n')+"\n/// Mantém os componentes do Windows vivos até o app fechar. Sem isto eles são desmontados quando a última linha que os usa termina, e o uso seguinte quebra.\npub fn com_vivo() { static V: std::sync::Once = std::sync::Once::new(); V.call_once(|| unsafe { let _ = windows::Win32::System::Com::CoIncrementMTAUsage(); }) }\n"; gr('base.rs',t)
t=le('video_mais.rs'); t=t.replace("static VIVO: std::sync::Once = std::sync::Once::new(); VIVO.call_once(|| unsafe { let _ = CoIncrementMTAUsage(); }); ","com_vivo(); ").replace("CoIncrementMTAUsage, ",""); t=t.replace("/// Os componentes do Windows ficam vivos até o app fechar: se a última linha saísse, a conversão seguinte quebraria.\n",""); gr('video_mais.rs',t)
for p in ('arquivos_pdf.rs','leitor.rs','ortografia.rs','tarefas_mais.rs'):
    t=le(p); t,n=re.subn(r"let _ = CoInitializeEx\(None, COINIT_MULTITHREADED\);","crate::base::com_vivo(); let _ = CoInitializeEx(None, COINIT_MULTITHREADED);",t); print(p,n); gr(p,t)
