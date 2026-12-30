//! O que fala com o Windows: diálogos, Lixeira, área de transferência, arrastar arquivo e
//! espaço em disco. As travas do modo de teste ficam aqui.

use std::cell::RefCell;
use std::path::{Path, PathBuf};

use windows::Win32::Foundation::*;
use windows::Win32::System::Com::{CLSCTX_ALL, COINIT_APARTMENTTHREADED, CoCreateInstance, CoInitializeEx, CoTaskMemFree};
use windows::Win32::System::Ole::RevokeDragDrop;
use windows::Win32::UI::Shell::*;
use windows::Win32::UI::WindowsAndMessaging::WM_DROPFILES;
use windows::core::{HSTRING, w};

use crate::em_teste;
use crate::formato::Formato;

pub const DISCO_CHEIO: &str = "o disco está cheio";

/// Mensagem em português para um erro de arquivo.
pub fn erro_disco(e: &std::io::Error) -> String {
    match e.raw_os_error() {
        Some(112 | 39) => DISCO_CHEIO.into(),
        Some(5 | 19) => "o Windows não deixou mexer nesse arquivo ou pasta".into(),
        Some(32 | 33) => "o arquivo está aberto em outro programa".into(),
        Some(2) => "o arquivo não existe mais".into(),
        Some(3 | 15 | 21 | 53 | 67) => "a pasta não existe ou o disco não está ligado".into(),
        Some(80 | 183) => "já existe um arquivo com esse nome".into(),
        Some(123 | 206) => "o nome ou o caminho não é aceito pelo Windows".into(),
        _ => format!("erro ao mexer no arquivo ({e})"),
    }
}

fn de_teste(var: &str) -> Option<PathBuf> {
    std::env::var_os(var).filter(|v| !v.is_empty()).map(PathBuf::from)
}

// ---------------------------------------------------------------- pastas e disco

/// "Gravações de som" dentro de Documentos. Não cria nada.
pub fn pasta_padrao() -> PathBuf {
    const NOME: &str = "Gravações de som";
    if em_teste() {
        return fluent::data_dir("gravador-de-som").join(NOME);
    }
    let doc = unsafe {
        SHGetKnownFolderPath(&FOLDERID_Documents, KNOWN_FOLDER_FLAG(0), None).ok().and_then(|p| {
            let s = p.to_string().ok();
            CoTaskMemFree(Some(p.0 as *const _));
            s
        })
    };
    doc.map(PathBuf::from).unwrap_or_else(|| fluent::data_dir("gravador-de-som")).join(NOME)
}

/// A pasta, ou a primeira acima dela que já existe.
fn existente(p: &Path) -> &Path {
    p.ancestors().find(|a| a.is_dir()).unwrap_or(p)
}

pub fn espaco_livre(p: &Path) -> Option<u64> {
    use windows::Win32::Storage::FileSystem::GetDiskFreeSpaceExW;
    let mut n = 0u64;
    unsafe { GetDiskFreeSpaceExW(&HSTRING::from(existente(p).as_os_str()), Some(&mut n), None, None) }.ok()?;
    Some(n)
}

/// Mesmo disco: mover não ocupa espaço novo.
pub fn mesmo_disco(a: &Path, b: &Path) -> bool {
    let d = |p: &Path| std::path::absolute(p).ok().and_then(|p| p.components().next().map(|c| c.as_os_str().to_ascii_lowercase()));
    d(a).is_some() && d(a) == d(b)
}

/// Cria a pasta e confere se dá para gravar nela.
pub fn gravavel(dir: &Path) -> Result<(), String> {
    std::fs::create_dir_all(dir).map_err(|e| erro_disco(&e))?;
    let p = dir.join(format!(".gravando-prova-{}", std::process::id()));
    std::fs::write(&p, b"").map_err(|e| erro_disco(&e))?;
    std::fs::remove_file(&p).map_err(|e| erro_disco(&e))
}

/// Muda de lugar sem nunca trocar um arquivo que já existe.
pub fn mover(de: &Path, para: &Path) -> std::io::Result<()> {
    use windows::Win32::Storage::FileSystem::{MOVEFILE_COPY_ALLOWED, MOVEFILE_WRITE_THROUGH, MoveFileExW};
    unsafe { MoveFileExW(&HSTRING::from(de.as_os_str()), &HSTRING::from(para.as_os_str()), MOVEFILE_COPY_ALLOWED | MOVEFILE_WRITE_THROUGH) }
        .map_err(|_| std::io::Error::last_os_error())
}

/// Grava um arquivo pequeno inteiro ou nada.
pub fn gravar_inteiro(p: &Path, b: &[u8]) -> std::io::Result<()> {
    let t = p.with_extension("tmp");
    std::fs::write(&t, b)?;
    std::fs::rename(&t, p)
}

// ---------------------------------------------------------------- diálogos

/// Lista vazia = a pessoa cancelou. Em teste aceita vários caminhos separados por `|`.
pub fn escolhe_abrir(w: &slint::Window) -> Vec<PathBuf> {
    if em_teste() {
        let v = std::env::var("GRAVADOR_TESTE_ABRIR").unwrap_or_default();
        return v.split('|').filter(|s| !s.is_empty()).map(PathBuf::from).collect();
    }
    rfd::FileDialog::new()
        .set_parent(&w.window_handle())
        .set_title("Importar gravações")
        .add_filter("Arquivos de som", &crate::biblioteca::EXTENSOES)
        .add_filter("Todos os arquivos", &["*"])
        .pick_files()
        .unwrap_or_default()
}

/// Devolve o caminho já com a extensão do formato.
/// `None` = a pessoa cancelou.
pub fn escolhe_salvar(w: &slint::Window, nome: &str, f: Formato) -> Option<PathBuf> {
    let p = if em_teste() {
        de_teste("GRAVADOR_TESTE_SALVAR")?
    } else {
        rfd::FileDialog::new()
            .set_parent(&w.window_handle())
            .set_title("Exportar gravação")
            .add_filter(f.nome(), &[f.ext()])
            .set_file_name(format!("{nome}.{}", f.ext()))
            .save_file()?
    };
    if p.extension().is_some_and(|e| e.eq_ignore_ascii_case(f.ext())) {
        return Some(p);
    }
    // O Windows só pergunta sobre o nome digitado; com a extensão certa ele pode já existir.
    let mut n = p.file_name()?.to_os_string();
    n.push(format!(".{}", f.ext()));
    let q = p.with_file_name(n);
    if q.exists() && !em_teste() {
        let r = rfd::MessageDialog::new()
            .set_parent(&w.window_handle())
            .set_level(rfd::MessageLevel::Warning)
            .set_title("Exportar gravação")
            .set_description(format!("{} já existe. Quer substituir?", q.display()))
            .set_buttons(rfd::MessageButtons::YesNo)
            .show();
        if r != rfd::MessageDialogResult::Yes {
            return None;
        }
    }
    Some(q)
}

pub fn escolhe_pasta(w: &slint::Window) -> Option<PathBuf> {
    if em_teste() {
        return de_teste("GRAVADOR_TESTE_PASTA");
    }
    rfd::FileDialog::new().set_parent(&w.window_handle()).set_title("Pasta das gravações").pick_folder()
}

// ---------------------------------------------------------------- Explorador e Lixeira

/// Abre uma pasta ou uma página das Configurações.
pub fn abrir(alvo: &str) {
    use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;
    if em_teste() {
        return;
    }
    unsafe {
        ShellExecuteW(None, w!("open"), &HSTRING::from(alvo), None, None, SW_SHOWNORMAL);
    }
}

/// Mostra o arquivo já selecionado no Explorador.
pub fn mostrar_na_pasta(p: &Path) {
    if em_teste() {
        return;
    }
    unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        let id = ILCreateFromPathW(&HSTRING::from(p.as_os_str()));
        if !id.is_null() {
            let _ = SHOpenFolderAndSelectItems(id, None, 0);
            ILFree(Some(id));
        }
    }
}

/// Manda para a Lixeira. Num disco sem Lixeira o Windows pergunta antes de apagar de vez.
/// Chame numa thread própria: usa COM de apartamento e pode demorar.
pub fn para_lixeira(p: &Path) -> Result<(), String> {
    if em_teste() {
        // Em teste a "Lixeira" é uma pasta dentro dos dados do app.
        let l = fluent::data_dir("gravador-de-som").join("lixeira-de-teste");
        std::fs::create_dir_all(&l).map_err(|e| erro_disco(&e))?;
        let n = p.file_name().ok_or("arquivo sem nome")?.to_string_lossy().into_owned();
        let alvo = (0..1000).map(|i| l.join(if i == 0 { n.clone() } else { format!("{i}-{n}") })).find(|q| !q.exists());
        return std::fs::rename(p, alvo.ok_or("lixeira de teste cheia")?).map_err(|e| erro_disco(&e));
    }
    let r = unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        (|| -> windows::core::Result<bool> {
            let op: IFileOperation = CoCreateInstance(&FileOperation, None, CLSCTX_ALL)?;
            op.SetOperationFlags(FOF_ALLOWUNDO | FOFX_RECYCLEONDELETE | FOF_NOCONFIRMATION | FOF_WANTNUKEWARNING)?;
            let item: IShellItem = SHCreateItemFromParsingName(&HSTRING::from(p.as_os_str()), None)?;
            op.DeleteItem(&item, None)?;
            op.PerformOperations()?;
            Ok(!op.GetAnyOperationsAborted()?.as_bool())
        })()
    };
    match r {
        Ok(true) if !p.exists() => Ok(()),
        Ok(_) => Err("o Windows não mandou o arquivo para a Lixeira".into()),
        Err(e) => Err(e.message()),
    }
}

// ---------------------------------------------------------------- área de transferência

/// Copia o arquivo, como o Ctrl+C do Explorador.
pub fn copiar_arquivo(w: &slint::Window, p: &Path) -> Result<(), String> {
    use std::os::windows::ffi::OsStrExt;
    use windows::Win32::System::DataExchange::{CloseClipboard, EmptyClipboard, OpenClipboard, SetClipboardData};
    use windows::Win32::System::Memory::{GMEM_MOVEABLE, GMEM_ZEROINIT, GlobalAlloc, GlobalLock, GlobalUnlock};
    if em_teste() {
        return if p.is_file() { Ok(()) } else { Err("o arquivo não existe mais".into()) };
    }
    let nome: Vec<u16> = p.as_os_str().encode_wide().chain([0, 0]).collect();
    let cab = size_of::<DROPFILES>();
    (|| unsafe {
        let m = GlobalAlloc(GMEM_MOVEABLE | GMEM_ZEROINIT, cab + nome.len() * 2)?;
        let d = GlobalLock(m) as *mut u8;
        if d.is_null() {
            let _ = GlobalFree(Some(m));
            return Err(windows_core::Error::from_win32());
        }
        std::ptr::write_unaligned(d as *mut DROPFILES, DROPFILES { pFiles: cab as u32, fWide: true.into(), ..Default::default() });
        std::ptr::copy_nonoverlapping(nome.as_ptr() as *const u8, d.add(cab), nome.len() * 2);
        let _ = GlobalUnlock(m);
        let r = OpenClipboard(hwnd(w)).and_then(|_| {
            let r = EmptyClipboard().and_then(|_| SetClipboardData(15, Some(HANDLE(m.0)))); // CF_HDROP
            let _ = CloseClipboard();
            r
        });
        if r.is_err() {
            let _ = GlobalFree(Some(m));
        }
        r.map(|_| ())
    })()
    .map_err(|e| format!("a área de transferência está ocupada ({})", e.message()))
}

// ---------------------------------------------------------------- janela

pub fn hwnd(w: &slint::Window) -> Option<HWND> {
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};
    let h = w.window_handle();
    match h.window_handle().ok()?.as_raw() {
        RawWindowHandle::Win32(h) => Some(HWND(h.hwnd.get() as *mut _)),
        _ => None,
    }
}

type Soltou = Box<dyn Fn(Vec<PathBuf>)>;

thread_local! {
    static SOLTOU: RefCell<Option<Soltou>> = const { RefCell::new(None) };
}

/// Aceita arquivos arrastados do Explorador. O Slint não repassa isso, então a janela recebe
/// `WM_DROPFILES` direto do Windows.
pub fn aceita_arquivos(w: &slint::Window, f: impl Fn(Vec<PathBuf>) + 'static) {
    unsafe extern "system" fn trata(h: HWND, m: u32, wp: WPARAM, lp: LPARAM, _: usize, _: usize) -> LRESULT {
        unsafe {
            if m == WM_DROPFILES {
                use std::os::windows::ffi::OsStringExt;
                let drop = HDROP(wp.0 as *mut _);
                let v: Vec<PathBuf> = (0..DragQueryFileW(drop, u32::MAX, None))
                    .map(|i| {
                        let mut b = vec![0u16; DragQueryFileW(drop, i, None) as usize + 1];
                        let n = DragQueryFileW(drop, i, Some(&mut b)) as usize;
                        PathBuf::from(std::ffi::OsString::from_wide(&b[..n.min(b.len())]))
                    })
                    .collect();
                DragFinish(drop);
                slint::Timer::single_shot(std::time::Duration::ZERO, move || {
                    SOLTOU.with_borrow(|f| {
                        if let Some(f) = f {
                            f(v)
                        }
                    })
                });
                return LRESULT(0);
            }
            DefSubclassProc(h, m, wp, lp)
        }
    }
    let Some(h) = hwnd(w) else { return };
    SOLTOU.set(Some(Box::new(f)));
    unsafe {
        // O winit registra o próprio alvo OLE, que ganharia do WM_DROPFILES e ignoraria o arquivo.
        let _ = RevokeDragDrop(h);
        let _ = SetWindowSubclass(h, Some(trata), 1, 0);
        DragAcceptFiles(h, true);
    }
}

/// Enquanto grava, o computador não dorme sozinho. Vale só para a thread que chama.
pub fn acordado(sim: bool) {
    use windows::Win32::System::Power::{ES_CONTINUOUS, ES_SYSTEM_REQUIRED, SetThreadExecutionState};
    if !em_teste() {
        unsafe {
            SetThreadExecutionState(if sim { ES_CONTINUOUS | ES_SYSTEM_REQUIRED } else { ES_CONTINUOUS });
        }
    }
}
