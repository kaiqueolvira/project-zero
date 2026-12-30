//! Senha do PDF: manipulador "Standard", R2 a R6. As contas são do Windows (BCrypt), menos o RC4,
//! que são dez linhas. A senha fica só na memória.

use super::obj::{Dic, Obj};
use windows::Win32::Foundation::NTSTATUS;
use windows::Win32::Security::Cryptography::*;

const ENCHE: [u8; 32] = [
    0x28, 0xBF, 0x4E, 0x5E, 0x4E, 0x75, 0x8A, 0x41, 0x64, 0x00, 0x4E, 0x56, 0xFF, 0xFA, 0x01, 0x08, 0x2E, 0x2E, 0x00, 0xB6, 0xD0, 0x68, 0x3E, 0x80, 0x2F, 0x0C,
    0xA9, 0xFE, 0x64, 0x53, 0x69, 0x7A,
];

#[derive(Clone, Copy, PartialEq, Debug)]
enum Modo {
    Nada,
    Rc4,
    Aes128,
    Aes256,
}

#[derive(Debug, PartialEq)]
pub enum Falha {
    Senha,
    /// O tipo de proteção não é conhecido.
    Desconhecida,
}

#[derive(Debug)]
pub struct Cripto {
    chave: Vec<u8>,
    fluxos: Modo,
    textos: Modo,
    pub metadados: bool,
    pub permissoes: Permissoes,
    pub nome: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Permissoes {
    pub copiar: bool,
    pub imprimir: bool,
}
impl Default for Permissoes {
    fn default() -> Self {
        Permissoes { copiar: true, imprimir: true }
    }
}

fn conta(alg: BCRYPT_ALG_HANDLE, partes: &[&[u8]], n: usize) -> Option<Vec<u8>> {
    let mut v = vec![0; n];
    let r: NTSTATUS = unsafe { BCryptHash(alg, None, &partes.concat(), &mut v) };
    r.is_ok().then_some(v)
}
fn md5(p: &[&[u8]]) -> Option<Vec<u8>> {
    conta(BCRYPT_MD5_ALG_HANDLE, p, 16)
}
fn sha256(p: &[&[u8]]) -> Option<Vec<u8>> {
    conta(BCRYPT_SHA256_ALG_HANDLE, p, 32)
}

pub fn rc4(chave: &[u8], b: &[u8]) -> Vec<u8> {
    if chave.is_empty() {
        return b.to_vec();
    }
    let mut s: [u8; 256] = std::array::from_fn(|i| i as u8);
    let mut j = 0u8;
    for i in 0..256 {
        j = j.wrapping_add(s[i]).wrapping_add(chave[i % chave.len()]);
        s.swap(i, j as usize);
    }
    let (mut i, mut j) = (0u8, 0u8);
    b.iter()
        .map(|c| {
            i = i.wrapping_add(1);
            j = j.wrapping_add(s[i as usize]);
            s.swap(i as usize, j as usize);
            c ^ s[s[i as usize].wrapping_add(s[j as usize]) as usize]
        })
        .collect()
}

/// AES-CBC sem completar: `b` já tem de ser múltiplo de 16.
fn aes(chave: &[u8], iv: &[u8], b: &[u8], cifra: bool) -> Option<Vec<u8>> {
    let n = b.len() / 16 * 16;
    let b = b.get(..n)?;
    if n == 0 {
        return Some(vec![]);
    }
    let mut iv: [u8; 16] = iv.try_into().ok()?;
    let mut v = vec![0; n];
    let mut feitos = 0;
    unsafe {
        let mut k = BCRYPT_KEY_HANDLE::default();
        if BCryptGenerateSymmetricKey(BCRYPT_AES_CBC_ALG_HANDLE, &mut k, None, chave, 0).is_err() {
            return None;
        }
        let f = BCRYPT_FLAGS(0);
        let r = if cifra {
            BCryptEncrypt(k, Some(b), None, Some(&mut iv), Some(&mut v), &mut feitos, f)
        } else {
            BCryptDecrypt(k, Some(b), None, Some(&mut iv), Some(&mut v), &mut feitos, f)
        };
        let _ = BCryptDestroyKey(k);
        r.is_ok().then_some(v)
    }
}

/// O dado cifrado traz o vetor inicial na frente e o enchimento no fim.
fn abre_aes(chave: &[u8], b: &[u8]) -> Vec<u8> {
    let Some((iv, resto)) = b.split_at_checked(16) else { return vec![] };
    let mut v = aes(chave, iv, resto, false).unwrap_or_default();
    if let Some(&n) = v.last()
        && (1..=16).contains(&n)
        && n as usize <= v.len()
    {
        v.truncate(v.len() - n as usize);
    }
    v
}

/// O resumo da revisão 6 (algoritmo 2.B da ISO 32000-2).
fn resumo6(senha: &[u8], sal: &[u8], u: &[u8]) -> Option<Vec<u8>> {
    let mut k = sha256(&[senha, sal, u])?;
    let mut i = 0;
    loop {
        let k1 = [senha, &k, u].concat().repeat(64);
        let e = aes(k.get(..16)?, k.get(16..32)?, &k1, true)?;
        let m = e.iter().take(16).map(|b| *b as u32).sum::<u32>() % 3;
        k = match m {
            0 => sha256(&[&e])?,
            1 => conta(BCRYPT_SHA384_ALG_HANDLE, &[&e], 48)?,
            _ => conta(BCRYPT_SHA512_ALG_HANDLE, &[&e], 64)?,
        };
        i += 1;
        if i >= 64 && *e.last()? as usize <= i - 32 {
            break;
        }
        if i > 400 {
            return None;
        }
    }
    k.truncate(32);
    Some(k)
}

fn enche(s: &[u8]) -> Vec<u8> {
    s.iter().chain(&ENCHE).take(32).copied().collect()
}

struct Dados {
    r: i64,
    n: usize,
    o: Vec<u8>,
    u: Vec<u8>,
    p: i32,
    id: Vec<u8>,
    metadados: bool,
}

impl Dados {
    /// A chave a partir da senha de usuário (R2 a R4).
    fn chave(&self, senha: &[u8]) -> Option<Vec<u8>> {
        let cauda: &[u8] = if self.r >= 4 && !self.metadados { &[0xFF; 4] } else { &[] };
        let mut k = md5(&[&enche(senha), self.o.get(..32)?, &self.p.to_le_bytes(), &self.id, cauda])?;
        if self.r >= 3 {
            for _ in 0..50 {
                k = md5(&[k.get(..self.n)?])?;
            }
        }
        k.truncate(self.n);
        Some(k)
    }
    fn confere(&self, k: &[u8]) -> bool {
        if self.r == 2 {
            return self.u.get(..32).is_some_and(|u| rc4(k, &ENCHE) == u);
        }
        let Some(h) = md5(&[&ENCHE, &self.id]) else { return false };
        let v = (0..20u8).fold(h, |v, i| rc4(&k.iter().map(|b| b ^ i).collect::<Vec<_>>(), &v));
        self.u.get(..16) == Some(&v[..])
    }
    /// A senha de usuário escondida na de dono.
    fn do_dono(&self, senha: &[u8]) -> Option<Vec<u8>> {
        let mut k = md5(&[&enche(senha)])?;
        if self.r >= 3 {
            for _ in 0..50 {
                k = md5(&[&k])?;
            }
        }
        k.truncate(self.n);
        let o = self.o.get(..32)?.to_vec();
        Some(if self.r == 2 { rc4(&k, &o) } else { (0..20u8).rev().fold(o, |v, i| rc4(&k.iter().map(|b| b ^ i).collect::<Vec<_>>(), &v)) })
    }
}

/// `pega` resolve referências dentro do dicionário de proteção.
pub fn abre(d: &Dic, pega: &dyn Fn(&Dic, &[u8]) -> Obj, id: &[u8], senha: &str) -> Result<Cripto, Falha> {
    use Falha::*;
    if pega(d, b"Filter").nome() != Some(b"Standard") {
        return Err(Desconhecida);
    }
    let int = |k: &[u8]| pega(d, k).int();
    let txt = |k: &[u8]| pega(d, k).texto().map(|s| s.to_vec()).unwrap_or_default();
    let (v, r) = (int(b"V").unwrap_or(0), int(b"R").ok_or(Desconhecida)?);
    let metadados = !matches!(pega(d, b"EncryptMetadata"), Obj::Bool(false));
    let bits = int(b"Length").filter(|n| (40..=256).contains(n)).unwrap_or(40);
    let modo = |qual: &[u8]| -> Result<Modo, Falha> {
        let n = pega(d, qual);
        let n = n.nome().unwrap_or(b"Identity");
        if n == b"Identity" {
            return Ok(Modo::Nada);
        }
        let cf = pega(d, b"CF");
        let f = cf.dic().map(|c| pega(c, n)).unwrap_or_default();
        let m = f.dic().map(|f| pega(f, b"CFM")).unwrap_or_default();
        match m.nome() {
            Some(b"V2") => Ok(Modo::Rc4),
            Some(b"AESV2") => Ok(Modo::Aes128),
            Some(b"AESV3") => Ok(Modo::Aes256),
            Some(b"None") => Ok(Modo::Nada),
            _ => Err(Desconhecida),
        }
    };
    let (fluxos, textos, n) = match v {
        1 => (Modo::Rc4, Modo::Rc4, 5),
        2 | 3 => (Modo::Rc4, Modo::Rc4, (bits / 8) as usize),
        4 => (modo(b"StmF")?, modo(b"StrF")?, 16),
        5 => (modo(b"StmF")?, modo(b"StrF")?, 32),
        _ => return Err(Desconhecida),
    };
    let p = int(b"P").unwrap_or(-1) as i32;
    let (o, u) = (txt(b"O"), txt(b"U"));
    let do_arquivo = Permissoes { copiar: p & 16 != 0, imprimir: p & 4 != 0 };
    let com = |chave: Vec<u8>, dono: bool| Cripto {
        chave,
        fluxos,
        textos,
        metadados,
        permissoes: if dono { Permissoes::default() } else { do_arquivo },
        nome: match fluxos {
            Modo::Nada => "sem cifra",
            Modo::Rc4 => "RC4",
            Modo::Aes128 => "AES de 128 bits",
            Modo::Aes256 => "AES de 256 bits",
        },
    };
    if v == 5 {
        if !matches!(r, 5 | 6) {
            return Err(Desconhecida);
        }
        let s = senha.as_bytes();
        let s = s.get(..127).unwrap_or(s);
        let (oe, ue) = (txt(b"OE"), txt(b"UE"));
        let parte = |b: &[u8], a: usize, f: usize| b.get(a..f).map(<[u8]>::to_vec).ok_or(Desconhecida);
        let resumo = |sal: &[u8], u: &[u8]| if r == 5 { sha256(&[s, sal, u]) } else { resumo6(s, sal, u) };
        let abre = |sal: &[u8], u: &[u8], e: &[u8]| resumo(sal, u).and_then(|k| aes(&k, &[0; 16], e.get(..32)?, false)).ok_or(Desconhecida);
        let u48 = parte(&u, 0, 48)?;
        // A de usuário vem antes: com as duas iguais (ou vazias), as restrições continuam valendo.
        if resumo(&parte(&u, 32, 40)?, &[]).as_deref() == u.get(..32) {
            return Ok(com(abre(&parte(&u, 40, 48)?, &[], &ue)?, false));
        }
        if resumo(&parte(&o, 32, 40)?, &u48).as_deref() == o.get(..32) {
            return Ok(com(abre(&parte(&o, 40, 48)?, &u48, &oe)?, true));
        }
        return Err(Senha);
    }
    if !(2..=4).contains(&r) || !(5..=16).contains(&n) {
        return Err(Desconhecida);
    }
    let dd = Dados { r, n: if r == 2 { 5 } else { n }, o, u, p, id: id.to_vec(), metadados };
    let s = super::extras::para_pdfdoc(senha);
    if let Some(k) = dd.chave(&s).filter(|k| dd.confere(k)) {
        return Ok(com(k, false));
    }
    let dono = dd.do_dono(&s).and_then(|us| dd.chave(&us)).filter(|k| dd.confere(k));
    dono.map(|k| com(k, true)).ok_or(Senha)
}

impl Cripto {
    fn abre(&self, modo: Modo, id: (u32, u16), b: &[u8]) -> Vec<u8> {
        let por_objeto = |sal: &[u8]| {
            let mut k = md5(&[&self.chave, &id.0.to_le_bytes()[..3], &id.1.to_le_bytes(), sal]).unwrap_or_default();
            k.truncate((self.chave.len() + 5).min(16));
            k
        };
        match modo {
            Modo::Nada => b.to_vec(),
            Modo::Rc4 => rc4(&por_objeto(&[]), b),
            Modo::Aes128 => abre_aes(&por_objeto(b"sAlT"), b),
            Modo::Aes256 => abre_aes(&self.chave, b),
        }
    }
    pub fn fluxo(&self, id: (u32, u16), b: &[u8]) -> Vec<u8> {
        self.abre(self.fluxos, id, b)
    }
    pub fn texto(&self, id: (u32, u16), b: &[u8]) -> Vec<u8> {
        self.abre(self.textos, id, b)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hex(b: &[u8]) -> String {
        b.iter().map(|b| format!("{b:02x}")).collect()
    }

    #[test]
    fn contas_conhecidas() {
        assert_eq!(hex(&rc4(b"Key", b"Plaintext")), "bbf316e8d940af0ad3");
        assert_eq!(hex(&md5(&[b"ab", b"c"]).unwrap()), "900150983cd24fb0d6963f7d28e17f72");
        assert_eq!(hex(&sha256(&[b"abc"]).unwrap())[..16], *"ba7816bf8f01cfea");
        // NIST SP 800-38A, F.2.1 (CBC-AES128)
        let k: Vec<u8> = (0..16).map(|i| [0x2b, 0x7e, 0x15, 0x16, 0x28, 0xae, 0xd2, 0xa6, 0xab, 0xf7, 0x15, 0x88, 0x09, 0xcf, 0x4f, 0x3c][i]).collect();
        let iv: Vec<u8> = (0..16).collect();
        let t = [0x6b, 0xc1, 0xbe, 0xe2, 0x2e, 0x40, 0x9f, 0x96, 0xe9, 0x3d, 0x7e, 0x11, 0x73, 0x93, 0x17, 0x2a];
        let c = aes(&k, &iv, &t, true).unwrap();
        assert_eq!(hex(&c), "7649abac8119b246cee98e9b12e9197d");
        assert_eq!(aes(&k, &iv, &c, false).unwrap(), t);
        assert!(abre_aes(&k, b"curto").is_empty());
    }
}
