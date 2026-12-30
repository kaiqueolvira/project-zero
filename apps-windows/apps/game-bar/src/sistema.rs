//! O que fala com o Windows fora das janelas: nomes e ícones de programas, arquivos, pastas e
//! encerrar um programa. É aqui que ficam as travas do modo de teste.

use std::path::{Path, PathBuf};
use windows::Win32::Foundation::{CloseHandle, FILETIME, HANDLE, HWND};
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::Storage::FileSystem::{FILE_FLAGS_AND_ATTRIBUTES, GetFileVersionInfoSizeW, GetFileVersionInfoW, VerQueryValueW};
use windows::Win32::System::Com::*;
use windows::Win32::System::Threading::*;
use windows::Win32::UI::Shell::*;
use windows::Win32::UI::WindowsAndMessaging::{DestroyIcon, GetIconInfo, HICON, ICONINFO, SW_SHOWNORMAL};
use windows::core::{BOOL, HSTRING, PCWSTR, PWSTR, w};

/// Aberto pelo `palco` ou rodando nos testes automáticos: nada de mexer no computador.
pub fn em_teste() -> bool {
    cfg!(test) || fluent::em_teste()
}

/// COM ligado nesta linha enquanto viver.
pub struct Com(bool);

impl Com {
    pub fn novo() -> Com {
        Com(unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) }.is_ok())
    }
}

impl Drop for Com {
    fn drop(&mut self) {
        if self.0 {
            unsafe { CoUninitialize() }
        }
    }
}

struct Processo(HANDLE);

impl Processo {
    /// ÚNICO lugar que abre outro processo. Nunca com permissão de ler ou escrever memória.
    fn abrir(pid: u32, encerrar: bool) -> Option<Processo> {
        let acesso = if encerrar { PROCESS_QUERY_LIMITED_INFORMATION | PROCESS_TERMINATE } else { PROCESS_QUERY_LIMITED_INFORMATION };
        unsafe { OpenProcess(acesso, false, pid) }.ok().map(Processo)
    }
}

impl Drop for Processo {
    fn drop(&mut self) {
        unsafe {
            let _ = CloseHandle(self.0);
        }
    }
}

pub fn caminho_do_processo(pid: u32) -> Option<PathBuf> {
    let p = Processo::abrir(pid, false)?;
    let mut b = vec![0u16; 1024];
    let mut n = b.len() as u32;
    unsafe { QueryFullProcessImageNameW(p.0, PROCESS_NAME_WIN32, PWSTR(b.as_mut_ptr()), &mut n) }.ok()?;
    Some(PathBuf::from(String::from_utf16_lossy(b.get(..n as usize)?)))
}

/// Encerra o processo, se ainda for o mesmo (o Windows reaproveita os números) e não for vital.
pub fn encerrar(pid: u32, criado: i64) -> Result<(), String> {
    if em_teste() {
        return Ok(());
    }
    let p = Processo::abrir(pid, true).ok_or("o Windows não deixou (programa de administrador ou já fechado)")?;
    unsafe {
        let (mut c, mut x, mut k, mut u) = (FILETIME::default(), FILETIME::default(), FILETIME::default(), FILETIME::default());
        GetProcessTimes(p.0, &mut c, &mut x, &mut k, &mut u).map_err(|e| e.message())?;
        if ((c.dwHighDateTime as i64) << 32 | c.dwLowDateTime as i64) != criado {
            return Err("o programa já tinha fechado".into());
        }
        let mut vital = BOOL(0);
        if IsProcessCritical(p.0, &mut vital).is_ok() && vital.as_bool() {
            return Err("o Windows depende dele para funcionar".into());
        }
        TerminateProcess(p.0, 1).map_err(|e| e.message())
    }
}

/// Descrição do programa no próprio arquivo ("Google Chrome"); sem ela, o nome do arquivo.
pub fn nome_do_programa(p: &Path) -> String {
    descricao(p).unwrap_or_else(|| p.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_else(|| "Programa".into()))
}

fn descricao(p: &Path) -> Option<String> {
    unsafe {
        let nome = HSTRING::from(p);
        let n = GetFileVersionInfoSizeW(&nome, None);
        if n == 0 {
            return None;
        }
        let mut b = vec![0u8; n as usize];
        GetFileVersionInfoW(&nome, None, n, b.as_mut_ptr() as *mut _).ok()?;
        let (mut q, mut t) = (std::ptr::null_mut(), 0u32);
        if !VerQueryValueW(b.as_ptr() as *const _, w!("\\VarFileInfo\\Translation"), &mut q, &mut t).as_bool() || t < 4 {
            return None;
        }
        let l = (q as *const u32).read_unaligned();
        let chave = HSTRING::from(format!("\\StringFileInfo\\{:04x}{:04x}\\FileDescription", l & 0xFFFF, l >> 16));
        if !VerQueryValueW(b.as_ptr() as *const _, &chave, &mut q, &mut t).as_bool() || t < 2 {
            return None;
        }
        let v: Vec<u16> = (0..t as usize).map(|i| (q as *const u16).add(i).read_unaligned()).take_while(|c| *c != 0).collect();
        let s = String::from_utf16_lossy(&v).trim().to_string();
        (!s.is_empty()).then_some(s)
    }
}

/// Imagem pronta para atravessar as linhas de execução (RGBA).
#[derive(Clone, Default)]
pub struct Figura {
    pub w: u32,
    pub h: u32,
    pub rgba: Vec<u8>,
}

impl Figura {
    pub fn de(i: image::RgbaImage) -> Figura {
        Figura { w: i.width(), h: i.height(), rgba: i.into_raw() }
    }

    pub fn slint(&self) -> slint::Image {
        if self.rgba.is_empty() || self.rgba.len() != (self.w * self.h * 4) as usize {
            return slint::Image::default();
        }
        slint::Image::from_rgba8(slint::SharedPixelBuffer::clone_from_slice(&self.rgba, self.w, self.h))
    }
}

pub fn icone(p: &Path) -> Option<Figura> {
    unsafe {
        let mut i = SHFILEINFOW::default();
        let r = SHGetFileInfoW(&HSTRING::from(p), FILE_FLAGS_AND_ATTRIBUTES(0), Some(&mut i), size_of::<SHFILEINFOW>() as u32, SHGFI_ICON | SHGFI_LARGEICON);
        if r == 0 || i.hIcon.is_invalid() {
            return None;
        }
        let f = pixels(i.hIcon);
        let _ = DestroyIcon(i.hIcon);
        f
    }
}

fn pixels(h: HICON) -> Option<Figura> {
    unsafe {
        let mut ii = ICONINFO::default();
        GetIconInfo(h, &mut ii).ok()?;
        let _ = DeleteObject(ii.hbmMask.into());
        if ii.hbmColor.is_invalid() {
            return None;
        }
        let mut b = BITMAP::default();
        GetObjectW(ii.hbmColor.into(), size_of::<BITMAP>() as i32, Some(&mut b as *mut _ as *mut _));
        let (w, a) = (b.bmWidth.clamp(0, 256), b.bmHeight.clamp(0, 256));
        let mut rgba = vec![0u8; (w * a * 4) as usize];
        let mut info = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER { biSize: size_of::<BITMAPINFOHEADER>() as u32, biWidth: w, biHeight: -a, biPlanes: 1, biBitCount: 32, biCompression: BI_RGB.0, ..Default::default() },
            ..Default::default()
        };
        let dc = GetDC(None);
        let n = GetDIBits(dc, ii.hbmColor, 0, a as u32, Some(rgba.as_mut_ptr() as *mut _), &mut info, DIB_RGB_COLORS);
        ReleaseDC(None, dc);
        let _ = DeleteObject(ii.hbmColor.into());
        if n == 0 || rgba.is_empty() {
            return None;
        }
        // Ícone antigo, sem transparência: tudo opaco.
        let sem_alfa = rgba.chunks_exact(4).all(|p| p[3] == 0);
        for p in rgba.chunks_exact_mut(4) {
            p.swap(0, 2);
            if sem_alfa {
                p[3] = 255;
            }
        }
        Some(Figura { w: w as u32, h: a as u32, rgba })
    }
}

// ------------------------------------------------------------ arquivos

fn abrir(alvo: &HSTRING) -> Result<(), String> {
    if em_teste() {
        return Ok(());
    }
    let r = unsafe { ShellExecuteW(None, w!("open"), alvo, PCWSTR::null(), PCWSTR::null(), SW_SHOWNORMAL) };
    if r.0 as isize > 32 { Ok(()) } else { Err("o Windows não abriu".into()) }
}

pub fn abrir_arquivo(p: &Path) -> Result<(), String> {
    abrir(&HSTRING::from(p))
}

pub fn abrir_pasta(p: &Path) -> Result<(), String> {
    std::fs::create_dir_all(p).map_err(|e| e.to_string())?;
    abrir(&HSTRING::from(p))
}

pub fn abrir_som_do_windows() -> Result<(), String> {
    abrir(&HSTRING::from("ms-settings:sound"))
}

pub fn mostrar_na_pasta(p: &Path) -> Result<(), String> {
    if em_teste() {
        return Ok(());
    }
    let mut arg = std::ffi::OsString::from("/select,");
    arg.push(p.as_os_str());
    std::process::Command::new("explorer").arg(arg).spawn().map(|_| ()).map_err(|e| e.to_string())
}

/// Manda para a Lixeira. Em teste, vai para uma pasta ao lado (dados de teste).
pub fn para_a_lixeira(p: &Path) -> Result<(), String> {
    if em_teste() {
        let d = p.parent().ok_or("sem pasta")?.join("lixeira");
        std::fs::create_dir_all(&d).map_err(|e| e.to_string())?;
        return std::fs::rename(p, d.join(p.file_name().unwrap_or_default())).map_err(|e| e.to_string());
    }
    use std::os::windows::ffi::OsStrExt;
    // A lista termina com dois zeros.
    let de: Vec<u16> = p.as_os_str().encode_wide().chain([0, 0]).collect();
    let f = FOF_ALLOWUNDO | FOF_NOCONFIRMATION | FOF_SILENT | FOF_NOERRORUI | FOF_WANTNUKEWARNING;
    let mut op = SHFILEOPSTRUCTW { wFunc: FO_DELETE, pFrom: PCWSTR(de.as_ptr()), fFlags: f.0 as u16, ..Default::default() };
    let r = unsafe { SHFileOperationW(&mut op) };
    if r == 0 && !op.fAnyOperationsAborted.as_bool() { Ok(()) } else { Err("o Windows não moveu para a Lixeira (arquivo em uso?)".into()) }
}

/// Pergunta a pasta. `Ok(None)` = cancelou. Em teste, vem de `GAMEBAR_TESTE_PASTA`.
pub fn escolher_pasta(dono: Option<HWND>) -> Result<Option<PathBuf>, String> {
    if em_teste() {
        return Ok(std::env::var_os("GAMEBAR_TESTE_PASTA").map(PathBuf::from));
    }
    let faz = || -> windows::core::Result<Option<PathBuf>> {
        unsafe {
            let d: IFileOpenDialog = CoCreateInstance(&FileOpenDialog, None, CLSCTX_ALL)?;
            d.SetOptions(d.GetOptions()? | FOS_PICKFOLDERS | FOS_FORCEFILESYSTEM)?;
            d.SetTitle(w!("Pasta das capturas"))?;
            if let Err(e) = d.Show(dono) {
                return if e.code() == windows::Win32::Foundation::ERROR_CANCELLED.to_hresult() { Ok(None) } else { Err(e) };
            }
            let n = d.GetResult()?.GetDisplayName(SIGDN_FILESYSPATH)?;
            let s = n.to_string();
            CoTaskMemFree(Some(n.0 as *const _));
            Ok(s.ok().map(PathBuf::from))
        }
    };
    faz().map_err(|e| e.message())
}

/// A mesma pasta da Game Bar original (Vídeos\Captures), se ela existir; senão, Vídeos\Capturas.
pub fn pasta_de_costume() -> PathBuf {
    if em_teste() {
        return fluent::data_dir("game-bar").join("Capturas");
    }
    let v = unsafe {
        SHGetKnownFolderPath(&FOLDERID_Videos, KNOWN_FOLDER_FLAG(0), None).ok().and_then(|p| {
            let s = p.to_string().ok();
            CoTaskMemFree(Some(p.0 as *const _));
            s.map(PathBuf::from)
        })
    };
    let v = v.or_else(|| std::env::var_os("USERPROFILE").map(|h| PathBuf::from(h).join("Videos"))).unwrap_or_else(std::env::temp_dir);
    let original = v.join("Captures");
    if original.is_dir() { original } else { v.join("Capturas") }
}

// ------------------------------------------------------------ nomes de arquivo

/// "Nome do jogo 2026-12-24 15-30-05": sem nada que o Windows recuse num nome.
pub fn nome_de_arquivo(titulo: &str, quando: &str) -> String {
    let limpo: String = titulo.chars().map(|c| if c.is_control() || "<>:\"/\\|?*".contains(c) { ' ' } else { c }).collect();
    let junto = limpo.split_whitespace().collect::<Vec<_>>().join(" ");
    let curto: String = junto.chars().take(60).collect();
    let curto = curto.trim_matches(['.', ' ']);
    let base = if curto.is_empty() { "Captura" } else { curto };
    // A data no fim já evita os nomes reservados (CON, NUL...), que só valem sozinhos.
    format!("{base} {quando}")
}

/// Caminho que ainda não existe: "nome.png", "nome (2).png"...
pub fn livre(pasta: &Path, nome: &str, ext: &str) -> PathBuf {
    (1..)
        .map(|n| pasta.join(if n == 1 { format!("{nome}.{ext}") } else { format!("{nome} ({n}).{ext}") }))
        .find(|p| !p.exists())
        .unwrap_or_else(|| pasta.join(format!("{nome}.{ext}")))
}

pub fn agora() -> String {
    chrono::Local::now().format("%Y-%m-%d %H-%M-%S").to_string()
}

pub fn gravar_png(img: &image::RgbaImage, destino: &Path) -> Result<(), String> {
    let tmp = destino.with_extension("parcial");
    let r = destino.parent().map_or(Ok(()), std::fs::create_dir_all).map_err(|e| e.to_string());
    let r = r.and_then(|_| img.save_with_format(&tmp, image::ImageFormat::Png).map_err(|e| e.to_string()));
    let r = r.and_then(|_| std::fs::rename(&tmp, destino).map_err(|e| e.to_string()));
    if r.is_err() {
        let _ = std::fs::remove_file(&tmp);
    }
    r
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nomes_que_o_windows_aceita() {
        assert_eq!(nome_de_arquivo("Half-Life 2: Episode/One?", "D"), "Half-Life 2 Episode One D");
        assert_eq!(nome_de_arquivo("  ... ", "D"), "Captura D");
        assert_eq!(nome_de_arquivo("CON", "D"), "CON D");
        assert_eq!(nome_de_arquivo("a\u{7}\tb\\..\\c", "D"), "a b .. c D");
        let g = nome_de_arquivo(&"ã".repeat(300), "D");
        assert_eq!(g.chars().count(), 62);
    }

    #[test]
    fn nunca_escreve_por_cima() {
        let d = std::env::temp_dir().join(format!("game-bar-livre-{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        assert_eq!(livre(&d, "x", "png"), d.join("x.png"));
        std::fs::write(d.join("x.png"), b"").unwrap();
        std::fs::write(d.join("x (2).png"), b"").unwrap();
        assert_eq!(livre(&d, "x", "png"), d.join("x (3).png"));
        let _ = std::fs::remove_dir_all(d);
    }

    #[test]
    fn em_teste_nao_encerra_nem_abre() {
        assert!(encerrar(std::process::id(), 0).is_ok());
        assert!(abrir_som_do_windows().is_ok());
        assert!(escolher_pasta(None).unwrap().is_none());
    }

    #[test]
    #[ignore = "lê o nome e o ícone deste próprio programa de teste"]
    fn le_o_proprio_processo() {
        let p = caminho_do_processo(std::process::id()).unwrap();
        assert_eq!(p, std::env::current_exe().unwrap());
        assert!(!nome_do_programa(&p).is_empty());
        let i = icone(&p).unwrap();
        assert_eq!(i.rgba.len(), (i.w * i.h * 4) as usize);
    }
}
