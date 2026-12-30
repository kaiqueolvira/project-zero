//! O que fala com o Windows: diálogos, Lixeira, área de transferência, impressora, papel de
//! parede, codecs e outros programas. É aqui que ficam as travas do modo de teste.

use crate::arq;
use paint_motor::Img;
use paint_motor::impressao::{Leiaute, Pagina, leiaute};
use std::cell::RefCell;
use std::path::{Path, PathBuf};
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::Storage::Xps::{AbortDoc, DOCINFOW, EndDoc, EndPage, StartDocW, StartPage};
use windows::Win32::System::Com::*;
use windows::Win32::System::Memory::{GlobalLock, GlobalUnlock};
use windows::Win32::System::Ole::RevokeDragDrop;
use windows::Win32::UI::Controls::Dialogs::*;
use windows::Win32::UI::Shell::*;
use windows::Win32::UI::WindowsAndMessaging::{SW_SHOWNORMAL, WM_DROPFILES};
use windows::core::{HSTRING, PCWSTR, w};

/// Nada no computador pode mudar: aberto pelo `palco` ou rodando os testes.
pub fn protegido() -> bool {
    cfg!(test) || fluent::em_teste()
}
fn de_teste(var: &str) -> Option<PathBuf> {
    std::env::var_os(var).filter(|v| !v.is_empty()).map(PathBuf::from)
}

/// COM ligado nesta thread enquanto existir.
pub struct Com(bool);
impl Com {
    pub fn novo() -> Com {
        Com(unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED).is_ok() })
    }
}
impl Drop for Com {
    fn drop(&mut self) {
        if self.0 {
            unsafe { CoUninitialize() };
        }
    }
}

/// Deixa a thread atual ceder a vez para a interface.
pub fn em_segundo_plano() {
    use windows::Win32::System::Threading::{GetCurrentThread, SetThreadPriority, THREAD_PRIORITY_BELOW_NORMAL};
    unsafe {
        let _ = SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_BELOW_NORMAL);
    }
}

pub fn hwnd(w: &slint::Window) -> Option<HWND> {
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};
    let h = w.window_handle();
    match h.window_handle().ok()?.as_raw() {
        RawWindowHandle::Win32(h) => Some(HWND(h.hwnd.get() as *mut _)),
        _ => None,
    }
}

// ------------------------------------------------------------ diálogos

/// `None` = a pessoa cancelou.
pub fn escolhe_abrir(w: &slint::Window) -> Option<PathBuf> {
    if protegido() {
        return de_teste("FOTOS_TESTE_ABRIR");
    }
    let todas: Vec<&str> = arq::IMAGENS.into_iter().chain(arq::PELO_WINDOWS).chain(arq::VIDEOS).collect();
    rfd::FileDialog::new()
        .set_parent(&w.window_handle())
        .set_title("Abrir foto ou vídeo")
        .add_filter("Fotos e vídeos", &todas)
        .add_filter("Todos os arquivos", &["*"])
        .pick_file()
}
pub fn escolhe_pasta(w: &slint::Window) -> Option<PathBuf> {
    if protegido() {
        return de_teste("FOTOS_TESTE_PASTA");
    }
    rfd::FileDialog::new().set_parent(&w.window_handle()).set_title("Escolha uma pasta para a galeria").pick_folder()
}
/// Caminho escolhido e se a pessoa já disse, no diálogo, que pode trocar o que existe lá.
pub fn escolhe_salvar(w: &slint::Window, sugestao: &Path, nome: &str, exts: &[&str]) -> Option<(PathBuf, bool)> {
    let completa = |p: PathBuf| {
        if exts.contains(&arq::extensao(&p).as_str()) {
            return p;
        }
        let mut s = p.into_os_string();
        s.push(".");
        s.push(exts[0]);
        s.into()
    };
    if protegido() {
        return de_teste("FOTOS_TESTE_SALVAR").map(|p| (completa(p), false));
    }
    let mut d = rfd::FileDialog::new().set_parent(&w.window_handle()).set_title("Salvar uma cópia").add_filter(nome, exts).set_file_name(arq::nome(sugestao));
    if let Some(p) = sugestao.parent() {
        d = d.set_directory(p);
    }
    let p = d.save_file()?;
    let q = completa(p.clone());
    // O Windows só perguntou sobre o nome digitado: se ele mudou, ninguém autorizou a troca.
    let vale = q == p;
    Some((q, vale))
}

// ------------------------------------------------------------ codecs do Windows

/// Imagem pelos codecs do Windows (HEIC, AVIF, JPEG XR, RAW...). Precisa de COM na thread.
pub fn le_pelo_windows(p: &Path) -> Result<Img, String> {
    use windows::Win32::Graphics::Imaging::*;
    let _com = Com::novo();
    let txt = |e: windows::core::Error| format!("código {:#010x}", e.code().0);
    unsafe {
        let f: IWICImagingFactory = CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER).map_err(txt)?;
        let d = f.CreateDecoderFromFilename(&HSTRING::from(p), None, GENERIC_READ, WICDecodeMetadataCacheOnDemand).map_err(txt)?;
        let q = d.GetFrame(0).map_err(txt)?;
        let c = f.CreateFormatConverter().map_err(txt)?;
        c.Initialize(&q, &GUID_WICPixelFormat32bppRGBA, WICBitmapDitherTypeNone, None, 0., WICBitmapPaletteTypeCustom).map_err(txt)?;
        let (mut w, mut h) = (0, 0);
        c.GetSize(&mut w, &mut h).map_err(txt)?;
        paint_motor::tamanho_ok(w as i64, h as i64)?;
        let mut b = vec![0u8; w as usize * h as usize * 4];
        c.CopyPixels(std::ptr::null(), w * 4, &mut b).map_err(txt)?;
        Img::de_bytes(w as i32, h as i32, &b).ok_or_else(|| "imagem vazia".into())
    }
}

/// Quadro de um vídeo, pela miniatura do próprio Windows.
pub fn quadro_de_video(p: &Path, lado: i32) -> Option<Img> {
    unsafe {
        let f: IShellItemImageFactory = SHCreateItemFromParsingName(&HSTRING::from(p), None).ok()?;
        let hbm = f.GetImage(SIZE { cx: lado, cy: lado }, SIIGBF_BIGGERSIZEOK | SIIGBF_THUMBNAILONLY).ok()?;
        let mut bm = BITMAP::default();
        let mut r = None;
        if GetObjectW(hbm.into(), size_of::<BITMAP>() as i32, Some(&mut bm as *mut _ as *mut _)) != 0 {
            let (w, h) = (bm.bmWidth, bm.bmHeight.abs());
            if paint_motor::tamanho_ok(w as i64, h as i64).is_ok() && w <= 4096 && h <= 4096 {
                let mut info = BITMAPINFO {
                    bmiHeader: BITMAPINFOHEADER { biSize: size_of::<BITMAPINFOHEADER>() as u32, biWidth: w, biHeight: -h, biPlanes: 1, biBitCount: 32, biCompression: BI_RGB.0, ..Default::default() },
                    ..Default::default()
                };
                let mut b = vec![0u8; w as usize * h as usize * 4];
                let dc = CreateCompatibleDC(None);
                let n = GetDIBits(dc, hbm, 0, h as u32, Some(b.as_mut_ptr() as *mut _), &mut info, DIB_RGB_COLORS);
                let _ = DeleteDC(dc);
                if n != 0 {
                    b.as_chunks_mut::<4>().0.iter_mut().for_each(|p| *p = [p[2], p[1], p[0], 255]);
                    r = Img::de_bytes(w, h, &b);
                }
            }
        }
        let _ = DeleteObject(hbm.into());
        r
    }
}

// ------------------------------------------------------------ Lixeira

/// Vigia a operação: se o Windows for apagar de vez (pendrive e rede não têm Lixeira), recusa.
/// É um objeto COM fixo, sem estado: por isso a contagem de referências não faz nada.
mod vigia {
    use super::*;
    use std::ffi::c_void;
    use windows::core::{GUID, HRESULT, IUnknown, IUnknown_Vtbl, Interface};

    type Eu = *mut c_void;
    const FAZ: HRESULT = HRESULT(0);

    unsafe extern "system" fn consulta(eu: Eu, iid: *const GUID, saida: *mut *mut c_void) -> HRESULT {
        unsafe {
            if iid.is_null() || saida.is_null() {
                return E_POINTER;
            }
            let serve = *iid == IUnknown::IID || *iid == IFileOperationProgressSink::IID;
            *saida = if serve { eu } else { std::ptr::null_mut() };
            if serve { FAZ } else { E_NOINTERFACE }
        }
    }
    unsafe extern "system" fn conta(_: Eu) -> u32 {
        1
    }
    unsafe extern "system" fn nada(_: Eu) -> HRESULT {
        FAZ
    }
    unsafe extern "system" fn fim(_: Eu, _: HRESULT) -> HRESULT {
        FAZ
    }
    unsafe extern "system" fn antes_nome(_: Eu, _: u32, _: Eu, _: PCWSTR) -> HRESULT {
        FAZ
    }
    unsafe extern "system" fn depois_nome(_: Eu, _: u32, _: Eu, _: PCWSTR, _: HRESULT, _: Eu) -> HRESULT {
        FAZ
    }
    unsafe extern "system" fn antes_leva(_: Eu, _: u32, _: Eu, _: Eu, _: PCWSTR) -> HRESULT {
        FAZ
    }
    unsafe extern "system" fn depois_leva(_: Eu, _: u32, _: Eu, _: Eu, _: PCWSTR, _: HRESULT, _: Eu) -> HRESULT {
        FAZ
    }
    pub unsafe extern "system" fn antes_apaga(_: Eu, sinais: u32, _: Eu) -> HRESULT {
        if vai_para_a_lixeira(sinais) { FAZ } else { E_ABORT }
    }
    unsafe extern "system" fn depois_apaga(_: Eu, _: u32, _: Eu, _: HRESULT, _: Eu) -> HRESULT {
        FAZ
    }
    unsafe extern "system" fn depois_novo(_: Eu, _: u32, _: Eu, _: PCWSTR, _: PCWSTR, _: u32, _: HRESULT, _: Eu) -> HRESULT {
        FAZ
    }
    unsafe extern "system" fn anda(_: Eu, _: u32, _: u32) -> HRESULT {
        FAZ
    }

    static TABELA: IFileOperationProgressSink_Vtbl = IFileOperationProgressSink_Vtbl {
        base__: IUnknown_Vtbl { QueryInterface: consulta, AddRef: conta, Release: conta },
        StartOperations: nada,
        FinishOperations: fim,
        PreRenameItem: antes_nome,
        PostRenameItem: depois_nome,
        PreMoveItem: antes_leva,
        PostMoveItem: depois_leva,
        PreCopyItem: antes_leva,
        PostCopyItem: depois_leva,
        PreDeleteItem: antes_apaga,
        PostDeleteItem: depois_apaga,
        PreNewItem: antes_nome,
        PostNewItem: depois_novo,
        UpdateProgress: anda,
        ResetTimer: nada,
        PauseTimer: nada,
        ResumeTimer: nada,
    };
    #[allow(dead_code)] // só o COM lê, pelo ponteiro
    struct Objeto(&'static IFileOperationProgressSink_Vtbl);
    static OBJETO: Objeto = Objeto(&TABELA);

    pub fn novo() -> IFileOperationProgressSink {
        // Um ponteiro para um objeto COM é um ponteiro para o ponteiro da tabela.
        unsafe { IFileOperationProgressSink::from_raw(&OBJETO as *const Objeto as *mut c_void) }
    }
}
fn vai_para_a_lixeira(sinais: u32) -> bool {
    sinais & TSF_DELETE_RECYCLE_IF_POSSIBLE.0 as u32 != 0
}

/// Manda para a Lixeira (a pessoa já confirmou). Nunca apaga de vez. Roda fora da interface.
/// Devolve os que foram e, se algum ficou, o motivo.
pub fn lixeira(v: &[PathBuf]) -> (Vec<PathBuf>, Option<String>) {
    if protegido() {
        // Em teste a "Lixeira" é uma pasta nos dados do app.
        let l = if cfg!(test) { v.first().and_then(|p| p.parent()).unwrap_or(Path::new(".")).join("lixeira-de-teste") } else { fluent::data_dir("fotos").join("lixeira-de-teste") };
        let _ = std::fs::create_dir_all(&l);
        let foi: Vec<PathBuf> = v.iter().filter(|p| std::fs::rename(p, arq::nome_livre(&l.join(arq::nome(p)))).is_ok()).cloned().collect();
        let erro = (foi.len() < v.len()).then(|| "Alguns arquivos não puderam sair do lugar.".to_string());
        return (foi, erro);
    }
    let _com = Com::novo();
    let r = unsafe {
        (|| -> windows::core::Result<()> {
            let op: IFileOperation = CoCreateInstance(&FileOperation, None, CLSCTX_ALL)?;
            op.SetOperationFlags(FOF_ALLOWUNDO | FOFX_RECYCLEONDELETE | FOF_NOCONFIRMATION | FOF_WANTNUKEWARNING)?;
            let vigia = vigia::novo();
            for p in v {
                if let Ok(i) = SHCreateItemFromParsingName::<_, _, IShellItem>(&HSTRING::from(p.as_path()), None) {
                    op.DeleteItem(&i, &vigia)?;
                }
            }
            op.PerformOperations()
        })()
    };
    let foi: Vec<PathBuf> = v.iter().filter(|p| !p.exists()).cloned().collect();
    let erro = (foi.len() < v.len()).then(|| match r {
        Err(e) if e.code() != E_ABORT && e.code() != ERROR_CANCELLED.to_hresult() => format!("O Windows recusou: {}", e.message()),
        _ => "O arquivo está em uso ou esta unidade não tem Lixeira. Nada foi apagado de vez.".into(),
    });
    (foi, erro)
}

// ------------------------------------------------------------ outros programas

/// Mostra o arquivo selecionado no Explorador.
pub fn mostra_na_pasta(p: &Path) -> Result<(), String> {
    if !p.exists() {
        return Err("O arquivo não está mais neste lugar.".into());
    }
    if protegido() {
        return Ok(());
    }
    let _com = Com::novo();
    unsafe {
        let mut id = std::ptr::null_mut();
        SHParseDisplayName(&HSTRING::from(p), None, &mut id, 0, None).map_err(|e| e.message())?;
        let r = SHOpenFolderAndSelectItems(id, None, 0).map_err(|e| e.message());
        CoTaskMemFree(Some(id as *const _));
        r
    }
}

/// Abre o vídeo no nosso Media Player (o exe ao lado) ou, sem ele, no programa padrão.
pub fn abre_video(p: &Path) -> Result<&'static str, String> {
    if !p.exists() {
        return Err("O arquivo não está mais neste lugar.".into());
    }
    let nosso = std::env::current_exe().ok().and_then(|e| e.parent().map(|d| d.join("media-player.exe"))).filter(|e| e.is_file());
    let onde = if nosso.is_some() { "Media Player" } else { "programa padrão" };
    if protegido() {
        return Ok(onde);
    }
    if let Some(e) = nosso {
        return std::process::Command::new(e).arg(p).spawn().map(|_| onde).map_err(|e| e.to_string());
    }
    let r = unsafe { ShellExecuteW(None, w!("open"), &HSTRING::from(p), None, None, SW_SHOWNORMAL) };
    if r.0 as usize > 32 { Ok(onde) } else { Err("Nenhum programa deste computador abre este vídeo.".into()) }
}

// ------------------------------------------------------------ compartilhar

thread_local! {
    /// O painel lê os dados depois que a função volta: a ligação precisa continuar viva.
    static PAINEL: RefCell<Option<(windows::ApplicationModel::DataTransfer::DataTransferManager, i64)>> = const { RefCell::new(None) };
}

pub type ArquivoWin = windows::core::AgileReference<windows::Storage::StorageFile>;

/// Espera o Windows: chame fora da interface.
pub fn prepara_compartilhar(v: &[PathBuf]) -> Result<Vec<ArquivoWin>, String> {
    if protegido() {
        return Ok(vec![]);
    }
    let _com = Com::novo();
    v.iter()
        .map(|p| windows::Storage::StorageFile::GetFileFromPathAsync(&HSTRING::from(p.as_path())).and_then(|o| o.get()).and_then(|f| ArquivoWin::new(&f)).map_err(|e| e.message()))
        .collect()
}

/// Abre o painel de compartilhar do Windows.
pub fn compartilha(w: &slint::Window, arqs: Vec<ArquivoWin>) -> Result<(), String> {
    use windows::ApplicationModel::DataTransfer::{DataRequestedEventArgs, DataTransferManager};
    use windows::Foundation::TypedEventHandler;
    use windows::Storage::IStorageItem;
    use windows::core::Interface;
    if protegido() {
        return Ok(());
    }
    let dono = hwnd(w).ok_or("a janela ainda não está pronta")?;
    let faz = || -> windows::core::Result<()> {
        unsafe {
            let fab: IDataTransferManagerInterop = windows::core::factory::<DataTransferManager, IDataTransferManagerInterop>()?;
            let m: DataTransferManager = fab.GetForWindow(dono)?;
            if let Some((velho, t)) = PAINEL.take() {
                let _ = velho.RemoveDataRequested(t);
            }
            let t = m.DataRequested(&TypedEventHandler::<DataTransferManager, DataRequestedEventArgs>::new(move |_, a| {
                let Some(a) = a.as_ref() else { return Ok(()) };
                let d = a.Request()?.Data()?;
                let mut itens: Vec<Option<IStorageItem>> = vec![];
                for q in &arqs {
                    itens.push(Some(q.resolve()?.cast()?));
                }
                if let Some(q) = arqs.first() {
                    d.Properties()?.SetTitle(&q.resolve()?.Name()?)?;
                }
                let lista: windows_collections::IIterable<IStorageItem> = itens.into();
                d.SetStorageItemsReadOnly(&lista)
            }))?;
            PAINEL.set(Some((m, t)));
            fab.ShowShareUIForWindow(dono)
        }
    };
    faz().map_err(|e| e.message())
}

// ------------------------------------------------------------ área de transferência

pub fn copia_img(i: &Img) -> Result<(), String> {
    if protegido() {
        return Ok(());
    }
    let d = arboard::ImageData { width: i.w as usize, height: i.h as usize, bytes: i.bytes().into() };
    arboard::Clipboard::new().and_then(|mut c| c.set_image(d)).map_err(|e| format!("Não deu para copiar: {e}"))
}
pub fn copia_txt(s: &str) -> Result<(), String> {
    if protegido() {
        return Ok(());
    }
    arboard::Clipboard::new().and_then(|mut c| c.set_text(s)).map_err(|e| format!("Não deu para copiar: {e}"))
}
pub fn copia_arquivos(v: &[PathBuf]) -> Result<(), String> {
    if protegido() {
        return Ok(());
    }
    arboard::Clipboard::new().and_then(|mut c| c.set().file_list(v)).map_err(|e| format!("Não deu para copiar: {e}"))
}

// ------------------------------------------------------------ arrastar para a janela

type Soltou = Box<dyn Fn(PathBuf)>;

/// Aceita um arquivo arrastado do Explorador. O Slint não repassa isso, então a janela recebe
/// `WM_DROPFILES` direto do Windows.
pub fn aceita_arquivos(w: &slint::Window, f: impl Fn(PathBuf) + 'static) {
    unsafe extern "system" fn trata(h: HWND, m: u32, wp: WPARAM, lp: LPARAM, _: usize, dado: usize) -> LRESULT {
        unsafe {
            if m == WM_DROPFILES {
                let drop = HDROP(wp.0 as *mut _);
                let n = DragQueryFileW(drop, 0, None);
                let mut b = vec![0u16; n as usize + 1];
                DragQueryFileW(drop, 0, Some(&mut b));
                DragFinish(drop);
                b.truncate(n as usize);
                if n > 0 {
                    use std::os::windows::ffi::OsStringExt;
                    let p = PathBuf::from(std::ffi::OsString::from_wide(&b));
                    slint::Timer::single_shot(std::time::Duration::ZERO, move || (*(dado as *const Soltou))(p));
                }
                return LRESULT(0);
            }
            DefSubclassProc(h, m, wp, lp)
        }
    }
    let Some(h) = hwnd(w) else { return };
    unsafe {
        // O winit registra o próprio alvo OLE, que ganharia do WM_DROPFILES e ignoraria o arquivo.
        let _ = RevokeDragDrop(h);
        // Vive até o processo acabar, como a janela.
        let f: &'static Soltou = Box::leak(Box::new(Box::new(f) as Soltou));
        let _ = SetWindowSubclass(h, Some(trata), 1, f as *const Soltou as usize);
        DragAcceptFiles(h, true);
    }
}

// ------------------------------------------------------------ tela de fundo

/// `modo`: 0 preencher, 1 ajustar, 2 centralizar. A pessoa já confirmou.
pub fn tela_de_fundo(p: &Path, modo: i32) -> Result<(), String> {
    if protegido() {
        return Err("No modo de teste a tela de fundo não muda.".into());
    }
    let pos = [DWPOS_FILL, DWPOS_FIT, DWPOS_CENTER][modo.clamp(0, 2) as usize];
    let _com = Com::novo();
    unsafe {
        let d: IDesktopWallpaper = CoCreateInstance(&DesktopWallpaper, None, CLSCTX_LOCAL_SERVER).map_err(|e| e.message())?;
        d.SetPosition(pos).map_err(|e| e.message())?;
        d.SetWallpaper(PCWSTR::null(), &HSTRING::from(p)).map_err(|e| e.message())
    }
}

// ------------------------------------------------------------ impressão

/// Mostra o diálogo do Windows e imprime. `Ok(false)` = cancelado.
pub fn imprime(w: &slint::Window, img: &Img, p: &Pagina, titulo: &str) -> Result<bool, String> {
    if protegido() {
        return Err("No modo de teste nada é impresso.".into());
    }
    unsafe {
        let mut pd = PRINTDLGW { lStructSize: size_of::<PRINTDLGW>() as u32, Flags: PD_RETURNDEFAULT, ..Default::default() };
        // Já abre na orientação escolhida na nossa tela.
        if PrintDlgW(&mut pd).as_bool() && !pd.hDevMode.is_invalid() {
            let m = GlobalLock(pd.hDevMode) as *mut DEVMODEW;
            if !m.is_null() {
                (*m).dmFields |= DM_ORIENTATION;
                (*m).Anonymous1.Anonymous1.dmOrientation = if p.paisagem { 2 } else { 1 };
                let _ = GlobalUnlock(pd.hDevMode);
            }
        }
        pd.hwndOwner = hwnd(w).unwrap_or_default();
        pd.Flags = PD_RETURNDC | PD_NOSELECTION | PD_NOPAGENUMS | PD_USEDEVMODECOPIESANDCOLLATE;
        let ok = PrintDlgW(&mut pd).as_bool();
        let r = if ok {
            imprime_no_dc(pd.hDC, img, p, titulo).map(|_| true)
        } else {
            match CommDlgExtendedError().0 {
                0 => Ok(false),
                e => Err(format!("O diálogo de impressão falhou (código {e:#x}).")),
            }
        };
        if !pd.hDC.is_invalid() {
            let _ = DeleteDC(pd.hDC);
        }
        if !pd.hDevMode.is_invalid() {
            let _ = GlobalFree(Some(pd.hDevMode));
        }
        if !pd.hDevNames.is_invalid() {
            let _ = GlobalFree(Some(pd.hDevNames));
        }
        r
    }
}

unsafe fn imprime_no_dc(dc: HDC, img: &Img, p: &Pagina, titulo: &str) -> Result<(), String> {
    unsafe {
        let cap = |i| GetDeviceCaps(Some(dc), i);
        let papel = (cap(PHYSICALWIDTH) as f32 / cap(LOGPIXELSX) as f32 * 25.4, cap(PHYSICALHEIGHT) as f32 / cap(LOGPIXELSY) as f32 * 25.4);
        if !(papel.0.is_finite() && papel.1.is_finite() && papel.0 > 20. && papel.1 > 20.) {
            return Err("A impressora não informou o tamanho do papel.".into());
        }
        let l: Leiaute = leiaute(papel, p, (img.w, img.h), (96., 96.));
        let (kx, ky) = (cap(LOGPIXELSX) as f32 / 25.4, cap(LOGPIXELSY) as f32 / 25.4);
        let x = |mm: f32| (mm * kx).round() as i32 - cap(PHYSICALOFFSETX);
        let y = |mm: f32| (mm * ky).round() as i32 - cap(PHYSICALOFFSETY);
        // GDI quer BGR; o que é transparente sai no branco do papel.
        let bgr: Vec<[u8; 4]> = img.px.iter().map(|c| paint_motor::img::sobre([255; 4], *c, 255)).map(|c| [c[2], c[1], c[0], 0]).collect();
        let info = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER { biSize: size_of::<BITMAPINFOHEADER>() as u32, biWidth: img.w, biHeight: -img.h, biPlanes: 1, biBitCount: 32, biCompression: BI_RGB.0, ..Default::default() },
            ..Default::default()
        };
        let nome = HSTRING::from(titulo);
        let di = DOCINFOW { cbSize: size_of::<DOCINFOW>() as i32, lpszDocName: PCWSTR(nome.as_ptr()), ..Default::default() };
        if StartDocW(dc, &di) <= 0 {
            return Err("O Windows recusou o trabalho de impressão.".into());
        }
        SetStretchBltMode(dc, HALFTONE);
        let n = if StartPage(dc) > 0 {
            let (ux, uy, ..) = l.util;
            let (dw, dh) = ((l.img.0 * kx).round() as i32, (l.img.1 * ky).round() as i32);
            StretchDIBits(dc, x(ux + l.canto.0), y(uy + l.canto.1), dw, dh, 0, 0, img.w, img.h, Some(bgr.as_ptr() as *const _), &info, DIB_RGB_COLORS, SRCCOPY)
        } else {
            0
        };
        if n == 0 || EndPage(dc) <= 0 {
            AbortDoc(dc);
            return Err("A impressora não aceitou a imagem.".into());
        }
        EndDoc(dc);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::teste::{foto, pasta};

    #[test]
    fn le_pelo_windows_acerta_as_cores() {
        let p = pasta("wic").join("a.png");
        let i = foto(50, 30, 5);
        crate::carrega::tests::grava(&p, &i, None);
        assert!(le_pelo_windows(&p).unwrap() == i);
        std::fs::write(&p, b"nada").unwrap();
        assert!(le_pelo_windows(&p).is_err());
    }

    #[test]
    fn lixeira_de_teste_e_trava() {
        let d = pasta("lixo");
        for n in ["a.jpg", "b.jpg"] {
            std::fs::write(d.join(n), n).unwrap();
        }
        let (foi, erro) = lixeira(&[d.join("a.jpg"), d.join("nao-tem.jpg")]);
        assert_eq!(foi, [d.join("a.jpg")]);
        assert!(erro.is_some() && !d.join("a.jpg").exists() && d.join("b.jpg").exists());
        assert!(d.join("lixeira-de-teste/a.jpg").exists());
        // sem o sinal de Lixeira, a operação de verdade é recusada
        assert!(vai_para_a_lixeira(TSF_DELETE_RECYCLE_IF_POSSIBLE.0 as u32 | 1));
        assert!(!vai_para_a_lixeira(0) && !vai_para_a_lixeira(1));
        // e o objeto responde pela tabela do Windows
        use windows::core::Interface;
        let v = vigia::novo();
        unsafe {
            assert!(v.StartOperations().is_ok() && v.PreDeleteItem(128, None).is_ok());
            assert_eq!(v.PreDeleteItem(0, None).unwrap_err().code(), E_ABORT);
        }
        assert!(v.cast::<windows::core::IUnknown>().is_ok() && v.cast::<IShellItem>().is_err());
    }

    #[test]
    fn nada_sai_do_app_nos_testes() {
        assert!(protegido());
        assert!(tela_de_fundo(Path::new("x"), 0).is_err());
        assert!(copia_txt("x").is_ok() && copia_arquivos(&[]).is_ok());
        assert!(mostra_na_pasta(Path::new("Z:/nao/existe")).is_err());
        assert!(abre_video(Path::new("Z:/nao/existe.mp4")).is_err());
    }
}
