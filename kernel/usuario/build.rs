fn main() {
    // O driver de exemplo é compilado antes, para o Windows (ver `testes/testar.py`). Sem ele, o
    // programa de prova recebe um arquivo vazio e falha ao rodar.
    let eco = "../driver-exemplo/target/x86_64-pc-windows-msvc/release/eco.exe";
    println!("cargo:rerun-if-changed={eco}");
    let onde = std::path::Path::new(&std::env::var("OUT_DIR").unwrap()).join("eco.sys");
    std::fs::write(onde, std::fs::read(eco).unwrap_or_default()).unwrap();
    println!("cargo:rerun-if-changed=ligacao.ld");
    let pasta = std::env::var("CARGO_MANIFEST_DIR").unwrap();
    println!("cargo:rustc-link-arg-bins=-T{pasta}/ligacao.ld");
}
