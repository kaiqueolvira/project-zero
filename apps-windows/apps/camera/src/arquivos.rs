//! Pasta de destino, nomes de arquivo, o rolo e as ações do Windows sobre arquivos. Em teste
//! nada disso sai da pasta de teste nem abre programa.

use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::{LazyLock, Mutex};

pub fn em_teste() -> bool {
    cfg!(test) || fluent::em_teste()
}

/// Pasta "Rolo da Câmera": `%USERPROFILE%\Pictures\Camera Roll`.
///
/// De propósito não usamos a pasta conhecida do Windows (que costuma ser redirecionada
/// para o OneDrive): fotos e vídeos ficam só neste computador, salvo se a pessoa escolher outra.
pub fn pasta_padrao() -> PathBuf {
    if cfg!(test) {
        return std::env::temp_dir().join(format!("camera-teste-{}", std::process::id()));
    }
    if fluent::em_teste() {
        return fluent::data_dir("camera").join("Rolo da Câmera");
    }
    let home = std::env::var_os("USERPROFILE").map(PathBuf::from).unwrap_or_else(std::env::temp_dir);
    home.join("Pictures").join("Camera Roll")
}

/// Nome no padrão do app Câmera do Windows: `WIN_20261214_11_34_56_Pro.jpg`. Nunca devolve o
/// mesmo nome duas vezes, mesmo com o arquivo anterior ainda sendo gravado.
pub fn novo_caminho(dir: &Path, sufixo: &str, ext: &str) -> PathBuf {
    static DADOS: LazyLock<Mutex<HashSet<PathBuf>>> = LazyLock::new(Default::default);
    let base = chrono::Local::now().format("WIN_%Y%m%d_%H_%M_%S").to_string();
    let mut dados = DADOS.lock().unwrap_or_else(|e| e.into_inner());
    let mut n = 1;
    loop {
        let rep = if n == 1 { String::new() } else { format!(" ({n})") };
        let p = dir.join(format!("{base}_{sufixo}{rep}.{ext}"));
        if !p.exists() && dados.insert(p.clone()) {
            return p;
        }
        n += 1;
    }
}

fn ext(p: &Path) -> String {
    p.extension().and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase()
}

pub fn is_video(p: &Path) -> bool {
    ext(p) == "mp4"
}

pub fn is_pdf(p: &Path) -> bool {
    ext(p) == "pdf"
}

/// Fotos, vídeos e PDFs da pasta, do mais novo para o mais antigo.
pub fn listar(dir: &Path) -> Vec<PathBuf> {
    let mut v: Vec<_> = std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .filter_map(|e| e.ok())
        .filter(|e| {
            let p = e.path();
            matches!(ext(&p).as_str(), "jpg" | "jpeg" | "png" | "mp4" | "pdf")
                && !e.file_name().to_string_lossy().contains(".gravando.")
        })
        .filter_map(|e| Some((e.metadata().ok().filter(|m| m.is_file())?.modified().ok()?, e.path())))
        .collect();
    v.sort_by(|a, b| b.cmp(a));
    v.into_iter().map(|(_, p)| p).collect()
}

/// Confere se dá para gravar na pasta (cria se faltar).
pub fn gravavel(dir: &Path) -> Result<(), String> {
    std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    let p = dir.join(format!(".camera-{}.tmp", std::process::id()));
    std::fs::write(&p, b"").map_err(|e| e.to_string())?;
    std::fs::remove_file(&p).map_err(|e| e.to_string())
}

/// Abre um arquivo, pasta ou endereço com o app padrão do Windows.
pub fn abrir(alvo: &str) {
    use windows::Win32::UI::Shell::ShellExecuteW;
    use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;
    use windows::core::{HSTRING, w};
    if em_teste() {
        return;
    }
    unsafe {
        ShellExecuteW(None, w!("open"), &HSTRING::from(alvo), None, None, SW_SHOWNORMAL);
    }
}

/// Mostra o arquivo já selecionado no Explorador.
pub fn mostrar_na_pasta(p: &Path) {
    use windows::Win32::System::Com::{COINIT_APARTMENTTHREADED, CoInitializeEx};
    use windows::Win32::UI::Shell::{ILCreateFromPathW, ILFree, SHOpenFolderAndSelectItems};
    use windows::core::HSTRING;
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

/// Manda para a Lixeira. Se a unidade não tiver Lixeira, o Windows pergunta antes de apagar de vez.
pub fn apagar(p: &Path) -> Result<(), String> {
    use windows::Win32::System::Com::{CLSCTX_ALL, COINIT_APARTMENTTHREADED, CoCreateInstance, CoInitializeEx};
    use windows::Win32::UI::Shell::*;
    use windows::core::HSTRING;
    if em_teste() {
        // Em teste a "Lixeira" é uma pasta ao lado.
        let l = p.parent().ok_or("sem pasta")?.join("lixeira-de-teste");
        std::fs::create_dir_all(&l).map_err(|e| e.to_string())?;
        return std::fs::rename(p, l.join(p.file_name().ok_or("sem nome")?)).map_err(|e| e.to_string());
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
        Ok(_) => Err("a operação foi cancelada".into()),
        Err(e) => Err(e.message()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nomes_nunca_se_repetem_e_rolo_ordena() {
        let dir = std::env::temp_dir().join(format!("camera-arq-{}", std::process::id()));
        gravavel(&dir).unwrap();
        let mut vistos = HashSet::new();
        for _ in 0..20 {
            let p = novo_caminho(&dir, "Pro", "jpg");
            assert!(p.file_name().unwrap().to_str().unwrap().starts_with("WIN_20"));
            assert!(vistos.insert(p));
        }
        for n in ["a.jpg", "b.mp4", "c.pdf", "d.txt", "e.gravando.mp4"] {
            std::fs::write(dir.join(n), b"x").unwrap();
            std::thread::sleep(std::time::Duration::from_millis(15));
        }
        let nomes = |d: &Path| listar(d).iter().map(|p| p.file_name().unwrap().to_string_lossy().into_owned()).collect::<Vec<_>>();
        assert_eq!(nomes(&dir), ["c.pdf", "b.mp4", "a.jpg"]);
        apagar(&dir.join("b.mp4")).unwrap();
        assert_eq!(nomes(&dir), ["c.pdf", "a.jpg"]);
        assert!(dir.join("lixeira-de-teste").join("b.mp4").exists());
        std::fs::remove_dir_all(dir).unwrap();
    }
}
