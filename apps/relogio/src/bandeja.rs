//! Ícone na área de notificação e "Iniciar com o Windows".
//! Com isso o Relógio continua rodando com a janela fechada e os alarmes tocam.

use tray_icon::menu::{CheckMenuItem, Menu, MenuEvent, MenuItem, PredefinedMenuItem};
use tray_icon::{Icon, MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent};
use windows::core::w;
use windows::Win32::System::Registry::{
    RegCloseKey, RegDeleteValueW, RegOpenKeyExW, RegQueryValueExW, RegSetValueExW, HKEY, HKEY_CURRENT_USER, KEY_READ,
    KEY_SET_VALUE, REG_SZ,
};

/// Em teste, o "Iniciar com o Windows" é de mentira: o registro da pessoa não é lido nem mudado.
static FALSO: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

fn em_teste() -> bool {
    cfg!(test) || fluent::em_teste()
}

const RUN_KEY: windows::core::PCWSTR = w!("Software\\Microsoft\\Windows\\CurrentVersion\\Run");
const RUN_VALUE: windows::core::PCWSTR = w!("Relogio (AppsLimpos)");

pub enum Acao {
    Abrir,
    Sair,
    Autoinicio(bool),
}

pub struct Bandeja {
    _icone: TrayIcon,
    abrir: MenuItem,
    sair: MenuItem,
    auto: CheckMenuItem,
}

impl Bandeja {
    pub fn criar() -> Option<Self> {
        if em_teste() {
            return None;
        }
        let abrir = MenuItem::new("Abrir Relógio", true, None);
        let auto = CheckMenuItem::new("Iniciar com o Windows", true, autoinicio_ativo(), None);
        let sair = MenuItem::new("Sair", true, None);
        let menu = Menu::new();
        menu.append_items(&[&abrir, &PredefinedMenuItem::separator(), &auto, &PredefinedMenuItem::separator(), &sair]).ok()?;
        let icone = Icon::from_resource(1, Some((32, 32))).or_else(|_| Icon::from_resource(1, None)).ok()?;
        let tray = TrayIconBuilder::new()
            .with_tooltip("Relógio — alarmes ativos em segundo plano")
            .with_icon(icone)
            .with_menu(Box::new(menu))
            .with_menu_on_left_click(false)
            .build()
            .ok()?;
        Some(Self { _icone: tray, abrir, sair, auto })
    }

    /// Acerta a marca do menu quando a opção muda na janela.
    pub fn marcar_autoinicio(&self, on: bool) {
        self.auto.set_checked(on);
    }

    /// Lê os eventos pendentes (chamado no tique da janela).
    pub fn acoes(&self) -> Vec<Acao> {
        let mut v = Vec::new();
        while let Ok(e) = TrayIconEvent::receiver().try_recv() {
            match e {
                TrayIconEvent::Click { button: MouseButton::Left, button_state: MouseButtonState::Up, .. }
                | TrayIconEvent::DoubleClick { button: MouseButton::Left, .. } => v.push(Acao::Abrir),
                _ => {}
            }
        }
        while let Ok(e) = MenuEvent::receiver().try_recv() {
            if e.id == *self.abrir.id() {
                v.push(Acao::Abrir);
            } else if e.id == *self.sair.id() {
                v.push(Acao::Sair);
            } else if e.id == *self.auto.id() {
                v.push(Acao::Autoinicio(self.auto.is_checked()));
            }
        }
        v
    }
}

fn abrir_run(acesso: windows::Win32::System::Registry::REG_SAM_FLAGS) -> Option<HKEY> {
    let mut k = HKEY::default();
    unsafe { RegOpenKeyExW(HKEY_CURRENT_USER, RUN_KEY, None, acesso, &mut k).ok().ok()? };
    Some(k)
}

pub fn autoinicio_ativo() -> bool {
    if em_teste() {
        return FALSO.load(std::sync::atomic::Ordering::Relaxed);
    }
    let Some(k) = abrir_run(KEY_READ) else { return false };
    let ok = unsafe { RegQueryValueExW(k, RUN_VALUE, None, None, None, None).is_ok() };
    unsafe {
        let _ = RegCloseKey(k);
    }
    ok
}

pub fn definir_autoinicio(ligar: bool) {
    if em_teste() {
        FALSO.store(ligar, std::sync::atomic::Ordering::Relaxed);
        return;
    }
    let Some(k) = abrir_run(KEY_SET_VALUE) else { return };
    unsafe {
        if ligar {
            if let Ok(exe) = std::env::current_exe() {
                let cmd = format!("\"{}\" --bandeja", exe.display());
                let wide: Vec<u16> = cmd.encode_utf16().chain(Some(0)).collect();
                let bytes = std::slice::from_raw_parts(wide.as_ptr() as *const u8, wide.len() * 2);
                let _ = RegSetValueExW(k, RUN_VALUE, None, REG_SZ, Some(bytes));
            }
        } else {
            let _ = RegDeleteValueW(k, RUN_VALUE);
        }
        let _ = RegCloseKey(k);
    }
}
