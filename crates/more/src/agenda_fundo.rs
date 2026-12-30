//! Avisos da Agenda com o app fechado. Nasce desligado; ligado nas Opções, abre com o Windows, sem janela, só com um ícone perto do relógio.
use crate::base::*;
use anyhow::Result;
use serde_json::{json, Value};
use so_core::{cmd, save, Cmd, Ctx};
use std::path::PathBuf;

const MODO: &str = "agenda-fundo";
/// O mesmo serve ao Arquivos: mantém as pastas da equipe em dia com tudo fechado.
const MODO_ARQ: &str = "arquivos-fundo";
/// E às Notas: só escuta Win+Shift+N para abrir o app.
const MODO_NOT: &str = "notas-fundo";
fn das_notas(c: &Ctx) -> bool { c.dir.file_name().is_some_and(|n| n == "notas") }
fn das_pastas(c: &Ctx) -> bool { c.dir.file_name().is_some_and(|n| n == "arquivos") }
pub fn acertar_arquivos(c: &Ctx) -> Result<()> { acertar(c) }
/// Troca as pastas da equipe de todos os apps ligados.
fn trocar(d: &std::path::Path) -> usize { crate::todos().into_iter().filter(|a| d.join(a.id).join("equipe").is_dir()).filter_map(|a| { let c = Ctx { dir: d.join(a.id), headless: true }; let r = (a.cmds.iter().find(|x| x.name == "equipe_sinc")?.run)(&c, &json!({})).ok()?; sim(&r, "mudou").then_some(()) }).count() }
fn ligado(c: &Ctx) -> bool { if das_notas(c) { return sim(&crate::notas_senha::cfg(c), "tecla_abrir") } if das_pastas(c) { return std::fs::read(c.dir.join("equipe/ajustes.json")).ok().and_then(|b| serde_json::from_slice::<Value>(&b).ok()).is_some_and(|v| sim(&v, "iniciar")) } std::fs::read(c.dir.join("dados.json")).ok().and_then(|b| serde_json::from_slice::<Value>(&b).ok()).is_some_and(|v| sim(&v["config"], "fundo")) }
/// Deixa o Windows de acordo com a opção. Em teste e no MCP só anota em `.fundo-teste.json`.
pub fn acertar(c: &Ctx) -> Result<()> {
    let (p, quer) = (c.dir.join(if c.headless { ".fundo-teste.json" } else { ".fundo.json" }), ligado(c));
    let tem = std::fs::read(&p).ok().and_then(|b| serde_json::from_slice::<Value>(&b).ok()).is_some_and(|v| sim(&v, "ligado"));
    if quer == tem { return Ok(()) }
    let exe = std::env::current_exe()?; let dados = c.dir.parent().unwrap_or(&c.dir).to_path_buf();
    let modo = if das_notas(c) { MODO_NOT } else if das_pastas(c) { MODO_ARQ } else { MODO }; let linha = format!("\"{}\" {modo} --data \"{}\"", exe.display(), dados.display());
    // Pelo MCP o Windows não é mexido: a janela da Agenda acerta quando abrir.
    if c.headless { save(&p, json!({"ligado":quer,"linha":linha}).to_string().as_bytes())?; return Ok(()) }
    #[cfg(windows)] win::iniciar_junto(c, quer.then_some(linha.as_str()))?;
    save(&p, json!({"ligado":quer,"linha":linha}).to_string().as_bytes())?;
    if quer { std::process::Command::new(exe).arg(modo).arg("--data").arg(dados).stdin(std::process::Stdio::null()).stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null()).spawn()?; }
    Ok(())
}
/// O que ainda não foi avisado. Cada lembrete sai uma vez; adiado, sai de novo na hora nova.
fn ronda(c: &Ctx) -> Result<Vec<Value>> {
    let v = crate::agenda::le(c)?; let p = c.dir.join(".avisados.json");
    let ja: Vec<String> = std::fs::read(&p).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default();
    let mut l: Vec<(String, Value)> = crate::agenda_extra::lembretes(c)?.into_iter().map(|e| {
        let (i, o) = (txt(&e, "id"), txt(&e, "ocorrencia"));
        let adiado = v["avisos"][format!("{i}|{o}")].as_str().or(e["sinal"]["lembrete"].as_str()).unwrap_or("");
        let t = [txt(&e, "titulo"), txt(&e, "assunto")].into_iter().find(|t| !t.is_empty()).unwrap_or("(sem título)");
        let quando = txt(&e, "inicio").get(11..16).unwrap_or("");
        (format!("{i}|{o}|{adiado}"), json!({"titulo":t,"texto":if quando.is_empty() || sim(&e, "dia_inteiro") { txt(&e, "local").to_owned() } else { [quando, txt(&e, "local")].into_iter().filter(|x| !x.is_empty()).collect::<Vec<_>>().join(" · ") }}))
    }).collect();
    if let Some(d) = c.dir.parent() { let ct = Ctx { dir: d.join("tarefas"), headless: true }; if ct.dir.join("dados.json").is_file() {
        if let Some(x) = crate::tarefas::app().cmds.into_iter().find(|x| x.name == "lembretes") { for t in (x.run)(&ct, &json!({}))?.as_array().into_iter().flatten() { l.push((format!("t|{}|{}", txt(t, "id"), txt(t, "lembrete")), json!({"titulo":txt(t, "titulo"),"texto":"Tarefa"}))) } }
    } }
    let novos = l.iter().filter(|(k, _)| !ja.contains(k)).map(|x| x.1.clone()).collect();
    let agora: Vec<&String> = l.iter().map(|x| &x.0).collect();
    if json!(agora) != json!(ja) { save(&p, json!(agora).to_string().as_bytes())? }
    Ok(novos)
}
pub fn comandos() -> Vec<Cmd> { vec![cmd("fundo_ronda", "Avisos novos de eventos, mensagens sinalizadas e tarefas, os mesmos que aparecem no Windows com a Agenda fechada. Cada um sai uma vez só", json!({}), &[], true, |c, _| Ok(json!(ronda(c)?)))] }

/// Chamado antes de tudo: se o programa foi aberto só para avisar, fica aqui e não volta.
pub fn talvez() {
    let a: Vec<String> = std::env::args().skip(1).collect(); let arq = a.first().map(String::as_str) == Some(MODO_ARQ); let not = a.first().map(String::as_str) == Some(MODO_NOT); if !arq && !not && a.first().map(String::as_str) != Some(MODO) { return }
    let Some(d) = a.iter().position(|x| x == "--data").and_then(|i| a.get(i + 1)).map(PathBuf::from) else { std::process::exit(2) };
    let c = Ctx { dir: d.join(if not { "notas" } else if arq { "arquivos" } else { "agenda" }), headless: true };
    // Uma cópia só por pasta de dados.
    let Ok(t) = std::fs::File::options().create(true).truncate(false).write(true).open(c.dir.join(".fundo.trava")) else { std::process::exit(1) };
    if t.try_lock().is_err() { std::process::exit(0) }
    if a.iter().any(|x| x == "--sem-tela") { // teste: escreve o aviso em vez de mostrar
        // A tecla de verdade não é pedida ao Windows no teste: uma linha na entrada faz as vezes dela.
        if not { let d = d.clone(); std::thread::spawn(move || for _ in std::io::stdin().lines().map_while(std::result::Result::ok) { println!("abriria notas --data {}", d.display()) }); }
        while ligado(&c) { if not { std::thread::sleep(std::time::Duration::from_millis(200)); continue } if arq { let n = trocar(&d); if n > 0 { println!("trocou {n}") } std::thread::sleep(std::time::Duration::from_millis(400)); continue } for v in ronda(&c).unwrap_or_default() { println!("{v}") } std::thread::sleep(std::time::Duration::from_millis(300)) }
        println!("fim"); std::process::exit(0)
    }
    #[cfg(windows)] { let r = win::rodar(c, d); drop(t); std::process::exit(if r.is_ok() { 0 } else { 1 }) }
    #[cfg(not(windows))] std::process::exit(1)
}

#[cfg(windows)]
mod win {
    use super::*;
    use std::{cell::RefCell, os::windows::process::CommandExt};
    use windows::{core::{w, PCWSTR}, Win32::{Foundation::*, System::{LibraryLoader::GetModuleHandleW, Registry::*}, UI::{Input::KeyboardAndMouse::*, Shell::*, WindowsAndMessaging::*}}};
    const AVISO: u32 = WM_APP + 1;
    fn largo(t: &str) -> Vec<u16> { t.encode_utf16().chain([0]).collect() }
    fn poe<const N: usize>(d: &mut [u16; N], t: &str) { let v: Vec<u16> = t.encode_utf16().take(N - 1).collect(); d[..v.len()].copy_from_slice(&v); d[v.len()] = 0; }
    pub fn iniciar_junto(c: &Ctx, linha: Option<&str>) -> Result<()> { unsafe { let nome = if das_notas(c) { w!("SuperOffice Notas") } else if das_pastas(c) { w!("SuperOffice Arquivos") } else { w!("SuperOffice Agenda") };
        let mut k = HKEY::default();
        RegCreateKeyW(HKEY_CURRENT_USER, w!("Software\\Microsoft\\Windows\\CurrentVersion\\Run"), &mut k).ok()?;
        let r = match linha { Some(l) => { let b: Vec<u8> = largo(l).iter().flat_map(|x| x.to_le_bytes()).collect(); RegSetValueExW(k, nome, None, REG_SZ, Some(&b)) } None => match RegDeleteValueW(k, nome) { ERROR_FILE_NOT_FOUND => ERROR_SUCCESS, r => r } };
        let _ = RegCloseKey(k); r.ok()?; Ok(())
    } }
    thread_local! { static EU: RefCell<Option<(Ctx, PathBuf)>> = const { RefCell::new(None) }; }
    fn dado(h: HWND) -> NOTIFYICONDATAW { NOTIFYICONDATAW { cbSize: size_of::<NOTIFYICONDATAW>() as u32, hWnd: h, uID: 1, ..Default::default() } }
    fn arq() -> bool { EU.with(|e| e.borrow().as_ref().is_some_and(|(c, _)| das_pastas(c))) }
    fn notas() -> bool { EU.with(|e| e.borrow().as_ref().is_some_and(|(c, _)| das_notas(c))) }
    fn abrir() { EU.with(|e| if let Some((k, d)) = &*e.borrow() { if let Ok(x) = std::env::current_exe() { let _ = std::process::Command::new(x).arg(if das_notas(k) { "notas" } else if das_pastas(k) { "arquivos" } else { "agenda" }).arg("--data").arg(d).creation_flags(0x0800_0000).spawn(); } }) }
    fn olhar(h: HWND) {
        let (fim, l) = EU.with(|e| e.borrow().as_ref().map(|(c, _)| (!ligado(c), if das_pastas(c) || das_notas(c) { vec![] } else { ronda(c).unwrap_or_default() })).unwrap_or((true, vec![])));
        if fim { EU.with(|e| if let Some((c, _)) = &*e.borrow() { let _ = iniciar_junto(c, None); let _ = std::fs::remove_file(c.dir.join(".fundo.json")); }); unsafe { let _ = DestroyWindow(h); } return }
        if arq() { EU.with(|e| if let Some((_, d)) = &*e.borrow() { let d = d.clone(); std::thread::spawn(move || { static VEZ: std::sync::Mutex<()> = std::sync::Mutex::new(()); if let Ok(_t) = VEZ.try_lock() { trocar(&d); } }); }) }
        if l.is_empty() { return }
        let (t, x) = if let [u] = &l[..] { (txt(u, "titulo").to_owned(), txt(u, "texto").to_owned()) } else { (format!("{} lembretes", l.len()), l.iter().map(|u| txt(u, "titulo")).collect::<Vec<_>>().join("\n")) };
        let mut n = dado(h); n.uFlags = NIF_INFO; n.dwInfoFlags = NIIF_INFO; poe(&mut n.szInfoTitle, &t); poe(&mut n.szInfo, if x.is_empty() { "Lembrete da Agenda" } else { &x });
        unsafe { let _ = Shell_NotifyIconW(NIM_MODIFY, &n); }
    }
    fn icone(h: HWND) { unsafe { let mut n = dado(h); n.uFlags = NIF_ICON | NIF_TIP | NIF_MESSAGE; n.uCallbackMessage = AVISO; n.hIcon = LoadIconW(None, IDI_INFORMATION).unwrap_or_default(); poe(&mut n.szTip, if notas() { "Notas: Win+Shift+N abre o app" } else if arq() { "Arquivos: pastas da equipe em dia" } else { "Agenda: avisos ligados" }); let _ = Shell_NotifyIconW(NIM_ADD, &n); } }
    unsafe extern "system" fn proc(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT { unsafe { match m {
        WM_TIMER => olhar(h),
        WM_HOTKEY => abrir(),
        AVISO => match l.0 as u32 {
            NIN_BALLOONUSERCLICK | WM_LBUTTONUP => abrir(),
            WM_RBUTTONUP => if let Ok(p) = CreatePopupMenu() {
                let _ = AppendMenuW(p, MF_STRING, 1, if notas() { w!("Abrir as Notas") } else if arq() { w!("Abrir o Arquivos") } else { w!("Abrir a Agenda") }); let _ = AppendMenuW(p, MF_STRING, 2, w!("Fechar até o próximo início do Windows"));
                let mut q = POINT::default(); let _ = GetCursorPos(&mut q); let _ = SetForegroundWindow(h);
                match TrackPopupMenu(p, TPM_RETURNCMD | TPM_RIGHTBUTTON, q.x, q.y, None, h, None).0 { 1 => abrir(), 2 => { let _ = DestroyWindow(h); } _ => {} } let _ = DestroyMenu(p);
            },
            _ => {}
        },
        WM_DESTROY => { let _ = Shell_NotifyIconW(NIM_DELETE, &dado(h)); PostQuitMessage(0) }
        // O Explorer reiniciou: põe o ícone de volta.
        x if x == RegisterWindowMessageW(w!("TaskbarCreated")) => icone(h),
        _ => return DefWindowProcW(h, m, w, l),
    } LRESULT(0) } }
    pub fn rodar(c: Ctx, d: PathBuf) -> Result<()> { unsafe {
        EU.with(|e| *e.borrow_mut() = Some((c, d)));
        let i: HINSTANCE = GetModuleHandleW(PCWSTR::null())?.into(); let n = w!("SuperOfficeAgendaFundo");
        RegisterClassW(&WNDCLASSW { lpfnWndProc: Some(proc), hInstance: i, lpszClassName: n, ..Default::default() });
        let h = CreateWindowExW(WINDOW_EX_STYLE(0), n, n, WINDOW_STYLE(0), 0, 0, 0, 0, None, None, Some(i), None)?;
        icone(h); if notas() && RegisterHotKey(Some(h), 1, MOD_WIN | MOD_SHIFT | MOD_NOREPEAT, b'N' as u32).is_err() { let mut n = dado(h); n.uFlags = NIF_INFO; poe(&mut n.szInfoTitle, "Win+Shift+N está ocupada"); poe(&mut n.szInfo, "Outro programa já usa essas teclas."); let _ = Shell_NotifyIconW(NIM_MODIFY, &n); } olhar(h); SetTimer(Some(h), 1, 20_000, None);
        let mut m = MSG::default(); while GetMessageW(&mut m, None, 0, 0).as_bool() { let _ = TranslateMessage(&m); DispatchMessageW(&m); }
        Ok(())
    } }
}
