//! Põe o ícone no executável: monta um .res a partir do .ico e entrega ao link.exe, sem precisar do compilador de recursos.
fn main() {
    println!("cargo:rerun-if-changed=superoffice.ico");
    println!("cargo:rerun-if-changed=build.rs");
    if std::env::var("CARGO_CFG_TARGET_ENV").as_deref() != Ok("msvc") { return }
    let ico = std::fs::read("superoffice.ico").expect("superoffice.ico");
    let n = u16::from_le_bytes([ico[4], ico[5]]) as usize;
    let mut res = recurso(0, 0, 0, &[]); // o .res começa com uma entrada vazia
    let mut grupo = ico[..6].to_vec();
    for i in 0..n {
        let e = &ico[6 + i * 16..22 + i * 16];
        let (tam, ini) = (u32::from_le_bytes(e[8..12].try_into().unwrap()) as usize, u32::from_le_bytes(e[12..16].try_into().unwrap()) as usize);
        res.extend(recurso(3, i as u16 + 1, 0x1010, &ico[ini..ini + tam]));
        grupo.extend(&e[..12]);
        grupo.extend((i as u16 + 1).to_le_bytes());
    }
    res.extend(recurso(14, 1, 0x1030, &grupo));
    let f = std::path::Path::new(&std::env::var("OUT_DIR").unwrap()).join("icone.res");
    std::fs::write(&f, res).unwrap();
    println!("cargo:rustc-link-arg-bins={}", f.display());
}
fn recurso(tipo: u16, id: u16, flags: u16, dados: &[u8]) -> Vec<u8> {
    let mut v = Vec::new();
    v.extend((dados.len() as u32).to_le_bytes());
    v.extend(32u32.to_le_bytes());
    for x in [0xffff, tipo, 0xffff, id] { v.extend(x.to_le_bytes()) }
    v.extend(0u32.to_le_bytes());
    for x in [flags, 0u16] { v.extend(x.to_le_bytes()) }
    v.extend([0u8; 8]);
    v.extend(dados);
    v.resize(v.len().next_multiple_of(4), 0);
    v
}
