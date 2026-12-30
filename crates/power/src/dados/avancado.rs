//! Tabelas elásticas, rastreio de mudanças, versão do registro, nome de esquema, exibições do sistema,
//! colunas em formulários e exibições, limites das fórmulas e redução de imagens.
use super::*;
use crate::{bi::tabela::V, fx::X};

pub const TTL: &str = "tempo_de_vida";
pub const TABELAS: &str = "CREATE TABLE IF NOT EXISTS _versoes(tabela TEXT, registro TEXT, n INTEGER NOT NULL, PRIMARY KEY(tabela, registro)) WITHOUT ROWID;";
pub const SISTEMA: [(&str, &str); 4] = [("busca", "Busca rápida"), ("avancada", "Busca avançada"), ("associada", "Lista ligada"), ("pesquisa", "Escolha em pesquisa")];

// ---------- tabelas elásticas ----------
/// Recusa o que uma tabela elástica não tem.
pub fn recusa(d: &Def, o_que: &str) -> Result<()> { if d["elastica"] == true { bail!("tabela elástica não aceita {o_que}") } Ok(()) }
/// Cria a coluna do prazo de vida logo que a tabela elástica nasce.
pub fn nasce(b: &Bd, n: &str) -> Result<()> { let d = b.def(n)?; if d["elastica"] == true && coluna(&d, TTL).is_err() { poe_coluna(b, n, &json!({"nome": TTL, "rotulo": "Tempo de vida (segundos)", "tipo": "inteiro", "min": 1, "descricao": "O registro some depois deste tempo, contado da última alteração"}))? } Ok(()) }
/// Condição SQL dos registros que ainda valem.
pub fn vivos(d: &Def, al: &str) -> Option<String> { (d["elastica"] == true && lista(d, "colunas").iter().any(|c| txt(c, "nome") == TTL)).then(|| format!("({al}.c_{TTL} IS NULL OR julianday('now') < julianday({al}.modificado) + {al}.c_{TTL} / 86400.0)")) }
/// Tira de vez o que passou do prazo.
pub fn expira(b: &Bd, d: &Def) -> Result<usize> { let Some(v) = vivos(d, "a") else { return Ok(0) }; let t = txt(d, "nome"); Ok(b.c.execute(&format!("DELETE FROM t_{t} WHERE id IN (SELECT a.id FROM t_{t} a WHERE NOT {v})"), [])?) }
/// Filtro e ordem que a tabela elástica não faz: colunas de tabelas relacionadas.
pub fn so_dela(d: &Def, a: &Value) -> Result<()> {
    if d["elastica"] != true { return Ok(()) }
    fn anda(d: &Def, f: &Value) -> Result<()> { for c in lista(f, "condicoes") { if c["relacionada"].is_object() { bail!("tabela elástica não filtra por tabela relacionada") } if c["condicoes"].is_array() { anda(d, c)?; continue } if txt(c, "tipo_valor") == "coluna" { bail!("tabela elástica não compara uma coluna com outra") } if let Some((p, r)) = txt(c, "coluna").split_once('.') { if !r.starts_with('$') && txt(coluna(d, p)?, "tipo") == "pesquisa" { bail!("tabela elástica não filtra por coluna de tabela relacionada") } } } Ok(()) }
    anda(d, &a["filtro"])?; for o in lista(a, "ordem") { if coluna(d, txt(o, "coluna")).is_ok_and(|c| txt(c, "tipo") == "pesquisa") { bail!("tabela elástica não ordena por coluna de pesquisa") } } Ok(())
}
/// Caminho dentro de uma coluna JSON: `extra.$.cor` ou `extra.$.itens[0].nome`.
pub fn caminho_json(p: &str) -> Result<String> { if !p.starts_with('$') || p.len() > 200 || !p.chars().all(|c| c.is_alphanumeric() || matches!(c, '$' | '.' | '_' | '[' | ']' | '-')) { bail!("caminho JSON inválido: {p}. Ex.: $.cor ou $.itens[0].nome") } Ok(p.to_owned()) }

/// Regras que valem ao criar ou alterar qualquer coluna, além das do tipo.
pub fn coluna_ok(b: &Bd, d: &Def, o: &mut Value, velha: Option<&Value>) -> Result<()> {
    let (tipo, esp) = (txt(o, "tipo").to_owned(), txt(o, "especie").to_owned()); let r = txt(o, "rotulo").to_owned();
    if esp == "json" && d["elastica"] != true { bail!("o formato JSON é só das tabelas elásticas") }
    if d["elastica"] == true { if matches!(&*tipo, "moeda" | "formula" | "acumulada" | "partes") || matches!(&*esp, "duracao" | "fuso" | "idioma") { bail!("tabela elástica não aceita coluna do tipo '{}'", if esp.is_empty() { &tipo } else { &esp }) } if tipo == "pesquisa" && txt(o, "ao_excluir") == "cascata" { bail!("tabela elástica não exclui em cascata") } if o["unica"] == true { bail!("tabela elástica não confere valor único; não há chave alternativa nela") } }
    if let Some(v) = velha { if tipo == "arquivo" { let k = |x: &Value| x["tamanho_max"].as_f64().unwrap_or(32_768.0); if k(v) != k(o) { bail!("o tamanho máximo de '{r}' não muda depois de criado") } } if !txt(v, "esquema").is_empty() { o["esquema"] = v["esquema"].clone() } }
    if velha.is_none() { o["esquema"] = json!(esquema(b, txt(o, "esquema"), &r, |e| lista(d, "colunas").iter().any(|c| fx::igual(txt(c, "esquema"), e)))?) }
    if tipo == "formula" { formula(b, d, o, velha)? } Ok(())
}
// ---------- nome de esquema ----------
/// Prefixo do fornecedor da solução preferida; sem ela, o do fornecedor padrão.
pub fn prefixo(b: &Bd) -> String {
    let c = Ctx { dir: b.dir.clone(), headless: true }; let l = solucoes::lista_solucoes(&c); let f = l.iter().find(|x| x["preferida"] == true).map(|x| txt(x, "fornecedor").to_owned()).unwrap_or_default();
    let fs = solucoes::fornecedores(&c, &json!({})).unwrap_or_default(); let v = fs.as_array().map(Vec::as_slice).unwrap_or(&[]); v.iter().find(|x| !f.is_empty() && (txt(x, "id") == f || txt(x, "unico") == f)).or(v.iter().find(|x| x["id"] == "padrao")).map(|x| txt(x, "prefixo").to_owned()).filter(|p| !p.is_empty()).unwrap_or_else(|| "so".into())
}
/// Nome de esquema `prefixo_Nome`, único. Vem do rótulo ou do que a pessoa escreveu; não muda depois.
pub fn esquema(b: &Bd, pedido: &str, rotulo: &str, tem: impl Fn(&str) -> bool) -> Result<String> {
    let p = prefixo(b); let miolo = pedido.trim().strip_prefix(&format!("{p}_")).unwrap_or(pedido.trim()); if !miolo.is_empty() && !miolo.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'_') { bail!("o nome de esquema aceita só letras sem acento, números e _") }
    let base = if miolo.is_empty() { slug(rotulo).split('_').map(|x| { let mut c = x.chars(); c.next().map(|a| a.to_ascii_uppercase().to_string() + c.as_str()).unwrap_or_default() }).collect::<String>() } else { miolo.to_owned() }; let base: String = base.chars().take(80).collect(); let e = format!("{p}_{base}");
    if !tem(&e) { return Ok(e) } if !miolo.is_empty() { bail!("já existe o nome de esquema '{e}'") } Ok((2..).map(|i| format!("{e}{i}")).find(|x| !tem(x)).unwrap_or(e))
}
// ---------- fórmulas ----------
/// Limites da fórmula e o tipo que ela devolve, que não muda depois de salvo.
fn formula(b: &Bd, d: &Def, o: &mut Value, velha: Option<&Value>) -> Result<()> {
    let f = txt(o, "formula").to_owned(); if f.chars().count() > 1000 { bail!("a fórmula aceita até 1.000 caracteres (tem {})", f.chars().count()) }
    let eu = txt(o, "nome").to_owned(); fn fundo(d: &Def, f: &str, eu: &str, n: usize) -> Result<usize> { if n > 10 { bail!("a fórmula depende de mais de 10 fórmulas encadeadas") } let mut ns = vec![]; fx::nomes(&fx::ler(f)?, &mut ns); let mut m = n; for k in ns { if k == eu { bail!("a fórmula dá a volta: depende dela mesma") } if let Some(c) = lista(d, "colunas").iter().find(|c| txt(c, "nome") == k && txt(c, "tipo") == "formula") { m = m.max(fundo(d, txt(c, "formula"), eu, n + 1)?) } } Ok(m) } fundo(d, &f, &eu, 1)?;
    let das = |v: &Value| { let n = v["casas"].as_u64().unwrap_or(2) as usize; format!("#,##0{}{}", if n > 0 { "." } else { "" }, "0".repeat(n)) }; if !o["casas"].is_null() && (txt(o, "formato").is_empty() || velha.is_some_and(|v| !v["casas"].is_null() && v["casas"] != o["casas"] && txt(o, "formato") == das(v))) { o["formato"] = json!(das(o)) }
    let t = devolve(b, d, &f); let q = txt(o, "retorno").to_owned(); let certo = |q: &str, t: &str| q == t || t == "decimal" && matches!(q, "inteiro" | "flutuante");
    if !q.is_empty() { if !["texto", "decimal", "inteiro", "flutuante", "logico", "datahora"].contains(&&*q) { bail!("o tipo devolvido é texto, decimal, inteiro, flutuante, logico ou datahora") } if let Some(t) = t { if !certo(&q, t) { bail!("a fórmula devolve {t}, não {q}") } } if q == "inteiro" && txt(o, "formato").is_empty() { o["formato"] = json!("#,##0") } }
    if let (Some(v), Some(t)) = (velha.map(|v| txt(v, "devolve")).filter(|v| !v.is_empty()), t) { if v != t { bail!("a fórmula de '{}' devolvia {v} e passaria a devolver {t}; o tipo não muda, crie outra coluna", txt(o, "rotulo")) } } if let Some(t) = t { o["devolve"] = json!(t) } Ok(())
}
/// Tipo devolvido, calculado com um registro de exemplo todo preenchido.
pub fn devolve(b: &Bd, d: &Def, f: &str) -> Option<&'static str> {
    fn exemplo(b: &Bd, d: &Def, n: u8) -> X { let mut v: fx::Rec = vec![(std::sync::Arc::from("_criado"), X::de(&json!(agora()), true)), (std::sync::Arc::from("_modificado"), X::de(&json!(agora()), true)), (std::sync::Arc::from("_id"), fx::t("1"))]; for c in lista(d, "colunas") { let x = match txt(c, "tipo") { "inteiro" | "decimal" | "moeda" | "percentual" | "acumulada" => fx::n(1.0), "logico" => fx::b(true), "data" | "datahora" => X::de(&json!(agora()), true), "pesquisa" if n < 2 => b.def(txt(c, "tabela")).map(|t| exemplo(b, &t, n + 1)).unwrap_or(fx::NADA), "formula" if n < 2 => match txt(c, "devolve") { "decimal" => fx::n(1.0), "logico" => fx::b(true), "datahora" => X::de(&json!(agora()), true), _ => fx::t("a") }, "arquivo" | "imagem" | "multipla" | "partes" => fx::NADA, _ => fx::t("a") }; v.push((std::sync::Arc::from(txt(c, "nome")), x)) } X::Rec(std::sync::Arc::new(v)) }
    let a = fx::ler(f).ok()?; let r = exemplo(b, d, 0); match fx::com_prazo(3, || fx::Ev { h: &mut fx::Campos(&r), esc: &mut vec![] }.ev(&a)).ok()? { X::V(v) => match v { V::Num(_) => Some("decimal"), V::Str(_) => Some("texto"), V::Bool(_) => Some("logico"), V::Date(_) => Some("datahora"), _ => None }, _ => None }
}
/// Número de fórmula fora de ±100 bilhões vira erro, como no cálculo do servidor.
pub fn faixa(v: Value) -> Value { if v.as_f64().is_some_and(|n| n.abs() > 1e11) { json!({"erro": "o resultado passa de ±100.000.000.000"}) } else { v } }

// ---------- versão e rastreio ----------
pub fn marca_versao(b: &Bd, t: &str, id: &str, n: i64, acao: &str) -> Result<()> { if acao == "excluir" { b.c.execute("DELETE FROM _versoes WHERE tabela = ? AND registro = ?", [t, id])?; } else { b.c.execute("INSERT INTO _versoes VALUES(?1, ?2, ?3) ON CONFLICT(tabela, registro) DO UPDATE SET n = ?3", params![t, id, n])?; } Ok(()) }
pub fn versao(b: &Bd, t: &str, id: &str) -> Result<i64> { Ok(b.c.query_row("SELECT n FROM _versoes WHERE tabela = ? AND registro = ?", [t, id], |r| r.get(0)).optional()?.unwrap_or(0)) }
/// Grava só se ninguém mexeu no registro desde a versão lida.
pub fn confere_versao(b: &Bd, d: &Def, a: &Value) -> Result<()> { if let (Some(v), Some(i)) = (a["versao"].as_i64(), a["id"].as_str().filter(|i| !i.is_empty())) { let n = versao(b, txt(d, "nome"), i)?; if n != v { bail!("o registro mudou depois que você abriu (versão {v}, agora {n}); recarregue antes de salvar") } } Ok(()) }
/// O que mudou numa tabela desde a última marca. Sem marca, devolve tudo.
pub fn mudancas(c: &Ctx, a: &Value) -> Result<Value> {
    let b = Bd::abrir(c)?; let d = tab(&b, a)?; let t = txt(&d, "nome"); if d["rastreio"] != true { bail!("ligue 'Rastrear mudanças' nas propriedades da tabela") }
    let fim: i64 = b.c.query_row("SELECT COALESCE(MAX(id), 0) FROM _eventos", [], |r| r.get(0))?; let m = a["marca"].as_i64().or_else(|| a["marca"].as_str().and_then(|s| s.parse().ok())); let n = a["n"].as_u64().unwrap_or(1000).clamp(1, 5000);
    let limpa = |l: Vec<Map<String, Value>>| -> Vec<Value> { l.into_iter().map(|mut r| { if let Some(cs) = a["colunas"].as_array().filter(|c| !c.is_empty()) { r.retain(|k, _| k.starts_with('_') || cs.iter().any(|c| c == k)) } Value::Object(r) }).collect() };
    let Some(m) = m else { let de = a["de"].as_u64().unwrap_or(0); let r = b.consultar(&d, &json!({"inativos": true, "n": n, "de": de}))?; let ate = de as usize + r.linhas.len(); return Ok(json!({"completo": true, "marca": fim, "alterados": limpa(r.linhas), "excluidos": [], "mais": ate < r.total, "de": ate})) };
    let ini: i64 = b.c.query_row("SELECT COALESCE(MIN(id), 0) FROM _eventos", [], |r| r.get(0))?; if m > fim || m < 0 { bail!("marca desconhecida: {m}") } if ini > m + 1 { bail!("a marca é antiga demais; comece de novo sem marca") }
    let mut q = b.c.prepare("SELECT registro, acao, id FROM _eventos WHERE tabela = ? AND id > ? ORDER BY id")?; let ev = q.query_map(params![t, m], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?, r.get::<_, i64>(2)?)))?.collect::<rusqlite::Result<Vec<_>>>()?;
    let (mut ordem, mut fora, mut marca, mut mais) = (vec![], vec![], fim, false); for (i, ac, id) in ev { if !ordem.contains(&i) && !fora.contains(&i) && ordem.len() + fora.len() >= n as usize { marca = id - 1; mais = true; break } if ac == "excluir" { ordem.retain(|x| *x != i); if !fora.contains(&i) { fora.push(i) } } else { fora.retain(|x| *x != i); if !ordem.contains(&i) { ordem.push(i) } } }
    let l = if ordem.is_empty() { vec![] } else { b.consultar(&d, &json!({"ids": ordem, "inativos": true, "n": n}))?.linhas }; Ok(json!({"completo": false, "marca": marca, "alterados": limpa(l), "excluidos": fora, "mais": mais}))
}
// ---------- exibições do sistema ----------
fn aceita(uso: &str, c: &Value) -> bool { match uso { "busca" => matches!(txt(c, "tipo"), "texto" | "email" | "telefone" | "url" | "autonumeracao" | "longo" | "pesquisa") && c["pesquisavel"] != false, _ => !matches!(txt(c, "tipo"), "arquivo" | "imagem") } }
/// Colunas de uma exibição do sistema. Enquanto ninguém mexe, saem da própria tabela.
pub fn vista(d: &Def, uso: &str) -> Value {
    let v = &d["vistas_sistema"][uso]; let tem = |l: &[Value]| -> Vec<Value> { l.iter().filter(|c| c.as_str().is_some_and(|n| n.starts_with('_') || coluna(d, n.split('.').next().unwrap_or("")).is_ok())).cloned().collect() };
    let da_padrao: Vec<Value> = lista(d, "exibicoes").iter().find(|e| e["padrao"] == true).map(|e| lista(e, "colunas").iter().map(|c| c["nome"].clone()).collect()).unwrap_or_default(); let mut cs = tem(lista(v, "colunas")); if cs.is_empty() { cs = tem(&da_padrao); if uso == "pesquisa" { cs = vec![d["principal"].clone()] } if uso == "associada" { cs.truncate(4) } }
    let mut o = json!({"uso": uso, "nome": SISTEMA.iter().find(|s| s.0 == uso).map(|s| s.1), "colunas": cs, "ordem": v["ordem"].as_array().cloned().unwrap_or_default()}); if uso == "busca" { let p = tem(lista(v, "procurar")); o["procurar"] = if p.is_empty() { json!(lista(d, "colunas").iter().filter(|c| aceita("busca", c)).map(|c| c["nome"].clone()).collect::<Vec<_>>()) } else { json!(p) } } o
}
pub fn vistas(d: &Def) -> Value { json!(SISTEMA.iter().map(|s| vista(d, s.0)).collect::<Vec<_>>()) }
pub fn vista_salvar(c: &Ctx, a: &Value) -> Result<Value> {
    let b = Bd::abrir(c)?; b.tudo(|b| { let mut d = tab(b, a)?; let u = s(a, "uso")?.to_owned(); if !SISTEMA.iter().any(|x| x.0 == u) { bail!("uso é busca, avancada, associada ou pesquisa") } let mut x = d["vistas_sistema"][&u].as_object().cloned().unwrap_or_default();
        for k in ["colunas", "procurar"] { let Some(l) = a[k].as_array() else { continue }; if k == "procurar" && u != "busca" { bail!("só a busca rápida escolhe onde procurar") } let mut o: Vec<Value> = vec![]; for n in l { let n = n.as_str().or(n["nome"].as_str()).unwrap_or(""); let k2 = caminho(b, &d, n)?; if k == "procurar" && (n.contains('.') || !aceita("busca", &k2)) { bail!("não dá para procurar em '{}'", txt(&k2, "rotulo")) } if !o.contains(&json!(n)) { o.push(json!(n)) } } if o.is_empty() { bail!("escolha ao menos uma coluna") } if k == "procurar" && o.len() > 25 { bail!("escolha até 25 colunas para procurar") } x.insert(k.into(), json!(o)); }
        if a["ordem"].is_array() { b.consultar(&d, &json!({"ordem": a["ordem"], "n": 1}))?; x.insert("ordem".into(), a["ordem"].clone()); } if !d["vistas_sistema"].is_object() { d["vistas_sistema"] = json!({}) } d["vistas_sistema"][&u] = json!(x); b.grava_def(&d)?; Ok(vista(&d, &u)) })
}
/// Acrescenta colunas a vários formulários e exibições de uma vez, sem repetir.
pub fn incluir(c: &Ctx, a: &Value) -> Result<Value> {
    let b = Bd::abrir(c)?; b.tudo(|b| { let mut d = tab(b, a)?; let cs: Vec<String> = lista(a, "colunas").iter().map(|x| Ok(txt(coluna(&d, x.as_str().unwrap_or(""))?, "nome").to_owned())).collect::<Result<_>>()?; if cs.is_empty() { bail!("escolha as colunas") }
        let (fs, es) = (lista(a, "formularios").to_vec(), lista(a, "exibicoes").to_vec()); if fs.is_empty() && es.is_empty() { bail!("escolha ao menos um formulário ou uma exibição") } for f in &fs { if !lista(&d, "formularios").iter().any(|x| x["id"] == *f) { bail!("formulário não encontrado: {f}") } } let (mut nf, mut ne) = (0, 0);
        for f in arr(&mut d, "formularios").iter_mut().filter(|f| fs.contains(&f["id"])) { let ja = f.to_string(); for n in &cs { if ja.contains(&format!("\"nome\":{}", json!(n))) { continue } let Some(z) = f["abas"].get_mut(0).and_then(|x| x["secoes"].as_array_mut()).and_then(|s| s.last_mut()) else { bail!("o formulário '{}' não tem seção", txt(f, "nome")) }; arr(z, "campos").push(json!({"nome": n})); nf += 1 } }
        for e in &es { if let Some(u) = e.as_str().filter(|e| SISTEMA.iter().any(|s| s.0 == *e)) { let mut v = vista(&d, u); let l = arr(&mut v, "colunas"); for n in &cs { if !l.contains(&json!(n)) { l.push(json!(n)); ne += 1 } } if !d["vistas_sistema"].is_object() { d["vistas_sistema"] = json!({}) } let mut x = d["vistas_sistema"][u].as_object().cloned().unwrap_or_default(); x.insert("colunas".into(), v["colunas"].clone()); d["vistas_sistema"][u] = json!(x); continue }
            let x = arr(&mut d, "exibicoes").iter_mut().find(|x| x["id"] == *e).ok_or_else(|| anyhow!("exibição não encontrada: {e}"))?; let l = arr(x, "colunas"); for n in &cs { if !l.iter().any(|k| txt(k, "nome") == n) { let i = l.iter().position(|k| txt(k, "nome").starts_with('_')).unwrap_or(l.len()); l.insert(i, json!({"nome": n})); ne += 1 } } }
        b.grava_def(&d)?; Ok(json!({"em_formularios": nf, "em_exibicoes": ne})) })
}
/// Limites das chaves alternativas: 10 por tabela, 16 colunas e 900 bytes.
pub fn chave_ok(d: &Def, cs: &[String]) -> Result<()> {
    recusa(d, "chave alternativa")?; if lista(d, "chaves").len() >= 10 { bail!("cada tabela aceita até 10 chaves alternativas") } if cs.len() > 16 { bail!("a chave aceita até 16 colunas") }
    let mut t = 0; for c in cs { let c = coluna(d, c)?; t += match txt(c, "tipo") { "texto" | "email" | "telefone" | "url" | "autonumeracao" => 2 * c["tamanho"].as_u64().unwrap_or(100).min(450), "pesquisa" | "referencia" => 16, "escolha" | "logico" => 4, _ => 9 } } if t > 900 { bail!("as colunas da chave somam {t} bytes; o limite é 900. Diminua o máximo de caracteres delas") } Ok(())
}
// ---------- imagens ----------
/// Imagem recebida → JPEG de até 1920 pontos no lado maior e a miniatura quadrada de 144.
pub fn imagem(b: &[u8]) -> Result<(Vec<u8>, Vec<u8>)> {
    use image::{codecs::jpeg::JpegEncoder, imageops::FilterType::Triangle, DynamicImage, ImageReader, Rgb, RgbImage}; let mut r = ImageReader::new(std::io::Cursor::new(b)).with_guessed_format()?; let mut l = image::Limits::default(); l.max_image_width = Some(20_000); l.max_image_height = Some(20_000); l.max_alloc = Some(512 << 20); r.limits(l); let i = r.decode().map_err(|e| anyhow!("não consegui ler a imagem: {e}"))?;
    // sem transparência no JPEG: fundo branco
    let i = if i.color().has_alpha() { let a = i.to_rgba8(); let mut o = RgbImage::new(a.width(), a.height()); for (x, y, p) in a.enumerate_pixels() { let k = p[3] as u32; let m = |c: u8| ((c as u32 * k + 255 * (255 - k)) / 255) as u8; o.put_pixel(x, y, Rgb([m(p[0]), m(p[1]), m(p[2])])) } DynamicImage::ImageRgb8(o) } else { DynamicImage::ImageRgb8(i.to_rgb8()) };
    let g = if i.width().max(i.height()) > 1920 { i.resize(1920, 1920, Triangle) } else { i.clone() }; let m = if i.width().min(i.height()) > 144 { i.resize_to_fill(144, 144, Triangle) } else { let l = i.width().min(i.height()); i.crop_imm((i.width() - l) / 2, (i.height() - l) / 2, l, l) };
    let jpg = |i: &DynamicImage, q: u8| -> Result<Vec<u8>> { let mut o = vec![]; i.write_with_encoder(JpegEncoder::new_with_quality(&mut o, q))?; Ok(o) }; Ok((jpg(&g, 88)?, jpg(&m, 80)?))
}
