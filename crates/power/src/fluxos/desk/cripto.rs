//! Hash, HMAC e AES pelo provedor do Windows (CNG), sem baixar nada.
use super::valor::{f, R};
use std::{ffi::c_void, ptr};
type H = *mut c_void;
#[repr(C)] struct Oaep(u32);
#[link(name = "bcrypt", kind = "raw-dylib")] unsafe extern "system" {
    fn BCryptOpenAlgorithmProvider(h: *mut H, id: *const u16, imp: *const u16, fl: u32) -> i32; fn BCryptCloseAlgorithmProvider(h: H, fl: u32) -> i32; fn BCryptHash(h: H, k: *const u8, nk: u32, d: *const u8, nd: u32, o: *mut u8, no: u32) -> i32;
    fn BCryptSetProperty(h: H, p: *const u16, v: *const u8, n: u32, fl: u32) -> i32; fn BCryptGenerateSymmetricKey(h: H, k: *mut H, ob: *mut u8, nob: u32, s: *const u8, ns: u32, fl: u32) -> i32; fn BCryptDestroyKey(k: H) -> i32;
    fn BCryptEncrypt(k: H, i: *const u8, ni: u32, pad: *mut Oaep, iv: *mut u8, niv: u32, o: *mut u8, no: u32, r: *mut u32, fl: u32) -> i32; fn BCryptDecrypt(k: H, i: *const u8, ni: u32, pad: *mut Oaep, iv: *mut u8, niv: u32, o: *mut u8, no: u32, r: *mut u32, fl: u32) -> i32;
    fn BCryptDeriveKeyPBKDF2(h: H, s: *const u8, ns: u32, sal: *const u8, nsal: u32, n: u64, o: *mut u8, no: u32, fl: u32) -> i32;
}
fn w(s: &str) -> Vec<u16> { s.encode_utf16().chain([0]).collect() }
struct Alg(H); impl Drop for Alg { fn drop(&mut self) { unsafe { BCryptCloseAlgorithmProvider(self.0, 0); } } }
fn alg(n: &str, hmac: bool) -> R<Alg> { let mut h = ptr::null_mut(); let r = unsafe { BCryptOpenAlgorithmProvider(&mut h, w(n).as_ptr(), ptr::null(), if hmac { 8 } else { 0 }) }; if r != 0 { return f("cripto", format!("o Windows não tem o algoritmo {n}")) } Ok(Alg(h)) }
fn hexa(b: &[u8]) -> String { b.iter().map(|x| format!("{x:02x}")).collect() }
pub fn hash(a: &str, d: &[u8], chave: Option<&[u8]>) -> R<String> { let (n, t) = match a { "sha256" => ("SHA256", 32), "sha384" => ("SHA384", 48), "sha512" => ("SHA512", 64), _ => return f("cripto", format!("algoritmo desconhecido: {a}")) }; let h = alg(n, chave.is_some())?; let mut o = vec![0u8; t]; let k = chave.unwrap_or(&[]); if unsafe { BCryptHash(h.0, if chave.is_some() { k.as_ptr() } else { std::ptr::null() }, k.len() as u32, d.as_ptr(), d.len() as u32, o.as_mut_ptr(), t as u32) } != 0 { return f("cripto", "o hash falhou") } Ok(hexa(&o)) }
pub fn sorteio(n: usize) -> Vec<u8> { let mut v = vec![0u8; n]; let _ = getrandom::fill(&mut v); v }
fn pbkdf2(a: &str, senha: &[u8], sal: &[u8], n: u64, t: usize) -> R<Vec<u8>> { let mut o = vec![0u8; t]; let h = alg(a, true)?; if unsafe { BCryptDeriveKeyPBKDF2(h.0, senha.as_ptr(), senha.len() as u32, sal.as_ptr(), sal.len() as u32, n, o.as_mut_ptr(), t as u32, 0) } != 0 { return f("cripto", "não consegui derivar a chave") } Ok(o) }
fn hmac1(k: &[u8], d: &[u8]) -> R<Vec<u8>> { let h = alg("SHA1", true)?; let mut o = vec![0u8; 20]; if unsafe { BCryptHash(h.0, k.as_ptr(), k.len() as u32, d.as_ptr(), d.len() as u32, o.as_mut_ptr(), 20) } != 0 { return f("cripto", "o hash falhou") } Ok(o) }
/// Conteúdo de um item de ZIP com senha, no formato AES do WinZip: sal, conferência, dados e autenticação.
pub fn zip_aes(d: &[u8], senha: &str, cifra: bool, forca: u8) -> R<Vec<u8>> {
    let (ns, nk) = match forca { 1 => (8, 16), 2 => (12, 24), _ => (16, 32) }; let (sal, ver, corpo, mac) = if cifra { (sorteio(ns), vec![], d, vec![]) } else { if d.len() < ns + 12 { return f("zip_invalido", "item cifrado incompleto") } (d[..ns].to_vec(), d[ns..ns + 2].to_vec(), &d[ns + 2..d.len() - 10], d[d.len() - 10..].to_vec()) };
    let k = pbkdf2("SHA1", senha.as_bytes(), &sal, 1000, nk * 2 + 2)?; if !cifra && (k[nk * 2..] != ver[..] || hmac1(&k[nk..nk * 2], corpo)?[..10] != mac[..]) { return f("cripto", "a senha do ZIP não confere") }
    let mut fluxo = Vec::with_capacity(corpo.len() + 16); for i in 0..corpo.len().div_ceil(16) as u128 { fluxo.extend((i + 1).to_le_bytes()) } let fluxo = if fluxo.is_empty() { vec![] } else { ecb(&fluxo, &k[..nk])? }; let c: Vec<u8> = corpo.iter().zip(fluxo).map(|(a, b)| a ^ b).collect(); if !cifra { return Ok(c) } let m = hmac1(&k[nk..nk * 2], &c)?; Ok([sal, k[nk * 2..].to_vec(), c, m[..10].to_vec()].concat())
}
fn ecb(d: &[u8], chave: &[u8]) -> R<Vec<u8>> { let h = alg("AES", false)?; let m = w("ChainingModeECB"); let mut k = ptr::null_mut(); let mut o = vec![0u8; d.len()]; let mut r = 0u32; unsafe { if BCryptSetProperty(h.0, w("ChainingMode").as_ptr(), m.as_ptr().cast(), (m.len() * 2) as u32, 0) != 0 || BCryptGenerateSymmetricKey(h.0, &mut k, ptr::null_mut(), 0, chave.as_ptr(), chave.len() as u32, 0) != 0 { return f("cripto", "a chave não serve") } let s = BCryptEncrypt(k, d.as_ptr(), d.len() as u32, ptr::null_mut(), ptr::null_mut(), 0, o.as_mut_ptr(), o.len() as u32, &mut r, 0); BCryptDestroyKey(k); if s != 0 { return f("cripto", "o AES falhou") } } Ok(o) }
/// Chave do tamanho pedido: PBKDF2 com sal; sem sal, SHA-256 da senha.
pub fn deriva(senha: &str, sal: &[u8], bits: usize) -> R<Vec<u8>> { let mut o = vec![0u8; bits / 8]; if !matches!(bits, 128 | 192 | 256) { return f("cripto", "a chave tem 128, 192 ou 256 bits") } if sal.is_empty() { let h = hash("sha256", senha.as_bytes(), None)?; for (i, b) in o.iter_mut().enumerate() { *b = u8::from_str_radix(&h[i * 2..i * 2 + 2], 16).unwrap_or(0) } return Ok(o) } pbkdf2("SHA256", senha.as_bytes(), sal, 100_000, bits / 8) }
fn enche(d: &[u8], p: &str) -> R<Vec<u8>> { let mut v = d.to_vec(); let n = 16 - v.len() % 16; match p { "nenhum" => if v.len() % 16 != 0 { return f("cripto", "sem preenchimento, o texto precisa ter múltiplos de 16 bytes") }, "zeros" => if n != 16 { v.resize(v.len() + n, 0) }, "ansi" => { v.resize(v.len() + n - 1, 0); v.push(n as u8) } "iso" => { v.extend(sorteio(n - 1)); v.push(n as u8) } _ => v.extend(vec![n as u8; n]) } Ok(v) }
fn esvazia(mut v: Vec<u8>, p: &str) -> R<Vec<u8>> { match p { "nenhum" => {} "zeros" => while v.last() == Some(&0) { v.pop(); }, _ => { let n = v.last().copied().unwrap_or(0) as usize; let ok = (1..=16).contains(&n) && n <= v.len() && match p { "ansi" => v[v.len() - n..v.len() - 1].iter().all(|b| *b == 0), "iso" => true, _ => v[v.len() - n..].iter().all(|b| *b as usize == n) }; if !ok { return f("cripto", "a chave, o sal ou o vetor não conferem") } v.truncate(v.len() - n) } } Ok(v) }
/// AES em modo CBC.
pub fn aes(d: &[u8], chave: &[u8], iv: &[u8], pad: &str, cifra: bool) -> R<Vec<u8>> {
    if iv.len() != 16 { return f("cripto", "o vetor de inicialização tem 16 bytes") } let ent = if cifra { enche(d, pad)? } else { if d.is_empty() || d.len() % 16 != 0 { return f("cripto", "o texto criptografado está incompleto") } d.to_vec() }; let h = alg("AES", false)?; let m = w("ChainingModeCBC"); let mut k = ptr::null_mut(); let mut o = vec![0u8; ent.len()]; let mut iv = iv.to_vec(); let mut r = 0u32;
    unsafe { if BCryptSetProperty(h.0, w("ChainingMode").as_ptr(), m.as_ptr().cast(), (m.len() * 2) as u32, 0) != 0 || BCryptGenerateSymmetricKey(h.0, &mut k, ptr::null_mut(), 0, chave.as_ptr(), chave.len() as u32, 0) != 0 { return f("cripto", "a chave não serve") } let g = if cifra { BCryptEncrypt } else { BCryptDecrypt }; let s = g(k, ent.as_ptr(), ent.len() as u32, ptr::null_mut(), iv.as_mut_ptr(), 16, o.as_mut_ptr(), o.len() as u32, &mut r, 0); BCryptDestroyKey(k); if s != 0 { return f("cripto", "o AES falhou") } } o.truncate(r as usize); if cifra { Ok(o) } else { esvazia(o, pad) }
}
#[cfg(test)]
mod t {
    use super::*;
    #[test]
    fn vetores_conhecidos() {
        assert_eq!(hash("sha256", b"abc", None).unwrap(), "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"); assert!(hash("sha512", b"abc", None).unwrap().starts_with("ddaf35a193617abacc417349ae204131")); assert_eq!(hash("sha256", b"what do ya want for nothing?", Some(b"Jefe")).unwrap(), "5bdcc146bf60754e6a042426089575c75a003f089d2739839dec58b964ec3843");
        let hx = |s: &str| (0..s.len() / 2).map(|i| u8::from_str_radix(&s[i * 2..i * 2 + 2], 16).unwrap()).collect::<Vec<_>>(); let k = hx("2b7e151628aed2a6abf7158809cf4f3c"); let iv = hx("000102030405060708090a0b0c0d0e0f"); assert_eq!(hexa(&aes(&hx("6bc1bee22e409f96e93d7e117393172a"), &k, &iv, "nenhum", true).unwrap()), "7649abac8119b246cee98e9b12e9197d");
        for p in ["pkcs7", "zeros", "ansi", "iso"] { let k = deriva("senha", b"12345678", 192).unwrap(); let c = aes("olá, mundo".as_bytes(), &k, &iv, p, true).unwrap(); assert_eq!(aes(&c, &k, &iv, p, false).unwrap(), "olá, mundo".as_bytes(), "{p}") } let c = aes(b"x", &k, &iv, "pkcs7", true).unwrap(); assert!(aes(&c, &deriva("outra", b"", 128).unwrap(), &iv, "pkcs7", false).is_err());
    }
}
