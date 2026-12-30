p='crates/more/src/video_mais.rs'; t=open(p,encoding='utf8').read()
def r(a,b):
    global t
    assert t.count(a)==1,(t.count(a),a); t=t.replace(a,b)
r('"ritmo":{"type":"number","description":"50 a 200, 100 é o normal"},','"ritmo":{"type":"number","description":"50 a 200, 100 é o normal"},"emocao":{"type":"string","description":"neutra, alegre, animada, calma, triste, seria ou sussurro"},')
r('num(a, "ritmo", 100.).clamp(50., 200.))?;','num(a, "ritmo", 100.).clamp(50., 200.), txt(a, "emocao"))?;')
r('fn falar(x: &str, voz: &str, tom: f64, ritmo: f64) -> Result<Vec<u8>> { ','''/// O jeito de falar: (tom somado, vezes no ritmo, volume, variação do tom, pausa entre frases em ms).
fn emocao(n: &str) -> Result<(f64, f64, &'static str, &'static str, u32)> { Ok(match n { "" | "neutra" => (0., 1., "medium", "medium", 0), "alegre" => (12., 1.08, "loud", "high", 0), "animada" => (20., 1.22, "x-loud", "x-high", 0), "calma" => (-5., 0.86, "medium", "low", 250), "triste" => (-16., 0.76, "soft", "x-low", 400), "seria" => (-12., 0.94, "loud", "low", 120), "sussurro" => (-8., 0.9, "x-soft", "x-low", 150), _ => bail!("jeitos de falar: neutra, alegre, animada, calma, triste, seria ou sussurro") }) }
fn falar(x: &str, voz: &str, tom: f64, ritmo: f64, jeito: &str) -> Result<Vec<u8>> { let (mt, mr, vol, var, pausa) = emocao(jeito)?; let (tom, ritmo) = ((tom + mt).clamp(-60., 60.), (ritmo * mr).clamp(40., 240.)); let mut corpo = esc(x); if pausa > 0 { for f in [". ", "! ", "? "] { corpo = corpo.replace(f, &format!("{}<break time=\\"{pausa}ms\\"/> ", f.trim())) } } ''')
r('<prosody pitch=\\"{}{}%\\" rate=\\"{}%\\">{}</prosody>','<prosody pitch=\\"{}{}%\\" rate=\\"{}%\\" volume=\\"{vol}\\" range=\\"{var}\\">{}</prosody>')
r('tom.abs(), ritmo, esc(x));','tom.abs(), ritmo, corpo);')
open(p,'w',encoding='utf8',newline='\n').write(t)
p='crates/more/ui/video/index.html'; t=open(p,encoding='utf8').read()
r("{ name: 'tom', label: 'Tom, de -50","{ name: 'emocao', label: 'Jeito de falar', options: [['neutra', 'Neutro'], ['alegre', 'Alegre'], ['animada', 'Animado'], ['calma', 'Calmo'], ['triste', 'Triste'], ['seria', 'Sério'], ['sussurro', 'Baixinho']].map(([value, label]) => ({ value, label })) }, { name: 'tom', label: 'Tom, de -50")
r("voz: r.voz, tom:","voz: r.voz, emocao: r.emocao, tom:")
open(p,'w',encoding='utf8',newline='\n').write(t)
p='tests/more/video/provas.mjs'; t=open(p,encoding='utf8').read()
r("p.midias[3].dur > .5, 'voz do Windows'); },","""p.midias[3].dur > .5, 'voz do Windows');
  // o som gravado muda com a voz escolhida, o tom, o ritmo e o jeito de falar
  const id = (await P()).id, vs = (await mcp.tool('vozes')).vozes; assert(vs.length > 1 && vs[0].idioma, 'vozes com idioma'); const fala = async o => { await mcp.tool('voz_criar', { projeto: id, texto: 'Bom dia. Tudo certo por aqui?', ...o }); const m = (await P()).midias.at(-1); return { dur: m.dur, ...await page.evaluate(async a => { const C = await import('./comum.js'), b = await (await fetch(await C.urlAnexo(a))).arrayBuffer(), z = (await new OfflineAudioContext(1, 1, 22050).decodeAudioData(b)).getChannelData(0); let e = 0, x = 0; for (let i = 1; i < z.length; i++) { e += z[i] ** 2; if (z[i] > 0 !== z[i - 1] > 0) x++; } return { forca: Math.sqrt(e / z.length), marca: z.length + ':' + x }; }, m.anexo) }; };
  const v0 = await fala({ voz: vs[0].nome }), v1 = await fala({ voz: vs[1].nome }); assert(v0.marca !== v1.marca, 'outra voz, outro som'); const rap = await fala({ ritmo: 180 }); assert(rap.dur < v0.dur * .8, `ritmo ${rap.dur} < ${v0.dur}`); const agudo = await fala({ tom: 50 }); assert(agudo.marca !== v0.marca, 'tom muda o som'); const triste = await fala({ emocao: 'triste' }), animada = await fala({ emocao: 'animada' }); assert(triste.dur > animada.dur * 1.25 && triste.forca < animada.forca, 'triste é lento e baixo ' + JSON.stringify([triste, animada])); await erro_voz(mcp, id);
  await c('voz'); await dlg({ texto: 'Hello', voz: vs.at(-1).nome, emocao: 'calma' }); await quer((l, p) => p.midias.at(-1).nome === 'Voz: Hello', 'voz escolhida na tela'); },""")
t=t.replace("export default {","const erro_voz = async (mcp, id) => { for (const o of [{ emocao: 'inventada' }, { voz: 'Ninguém' }]) { let e = ''; await mcp.tool('voz_criar', { projeto: id, texto: 'oi', ...o }).catch(x => { e = x.message; }); assert(/jeitos de falar|não há essa voz/.test(e), 'recusa ' + e); } };\nexport default {",1)
open(p,'w',encoding='utf8',newline='\n').write(t)
