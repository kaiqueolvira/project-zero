//! O que fala com o Windows: diálogos de arquivo, área de transferência, impressora, papel de
//! parede e arrastar arquivo para a janela. É aqui que ficam as travas do modo de teste.

use fluent::em_teste;
use paint_motor::Img;
use paint_motor::arquivo::{self, ABRE, Aberto, Formato};
use paint_motor::impressao::{Leiaute, Pagina, leiaute};
use std::cell::RefCell;
use std::path::{Path, PathBuf};
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::Storage::Xps::{AbortDoc, DOCINFOW, EndDoc, EndPage, StartDocW, StartPage};
use windows::Win32::System::Com::{CLSCTX_INPROC_SERVER, CLSCTX_LOCAL_SERVER, CoCreateInstance, CoTaskMemFree};
use windows::Win32::System::Memory::{GlobalLock, GlobalUnlock};
use windows::Win32::System::Ole::RevokeDragDrop;
use windows::Win32::UI::Controls::Dialogs::*;
use windows::Win32::UI::Shell::*;
use windows::Win32::UI::WindowsAndMessaging::WM_DROPFILES;
use windows::core::{BSTR, HSTRING, PCWSTR};

// ------------------------------------------------------------ diálogos de arquivo

fn de_teste(var: &str) -> Option<PathBuf> {
    std::env::var_os(var).map(PathBuf::from)
}

/// `None` = a pessoa cancelou.
pub fn escolhe_abrir(w: &slint::Window, titulo: &str) -> Option<PathBuf> {
    if em_teste() {
        return de_teste("PAINT_TESTE_ABRIR");
    }
    rfd::FileDialog::new()
        .set_parent(&w.window_handle())
        .set_title(titulo)
        .add_filter("Imagens e projetos", &extensoes())
        .add_filter("Todos os arquivos", &["*"])
        .pick_file()
}

// ------------------------------------------------------------ formatos lidos pelo Windows

/// Formatos que só o Windows sabe ler, e só com a extensão da Microsoft Store instalada
/// (menos o JPEG XR, que vem com ele).
const PELO_WINDOWS: [&str; 7] = ["heic", "heif", "hif", "avif", "jxr", "wdp", "hdp"];

fn extensoes() -> Vec<&'static str> {
    ABRE.into_iter().chain(PELO_WINDOWS).collect()
}
fn extensao(p: &Path) -> String {
    p.extension().map_or_else(String::new, |e| e.to_string_lossy().to_lowercase())
}

/// Abre qualquer arquivo aceito: o que o motor não lê vai para o Windows.
pub fn abre_arquivo(p: &Path) -> Result<Aberto, String> {
    let e = extensao(p);
    if e == "paint" {
        return Err("Este é um projeto do Paint da Microsoft, um formato que ela não documenta. Abra lá e salve como PNG para trazer para cá.".into());
    }
    if !PELO_WINDOWS.contains(&e.as_str()) {
        return arquivo::abre(p);
    }
    // Um PNG com nome de HEIC abre pelo caminho normal.
    if let Ok(a) = arquivo::abre(p) {
        return Ok(a);
    }
    if !p.exists() {
        return Err("O arquivo não existe mais.".into());
    }
    let img = le_pelo_windows(p).map_err(|erro| {
        let falta = match e.as_str() {
            "avif" => "“Extensão de Vídeo AV1” e “Extensões de Imagem HEIF”",
            "heic" | "heif" | "hif" => "“Extensões de Imagem HEIF” e “Extensões de Vídeo HEVC”",
            _ => return format!("O Windows não conseguiu ler o arquivo ({erro})."),
        };
        format!("O Windows não conseguiu ler este {}. Ele precisa das {falta}, da Microsoft Store; se já estão instaladas, o arquivo está danificado ({erro}).", e.to_uppercase())
    })?;
    // Não dá para gravar por cima: salvar pede um nome novo.
    Ok(Aberto { doc: paint_motor::documento::Doc::de_imagem(img, (96., 96.)), formato: None })
}

fn le_pelo_windows(p: &Path) -> Result<Img, String> {
    use windows::Win32::Graphics::Imaging::*;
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

// ------------------------------------------------------------ scanner e câmera (WIA)

/// Abre a janela do Windows para digitalizar. Lista vazia = cancelado. Só por clique da pessoa.
pub fn digitaliza(w: &slint::Window) -> Result<Vec<Img>, String> {
    use windows::Win32::Devices::ImageAcquisition::{IWiaDevMgr2, WIA_S_NO_DEVICE_AVAILABLE, WiaDevMgr2};
    if em_teste() {
        // Página inventada: nenhum aparelho é tocado.
        let mut i = Img::nova(320, 220, [250, 248, 240, 255]);
        for k in 0..6 {
            i.preenche(paint_motor::Ret::novo(30, 30 + k * 28, 260 - k * 24, 10), [60, 60, 70, 255]);
        }
        return Ok(vec![i]);
    }
    let pasta = std::env::temp_dir().join(format!("AppsLimpos-paint-{}", std::process::id()));
    std::fs::create_dir_all(&pasta).map_err(|e| format!("Não deu para criar a pasta temporária: {e}"))?;
    let r = (|| unsafe {
        let m: IWiaDevMgr2 = CoCreateInstance(&WiaDevMgr2, None, CLSCTX_LOCAL_SERVER)
            .map_err(|e| format!("O serviço de scanner do Windows (WIA) não respondeu: {}", e.message()))?;
        let (mut n, mut nomes, mut item) = (0i32, std::ptr::null_mut::<BSTR>(), None);
        let r = m.GetImageDlg(
            0,
            &BSTR::new(),
            hwnd(w).unwrap_or_default(),
            &BSTR::from(pasta.to_string_lossy().as_ref()),
            &BSTR::from("pagina"),
            &mut n,
            &mut nomes,
            &mut item,
        );
        let mut v = Vec::new();
        if !nomes.is_null() {
            v.extend((0..n.max(0) as usize).map(|k| PathBuf::from(std::ptr::read(nomes.add(k)).to_string())));
            CoTaskMemFree(Some(nomes as *const _));
        }
        match r {
            Ok(()) => {}
            Err(e) if e.code() == WIA_S_NO_DEVICE_AVAILABLE => {
                return Err("O Windows não achou nenhum scanner ou câmera ligado neste computador.".into());
            }
            Err(e) if e.code() == ERROR_CANCELLED.to_hresult() || e.code() == E_ABORT => return Ok(vec![]),
            Err(e) => return Err(format!("O aparelho não devolveu a imagem: {}", e.message())),
        }
        // Sem arquivos = a pessoa fechou a janela.
        v.iter().map(|p| arquivo::abre(p).map(|a| a.doc.achatar())).collect::<Result<Vec<_>, String>>()
    })();
    let _ = std::fs::remove_dir_all(&pasta);
    r
}

// ------------------------------------------------------------ compartilhar

thread_local! {
    /// O painel lê os dados depois que a função volta: a ligação precisa continuar viva.
    static PAINEL: RefCell<Option<(windows::ApplicationModel::DataTransfer::DataTransferManager, i64)>> = const { RefCell::new(None) };
}

/// Arquivo do Windows que pode passar de uma linha de execução para outra.
pub type ArquivoWin = windows::core::AgileReference<windows::Storage::StorageFile>;

fn temporarios() -> PathBuf {
    if em_teste() { fluent::data_dir("paint").join("tmp") } else { std::env::temp_dir().join("AppsLimpos-paint") }
}

/// Caminho para a cópia que o outro programa vai ler; as com mais de um dia somem.
pub fn copia_para_compartilhar(nome: &str) -> Result<PathBuf, String> {
    let pasta = temporarios();
    std::fs::create_dir_all(&pasta).map_err(|e| e.to_string())?;
    for e in std::fs::read_dir(&pasta).into_iter().flatten().flatten() {
        let velho = e.metadata().and_then(|m| m.modified()).ok().and_then(|t| t.elapsed().ok()).is_some_and(|t| t.as_secs() > 86_400);
        if velho && e.path().extension().is_some_and(|x| x == "png") {
            let _ = std::fs::remove_file(e.path());
        }
    }
    let base = Path::new(nome).file_stem().map_or_else(|| "Imagem".into(), |n| n.to_string_lossy().into_owned());
    Ok(pasta.join(format!("{base} {}.png", chrono::Local::now().format("%H%M%S%3f"))))
}

/// Prepara o arquivo para o painel. Espera o Windows: fora da linha da interface.
pub fn prepara_compartilhar(p: &Path) -> Result<ArquivoWin, String> {
    windows::Storage::StorageFile::GetFileFromPathAsync(&HSTRING::from(p))
        .and_then(|o| o.get())
        .and_then(|f| ArquivoWin::new(&f))
        .map_err(|e| e.message())
}

/// Abre o painel de compartilhar do Windows com o arquivo.
pub fn compartilha(w: &slint::Window, arq: ArquivoWin) -> Result<(), String> {
    use windows::ApplicationModel::DataTransfer::{DataRequestedEventArgs, DataTransferManager};
    use windows::Foundation::TypedEventHandler;
    use windows::Storage::IStorageItem;
    use windows::Storage::Streams::RandomAccessStreamReference;
    use windows::core::Interface;
    if em_teste() {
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
                let arq = arq.resolve()?;
                let d = a.Request()?.Data()?;
                d.Properties()?.SetTitle(&arq.Name()?)?;
                let item: IStorageItem = arq.cast()?;
                let lista: windows_collections::IIterable<IStorageItem> = vec![Some(item)].into();
                d.SetStorageItemsReadOnly(&lista)?;
                d.SetBitmap(&RandomAccessStreamReference::CreateFromFile(&arq)?)?;
                Ok(())
            }))?;
            PAINEL.set(Some((m, t)));
            fab.ShowShareUIForWindow(dono)
        }
    };
    faz().map_err(|e| e.message())
}

/// Devolve o caminho já com a extensão do formato escolhido.
pub fn escolhe_salvar(w: &slint::Window, nome: &str, f: Formato) -> Option<PathBuf> {
    if em_teste() {
        return de_teste("PAINT_TESTE_SALVAR").map(|p| f.com_extensao(&p));
    }
    let p = rfd::FileDialog::new()
        .set_parent(&w.window_handle())
        .set_title("Salvar como")
        .add_filter(f.nome(), f.extensoes())
        .set_file_name(format!("{nome}.{}", f.extensoes()[0]))
        .save_file()?;
    // O Windows só pergunta sobre o nome digitado; se a extensão mudou o nome, pergunto aqui.
    let q = f.com_extensao(&p);
    if q != p && q.exists() {
        let r = rfd::MessageDialog::new()
            .set_parent(&w.window_handle())
            .set_level(rfd::MessageLevel::Warning)
            .set_title("Salvar como")
            .set_description(format!("{} já existe. Quer substituir?", q.display()))
            .set_buttons(rfd::MessageButtons::YesNo)
            .show();
        if r != rfd::MessageDialogResult::Yes {
            return None;
        }
    }
    Some(q)
}

// ------------------------------------------------------------ área de transferência

thread_local! {
    static TESTE_IMG: RefCell<Option<Img>> = const { RefCell::new(None) };
    static TESTE_TXT: RefCell<String> = const { RefCell::new(String::new()) };
}

pub fn copia_img(i: &Img) -> Result<(), String> {
    if em_teste() {
        TESTE_IMG.set(Some(i.clone()));
        return Ok(());
    }
    let d = arboard::ImageData { width: i.w as usize, height: i.h as usize, bytes: i.bytes().into() };
    arboard::Clipboard::new().and_then(|mut c| c.set_image(d)).map_err(|e| format!("Não deu para copiar: {e}"))
}

/// Imagem da área de transferência, ou o primeiro arquivo de imagem copiado no Explorer.
pub fn cola_img() -> Result<Option<Img>, String> {
    if em_teste() {
        return Ok(TESTE_IMG.with_borrow(|i| i.clone()));
    }
    let mut c = arboard::Clipboard::new().map_err(|e| format!("A área de transferência está ocupada: {e}"))?;
    match c.get_image() {
        Ok(d) => return Ok(Img::de_bytes(d.width as i32, d.height as i32, &d.bytes)),
        Err(arboard::Error::ContentNotAvailable) => {}
        Err(e) => return Err(format!("Não deu para ler a imagem copiada: {e}")),
    }
    match c.get().file_list() {
        Ok(l) => match l.iter().find(|p| extensoes().contains(&extensao(p).as_str())) {
            Some(p) => abre_arquivo(p).map(|a| Some(a.doc.achatar())),
            None => Ok(None),
        },
        Err(_) => Ok(None),
    }
}

pub fn copia_txt(s: &str) -> Result<(), String> {
    if em_teste() {
        TESTE_TXT.set(s.into());
        return Ok(());
    }
    arboard::Clipboard::new().and_then(|mut c| c.set_text(s)).map_err(|e| format!("Não deu para copiar: {e}"))
}

pub fn cola_txt() -> Option<String> {
    if em_teste() {
        return Some(TESTE_TXT.with_borrow(|s| s.clone())).filter(|s| !s.is_empty());
    }
    arboard::Clipboard::new().ok()?.get_text().ok()
}

// ------------------------------------------------------------ janela

pub fn hwnd(w: &slint::Window) -> Option<HWND> {
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};
    let h = w.window_handle();
    match h.window_handle().ok()?.as_raw() {
        RawWindowHandle::Win32(h) => Some(HWND(h.hwnd.get() as *mut _)),
        _ => None,
    }
}

type Soltou = Box<dyn Fn(PathBuf)>;

/// Aceita arquivos arrastados do Explorer. O Slint não repassa isso, então a janela recebe
/// `WM_DROPFILES` direto do Windows. Só vale para esta janela.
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
                    // Fora do tratamento da mensagem: abrir pode mostrar um diálogo.
                    let alvo = dado;
                    slint::Timer::single_shot(std::time::Duration::ZERO, move || (*(alvo as *const Soltou))(p));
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
        let f: Soltou = Box::new(f);
        let f: &'static Soltou = Box::leak(Box::new(f));
        let _ = SetWindowSubclass(h, Some(trata), 1, f as *const Soltou as usize);
        DragAcceptFiles(h, true);
    }
}

// ------------------------------------------------------------ papel de parede

/// `modo`: 0 preencher, 1 lado a lado, 2 centralizar.
pub fn papel_de_parede(p: &Path, modo: i32) -> Result<(), String> {
    if em_teste() {
        return Err("No modo de teste o papel de parede não muda.".into());
    }
    let pos = [DWPOS_FILL, DWPOS_TILE, DWPOS_CENTER][modo.clamp(0, 2) as usize];
    unsafe {
        // O Slint já iniciou o COM nesta thread (winit usa OLE).
        let d: IDesktopWallpaper = CoCreateInstance(&DesktopWallpaper, None, CLSCTX_LOCAL_SERVER).map_err(|e| e.message())?;
        d.SetPosition(pos).map_err(|e| e.message())?;
        d.SetWallpaper(PCWSTR::null(), &HSTRING::from(p)).map_err(|e| e.message())
    }
}

// ------------------------------------------------------------ impressão

/// Papel da impressora padrão em mm (retrato), ou A4 se não der para saber.
pub fn papel_padrao() -> (f32, f32) {
    const A4: (f32, f32) = (210., 297.);
    if em_teste() {
        return A4;
    }
    unsafe {
        let mut pd = PRINTDLGW { lStructSize: size_of::<PRINTDLGW>() as u32, Flags: PD_RETURNDEFAULT | PD_RETURNIC, ..Default::default() };
        if !PrintDlgW(&mut pd).as_bool() {
            return A4;
        }
        let r = papel_do_dc(pd.hDC);
        libera(&pd);
        r.map_or(A4, |(w, h)| (w.min(h), w.max(h)))
    }
}

fn papel_do_dc(dc: HDC) -> Option<(f32, f32)> {
    let c = |i| unsafe { GetDeviceCaps(Some(dc), i) } as f32;
    let r = (c(PHYSICALWIDTH) / c(LOGPIXELSX) * 25.4, c(PHYSICALHEIGHT) / c(LOGPIXELSY) * 25.4);
    (r.0.is_finite() && r.1.is_finite() && r.0 > 20. && r.1 > 20.).then_some(r)
}

unsafe fn libera(pd: &PRINTDLGW) {
    unsafe {
        if !pd.hDC.is_invalid() {
            let _ = DeleteDC(pd.hDC);
        }
        if !pd.hDevMode.is_invalid() {
            let _ = GlobalFree(Some(pd.hDevMode));
        }
        if !pd.hDevNames.is_invalid() {
            let _ = GlobalFree(Some(pd.hDevNames));
        }
    }
}

/// Mostra o diálogo do Windows e imprime. `Ok(false)` = cancelado.
pub fn imprime(w: &slint::Window, img: &Img, dpi: (f32, f32), p: &Pagina, titulo: &str) -> Result<bool, String> {
    if em_teste() {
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
        if !PrintDlgW(&mut pd).as_bool() {
            let e = CommDlgExtendedError();
            libera(&pd);
            return if e.0 == 0 { Ok(false) } else { Err(format!("O diálogo de impressão falhou (código {:#x}).", e.0)) };
        }
        let r = imprime_no_dc(pd.hDC, img, dpi, p, titulo);
        libera(&pd);
        r.map(|_| true)
    }
}

unsafe fn imprime_no_dc(dc: HDC, img: &Img, dpi: (f32, f32), p: &Pagina, titulo: &str) -> Result<(), String> {
    unsafe {
        let papel = papel_do_dc(dc).ok_or("A impressora não informou o tamanho do papel.")?;
        let l: Leiaute = leiaute(papel, p, (img.w, img.h), dpi);
        let cap = |i| GetDeviceCaps(Some(dc), i);
        let (kx, ky) = (cap(LOGPIXELSX) as f32 / 25.4, cap(LOGPIXELSY) as f32 / 25.4);
        let (fx, fy) = (cap(PHYSICALOFFSETX), cap(PHYSICALOFFSETY));
        let x = |mm: f32| (mm * kx).round() as i32 - fx;
        let y = |mm: f32| (mm * ky).round() as i32 - fy;
        // GDI quer BGR; a imagem chega achatada e opaca.
        let bgr: Vec<[u8; 4]> = img.px.iter().map(|c| [c[2], c[1], c[0], 0]).collect();
        let info = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: img.w,
                biHeight: -img.h,
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB.0,
                ..Default::default()
            },
            ..Default::default()
        };
        let nome = HSTRING::from(titulo);
        let di = DOCINFOW { cbSize: size_of::<DOCINFOW>() as i32, lpszDocName: PCWSTR(nome.as_ptr()), ..Default::default() };
        if StartDocW(dc, &di) <= 0 {
            return Err("O Windows recusou o trabalho de impressão.".into());
        }
        SetStretchBltMode(dc, HALFTONE);
        for lin in 0..l.linhas {
            for col in 0..l.colunas {
                if StartPage(dc) <= 0 {
                    AbortDoc(dc);
                    return Err("A impressão foi interrompida.".into());
                }
                let (ux, uy, uw, uh) = l.util;
                SaveDC(dc);
                IntersectClipRect(dc, x(ux), y(uy), x(ux + uw), y(uy + uh));
                let (ix, iy) = (ux + l.canto.0 - col as f32 * uw, uy + l.canto.1 - lin as f32 * uh);
                let (dw, dh) = ((l.img.0 * kx).round() as i32, (l.img.1 * ky).round() as i32);
                let n = StretchDIBits(
                    dc,
                    x(ix),
                    y(iy),
                    dw,
                    dh,
                    0,
                    0,
                    img.w,
                    img.h,
                    Some(bgr.as_ptr() as *const _),
                    &info,
                    DIB_RGB_COLORS,
                    SRCCOPY,
                );
                let _ = RestoreDC(dc, -1);
                if n == 0 || EndPage(dc) <= 0 {
                    AbortDoc(dc);
                    return Err("A impressora não aceitou a imagem.".into());
                }
            }
        }
        EndDoc(dc);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows::Win32::Graphics::Imaging::*;
    use windows::Win32::System::Com::{COINIT_MULTITHREADED, CoInitializeEx};

    fn pasta(n: &str) -> PathBuf {
        let p = std::env::temp_dir().join(format!("paint-teste-{}-{n}", std::process::id()));
        std::fs::create_dir_all(&p).unwrap();
        p
    }

    /// Grava com o próprio Windows, se ele tiver o codificador.
    unsafe fn grava_wic(p: &Path, tipo: &windows::core::GUID, img: &Img) -> windows::core::Result<()> {
        unsafe {
            let f: IWICImagingFactory = CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER)?;
            let s = f.CreateStream()?;
            s.InitializeFromFilename(&HSTRING::from(p), GENERIC_WRITE.0)?;
            let e = f.CreateEncoder(tipo, std::ptr::null())?;
            e.Initialize(&s, WICBitmapEncoderNoCache)?;
            let (mut q, mut op) = (None, None);
            e.CreateNewFrame(&mut q, &mut op)?;
            let q = q.unwrap();
            q.Initialize(op.as_ref())?;
            q.SetSize(img.w as u32, img.h as u32)?;
            let mut pf = GUID_WICPixelFormat32bppBGRA;
            q.SetPixelFormat(&mut pf)?;
            // O HEIF guarda 8 bits por cor de qualquer jeito; o JPEG XR aceita BGRA direto.
            let bgra: Vec<u8> = img.px.iter().flat_map(|p| [p[2], p[1], p[0], p[3]]).collect();
            let bmp = f.CreateBitmapFromMemory(img.w as u32, img.h as u32, &GUID_WICPixelFormat32bppBGRA, img.w as u32 * 4, &bgra)?;
            q.WriteSource(&bmp, std::ptr::null())?;
            q.Commit()?;
            e.Commit()
        }
    }

    #[test]
    fn formatos_do_windows() {
        unsafe {
            let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        }
        let d = pasta("wic");
        let mut img = Img::nova(64, 48, [30, 90, 200, 255]);
        img.preenche(paint_motor::Ret::novo(32, 0, 32, 48), [240, 200, 20, 255]);
        let perto = |a: paint_motor::Px, b: paint_motor::Px| (0..3).all(|c| (a[c] as i32 - b[c] as i32).abs() < 24);
        for (ext, tipo) in [("jxr", GUID_ContainerFormatWmp), ("heic", GUID_ContainerFormatHeif)] {
            let p = d.join(format!("a.{ext}"));
            match unsafe { grava_wic(&p, &tipo, &img) } {
                Ok(()) => match abre_arquivo(&p) {
                    Ok(a) => {
                        let i = a.doc.achatar();
                        assert_eq!((i.w, i.h), (64, 48), "{ext}");
                        assert!(perto(i.em(8, 20), img.em(8, 20)) && perto(i.em(56, 20), img.em(56, 20)), "{ext}: {:?} {:?}", i.em(8, 20), i.em(56, 20));
                        assert!(a.formato.is_none());
                        eprintln!("{ext}: gravado e lido pelo Windows");
                    }
                    Err(e) => panic!("{ext}: {e}"),
                },
                Err(e) => eprintln!("{ext}: este Windows não tem o codificador ({e}); leitura não exercitada"),
            }
        }
        // Conteúdo que não é imagem: diz o que falta instalar, em vez de um erro cru.
        for (n, dica) in [("ruim.heic", "HEVC"), ("ruim.avif", "AV1"), ("meu.paint", "Microsoft")] {
            let p = d.join(n);
            std::fs::write(&p, b"isto nao e uma imagem").unwrap();
            let e = abre_arquivo(&p).err().unwrap();
            assert!(e.contains(dica), "{n}: {e}");
        }
        // A leitura pelo Windows acerta a ordem das cores num arquivo que o motor gravou.
        let p = d.join("ordem.png");
        arquivo::salva(&paint_motor::documento::Doc::de_imagem(img.clone(), (96., 96.)), &p, Formato::Png).unwrap();
        assert!(le_pelo_windows(&p).unwrap() == img);
        // Nome trocado: vale o conteúdo.
        let p = d.join("na-verdade-png.heic");
        arquivo::salva(&paint_motor::documento::Doc::de_imagem(img.clone(), (96., 96.)), &p, Formato::Png).unwrap();
        assert_eq!(abre_arquivo(&p).unwrap().doc.achatar().em(8, 20), img.em(8, 20));
        let _ = std::fs::remove_dir_all(&d);
    }
}
