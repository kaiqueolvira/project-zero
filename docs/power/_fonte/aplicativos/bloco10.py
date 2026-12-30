# Bloco 10: foto e mídia em coluna de imagem, idioma do navegador, imagem conferida pelo conteúdo. Aplicado uma vez à cópia de trabalho.
W='target/apcopia/crates/power/'
def ed(p, trocas):
    s=open(W+p,encoding='utf8',newline='').read()
    for a,b in trocas:
        assert s.count(a)==1,(p,s.count(a),a[:90]); s=s.replace(a,b)
    open(W+p,'w',encoding='utf8',newline='').write(s)
ed('src/fxm.rs',[("fn nomes_de(l: &str)","/// Idioma da pessoa quando ele tem nomes e separadores próprios aqui; português é o padrão.\npub fn outro_idioma(l: &str) -> bool { lingua(l).is_ok_and(|x| x != \"pt\") }\nfn nomes_de(l: &str)")])
ed('src/apps/motor.rs',[
 ("    fn grava(&mut self, d: &Value, id: Option<&str>, v: &Map<String, Value>) -> Result<X> { let b = self.bd()?;",
  """    /// Foto da câmera, imagem escolhida ou mídia do aplicativo gravada numa coluna de imagem ou de arquivo.
    fn com_arquivos(&self, d: &Value, v: &Map<String, Value>) -> Result<Map<String, Value>> {
        use base64::{engine::general_purpose::STANDARD as B, Engine}; let mut o = v.clone();
        for (k, x) in o.iter_mut() {
            let Some(u) = x.as_str() else { continue }; let Some(c) = lista(d, "colunas").iter().find(|c| fx::igual(txt(c, "nome"), k) || fx::igual(txt(c, "rotulo"), k)).filter(|c| matches!(txt(c, "tipo"), "imagem" | "arquivo")) else { continue };
            if let Some(a) = u.strip_prefix(super::mais::APPRES) { let m = lista(&self.app.doc, "midia").iter().find(|m| txt(m, "arquivo") == a).ok_or_else(|| anyhow!("{}: a mídia não é deste aplicativo", txt(c, "rotulo")))?; let y = std::fs::read(self.s.dir.join("midia").join(so_core::safe_name(a)?))?; let z = json!({"nome": m["original"], "tipo": m["tipo"], "base64": B.encode(y)}); *x = z; continue }
            if let Some((tp, y)) = u.strip_prefix("data:").and_then(|r| r.split_once(";base64,")) { let e = tp.split(';').next().unwrap_or("").rsplit('/').next().unwrap_or("").replace("jpeg", "jpg"); let e = if !e.is_empty() && e.len() < 6 && e.bytes().all(|q| q.is_ascii_alphanumeric()) { e } else { "bin".into() }; let z = json!({"nome": format!("{}.{e}", if txt(c, "tipo") == "imagem" { "foto" } else { "arquivo" }), "tipo": tp, "base64": y}); *x = z }
        }
        Ok(o)
    }
    fn grava(&mut self, d: &Value, id: Option<&str>, v: &Map<String, Value>) -> Result<X> { let v = &self.com_arquivos(d, v)?; let b = self.bd()?;"""),
 ("        if conjunto(ACOES, f) { if !self.acao {","        if f == \"Text\" && a.len() == 2 { if let Some(i) = self.s.cliente[\"idioma\"].as_str().filter(|i| crate::fxm::outro_idioma(i)).map(str::to_owned) { return Ev { h: self, esc: e }.ev(&Ast::Call(\"Text\".into(), vec![a[0].clone(), a[1].clone(), Ast::Str(i)])).map(Some) } }\n        if conjunto(ACOES, f) { if !self.acao {"),
 ("let l = if l.is_empty() { \"pt-BR\".to_owned() } else { l }; let d = de_js(&o[\"valor\"], true); o[\"texto\"] = json!(crate::fxm::formata(&d, &f, &l)?) }",
  "let l = if l.is_empty() { \"pt-BR\".to_owned() } else { l }; let d = de_js(&o[\"valor\"], true); let f = match &*f { \"LongDate\" => \"long date\".to_owned(), \"ShortDate\" => \"short date\".to_owned(), _ => f }; if !f.ends_with(\" date\") || crate::fxm::outro_idioma(&l) { o[\"texto\"] = json!(crate::fxm::formata(&d, &f, &l)?) } }"),
 ("|| m.len() > 12 << 20 { self.poe(&k, \"Error\", t(\"Use uma","|| m.len() > 12 << 20 || !imagem_de_fato(m) { self.poe(&k, \"Error\", t(\"Use uma"),
 ("use acoes::{CompC, Func};","use acoes::{CompC, Func};\n/// O conteúdo começa como PNG, JPEG, GIF ou WebP, sem confiar no tipo declarado.\nfn imagem_de_fato(u: &str) -> bool { use base64::Engine; let c = u.split_once(\"base64,\").map_or(\"\", |x| x.1); let b = base64::engine::general_purpose::STANDARD.decode(c.get(..16).unwrap_or(\"\")).unwrap_or_default(); b.starts_with(&[0x89, b'P', b'N', b'G']) || b.starts_with(&[0xff, 0xd8]) || b.starts_with(b\"GIF8\") || b.starts_with(b\"RIFF\") }"),
])
for p in ('src/apps/mod.rs','src/apps/mais.rs'):
    ed(p,[('for k in ["navegador", "sistema"]','for k in ["navegador", "sistema", "idioma"]')])
ed('ui/apps/apps.css',[(".cartao .capa{flex:1 1 40%;",".cartao .capa{flex:0 0 40%;")])
