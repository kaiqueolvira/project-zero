//! Base comum: servidor local, janela, MCP e IA local. Tudo em 127.0.0.1.
use anyhow::{anyhow, bail, Result};
use serde_json::{json, Value};
use std::{borrow::Cow, io::{BufRead, Read, Write}, cell::RefCell, collections::HashMap, path::{Path, PathBuf}, sync::{mpsc, Arc, Mutex, OnceLock}, time::Duration};

#[derive(rust_embed::RustEmbed)]
#[folder = "ui/"]
struct Shared;

pub type Run = fn(&Ctx, &Value) -> Result<Value>;
pub type Assets = fn(&str) -> Option<Cow<'static, [u8]>>;

/// Contexto de cada chamada. `dir` é a pasta de dados do app.
pub struct Ctx {
    pub dir: PathBuf,
    /// true em teste e no MCP: nunca abra janela, diálogo nativo ou programa externo.
    pub headless: bool,
}
impl Ctx {
    /// Texto da IA local, nunca vazio. Se a tela chamou com `so.callIA`, os pedaços aparecem lá na hora e o Parar funciona.
    pub fn ai(&self, system: &str, prompt: &str) -> Result<String> { self.ai_com(system, prompt, &[]) }
    /// Igual, com imagens (bytes de PNG ou JPEG). O modelo escolhido precisa entender imagem.
    pub fn ai_com(&self, system: &str, prompt: &str, imagens: &[&[u8]]) -> Result<String> {
        pedir_ia(self.dir.file_name().and_then(|n| n.to_str()).unwrap_or(""), system, prompt, imagens)
    }
}

/// Um comando serve ao mesmo tempo a interface (POST /api/app/cmd) e o MCP (ferramenta app_cmd).
pub struct Cmd { pub name: &'static str, pub desc: &'static str, pub schema: Value, pub mutates: bool, pub run: Run }
pub struct App { pub id: &'static str, pub name: &'static str, pub desc: &'static str, pub color: &'static str, pub icon: &'static str, pub assets: Assets, pub cmds: Vec<Cmd> }

/// `props` é o objeto "properties" do JSON Schema.
pub fn cmd(name: &'static str, desc: &'static str, props: Value, required: &[&str], mutates: bool, run: Run) -> Cmd {
    Cmd { name, desc, schema: json!({"type":"object","properties":props,"required":required}), mutates, run }
}
pub fn s<'a>(v: &'a Value, k: &str) -> Result<&'a str> { v[k].as_str().ok_or_else(|| anyhow!("faltou o texto '{k}'")) }

/// Grava por arquivo temporário + rename, para não corromper se cair no meio.
pub fn save(path: &std::path::Path, data: &[u8]) -> Result<()> {
    if let Some(p) = path.parent() { std::fs::create_dir_all(p)?; }
    let mut t = path.as_os_str().to_owned();
    t.push(format!(".{}.tmp", nanos()));
    std::fs::write(&t, data)?;
    std::fs::rename(&t, path)?;
    Ok(())
}
/// Nome vindo de fora virando nome de arquivo: recusa caminho.
pub fn safe_name(n: &str) -> Result<&str> {
    if n.trim().is_empty() || n.starts_with('.') || n.contains(['/', '\\', ':', '*', '?', '"', '<', '>', '|', '\0']) { bail!("nome inválido: {n}") }
    Ok(n)
}
fn nanos() -> u128 { std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0) }

pub fn ai(system: &str, prompt: &str) -> Result<String> { pedir_ia("", system, prompt, &[]) }

static HOST: OnceLock<Arc<Host>> = OnceLock::new();
/// Pedidos de IA em andamento: texto até agora e se a pessoa mandou parar.
static TAREFAS: Mutex<Option<HashMap<String, (String, bool)>>> = Mutex::new(None);
thread_local! { static TAREFA: RefCell<Option<String>> = const { RefCell::new(None) }; }
fn tarefas<T>(f: impl FnOnce(&mut HashMap<String, (String, bool)>) -> T) -> T {
    f(TAREFAS.lock().unwrap_or_else(|e| e.into_inner()).get_or_insert_with(HashMap::new))
}
/// Quem roda o comando em outra thread leva a tarefa junto: `let t = tarefa_atual();` antes e `com_tarefa(t, || ...)` dentro.
pub fn tarefa_atual() -> Option<String> { TAREFA.with(|t| t.borrow().clone()) }
pub fn com_tarefa<T>(t: Option<String>, f: impl FnOnce() -> T) -> T {
    struct Volta(Option<String>);
    impl Drop for Volta { fn drop(&mut self) { TAREFA.with(|t| *t.borrow_mut() = self.0.take()) } }
    let _v = Volta(TAREFA.with(|x| x.replace(t)));
    f()
}

/// Usa um comando de outro app do pacote (mesmas validações da tela e do MCP), em vez de mexer nos arquivos dele.
pub fn outro_app(app: &str, comando: &str, args: &Value) -> Result<Value> {
    Ok(HOST.get().ok_or_else(|| anyhow!("pacote não iniciado"))?.call(app, comando, args)?.0)
}

/// Sempre nesta máquina; só a porta muda (SO_OLLAMA_PORTA), para teste.
fn ollama(rota: &str) -> String { format!("http://127.0.0.1:{}/api/{rota}", std::env::var("SO_OLLAMA_PORTA").ok().and_then(|p| p.parse::<u16>().ok()).unwrap_or(11434)) }
fn modelo_ia(app: &str) -> String {
    let c = HOST.get().map(|h| h.config()).unwrap_or_default();
    std::env::var("SO_AI_MODEL").ok().filter(|m| !m.is_empty()).or_else(|| [&c["ia"]["por_app"][app], &c["ia"]["modelo"]].into_iter().filter_map(Value::as_str).find(|s| !s.is_empty()).map(str::to_owned))
        .unwrap_or_else(|| "qwen3.5:4b".into())
}
fn pedir_ia(app: &str, system: &str, prompt: &str, imagens: &[&[u8]]) -> Result<String> {
    use base64::Engine;
    let model = modelo_ia(app);
    let mut u = json!({"role":"user","content":prompt});
    if !imagens.is_empty() { u["images"] = imagens.iter().map(|i| base64::engine::general_purpose::STANDARD.encode(i)).collect() }
    let mut body = json!({"model":model,"stream":true,"keep_alive":"2m","messages":[{"role":"system","content":system},u]});
    if model.starts_with("qwen") { body["think"] = json!(false) }
    for _ in 0..2 {
        let (texto, parou) = uma_resposta(&body, &model)?;
        if !texto.trim().is_empty() { return Ok(texto) }
        if parou { bail!("pedido interrompido") }
    }
    bail!("a IA local respondeu vazio duas vezes; tente de novo ou escolha outro modelo ({model})")
}
/// Lê em outra thread para o Parar valer mesmo antes do primeiro pedaço; largar `rx` fecha a conexão e o Ollama para.
fn uma_resposta(body: &Value, model: &str) -> Result<(String, bool)> {
    let (tx, rx) = mpsc::channel::<Result<Option<String>, String>>();
    let (b, model, tarefa) = (body.clone(), model.to_owned(), tarefa_atual());
    std::thread::spawn(move || {
        let r = match ureq::post(&ollama("chat")).send_json(&b) {
            Ok(r) => r, Err(e) => { let _ = tx.send(Err(format!("IA local indisponível (Ollama aberto? modelo {model} baixado?): {e}"))); return }
        };
        for l in std::io::BufReader::new(r.into_body().into_reader()).lines() {
            let v: Value = match l.map_err(|e| e.to_string()).and_then(|l| serde_json::from_str(&l).map_err(|e| e.to_string())) { Ok(v) => v, Err(e) => { let _ = tx.send(Err(format!("a IA local parou no meio: {e}"))); return } };
            if let Some(e) = v["error"].as_str() { let _ = tx.send(Err(format!("IA local: {e}"))); return }
            if tx.send(Ok(Some(v["message"]["content"].as_str().unwrap_or("").to_owned()))).is_err() { return }
            if v["done"] == true { let _ = tx.send(Ok(None)); return }
        }
    });
    let mut texto = String::new();
    loop {
        match rx.recv_timeout(Duration::from_millis(100)) {
            Ok(Ok(Some(p))) => texto += &p,
            Ok(Ok(None)) => return Ok((texto, false)),
            Ok(Err(e)) => bail!(e),
            Err(mpsc::RecvTimeoutError::Timeout) => {}
            Err(mpsc::RecvTimeoutError::Disconnected) => bail!("a IA local fechou a conexão no meio da resposta"),
        }
        if let Some(t) = &tarefa {
            if tarefas(|m| m.get_mut(t).map(|x| { x.0.clone_from(&texto); x.1 })).unwrap_or(false) { return Ok((texto, true)) }
        }
    }
}

/// Trava entre processos (tela e MCP gravam ao mesmo tempo).
fn travado<T>(p: &Path, f: impl FnOnce() -> Result<T>) -> Result<T> {
    if let Some(d) = p.parent() { std::fs::create_dir_all(d)?; }
    let l = std::fs::File::options().create(true).truncate(false).write(true).open(p)?;
    l.lock()?;
    let r = f();
    let _ = l.unlock();
    r
}
fn mescla(a: &mut Value, b: &Value) {
    match (a, b) {
        (Value::Object(a), Value::Object(b)) => for (k, v) in b { if v.is_null() { a.remove(k); } else { mescla(a.entry(k.clone()).or_insert(Value::Null), v) } },
        (a, b) => *a = b.clone(),
    }
}
/// Que app abre cada tipo de arquivo.
pub fn app_do_arquivo(caminho: &Path) -> Option<&'static str> {
    Some(match caminho.extension()?.to_str()?.to_ascii_lowercase().as_str() {
        "docx" | "txt" | "md" | "html" | "htm" | "rtf" => "texto", "xlsx" | "csv" | "tsv" => "planilha", "pptx" => "slides",
        "sqlite" | "db" => "banco", "vsdx" => "diagramas", "eml" | "ics" | "vcf" => "agenda",
        "png" | "jpg" | "jpeg" | "webp" | "bmp" | "gif" | "svg" => "estudio", "mp4" | "webm" | "mp3" | "wav" | "m4a" | "ogg" => "midia",
        _ => return None,
    })
}

struct Host { apps: Vec<App>, data: PathBuf, headless: bool, token: String, abrir: Option<String> }
impl Host {
    fn config(&self) -> Value { std::fs::read(self.data.join(".config.json")).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_else(|| json!({})) }
    fn rev(&self, app: &str) -> String { std::fs::read_to_string(self.data.join(app).join(".rev")).unwrap_or_default() }
    /// Outra janela do pacote. Sem tela (teste e MCP) só registra em `.janelas.log`.
    fn nova_janela(&self, app: &str, mut args: Vec<String>) -> Result<Value> {
        args.insert(0, app.to_owned());
        if self.headless {
            let mut f = std::fs::File::options().create(true).append(true).open(self.data.join(".janelas.log"))?;
            writeln!(f, "{}", json!(args))?;
            return Ok(json!({"app":app,"so_registrado":true}));
        }
        if !self.apps.iter().any(|a| a.id == app) { bail!("o app '{app}' não está neste programa") }
        std::process::Command::new(std::env::current_exe()?).args(&args).arg("--data").arg(&self.data).spawn()?;
        Ok(json!({"app":app}))
    }
    /// Serviços do pacote para a tela: POST /api/_host/<nome>
    fn servico(&self, nome: &str, a: &Value) -> Result<Value> {
        Ok(match nome {
            "config_ler" => self.config(),
            // Mescla o objeto recebido; null apaga a chave.
            "config_gravar" => travado(&self.data.join(".config.lock"), || {
                if !a.is_object() { bail!("esperava um objeto") }
                let mut c = self.config(); mescla(&mut c, a); save(&self.data.join(".config.json"), &serde_json::to_vec_pretty(&c)?)?; Ok(c)
            })?,
            "ia_modelos" => {
                let v: Value = ureq::get(&ollama("tags")).call().map_err(|e| anyhow!("Ollama não respondeu: {e}"))?.body_mut().read_json()?;
                json!({"atual":modelo_ia(a["app"].as_str().unwrap_or("")),"modelos":v["models"].as_array().into_iter().flatten().map(|m| json!({"nome":m["name"],"imagem":m["capabilities"].as_array().is_some_and(|c| c.iter().any(|x| x == "vision"))})).collect::<Vec<_>>()})
            }
            "ia_texto" => json!({"texto":tarefas(|m| m.get(a["tarefa"].as_str().unwrap_or("")).map(|x| x.0.clone()))}),
            "ia_parar" => json!({"ok":tarefas(|m| m.get_mut(a["tarefa"].as_str().unwrap_or("")).map(|x| x.1 = true)).is_some()}),
            "abrir" => {
                let c = Path::new(s(a, "caminho")?);
                if !c.is_absolute() || !c.is_file() { bail!("arquivo não encontrado: {}", c.display()) }
                let app = app_do_arquivo(c).ok_or_else(|| anyhow!("nenhum app do pacote abre este tipo de arquivo"))?;
                self.nova_janela(app, vec!["--abrir".into(), c.display().to_string()])?
            }
            "link" => {
                let u = s(a, "url")?;
                let ok = ["https://", "http://", "mailto:"].iter().any(|p| u.to_ascii_lowercase().starts_with(p)) && !u.chars().any(|c| c.is_control() || c.is_whitespace() || c == '"');
                if !ok { bail!("só abro links http, https e mailto") }
                if self.headless { return self.nova_janela("link", vec![u.to_owned()]) }
                std::process::Command::new("rundll32.exe").args(["url.dll,FileProtocolHandler", u]).spawn()?;
                json!({"ok":true})
            }
            "janela" => {
                let mut v = vec![];
                if let Some(h) = a["hash"].as_str() { v.extend(["--hash".into(), h.trim_start_matches('#').to_owned()]) }
                if let (Some(l), Some(h)) = (a["largura"].as_u64(), a["altura"].as_u64()) { v.extend(["--tam".into(), format!("{}x{}", l.clamp(200, 8000), h.clamp(150, 8000))]) }
                if let Some(l) = a["lado"].as_str() { if !matches!(l, "esquerda" | "direita") { bail!("lado é 'esquerda' ou 'direita'") } v.extend(["--lado".into(), l.into()]) }
                if a["topo"] == true { v.push("--topo".into()) }
                self.nova_janela(s(a, "app")?, v)?
            }
            _ => bail!("serviço desconhecido: {nome}"),
        })
    }
    /// Resultado, versão antes e versão depois (iguais quando só leu).
    fn call(&self, app: &str, name: &str, args: &Value) -> Result<(Value, String, String)> {
        let a = self.apps.iter().find(|a| a.id == app).ok_or_else(|| anyhow!("app desconhecido: {app}"))?;
        let c = a.cmds.iter().find(|c| c.name == name).ok_or_else(|| anyhow!("comando desconhecido: {name}"))?;
        for k in c.schema["required"].as_array().into_iter().flatten().filter_map(Value::as_str) {
            if args.get(k).is_none() { bail!("faltou o argumento '{k}'") }
        }
        let ctx = Ctx { dir: self.data.join(app), headless: self.headless };
        std::fs::create_dir_all(&ctx.dir)?;
        let lida = self.rev(app);
        let r = std::panic::catch_unwind(|| (c.run)(&ctx, args)).map_err(|_| anyhow!("erro interno em {name}"))??;
        if !c.mutates { return Ok((r, lida.clone(), lida)) }
        travado(&ctx.dir.join(".rev.lock"), || {
            let antes = self.rev(app);
            let nova = nanos().max(antes.trim().parse::<u128>().unwrap_or(0) + 1).to_string();
            save(&ctx.dir.join(".rev"), nova.as_bytes())?;
            Ok((r, antes, nova))
        })
    }
    fn page(&self, app: &str, html: &[u8]) -> Vec<u8> {
        let info = json!({"token":self.token,"app":app,"headless":self.headless,"abrir":self.abrir,"config":self.config(),
            "apps":self.apps.iter().map(|a| json!({"id":a.id,"name":a.name,"desc":a.desc,"color":a.color,"icon":a.icon,"img":Shared::get(&format!("shared/apps/{}-256.png", a.id)).is_some()})).collect::<Vec<_>>()});
        let tag = format!("<link rel=\"icon\" href=\"data:,\"><script>window.SO={};{{const t=SO.config.tema;if(t==='light'||t==='dark')document.documentElement.style.colorScheme=t}}</script>", info.to_string().replace('<', "\\u003c"));
        String::from_utf8_lossy(html).replace("<!--SO-->", &tag).into_bytes()
    }
    fn handle(&self, mut rq: tiny_http::Request, port: u16) {
        let hdr = |n: &'static str| rq.headers().iter().find(|h| h.field.equiv(n)).map(|h| h.value.as_str().to_owned());
        let host_ok = hdr("Host").is_some_and(|h| h == format!("127.0.0.1:{port}"));
        let token_ok = hdr("X-SO-Token").is_some_and(|t| t == self.token);
        let tarefa = hdr("X-SO-Tarefa").filter(|t| !t.is_empty() && t.len() <= 64);
        let mut revs = None;
        let url = rq.url().split('?').next().unwrap_or("/").to_owned();
        let (code, ty, body) = if !host_ok { (403, "text/plain", b"host".to_vec()) }
        else if let Some(p) = url.strip_prefix("/api/") {
            if !token_ok { (403, "text/plain", b"token".to_vec()) }
            else {
                let (app, name) = p.split_once('/').unwrap_or((p, ""));
                let r = if name == "rev" { Ok(json!(self.rev(app))) } else {
                    let mut b = String::new();
                    rq.as_reader().read_to_string(&mut b).map_err(Into::into)
                        .and_then(|_| if b.is_empty() { Ok(json!({})) } else { Ok(serde_json::from_str(&b)?) })
                        .and_then(|v: Value| {
                            if app == "_host" { return self.servico(name, &v) }
                            if let Some(t) = &tarefa { tarefas(|m| m.insert(t.clone(), Default::default())); }
                            let r = com_tarefa(tarefa.clone(), || self.call(app, name, &v));
                            if let Some(t) = &tarefa { tarefas(|m| m.remove(t)); }
                            r.map(|(v, a, d)| { revs = Some((a, d)); v })
                        })
                };
                match r { Ok(v) => (200, "application/json", v.to_string().into_bytes()), Err(e) => (400, "application/json", json!({"error":format!("{e:#}")}).to_string().into_bytes()) }
            }
        } else {
            let mut p = url.trim_start_matches('/').to_owned();
            if p.is_empty() { p = "shared/index.html".into() } else if p.ends_with('/') { p += "index.html" }
            let app = p.split('/').next().unwrap_or("").to_owned();
            let f = if app == "shared" { Shared::get(&p).map(|f| f.data) } else { self.apps.iter().find(|a| a.id == app).and_then(|a| (a.assets)(&p)) };
            match f {
                Some(d) if p.ends_with(".html") => (200, "text/html; charset=utf-8", self.page(&app, &d)),
                Some(d) => (200, mime(&p), d.into_owned()),
                None => (404, "text/plain", b"nao encontrado".to_vec()),
            }
        };
        let mut rs = tiny_http::Response::from_data(body).with_status_code(code);
        for (k, v) in [("Content-Type", ty), ("Cache-Control", "no-store"), ("X-Frame-Options", "SAMEORIGIN"),
            ("Content-Security-Policy", "default-src 'self' 'unsafe-inline' data: blob:; connect-src 'self' data: blob:")] {
            if let Ok(h) = tiny_http::Header::from_bytes(k, v) { rs.add_header(h) }
        }
        if let Some((a, d)) = revs { for (k, v) in [("X-SO-Antes", a), ("X-SO-Rev", d)] { if let Ok(h) = tiny_http::Header::from_bytes(k, v) { rs.add_header(h) } } }
        let _ = rq.respond(rs);
    }
    fn serve(self: Arc<Self>, port: u16) -> Result<u16> {
        let srv = Arc::new(tiny_http::Server::http(("127.0.0.1", port)).map_err(|e| anyhow!("{e}"))?);
        let port = srv.server_addr().to_ip().ok_or_else(|| anyhow!("sem porta"))?.port();
        for _ in 0..16 {
            let (s, h) = (srv.clone(), self.clone());
            std::thread::spawn(move || while let Ok(rq) = s.recv() { h.handle(rq, port) });
        }
        Ok(port)
    }
    /// MCP por stdio, uma mensagem JSON-RPC por linha.
    fn mcp(&self, only: &[&str]) -> Result<()> {
        let mut out = std::io::stdout().lock();
        let apps: Vec<&App> = self.apps.iter().filter(|a| only.is_empty() || only.contains(&a.id)).collect();
        for line in std::io::stdin().lock().lines() {
            let line = line?;
            if line.trim().is_empty() { continue }
            let m: Value = match serde_json::from_str(&line) { Ok(v) => v, Err(e) => { writeln!(out, "{}", json!({"jsonrpc":"2.0","id":null,"error":{"code":-32700,"message":e.to_string()}}))?; out.flush()?; continue } };
            let Some(id) = m.get("id") else { continue };
            let r = match m["method"].as_str().unwrap_or("") {
                "initialize" => Ok(json!({"protocolVersion":m["params"]["protocolVersion"].as_str().unwrap_or("2025-06-18"),"capabilities":{"tools":{}},
                    "serverInfo":{"name":"superoffice","version":env!("CARGO_PKG_VERSION")},
                    "instructions":"Apps de escritório locais e offline. Ferramentas no formato app_comando; o que você muda aparece na janela aberta do app."})),
                "ping" => Ok(json!({})),
                "tools/list" => Ok(json!({"tools":apps.iter().flat_map(|a| a.cmds.iter().map(move |c| json!({"name":format!("{}_{}",a.id,c.name),
                    "description":format!("[{}] {}",a.name,c.desc),"inputSchema":c.schema,"annotations":{"readOnlyHint":!c.mutates}}))).collect::<Vec<_>>()})),
                "tools/call" => {
                    let n = m["params"]["name"].as_str().unwrap_or("");
                    let args = m["params"].get("arguments").cloned().unwrap_or(json!({}));
                    let r = apps.iter().find_map(|a| n.strip_prefix(a.id)?.strip_prefix('_').filter(|c| a.cmds.iter().any(|x| x.name == *c)).map(|c| (a.id, c)))
                        .ok_or_else(|| anyhow!("ferramenta desconhecida: {n}")).and_then(|(a, c)| self.call(a, c, &args).map(|r| r.0));
                    let (t, e) = match r { Ok(v) => (v.as_str().map(str::to_owned).unwrap_or_else(|| v.to_string()), false), Err(e) => (format!("{e:#}"), true) };
                    Ok(json!({"content":[{"type":"text","text":t}],"isError":e}))
                }
                x => Err(format!("método desconhecido: {x}")),
            };
            let o = match r { Ok(v) => json!({"jsonrpc":"2.0","id":id,"result":v}), Err(e) => json!({"jsonrpc":"2.0","id":id,"error":{"code":-32601,"message":e}}) };
            writeln!(out, "{o}")?;
            out.flush()?;
        }
        Ok(())
    }
}
fn mime(p: &str) -> &'static str {
    match p.rsplit('.').next().unwrap_or("") { "js" | "mjs" => "text/javascript; charset=utf-8", "css" => "text/css; charset=utf-8", "svg" => "image/svg+xml", "json" => "application/json", "png" => "image/png", "wasm" => "application/wasm", "woff2" => "font/woff2", _ => "application/octet-stream" }
}

/// Uso: `<exe> [app] [--abrir ARQ] [--hash H] [--tam LxA] [--lado esquerda|direita] [--topo]` abre janela · `serve [--port N] [--data DIR]` sem janela · `mcp [app1,app2] [--data DIR]`
pub fn main(apps: Vec<App>) {
    if let Err(e) = start(apps) { eprintln!("erro: {e:#}"); std::process::exit(1) }
}
/// Cores que combinam com os ícones de `assets/icones` (ver o LEIA.md de lá) e evitam dois apps com a mesma cor.
fn cor_do_icone(id: &str) -> Option<&'static str> {
    Some(match id { "banco" => "#8a2846", "publicador" => "#557a00", "arquivos" => "#0a7896", "notas" => "#b05a00", "listas" => "#c62828", "quadro" => "#4a5a78", "blocos" => "#8f5426", _ => return None })
}
fn icone_da_janela(app: &str) -> Option<tao::window::Icon> {
    let f = Shared::get(&format!("shared/apps/{}-48.png", if app.is_empty() { "superoffice" } else { app }))?;
    let mut d = png::Decoder::new(std::io::Cursor::new(f.data));
    d.set_transformations(png::Transformations::normalize_to_color8() | png::Transformations::ALPHA);
    let mut r = d.read_info().ok()?;
    let mut b = vec![0; r.output_buffer_size()?];
    let i = r.next_frame(&mut b).ok()?;
    b.truncate(i.buffer_size());
    (i.color_type == png::ColorType::Rgba).then(|| tao::window::Icon::from_rgba(b, i.width, i.height).ok())?
}
fn start(mut apps: Vec<App>) -> Result<()> {
    for a in &mut apps { if let Some(c) = cor_do_icone(a.id) { a.color = c } }
    let args: Vec<String> = std::env::args().skip(1).collect();
    let opt = |k: &str| args.iter().position(|a| a == k).and_then(|i| args.get(i + 1)).cloned();
    let first = args.first().map(String::as_str).unwrap_or("");
    let data = opt("--data").map(PathBuf::from).or_else(|| dirs::document_dir().map(|d| d.join("SuperOffice"))).ok_or_else(|| anyhow!("sem pasta Documentos"))?;
    let mut b = [0u8; 16];
    getrandom::fill(&mut b).map_err(|e| anyhow!("{e}"))?;
    let token = b.iter().map(|x| format!("{x:02x}")).collect();
    let host = Arc::new(Host { apps, data, headless: matches!(first, "serve" | "mcp"), token, abrir: opt("--abrir") });
    let _ = HOST.set(host.clone());
    match first {
        "mcp" => host.mcp(&args.get(1).filter(|a| !a.starts_with("--")).map(|a| a.split(',').collect::<Vec<_>>()).unwrap_or_default()),
        "serve" => {
            let port = host.serve(opt("--port").and_then(|p| p.parse().ok()).unwrap_or(0))?;
            println!("http://127.0.0.1:{port}");
            std::io::stdout().flush()?;
            // Encerra junto com quem abriu (stdin fechado), para teste não deixar processo solto.
            let _ = std::io::stdin().read_to_end(&mut Vec::new());
            Ok(())
        }
        app => {
            let app = if app.starts_with("--") { "" } else { app };
            let title = host.apps.iter().find(|a| a.id == app).map(|a| a.name).unwrap_or("SuperOffice");
            if !app.is_empty() && title == "SuperOffice" { bail!("app desconhecido: {app}") }
            // Porta fixa por app, para o que a tela guarda no navegador não se perder; ocupada (segunda janela), usa outra.
            let fixa = 47800 + app.bytes().fold(0u16, |h, b| h.wrapping_mul(31).wrapping_add(b.into())) % 1000;
            let port = host.clone().serve(fixa).or_else(|_| host.clone().serve(0))?;
            window(title, icone_da_janela(app), &format!("http://127.0.0.1:{port}/{}", if app.is_empty() { String::new() } else { format!("{app}/{}", opt("--hash").map(|h| format!("#{h}")).unwrap_or_default()) }), host.data.join(".webview"),
                opt("--tam").and_then(|t| { let (l, a) = t.split_once('x')?; Some((l.parse().ok()?, a.parse().ok()?)) }), opt("--lado"), args.iter().any(|a| a == "--topo"))
        }
    }
}
fn window(title: &str, icone: Option<tao::window::Icon>, url: &str, profile: PathBuf, tam: Option<(f64, f64)>, lado: Option<String>, topo: bool) -> Result<()> {
    use tao::{event::{Event, WindowEvent}, event_loop::{ControlFlow, EventLoopBuilder}, window::WindowBuilder};
    let el = EventLoopBuilder::<()>::with_user_event().build();
    let sair = el.create_proxy();
    let w = WindowBuilder::new().with_title(title).with_window_icon(icone).with_inner_size(tao::dpi::LogicalSize::new(tam.unwrap_or((1280.0, 800.0)).0, tam.unwrap_or((1280.0, 800.0)).1)).with_always_on_top(topo).build(&el)?;
    if let (Some(l), Some(m)) = (lado, w.current_monitor()) {
        let (t, p) = (m.size(), m.position());
        let larg = tam.map(|x| (x.0 * m.scale_factor()) as u32).unwrap_or(t.width / 3).min(t.width);
        w.set_inner_size(tao::dpi::PhysicalSize::new(larg, t.height.saturating_sub((80.0 * m.scale_factor()) as u32)));
        w.set_outer_position(tao::dpi::PhysicalPosition::new(if l == "esquerda" { p.x } else { p.x + (t.width - larg) as i32 }, p.y));
    }
    let mut wc = wry::WebContext::new(Some(profile));
    let view = wry::WebViewBuilder::new_with_web_context(&mut wc).with_url(url)
        .with_ipc_handler(move |m| if m.body() == "fechar" { let _ = sair.send_event(()); })
        .with_navigation_handler(|u| u.starts_with("http://127.0.0.1:") || u.starts_with("blob:") || u.starts_with("about:")).build(&w)?;
    let mut prazo: Option<std::time::Instant> = None;
    el.run(move |e, _, cf| {
        let _keep = (&w, &view);
        match e {
            // Dá até 5 s para a tela gravar o pendente; clicar de novo no X fecha na hora.
            Event::WindowEvent { event: WindowEvent::CloseRequested, .. } => {
                let pediu = prazo.is_none() && view.evaluate_script("window.__soFechar ? window.__soFechar() : window.ipc.postMessage('fechar')").is_ok();
                if pediu { prazo = Some(std::time::Instant::now() + Duration::from_secs(5)) } else { *cf = ControlFlow::Exit; return }
            }
            Event::UserEvent(()) => { *cf = ControlFlow::Exit; return }
            _ => {}
        }
        *cf = match prazo { Some(p) if std::time::Instant::now() >= p => ControlFlow::Exit, Some(p) => ControlFlow::WaitUntil(p), None => ControlFlow::Wait };
    })
}
