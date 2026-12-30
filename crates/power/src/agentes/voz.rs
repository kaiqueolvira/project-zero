//! Voz: teclas, silêncio, espera, pronúncia e fim da ligação. Vale para a conversa aberta no modo de fala; o som é feito pela tela, com as vozes do Windows.
use super::{idioma, txt, vazio, Conversa};
use crate::{agentes::{ag, edita}, dados::banco::{agora, arr, lista, norm}, fluxos::expr::num, loja::Loja, novo_id};
use anyhow::{anyhow, bail, Result};
use serde_json::{json, Value};
use so_core::{s, Ctx};
/// Valores de partida, os mesmos do original quando a documentação diz qual é.
pub fn padrao() -> Value { json!({"ligada": false, "tipo": "basica", "padrao": false, "voz": "", "velocidade": 1.0, "tom": 1.0, "vozes": {}, "interromper": true, "reconhecer": true, "aviso": "", "entre_teclas": 3000, "fim_tecla": 3000, "silencio": 7000, "silencio_vezes": 2, "silencio_texto": "", "silencio_acao": "desligar", "silencio_valor": "", "silencio_topico": "", "fim_fala": 750, "margem": 300, "limiar": 0.6, "fim_fala_modo": "silencio", "rapidez": "media", "limite_fala": 12000, "sensibilidade": 0.5, "espera_texto": "", "espera_atraso": 500, "espera_minimo": 5000, "pausa": {"ligada": false, "automatica": false, "pausar": ["um momento", "espera um pouco", "só um minuto"], "retomar": ["voltei", "pode continuar", "pronto"], "texto": "Tudo bem, eu espero. Diga “voltei” quando quiser continuar.", "musica": "", "repetir": 30, "limite": 300, "volta": "Vamos continuar."}, "pronuncias": []}) }
pub fn config(d: &Value) -> Value { let mut v = padrao(); fn poe(a: &mut Value, b: &Value) { match (a, b) { (Value::Object(x), Value::Object(y)) => for (k, w) in y { poe(x.entry(k.clone()).or_insert(Value::Null), w) }, (a, b) => *a = b.clone() } } if d["voz"].is_object() { poe(&mut v, &d["voz"]) } v }
const NUMEROS: &[(&str, f64, f64)] = &[("velocidade", 0.5, 2.0), ("tom", 0.0, 2.0), ("entre_teclas", 500.0, 30000.0), ("fim_tecla", 500.0, 30000.0), ("silencio", 0.0, 120000.0), ("silencio_vezes", 0.0, 2.0), ("fim_fala", 100.0, 10000.0), ("margem", 0.0, 5000.0), ("limiar", 0.0, 1.0), ("limite_fala", 1000.0, 120000.0), ("sensibilidade", 0.0, 1.0), ("espera_atraso", 0.0, 30000.0), ("espera_minimo", 0.0, 60000.0)];
/// Opções vindas de um arquivo: fica só o que tem nome, tipo e faixa certos.
pub fn limpa(v: &Value) -> Value { let p = padrao(); let mut o = json!({}); for (k, x) in v.as_object().into_iter().flatten() { let ok = if k == "pronuncias" { x.is_array() } else if let Some((_, a, b)) = NUMEROS.iter().find(|n| n.0 == k) { x.as_f64().is_some_and(|n| (*a..=*b).contains(&n)) } else { !p[k].is_null() && std::mem::discriminant(&p[k]) == std::mem::discriminant(x) }; if ok { o[k] = if k == "pronuncias" { json!(lista(v, "pronuncias").iter().filter(|q| q["termo"].is_string() && q["idioma"].is_string()).take(2500).collect::<Vec<_>>()) } else { x.clone() } } } o }
pub fn voz(c: &Ctx, a: &Value) -> Result<Value> { Ok(config(&Loja::new(c).ler(ag(a)?)?)) }
pub fn voz_salvar(c: &Ctx, a: &Value) -> Result<Value> {
    let v = a["voz"].as_object().ok_or_else(|| anyhow!("faltam as opções de voz"))?; let p = padrao();
    for (k, x) in v { let q = &p[k]; if q.is_null() || k == "pronuncias" { bail!("opção de voz desconhecida: '{k}'") } if let Some((_, lo, hi)) = NUMEROS.iter().find(|n| n.0 == k) { let n = num(x)?; if !(*lo..=*hi).contains(&n) { bail!("{k} vai de {lo} a {hi}") } } else if std::mem::discriminant(q) != std::mem::discriminant(x) { bail!("valor inválido em '{k}'") } }
    for (k, ops) in [("tipo", &["basica", "tempo_real"][..]), ("silencio_acao", &["desligar", "escalar", "valor", "vazio", "topico"]), ("fim_fala_modo", &["silencio", "sentido"]), ("rapidez", &["baixa", "media", "alta"])] { if let Some(x) = v.get(k).and_then(Value::as_str) { if !ops.contains(&x) { bail!("{k}: use {}", ops.join(", ")) } } }
    edita(c, a, |d| { if d["voz"]["ligada"] == true && v.get("tipo").is_some_and(|t| *t != config(d)["tipo"]) { bail!("o tipo de voz não muda depois de ligado. Desligue a voz antes") } if !d["voz"].is_object() { d["voz"] = json!({}) } for (k, x) in v { if k == "pausa" { if !d["voz"]["pausa"].is_object() { d["voz"]["pausa"] = json!({}) } for (k, x) in x.as_object().into_iter().flatten() { d["voz"]["pausa"][k] = x.clone() } } else { d["voz"][k] = x.clone() } } if v.get("ligada") == Some(&json!(true)) { liga(d) } Ok(config(d)) })
}
/// Ligar a voz cria os tópicos de sistema dela, que podem ser mudados como os outros.
fn liga(d: &mut Value) { for (tp, nome, t) in [("silencio", "Silêncio", "Você ainda está aí?"), ("fala_incerta", "Fala não reconhecida", "Não ouvi direito. Pode repetir?"), ("tecla_errada", "Tecla desconhecida", "Essa tecla não é uma opção.")] { if lista(d, "topicos").iter().any(|x| txt(&x["gatilho"], "tipo") == tp) { continue } let t = json!({"id": novo_id("t"), "nome": nome, "descricao": "", "ativo": true, "sistema": true, "gatilho": {"tipo": tp}, "nos": [{"id": novo_id("n"), "tipo": "mensagem", "nome": "Aviso", "params": {"texto": t}}]}); arr(d, "topicos").push(t) } }
// ---------- pronúncia ----------
pub fn pronuncia_salvar(c: &Ctx, a: &Value) -> Result<Value> {
    let l: Vec<Value> = if a["itens"].is_array() { lista(a, "itens").to_vec() } else { vec![a.clone()] }; edita(c, a, |d| { if !d["voz"].is_object() { d["voz"] = json!({}) } let id = txt(a, "id"); let v = &mut d["voz"]; if a["substituir"] == true { v["pronuncias"] = json!([]) }
        for x in &l { let (t, i, som, ipa) = (s(x, "termo")?.trim(), txt(x, "idioma"), txt(x, "som").trim(), txt(x, "ipa").trim()); let i = idioma::valido(i)?; if t.is_empty() || som.is_empty() && ipa.is_empty() { bail!("escreva o termo e como ele soa") } let ps = arr(v, "pronuncias"); let n = json!({"id": if id.is_empty() { novo_id("p") } else { id.into() }, "termo": t, "idioma": i, "som": som, "ipa": ipa}); if let Some(p) = ps.iter_mut().find(|p| if id.is_empty() { norm(txt(p, "termo")) == norm(t) && txt(p, "idioma") == i } else { txt(p, "id") == id }) { *p = n } else { if ps.iter().filter(|p| txt(p, "idioma") == i).count() >= 2500 { bail!("no máximo 2.500 pronúncias por idioma") } ps.push(n) } } Ok(config(&json!({"voz": v}))) })
}
pub fn pronuncia_excluir(c: &Ctx, a: &Value) -> Result<Value> { let id = s(a, "id")?.to_owned(); edita(c, a, |d| { let l = arr(&mut d["voz"], "pronuncias"); let n = l.len(); l.retain(|p| txt(p, "id") != id); if n == l.len() { bail!("pronúncia não encontrada") } Ok(json!({"ok": true})) }) }
/// CSV com idioma, termo, tipo (som ou ipa) e pronúncia.
pub fn pronuncia_importar(c: &Ctx, a: &Value) -> Result<Value> {
    let t = s(a, "texto")?.trim_start_matches('\u{feff}'); if t.len() > 3 << 20 { bail!("o arquivo passa de 3 MB") } let sep = if t.lines().next().is_some_and(|l| l.matches(';').count() > l.matches(',').count()) { b';' } else { b',' }; let mut r = csv::ReaderBuilder::new().delimiter(sep).has_headers(false).flexible(true).from_reader(t.as_bytes()); let mut l = vec![];
    for (i, x) in r.records().enumerate() { let x = x?; let g = |i: usize| x.get(i).unwrap_or("").trim(); if i == 0 && idioma::valido(g(0)).is_err() || g(1).is_empty() { continue } let ipa = norm(g(2)).contains("ipa"); l.push(json!({"idioma": idioma::valido(g(0)).map_err(|e| anyhow!("linha {}: {e}", i + 1))?, "termo": g(1), "som": if ipa { "" } else { g(3) }, "ipa": if ipa { g(3) } else { "" }})) }
    if l.is_empty() { bail!("o arquivo não tem pronúncias") } let n = l.len(); pronuncia_salvar(c, &json!({"agente": a["agente"], "itens": l, "substituir": a["substituir"]}))?; Ok(json!({"lidas": n}))
}
/// Troca os termos pelo jeito de falar. Termo dentro de outra palavra não conta.
pub fn pronuncia(d: &Value, t: &str) -> String {
    let i = idioma::principal(d); let mut o = t.to_owned(); let mut l: Vec<&Value> = lista(&d["voz"], "pronuncias").iter().filter(|p| txt(p, "idioma") == i && !txt(p, "som").is_empty()).collect(); l.sort_by_key(|p| std::cmp::Reverse(txt(p, "termo").len()));
    for p in l { if let Ok(r) = regex::Regex::new(&format!(r"(?i)(^|[^\p{{L}}\d]){}($|[^\p{{L}}\d])", regex::escape(txt(p, "termo")))) { for _ in 0..2 { o = r.replace_all(&o, |c: &regex::Captures| format!("{}{}{}", &c[1], txt(p, "som"), &c[2])).into_owned() } } } o
}
// ---------- conversa falada ----------
impl<'a> Conversa<'a> {
    pub fn falada(&self) -> bool { self.s["voz"] == true }
    pub fn liga_voz(&mut self) { self.s["voz"] = json!(true); self.s["sistema"]["Voz"] = json!({"Ativa": true, "Entrada": "", "Tecla": "", "Texto": "", "Confianca": 0, "SoTeclado": false, "Origem": "", "Destino": "", "MotivoFim": ""}); let t = txt(&config(self.d), "aviso").to_owned(); if !t.trim().is_empty() { self.fala(&t, Value::Null) } }
    /// O que a tela precisa para cuidar do tempo e do som.
    pub(super) fn estado_voz(&self) -> Value { if !self.falada() { return Value::Null } let v = config(self.d); let p = self.no_da_pergunta().map(|n| n["params"].clone()).unwrap_or(Value::Null); let sil = |k: &str, g: &str| if vazio(&p["silencio"][k]) { v[g].clone() } else { p["silencio"][k].clone() }; json!({"silencio": if p["silencio"]["desligado"] == true { json!(0) } else { sil("ms", "silencio") }, "interromper": v["interromper"] != false && p["interromper_fala"] != false && !lista(&self.s, "msgs").iter().rev().take_while(|m| txt(m, "de") == "agente").any(|m| m["sem_corte"] == true), "teclas": self.modo_teclas(&p), "so_teclado": self.s["sistema"]["Voz"]["SoTeclado"], "parada": self.s["parada"] == true, "pausa": if self.s["parada"] == true { v["pausa"].clone() } else { Value::Null }, "guardadas": self.s["guardadas"]}) }
    fn no_da_pergunta(&self) -> Option<Value> { let e = &self.s["espera"]; if txt(e, "tipo") != "pergunta" { return None } self.no_aberto(e) }
    /// Como as teclas respondem à pergunta aberta: uma por opção, ou vários dígitos com tamanho e tecla final.
    fn modo_teclas(&self, p: &Value) -> Value {
        if p.is_null() { return Value::Null } let t = &p["teclas"]; let m = txt(t, "modo"); if m == "nenhuma" { return Value::Null }
        if m == "digitos" || m.is_empty() && matches!(txt(p, "tipo"), "numero" | "inteiro" | "idade" | "telefone" | "cep" | "cpf") { return json!({"modo": "digitos", "min": num(&t["min"]).unwrap_or(1.0).max(1.0), "max": num(&t["max"]).ok().filter(|x| *x > 0.0).unwrap_or(20.0), "fim": if t["fim"].is_string() { t["fim"].clone() } else { json!("#") }}) }
        let b = self.opcoes(p).map(|x| x.1).unwrap_or_default(); if b.is_empty() || b.len() > 9 && !t["mapa"].is_object() { return Value::Null } let l: Vec<Value> = b.iter().enumerate().map(|(i, o)| { let k = t["mapa"].as_object().and_then(|m| m.iter().find(|(_, v)| v.as_str().is_some_and(|v| norm(v) == norm(o)))).map(|(k, _)| k.clone()).unwrap_or_else(|| (i + 1).to_string()); json!({"tecla": k, "opcao": o}) }).collect(); json!({"modo": "opcoes", "opcoes": l})
    }
    /// "Para Pequeno, tecle 1." no fim da pergunta falada.
    pub(super) fn le_teclas(&self, p: &Value) -> String { let m = self.modo_teclas(p); if p["teclas"]["ler"] != true { return String::new() } lista(&m, "opcoes").iter().map(|o| format!(" Para {}, tecle {}.", txt(o, "opcao"), txt(o, "tecla"))).collect() }
    fn diz_pessoa(&mut self, t: &str, x: Value) { let mut m = json!({"id": novo_id("m"), "de": "pessoa", "texto": t, "quando": agora()}); for (k, v) in x.as_object().into_iter().flatten() { m[k] = v.clone() } self.poe("msgs", m); self.s["ultima"] = json!(super::seg_agora()); self.s["inativos"] = json!([]) }
    pub fn teclas(&mut self, t: &str) -> Result<()> {
        if !self.falada() { bail!("as teclas valem na conversa falada") } if txt(&self.s, "estado") != "ativa" { bail!("esta conversa terminou. Comece outra") } let t: String = t.chars().filter(|c| !c.is_whitespace()).collect(); if t.is_empty() || t.len() > 60 || !t.bytes().all(|b| b.is_ascii_digit() || b == b'*' || b == b'#') { bail!("use só os números, * e #") }
        self.diz_pessoa(&t, json!({"teclas": true})); if self.s["parada"] == true { self.s["parada"] = json!(false) } let v = &mut self.s["sistema"]["Voz"]; v["Entrada"] = json!("teclas"); v["Tecla"] = json!(t); let g = format!("{}{t}", txt(&self.s, "guardadas")); self.s["guardadas"] = json!(g); self.usa_teclas()
    }
    /// Gasta as teclas guardadas nas perguntas abertas; o que sobra espera a próxima pergunta.
    fn usa_teclas(&mut self) -> Result<()> {
        for _ in 0..60 { let g = txt(&self.s, "guardadas").to_owned(); if g.is_empty() || txt(&self.s, "estado") != "ativa" { return Ok(()) }
            // comando que vale a qualquer momento
            let gl = self.com_gatilho("tecla", |x| txt(x, "teclas") == g); if !gl.is_empty() { self.s["guardadas"] = json!(""); self.marca(&json!({"tipo": "evento", "nome": "Tecla de comando"}), g); for t in gl { self.poe("fila", json!({"topico": t})) } self.sobre()?; continue }
            let e = self.s["espera"].clone(); let p = self.no_da_pergunta().map(|n| n["params"].clone()).unwrap_or(Value::Null); let m = self.modo_teclas(&p);
            match txt(&m, "modo") {
                "opcoes" => { let l = lista(&m, "opcoes"); let Some(o) = l.iter().filter(|o| g.starts_with(txt(o, "tecla"))).max_by_key(|o| txt(o, "tecla").len()) else { self.s["guardadas"] = json!(""); return self.tecla_errada(&e) }; let r = g[txt(o, "tecla").len()..].to_owned(); self.s["guardadas"] = json!(r); let v = txt(o, "opcao").to_owned(); self.s["sistema"]["Voz"]["Tecla"] = o["tecla"].clone(); self.resposta(&v, &e)?; self.corre()? }
                "digitos" => { let (mi, mx, f) = (num(&m["min"])? as usize, num(&m["max"])? as usize, txt(&m, "fim").to_owned()); let fim = if f.is_empty() { None } else { g.find(&f) }; let n = fim.unwrap_or(g.len()).min(mx); let (d, r) = (g[..n].to_owned(), g[n..].strip_prefix(f.as_str()).unwrap_or(&g[n..]).to_owned()); self.s["guardadas"] = json!(r); if d.len() < mi || !d.bytes().all(|b| b.is_ascii_digit()) { self.s["guardadas"] = json!(""); return self.tecla_errada(&e) } self.s["sistema"]["Voz"]["Tecla"] = json!(d); self.resposta(&d, &e)?; self.corre()? }
                _ => { self.s["guardadas"] = json!(""); return self.tecla_errada(&e) } } } Ok(())
    }
    fn tecla_errada(&mut self, e: &Value) -> Result<()> { let l = self.com_gatilho("tecla_errada", |_| true); if l.is_empty() { self.fala("Essa tecla não é uma opção.", Value::Null) } else { for t in l { self.poe("fila", json!({"topico": t})) } self.sobre()? } if !e.is_null() { self.repergunta()? } Ok(()) }
    /// Diz de novo a pergunta que está aberta.
    fn repergunta(&mut self) -> Result<()> { let Some(n) = self.no_da_pergunta() else { return Ok(()) }; let p = &n["params"]; let (x, mut m) = self.conteudo(p, "pergunta")?; let b = self.opcoes(p)?.1; if !b.is_empty() { m["opcoes"] = json!(b) } self.fala(&x, m); Ok(()) }
    /// Ninguém falou nem teclou no tempo da pergunta.
    pub fn silencio(&mut self) -> Result<()> {
        if !self.falada() || txt(&self.s, "estado") != "ativa" { return Ok(()) } let c = config(self.d); if self.s["parada"] == true { let ja = self.s["parada_vezes"].as_u64().unwrap_or(0) + 1; self.s["parada_vezes"] = json!(ja); let r = num(&c["pausa"]["repetir"]).unwrap_or(30.0).max(1.0); if ja as f64 * r >= num(&c["pausa"]["limite"]).unwrap_or(300.0) { return self.volta() } let t = txt(&c["pausa"], "texto").to_owned(); self.fala(&t, Value::Null); return Ok(()) }
        let no = self.no_da_pergunta(); let p = no.as_ref().map(|n| n["params"].clone()).unwrap_or(Value::Null); let q = &p["silencio"]; let ou = |k: &str| if vazio(&q[k]) { c[format!("silencio_{k}")].clone() } else { q[k].clone() }; let k = self.s["espera"]["caladas"].as_u64().unwrap_or(0) + 1; let mx = num(&ou("vezes")).unwrap_or(2.0) as u64; self.marca(&json!({"tipo": "evento", "nome": "Silêncio"}), format!("{k}ª vez"));
        if k <= mx { let t = self.interp(txt(&ou("texto"), ""))?; let e = self.s["espera"].clone(); if !t.is_empty() { self.fala(&t, Value::Null) } else { let l = self.com_gatilho("silencio", |_| true); for t in l { self.poe("fila", json!({"topico": t})) } if !lista(&self.s, "fila").is_empty() { self.sobre()? } } if !e.is_null() && !self.s["espera"].is_null() { self.s["espera"]["caladas"] = json!(k) } else if e.is_null() && self.s["espera"].is_null() { self.s["espera"] = json!({"tipo": "calada", "caladas": k}) } return self.repergunta() }
        let ac = ou("acao"); match (ac.as_str().unwrap_or("desligar"), &no) { ("escalar", _) => { self.s["motivo"] = json!("tempo"); self.s["espera"] = Value::Null; self.escala()?; self.corre() } ("topico", _) if !txt(&ou("topico"), "").is_empty() => { let t = self.destino(txt(&ou("topico"), ""))?; self.s["espera"] = Value::Null; if let Some(n) = &no { self.avanca(txt(n, "id")) } self.empilha(&t, Value::Null, "", Value::Null)?; self.corre() }
            (a @ ("valor" | "vazio"), Some(n)) => { let v = if a == "vazio" { Value::Null } else { self.valor(&ou("valor"))? }; self.guarda(txt(&p, "var"), v)?; self.s["espera"] = Value::Null; self.avanca(txt(n, "id")); self.corre() } _ => self.desliga("SILENCIO") }
    }
    /// Fala com pouca certeza ou com o teclado obrigatório não entra na conversa. Devolve se já tratou.
    pub fn ouve(&mut self, t: &str, conf: Option<f64>) -> Result<bool> {
        if !self.falada() { return Ok(false) } let c = config(self.d); let v = &mut self.s["sistema"]["Voz"]; v["Entrada"] = json!("fala"); v["Texto"] = json!(t); v["Tecla"] = json!(""); v["Confianca"] = json!(conf.unwrap_or(1.0)); let so = v["SoTeclado"] == true; let e = self.s["espera"].clone(); self.s["guardadas"] = json!("");
        if self.s["parada"] == true { self.diz_pessoa(t, json!({})); let q = norm(t); if lista(&c["pausa"], "retomar").iter().filter_map(Value::as_str).any(|x| !x.trim().is_empty() && q.contains(&norm(x))) { self.volta()? } return Ok(true) }
        if c["pausa"]["ligada"] == true { let q = norm(t); if lista(&c["pausa"], "pausar").iter().filter_map(Value::as_str).any(|x| !x.trim().is_empty() && q.contains(&norm(x))) { self.diz_pessoa(t, json!({})); self.s["parada"] = json!(true); self.s["parada_vezes"] = json!(0); let x = txt(&c["pausa"], "texto").to_owned(); self.marca(&json!({"tipo": "evento", "nome": "Espera"}), "A pessoa pediu um tempo".into()); self.fala(&x, Value::Null); return Ok(true) } }
        if so { self.diz_pessoa(t, json!({})); self.fala("Responda pelo teclado, por favor.", Value::Null); self.repergunta()?; return Ok(true) }
        if conf.is_some_and(|x| x < num(&c["sensibilidade"]).unwrap_or(0.5)) { self.diz_pessoa(t, json!({"incerta": true})); let l = self.com_gatilho("fala_incerta", |_| true); if l.is_empty() { self.fala("Não ouvi direito. Pode repetir?", Value::Null) } else { for t in l { self.poe("fila", json!({"topico": t})) } self.sobre()? } if !e.is_null() { self.repergunta()? } return Ok(true) } Ok(false)
    }
    fn volta(&mut self) -> Result<()> { self.s["parada"] = json!(false); let t = txt(&config(self.d)["pausa"], "volta").to_owned(); if !t.is_empty() { self.fala(&t, Value::Null) } self.repergunta() }
    /// Fim da ligação: roda os tópicos de depois da chamada, que não falam mais com a pessoa.
    pub fn desliga(&mut self, motivo: &str) -> Result<()> { if txt(&self.s, "estado") != "ativa" { return Ok(()) } self.s["sistema"]["Voz"]["MotivoFim"] = json!(motivo); self.s["espera"] = Value::Null; self.s["pilha"] = json!([]); self.s["fila"] = json!([]); self.marca(&json!({"tipo": "evento", "nome": "Fim da ligação"}), motivo.into()); let l = self.com_gatilho("fim_ligacao", |_| true); if !l.is_empty() { for t in l { self.poe("fila", json!({"topico": t})) } self.sobre()? } self.s["espera"] = Value::Null; self.s["pilha"] = json!([]); if txt(&self.s, "estado") == "ativa" { self.s["estado"] = json!("encerrada") } Ok(()) }
    /// A conversa acabou por conta do agente: anota o motivo e roda o que vem depois da ligação.
    pub fn fecha_voz(&mut self) -> Result<()> { let e = txt(&self.s, "estado").to_owned(); if !self.falada() || e == "ativa" || !txt(&self.s["sistema"]["Voz"], "MotivoFim").is_empty() { return Ok(()) } self.s["estado"] = json!("ativa"); let r = self.desliga(if e == "escalada" { "TRANSFERENCIA" } else { "AGENTE" }); self.s["estado"] = json!(e); r }
    /// Texto que a voz lê: o próprio da fala ou o da tela, com as pronúncias.
    pub(super) fn para_falar(&self, t: &str, m: &mut Value) { if self.falada() { let x = if txt(m, "voz").is_empty() { t.to_owned() } else { txt(m, "voz").to_owned() }; let y = pronuncia(self.d, &x); if y != t { m["voz"] = json!(y) } } }
}

#[cfg(test)]
mod testes {
    use super::*; use crate::agentes::{conversar, iniciar, testes::{fim, msg, textos_de, Cena}};
    fn cena(voz: Value) -> (Cena, String) {
        let k = Cena::com(json!({"topicos": [
            {"nome": "Pizza", "gatilho": {"tipo": "frases", "frases": ["quero pizza"]}, "nos": [
                {"tipo": "pergunta", "params": {"texto": "Que tamanho?", "tipo": "opcoes", "opcoes": ["Pequena", "Grande"], "var": "tam", "teclas": {"ler": true}, "silencio": {"vezes": 1, "acao": "valor", "valor": "Grande"}}},
                {"tipo": "pergunta", "params": {"texto": "Qual o CEP?", "tipo": "texto", "var": "cep", "teclas": {"modo": "digitos", "min": 3, "max": 5}}}, msg("{tam} para {cep}")]},
            {"nome": "Menu", "gatilho": {"tipo": "tecla", "teclas": "*0"}, "nos": [msg("Menu principal")]},
            {"nome": "Depois", "gatilho": {"tipo": "fim_ligacao"}, "nos": [{"tipo": "definir", "params": {"var": "Global.fim", "valor": "=Sistema.Voz.MotivoFim"}}]}]}));
        let mut v = json!({"ligada": true}); for (a, b) in voz.as_object().unwrap() { v[a] = b.clone() } voz_salvar(&k.c, &json!({"agente": "Loja", "voz": v})).unwrap();
        let r = iniciar(&k.c, &json!({"agente": "Loja", "voz": true})).unwrap(); let id = txt(&r, "conversa").to_owned(); (k, id)
    }
    fn vai(k: &Cena, id: &str, x: Value) -> Value { let mut a = x; a["agente"] = json!("Loja"); a["conversa"] = json!(id); conversar(&k.c, &a).unwrap() }
    #[test] fn teclas_guardadas_e_digitos() {
        let (k, id) = cena(json!({})); let r = vai(&k, &id, json!({"mensagem": "quero pizza"})); assert_eq!(textos_de(&r), "Que tamanho?"); let m = lista(&r, "novas").last().unwrap(); assert_eq!(txt(m, "voz"), "Que tamanho? Para Pequena, tecle 1. Para Grande, tecle 2."); assert_eq!(r["voz"]["teclas"]["modo"], "opcoes", "{r}");
        let r = vai(&k, &id, json!({"teclas": "9"})); assert_eq!(textos_de(&r), "Essa tecla não é uma opção.|Que tamanho?"); let r = vai(&k, &id, json!({"teclas": "*0"})); assert!(textos_de(&r).starts_with("Menu principal"), "{r}");
        let r = vai(&k, &id, json!({"teclas": "2505#"})); assert_eq!(textos_de(&r), "Qual o CEP?|Grande para 505"); assert_eq!(r["sistema"]["Voz"]["Entrada"], "teclas"); fim(&k.c)
    }
    #[test] fn silencio_fala_e_fim() {
        let (k, id) = cena(json!({"silencio_vezes": 1})); vai(&k, &id, json!({"mensagem": "quero pizza"})); let r = vai(&k, &id, json!({"silencio": true})); assert_eq!(textos_de(&r), "Você ainda está aí?|Que tamanho?"); let r = vai(&k, &id, json!({"silencio": true})); assert_eq!((textos_de(&r), r["variaveis"]["tam"].clone()), ("Qual o CEP?".into(), json!("Grande")));
        let r = vai(&k, &id, json!({"mensagem": "123", "confianca": 0.2})); assert_eq!(textos_de(&r), "Não ouvi direito. Pode repetir?|Qual o CEP?"); vai(&k, &id, json!({"silencio": true})); let r = vai(&k, &id, json!({"silencio": true})); assert_eq!((txt(&r, "estado"), txt(&r["globais"], "fim")), ("encerrada", "SILENCIO"), "{r}"); fim(&k.c)
    }
    #[test] fn espera_pronuncia_e_opcoes() {
        let (k, id) = cena(json!({"pausa": {"ligada": true}})); let a = |x: Value| { let mut x = x; x["agente"] = json!("Loja"); x };
        assert!(voz_salvar(&k.c, &a(json!({"voz": {"tom": 9}}))).is_err() && voz_salvar(&k.c, &a(json!({"voz": {"tipo": "tempo_real"}}))).is_err() && voz_salvar(&k.c, &a(json!({"voz": {"nada": 1}}))).is_err());
        let r = vai(&k, &id, json!({"mensagem": "Espera um pouco"})); assert_eq!(r["voz"]["parada"], true, "{r}"); assert_eq!(textos_de(&vai(&k, &id, json!({"mensagem": "conversa ao fundo"}))), ""); let r = vai(&k, &id, json!({"mensagem": "voltei"})); assert_eq!((r["voz"]["parada"].clone(), textos_de(&r)), (json!(false), "Vamos continuar.".into()));
        assert_eq!(pronuncia_importar(&k.c, &a(json!({"texto": "Idioma,Termo,Tipo,Pronúncia\npt-BR,SKU,Som,ésse ká u\npt-BR,CEP,Som,cépi\npt-BR,x,IPA,ʃis"}))).unwrap()["lidas"], 3); let d = Loja::new(&k.c).ler("Loja").unwrap(); assert_eq!(pronuncia(&d, "O sku e o CEP, SKUs não"), "O ésse ká u e o cépi, SKUs não");
        let r = iniciar(&k.c, &a(json!({"voz": true}))).unwrap(); let i2 = txt(&r, "conversa").to_owned(); vai(&k, &i2, json!({"mensagem": "quero pizza"})); let r = vai(&k, &i2, json!({"teclas": "1"})); assert_eq!(txt(lista(&r, "novas").last().unwrap(), "voz"), "Qual o cépi?"); let r = vai(&k, &i2, json!({"desligar": true})); assert_eq!((txt(&r, "estado"), txt(&r["globais"], "fim")), ("encerrada", "PESSOA")); let l = limpa(&json!({"tom": 99, "velocidade": 1.5, "nada": 1, "aviso": "Oi"})); assert_eq!(l, json!({"velocidade": 1.5, "aviso": "Oi"})); fim(&k.c)
    }
}
