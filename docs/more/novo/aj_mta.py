p='crates/more/src/video_mais.rs'; t=open(p,encoding='utf8').read()
a="std::thread::spawn(move || { unsafe { let _ = CoInitializeEx(None, COINIT_MULTITHREADED); } f() })"; assert t.count(a)==1
t=t.replace(a,"static VIVO: std::sync::Once = std::sync::Once::new(); VIVO.call_once(|| unsafe { let _ = CoIncrementMTAUsage(); }); std::thread::spawn(move || { unsafe { let _ = CoInitializeEx(None, COINIT_MULTITHREADED); } f() })")
t=t.replace("Com::{CoInitializeEx, COINIT_MULTITHREADED}","Com::{CoIncrementMTAUsage, CoInitializeEx, COINIT_MULTITHREADED}").replace("/// WinRT numa linha própria,","/// Os componentes do Windows ficam vivos até o app fechar: se a última linha saísse, a conversão seguinte quebraria.\n/// WinRT numa linha própria,",1)
open(p,'w',encoding='utf8',newline='\n').write(t)
