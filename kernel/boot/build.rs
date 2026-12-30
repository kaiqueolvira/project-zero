//! Com `BASCULANTE_CHAVE_BOOT`, o caminho de `boot.bin` (ver `testes/assinar.py`), o boot só aceita
//! arquivos assinados por essa chave.
fn main() {
    println!("cargo:rerun-if-env-changed=BASCULANTE_CHAVE_BOOT");
    let chave = std::env::var("BASCULANTE_CHAVE_BOOT").map_or(Vec::new(), |c| {
        println!("cargo:rerun-if-changed={c}");
        let b = std::fs::read(&c).expect("ler a chave do boot");
        assert_eq!(b.len(), 256, "a chave do boot tem 256 bytes");
        b
    });
    let onde = std::path::Path::new(&std::env::var("OUT_DIR").expect("OUT_DIR")).join("chave.bin");
    std::fs::write(onde, chave).expect("gravar a chave do boot");
}
