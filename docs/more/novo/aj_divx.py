p='crates/more/src/video_mais.rs'; t=open(p,encoding='utf8').read()
i=t.index("#[test] fn converte_vob()")
t=t[:i]+'#[test] fn converte_divx() { let t = std::time::Instant::now(); let r = passar(include_bytes!("../../../tests/more/video/amostra.divx"), "divx", false); eprintln!("divx {:?} {:?}", t.elapsed(), r.as_ref().map(|v| v.len())); assert_eq!(&r.unwrap()[4..8], b"ftyp") }\n    '+t[i:]
open(p,'w',encoding='utf8',newline='\n').write(t)
