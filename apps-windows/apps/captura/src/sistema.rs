//! O que fala com o Windows: área de transferência, janelas de arquivo, impressora, arrastar
//! arquivo, compartilhar e abrir em outro programa. É aqui que ficam as travas do modo de teste.

use image::RgbaImage;
use std::cell::RefCell;
use std::path::{Path, PathBuf};
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::Storage::Xps::{AbortDoc, DOCINFOW, EndDoc, EndPage, StartDocW, StartPage};
use windows::Win32::System::Memory::{GlobalLock, GlobalUnlock};
use windows::Win32::System::Ole::RevokeDragDrop;
use windows::Win32::UI::Controls::Dialogs::*;
use windows::Win32::UI::Shell::*;
use windows::Win32::UI::WindowsAndMessaging::WM_DROPFILES;
use windows::core::{HSTRING, PCWSTR};

/// Aberto pelo `palco` ou rodando nos testes automáticos: nada de mexer no computador.
pub fn em_teste() -> bool {
    cfg!(test) || fluent::em_teste()
}

fn de_teste(var: &str) -> Option<PathBuf> {
    std::env::var_os(var).map(PathBuf::from)
}

/// Extensões que o app abre.
pub const ABRE: [&str; 8] = ["png", "jpg", "jpeg", "bmp", "gif", "tif", "tiff", "webp"];

// ------------------------------------------------------------ área de transferência

/// Em teste o que seria copiado vai para a pasta de dados de teste, para dar para conferir.
fn copia_de_teste(nome: &str) -> Option<PathBuf> {
    fluent::em_teste().then(|| fluent::data_dir("captura").join(nome))
}

pub fn copiar_imagem(img: RgbaImage) -> Result<(), String> {
    if em_teste() {
        return copia_de_teste("copiado.png").map_or(Ok(()), |p| img.save(p).map_err(|e| e.to_string()));
    }
    let d = arboard::ImageData { width: img.width() as usize, height: img.height() as usize, bytes: img.into_raw().into() };
    arboard::Clipboard::new().and_then(|mut c| c.set_image(d)).map_err(|e| e.to_string())
}

pub fn copiar_texto(t: &str) -> Result<(), String> {
    if em_teste() {
        return copia_de_teste("copiado.txt").map_or(Ok(()), |p| std::fs::write(p, t).map_err(|e| e.to_string()));
    }
    arboard::Clipboard::new().and_then(|mut c| c.set_text(t)).map_err(|e| e.to_string())
}

pub fn copiar_tabela(t: &[Vec<String>]) -> Result<(), String> {
    let (tsv, html) = (crate::ocr::tsv(t), crate::ocr::html(t));
    if em_teste() {
        return copiar_texto(&tsv);
    }
    arboard::Clipboard::new().and_then(|mut c| c.set_html(html, Some(tsv))).map_err(|e| e.to_string())
}

// ------------------------------------------------------------ janelas de arquivo

/// `None` = a pessoa cancelou.
pub fn escolhe_abrir(w: &slint::Window) -> Option<PathBuf> {
    if em_teste() {
        return de_teste("CAPTURA_TESTE_ABRIR");
    }
    rfd::FileDialog::new()
        .set_parent(&w.window_handle())
        .set_title("Abrir imagem")
        .add_filter("Imagens", &ABRE)
        .pick_file()
}

pub fn escolhe_salvar(w: &slint::Window, titulo: &str, pasta: &Path, nome: &str, tipos: &[(&str, &[&str])]) -> Option<PathBuf> {
    if em_teste() {
        return de_teste("CAPTURA_TESTE_SALVAR").map(|p| p.join(nome));
    }
    let mut d = rfd::FileDialog::new().set_parent(&w.window_handle()).set_title(titulo).set_directory(pasta).set_file_name(nome);
    for (n, e) in tipos {
        d = d.add_filter(*n, e);
    }
    d.save_file()
}

pub fn escolhe_pasta(w: &slint::Window, titulo: &str, atual: &Path) -> Option<PathBuf> {
    if em_teste() {
        return de_teste("CAPTURA_TESTE_PASTA");
    }
    rfd::FileDialog::new().set_parent(&w.window_handle()).set_title(titulo).set_directory(atual).pick_folder()
}

pub fn abrir_pasta(dir: &Path) -> Result<(), String> {
    std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    if em_teste() {
        return Ok(());
    }
    std::process::Command::new("explorer").arg(dir).spawn().map(|_| ()).map_err(|e| e.to_string())
}

pub fn mostrar_na_pasta(p: &Path) {
    if em_teste() {
        return;
    }
    let mut arg = std::ffi::OsString::from("/select,");
    arg.push(p.as_os_str());
    let _ = std::process::Command::new("explorer").arg(arg).spawn();
}

/// Troca o arquivo de uma vez: se algo falhar no meio, o antigo continua inteiro.
pub fn gravar_trocando(destino: &Path, escreve: impl FnOnce(&Path) -> Result<(), String>) -> Result<(), String> {
    let pasta = destino.parent().ok_or("caminho sem pasta")?;
    std::fs::create_dir_all(pasta).map_err(|e| e.to_string())?;
    let nome = destino.file_name().unwrap_or_default().to_string_lossy();
    let tmp = pasta.join(format!(".{nome}.{}.tmp", std::process::id()));
    let r = escreve(&tmp).and_then(|_| std::fs::rename(&tmp, destino).map_err(|e| e.to_string()));
    if r.is_err() {
        let _ = std::fs::remove_file(&tmp);
    }
    r
}

/// Grava PNG ou JPEG conforme a extensão.
pub fn salvar_imagem(mut img: RgbaImage, destino: &Path) -> Result<(), String> {
    let ext = destino.extension().and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase();
    gravar_trocando(destino, |tmp| {
        if ext == "jpg" || ext == "jpeg" {
            crate::raster::achatar(&mut img);
            let f = std::io::BufWriter::new(std::fs::File::create(tmp).map_err(|e| e.to_string())?);
            let enc = image::codecs::jpeg::JpegEncoder::new_with_quality(f, 92);
            image::DynamicImage::ImageRgba8(img).to_rgb8().write_with_encoder(enc).map_err(|e| e.to_string())
        } else {
            img.save_with_format(tmp, image::ImageFormat::Png).map_err(|e| e.to_string())
        }
    })
}

// ------------------------------------------------------------ outros programas

fn temporarios() -> PathBuf {
    if fluent::em_teste() { fluent::data_dir("captura").join("tmp") } else { std::env::temp_dir().join("AppsLimpos-captura") }
}

/// Cópia da imagem para outro programa ler. Some na próxima vez que o app abrir (depois de um dia).
pub fn arquivo_temporario(img: RgbaImage) -> Result<PathBuf, String> {
    let p = temporarios().join(format!("Captura {}.png", chrono::Local::now().format("%Y-%m-%d %H%M%S%3f")));
    salvar_imagem(img, &p)?;
    Ok(p)
}

/// Apaga as cópias temporárias deste app com mais de um dia.
pub fn limpar_temporarios() {
    let Ok(d) = std::fs::read_dir(temporarios()) else { return };
    for e in d.flatten() {
        let velho = e.metadata().and_then(|m| m.modified()).ok().and_then(|t| t.elapsed().ok()).is_some_and(|t| t.as_secs() > 86_400);
        if velho && e.path().extension().is_some_and(|x| x == "png") {
            let _ = std::fs::remove_file(e.path());
        }
    }
}

fn paint_irmao() -> Option<PathBuf> {
    let p = std::env::current_exe().ok()?.with_file_name("paint.exe");
    p.exists().then_some(p)
}

pub fn tem_paint() -> bool {
    paint_irmao().is_some()
}

/// Abre no Paint do pacote (fica na mesma pasta deste programa).
pub fn abrir_no_paint(p: &Path) -> Result<(), String> {
    let exe = paint_irmao().ok_or("o Paint não está na pasta deste programa")?;
    if em_teste() {
        return Ok(());
    }
    std::process::Command::new(exe).arg(p).spawn().map(|_| ()).map_err(|e| e.to_string())
}

/// Lista "Abrir com" do Windows.
pub fn abrir_com(dono: Option<HWND>, p: &Path) -> Result<(), String> {
    if em_teste() {
        return Ok(());
    }
    let nome = HSTRING::from(p);
    let info = OPENASINFO { pcszFile: PCWSTR(nome.as_ptr()), pcszClass: PCWSTR::null(), oaifInFlags: OAIF_EXEC | OAIF_HIDE_REGISTRATION };
    match unsafe { SHOpenWithDialog(dono, &info) } {
        Err(e) if e.code() != ERROR_CANCELLED.to_hresult() => Err(e.message()),
        _ => Ok(()),
    }
}

thread_local! {
    /// O painel lê os dados depois que a função volta: a ligação precisa continuar viva.
    static PAINEL: RefCell<Option<(windows::ApplicationModel::DataTransfer::DataTransferManager, i64)>> = const { RefCell::new(None) };
}

/// Arquivo do Windows que pode passar de uma linha de execução para outra.
pub type Arquivo = windows::core::AgileReference<windows::Storage::StorageFile>;

/// Prepara o arquivo para o painel de compartilhar. Espera o Windows: fora da linha da interface.
pub fn preparar_compartilhar(p: &Path) -> Result<Arquivo, String> {
    windows::Storage::StorageFile::GetFileFromPathAsync(&HSTRING::from(p))
        .and_then(|o| o.get())
        .and_then(|f| Arquivo::new(&f))
        .map_err(|e| e.message())
}

/// Abre o painel de compartilhar do Windows com o arquivo.
pub fn compartilhar(dono: HWND, arq: Arquivo) -> Result<(), String> {
    use windows::ApplicationModel::DataTransfer::{DataRequestedEventArgs, DataTransferManager};
    use windows::Foundation::TypedEventHandler;
    use windows::Storage::IStorageItem;
    use windows::Storage::Streams::RandomAccessStreamReference;
    use windows::core::Interface;
    if em_teste() {
        return Ok(());
    }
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
                if arq.FileType()?.to_string_lossy().eq_ignore_ascii_case(".png") {
                    d.SetBitmap(&RandomAccessStreamReference::CreateFromFile(&arq)?)?;
                }
                Ok(())
            }))?;
            PAINEL.set(Some((m, t)));
            fab.ShowShareUIForWindow(dono)
        }
    };
    faz().map_err(|e| e.message())
}

pub fn hwnd(w: &slint::Window) -> Option<HWND> {
    crate::capture::hwnd_of(w).map(|h| HWND(h as *mut _))
}

type Soltou = Box<dyn Fn(PathBuf)>;

/// Aceita arquivos arrastados do Explorer (mesmo caminho do Paint: o Slint não repassa isso).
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
                    // Fora do tratamento da mensagem: abrir pode mostrar uma pergunta.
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
        // Vive até o processo acabar (uma caixinha por janela aberta).
        let f: &'static Soltou = Box::leak(Box::new(Box::new(f) as Soltou));
        let _ = SetWindowSubclass(h, Some(trata), 1, f as *const Soltou as usize);
        DragAcceptFiles(h, true);
    }
}

// ------------------------------------------------------------ impressão

/// Retângulo (x, y, largura, altura) da imagem centrada no papel, sem passar do tamanho natural.
pub fn encaixa((pw, ph): (f32, f32), (iw, ih): (f32, f32), natural: f32) -> (f32, f32, f32, f32) {
    let k = (pw / iw.max(1.0)).min(ph / ih.max(1.0)).min(natural);
    let (w, h) = (iw * k, ih * k);
    ((pw - w) / 2.0, (ph - h) / 2.0, w, h)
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

/// Mostra a janela de impressão do Windows e imprime numa página. `Ok(false)` = cancelado.
pub fn imprimir(w: &slint::Window, mut img: RgbaImage, titulo: &str) -> Result<bool, String> {
    if em_teste() {
        return Err("no modo de teste nada é impresso".into());
    }
    crate::raster::achatar(&mut img);
    unsafe {
        let mut pd = PRINTDLGW { lStructSize: size_of::<PRINTDLGW>() as u32, Flags: PD_RETURNDEFAULT, ..Default::default() };
        // Já abre deitada quando a captura é larga.
        if PrintDlgW(&mut pd).as_bool() && !pd.hDevMode.is_invalid() {
            let m = GlobalLock(pd.hDevMode) as *mut DEVMODEW;
            if !m.is_null() {
                (*m).dmFields |= DM_ORIENTATION;
                (*m).Anonymous1.Anonymous1.dmOrientation = if img.width() > img.height() { 2 } else { 1 };
                let _ = GlobalUnlock(pd.hDevMode);
            }
        }
        pd.hwndOwner = hwnd(w).unwrap_or_default();
        pd.Flags = PD_RETURNDC | PD_NOSELECTION | PD_NOPAGENUMS | PD_USEDEVMODECOPIESANDCOLLATE;
        if !PrintDlgW(&mut pd).as_bool() {
            let e = CommDlgExtendedError();
            libera(&pd);
            return if e.0 == 0 { Ok(false) } else { Err(format!("a janela de impressão falhou (código {:#x})", e.0)) };
        }
        let r = imprime_no_dc(pd.hDC, img, titulo);
        libera(&pd);
        r.map(|_| true)
    }
}

unsafe fn imprime_no_dc(dc: HDC, img: RgbaImage, titulo: &str) -> Result<(), String> {
    unsafe {
        let cap = |i| GetDeviceCaps(Some(dc), i) as f32;
        // Margem de 1 cm em cada lado, dentro da área que a impressora alcança.
        let (mx, my) = (cap(LOGPIXELSX) / 2.54, cap(LOGPIXELSY) / 2.54);
        let area = ((cap(HORZRES) - 2.0 * mx).max(1.0), (cap(VERTRES) - 2.0 * my).max(1.0));
        let (iw, ih) = img.dimensions();
        let (x, y, w, h) = encaixa(area, (iw as f32, ih as f32), cap(LOGPIXELSX) / 96.0);
        let mut bgr = img.into_raw();
        bgr.chunks_exact_mut(4).for_each(|p| p.swap(0, 2));
        let info = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: iw as i32,
                biHeight: -(ih as i32),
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
            return Err("o Windows recusou o trabalho de impressão".into());
        }
        SetStretchBltMode(dc, HALFTONE);
        let ok = StartPage(dc) > 0
            && StretchDIBits(
                dc,
                (x + mx) as i32,
                (y + my) as i32,
                w as i32,
                h as i32,
                0,
                0,
                iw as i32,
                ih as i32,
                Some(bgr.as_ptr() as *const _),
                &info,
                DIB_RGB_COLORS,
                SRCCOPY,
            ) != 0
            && EndPage(dc) > 0;
        if !ok {
            AbortDoc(dc);
            return Err("a impressora não aceitou a imagem".into());
        }
        EndDoc(dc);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pagina_encaixa_e_centraliza() {
        // Larga demais: limita pela largura.
        assert_eq!(encaixa((1000.0, 1400.0), (2000.0, 1000.0), 10.0), (0.0, 450.0, 1000.0, 500.0));
        // Pequena: não estica além do tamanho natural.
        assert_eq!(encaixa((1000.0, 1400.0), (100.0, 100.0), 2.0), (400.0, 600.0, 200.0, 200.0));
    }

    #[test]
    fn grava_png_e_jpeg_trocando_o_arquivo() {
        let d = std::env::temp_dir().join(format!("captura-sis-{}", std::process::id()));
        let img = RgbaImage::from_pixel(8, 8, image::Rgba([10, 20, 30, 0]));
        let (p, j) = (d.join("a.png"), d.join("a.jpg"));
        salvar_imagem(img.clone(), &p).unwrap();
        salvar_imagem(img.clone(), &p).unwrap();
        assert_eq!(image::open(&p).unwrap().to_rgba8(), img);
        salvar_imagem(img, &j).unwrap();
        assert!(image::open(&j).unwrap().to_rgb8().get_pixel(4, 4).0.iter().all(|c| *c > 250), "transparente vira branco no JPEG");
        // Se a escrita falha, o arquivo antigo fica.
        assert!(gravar_trocando(&p, |t| std::fs::write(t, b"x").map_err(|e| e.to_string()).and(Err("falhou".into()))).is_err());
        assert!(image::open(&p).is_ok());
        assert_eq!(std::fs::read_dir(&d).unwrap().count(), 2, "sem sobra de temporário");
        let _ = std::fs::remove_dir_all(&d);
    }
}
