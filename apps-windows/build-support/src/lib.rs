//! Chamado pelo `build.rs` de cada app.

use std::path::{Path, PathBuf};

/// Compila `ui/app.slint` com o estilo Fluent e a pasta `fluent/ui` no caminho de
/// import, e (no Windows) embute `assets/icons/<app>.ico` e os metadados no .exe.
pub fn build(app: &str, product: &str) {
    let manifest = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR"));
    let root = manifest.join("../..");
    let config = slint_build::CompilerConfiguration::new()
        .with_style("fluent".into())
        .with_include_paths(vec![root.join("fluent/ui")]);
    slint_build::compile_with_config("ui/app.slint", config).expect("falha ao compilar a interface");

    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let icon = root.join("assets/icons").join(format!("{app}.ico"));
        println!("cargo:rerun-if-changed={}", icon.display());
        let mut res = winresource::WindowsResource::new();
        if icon.exists() {
            res.set_icon(&path_str(&icon));
        }
        res.set("ProductName", product);
        res.set("FileDescription", product);
        res.set("CompanyName", "Apps Limpos");
        res.set("LegalCopyright", "Licença MIT");
        if COM_UIACCESS.contains(&app) {
            println!("cargo:rerun-if-env-changed=APPS_UIACCESS");
            if std::env::var("APPS_UIACCESS").as_deref() == Ok("1") {
                res.set_manifest(MANIFESTO_UIACCESS);
                println!("cargo:warning={app}: com uiAccess; sem assinatura confiável e fora de Program Files o Windows não abre");
            }
        }
        if let Err(e) = res.compile() {
            println!("cargo:warning=ícone não embutido ({e}); o app funciona normalmente");
        }
    }
}

/// Apps que ganham algo com uiAccess (janelas de administrador). Desligado por padrão: ver
/// UIACCESS.md.
const COM_UIACCESS: [&str; 4] = ["lupa", "narrador", "teclado-virtual", "acesso-voz"];

const MANIFESTO_UIACCESS: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<assembly xmlns="urn:schemas-microsoft-com:asm.v1" manifestVersion="1.0">
  <trustInfo xmlns="urn:schemas-microsoft-com:asm.v3">
    <security>
      <requestedPrivileges>
        <requestedExecutionLevel level="asInvoker" uiAccess="true"/>
      </requestedPrivileges>
    </security>
  </trustInfo>
</assembly>
"#;

fn path_str(p: &Path) -> String {
    p.canonicalize().unwrap_or_else(|_| p.to_path_buf()).to_string_lossy().trim_start_matches(r"\\?\").to_string()
}
