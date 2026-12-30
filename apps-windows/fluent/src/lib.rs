//! Base compartilhada dos apps: o visual Maktub (tema, fundo vivo, barra de título nas cores
//! da paleta), pasta de dados local e utilitários. O nome da crate ficou `fluent` por história.
//!
//! Nenhum app desta workspace faz chamada de rede: não há telemetria, nem
//! atualização automática, nem recurso de IA. Tudo fica em `%APPDATA%\AppsLimpos`.

use std::path::PathBuf;

pub mod fundo;
pub mod maktub;
pub mod paletas;
pub mod tema;

/// `true` quando o app foi aberto pelo `palco` (área de trabalho escondida, `APPS_TESTE=1`).
/// Nesse modo o app não pode tocar som, abrir microfone, instalar ganchos globais, mandar
/// teclas nem mudar nada do Windows.
pub fn em_teste() -> bool {
    std::env::var_os("APPS_TESTE").is_some()
}

/// Pasta de dados do app (`%APPDATA%\AppsLimpos\<app>`), criada se não existir.
pub fn data_dir(app: &str) -> PathBuf {
    let base = std::env::var_os("APPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(|| std::env::temp_dir());
    let dir = base.join("AppsLimpos").join(app);
    let _ = std::fs::create_dir_all(&dir);
    dir
}

/// `true` quando o Windows está em modo escuro para apps.
pub fn system_is_dark() -> bool {
    #[cfg(windows)]
    {
        use windows::Win32::System::Registry::{RRF_RT_REG_DWORD, RegGetValueW, HKEY_CURRENT_USER};
        use windows::core::w;
        let mut value: u32 = 1;
        let mut size = std::mem::size_of::<u32>() as u32;
        let ok = unsafe {
            RegGetValueW(
                HKEY_CURRENT_USER,
                w!("Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize"),
                w!("AppsUseLightTheme"),
                RRF_RT_REG_DWORD,
                None,
                Some(&mut value as *mut u32 as *mut _),
                Some(&mut size),
            )
        };
        ok.is_ok() && value == 0
    }
    #[cfg(not(windows))]
    {
        false
    }
}

/// `true` quando os "Efeitos de transparência" do Windows estão ligados; só aí o
/// Mica aparece de verdade. Desligado, as janelas usam a cor sólida do Fluent.
pub fn mica_available() -> bool {
    #[cfg(windows)]
    {
        use windows::Win32::System::Registry::{RRF_RT_REG_DWORD, RegGetValueW, HKEY_CURRENT_USER};
        use windows::core::w;
        let mut value: u32 = 0;
        let mut size = std::mem::size_of::<u32>() as u32;
        let ok = unsafe {
            RegGetValueW(
                HKEY_CURRENT_USER,
                w!("Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize"),
                w!("EnableTransparency"),
                RRF_RT_REG_DWORD,
                None,
                Some(&mut value as *mut u32 as *mut _),
                Some(&mut size),
            )
        };
        ok.is_ok() && value == 1
    }
    #[cfg(not(windows))]
    {
        false
    }
}

/// Antes era o material do Windows 11. No Maktub não há Mica: `Acrylic` só quer dizer
/// "não pinte a barra de título" (janelas que pintam a própria barra).
#[derive(Clone, Copy, Debug)]
pub enum Backdrop {
    /// Mica: janelas principais.
    Mica,
    /// Mica Alt: janelas com abas.
    MicaAlt,
    /// Acrylic: janelas transitórias (popups, notas).
    Acrylic,
}

/// Aplica o visual Fluent 2 na janela nativa: barra de título clara/escura seguindo
/// o sistema, cantos arredondados e o material de fundo pedido.
///
/// Chame depois de `show()`, quando a janela nativa já existe.
pub fn style_window(window: &slint::Window, backdrop: Backdrop) {
    #[cfg(windows)]
    {
        use raw_window_handle::{HasWindowHandle, RawWindowHandle};
        use windows::Win32::Foundation::HWND;
        use windows::Win32::Graphics::Dwm::{
            DWM_SYSTEMBACKDROP_TYPE, DWM_WINDOW_CORNER_PREFERENCE, DWMSBT_NONE, DWMWA_SYSTEMBACKDROP_TYPE,
            DWMWA_USE_IMMERSIVE_DARK_MODE, DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_ROUND, DwmSetWindowAttribute,
        };

        let handle = window.window_handle();
        let Ok(raw) = handle.window_handle() else { return };
        let RawWindowHandle::Win32(h) = raw.as_raw() else { return };
        let hwnd = HWND(h.hwnd.get() as *mut _);

        let est = tema::atual();
        let dark: i32 = est.escura as i32;
        // Sem Mica: o fundo vivo do Maktub é desenhado pelo próprio app.
        let kind: DWM_SYSTEMBACKDROP_TYPE = DWMSBT_NONE;
        let corner: DWM_WINDOW_CORNER_PREFERENCE = DWMWCP_ROUND;
        unsafe {
            let _ = DwmSetWindowAttribute(hwnd, DWMWA_USE_IMMERSIVE_DARK_MODE, &dark as *const i32 as *const _, 4);
            let _ = DwmSetWindowAttribute(hwnd, DWMWA_WINDOW_CORNER_PREFERENCE, &corner as *const _ as *const _, 4);
            let _ = DwmSetWindowAttribute(hwnd, DWMWA_SYSTEMBACKDROP_TYPE, &kind as *const _ as *const _, 4);
        }
        // Barra de título na cor do fundo da paleta, texto na cor do texto. `Acrylic` deixa a
        // barra como está (as Notas Autoadesivas pintam cada uma da cor da nota).
        if !matches!(backdrop, Backdrop::Acrylic) {
            let rgb = |c: slint::Color| ((c.red() as u32) << 16) | ((c.green() as u32) << 8) | c.blue() as u32;
            set_caption_color(window, rgb(est.bg), rgb(est.ink));
        }
    }
    #[cfg(not(windows))]
    {
        let _ = (window, backdrop);
    }
}

/// Pinta a barra de título nativa com uma cor (`0xRRGGBB`) e o texto com outra.
/// Usado pelas Notas Autoadesivas para a barra ficar da cor da nota.
pub fn set_caption_color(window: &slint::Window, caption: u32, text: u32) {
    #[cfg(windows)]
    {
        use raw_window_handle::{HasWindowHandle, RawWindowHandle};
        use windows::Win32::Foundation::HWND;
        use windows::Win32::Graphics::Dwm::{DWMWA_CAPTION_COLOR, DWMWA_TEXT_COLOR, DwmSetWindowAttribute};

        let handle = window.window_handle();
        let Ok(raw) = handle.window_handle() else { return };
        let RawWindowHandle::Win32(h) = raw.as_raw() else { return };
        let hwnd = HWND(h.hwnd.get() as *mut _);
        // COLORREF é 0x00BBGGRR.
        let bgr = |c: u32| ((c & 0xFF) << 16) | (c & 0xFF00) | ((c >> 16) & 0xFF);
        let (c, t) = (bgr(caption), bgr(text));
        unsafe {
            let _ = DwmSetWindowAttribute(hwnd, DWMWA_CAPTION_COLOR, &c as *const u32 as *const _, 4);
            let _ = DwmSetWindowAttribute(hwnd, DWMWA_TEXT_COLOR, &t as *const u32 as *const _, 4);
        }
    }
    #[cfg(not(windows))]
    {
        let _ = (window, caption, text);
    }
}

/// Restaura a janela (se estiver minimizada) e a traz para a frente.
/// Usado quando um alarme dispara com o app escondido na bandeja.
pub fn bring_to_front(window: &slint::Window) {
    #[cfg(windows)]
    {
        use raw_window_handle::{HasWindowHandle, RawWindowHandle};
        use windows::Win32::Foundation::HWND;
        use windows::Win32::UI::WindowsAndMessaging::{
            FlashWindow, IsIconic, SetForegroundWindow, ShowWindow, SW_RESTORE, SW_SHOW,
        };

        let handle = window.window_handle();
        let Ok(raw) = handle.window_handle() else { return };
        let RawWindowHandle::Win32(h) = raw.as_raw() else { return };
        let hwnd = HWND(h.hwnd.get() as *mut _);
        unsafe {
            let _ = ShowWindow(hwnd, if IsIconic(hwnd).as_bool() { SW_RESTORE } else { SW_SHOW });
            // Se o Windows não deixar roubar o foco, ao menos pisca na barra de tarefas.
            if !SetForegroundWindow(hwnd).as_bool() {
                let _ = FlashWindow(hwnd, true);
            }
        }
    }
    #[cfg(not(windows))]
    {
        let _ = window;
    }
}

/// `true` quando a janela nativa já foi criada (o Slint só a cria quando o loop
/// de eventos está rodando).
pub fn has_native_window(window: &slint::Window) -> bool {
    use raw_window_handle::HasWindowHandle;
    window.window_handle().window_handle().is_ok()
}

/// Roda `f` assim que a janela nativa do componente existir (tenta a cada 16 ms
/// por até 5 s). Necessário porque `show()` só agenda a criação da janela.
pub fn when_native<C, F>(component: &C, f: F)
where
    C: slint::ComponentHandle + 'static,
    F: Fn(&C) + 'static,
{
    if has_native_window(component.window()) {
        f(component);
        return;
    }
    let weak = component.as_weak();
    let timer = std::rc::Rc::new(slint::Timer::default());
    let holder = std::rc::Rc::new(std::cell::RefCell::new(Some(timer.clone())));
    let tries = std::cell::Cell::new(0u32);
    // O timer repetido pode disparar de novo antes do stop agendado abaixo; esta
    // marca garante que `f` roda uma vez só (senão handlers seriam registrados em dobro).
    let feito = std::cell::Cell::new(false);
    let h = holder.clone();
    timer.start(slint::TimerMode::Repeated, std::time::Duration::from_millis(16), move || {
        if feito.get() {
            return;
        }
        tries.set(tries.get() + 1);
        let done = match weak.upgrade() {
            Some(c) if has_native_window(c.window()) => {
                f(&c);
                true
            }
            Some(_) => tries.get() > 300,
            None => true,
        };
        if done {
            feito.set(true);
            // Solta o timer (quebra o ciclo Rc) fora deste callback.
            if let Some(t) = h.borrow_mut().take() {
                slint::Timer::single_shot(std::time::Duration::ZERO, move || t.stop());
            }
        }
    });
    drop(holder);
}

/// Aplica o visual Fluent (barra de título, cantos, material) assim que a janela
/// nativa existir. Use esta função para janelas extras, depois de `show()`.
pub fn style<C: slint::ComponentHandle + 'static>(component: &C, backdrop: Backdrop) {
    when_native(component, move |c| style_window(c.window(), backdrop));
    // Quando o tema muda (sistema claro/escuro, paleta escolhida...), a barra de título acompanha.
    let weak = component.as_weak();
    tema::ligar(move |_| match weak.upgrade() {
        Some(c) => {
            if has_native_window(c.window()) {
                style_window(c.window(), backdrop);
            }
            true
        }
        None => false,
    });
}

/// Instância única: se o app já está aberto, manda os argumentos desta execução
/// (por exemplo, o arquivo a abrir) para ele e devolve `false` — o chamador deve
/// sair. Na primeira instância devolve `true` e passa a ouvir as próximas: cada
/// lista de argumentos recebida chega em `on_args`, já no loop de eventos do Slint.
///
/// A comunicação é um pipe local do Windows (`\\.\pipe\AppsLimpos-<app>`) que
/// recusa conexões de outras máquinas. Nada sai do computador.
pub fn single_instance<F>(app: &str, on_args: F) -> bool
where
    F: Fn(Vec<String>) + Send + Sync + 'static,
{
    #[cfg(windows)]
    {
        use std::io::{Read, Write};
        use std::os::windows::io::FromRawHandle;
        use windows::core::HSTRING;
        use windows::Win32::Foundation::{CloseHandle, ERROR_NO_DATA, ERROR_PIPE_CONNECTED};
        use windows::Win32::Storage::FileSystem::{FILE_FLAG_FIRST_PIPE_INSTANCE, PIPE_ACCESS_INBOUND};
        use windows::Win32::System::Pipes::{
            ConnectNamedPipe, CreateNamedPipeW, DisconnectNamedPipe, PIPE_READMODE_BYTE, PIPE_REJECT_REMOTE_CLIENTS,
            PIPE_TYPE_BYTE, PIPE_WAIT,
        };
        use windows::Win32::UI::WindowsAndMessaging::{AllowSetForegroundWindow, ASFW_ANY};

        // Em teste (tools/palco) cada execução é independente da cópia instalada.
        let teste = if em_teste() { format!("-teste-{}", std::process::id()) } else { String::new() };
        let name = format!(r"\\.\pipe\AppsLimpos-{app}{teste}");
        // Caminhos relativos viram absolutos: a outra instância tem outra pasta atual.
        let args: Vec<String> = std::env::args()
            .skip(1)
            .map(|a| {
                if a.starts_with('-') || !std::path::Path::new(&a).exists() {
                    return a;
                }
                std::path::absolute(&a).map(|p| p.to_string_lossy().into_owned()).unwrap_or(a)
            })
            .collect();
        let pipe = unsafe {
            CreateNamedPipeW(
                &HSTRING::from(name.as_str()),
                PIPE_ACCESS_INBOUND | FILE_FLAG_FIRST_PIPE_INSTANCE,
                PIPE_TYPE_BYTE | PIPE_READMODE_BYTE | PIPE_WAIT | PIPE_REJECT_REMOTE_CLIENTS,
                1,
                0,
                64 * 1024,
                0,
                None,
            )
        };
        if pipe.is_invalid() {
            // Já existe uma instância: entrega os argumentos e deixa ela vir para a frente.
            unsafe {
                let _ = AllowSetForegroundWindow(ASFW_ANY);
            }
            let msg = args.join("\0");
            for _ in 0..40 {
                if let Ok(mut f) = std::fs::OpenOptions::new().write(true).open(&name) {
                    let _ = f.write_all(msg.as_bytes());
                    return false;
                }
                std::thread::sleep(std::time::Duration::from_millis(50));
            }
            // Não conseguiu falar com a outra: segue como instância própria.
            return true;
        }
        let raw = pipe.0 as usize;
        let on_args = std::sync::Arc::new(on_args);
        std::thread::spawn(move || {
            let h = windows::Win32::Foundation::HANDLE(raw as *mut _);
            loop {
                // "Já conectado" e "cliente já fechou" ainda têm dados para ler.
                if let Err(e) = unsafe { ConnectNamedPipe(h, None) } {
                    if e.code() != ERROR_PIPE_CONNECTED.to_hresult() && e.code() != ERROR_NO_DATA.to_hresult() {
                        unsafe {
                            let _ = DisconnectNamedPipe(h);
                        }
                        std::thread::sleep(std::time::Duration::from_millis(100));
                        continue;
                    }
                }
                // Lê até o cliente fechar. O File emprestado não pode fechar o handle.
                let mut f = std::mem::ManuallyDrop::new(unsafe { std::fs::File::from_raw_handle(h.0 as _) });
                let mut buf = Vec::new();
                let _ = f.read_to_end(&mut buf);
                unsafe {
                    let _ = DisconnectNamedPipe(h);
                }
                let text = String::from_utf8_lossy(&buf).to_string();
                let list: Vec<String> = if text.is_empty() { Vec::new() } else { text.split('\0').map(String::from).collect() };
                let cb = on_args.clone();
                let _ = slint::invoke_from_event_loop(move || cb(list));
            }
            #[allow(unreachable_code)]
            unsafe {
                let _ = CloseHandle(h);
            }
        });
        true
    }
    #[cfg(not(windows))]
    {
        let _ = (app, on_args);
        true
    }
}

/// Mostra o componente, aplica o visual Fluent e roda o loop de eventos.
pub fn run<C: slint::ComponentHandle + 'static>(component: &C, backdrop: Backdrop) -> Result<(), slint::PlatformError> {
    component.show()?;
    style(component, backdrop);
    slint::run_event_loop()?;
    component.hide()
}

/// Caminho da pasta `ui` desta crate, para os `build.rs` dos apps importarem
/// `fluent.slint`.
pub const UI_DIR: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/ui");

/// Liga o Maktub num componente: os tokens do tema no `global Mk` (e a cada mudança), o fundo
/// vivo, o granulado, as linhas de CRT e a tela Tema (listas e escolhas). Chame uma vez por
/// janela, logo depois de criar o componente. O `app.slint` precisa de
/// `export { Mk, MkPaleta, MkTom } from "mk.slint";`.
#[macro_export]
macro_rules! maktub {
    ($ui:expr) => {{
        use slint::ComponentHandle as _;
        let ui_ = &$ui;
        {
            let g = ui_.global::<Mk>();
            g.set_granulado($crate::fundo::granulado());
            g.set_crt($crate::fundo::linhas(255, 10));
            g.set_lcd($crate::fundo::linhas(0, 77));
            let paletas: Vec<MkPaleta> = $crate::tema::paletas()
                .into_iter()
                .map(|p| MkPaleta {
                    cabecalho: p.cabecalho.into(),
                    id: p.id.into(),
                    nome: p.nome.into(),
                    grupo: p.grupo.into(),
                    escura: p.escura,
                    bg: p.bg,
                    surf: p.surf,
                    ink: p.ink,
                    accent: p.accent,
                    acc2: p.acc2,
                })
                .collect();
            g.set_paletas(slint::ModelRc::new(slint::VecModel::from(paletas)));
            g.on_escolher_paleta(|id| $crate::tema::definir_paleta(&id));
            g.on_escolher_principal(|v| $crate::tema::definir_principal(&v));
            g.on_escolher_fundo(|v| $crate::tema::definir_fundo(&v));
            g.on_escolher_cor_fundo(|v| $crate::tema::definir_cor_fundo(&v));
            g.on_restaurar(|| $crate::tema::restaurar());
            g.on_validar_hex(|v| $crate::tema::validar_hex(&v).unwrap_or_default().into());
        }
        let w = ui_.as_weak();
        $crate::tema::ligar(move |e: &$crate::tema::Estado| {
            let Some(ui) = w.upgrade() else { return false };
            let g = ui.global::<Mk>();
            g.set_bg(e.bg);
            g.set_surf(e.surf);
            g.set_surf2(e.surf2);
            g.set_ink(e.ink);
            g.set_mute(e.mute);
            g.set_accent(e.accent);
            g.set_on_accent(e.on_accent);
            g.set_acc2(e.acc2);
            g.set_acc3(e.acc3);
            g.set_base(e.base);
            g.set_line(e.line);
            g.set_ok(e.ok);
            g.set_err(e.err);
            g.set_warn(e.warn);
            g.set_acc_ink(e.acc_ink);
            g.set_ok_ink(e.ok_ink);
            g.set_err_ink(e.err_ink);
            g.set_warn_ink(e.warn_ink);
            g.set_accent_borda(e.accent_borda);
            g.set_accent_texto(e.accent_texto);
            g.set_escura(e.escura);
            g.set_solido(e.solido);
            g.set_sem_movimento(e.sem_movimento);
            g.set_alto_contraste(e.alto_contraste);
            g.set_economia(e.economia);
            g.set_fundo(e.fundo.as_str().into());
            g.set_paleta_id(e.escolha.p.as_str().into());
            g.set_fundo_escolhido(e.escolha.w.as_str().into());
            let principal = match (&e.escolha.acc, &e.escolha.acc_n) {
                (Some(h), _) => h.clone(),
                (None, Some(n)) => n.clone(),
                _ => "sys".to_string(),
            };
            g.set_principal_id(principal.into());
            g.set_cor_fundo_id(e.escolha.wc.clone().unwrap_or_default().into());
            g.set_tem_cor_sistema(e.cor_sistema.is_some());
            let tons: Vec<MkTom> = $crate::tema::tons(e.escura)
                .into_iter()
                .map(|t| MkTom { id: t.id.into(), nome: t.nome.into(), cor: t.cor })
                .collect();
            g.set_tons(slint::ModelRc::new(slint::VecModel::from(tons)));
            true
        });
        let w = ui_.as_weak();
        $crate::fundo::ligar(move |img: Option<&slint::Image>| {
            let ui = w.upgrade()?;
            let win = ui.window();
            let visivel = win.is_visible() && !win.is_minimized();
            if let Some(img) = img {
                ui.global::<Mk>().set_parede(img.clone());
            }
            Some(visivel)
        });
    }};
}
