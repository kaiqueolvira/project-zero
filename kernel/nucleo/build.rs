fn main() {
    println!("cargo:rerun-if-changed=ligacao.ld");
    println!("cargo:rerun-if-env-changed=BASCULANTE_NOME");
    let pasta = std::env::var("CARGO_MANIFEST_DIR").unwrap();
    println!("cargo:rustc-link-arg-bins=-T{pasta}/ligacao.ld");
}
