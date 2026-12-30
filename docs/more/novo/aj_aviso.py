p='crates/more/src/video_mais.rs'; t=open(p,encoding='utf8').read()
a='"tipo":if som { "audio" } else { "video" }})) }),'; assert t.count(a)==1
t=t.replace(a,'"tipo":if som { "audio" } else { "video" },"aviso":if crate::video_ps::eh_ps(&b) && crate::video_ps::em_ts(&b)?.1 { "O som deste DVD é PCM e não veio junto; importe o som em separado." } else { "" }})) }),'); open(p,'w',encoding='utf8',newline='\n').write(t)
