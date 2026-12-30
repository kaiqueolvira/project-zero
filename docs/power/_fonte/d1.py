import sys
R='C:/Users/Kaiqu/Desktop/Claude/pessoal/superoffice/crates/power/src/fluxos/'; novo={}
def ed(p,*sub):
    s=novo.get(p) or open(R+p,encoding='utf8').read()
    for a,b in sub:
        assert s.count(a)==1,(p,s.count(a),a[:90]); s=s.replace(a,b)
    novo[p]=s
ed('desk/motor.rs',("insert(e.n.id.clone(), c.clone()); c });","insert(e.n.id.clone(), c.clone()); if let Ok(p) = fluxos::motor::arq_exec(&e.n.c, &e.n.fluxo, &e.n.id) { super::edita::correio(e.n.id.clone(), p) } c });"))
E='desk/edita.rs'
ed(E,('let mut v = fluxos::le_exec(c, n, id)?; if let Some((p, o)) = k','let k = k.or_else(|| { let d: Value = serde_json::from_slice(&std::fs::read(fluxos::motor::arq_exec(c, n, id).ok()?.with_extension("depura")).ok()?).ok()?; Some((d["pausado"] == true, d["onde"].clone())) }); let mut v = fluxos::le_exec(c, n, id)?; if let Some((p, o)) = k'),
('return Ok(json!({"ok": true})) } let k = motor::ctrl(id)','return Ok(json!({"ok": true})) } if motor::ctrl(id).is_none() { return pede_fora(&fluxos::motor::arq_exec(c, n, id)?, a) } manda(id, a) }\n/// Outro processo é o dono da execução: o pedido vai por arquivo e a resposta volta do mesmo jeito.\nfn pede_fora(p: &std::path::Path, a: &Value) -> Result<Value> {\n    let fim = || anyhow!("esta execução não está no depurador ou já terminou"); let vivo = p.with_extension("depura"); if !vivo.exists() { return Err(fim()) } let k = novo_id("p"); let (q, r) = (p.with_extension(format!("{k}.pede")), p.with_extension(format!("{k}.resp"))); save(&q, a.to_string().as_bytes())?;\n    for _ in 0..100 { std::thread::sleep(std::time::Duration::from_millis(50)); if let Some(v) = std::fs::read(&r).ok().and_then(|b| serde_json::from_slice::<Value>(&b).ok()) { let _ = std::fs::remove_file(&r); if let Some(e) = v["erro"].as_str() { bail!("{e}") } return Ok(v) } if !vivo.exists() { break } }\n    let _ = std::fs::remove_file(&q); Err(fim())\n}\n/// Enquanto a execução está no depurador, mostra em arquivo onde ela está e atende os pedidos dos outros processos.\npub fn correio(id: String, p: std::path::PathBuf) {\n    let vivo = p.with_extension("depura"); let mostra = |ult: &mut String| -> bool { let Some(k) = motor::ctrl(&id) else { return false }; let t = k.lock().map(|k| json!({"pausado": k.pausado, "onde": k.onde}).to_string()).unwrap_or_default(); if t != *ult && save(&vivo, t.as_bytes()).is_ok() { *ult = t } true }; let mut ult = String::new(); mostra(&mut ult);\n    std::thread::spawn(move || {\n        let ini = format!("{id}."); let (vivo, mut ult) = (p.with_extension("depura"), ult);\n        while let Some(k) = motor::ctrl(&id) {\n            let t = k.lock().map(|k| json!({"pausado": k.pausado, "onde": k.onde}).to_string()).unwrap_or_default(); if t != ult && save(&vivo, t.as_bytes()).is_ok() { ult = t }\n            for e in p.parent().and_then(|d| std::fs::read_dir(d).ok()).into_iter().flatten().flatten() { let n = e.file_name().to_string_lossy().into_owned(); if !n.starts_with(&ini) || !n.ends_with(".pede") { continue } let q = e.path(); let Some(a) = std::fs::read(&q).ok().and_then(|b| serde_json::from_slice::<Value>(&b).ok()) else { continue }; let _ = std::fs::remove_file(&q); let r = manda(&id, &a).unwrap_or_else(|e| json!({"erro": e.to_string()})); let _ = save(&q.with_extension("resp"), r.to_string().as_bytes()); }\n            drop(k); std::thread::sleep(std::time::Duration::from_millis(80));\n        }\n        let _ = std::fs::remove_file(&vivo);\n    });\n}\nfn manda(id: &str, a: &Value) -> Result<Value> { let q = s(a, "faz")?; let k = motor::ctrl(id)'))
s=novo[E]
# a primeira foto é gravada antes da thread; sem repetir a função
i=s.index("let vivo = p.with_extension(\"depura\"); let mostra ="); j=s.index("    std::thread::spawn(move || {\n        let ini")
s=s[:i]+"let _ = save(&p.with_extension(\"depura\"), br#\"{\"pausado\":false,\"onde\":null}\"#);\n"+s[j:]
s=s.replace("(p.with_extension(\"depura\"), ult);","(p.with_extension(\"depura\"), String::new());")
novo[E]=s
# monitor: o rótulo depurador também vale para execuções de outro processo
c=open(R+'console.rs',encoding='utf8').read(); print([l[max(0,l.index('ctrl(')-200):l.index('ctrl(')+200] for l in c.split('\n') if 'ctrl(' in l])
if '--faz' in sys.argv:
    for p,s in novo.items(): open(R+p,'w',encoding='utf8',newline='').write(s)
print('ok')
