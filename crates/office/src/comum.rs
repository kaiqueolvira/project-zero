//! Peças comuns aos apps do grupo office: biblioteca de arquivos, zip/XML, fontes e PDF.
use anyhow::{anyhow, bail, Result};
use base64::{engine::general_purpose::STANDARD as B64, Engine};
use serde_json::{json, Value};
use so_core::{cmd, s, safe_name, save, Cmd, Ctx};
use std::{borrow::Cow, collections::{BTreeMap, HashMap}, io::{Read, Write}, path::{Path, PathBuf}, sync::{Arc, Mutex, OnceLock}};

/// `<app>/_c/x` serve `ui/comum/x`; o resto sai de `ui/<app>/`.
pub fn assets(p: &str) -> Option<Cow<'static, [u8]>> {
    if let Some((_, r)) = p.split_once("/_c/") { return crate::Ui::get(&format!("comum/{r}")).map(|f| f.data) }
    crate::Ui::get(p).map(|f| f.data)
}

// ---------- biblioteca de arquivos ----------
/// Formato nativo de um app: lê bytes para o modelo JSON e grava o modelo em bytes.
pub struct Tipo { pub ext: &'static str, pub ler: fn(&[u8]) -> Result<Value>, pub gravar: fn(&Value) -> Result<Vec<u8>> }

/// Pasta dos arquivos: a escolhida nas opções do app (chave `pasta`) ou a biblioteca.
pub fn pasta(c: &Ctx) -> PathBuf {
    let app = c.dir.file_name().map(|x| x.to_string_lossy().into_owned()).unwrap_or_default();
    let v: Option<Value> = c.dir.parent().and_then(|d| std::fs::read(d.join(".config.json")).ok()).and_then(|b| serde_json::from_slice(&b).ok());
    v.and_then(|v| v["apps"][&app]["pasta"].as_str().map(PathBuf::from)).filter(|p| p.is_absolute() && p.is_dir()).unwrap_or_else(|| c.dir.clone())
}
/// Nome simples = arquivo da biblioteca do app; caminho absoluto = arquivo em qualquer pasta.
pub fn resolver(c: &Ctx, nome: &str, ext: &str) -> Result<PathBuf> {
    let p = Path::new(nome);
    if p.is_absolute() {
        if !p.extension().is_some_and(|e| e.eq_ignore_ascii_case(ext)) { bail!("o caminho precisa terminar em .{ext}: {nome}") }
        return Ok(p.into());
    }
    let n = nome.trim();
    let n = if n.to_lowercase().ends_with(&format!(".{ext}")) { &n[..n.len() - ext.len() - 1] } else { n };
    Ok(pasta(c).join(format!("{}.{ext}", safe_name(n)?)))
}
pub fn versao(p: &Path) -> String {
    std::fs::metadata(p).and_then(|m| m.modified()).ok().and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map(|d| d.as_nanos().to_string()).unwrap_or_default()
}
pub fn titulo(p: &Path) -> String { p.file_stem().unwrap_or_default().to_string_lossy().into_owned() }
/// Como a tela deve chamar o arquivo depois: nome simples se estiver na biblioteca, senão o caminho.
pub fn chave(c: &Ctx, p: &Path) -> String { if p.parent() == Some(pasta(c).as_path()) { titulo(p) } else { p.to_string_lossy().into_owned() } }
pub fn ler_arquivo(p: &Path) -> Result<Vec<u8>> {
    let m = std::fs::metadata(p).map_err(|_| anyhow!("arquivo não encontrado: {}", p.display()))?;
    if m.len() > 300 << 20 { bail!("arquivo maior que 300 MB") }
    Ok(std::fs::read(p)?)
}
pub fn livre(c: &Ctx, base: &str, ext: &str) -> Result<String> {
    if !resolver(c, base, ext)?.exists() { return Ok(base.into()) }
    for i in 2..9999 { let n = format!("{base} {i}"); if !resolver(c, &n, ext)?.exists() { return Ok(n) } }
    bail!("sem nome livre")
}
pub fn listar(c: &Ctx, ext: &str) -> Result<Value> {
    let mut v: Vec<(String, u64, u64)> = std::fs::read_dir(pasta(c))?.flatten().filter_map(|e| {
        let p = e.path(); let m = e.metadata().ok()?;
        (p.extension()?.eq_ignore_ascii_case(ext) && m.is_file()).then(|| (titulo(&p), m.len(), m.modified().ok().and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map(|d| d.as_secs()).unwrap_or(0)))
    }).filter(|x| !x.0.starts_with('~')).collect();
    v.sort_by(|a, b| b.2.cmp(&a.2).then(a.0.cmp(&b.0)));
    Ok(json!({"pasta": pasta(c).to_string_lossy(), "arquivos": v.iter().map(|x| json!({"nome":x.0,"bytes":x.1,"modificado":x.2})).collect::<Vec<_>>()}))
}
pub fn renomear(c: &Ctx, ext: &str, a: &Value) -> Result<Value> {
    let (de, para) = (resolver(c, s(a, "nome")?, ext)?, resolver(c, s(a, "novo")?, ext)?);
    if !de.exists() { bail!("arquivo não encontrado: {}", titulo(&de)) }
    if para.exists() { bail!("já existe um arquivo chamado {}", titulo(&para)) }
    std::fs::rename(&de, &para)?; Ok(json!({"nome": chave(c, &para)}))
}
pub fn excluir(c: &Ctx, ext: &str, a: &Value) -> Result<Value> {
    let p = resolver(c, safe_name(s(a, "nome")?)?, ext)?;
    if !p.exists() { bail!("arquivo não encontrado: {}", titulo(&p)) }
    let l = c.dir.join(".lixeira"); std::fs::create_dir_all(&l)?;
    let d = l.join(format!("{}-{}.{ext}", chrono::Local::now().format("%Y%m%d-%H%M%S%3f"), titulo(&p)));
    std::fs::rename(&p, &d)?; Ok(json!({"ok":true,"lixeira":d.to_string_lossy()}))
}
pub fn abrir(t: &Tipo, c: &Ctx, a: &Value) -> Result<Value> {
    let p = resolver(c, s(a, "nome")?, t.ext)?;
    let d = ler_arquivo(&p)?; let cif = crate::cena::senha::cifrado(&d); let d = if cif { let se = a["senha"].as_str().unwrap_or(""); if se.is_empty() { bail!("SENHA: {} tem senha de abertura", titulo(&p)) } crate::cena::senha::destranca(&d, se)? } else { d };
    let m = (t.ler)(&d).map_err(|e| anyhow!("não consegui ler {}: {e:#}", titulo(&p)))?;
    Ok(json!({"nome": chave(c, &p), "titulo": titulo(&p), "versao": versao(&p), "modelo": m, "perdas": perdas(&d), "cifrado": cif}))
}
/// O que existe no arquivo e os apps não sabem manter: some na próxima gravação.
pub fn perdas(d: &[u8]) -> Vec<String> {
    let Ok(p) = abrir_zip(d) else { return vec![] }; let mut o: Vec<&str> = vec![]; let mut tem = |x: bool, m: &'static str| if x && !o.contains(&m) { o.push(m) };
    let nome = |f: &dyn Fn(&str) -> bool| p.keys().any(|k| f(k)); let txt = |pre: &str| -> String { p.iter().filter(|(k, _)| k.starts_with(pre) && k.ends_with(".xml")).map(|(_, v)| String::from_utf8_lossy(v)).collect() };
    tem(nome(&|k| k.ends_with("vbaProject.bin")), "macros"); tem(nome(&|k| k.contains("/embeddings/") && !k.ends_with(".xlsx")), "objetos incorporados de outros programas"); tem(nome(&|k| k.starts_with("_xmlsignatures/")), "assinatura digital"); tem(nome(&|k| k.contains("/diagrams/")), "SmartArt editável"); tem(nome(&|k| k.contains("/ink/")), "tinta");
    if p.contains_key("word/document.xml") { let t = txt("word/document"); tem(t.matches("<w:sectPr").count() > 1, "seções com configuração de página própria"); tem(t.split("<w:cols").skip(1).any(|c| c.split('>').next().is_some_and(|c| c.contains("w:num=") && !c.contains("w:num=\"1\""))), "colunas"); tem(t.contains("txbxContent"), "caixas de texto"); tem(t.contains("<wps:wsp") && !t.contains("txbxContent") || t.contains("<v:shape "), "formas"); tem(t.contains("<c:chart") || t.contains("/chart\""), "gráficos"); tem(t.contains("<w:sdt>") && t.contains("<w14:checkbox") || t.contains("<w:dropDownList") || t.contains("<w:date "), "controles de formulário"); tem(nome(&|k| k.starts_with("word/glossary/")), "blocos de construção") }
    if p.contains_key("ppt/presentation.xml") { tem(nome(&|k| k.starts_with("ppt/comments/modern")), "comentários em conversa"); tem(txt("ppt/charts/chart").contains("3DChart>"), "gráficos 3D"); tem(txt("ppt/presentation").contains("<p:custShow "), "apresentações personalizadas"); tem(nome(&|k| k.ends_with(".glb") || k.contains("model3d")), "modelos 3D") }
    if p.contains_key("xl/workbook.xml") && !p.contains_key("customXml/superoffice.xml") { let f = txt("xl/worksheets/sheet"); tem(nome(&|k| k.starts_with("xl/slicers/") || k.starts_with("xl/timelines/")), "segmentação de dados"); tem(txt("xl/sharedStrings").contains("<r>"), "formatação de parte do texto da célula"); tem(nome(&|k| k.starts_with("xl/externalLinks/")), "vínculos com outras pastas"); tem(nome(&|k| k.starts_with("xl/threadedComments/")), "comentários em conversa"); tem(f.contains("t=\"dataTable\""), "tabelas de dados"); tem(txt("xl/drawings/drawing").contains("<xdr:grpSp>"), "formas agrupadas"); tem(txt("xl/charts/chart").contains("3DChart>") || nome(&|k| k.starts_with("xl/charts/chartEx")), "gráficos 3D ou especiais"); tem(nome(&|k| k == "xl/connections.xml" || k.starts_with("customXml/item") && f.contains("queryTable")), "conexões de dados") }
    o.into_iter().map(String::from).collect()
}
/// Grava por cima de um documento. Se o que está no disco tem algo que o app não mantém, guarda antes uma cópia do original.
/// Uma gravação por vez no mesmo arquivo, também entre programas diferentes desta máquina. Solta sozinha ao sair de cena.
pub fn trava(p: &Path) -> Result<std::fs::File> {
    use std::hash::{Hash, Hasher};
    let mut h = std::hash::DefaultHasher::new(); std::fs::canonicalize(p).unwrap_or_else(|_| p.to_path_buf()).to_string_lossy().to_lowercase().hash(&mut h);
    let d = std::env::temp_dir().join("superoffice-travas"); std::fs::create_dir_all(&d)?;
    let f = std::fs::File::create(d.join(format!("{:016x}", h.finish())))?; f.lock()?; Ok(f)
}
pub fn grava_doc(c: &Ctx, p: &Path, d: &[u8]) -> Result<()> {
    if p.exists() { let v = ler_arquivo(p)?; if !perdas(&v).is_empty() { let g = c.dir.join(".originais"); std::fs::create_dir_all(&g)?; let e = p.extension().unwrap_or_default().to_string_lossy(); save(&g.join(format!("{} {}.{e}", titulo(p), chrono::Local::now().format("%Y-%m-%d %H%M%S"))), &v)? } } save(p, d)
}
/// `versao` = a que a tela abriu. Se o arquivo mudou por fora, recusa (a tela pergunta) a menos que venha `forcar`.
pub fn salvar(t: &Tipo, c: &Ctx, a: &Value) -> Result<Value> {
    let p = resolver(c, s(a, "nome")?, t.ext)?;
    // Confere antes de montar o arquivo (recusa rápida) e de novo já com a trava: sem ela, duas janelas gravando juntas passavam as duas pela conferência e uma apagava a outra.
    let confere = || -> Result<()> {
        if let Some(v) = a["versao"].as_str() { if a["forcar"] != true && p.exists() && versao(&p) != v { bail!("CONFLITO: o arquivo foi alterado fora desta janela") } }
        if a["novo"] == true && p.exists() { bail!("já existe um arquivo chamado {}", titulo(&p)) }
        Ok(())
    };
    confere()?;
    let mut novo = (t.gravar)(&a["modelo"])?; if let Some(x) = a["senha"].as_str().filter(|x| !x.is_empty()) { novo = crate::cena::senha::tranca(&novo, x)? } let _trava = trava(&p)?; confere()?; if a["backup"] == true && p.exists() { save(&p.with_file_name(format!("Backup de {}.bak", titulo(&p))), &ler_arquivo(&p)?)?; }
    grava_doc(c, &p, &novo)?;
    Ok(json!({"nome": chave(c, &p), "titulo": titulo(&p), "versao": versao(&p)}))
}
pub fn duplicar(c: &Ctx, ext: &str, a: &Value) -> Result<Value> {
    let p = resolver(c, s(a, "nome")?, ext)?; let n = livre(c, &format!("{} - cópia", titulo(&p)), ext)?;
    save(&resolver(c, &n, ext)?, &ler_arquivo(&p)?)?; Ok(json!({"nome": n}))
}
/// Carrega, altera e grava: base das ferramentas de edição do MCP.
pub fn editar(t: &Tipo, c: &Ctx, a: &Value, f: impl FnOnce(&mut Value) -> Result<Value>) -> Result<Value> {
    let p = resolver(c, s(a, "nome")?, t.ext)?; let _trava = trava(&p)?;
    let mut m = (t.ler)(&ler_arquivo(&p)?)?; let r = f(&mut m)?; grava_doc(c, &p, &(t.gravar)(&m)?)?; Ok(r)
}
pub const NOME: &str = "Nome do arquivo na biblioteca do app (sem extensão) ou caminho absoluto";
/// Comandos de arquivo iguais em todos os apps de documento.
#[macro_export]
macro_rules! cmds_arquivo { ($t:expr) => {{
    use $crate::comum as k; use serde_json::json; use so_core::cmd;
    vec![
        $crate::janelas::comando(),
        cmd("listar", "Lista os arquivos da biblioteca, do mais recente para o mais antigo", json!({}), &[], false, |c, _| k::listar(c, $t.ext)),
        cmd("abrir", "Abre um arquivo e devolve o modelo completo em JSON", json!({"nome":{"type":"string","description":k::NOME},"senha":{"type":"string","description":"senha de abertura, se o arquivo for cifrado"}}), &["nome"], false, |c, a| k::abrir(&$t, c, a)),
        cmd("salvar", "Grava o modelo completo (o mesmo formato devolvido por abrir)", json!({"nome":{"type":"string","description":k::NOME},"modelo":{"type":"object"},"versao":{"type":"string","description":"versão recebida ao abrir; se o arquivo mudou depois, a gravação é recusada"},"forcar":{"type":"boolean"},"backup":{"type":"boolean","description":"antes de gravar, guarda a versão atual em \"Backup de <nome>.bak\""},"novo":{"type":"boolean","description":"recusa se já existir"},"senha":{"type":"string","description":"cifra o arquivo com esta senha de abertura"}}), &["nome","modelo"], true, |c, a| k::salvar(&$t, c, a)),
        cmd("versao", "Versão atual do arquivo no disco (muda a cada gravação)", json!({"nome":{"type":"string"}}), &["nome"], false, |c, a| Ok(json!({"versao":k::versao(&k::resolver(c, so_core::s(a, "nome")?, $t.ext)?)}))),
        cmd("renomear", "Renomeia um arquivo", json!({"nome":{"type":"string"},"novo":{"type":"string"}}), &["nome","novo"], true, |c, a| k::renomear(c, $t.ext, a)),
        cmd("duplicar", "Faz uma cópia do arquivo", json!({"nome":{"type":"string"}}), &["nome"], true, |c, a| k::duplicar(c, $t.ext, a)),
        cmd("excluir", "Move o arquivo para a .lixeira da biblioteca", json!({"nome":{"type":"string"}}), &["nome"], true, |c, a| k::excluir(c, $t.ext, a)),
    ]
}}; }
/// Comando de IA local: aplica uma instrução a um texto.
pub fn cmd_ia(sistema: &'static str) -> Cmd {
    let _ = sistema;
    cmd("ia", "Pede algo à IA local (Ollama) sobre um texto: resumir, reescrever, traduzir, criar", json!({"instrucao":{"type":"string"},"texto":{"type":"string"}}), &["instrucao"], false, |c, a| {
        let t = a["texto"].as_str().unwrap_or("");
        let corte: String = t.chars().take(24000).collect();
        let r = c.ai("Você ajuda em um programa de escritório. Responda em português do Brasil, só com o resultado pedido, sem comentários.", &if corte.is_empty() { s(a, "instrucao")?.to_owned() } else { format!("{}\n\nTexto:\n{corte}", s(a, "instrucao")?) })?;
        Ok(json!({"texto": r.trim(), "cortado": corte.len() < t.len()}))
    })
}
/// Entrega bytes: grava em `caminho` (MCP) ou devolve em base64 (tela).
pub fn entregar(a: &Value, ext: &str, dados: Vec<u8>) -> Result<Value> {
    if let Some(p) = a["caminho"].as_str() {
        let p = Path::new(p);
        if !p.is_absolute() || !p.extension().is_some_and(|e| e.eq_ignore_ascii_case(ext)) { bail!("'caminho' precisa ser absoluto e terminar em .{ext}") }
        if p.exists() && a["substituir"] != true { bail!("já existe: {} (use substituir=true)", p.display()) }
        save(p, &dados)?; return Ok(json!({"caminho": p.to_string_lossy(), "bytes": dados.len()}));
    }
    Ok(json!({"ext": ext, "dados": B64.encode(dados)}))
}
/// Arquivo que a tela mandou (nome + dados em base64) ou que está no disco (caminho).
pub fn dados_de(a: &Value) -> Result<(String, Vec<u8>)> { if let Some(p) = a["caminho"].as_str() { let q = Path::new(p); if !q.is_absolute() { bail!("'caminho' precisa ser absoluto") } Ok((p.into(), ler_arquivo(q)?)) } else { Ok((so_core::s(a, "nome")?.into(), de_b64(so_core::s(a, "dados")?)?)) } }
pub fn de_b64(t: &str) -> Result<Vec<u8>> { B64.decode(t.trim()).map_err(|e| anyhow!("base64 inválido: {e}")) }
pub fn para_b64(d: &[u8]) -> String { B64.encode(d) }
/// data:image/png;base64,... -> (extensão, bytes)
pub fn data_uri(u: &str) -> Option<(&'static str, Vec<u8>)> {
    let (h, d) = u.strip_prefix("data:")?.split_once(',')?;
    if !h.ends_with(";base64") { return None }
    let e = match h.split(';').next()? { "image/png" => "png", "image/jpeg" | "image/jpg" => "jpeg", "image/gif" => "gif", "image/bmp" => "bmp", "image/webp" => "webp", "image/svg+xml" => "svg", _ => return None };
    Some((e, B64.decode(d).ok()?))
}
pub fn para_uri(nome: &str, d: &[u8]) -> Option<String> {
    let m = match nome.rsplit('.').next()?.to_lowercase().as_str() { "png" => "png", "jpg" | "jpeg" => "jpeg", "gif" => "gif", "bmp" => "bmp", "webp" => "webp", "svg" => "svg+xml", e if crate::cena::foto::EXTS.contains(&e) => return crate::cena::foto::para_png(e, d).ok().map(|p| format!("data:image/png;base64,{}", B64.encode(p))), _ => return None };
    Some(format!("data:image/{m};base64,{}", B64.encode(d)))
}
/// Imagem do disco como data URI (ferramentas MCP que inserem imagem).
pub fn imagem_de(caminho: &str) -> Result<(String, f64, f64)> {
    let u = if caminho.starts_with("data:") { caminho.to_owned() } else { para_uri(caminho, &ler_arquivo(Path::new(caminho))?).ok_or_else(|| anyhow!("imagem não suportada: {caminho}"))? };
    let (w, h) = medida_img(&u).ok_or_else(|| anyhow!("imagem inválida"))?; Ok((u, w, h))
}
pub fn medida_img(u: &str) -> Option<(f64, f64)> {
    let (e, d) = data_uri(u)?;
    if e == "svg" { let t = arvore(std::str::from_utf8(&d).ok()?).ok()?; return Some((t.size().width() as f64, t.size().height() as f64)) }
    if e == "webp" { return Some((400., 300.)) }
    image::ImageReader::new(std::io::Cursor::new(d)).with_guessed_format().ok()?.into_dimensions().ok().map(|(w, h)| (w as f64, h as f64))
}

// ---------- zip e XML ----------
pub type Partes = BTreeMap<String, Vec<u8>>;
pub fn abrir_zip(d: &[u8]) -> Result<Partes> {
    let mut z = zip::ZipArchive::new(std::io::Cursor::new(d)).map_err(|_| anyhow!("não é um arquivo Office (zip) válido"))?;
    let (mut m, mut total) = (Partes::new(), 0u64);
    for i in 0..z.len() {
        let mut f = z.by_index(i)?; if f.is_dir() { continue }
        let mut b = Vec::new(); (&mut f).take(400 << 20).read_to_end(&mut b)?; total += b.len() as u64;
        if total > 600 << 20 { bail!("conteúdo grande demais") }
        m.insert(f.name().replace('\\', "/").trim_start_matches('/').to_owned(), b);
    }
    Ok(m)
}
pub fn fechar_zip(partes: &[(String, Vec<u8>)]) -> Result<Vec<u8>> {
    let mut z = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    let o = zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);
    for (n, d) in partes { z.start_file(n.as_str(), if n == "mimetype" { o.compression_method(zip::CompressionMethod::Stored) } else { o })?; z.write_all(d)?; }
    Ok(z.finish()?.into_inner())
}
pub fn texto_de<'a>(p: &'a Partes, n: &str) -> Option<&'a str> { p.get(n).and_then(|b| std::str::from_utf8(b).ok()).map(|t| t.trim_start_matches('\u{feff}')) }
pub type No<'a, 'b> = roxmltree::Node<'a, 'b>;
pub fn xml(t: &str) -> Result<roxmltree::Document<'_>> { Ok(roxmltree::Document::parse(t)?) }
pub fn filho<'a, 'b>(n: No<'a, 'b>, nome: &str) -> Option<No<'a, 'b>> { n.children().find(|c| c.is_element() && c.tag_name().name() == nome) }
pub fn filhos<'a, 'b: 'a>(n: No<'a, 'b>, nome: &'a str) -> impl Iterator<Item = No<'a, 'b>> + 'a { n.children().filter(move |c| c.is_element() && c.tag_name().name() == nome) }
pub fn desc<'a, 'b>(n: No<'a, 'b>, nome: &str) -> Option<No<'a, 'b>> { n.descendants().find(|c| c.is_element() && c.tag_name().name() == nome) }
/// Atributo pelo nome local, ignorando o prefixo.
pub fn at<'a>(n: No<'a, '_>, k: &str) -> Option<&'a str> { n.attributes().find(|x| x.name() == k).map(|x| x.value()) }
pub fn atn(n: No, k: &str) -> Option<f64> { at(n, k)?.parse().ok() }
/// rId -> (alvo normalizado dentro do pacote, tipo, externo)
pub fn rels(p: &Partes, parte: &str) -> HashMap<String, (String, String, bool)> {
    let (dir, nome) = parte.rsplit_once('/').unwrap_or(("", parte));
    let Some(t) = texto_de(p, &format!("{dir}{}_rels/{nome}.rels", if dir.is_empty() { "" } else { "/" })) else { return HashMap::new() };
    let Ok(d) = xml(t) else { return HashMap::new() };
    d.root_element().children().filter(|c| c.is_element()).filter_map(|r| {
        let ext = at(r, "TargetMode") == Some("External"); let alvo = at(r, "Target")?;
        let alvo = if ext { alvo.to_owned() } else if let Some(a) = alvo.strip_prefix('/') { a.to_owned() } else {
            let mut v: Vec<&str> = dir.split('/').filter(|x| !x.is_empty()).collect();
            for x in alvo.split('/') { match x { ".." => { v.pop(); } "." | "" => {} x => v.push(x) } } v.join("/") };
        Some((at(r, "Id")?.to_owned(), (alvo, at(r, "Type")?.rsplit('/').next()?.to_owned(), ext)))
    }).collect()
}
pub fn esc(t: &str) -> String {
    let mut o = String::with_capacity(t.len() + 8);
    for c in t.chars() { match c { '&' => o.push_str("&amp;"), '<' => o.push_str("&lt;"), '>' => o.push_str("&gt;"), '"' => o.push_str("&quot;"), '\u{0}'..='\u{8}' | '\u{b}' | '\u{c}' | '\u{e}'..='\u{1f}' | '\u{fffe}' | '\u{ffff}' => {} c => o.push(c) } }
    o
}
pub const CAB: &str = "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n";

// ---------- valores ----------
pub fn n(v: &Value, k: &str) -> Option<f64> { v[k].as_f64().or_else(|| v[k].as_str()?.parse().ok()) }
pub fn t<'a>(v: &'a Value, k: &str) -> &'a str { v[k].as_str().unwrap_or("") }
pub fn b(v: &Value, k: &str) -> bool { v[k] == true }
pub fn lista(v: &Value) -> &[Value] { v.as_array().map(Vec::as_slice).unwrap_or(&[]) }
/// "#1a2b3c" -> "1A2B3C" (ou None se não for cor).
pub fn cor6(c: &str) -> Option<String> {
    let c = c.strip_prefix('#')?; if !c.chars().all(|x| x.is_ascii_hexdigit()) { return None }
    match c.len() { 6 | 8 => Some(c[..6].to_uppercase()), 3 => Some(c.chars().flat_map(|x| [x, x]).collect::<String>().to_uppercase()), _ => None }
}

// ---------- fontes, SVG, PNG e PDF ----------
pub fn fontes() -> Arc<usvg::fontdb::Database> {
    banco().lock().unwrap_or_else(|e| e.into_inner()).clone()
}
/// Fonte que veio dentro de um arquivo aberto.
pub struct FonteArq { pub nome: String, pub neg: bool, pub ita: bool, pub d: Vec<u8> }
static EXTRAS: Mutex<Vec<FonteArq>> = Mutex::new(vec![]);
static N_EXTRAS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
fn n_extras() -> usize { N_EXTRAS.load(std::sync::atomic::Ordering::Acquire) }
/// Usa as fontes de um arquivo aberto enquanto o app estiver ligado; nada é instalado no computador. Fonte que já existe aqui fica como está.
pub fn soma_fontes(v: Vec<FonteArq>) {
    let mut ex = EXTRAS.lock().unwrap_or_else(|e| e.into_inner());
    for f in v {
        if f.nome.is_empty() || f.nome.len() > 100 || f.d.len() > 40 << 20 || ex.iter().map(|x| x.d.len()).sum::<usize>() + f.d.len() > 200 << 20 { continue }
        if ex.iter().any(|x| x.nome.eq_ignore_ascii_case(&f.nome) && x.neg == f.neg && x.ita == f.ita) || !ex.iter().any(|x| x.nome.eq_ignore_ascii_case(&f.nome)) && tem_fonte(&f.nome) { continue }
        if ttf_parser::Face::parse(&f.d, 0).is_err() { continue }
        let mut g = banco().lock().unwrap_or_else(|e| e.into_inner()); let mut d = (**g).clone(); d.load_font_data(f.d.clone()); *g = Arc::new(d); drop(g); ex.push(f); N_EXTRAS.store(ex.len(), std::sync::atomic::Ordering::Release);
    }
}
/// As que a tela ainda não tem, para ela desenhar com a mesma letra.
pub fn fontes_arq(tem: usize) -> Value { let ex = EXTRAS.lock().unwrap_or_else(|e| e.into_inner()); Value::Array(ex.iter().skip(tem).map(|f| serde_json::json!({"nome":f.nome,"neg":f.neg,"ita":f.ita,"dados":para_b64(&f.d)})).collect()) }
fn banco() -> &'static Mutex<Arc<usvg::fontdb::Database>> {
    static F: OnceLock<Mutex<Arc<usvg::fontdb::Database>>> = OnceLock::new();
    F.get_or_init(|| { let mut d = usvg::fontdb::Database::new(); d.load_system_fonts(); d.set_sans_serif_family("Segoe UI"); d.set_serif_family("Times New Roman"); d.set_monospace_family("Consolas"); Mutex::new(Arc::new(d)) })
}
pub fn familias() -> Vec<String> {
    let mut v: Vec<String> = fontes().faces().filter_map(|f| f.families.first().map(|x| x.0.clone())).filter(|x| !x.starts_with('@')).collect(); v.sort_by_key(|x| x.to_lowercase()); v.dedup(); v
}
/// A fonte está instalada? Aceita o nome com o peso junto ("Segoe UI Semibold"), que a lista guarda só pela família.
pub fn tem_fonte(nome: &str) -> bool { let v = familias(); let ha = |f: &str| v.iter().any(|x| x.eq_ignore_ascii_case(f)); if ha(nome) { return true } let l = nome.to_lowercase(); [" semibold", " semilight", " light", " black", " medium", " thin", " extrabold", " extralight", " condensed", " narrow"].iter().any(|s| l.strip_suffix(s).is_some_and(ha)) }
pub struct Fonte { avancos: Mutex<HashMap<char, f32>>, id: Option<usvg::fontdb::ID>, pub sobe: f32, pub desce: f32, /** Altura das maiúsculas. */ pub maiusc: f32 }
pub fn fonte(familia: &str, neg: bool, ita: bool) -> Arc<Fonte> {
    type Cache = Mutex<HashMap<(String, bool, bool), Arc<Fonte>>>;
    static C: OnceLock<Cache> = OnceLock::new();
    let k = (format!("{}#{}", familia.to_lowercase(), n_extras()), neg, ita); let m = C.get_or_init(Default::default);
    if let Some(f) = m.lock().unwrap_or_else(|e| e.into_inner()).get(&k) { return f.clone() }
    let db = fontes();
    let id = acha_face(&db, &[familia], if neg { 700 } else { 400 }, ita);
    let (sobe, desce, maiusc) = id.and_then(|i| db.with_face_data(i, |d, x| { let f = ttf_parser::Face::parse(d, x).ok()?; let u = f.units_per_em() as f32;
        let (mut a, mut b) = (f.ascender() as f32 / u, -f.descender() as f32 / u);
        if let Some(o) = f.tables().os2 { a = o.windows_ascender() as f32 / u; b = (o.windows_descender() as f32).abs() / u; }
        Some((a, b, f.capital_height().filter(|c| *c > 0).map_or(0.65, |c| c as f32 / u))) }).flatten()).unwrap_or((0.95, 0.25, 0.65));
    let f = Arc::new(Fonte { avancos: Default::default(), id, sobe, desce, maiusc });
    m.lock().unwrap_or_else(|e| e.into_inner()).insert(k, f.clone()); f
}
impl Fonte {
    /// Largura do texto na mesma unidade de `tam`.
    pub fn largura(&self, t: &str, tam: f32) -> f32 {
        let mut c = self.avancos.lock().unwrap_or_else(|e| e.into_inner());
        if t.chars().any(|x| !c.contains_key(&x)) {
            let novos: Vec<(char, f32)> = self.id.and_then(|i| fontes().with_face_data(i, |d, x| { let f = ttf_parser::Face::parse(d, x).ok()?; let u = f.units_per_em() as f32;
                Some(t.chars().map(|ch| (ch, f.glyph_index(ch).and_then(|g| f.glyph_hor_advance(g)).map(|a| a as f32 / u).unwrap_or(0.6))).collect()) }).flatten()).unwrap_or_else(|| t.chars().map(|x| (x, 0.55)).collect());
            c.extend(novos);
        }
        t.chars().map(|x| c[&x]).sum::<f32>() * tam
    }
}
/// "Calibri Light" fica no banco como família Calibri com peso 300. Devolve a família base e o peso.
fn base_peso(f: &str) -> (String, Option<u16>) {
    let l = f.to_lowercase(); for (s, p) in [(" semilight", 350), (" extralight", 200), (" light", 300), (" semibold", 600), (" demibold", 600), (" black", 900), (" medium", 500), (" thin", 100)] { if let Some(b) = l.strip_suffix(s) { return (b.into(), Some(p)) } } (l, None)
}
/// Acha a face: família exata, depois família base com o peso do nome, depois Segoe UI.
pub fn acha_face(db: &usvg::fontdb::Database, fams: &[&str], peso: u16, ita: bool) -> Option<usvg::fontdb::ID> {
    use usvg::fontdb::{Family, Query, Style, Weight}; let style = if ita { Style::Italic } else { Style::Normal };
    let q = |f: &str, p: u16| db.query(&Query { families: &[Family::Name(f)], weight: Weight(p), style, ..Default::default() });
    for f in fams { if let Some(i) = q(f, peso) { return Some(i) } let (b, p) = base_peso(f); if let Some(p) = p { let nome = db.faces().flat_map(|x| x.families.iter()).find(|x| x.0.to_lowercase() == b).map(|x| x.0.clone()); if let Some(i) = nome.and_then(|n| q(&n, if peso >= 700 { 700 } else { p })) { return Some(i) } } }
    q("Segoe UI", peso)
}
/// Só as fontes que o desenho usa, já em memória: o banco completo reabre o arquivo da fonte a cada trecho de texto
/// (com antivírus, um PDF de 4 páginas passava de 50 s) e varre centenas de fontes quando falta um glifo.
fn fontes_de(svg: &str) -> Arc<usvg::fontdb::Database> {
    use usvg::fontdb::{Database, Source};
    if svg.chars().any(|c| ('\u{2E80}'..'\u{D7FF}').contains(&c)) { return fontes() }
    let mut fs: Vec<String> = svg.split("font-family=\"").skip(1).filter_map(|x| x.split('"').next()).flat_map(|x| x.split(',')).map(|x| x.trim().trim_matches('\'').to_lowercase()).collect();
    fs.extend(fs.iter().map(|f| base_peso(f).0).collect::<Vec<_>>()); fs.extend(["segoe ui", "segoe ui symbol", "cambria math"].map(String::from)); fs.push(format!("#{}", n_extras())); fs.sort(); fs.dedup();
    static C: OnceLock<Mutex<HashMap<Vec<String>, Arc<Database>>>> = OnceLock::new(); static D: OnceLock<Mutex<HashMap<PathBuf, Arc<Vec<u8>>>>> = OnceLock::new();
    let m = C.get_or_init(Default::default); if let Some(d) = m.lock().unwrap_or_else(|e| e.into_inner()).get(&fs) { return d.clone() }
    let todas = fontes(); let mut d = Database::new(); let mut vistos = std::collections::HashSet::new();
    for f in todas.faces().filter(|f| f.families.iter().any(|x| fs.binary_search(&x.0.to_lowercase()).is_ok())) {
        match &f.source {
            Source::File(p) | Source::SharedFile(p, _) => if vistos.insert(p.clone()) {
                let mut c = D.get_or_init(Default::default).lock().unwrap_or_else(|e| e.into_inner());
                let b = match c.get(p) { Some(b) => b.clone(), None => { let Ok(b) = std::fs::read(p) else { continue }; let b = Arc::new(b); c.insert(p.clone(), b.clone()); b } };
                d.load_font_source(Source::Binary(b));
            },
            s => { d.load_font_source(s.clone()); }
        }
    }
    d.set_sans_serif_family("Segoe UI"); d.set_serif_family("Times New Roman"); d.set_monospace_family("Consolas");
    let d = Arc::new(d); m.lock().unwrap_or_else(|e| e.into_inner()).insert(fs, d.clone()); d
}
pub fn arvore(svg: &str) -> Result<usvg::Tree> {
    let o = usvg::Options { fontdb: fontes_de(svg), font_family: "Segoe UI".into(), font_resolver: usvg::FontResolver { select_font: Box::new(|f, db| { let fams: Vec<String> = f.families().iter().map(|x| match x { usvg::FontFamily::Named(n) => n.clone(), usvg::FontFamily::Monospace => "Consolas".into(), usvg::FontFamily::Serif => "Times New Roman".into(), _ => "Segoe UI".into() }).collect(); acha_face(db, &fams.iter().map(String::as_str).collect::<Vec<_>>(), f.weight(), f.style() != usvg::FontStyle::Normal) }), select_fallback: usvg::FontResolver::default_fallback_selector() }, ..Default::default() };
    // Nunca segue href para arquivo do disco: só data URI.
    let o = usvg::Options { image_href_resolver: usvg::ImageHrefResolver { resolve_data: usvg::ImageHrefResolver::default_data_resolver(), resolve_string: Box::new(|_, _| None) }, ..o };
    usvg::Tree::from_str(svg, &o).map_err(|e| anyhow!("SVG inválido: {e}"))
}
pub fn png(svg: &str, escala: f32) -> Result<Vec<u8>> {
    let t = arvore(svg)?; let (w, h) = ((t.size().width() * escala).ceil() as u32, (t.size().height() * escala).ceil() as u32);
    if w as u64 * h as u64 > 120_000_000 { bail!("imagem grande demais") }
    let mut p = resvg::tiny_skia::Pixmap::new(w.max(1), h.max(1)).ok_or_else(|| anyhow!("tamanho inválido"))?;
    resvg::render(&t, resvg::tiny_skia::Transform::from_scale(escala, escala), &mut p.as_mut()); Ok(p.encode_png()?)
}
pub fn jpeg(svg: &str, escala: f32) -> Result<Vec<u8>> {
    let i = image::load_from_memory(&png(svg, escala)?)?.to_rgba8(); let mut f = image::RgbImage::from_pixel(i.width(), i.height(), image::Rgb([255; 3]));
    for (x, y, p) in i.enumerate_pixels() { let a = p[3] as u32; let q = f.get_pixel_mut(x, y); for k in 0..3 { q[k] = ((p[k] as u32 * a + 255 * (255 - a)) / 255) as u8 } }
    let mut o = std::io::Cursor::new(Vec::new()); f.write_to(&mut o, image::ImageFormat::Jpeg)?; Ok(o.into_inner())
}
/// Uma página de PDF: SVG com o tamanho em pontos e links (x, y, l, a, destino). Destino "#n" = página n (começa em 0).
#[derive(Default)]
pub struct Pagina { pub svg: String, pub links: Vec<(f32, f32, f32, f32, String)> }
/// marcadores: (nível, título, página)
pub fn pdf(paginas: &[Pagina], titulo: &str, marcadores: &[(usize, String, usize)]) -> Result<Vec<u8>> { pdf_com(paginas, titulo, marcadores, &Value::Null) }
/// Igual a `pdf`, levando autor, assunto e palavras-chave das propriedades do arquivo.
pub fn pdf_com(paginas: &[Pagina], titulo: &str, marcadores: &[(usize, String, usize)], props: &Value) -> Result<Vec<u8>> {
    use pdf_writer::{Content, Finish, Name, Pdf, Rect, Ref, Str, TextStr};
    if paginas.is_empty() { bail!("nada para exportar") }
    let mut prox = 1i32; let mut novo = || { prox += 1; Ref::new(prox - 1) };
    let (cat, arv, info, bm) = (novo(), novo(), novo(), novo());
    let ids: Vec<Ref> = paginas.iter().map(|_| novo()).collect();
    let mids: Vec<Ref> = marcadores.iter().map(|_| novo()).collect();
    let mut p = Pdf::new();
    { let mut c = p.catalog(cat); c.pages(arv); if !marcadores.is_empty() { c.outlines(bm); } c.lang(TextStr("pt-BR")); }
    p.pages(arv).kids(ids.iter().copied()).count(ids.len() as i32);
    { let mut i = p.document_info(info); i.title(TextStr(titulo)).producer(TextStr("SuperOffice")); let q = |k: &str| props[k].as_str().filter(|x| !x.is_empty()); if let Some(x) = q("autor") { i.author(TextStr(x)); } if let Some(x) = q("assunto") { i.subject(TextStr(x)); } if let Some(x) = q("palavras").or(q("chaves")) { i.keywords(TextStr(x)); } }
    let arvs: Vec<usvg::Tree> = paginas.iter().map(|g| arvore(&g.svg)).collect::<Result<_>>()?;
    if !marcadores.is_empty() {
        let pai = |i: usize| (0..i).rev().find(|&j| marcadores[j].0 < marcadores[i].0);
        let topo: Vec<usize> = (0..marcadores.len()).filter(|&i| pai(i).is_none()).collect();
        p.outline(bm).first(mids[topo[0]]).last(mids[topo[topo.len() - 1]]).count(topo.len() as i32);
        for i in 0..marcadores.len() {
            let irm: Vec<usize> = (0..marcadores.len()).filter(|&j| pai(j) == pai(i)).collect(); let k = irm.iter().position(|&j| j == i).unwrap_or(0);
            let fi: Vec<usize> = (0..marcadores.len()).filter(|&j| pai(j) == Some(i)).collect();
            let mut o = p.outline_item(mids[i]); o.title(TextStr(&marcadores[i].1)).parent(pai(i).map(|j| mids[j]).unwrap_or(bm));
            if k > 0 { o.prev(mids[irm[k - 1]]); } if k + 1 < irm.len() { o.next(mids[irm[k + 1]]); }
            if let (Some(a), Some(b)) = (fi.first(), fi.last()) { o.first(mids[*a]).last(mids[*b]).count(-(fi.len() as i32)); }
            o.dest().page(ids[marcadores[i].2.min(ids.len() - 1)]).fit();
        }
    }
    for (i, g) in paginas.iter().enumerate() {
        let (w, h) = (arvs[i].size().width(), arvs[i].size().height());
        let (ch, x) = svg2pdf::to_chunk(&arvs[i], svg2pdf::ConversionOptions::default()).map_err(|e| anyhow!("PDF: {e}"))?;
        let mut mapa = HashMap::new(); let ch = ch.renumber(|r| *mapa.entry(r).or_insert_with(&mut novo)); let x = mapa[&x];
        let cont = novo(); let an: Vec<Ref> = g.links.iter().map(|_| novo()).collect();
        { let mut pg = p.page(ids[i]); pg.media_box(Rect::new(0., 0., w, h)).parent(arv).contents(cont); pg.annotations(an.iter().copied()); let mut r = pg.resources(); r.x_objects().pair(Name(b"S"), x); r.finish(); }
        let mut c = Content::new(); c.transform([w, 0., 0., h, 0., 0.]).x_object(Name(b"S")); p.stream(cont, &c.finish());
        for (r, (lx, ly, lw, la, d)) in an.iter().zip(&g.links) {
            let mut a = p.annotation(*r); a.subtype(pdf_writer::types::AnnotationType::Link).rect(Rect::new(*lx, h - ly - la, lx + lw, h - ly)).border(0., 0., 0., None);
            let mut ac = a.action();
            if let Some(k) = d.strip_prefix('#') { ac.action_type(pdf_writer::types::ActionType::GoTo).destination().page(ids[k.parse::<usize>().unwrap_or(0).min(ids.len() - 1)]).fit(); }
            else { ac.action_type(pdf_writer::types::ActionType::Uri).uri(Str(d.as_bytes())); }
        }
        p.extend(&ch);
    }
    Ok(p.finish())
}
pub fn agora() -> String { chrono::Local::now().format("%Y-%m-%dT%H:%M:%S").to_string() }
/// Arquivo da fonte (dados, índice da face) que `fonte` usa para a família e o estilo pedidos.
pub fn fonte_bytes(familia: &str, neg: bool, ita: bool) -> Option<Arc<(Vec<u8>, u32)>> {
    type Cache = Mutex<HashMap<(String, bool, bool), Option<Arc<(Vec<u8>, u32)>>>>; static C: OnceLock<Cache> = OnceLock::new(); let k = (format!("{}#{}", familia.to_lowercase(), n_extras()), neg, ita); let m = C.get_or_init(Default::default); if let Some(f) = m.lock().unwrap_or_else(|e| e.into_inner()).get(&k) { return f.clone() }
    let r = fonte(familia, neg, ita).id.and_then(|i| fontes().with_face_data(i, |d, x| Arc::new((d.to_vec(), x)))); m.lock().unwrap_or_else(|e| e.into_inner()).insert(k, r.clone()); r
}

#[cfg(test)]
mod testes {
    use super::*;
    fn ler(b: &[u8]) -> Result<Value> { Ok(serde_json::from_slice(b)?) }
    // Lento de propósito: as janelas chegam juntas à hora de gravar.
    fn gravar(m: &Value) -> Result<Vec<u8>> { std::thread::sleep(std::time::Duration::from_millis(60)); Ok(serde_json::to_vec(m)?) }
    #[test]
    fn gravacoes_juntas_nao_se_apagam() {
        let dir = std::env::temp_dir().join(format!("so-trava-{}", std::process::id())); std::fs::create_dir_all(&dir).unwrap();
        let t = Tipo { ext: "txt", ler, gravar }; let caminho = dir.join("Junto.txt"); std::fs::write(&caminho, "{}").unwrap();
        for volta in 0..5 {
            let v = versao(&caminho);
            let r: Vec<_> = std::thread::scope(|e| (0..4).map(|i| { let (t, dir, v, nome) = (&t, &dir, &v, caminho.to_string_lossy().into_owned()); e.spawn(move || salvar(t, &Ctx { dir: dir.clone(), headless: true }, &json!({"nome": nome, "versao": v, "modelo": {"de": i}})).map(|_| i).map_err(|e| e.to_string())) }).collect::<Vec<_>>().into_iter().map(|h| h.join().unwrap()).collect());
            let certas: Vec<_> = r.iter().flatten().collect();
            assert_eq!(certas.len(), 1, "volta {volta}: só uma grava, as outras juntam antes: {r:?}");
            assert!(r.iter().filter_map(|x| x.as_ref().err()).all(|e| e.contains("CONFLITO")), "{r:?}");
            assert_eq!(ler(&std::fs::read(&caminho).unwrap()).unwrap()["de"], json!(certas[0]));
        }
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
