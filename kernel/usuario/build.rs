fn main() {
    println!("cargo:rerun-if-changed=ligacao.ld");
    let pasta = std::env::var("CARGO_MANIFEST_DIR").unwrap();
    println!("cargo:rustc-link-arg-bins=-T{pasta}/ligacao.ld");
}
